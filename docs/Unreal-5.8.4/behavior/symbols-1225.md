# Записи 1224001–1225000

[По модулям](README.md) · [Предыдущий том](symbols-1224.md) · [Следующий том](symbols-1226.md)

<a id="sym-1224001"></a>

## FAutomationTestBase::SuppressLogs

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1888 · function

```
bool FAutomationTestBase::SuppressLogs()
```

AST · строки 1888–1891

```
1890 Возвращает bSuppressLogs
```

<a id="sym-1224002"></a>

## FAutomationTestBase::ShouldCaptureLogCategory

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1900 · function

```
bool FAutomationTestBase::ShouldCaptureLogCategory(const class FName & Category) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1900–1900

```
1900 Возвращает true
```

<a id="sym-1224003"></a>

## FAutomationTestBase::SuppressLogErrors

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1907 · function

```
bool FAutomationTestBase::SuppressLogErrors()
```

AST · строки 1907–1907

```
1907 Возвращает bSuppressLogErrors
```

<a id="sym-1224004"></a>

## FAutomationTestBase::SuppressLogWarnings

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1914 · function

```
bool FAutomationTestBase::SuppressLogWarnings()
```

AST · строки 1914–1914

```
1914 Возвращает bSuppressLogWarnings
```

<a id="sym-1224005"></a>

## FAutomationTestBase::ElevateLogWarningsToErrors

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1921 · function

```
bool FAutomationTestBase::ElevateLogWarningsToErrors()
```

AST · строки 1921–1921

```
1921 Возвращает bElevateLogWarningsToErrors
```

<a id="sym-1224006"></a>

## FAutomationTestBase::GetSuppressedLogCategories

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1926 · function

```
TArray<FString> FAutomationTestBase::GetSuppressedLogCategories()
```

AST · строки 1926–1926

```
1926 Возвращает SuppressedLogCategories
```

<a id="sym-1224007"></a>

## FAutomationTestBase::AddCommand

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1932 · function

```
void FAutomationTestBase::AddCommand(IAutomationLatentCommand * NewCommand)
```

AST · строки 1932–1936

```
1934 Объявляет — TSharedRef<IAutomationLatentCommand> CommandPtr = MakeShareable(NewCommand);
1935 Вызывает FAutomationTestFramework::Get().EnqueueLatentCommand(CommandPtr)
```

<a id="sym-1224008"></a>

## FAutomationTestBase::AddCommand

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1941 · function

```
void FAutomationTestBase::AddCommand(IAutomationNetworkCommand * NewCommand)
```

AST · строки 1941–1945

```
1943 Объявляет — TSharedRef<IAutomationNetworkCommand> CommandPtr = MakeShareable(NewCommand);
1944 Вызывает FAutomationTestFramework::Get().EnqueueNetworkCommand(CommandPtr)
```

<a id="sym-1224009"></a>

## FAutomationTestBase::GetTestSourceFileName

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1948 · function

```
FString FAutomationTestBase::GetTestSourceFileName() const
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1948–1948

```
1948 Возвращает TEXT("")
```

<a id="sym-1224010"></a>

## FAutomationTestBase::GetTestSourceFileLine

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1951 · function

```
int32 FAutomationTestBase::GetTestSourceFileLine() const
```

AST · строки 1951–1951

```
1951 Возвращает 0
```

<a id="sym-1224011"></a>

## FAutomationTestBase::GetTestSourceFileName

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1954 · function

```
FString FAutomationTestBase::GetTestSourceFileName(const FString & InTestName) const
```

Возвращает результат GetTestSourceFileName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1954–1954

```
1954 Возвращает GetTestSourceFileName()
```

<a id="sym-1224012"></a>

## FAutomationTestBase::GetTestSourceFileLine

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1957 · function

```
int32 FAutomationTestBase::GetTestSourceFileLine(const FString & InTestName) const
```

Возвращает результат GetTestSourceFileLine без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1957–1957

```
1957 Возвращает GetTestSourceFileLine()
```

<a id="sym-1224013"></a>

## FAutomationTestBase::GetTestAssetPath

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1960 · function

```
FString FAutomationTestBase::GetTestAssetPath(const FString & Parameter) const
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1960–1960

```
1960 Возвращает TEXT("")
```

<a id="sym-1224014"></a>

## FAutomationTestBase::GetTestOpenCommand

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1963 · function

```
FString FAutomationTestBase::GetTestOpenCommand(const FString & Parameter) const
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1963–1963

```
1963 Возвращает TEXT("")
```

<a id="sym-1224015"></a>

## FAutomationTestBase::PushContext

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1965 · function

```
void FAutomationTestBase::PushContext(const FString & Context)
```

Передаёт управление ExecutionInfo.PushContext с аргументами Context. Сам вызов записан как отдельная инструкция.

AST · строки 1965–1968

```
1967 Вызывает ExecutionInfo.PushContext(Context)
```

<a id="sym-1224016"></a>

## FAutomationTestBase::PopContext

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1970 · function

```
void FAutomationTestBase::PopContext()
```

Передаёт управление ExecutionInfo.PopContext без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1970–1973

```
1972 Вызывает ExecutionInfo.PopContext()
```

<a id="sym-1224017"></a>

## FAutomationTestBase::CanRunInEnvironment

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1976 · function

```
bool FAutomationTestBase::CanRunInEnvironment(const FString & TestParams,FString * OutReason,bool * OutWarn) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1976–1981

```
1980 Возвращает true
```

<a id="sym-1224018"></a>

## FAutomationTestBase::TestEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1985 · prototype

```
bool FAutomationTestBase::TestEqual(const TCHAR * What,const int32 Actual,const int32 Expected)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198480)

<a id="sym-1224019"></a>

## FAutomationTestBase::TestEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1986 · prototype

```
bool FAutomationTestBase::TestEqual(const TCHAR * What,const int64 Actual,const int64 Expected)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198481)

<a id="sym-1224020"></a>

## FAutomationTestBase::TestEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1987 · prototype

```
bool FAutomationTestBase::TestEqual(const TCHAR * What,const SIZE_T Actual,const SIZE_T Expected)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198482)

<a id="sym-1224021"></a>

## FAutomationTestBase::TestEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1988 · prototype

```
bool FAutomationTestBase::TestEqual(const TCHAR * What,const float Actual,const float Expected,float Tolerance=UE_KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198483)

<a id="sym-1224022"></a>

## FAutomationTestBase::TestEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1989 · prototype

```
bool FAutomationTestBase::TestEqual(const TCHAR * What,const double Actual,const double Expected,double Tolerance=UE_KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198484)

<a id="sym-1224023"></a>

## FAutomationTestBase::TestEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1990 · prototype

```
bool FAutomationTestBase::TestEqual(const TCHAR * What,const FVector Actual,const FVector Expected,float Tolerance=UE_KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198485)

<a id="sym-1224024"></a>

## FAutomationTestBase::TestEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1991 · prototype

```
bool FAutomationTestBase::TestEqual(const TCHAR * What,const FTransform Actual,const FTransform Expected,float Tolerance=UE_KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198486)

<a id="sym-1224025"></a>

## FAutomationTestBase::TestEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1992 · prototype

```
bool FAutomationTestBase::TestEqual(const TCHAR * What,const FRotator Actual,const FRotator Expected,float Tolerance=UE_KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198487)

<a id="sym-1224026"></a>

## FAutomationTestBase::TestEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1993 · prototype

```
bool FAutomationTestBase::TestEqual(const TCHAR * What,const FColor Actual,const FColor Expected)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198488)

<a id="sym-1224027"></a>

## FAutomationTestBase::TestEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1994 · prototype

```
bool FAutomationTestBase::TestEqual(const TCHAR * What,const FLinearColor Actual,const FLinearColor Expected)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198489)

<a id="sym-1224028"></a>

## FAutomationTestBase::TestEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1995 · prototype

```
bool FAutomationTestBase::TestEqual(const TCHAR * What,const TCHAR * Actual,const TCHAR * Expected)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198490)

<a id="sym-1224029"></a>

## FAutomationTestBase::TestEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1996 · prototype

```
bool FAutomationTestBase::TestEqual(const TCHAR * What,FStringView Actual,FStringView Expected)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198492)

<a id="sym-1224030"></a>

## FAutomationTestBase::TestEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1997 · function

```
bool FAutomationTestBase::TestEqual(const TCHAR * What,const FString & Actual,const FString & Expected)
```

Возвращает результат TestEqual с аргументами What, *Actual, *Expected. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1997–2000

```
1999 Возвращает TestEqual(What, *Actual, *Expected)
```

<a id="sym-1224031"></a>

## FAutomationTestBase::TestEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2001 · prototype

```
bool FAutomationTestBase::TestEqual(const TCHAR * What,FUtf8StringView Actual,FUtf8StringView Expected)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198491)

<a id="sym-1224032"></a>

## FAutomationTestBase::TestEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2002 · prototype

```
bool FAutomationTestBase::TestEqual(const TCHAR * What,const FText Actual,const FText Expected)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198493)

<a id="sym-1224033"></a>

## FAutomationTestBase::TestEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2003 · prototype

```
bool FAutomationTestBase::TestEqual(const TCHAR * What,const FName Actual,const FName Expected)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198494)

<a id="sym-1224034"></a>

## FAutomationTestBase::TestNotEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2004 · prototype

```
bool FAutomationTestBase::TestNotEqual(const TCHAR * What,const TCHAR * Actual,const TCHAR * Expected)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198495)

<a id="sym-1224035"></a>

## FAutomationTestBase::TestNotEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2005 · prototype

```
bool FAutomationTestBase::TestNotEqual(const TCHAR * What,FStringView Actual,FStringView Expected)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198497)

<a id="sym-1224036"></a>

## FAutomationTestBase::TestNotEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2006 · function

```
bool FAutomationTestBase::TestNotEqual(const TCHAR * What,const FString & Actual,const FString & Expected)
```

Возвращает результат TestNotEqual с аргументами What, *Actual, *Expected. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2006–2009

```
2008 Возвращает TestNotEqual(What, *Actual, *Expected)
```

<a id="sym-1224037"></a>

## FAutomationTestBase::TestNotEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2010 · prototype

```
bool FAutomationTestBase::TestNotEqual(const TCHAR * What,FUtf8StringView Actual,FUtf8StringView Expected)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198496)

<a id="sym-1224038"></a>

## FAutomationTestBase::TestNotEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2011 · prototype

```
bool FAutomationTestBase::TestNotEqual(const TCHAR * What,const FText Actual,const FText Expected)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198500)

<a id="sym-1224039"></a>

## FAutomationTestBase::TestNotEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2012 · prototype

```
bool FAutomationTestBase::TestNotEqual(const TCHAR * What,const FName Actual,const FName Expected)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198501)

<a id="sym-1224040"></a>

## FAutomationTestBase::TestEqualSensitive

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2014 · prototype

```
bool FAutomationTestBase::TestEqualSensitive(const TCHAR * What,const TCHAR * Actual,const TCHAR * Expected)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198502)

<a id="sym-1224041"></a>

## FAutomationTestBase::TestEqualSensitive

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2015 · prototype

```
bool FAutomationTestBase::TestEqualSensitive(const TCHAR * What,FStringView Actual,FStringView Expected)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198503)

<a id="sym-1224042"></a>

## FAutomationTestBase::TestEqualSensitive

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2016 · function

```
bool FAutomationTestBase::TestEqualSensitive(const TCHAR * What,const FString & Actual,const FString & Expected)
```

Возвращает результат TestEqualSensitive с аргументами What, *Actual, *Expected. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2016–2019

```
2018 Возвращает TestEqualSensitive(What, *Actual, *Expected)
```

<a id="sym-1224043"></a>

## FAutomationTestBase::TestEqualSensitive

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2020 · prototype

```
bool FAutomationTestBase::TestEqualSensitive(const TCHAR * What,FUtf8StringView Actual,FUtf8StringView Expected)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198504)

<a id="sym-1224044"></a>

## FAutomationTestBase::TestNotEqualSensitive

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2021 · prototype

```
bool FAutomationTestBase::TestNotEqualSensitive(const TCHAR * What,const TCHAR * Actual,const TCHAR * Expected)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198505)

<a id="sym-1224045"></a>

## FAutomationTestBase::TestNotEqualSensitive

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2022 · prototype

```
bool FAutomationTestBase::TestNotEqualSensitive(const TCHAR * What,FStringView Actual,FStringView Expected)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198506)

<a id="sym-1224046"></a>

## FAutomationTestBase::TestNotEqualSensitive

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2023 · function

```
bool FAutomationTestBase::TestNotEqualSensitive(const TCHAR * What,const FString & Actual,const FString & Expected)
```

Возвращает результат TestNotEqualSensitive с аргументами What, *Actual, *Expected. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2023–2026

```
2025 Возвращает TestNotEqualSensitive(What, *Actual, *Expected)
```

<a id="sym-1224047"></a>

## FAutomationTestBase::TestNotEqualSensitive

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2027 · prototype

```
bool FAutomationTestBase::TestNotEqualSensitive(const TCHAR * What,FUtf8StringView Actual,FUtf8StringView Expected)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198507)

<a id="sym-1224048"></a>

## FAutomationTestBase::TestEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2029 · function

```
bool FAutomationTestBase::TestEqual(const FString & What,const int32 Actual,const int32 Expected)
```

Возвращает результат TestEqual с аргументами *What, Actual, Expected. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2029–2032

```
2031 Возвращает TestEqual(*What, Actual, Expected)
```

<a id="sym-1224049"></a>

## FAutomationTestBase::TestEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2034 · function

```
bool FAutomationTestBase::TestEqual(const FString & What,const float Actual,const float Expected,float Tolerance=UE_KINDA_SMALL_NUMBER)
```

Возвращает результат TestEqual с аргументами *What, Actual, Expected, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2034–2037

```
2036 Возвращает TestEqual(*What, Actual, Expected, Tolerance)
```

<a id="sym-1224050"></a>

## FAutomationTestBase::TestEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2039 · function

```
bool FAutomationTestBase::TestEqual(const FString & What,const double Actual,const double Expected,double Tolerance=UE_KINDA_SMALL_NUMBER)
```

Возвращает результат TestEqual с аргументами *What, Actual, Expected, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2039–2042

```
2041 Возвращает TestEqual(*What, Actual, Expected, Tolerance)
```

<a id="sym-1224051"></a>

## FAutomationTestBase::TestEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2044 · function

```
bool FAutomationTestBase::TestEqual(const FString & What,const FVector Actual,const FVector Expected,float Tolerance=UE_KINDA_SMALL_NUMBER)
```

Возвращает результат TestEqual с аргументами *What, Actual, Expected, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2044–2047

```
2046 Возвращает TestEqual(*What, Actual, Expected, Tolerance)
```

<a id="sym-1224052"></a>

## FAutomationTestBase::TestEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2049 · function

```
bool FAutomationTestBase::TestEqual(const FString & What,const FTransform Actual,const FTransform Expected,float Tolerance=UE_KINDA_SMALL_NUMBER)
```

Возвращает результат TestEqual с аргументами *What, Actual, Expected, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2049–2052

```
2051 Возвращает TestEqual(*What, Actual, Expected, Tolerance)
```

<a id="sym-1224053"></a>

## FAutomationTestBase::TestEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2054 · function

```
bool FAutomationTestBase::TestEqual(const FString & What,const FRotator Actual,const FRotator Expected,float Tolerance=UE_KINDA_SMALL_NUMBER)
```

Возвращает результат TestEqual с аргументами *What, Actual, Expected, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2054–2057

```
2056 Возвращает TestEqual(*What, Actual, Expected, Tolerance)
```

<a id="sym-1224054"></a>

## FAutomationTestBase::TestEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2059 · function

```
bool FAutomationTestBase::TestEqual(const FString & What,const FColor Actual,const FColor Expected)
```

Возвращает результат TestEqual с аргументами *What, Actual, Expected. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2059–2062

```
2061 Возвращает TestEqual(*What, Actual, Expected)
```

<a id="sym-1224055"></a>

## FAutomationTestBase::TestEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2064 · function

```
bool FAutomationTestBase::TestEqual(const FString & What,const TCHAR * Actual,const TCHAR * Expected)
```

Возвращает результат TestEqual с аргументами *What, Actual, Expected. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2064–2067

```
2066 Возвращает TestEqual(*What, Actual, Expected)
```

<a id="sym-1224056"></a>

## FAutomationTestBase::TestEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2069 · function

```
bool FAutomationTestBase::TestEqual(const FString & What,FUtf8StringView Actual,FUtf8StringView Expected)
```

Возвращает результат TestEqual с аргументами *What, Actual, Expected. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2069–2072

```
2071 Возвращает TestEqual(*What, Actual, Expected)
```

<a id="sym-1224057"></a>

## FAutomationTestBase::TestEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2074 · function

```
bool FAutomationTestBase::TestEqual(const FString & What,FStringView Actual,FStringView Expected)
```

Возвращает результат TestEqual с аргументами *What, Actual, Expected. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2074–2077

```
2076 Возвращает TestEqual(*What, Actual, Expected)
```

<a id="sym-1224058"></a>

## FAutomationTestBase::TestEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2079 · function

```
bool FAutomationTestBase::TestEqual(const FString & What,FStringView Actual,FUtf8StringView Expected)
```

AST · строки 2079–2084

```
2082 Объявляет — FString Tmp(Expected);
2083 Возвращает TestEqual(*What, Actual, Tmp)
```

<a id="sym-1224059"></a>

## FAutomationTestBase::TestEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2086 · function

```
bool FAutomationTestBase::TestEqual(const FString & What,FUtf8StringView Actual,FStringView Expected)
```

AST · строки 2086–2091

```
2089 Объявляет — FString Tmp(Actual);
2090 Возвращает TestEqual(*What, Tmp, Expected)
```

<a id="sym-1224060"></a>

## FAutomationTestBase::TestEqualSensitive

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2093 · function

```
bool FAutomationTestBase::TestEqualSensitive(const FString & What,const TCHAR * Actual,const TCHAR * Expected)
```

Возвращает результат TestEqualSensitive с аргументами *What, Actual, Expected. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2093–2096

```
2095 Возвращает TestEqualSensitive(*What, Actual, Expected)
```

<a id="sym-1224061"></a>

## FAutomationTestBase::TestEqualSensitive

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2098 · function

```
bool FAutomationTestBase::TestEqualSensitive(const FString & What,FUtf8StringView Actual,FUtf8StringView Expected)
```

Возвращает результат TestEqualSensitive с аргументами *What, Actual, Expected. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2098–2101

```
2100 Возвращает TestEqualSensitive(*What, Actual, Expected)
```

<a id="sym-1224062"></a>

## FAutomationTestBase::TestEqualSensitive

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2103 · function

```
bool FAutomationTestBase::TestEqualSensitive(const FString & What,FStringView Actual,FStringView Expected)
```

Возвращает результат TestEqualSensitive с аргументами *What, Actual, Expected. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2103–2106

```
2105 Возвращает TestEqualSensitive(*What, Actual, Expected)
```

<a id="sym-1224063"></a>

## FAutomationTestBase::TestEqualSensitive

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2108 · function

```
bool FAutomationTestBase::TestEqualSensitive(const FString & What,FStringView Actual,FUtf8StringView Expected)
```

AST · строки 2108–2113

```
2111 Объявляет — FString Tmp(Expected);
2112 Возвращает TestEqualSensitive(*What, Actual, Tmp)
```

<a id="sym-1224064"></a>

## FAutomationTestBase::TestEqualSensitive

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2115 · function

```
bool FAutomationTestBase::TestEqualSensitive(const FString & What,FUtf8StringView Actual,FStringView Expected)
```

AST · строки 2115–2120

```
2118 Объявляет — FString Tmp(Actual);
2119 Возвращает TestEqualSensitive(*What, Tmp, Expected)
```

<a id="sym-1224065"></a>

## FAutomationTestBase::TestNotEqualSensitive

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2122 · function

```
bool FAutomationTestBase::TestNotEqualSensitive(const FString & What,const TCHAR * Actual,const TCHAR * Expected)
```

Возвращает результат TestNotEqualSensitive с аргументами *What, Actual, Expected. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2122–2125

```
2124 Возвращает TestNotEqualSensitive(*What, Actual, Expected)
```

<a id="sym-1224066"></a>

## FAutomationTestBase::TestNotEqualSensitive

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2127 · function

```
bool FAutomationTestBase::TestNotEqualSensitive(const FString & What,FUtf8StringView Actual,FUtf8StringView Expected)
```

Возвращает результат TestNotEqualSensitive с аргументами *What, Actual, Expected. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2127–2130

```
2129 Возвращает TestNotEqualSensitive(*What, Actual, Expected)
```

<a id="sym-1224067"></a>

## FAutomationTestBase::TestNotEqualSensitive

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2132 · function

```
bool FAutomationTestBase::TestNotEqualSensitive(const FString & What,FStringView Actual,FStringView Expected)
```

Возвращает результат TestNotEqualSensitive с аргументами *What, Actual, Expected. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2132–2135

```
2134 Возвращает TestNotEqualSensitive(*What, Actual, Expected)
```

<a id="sym-1224068"></a>

## FAutomationTestBase::TestNotEqualSensitive

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2137 · function

```
bool FAutomationTestBase::TestNotEqualSensitive(const FString & What,FStringView Actual,FUtf8StringView Expected)
```

AST · строки 2137–2142

```
2140 Объявляет — FString Tmp(Expected);
2141 Возвращает TestNotEqualSensitive(*What, Actual, Tmp)
```

<a id="sym-1224069"></a>

## FAutomationTestBase::TestNotEqualSensitive

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2144 · function

```
bool FAutomationTestBase::TestNotEqualSensitive(const FString & What,FUtf8StringView Actual,FStringView Expected)
```

AST · строки 2144–2149

```
2147 Объявляет — FString Tmp(Actual);
2148 Возвращает TestNotEqualSensitive(*What, Tmp, Expected)
```

<a id="sym-1224070"></a>

## FAutomationTestBase::FHasToString::Requires

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2154 · prototype

```
decltype(InElem.ToString ()) FAutomationTestBase::FHasToString::Requires(ValueType & InElem)
```

Реализация для этой записи пока не установлена.

<a id="sym-1224071"></a>

## FAutomationTestBase::ReportError

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2158 · function

```
void FAutomationTestBase::ReportError(const TCHAR * What,const ValueType & Actual,const ValueType & Expected)
```

AST · строки 2158–2168

```
2160 Если (TModels_V<FHasToString, ValueType>)
2162   Вызывает ReportError(What, *Actual.ToString(), *Expected.ToString())
2164 Иначе
2166   Вызывает AddError(FString::Printf(TEXT("%s: The two values are not equal."), What))
```

<a id="sym-1224072"></a>

## FAutomationTestBase::ReportError

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2171 · function

```
void FAutomationTestBase::ReportError(const TCHAR * What,const FString & Actual,const FString & Expected)
```

AST · строки 2171–2174

```
2173 Вызывает AddError(FString::Printf(TEXT("%s: The two values are not equal (actual=%s, expected=%s)."), What, *Actual, *Expected))
```

<a id="sym-1224073"></a>

## FAutomationTestBase::TestEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2186 · function

```
bool FAutomationTestBase::TestEqual(const TCHAR * What,const ValueType & Actual,const ValueType & Expected)
```

AST · строки 2186–2194

```
2188 Если (Actual != Expected)
2190   Вызывает ReportError(What, Actual, Expected)
2191   Возвращает false
2193 Возвращает true
```

<a id="sym-1224074"></a>

## FAutomationTestBase::TestEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2197 · function

```
bool FAutomationTestBase::TestEqual(const FString & What,const ValueType & Actual,const ValueType & Expected)
```

Возвращает результат TestEqual с аргументами *What, Actual, Expected. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2197–2200

```
2199 Возвращает TestEqual(*What, Actual, Expected)
```

<a id="sym-1224075"></a>

## FAutomationTestBase::TestNearlyEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2202 · prototype

```
bool FAutomationTestBase::TestNearlyEqual(const TCHAR * What,const float Actual,const float Expected,float Tolerance=UE_KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198508)

<a id="sym-1224076"></a>

## FAutomationTestBase::TestNearlyEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2203 · prototype

```
bool FAutomationTestBase::TestNearlyEqual(const TCHAR * What,const double Actual,const double Expected,double Tolerance=UE_KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198509)

<a id="sym-1224077"></a>

## FAutomationTestBase::TestNearlyEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2204 · prototype

```
bool FAutomationTestBase::TestNearlyEqual(const TCHAR * What,const FVector Actual,const FVector Expected,float Tolerance=UE_KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198510)

<a id="sym-1224078"></a>

## FAutomationTestBase::TestNearlyEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2205 · prototype

```
bool FAutomationTestBase::TestNearlyEqual(const TCHAR * What,const FTransform Actual,const FTransform Expected,float Tolerance=UE_KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198511)

<a id="sym-1224079"></a>

## FAutomationTestBase::TestNearlyEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2206 · prototype

```
bool FAutomationTestBase::TestNearlyEqual(const TCHAR * What,const FRotator Actual,const FRotator Expected,float Tolerance=UE_KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198512)

<a id="sym-1224080"></a>

## FAutomationTestBase::TestNearlyEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2208 · function

```
bool FAutomationTestBase::TestNearlyEqual(const FString & What,const float Actual,const float Expected,float Tolerance=UE_KINDA_SMALL_NUMBER)
```

Возвращает результат TestNearlyEqual с аргументами *What, Actual, Expected, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2208–2211

```
2210 Возвращает TestNearlyEqual(*What, Actual, Expected, Tolerance)
```

<a id="sym-1224081"></a>

## FAutomationTestBase::TestNearlyEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2213 · function

```
bool FAutomationTestBase::TestNearlyEqual(const FString & What,const double Actual,const double Expected,double Tolerance=UE_KINDA_SMALL_NUMBER)
```

Возвращает результат TestNearlyEqual с аргументами *What, Actual, Expected, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2213–2216

```
2215 Возвращает TestNearlyEqual(*What, Actual, Expected, Tolerance)
```

<a id="sym-1224082"></a>

## FAutomationTestBase::TestNearlyEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2218 · function

```
bool FAutomationTestBase::TestNearlyEqual(const FString & What,const FVector Actual,const FVector Expected,float Tolerance=UE_KINDA_SMALL_NUMBER)
```

Возвращает результат TestNearlyEqual с аргументами *What, Actual, Expected, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2218–2221

```
2220 Возвращает TestNearlyEqual(*What, Actual, Expected, Tolerance)
```

<a id="sym-1224083"></a>

## FAutomationTestBase::TestNearlyEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2223 · function

```
bool FAutomationTestBase::TestNearlyEqual(const FString & What,const FTransform Actual,const FTransform Expected,float Tolerance=UE_KINDA_SMALL_NUMBER)
```

Возвращает результат TestNearlyEqual с аргументами *What, Actual, Expected, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2223–2226

```
2225 Возвращает TestNearlyEqual(*What, Actual, Expected, Tolerance)
```

<a id="sym-1224084"></a>

## FAutomationTestBase::TestNearlyEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2228 · function

```
bool FAutomationTestBase::TestNearlyEqual(const FString & What,const FRotator Actual,const FRotator Expected,float Tolerance=UE_KINDA_SMALL_NUMBER)
```

Возвращает результат TestNearlyEqual с аргументами *What, Actual, Expected, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2228–2231

```
2230 Возвращает TestNearlyEqual(*What, Actual, Expected, Tolerance)
```

<a id="sym-1224085"></a>

## FAutomationTestBase::TestLessThan

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2233 · prototype

```
bool FAutomationTestBase::TestLessThan(const TCHAR * What,const int32 Actual,const int32 Expected)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198513)

<a id="sym-1224086"></a>

## FAutomationTestBase::TestLessThan

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2234 · prototype

```
bool FAutomationTestBase::TestLessThan(const TCHAR * What,const int64 Actual,const int64 Expected)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198514)

<a id="sym-1224087"></a>

## FAutomationTestBase::TestGreaterThan

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2235 · prototype

```
bool FAutomationTestBase::TestGreaterThan(const TCHAR * What,const int32 Actual,const int32 Expected)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198515)

<a id="sym-1224088"></a>

## FAutomationTestBase::TestGreaterThan

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2236 · prototype

```
bool FAutomationTestBase::TestGreaterThan(const TCHAR * What,const int64 Actual,const int64 Expected)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198516)

<a id="sym-1224089"></a>

## FAutomationTestBase::TestLessEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2237 · prototype

```
bool FAutomationTestBase::TestLessEqual(const TCHAR * What,const int32 Actual,const int32 Expected)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198517)

<a id="sym-1224090"></a>

## FAutomationTestBase::TestLessEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2238 · prototype

```
bool FAutomationTestBase::TestLessEqual(const TCHAR * What,const int64 Actual,const int64 Expected)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198518)

<a id="sym-1224091"></a>

## FAutomationTestBase::TestGreaterEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2239 · prototype

```
bool FAutomationTestBase::TestGreaterEqual(const TCHAR * What,const int32 Actual,const int32 Expected)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198519)

<a id="sym-1224092"></a>

## FAutomationTestBase::TestGreaterEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2240 · prototype

```
bool FAutomationTestBase::TestGreaterEqual(const TCHAR * What,const int64 Actual,const int64 Expected)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198520)

<a id="sym-1224093"></a>

## FAutomationTestBase::TestLessThan

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2241 · prototype

```
bool FAutomationTestBase::TestLessThan(const TCHAR * What,const SIZE_T Actual,const SIZE_T Expected)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198521)

<a id="sym-1224094"></a>

## FAutomationTestBase::TestGreaterThan

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2242 · prototype

```
bool FAutomationTestBase::TestGreaterThan(const TCHAR * What,const SIZE_T Actual,const SIZE_T Expected)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198522)

<a id="sym-1224095"></a>

## FAutomationTestBase::TestLessEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2243 · prototype

```
bool FAutomationTestBase::TestLessEqual(const TCHAR * What,const SIZE_T Actual,const SIZE_T Expected)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198523)

<a id="sym-1224096"></a>

## FAutomationTestBase::TestGreaterEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2244 · prototype

```
bool FAutomationTestBase::TestGreaterEqual(const TCHAR * What,const SIZE_T Actual,const SIZE_T Expected)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198524)

<a id="sym-1224097"></a>

## FAutomationTestBase::TestLessThan

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2245 · prototype

```
bool FAutomationTestBase::TestLessThan(const TCHAR * What,const float Actual,const float Expected,float Tolerance=UE_KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198525)

<a id="sym-1224098"></a>

## FAutomationTestBase::TestLessThan

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2246 · prototype

```
bool FAutomationTestBase::TestLessThan(const TCHAR * What,const double Actual,const double Expected,double Tolerance=UE_KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198526)

<a id="sym-1224099"></a>

## FAutomationTestBase::TestGreaterThan

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2247 · prototype

```
bool FAutomationTestBase::TestGreaterThan(const TCHAR * What,const float Actual,const float Expected,float Tolerance=UE_KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198527)

<a id="sym-1224100"></a>

## FAutomationTestBase::TestGreaterThan

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2248 · prototype

```
bool FAutomationTestBase::TestGreaterThan(const TCHAR * What,const double Actual,const double Expected,double Tolerance=UE_KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198528)

<a id="sym-1224101"></a>

## FAutomationTestBase::TestLessEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2249 · prototype

```
bool FAutomationTestBase::TestLessEqual(const TCHAR * What,const float Actual,const float Expected,float Tolerance=UE_KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198529)

<a id="sym-1224102"></a>

## FAutomationTestBase::TestLessEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2250 · prototype

```
bool FAutomationTestBase::TestLessEqual(const TCHAR * What,const double Actual,const double Expected,double Tolerance=UE_KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198530)

<a id="sym-1224103"></a>

## FAutomationTestBase::TestGreaterEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2251 · prototype

```
bool FAutomationTestBase::TestGreaterEqual(const TCHAR * What,const float Actual,const float Expected,float Tolerance=UE_KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198531)

<a id="sym-1224104"></a>

## FAutomationTestBase::TestGreaterEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2252 · prototype

```
bool FAutomationTestBase::TestGreaterEqual(const TCHAR * What,const double Actual,const double Expected,double Tolerance=UE_KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198532)

<a id="sym-1224105"></a>

## FAutomationTestBase::TestLessThan

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2254 · function

```
bool FAutomationTestBase::TestLessThan(const FString & What,const int32 Actual,const int32 Expected)
```

Возвращает результат TestLessThan с аргументами *What, Actual, Expected. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2254–2257

```
2256 Возвращает TestLessThan(*What, Actual, Expected)
```

<a id="sym-1224106"></a>

## FAutomationTestBase::TestLessThan

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2259 · function

```
bool FAutomationTestBase::TestLessThan(const FString & What,const int64 Actual,const int64 Expected)
```

Возвращает результат TestLessThan с аргументами *What, Actual, Expected. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2259–2262

```
2261 Возвращает TestLessThan(*What, Actual, Expected)
```

<a id="sym-1224107"></a>

## FAutomationTestBase::TestGreaterThan

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2264 · function

```
bool FAutomationTestBase::TestGreaterThan(const FString & What,const int32 Actual,const int32 Expected)
```

Возвращает результат TestGreaterThan с аргументами *What, Actual, Expected. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2264–2267

```
2266 Возвращает TestGreaterThan(*What, Actual, Expected)
```

<a id="sym-1224108"></a>

## FAutomationTestBase::TestGreaterThan

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2269 · function

```
bool FAutomationTestBase::TestGreaterThan(const FString & What,const int64 Actual,const int64 Expected)
```

Возвращает результат TestGreaterThan с аргументами *What, Actual, Expected. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2269–2272

```
2271 Возвращает TestGreaterThan(*What, Actual, Expected)
```

<a id="sym-1224109"></a>

## FAutomationTestBase::TestLessEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2274 · function

```
bool FAutomationTestBase::TestLessEqual(const FString & What,const int32 Actual,const int32 Expected)
```

Возвращает результат TestLessEqual с аргументами *What, Actual, Expected. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2274–2277

```
2276 Возвращает TestLessEqual(*What, Actual, Expected)
```

<a id="sym-1224110"></a>

## FAutomationTestBase::TestLessEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2279 · function

```
bool FAutomationTestBase::TestLessEqual(const FString & What,const int64 Actual,const int64 Expected)
```

Возвращает результат TestLessEqual с аргументами *What, Actual, Expected. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2279–2282

```
2281 Возвращает TestLessEqual(*What, Actual, Expected)
```

<a id="sym-1224111"></a>

## FAutomationTestBase::TestGreaterEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2284 · function

```
bool FAutomationTestBase::TestGreaterEqual(const FString & What,const int32 Actual,const int32 Expected)
```

Возвращает результат TestGreaterEqual с аргументами *What, Actual, Expected. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2284–2287

```
2286 Возвращает TestGreaterEqual(*What, Actual, Expected)
```

<a id="sym-1224112"></a>

## FAutomationTestBase::TestGreaterEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2289 · function

```
bool FAutomationTestBase::TestGreaterEqual(const FString & What,const int64 Actual,const int64 Expected)
```

Возвращает результат TestGreaterEqual с аргументами *What, Actual, Expected. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2289–2292

```
2291 Возвращает TestGreaterEqual(*What, Actual, Expected)
```

<a id="sym-1224113"></a>

## FAutomationTestBase::TestLessThan

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2294 · function

```
bool FAutomationTestBase::TestLessThan(const FString & What,const float Actual,const float Expected,float Tolerance=UE_KINDA_SMALL_NUMBER)
```

Возвращает результат TestLessThan с аргументами *What, Actual, Expected, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2294–2297

```
2296 Возвращает TestLessThan(*What, Actual, Expected, Tolerance)
```

<a id="sym-1224114"></a>

## FAutomationTestBase::TestLessThan

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2299 · function

```
bool FAutomationTestBase::TestLessThan(const FString & What,const double Actual,const double Expected,double Tolerance=UE_KINDA_SMALL_NUMBER)
```

Возвращает результат TestLessThan с аргументами *What, Actual, Expected, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2299–2302

```
2301 Возвращает TestLessThan(*What, Actual, Expected, Tolerance)
```

<a id="sym-1224115"></a>

## FAutomationTestBase::TestGreaterThan

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2304 · function

```
bool FAutomationTestBase::TestGreaterThan(const FString & What,const float Actual,const float Expected,float Tolerance=UE_KINDA_SMALL_NUMBER)
```

Возвращает результат TestGreaterThan с аргументами *What, Actual, Expected, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2304–2307

```
2306 Возвращает TestGreaterThan(*What, Actual, Expected, Tolerance)
```

<a id="sym-1224116"></a>

## FAutomationTestBase::TestGreaterThan

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2309 · function

```
bool FAutomationTestBase::TestGreaterThan(const FString & What,const double Actual,const double Expected,double Tolerance=UE_KINDA_SMALL_NUMBER)
```

Возвращает результат TestGreaterThan с аргументами *What, Actual, Expected, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2309–2312

```
2311 Возвращает TestGreaterThan(*What, Actual, Expected, Tolerance)
```

<a id="sym-1224117"></a>

## FAutomationTestBase::TestLessEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2314 · function

```
bool FAutomationTestBase::TestLessEqual(const FString & What,const float Actual,const float Expected,float Tolerance=UE_KINDA_SMALL_NUMBER)
```

Возвращает результат TestLessEqual с аргументами *What, Actual, Expected, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2314–2317

```
2316 Возвращает TestLessEqual(*What, Actual, Expected, Tolerance)
```

<a id="sym-1224118"></a>

## FAutomationTestBase::TestLessEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2319 · function

```
bool FAutomationTestBase::TestLessEqual(const FString & What,const double Actual,const double Expected,double Tolerance=UE_KINDA_SMALL_NUMBER)
```

Возвращает результат TestLessEqual с аргументами *What, Actual, Expected, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2319–2322

```
2321 Возвращает TestLessEqual(*What, Actual, Expected, Tolerance)
```

<a id="sym-1224119"></a>

## FAutomationTestBase::TestGreaterEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2324 · function

```
bool FAutomationTestBase::TestGreaterEqual(const FString & What,const float Actual,const float Expected,float Tolerance=UE_KINDA_SMALL_NUMBER)
```

Возвращает результат TestGreaterEqual с аргументами *What, Actual, Expected, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2324–2327

```
2326 Возвращает TestGreaterEqual(*What, Actual, Expected, Tolerance)
```

<a id="sym-1224120"></a>

## FAutomationTestBase::TestGreaterEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2329 · function

```
bool FAutomationTestBase::TestGreaterEqual(const FString & What,const double Actual,const double Expected,double Tolerance=UE_KINDA_SMALL_NUMBER)
```

Возвращает результат TestGreaterEqual с аргументами *What, Actual, Expected, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2329–2332

```
2331 Возвращает TestGreaterEqual(*What, Actual, Expected, Tolerance)
```

<a id="sym-1224121"></a>

## FAutomationTestBase::TestBetweenExclusive

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2334 · prototype

```
bool FAutomationTestBase::TestBetweenExclusive(const TCHAR * What,const int32 Actual,const int32 ExpectedLow,const int32 ExpectedHigh)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198533)

<a id="sym-1224122"></a>

## FAutomationTestBase::TestBetweenExclusive

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2335 · prototype

```
bool FAutomationTestBase::TestBetweenExclusive(const TCHAR * What,const int64 Actual,const int64 ExpectedLow,const int64 ExpectedHigh)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198534)

<a id="sym-1224123"></a>

## FAutomationTestBase::TestBetweenInclusive

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2336 · prototype

```
bool FAutomationTestBase::TestBetweenInclusive(const TCHAR * What,const int32 Actual,const int32 ExpectedLow,const int32 ExpectedHigh)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198535)

<a id="sym-1224124"></a>

## FAutomationTestBase::TestBetweenInclusive

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2337 · prototype

```
bool FAutomationTestBase::TestBetweenInclusive(const TCHAR * What,const int64 Actual,const int64 ExpectedLow,const int64 ExpectedHigh)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198536)

<a id="sym-1224125"></a>

## FAutomationTestBase::TestBetweenExclusive

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2339 · function

```
bool FAutomationTestBase::TestBetweenExclusive(const FString & What,const int32 Actual,const int32 ExpectedLow,const int32 ExpectedHigh)
```

Возвращает результат TestBetweenExclusive с аргументами *What, Actual, ExpectedLow, ExpectedHigh. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2339–2342

```
2341 Возвращает TestBetweenExclusive(*What, Actual, ExpectedLow, ExpectedHigh)
```

<a id="sym-1224126"></a>

## FAutomationTestBase::TestBetweenExclusive

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2344 · function

```
bool FAutomationTestBase::TestBetweenExclusive(const FString & What,const int64 Actual,const int64 ExpectedLow,const int64 ExpectedHigh)
```

Возвращает результат TestBetweenExclusive с аргументами *What, Actual, ExpectedLow, ExpectedHigh. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2344–2347

```
2346 Возвращает TestBetweenExclusive(*What, Actual, ExpectedLow, ExpectedHigh)
```

<a id="sym-1224127"></a>

## FAutomationTestBase::TestBetweenInclusive

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2349 · function

```
bool FAutomationTestBase::TestBetweenInclusive(const FString & What,const int32 Actual,const int32 ExpectedLow,const int32 ExpectedHigh)
```

Возвращает результат TestBetweenInclusive с аргументами *What, Actual, ExpectedLow, ExpectedHigh. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2349–2352

```
2351 Возвращает TestBetweenInclusive(*What, Actual, ExpectedLow, ExpectedHigh)
```

<a id="sym-1224128"></a>

## FAutomationTestBase::TestBetweenInclusive

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2354 · function

```
bool FAutomationTestBase::TestBetweenInclusive(const FString & What,const int64 Actual,const int64 ExpectedLow,const int64 ExpectedHigh)
```

Возвращает результат TestBetweenInclusive с аргументами *What, Actual, ExpectedLow, ExpectedHigh. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2354–2357

```
2356 Возвращает TestBetweenInclusive(*What, Actual, ExpectedLow, ExpectedHigh)
```

<a id="sym-1224129"></a>

## FAutomationTestBase::TestFalse

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2367 · prototype

```
bool FAutomationTestBase::TestFalse(const TCHAR * What,bool Value)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198537)

Комментарий исходника

```
Logs an error if the specified Boolean value is not false.

@param What - Description text for the test.
@param Value - The value to test.

@see TestTrue
```

<a id="sym-1224130"></a>

## FAutomationTestBase::TestFalse

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2369 · function

```
bool FAutomationTestBase::TestFalse(const FString & What,bool Value)
```

Возвращает результат TestFalse с аргументами *What, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2369–2372

```
2371 Возвращает TestFalse(*What, Value)
```

<a id="sym-1224131"></a>

## FAutomationTestBase::TestInvalid

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2386 · function

```
bool FAutomationTestBase::TestInvalid(const TCHAR * Description,const ValueType & Value)
```

AST · строки 2386–2394

```
2388 Если (Value.IsValid())
2390   Вызывает AddError(FString::Printf(TEXT("%s: The value is valid (.IsValid() returned true)."), Description))
2391   Возвращает false
2393 Возвращает true
```

<a id="sym-1224132"></a>

## FAutomationTestBase::TestInvalid

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2397 · function

```
bool FAutomationTestBase::TestInvalid(const FString & Description,const ValueType & Value)
```

Возвращает результат TestInvalid с аргументами *Description, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2397–2400

```
2399 Возвращает TestInvalid(*Description, Value)
```

<a id="sym-1224133"></a>

## FAutomationTestBase::TestNotEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2412 · function

```
bool FAutomationTestBase::TestNotEqual(const TCHAR * Description,const ValueType & Actual,const ValueType & Expected)
```

AST · строки 2412–2420

```
2414 Если (Actual == Expected)
2416   Вызывает AddError(FString::Printf(TEXT("%s: The two values are equal."), Description))
2417   Возвращает false
2419 Возвращает true
```

<a id="sym-1224134"></a>

## FAutomationTestBase::TestNotEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2422 · function

```
bool FAutomationTestBase::TestNotEqual(const FString & Description,const ValueType & Actual,const ValueType & Expected)
```

Возвращает результат TestNotEqual с аргументами *Description, Actual, Expected. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2422–2425

```
2424 Возвращает TestNotEqual(*Description, Actual, Expected)
```

<a id="sym-1224135"></a>

## FAutomationTestBase::TestNotEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2427 · prototype

```
bool FAutomationTestBase::TestNotEqual(const TCHAR * What,const float Actual,const float Expected,float Tolerance=UE_KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198498)

<a id="sym-1224136"></a>

## FAutomationTestBase::TestNotEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2428 · prototype

```
bool FAutomationTestBase::TestNotEqual(const TCHAR * What,const double Actual,const double Expected,double Tolerance=UE_KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198499)

<a id="sym-1224137"></a>

## FAutomationTestBase::TestNotEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2430 · function

```
bool FAutomationTestBase::TestNotEqual(const FString & What,const float Actual,const float Expected,float Tolerance=UE_KINDA_SMALL_NUMBER)
```

Возвращает результат TestNotEqual с аргументами *What, Actual, Expected, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2430–2433

```
2432 Возвращает TestNotEqual(*What, Actual, Expected, Tolerance)
```

<a id="sym-1224138"></a>

## FAutomationTestBase::TestNotEqual

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2435 · function

```
bool FAutomationTestBase::TestNotEqual(const FString & What,const double Actual,const double Expected,double Tolerance=UE_KINDA_SMALL_NUMBER)
```

Возвращает результат TestNotEqual с аргументами *What, Actual, Expected, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2435–2438

```
2437 Возвращает TestNotEqual(*What, Actual, Expected, Tolerance)
```

<a id="sym-1224139"></a>

## FAutomationTestBase::TestNotNull

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2449 · function

```
bool FAutomationTestBase::TestNotNull(const TCHAR * What,const ValueType * Pointer)
```

AST · строки 2449–2457

```
2451 Если (Pointer == nullptr)
2453   Вызывает AddError(FString::Printf(TEXT("Expected '%s' to be not null."), What))
2454   Возвращает false
2456 Возвращает true
```

<a id="sym-1224140"></a>

## FAutomationTestBase::TestNotNull

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2459 · function

```
bool FAutomationTestBase::TestNotNull(const FString & What,const ValueType * Pointer)
```

Возвращает результат TestNotNull с аргументами *What, Pointer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2459–2462

```
2461 Возвращает TestNotNull(*What, Pointer)
```

<a id="sym-1224141"></a>

## FAutomationTestBase::TestNotSame

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2474 · function

```
bool FAutomationTestBase::TestNotSame(const TCHAR * Description,const ValueType & Actual,const ValueType & Expected)
```

AST · строки 2474–2482

```
2476 Если (&Actual == &Expected)
2478   Вызывает AddError(FString::Printf(TEXT("%s: The two values are the same."), Description))
2479   Возвращает false
2481 Возвращает true
```

<a id="sym-1224142"></a>

## FAutomationTestBase::TestNotSame

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2484 · function

```
bool FAutomationTestBase::TestNotSame(const FString & Description,const ValueType & Actual,const ValueType & Expected)
```

Возвращает результат TestNotSame с аргументами *Description, Actual, Expected. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2484–2487

```
2486 Возвращает TestNotSame(*Description, Actual, Expected)
```

<a id="sym-1224143"></a>

## FAutomationTestBase::TestNotSamePtr

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2499 · function

```
bool FAutomationTestBase::TestNotSamePtr(const TCHAR * Description,const ValueType * Actual,const ValueType * Expected)
```

AST · строки 2499–2515

```
2501 Если (nullptr == Actual)
2503   Вызывает AddWarning(FString::Printf(TEXT("%s: Actual value is nullptr."), Description))
2505 Если (nullptr == Expected)
2507   Вызывает AddWarning(FString::Printf(TEXT("%s: Expected value is nullptr, which may be unintended. If intentional consider instead using TestNotNull()."), Description))
2509 Если (Actual == Expected)
2511   Вызывает AddError(FString::Printf(TEXT("%s: The two pointers are the same."), Description))
2512   Возвращает false
2514 Возвращает true
```

<a id="sym-1224144"></a>

## FAutomationTestBase::TestNotSamePtr

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2517 · function

```
bool FAutomationTestBase::TestNotSamePtr(const FString & Description,const ValueType * Actual,const ValueType * Expected)
```

Возвращает результат TestNotSamePtr с аргументами *Description, Actual, Expected. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2517–2520

```
2519 Возвращает TestNotSamePtr(*Description, Actual, Expected)
```

<a id="sym-1224145"></a>

## FAutomationTestBase::TestNull

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2530 · prototype

```
bool FAutomationTestBase::TestNull(const TCHAR * What,const void * Pointer)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198539)

Комментарий исходника

```
Logs an error if the specified pointer is not NULL.

@param Description - Description text for the test.
@param Pointer - The pointer to test.

@see TestNotNull
```

<a id="sym-1224146"></a>

## FAutomationTestBase::TestNull

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2532 · function

```
bool FAutomationTestBase::TestNull(const FString & What,const void * Pointer)
```

Возвращает результат TestNull с аргументами *What, Pointer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2532–2535

```
2534 Возвращает TestNull(*What, Pointer)
```

<a id="sym-1224147"></a>

## FAutomationTestBase::TestSame

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2547 · function

```
bool FAutomationTestBase::TestSame(const TCHAR * Description,const ValueType & Actual,const ValueType & Expected)
```

AST · строки 2547–2555

```
2549 Если (&Actual != &Expected)
2551   Вызывает AddError(FString::Printf(TEXT("%s: The two values are not the same."), Description))
2552   Возвращает false
2554 Возвращает true
```

<a id="sym-1224148"></a>

## FAutomationTestBase::TestSame

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2557 · function

```
bool FAutomationTestBase::TestSame(const FString & Description,const ValueType & Actual,const ValueType & Expected)
```

Возвращает результат TestSame с аргументами *Description, Actual, Expected. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2557–2560

```
2559 Возвращает TestSame(*Description, Actual, Expected)
```

<a id="sym-1224149"></a>

## FAutomationTestBase::TestSamePtr

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2572 · function

```
bool FAutomationTestBase::TestSamePtr(const TCHAR * Description,const ValueType * Actual,const ValueType * Expected)
```

AST · строки 2572–2588

```
2574 Если (nullptr == Actual)
2576   Вызывает AddWarning(FString::Printf(TEXT("%s: Actual value is nullptr."), Description))
2578 Если (nullptr == Expected)
2580   Вызывает AddWarning(FString::Printf(TEXT("%s: Expected value is nullptr, which may be unintended. If intentional consider instead using TestNull()."), Description))
2582 Если (Actual != Expected)
2584   Вызывает AddError(FString::Printf(TEXT("%s: The two pointers are not the same."), Description))
2585   Возвращает false
2587 Возвращает true
```

<a id="sym-1224150"></a>

## FAutomationTestBase::TestSamePtr

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2590 · function

```
bool FAutomationTestBase::TestSamePtr(const FString & Description,const ValueType * Actual,const ValueType * Expected)
```

Возвращает результат TestSamePtr с аргументами *Description, Actual, Expected. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2590–2593

```
2592 Возвращает TestSamePtr(*Description, Actual, Expected)
```

<a id="sym-1224151"></a>

## FAutomationTestBase::TestTrue

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2603 · prototype

```
bool FAutomationTestBase::TestTrue(const TCHAR * What,bool Value)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198538)

Комментарий исходника

```
Logs an error if the specified Boolean value is not true.

@param Description - Description text for the test.
@param Value - The value to test.

@see TestFalse
```

<a id="sym-1224152"></a>

## FAutomationTestBase::TestTrue

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2605 · function

```
bool FAutomationTestBase::TestTrue(const FString & What,bool Value)
```

Возвращает результат TestTrue с аргументами *What, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2605–2608

```
2607 Возвращает TestTrue(*What, Value)
```

<a id="sym-1224153"></a>

## FAutomationTestBase::TestValid

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2622 · function

```
bool FAutomationTestBase::TestValid(const TCHAR * Description,const ValueType & Value)
```

AST · строки 2622–2630

```
2624 Если (!Value.IsValid())
2626   Вызывает AddError(FString::Printf(TEXT("%s: The value is not valid (.IsValid() returned false)."), Description))
2627   Возвращает false
2629 Возвращает true
```

<a id="sym-1224154"></a>

## FAutomationTestBase::TestValid

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2633 · function

```
bool FAutomationTestBase::TestValid(const FString & Description,const ValueType & Value)
```

Возвращает результат TestValid с аргументами *Description, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2633–2636

```
2635 Возвращает TestValid(*Description, Value)
```

<a id="sym-1224155"></a>

## FAutomationTestBase::GetTests

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2645 · prototype

```
void FAutomationTestBase::GetTests(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands) const
```

Явное объявление · строки 2645–2645

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1224156"></a>

## FAutomationTestBase::RunTest

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2653 · prototype

```
bool FAutomationTestBase::RunTest(const FString & Parameters)
```

Явное объявление · строки 2653–2653

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1224157"></a>

## FAutomationTestBase::SetTestContext

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2656 · function

```
void FAutomationTestBase::SetTestContext(FString Context)
```

Выполняет присваивание TestParameterContext из Context. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2656–2656

```
2656 Записывает в TestParameterContext значение Context
```

<a id="sym-1224158"></a>

## FAutomationTestBase::ExtractAutomationTestFlags

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2659 · prototype

```
EAutomationTestFlags FAutomationTestBase::ExtractAutomationTestFlags(FString InTagNotation)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198476)

Комментарий исходника

```
Extracts a combined EAutomationTestFlags value from a string representation using tag notation "[Filter_1]...[Filter_n][Tag_1]...[Tag_m]"
```

<a id="sym-1224159"></a>

## FAutomationTestBase::IsExpectedMessage

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2691 · prototype

```
bool FAutomationTestBase::IsExpectedMessage(const FString & Message,const ELogVerbosity::Type & Verbosity=ELogVerbosity::All)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198540)

Комментарий исходника

```
Returns whether this test has defined any expected log messages matching the given message.
If a match is found, the expected message definition increments it actual occurrence count.

@return true if this message matches any of the expected messages
```

<a id="sym-1224160"></a>

## FAutomationTestBase::InternalSetSuccessState

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2698 · prototype

```
void FAutomationTestBase::InternalSetSuccessState(bool bSuccessful)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198462)

Комментарий исходника

```
Sets whether the test has succeeded or not

@param	bSuccessful	true to mark the test successful, false to mark the test as failed
```

<a id="sym-1224161"></a>

## FAutomationTestBase::GetStringValueToDisplay

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2705 · prototype

```
FString FAutomationTestBase::GetStringValueToDisplay(FStringView Value) const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198463)

Комментарий исходника

```
Returns a string description of the value stored in the passed string view in a form suitable for error messages.
Proper string values will be output with quotation marks e.g. "value".
Null will be represented as nullptr.
```

<a id="sym-1224162"></a>

## FAutomationTestBase::GetStringValueToDisplay

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2706 · prototype

```
FString FAutomationTestBase::GetStringValueToDisplay(FUtf8StringView Value) const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198464)

<a id="sym-1224163"></a>

## FBDDAutomationTestBase::FBDDAutomationTestBase

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2718 · function

```
FBDDAutomationTestBase::FBDDAutomationTestBase(const FString & InName,const bool bInComplexTask)
```

AST · строки 2718–2722

```
2719 Инициализирует — : FAutomationTestBase(InName, bInComplexTask) , bIsDiscoveryMode(false) , bBaseRunTestRan(false)
2722 Пустое тело функции.
```

<a id="sym-1224164"></a>

## FBDDAutomationTestBase::RunTest

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2724 · function

```
bool FBDDAutomationTestBase::RunTest(const FString & Parameters)
```

AST · строки 2724–2730

```
2726 Записывает в bBaseRunTestRan значение true
2727 Записывает в TestIdToExecute значение Parameters
2729 Возвращает true
```

<a id="sym-1224165"></a>

## FBDDAutomationTestBase::GetTests

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2732 · function

```
void FBDDAutomationTestBase::GetTests(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands) const
```

AST · строки 2732–2744

```
2734 Вызывает const_cast<FBDDAutomationTestBase*>(this)->BeautifiedNames.Empty()
2735 Вызывает const_cast<FBDDAutomationTestBase*>(this)->TestCommands.Empty()
2737 Записывает в bIsDiscoveryMode значение true
2738 Вызывает const_cast<FBDDAutomationTestBase*>(this)->RunTest(FString())
2739 Записывает в bIsDiscoveryMode значение false
2741 Вызывает OutBeautifiedNames.Append(BeautifiedNames)
2742 Вызывает OutTestCommands.Append(TestCommands)
2743 Записывает в bBaseRunTestRan значение false
```

<a id="sym-1224166"></a>

## FBDDAutomationTestBase::IsDiscoveryMode

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2746 · function

```
bool FBDDAutomationTestBase::IsDiscoveryMode() const
```

AST · строки 2746–2749

```
2748 Возвращает bIsDiscoveryMode
```

<a id="sym-1224167"></a>

## FBDDAutomationTestBase::xDescribe

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2751 · function

```
void FBDDAutomationTestBase::xDescribe(const FString & InDescription,TFunction<void ()> DoWork)
```

Передаёт управление check с аргументами bBaseRunTestRan. Сам вызов записан как отдельная инструкция.

AST · строки 2751–2755

```
2753 Вызывает check(bBaseRunTestRan)
```

<a id="sym-1224168"></a>

## FBDDAutomationTestBase::Describe

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2757 · function

```
void FBDDAutomationTestBase::Describe(const FString & InDescription,TFunction<void ()> DoWork)
```

AST · строки 2757–2781

```
2759 Вызывает check(bBaseRunTestRan)
2761 Вызывает PushDescription(InDescription)
2763 Объявляет — int32 OriginalBeforeEachCount = BeforeEachStack.Num();
2764 Объявляет — int32 OriginalAfterEachCount = AfterEachStack.Num();
2766 Вызывает DoWork()
2768 Вызывает check(OriginalBeforeEachCount <= BeforeEachStack.Num())
2769 Если (OriginalBeforeEachCount != BeforeEachStack.Num())
2771   Вызывает BeforeEachStack.Pop()
2774 Вызывает check(OriginalAfterEachCount <= AfterEachStack.Num())
2775 Если (OriginalAfterEachCount != AfterEachStack.Num())
2777   Вызывает AfterEachStack.Pop()
2780 Вызывает PopDescription(InDescription)
```

<a id="sym-1224169"></a>

## FBDDAutomationTestBase::xIt

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2783 · function

```
void FBDDAutomationTestBase::xIt(const FString & InDescription,TFunction<void ()> DoWork)
```

Передаёт управление check с аргументами bBaseRunTestRan. Сам вызов записан как отдельная инструкция.

AST · строки 2783–2787

```
2785 Вызывает check(bBaseRunTestRan)
```

<a id="sym-1224170"></a>

## FBDDAutomationTestBase::It

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2789 · function

```
void FBDDAutomationTestBase::It(const FString & InDescription,TFunction<void ()> DoWork)
```

AST · строки 2789–2819

```
2791 Вызывает check(bBaseRunTestRan)
2793 Вызывает PushDescription(InDescription)
2795 Если (bIsDiscoveryMode)
2797   Вызывает BeautifiedNames.Add(GetDescription())
2799   Записывает в bIsDiscoveryMode значение false
2800   Вызывает TestCommands.Add(GetDescription())
2801   Записывает в bIsDiscoveryMode значение true
2803 Иначе
2803   Если (TestIdToExecute.IsEmpty() || GetDescription() == TestIdToExecute)
2805     Цикл — for (int32 Index = 0; Index < BeforeEachStack.Num(); Index++)
2807       Объявляет — BeforeEachStack[Index]();
2810     Вызывает DoWork()
2812     Цикл — for (int32 Index = AfterEachStack.Num() - 1; Index >= 0; Index--)
2814       Объявляет — AfterEachStack[Index]();
2818 Вызывает PopDescription(InDescription)
```

<a id="sym-1224171"></a>

## FBDDAutomationTestBase::BeforeEach

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2821 · function

```
void FBDDAutomationTestBase::BeforeEach(TFunction<void ()> DoWork)
```

Передаёт управление BeforeEachStack.Push с аргументами DoWork. Сам вызов записан как отдельная инструкция.

AST · строки 2821–2824

```
2823 Вызывает BeforeEachStack.Push(DoWork)
```

<a id="sym-1224172"></a>

## FBDDAutomationTestBase::AfterEach

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2826 · function

```
void FBDDAutomationTestBase::AfterEach(TFunction<void ()> DoWork)
```

Передаёт управление AfterEachStack.Push с аргументами DoWork. Сам вызов записан как отдельная инструкция.

AST · строки 2826–2829

```
2828 Вызывает AfterEachStack.Push(DoWork)
```

<a id="sym-1224173"></a>

## FBDDAutomationTestBase::PushDescription

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2833 · function

```
void FBDDAutomationTestBase::PushDescription(const FString & InDescription)
```

Передаёт управление Description.Add с аргументами InDescription. Сам вызов записан как отдельная инструкция.

AST · строки 2833–2836

```
2835 Вызывает Description.Add(InDescription)
```

<a id="sym-1224174"></a>

## FBDDAutomationTestBase::PopDescription

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2838 · function

```
void FBDDAutomationTestBase::PopDescription(const FString & InDescription)
```

AST · строки 2838–2841

```
2840 Вызывает Description.RemoveAt(Description.Num() - 1)
```

<a id="sym-1224175"></a>

## FBDDAutomationTestBase::GetDescription

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2843 · function

```
FString FBDDAutomationTestBase::GetDescription() const
```

AST · строки 2843–2882

```
2845 Объявляет — FString CompleteDescription;
2846 Цикл — for (int32 Index = 0; Index < Description.Num(); ++Index)
2848   Если (Description[Index].IsEmpty())
2850     Переходит к следующей итерации — continue;
2853   Если (CompleteDescription.IsEmpty())
2855     Записывает в CompleteDescription значение Description[Index]
2857   Иначе
2857     Если (FChar::IsWhitespace(CompleteDescription[CompleteDescription.Len() - 1]) || FChar::IsWhitespace(Description[Index][0]))
2859       Если (bIsDiscoveryMode)
2861         Записывает в CompleteDescription значение CompleteDescription + TEXT(".") + Description[Index]
2863       Иначе
2865         Записывает в CompleteDescription значение CompleteDescription + Description[Index]
2868     Иначе
2870       Если (bIsDiscoveryMode)
2872         Записывает в CompleteDescription значение FString::Printf(TEXT("%s.%s"), *CompleteDescription, *Description[Index])
2874       Иначе
2876         Записывает в CompleteDescription значение FString::Printf(TEXT("%s %s"), *CompleteDescription, *Description[Index])
2881 Возвращает CompleteDescription
```

<a id="sym-1224176"></a>

## DECLARE_DELEGATE

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2897 · prototype

```
DECLARE_DELEGATE(FDoneDelegate)
```

Явное объявление · строки 2897–2897

```
Объявляет одноадресный делегат. Аргументы объявления — (FDoneDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1224177"></a>

## FAutomationSpecBase::FSingleExecuteLatentCommand::FSingleExecuteLatentCommand

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2908 · function

```
FAutomationSpecBase::FSingleExecuteLatentCommand::FSingleExecuteLatentCommand(const FAutomationSpecBase * const InSpec,TFunction<void ()> InPredicate,bool bInSkipIfErrored=false)
```

AST · строки 2908–2912

```
2909 Инициализирует — : Spec(InSpec) , Predicate(MoveTemp(InPredicate)) , bSkipIfErrored(bInSkipIfErrored)
2912 Пустое тело функции.
```

<a id="sym-1224178"></a>

## FAutomationSpecBase::FSingleExecuteLatentCommand::~FSingleExecuteLatentCommand

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2914 · prototype

```
FAutomationSpecBase::FSingleExecuteLatentCommand::~FSingleExecuteLatentCommand()
```

Явное объявление · строки 2914–2914

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1224179"></a>

## FAutomationSpecBase::FSingleExecuteLatentCommand::Update

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2916 · function

```
bool FAutomationSpecBase::FSingleExecuteLatentCommand::Update()
```

AST · строки 2916–2925

```
2918 Если (bSkipIfErrored && Spec->HasAnyErrors())
2920   Возвращает true
2923 Вызывает Predicate()
2924 Возвращает true
```

<a id="sym-1224180"></a>

## FAutomationSpecBase::FUntilDoneLatentCommand::FUntilDoneLatentCommand

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2938 · function

```
FAutomationSpecBase::FUntilDoneLatentCommand::FUntilDoneLatentCommand(FAutomationSpecBase * const InSpec,TFunction<void (const FDoneDelegate &)> InPredicate,const FTimespan & InTimeout,bool bInSkipIfErrored=false)
```

AST · строки 2938–2945

```
2939 Инициализирует — : Spec(InSpec) , Predicate(MoveTemp(InPredicate)) , Timeout(InTimeout) , bSkipIfErrored(bInSkipIfErrored) , bIsRunning(false) , bDone(false)
2945 Пустое тело функции.
```

<a id="sym-1224181"></a>

## FAutomationSpecBase::FUntilDoneLatentCommand::~FUntilDoneLatentCommand

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2947 · prototype

```
FAutomationSpecBase::FUntilDoneLatentCommand::~FUntilDoneLatentCommand()
```

Явное объявление · строки 2947–2947

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1224182"></a>

## FAutomationSpecBase::FUntilDoneLatentCommand::Update

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2949 · function

```
bool FAutomationSpecBase::FUntilDoneLatentCommand::Update()
```

AST · строки 2949–2977

```
2951 Если (!bIsRunning)
2953   Если (bSkipIfErrored && Spec->HasAnyErrors())
2955     Возвращает true
2958   Записывает в bDone значение false
2959   Записывает в bIsRunning значение true
2960   Записывает в StartedRunning значение FDateTime::UtcNow()
2961   Вызывает Predicate(FDoneDelegate::CreateSP(this, &FUntilDoneLatentCommand::Done))
2964 Если (bDone)
2966   Вызывает Reset()
2967   Возвращает true
2969 Иначе
2969   Если ((FDateTime::UtcNow() >= StartedRunning + Timeout) && !FPlatformMisc::IsDebuggerPresent())
2971     Вызывает Reset()
2972     Вызывает Spec->AddError(TEXT("Latent command timed out."), 0)
2973     Возвращает true
2976 Возвращает false
```

<a id="sym-1224183"></a>

## FAutomationSpecBase::FUntilDoneLatentCommand::Done

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2981 · function

```
void FAutomationSpecBase::FUntilDoneLatentCommand::Done()
```

AST · строки 2981–2987

```
2983 Если (bIsRunning)
2985   Записывает в bDone значение true
```

<a id="sym-1224184"></a>

## FAutomationSpecBase::FUntilDoneLatentCommand::Reset

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 2989 · function

```
void FAutomationSpecBase::FUntilDoneLatentCommand::Reset()
```

AST · строки 2989–2994

```
2992 Записывает в bDone значение false
2993 Записывает в bIsRunning значение false
```

<a id="sym-1224185"></a>

## FAutomationSpecBase::FAsyncUntilDoneLatentCommand::FAsyncUntilDoneLatentCommand

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3012 · function

```
FAutomationSpecBase::FAsyncUntilDoneLatentCommand::FAsyncUntilDoneLatentCommand(FAutomationSpecBase * const InSpec,EAsyncExecution InExecution,TFunction<void (const FDoneDelegate &)> InPredicate,const FTimespan & InTimeout,bool bInSkipIfErrored=false)
```

AST · строки 3012–3019

```
3013 Инициализирует — : Spec(InSpec) , Execution(InExecution) , Predicate(MoveTemp(InPredicate)) , Timeout(InTimeout) , bSkipIfErrored(bInSkipIfErrored) , bDone(false)
3019 Пустое тело функции.
```

<a id="sym-1224186"></a>

## FAutomationSpecBase::FAsyncUntilDoneLatentCommand::~FAsyncUntilDoneLatentCommand

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3021 · prototype

```
FAutomationSpecBase::FAsyncUntilDoneLatentCommand::~FAsyncUntilDoneLatentCommand()
```

Явное объявление · строки 3021–3021

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1224187"></a>

## FAutomationSpecBase::FAsyncUntilDoneLatentCommand::Update

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3023 · function

```
bool FAutomationSpecBase::FAsyncUntilDoneLatentCommand::Update()
```

AST · строки 3023–3054

```
3025 Если (!Future.IsValid())
3027   Если (bSkipIfErrored && Spec->HasAnyErrors())
3029     Возвращает true
3032   Объявляет — UE::TScopeLock CriticalSection(ActionCS);
3033   Записывает в bDone значение false
3034   Записывает в StartedRunning значение FDateTime::UtcNow()
3035   Записывает в Future значение Async(Execution, [this]() { Predicate(FDoneDelegate::CreateRaw(this, &FAsyncUntilDoneLatentCommand::Done)); })
3041 Если (bDone)
3043   Вызывает Reset()
3044   Возвращает true
3046 Иначе
3046   Если ((FDateTime::UtcNow() >= StartedRunning + Timeout) && !FPlatformMisc::IsDebuggerPresent())
3048     Вызывает Reset()
3049     Вызывает Spec->AddError(TEXT("Latent command timed out."), 0)
3050     Возвращает true
3053 Возвращает false
```

<a id="sym-1224188"></a>

## FAutomationSpecBase::FAsyncUntilDoneLatentCommand::Update::__anonaa47d3300102

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3036 · function

```
FAutomationSpecBase::FAsyncUntilDoneLatentCommand::Update::__anonaa47d3300102()
```

Лямбда AST · строки 3036–3038

```
3035 Захват лямбды — [this]
3037 Вызывает Predicate(FDoneDelegate::CreateRaw(this, &FAsyncUntilDoneLatentCommand::Done))
```

<a id="sym-1224189"></a>

## FAutomationSpecBase::FAsyncUntilDoneLatentCommand::Done

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3058 · function

```
void FAutomationSpecBase::FAsyncUntilDoneLatentCommand::Done()
```

AST · строки 3058–3065

```
3060 Объявляет — UE::TScopeLock CriticalSection(ActionCS);
3061 Если (Future.IsValid())
3063   Записывает в bDone значение true
```

<a id="sym-1224190"></a>

## FAutomationSpecBase::FAsyncUntilDoneLatentCommand::Reset

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3067 · function

```
void FAutomationSpecBase::FAsyncUntilDoneLatentCommand::Reset()
```

AST · строки 3067–3073

```
3069 Объявляет — UE::TScopeLock CriticalSection(ActionCS);
3071 Записывает в bDone значение false
3072 Вызывает Future.Reset()
```

<a id="sym-1224191"></a>

## FAutomationSpecBase::FAsyncLatentCommand::FAsyncLatentCommand

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3093 · function

```
FAutomationSpecBase::FAsyncLatentCommand::FAsyncLatentCommand(FAutomationSpecBase * const InSpec,EAsyncExecution InExecution,TFunction<void ()> InPredicate,const FTimespan & InTimeout,bool bInSkipIfErrored=false)
```

AST · строки 3093–3100

```
3094 Инициализирует — : Spec(InSpec) , Execution(InExecution) , Predicate(MoveTemp(InPredicate)) , Timeout(InTimeout) , bSkipIfErrored(bInSkipIfErrored) , bDone(false)
3100 Пустое тело функции.
```

<a id="sym-1224192"></a>

## FAutomationSpecBase::FAsyncLatentCommand::~FAsyncLatentCommand

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3102 · prototype

```
FAutomationSpecBase::FAsyncLatentCommand::~FAsyncLatentCommand()
```

Явное объявление · строки 3102–3102

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1224193"></a>

## FAutomationSpecBase::FAsyncLatentCommand::Update

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3104 · function

```
bool FAutomationSpecBase::FAsyncLatentCommand::Update()
```

AST · строки 3104–3136

```
3106 Если (!Future.IsValid())
3108   Если (bSkipIfErrored && Spec->HasAnyErrors())
3110     Возвращает true
3113   Объявляет — UE::TScopeLock CriticalSection(ActionCS);
3114   Записывает в bDone значение false
3115   Записывает в StartedRunning значение FDateTime::UtcNow()
3116   Записывает в Future значение Async(Execution, [this]() { Predicate(); Done(); })
3123 Если (bDone)
3125   Вызывает Reset()
3126   Возвращает true
3128 Иначе
3128   Если ((FDateTime::UtcNow() >= StartedRunning + Timeout) && !FPlatformMisc::IsDebuggerPresent())
3130     Вызывает Reset()
3131     Вызывает Spec->AddError(TEXT("Latent command timed out."), 0)
3132     Возвращает true
3135 Возвращает false
```

<a id="sym-1224194"></a>

## FAutomationSpecBase::FAsyncLatentCommand::Update::__anonaa47d3300202

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3117 · function

```
FAutomationSpecBase::FAsyncLatentCommand::Update::__anonaa47d3300202()
```

Лямбда AST · строки 3117–3120

```
3116 Захват лямбды — [this]
3118 Вызывает Predicate()
3119 Вызывает Done()
```

<a id="sym-1224195"></a>

## FAutomationSpecBase::FAsyncLatentCommand::Done

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3140 · function

```
void FAutomationSpecBase::FAsyncLatentCommand::Done()
```

AST · строки 3140–3147

```
3142 Объявляет — UE::TScopeLock CriticalSection(ActionCS);
3143 Если (Future.IsValid())
3145   Записывает в bDone значение true
```

<a id="sym-1224196"></a>

## FAutomationSpecBase::FAsyncLatentCommand::Reset

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3149 · function

```
void FAutomationSpecBase::FAsyncLatentCommand::Reset()
```

AST · строки 3149–3155

```
3151 Объявляет — UE::TScopeLock CriticalSection(ActionCS);
3153 Записывает в bDone значение false
3154 Вызывает Future.Reset()
```

<a id="sym-1224197"></a>

## FAutomationSpecBase::FSpecIt::FSpecIt

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3181 · function

```
FAutomationSpecBase::FSpecIt::FSpecIt(FString InDescription,FString InId,FString InFilename,int32 InLineNumber,TSharedRef<IAutomationLatentCommand> InCommand)
```

AST · строки 3181–3187

```
3182 Инициализирует — : Description(MoveTemp(InDescription)) , Id(MoveTemp(InId)) , Filename(InFilename) , LineNumber(MoveTemp(InLineNumber)) , Command(MoveTemp(InCommand))
3187 Пустое тело функции.
```

<a id="sym-1224198"></a>

## FAutomationSpecBase::FAutomationSpecBase

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3216 · function

```
FAutomationSpecBase::FAutomationSpecBase(const FString & InName,const bool bInComplexTask)
```

AST · строки 3216–3224

```
3217 Инициализирует — : FAutomationTestBase(InName, bInComplexTask) , DefaultTimeout(FTimespan::FromSeconds(30)) , bEnableSkipIfError(true) , RootDefinitionScope(MakeShareable(new FSpecDefinitionScope())) , bHasBeenDefined(false)
3223 Вызывает DefinitionScopeStack.Push(RootDefinitionScope.ToSharedRef())
```

<a id="sym-1224199"></a>

## FAutomationSpecBase::RunTest

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3226 · function

```
bool FAutomationSpecBase::RunTest(const FString & InParameters)
```

AST · строки 3226–3256

```
3228 Вызывает EnsureDefinitions()
3230 Если (!InParameters.IsEmpty())
3232   Объявляет — const TSharedRef<FSpec>* SpecToRun = IdToSpecMap.Find(InParameters);
3233   Если (SpecToRun != nullptr)
3235     Цикл — for (int32 Index = 0; Index < (*SpecToRun)->Commands.Num(); ++Index)
3237       Вызывает FAutomationTestFramework::GetInstance().EnqueueLatentCommand((*SpecToRun)->Commands[Index])
3241 Иначе
3243   Объявляет — TArray<TSharedRef<FSpec>> Specs;
3244   Вызывает IdToSpecMap.GenerateValueArray(Specs)
3246   Цикл — for (int32 SpecIndex = 0; SpecIndex < Specs.Num(); SpecIndex++)
3248     Цикл — for (int32 CommandIndex = 0; CommandIndex < Specs[SpecIndex]->Commands.Num(); ++CommandIndex)
3250       Вызывает FAutomationTestFramework::GetInstance().EnqueueLatentCommand(Specs[SpecIndex]->Commands[CommandIndex])
3255 Возвращает true
```

<a id="sym-1224200"></a>

## FAutomationSpecBase::IsStressTest

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3258 · function

```
bool FAutomationSpecBase::IsStressTest() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3258–3261

```
3260 Возвращает false
```

<a id="sym-1224201"></a>

## FAutomationSpecBase::GetRequiredDeviceNum

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3263 · function

```
uint32 FAutomationSpecBase::GetRequiredDeviceNum() const
```

AST · строки 3263–3266

```
3265 Возвращает 1
```

<a id="sym-1224202"></a>

## FAutomationSpecBase::GetTestSourceFileName

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3268 · function

```
FString FAutomationSpecBase::GetTestSourceFileName(const FString & InTestName) const
```

AST · строки 3268–3283

```
3270 Объявляет — FString TestId = InTestName;
3271 Если (TestId.StartsWith(TestName + TEXT(" ")))
3273   Записывает в TestId значение InTestName.RightChop(TestName.Len() + 1)
3276 Объявляет — const TSharedRef<FSpec>* Spec = IdToSpecMap.Find(TestId);
3277 Если (Spec != nullptr)
3279   Возвращает (*Spec)->Filename
3282 Возвращает FAutomationTestBase::GetTestSourceFileName()
```

<a id="sym-1224203"></a>

## FAutomationSpecBase::GetTestSourceFileLine

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3285 · function

```
int32 FAutomationSpecBase::GetTestSourceFileLine(const FString & InTestName) const
```

AST · строки 3285–3300

```
3287 Объявляет — FString TestId = InTestName;
3288 Если (TestId.StartsWith(TestName + TEXT(" ")))
3290   Записывает в TestId значение InTestName.RightChop(TestName.Len() + 1)
3293 Объявляет — const TSharedRef<FSpec>* Spec = IdToSpecMap.Find(TestId);
3294 Если (Spec != nullptr)
3296   Возвращает (*Spec)->LineNumber
3299 Возвращает FAutomationTestBase::GetTestSourceFileLine()
```

<a id="sym-1224204"></a>

## FAutomationSpecBase::GetTests

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3302 · function

```
void FAutomationSpecBase::GetTests(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands) const
```

AST · строки 3302–3314

```
3304 Вызывает EnsureDefinitions()
3306 Объявляет — TArray<TSharedRef<FSpec>> Specs;
3307 Вызывает IdToSpecMap.GenerateValueArray(Specs)
3309 Цикл — for (int32 Index = 0; Index < Specs.Num(); Index++)
3311   Вызывает OutTestCommands.Push(Specs[Index]->Id)
3312   Вызывает OutBeautifiedNames.Push(Specs[Index]->Description)
```

<a id="sym-1224205"></a>

## FAutomationSpecBase::xDescribe

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3316 · function

```
void FAutomationSpecBase::xDescribe(const FString & InDescription,TFunction<void ()> DoWork)
```

AST · строки 3316–3319

```
3317 Пустое тело функции.
```

<a id="sym-1224206"></a>

## FAutomationSpecBase::xDescribe

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3321 · function

```
void FAutomationSpecBase::xDescribe(const TArray<FString> InDescriptions,TFunction<void (int32)> DoWork)
```

AST · строки 3321–3324

```
3322 Пустое тело функции.
```

<a id="sym-1224207"></a>

## FAutomationSpecBase::Describe

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3326 · function

```
void FAutomationSpecBase::Describe(const TArray<FString> InDescriptions,TFunction<void (int32)> DoWork)
```

AST · строки 3326–3348

```
3328 Вызывает LLM_SCOPE_BYNAME(TEXT("AutomationTest/Framework"))
3330 Цикл — for (int32 It = 0; It < InDescriptions.Num(); ++It)
3332   Объявляет — const TSharedRef<FSpecDefinitionScope> ParentScope = DefinitionScopeStack.Last();
3333   Объявляет — const TSharedRef<FSpecDefinitionScope> NewScope = MakeShareable(new FSpecDefinitionScope());
3334   Записывает в NewScope->Description значение InDescriptions[It]
3335   Вызывает ParentScope->Children.Push(NewScope)
3337   Вызывает DefinitionScopeStack.Push(NewScope)
3338   Вызывает PushDescription(InDescriptions[It])
3339   Вызывает DoWork(It)
3340   Вызывает PopDescription(InDescriptions[It])
3341   Вызывает DefinitionScopeStack.Pop()
3343   Если (NewScope->It.Num() == 0 && NewScope->Children.Num() == 0)
3345     Вызывает ParentScope->Children.Remove(NewScope)
```

<a id="sym-1224208"></a>

## FAutomationSpecBase::Describe

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3350 · function

```
void FAutomationSpecBase::Describe(const FString & InDescription,TFunction<void ()> DoWork)
```

AST · строки 3350–3353

```
3352 Вызывает Describe({InDescription}, [DoWork](int32){DoWork();})
```

<a id="sym-1224209"></a>

## FAutomationSpecBase::Describe::__anonaa47d3300302

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3352 · function

```
FAutomationSpecBase::Describe::__anonaa47d3300302(int32)
```

Лямбда AST · строки 3352–3352

```
3352 Захват лямбды — [DoWork]
3352 Вызывает DoWork()
```

<a id="sym-1224210"></a>

## FAutomationSpecBase::xIt

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3355 · function

```
void FAutomationSpecBase::xIt(const FString & InDescription,TFunction<void ()> DoWork)
```

AST · строки 3355–3358

```
3356 Пустое тело функции.
```

<a id="sym-1224211"></a>

## FAutomationSpecBase::xIt

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3360 · function

```
void FAutomationSpecBase::xIt(const FString & InDescription,EAsyncExecution Execution,TFunction<void ()> DoWork)
```

AST · строки 3360–3363

```
3361 Пустое тело функции.
```

<a id="sym-1224212"></a>

## FAutomationSpecBase::xIt

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3365 · function

```
void FAutomationSpecBase::xIt(const FString & InDescription,EAsyncExecution Execution,const FTimespan & Timeout,TFunction<void ()> DoWork)
```

AST · строки 3365–3368

```
3366 Пустое тело функции.
```

<a id="sym-1224213"></a>

## FAutomationSpecBase::xLatentIt

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3370 · function

```
void FAutomationSpecBase::xLatentIt(const FString & InDescription,TFunction<void (const FDoneDelegate &)> DoWork)
```

AST · строки 3370–3373

```
3371 Пустое тело функции.
```

<a id="sym-1224214"></a>

## FAutomationSpecBase::xLatentIt

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3375 · function

```
void FAutomationSpecBase::xLatentIt(const FString & InDescription,const FTimespan & Timeout,TFunction<void (const FDoneDelegate &)> DoWork)
```

AST · строки 3375–3378

```
3376 Пустое тело функции.
```

<a id="sym-1224215"></a>

## FAutomationSpecBase::xLatentIt

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3380 · function

```
void FAutomationSpecBase::xLatentIt(const FString & InDescription,EAsyncExecution Execution,TFunction<void (const FDoneDelegate &)> DoWork)
```

AST · строки 3380–3383

```
3381 Пустое тело функции.
```

<a id="sym-1224216"></a>

## FAutomationSpecBase::xLatentIt

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3385 · function

```
void FAutomationSpecBase::xLatentIt(const FString & InDescription,EAsyncExecution Execution,const FTimespan & Timeout,TFunction<void (const FDoneDelegate &)> DoWork)
```

AST · строки 3385–3388

```
3386 Пустое тело функции.
```

<a id="sym-1224217"></a>

## FAutomationSpecBase::It

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3390 · function

```
void FAutomationSpecBase::It(const FString & InDescription,TFunction<void ()> DoWork,UE::FSourceLocation Location=UE::FSourceLocation::Current ())
```

AST · строки 3390–3397

```
3392 Объявляет — const TSharedRef<FSpecDefinitionScope> CurrentScope = DefinitionScopeStack.Last();
3394 Вызывает PushDescription(InDescription)
3395 Вызывает CurrentScope->It.Push(MakeShareable(new FSpecIt(GetDescription(), GetId(), Location.GetFileName(), Location.GetLine(), MakeShareable(new FSingleExecuteLatentCommand(this, DoWork, bEnableSkipIfError)))))
3396 Вызывает PopDescription(InDescription)
```

<a id="sym-1224218"></a>

## FAutomationSpecBase::It

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3399 · function

```
void FAutomationSpecBase::It(const FString & InDescription,EAsyncExecution Execution,TFunction<void ()> DoWork,UE::FSourceLocation Location=UE::FSourceLocation::Current ())
```

AST · строки 3399–3406

```
3401 Объявляет — const TSharedRef<FSpecDefinitionScope> CurrentScope = DefinitionScopeStack.Last();
3403 Вызывает PushDescription(InDescription)
3404 Вызывает CurrentScope->It.Push(MakeShareable(new FSpecIt(GetDescription(), GetId(), Location.GetFileName(), Location.GetLine(), MakeShareable(new FAsyncLatentCommand(this, Execution, DoWork, DefaultTimeout, bEnableSkipIfError)))))
3405 Вызывает PopDescription(InDescription)
```

<a id="sym-1224219"></a>

## FAutomationSpecBase::It

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3408 · function

```
void FAutomationSpecBase::It(const FString & InDescription,EAsyncExecution Execution,const FTimespan & Timeout,TFunction<void ()> DoWork,UE::FSourceLocation Location=UE::FSourceLocation::Current ())
```

AST · строки 3408–3415

```
3410 Объявляет — const TSharedRef<FSpecDefinitionScope> CurrentScope = DefinitionScopeStack.Last();
3412 Вызывает PushDescription(InDescription)
3413 Вызывает CurrentScope->It.Push(MakeShareable(new FSpecIt(GetDescription(), GetId(), Location.GetFileName(), Location.GetLine(), MakeShareable(new FAsyncLatentCommand(this, Execution, DoWork, Timeout, bEnableSkipIfError)))))
3414 Вызывает PopDescription(InDescription)
```

<a id="sym-1224220"></a>

## FAutomationSpecBase::LatentIt

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3417 · function

```
void FAutomationSpecBase::LatentIt(const FString & InDescription,TFunction<void (const FDoneDelegate &)> DoWork,UE::FSourceLocation Location=UE::FSourceLocation::Current ())
```

AST · строки 3417–3424

```
3419 Объявляет — const TSharedRef<FSpecDefinitionScope> CurrentScope = DefinitionScopeStack.Last();
3421 Вызывает PushDescription(InDescription)
3422 Вызывает CurrentScope->It.Push(MakeShareable(new FSpecIt(GetDescription(), GetId(), Location.GetFileName(), Location.GetLine(), MakeShareable(new FUntilDoneLatentCommand(this, DoWork, DefaultTimeout, bEnableSkipIfError)))))
3423 Вызывает PopDescription(InDescription)
```

<a id="sym-1224221"></a>

## FAutomationSpecBase::LatentIt

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3426 · function

```
void FAutomationSpecBase::LatentIt(const FString & InDescription,const FTimespan & Timeout,TFunction<void (const FDoneDelegate &)> DoWork,UE::FSourceLocation Location=UE::FSourceLocation::Current ())
```

AST · строки 3426–3433

```
3428 Объявляет — const TSharedRef<FSpecDefinitionScope> CurrentScope = DefinitionScopeStack.Last();
3430 Вызывает PushDescription(InDescription)
3431 Вызывает CurrentScope->It.Push(MakeShareable(new FSpecIt(GetDescription(), GetId(), Location.GetFileName(), Location.GetLine(), MakeShareable(new FUntilDoneLatentCommand(this, DoWork, Timeout, bEnableSkipIfError)))))
3432 Вызывает PopDescription(InDescription)
```

<a id="sym-1224222"></a>

## FAutomationSpecBase::LatentIt

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3435 · function

```
void FAutomationSpecBase::LatentIt(const FString & InDescription,EAsyncExecution Execution,TFunction<void (const FDoneDelegate &)> DoWork,UE::FSourceLocation Location=UE::FSourceLocation::Current ())
```

AST · строки 3435–3442

```
3437 Объявляет — const TSharedRef<FSpecDefinitionScope> CurrentScope = DefinitionScopeStack.Last();
3439 Вызывает PushDescription(InDescription)
3440 Вызывает CurrentScope->It.Push(MakeShareable(new FSpecIt(GetDescription(), GetId(), Location.GetFileName(), Location.GetLine(), MakeShareable(new FAsyncUntilDoneLatentCommand(this, Execution, DoWork, DefaultTimeout, bEnableSkipIfError)))))
3441 Вызывает PopDescription(InDescription)
```

<a id="sym-1224223"></a>

## FAutomationSpecBase::LatentIt

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3444 · function

```
void FAutomationSpecBase::LatentIt(const FString & InDescription,EAsyncExecution Execution,const FTimespan & Timeout,TFunction<void (const FDoneDelegate &)> DoWork,UE::FSourceLocation Location=UE::FSourceLocation::Current ())
```

AST · строки 3444–3451

```
3446 Объявляет — const TSharedRef<FSpecDefinitionScope> CurrentScope = DefinitionScopeStack.Last();
3448 Вызывает PushDescription(InDescription)
3449 Вызывает CurrentScope->It.Push(MakeShareable(new FSpecIt(GetDescription(), GetId(), Location.GetFileName(), Location.GetLine(), MakeShareable(new FAsyncUntilDoneLatentCommand(this, Execution, DoWork, Timeout, bEnableSkipIfError)))))
3450 Вызывает PopDescription(InDescription)
```

<a id="sym-1224224"></a>

## FAutomationSpecBase::xBeforeEach

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3453 · function

```
void FAutomationSpecBase::xBeforeEach(TFunction<void ()> DoWork)
```

AST · строки 3453–3456

```
3454 Пустое тело функции.
```

<a id="sym-1224225"></a>

## FAutomationSpecBase::xBeforeEach

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3458 · function

```
void FAutomationSpecBase::xBeforeEach(EAsyncExecution Execution,TFunction<void ()> DoWork)
```

AST · строки 3458–3461

```
3459 Пустое тело функции.
```

<a id="sym-1224226"></a>

## FAutomationSpecBase::xBeforeEach

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3463 · function

```
void FAutomationSpecBase::xBeforeEach(EAsyncExecution Execution,const FTimespan & Timeout,TFunction<void ()> DoWork)
```

AST · строки 3463–3466

```
3464 Пустое тело функции.
```

<a id="sym-1224227"></a>

## FAutomationSpecBase::xLatentBeforeEach

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3468 · function

```
void FAutomationSpecBase::xLatentBeforeEach(TFunction<void (const FDoneDelegate &)> DoWork)
```

AST · строки 3468–3471

```
3469 Пустое тело функции.
```

<a id="sym-1224228"></a>

## FAutomationSpecBase::xLatentBeforeEach

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3473 · function

```
void FAutomationSpecBase::xLatentBeforeEach(const FTimespan & Timeout,TFunction<void (const FDoneDelegate &)> DoWork)
```

AST · строки 3473–3476

```
3474 Пустое тело функции.
```

<a id="sym-1224229"></a>

## FAutomationSpecBase::xLatentBeforeEach

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3478 · function

```
void FAutomationSpecBase::xLatentBeforeEach(EAsyncExecution Execution,TFunction<void (const FDoneDelegate &)> DoWork)
```

AST · строки 3478–3481

```
3479 Пустое тело функции.
```

<a id="sym-1224230"></a>

## FAutomationSpecBase::xLatentBeforeEach

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3483 · function

```
void FAutomationSpecBase::xLatentBeforeEach(EAsyncExecution Execution,const FTimespan & Timeout,TFunction<void (const FDoneDelegate &)> DoWork)
```

AST · строки 3483–3486

```
3484 Пустое тело функции.
```

<a id="sym-1224231"></a>

## FAutomationSpecBase::BeforeEach

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3488 · function

```
void FAutomationSpecBase::BeforeEach(TFunction<void ()> DoWork)
```

AST · строки 3488–3492

```
3490 Объявляет — const TSharedRef<FSpecDefinitionScope> CurrentScope = DefinitionScopeStack.Last();
3491 Вызывает CurrentScope->BeforeEach.Push(MakeShareable(new FSingleExecuteLatentCommand(this, DoWork, bEnableSkipIfError)))
```

<a id="sym-1224232"></a>

## FAutomationSpecBase::BeforeEach

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3494 · function

```
void FAutomationSpecBase::BeforeEach(EAsyncExecution Execution,TFunction<void ()> DoWork)
```

AST · строки 3494–3498

```
3496 Объявляет — const TSharedRef<FSpecDefinitionScope> CurrentScope = DefinitionScopeStack.Last();
3497 Вызывает CurrentScope->BeforeEach.Push(MakeShareable(new FAsyncLatentCommand(this, Execution, DoWork, DefaultTimeout, bEnableSkipIfError)))
```

<a id="sym-1224233"></a>

## FAutomationSpecBase::BeforeEach

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3500 · function

```
void FAutomationSpecBase::BeforeEach(EAsyncExecution Execution,const FTimespan & Timeout,TFunction<void ()> DoWork)
```

AST · строки 3500–3504

```
3502 Объявляет — const TSharedRef<FSpecDefinitionScope> CurrentScope = DefinitionScopeStack.Last();
3503 Вызывает CurrentScope->BeforeEach.Push(MakeShareable(new FAsyncLatentCommand(this, Execution, DoWork, Timeout, bEnableSkipIfError)))
```

<a id="sym-1224234"></a>

## FAutomationSpecBase::LatentBeforeEach

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3506 · function

```
void FAutomationSpecBase::LatentBeforeEach(TFunction<void (const FDoneDelegate &)> DoWork)
```

AST · строки 3506–3510

```
3508 Объявляет — const TSharedRef<FSpecDefinitionScope> CurrentScope = DefinitionScopeStack.Last();
3509 Вызывает CurrentScope->BeforeEach.Push(MakeShareable(new FUntilDoneLatentCommand(this, DoWork, DefaultTimeout, bEnableSkipIfError)))
```

<a id="sym-1224235"></a>

## FAutomationSpecBase::LatentBeforeEach

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3512 · function

```
void FAutomationSpecBase::LatentBeforeEach(const FTimespan & Timeout,TFunction<void (const FDoneDelegate &)> DoWork)
```

AST · строки 3512–3516

```
3514 Объявляет — const TSharedRef<FSpecDefinitionScope> CurrentScope = DefinitionScopeStack.Last();
3515 Вызывает CurrentScope->BeforeEach.Push(MakeShareable(new FUntilDoneLatentCommand(this, DoWork, Timeout, bEnableSkipIfError)))
```

<a id="sym-1224236"></a>

## FAutomationSpecBase::LatentBeforeEach

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3518 · function

```
void FAutomationSpecBase::LatentBeforeEach(EAsyncExecution Execution,TFunction<void (const FDoneDelegate &)> DoWork)
```

AST · строки 3518–3522

```
3520 Объявляет — const TSharedRef<FSpecDefinitionScope> CurrentScope = DefinitionScopeStack.Last();
3521 Вызывает CurrentScope->BeforeEach.Push(MakeShareable(new FAsyncUntilDoneLatentCommand(this, Execution, DoWork, DefaultTimeout, bEnableSkipIfError)))
```

<a id="sym-1224237"></a>

## FAutomationSpecBase::LatentBeforeEach

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3524 · function

```
void FAutomationSpecBase::LatentBeforeEach(EAsyncExecution Execution,const FTimespan & Timeout,TFunction<void (const FDoneDelegate &)> DoWork)
```

AST · строки 3524–3528

```
3526 Объявляет — const TSharedRef<FSpecDefinitionScope> CurrentScope = DefinitionScopeStack.Last();
3527 Вызывает CurrentScope->BeforeEach.Push(MakeShareable(new FAsyncUntilDoneLatentCommand(this, Execution, DoWork, Timeout, bEnableSkipIfError)))
```

<a id="sym-1224238"></a>

## FAutomationSpecBase::xAfterEach

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3530 · function

```
void FAutomationSpecBase::xAfterEach(TFunction<void ()> DoWork)
```

AST · строки 3530–3533

```
3531 Пустое тело функции.
```

<a id="sym-1224239"></a>

## FAutomationSpecBase::xAfterEach

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3535 · function

```
void FAutomationSpecBase::xAfterEach(EAsyncExecution Execution,TFunction<void ()> DoWork)
```

AST · строки 3535–3538

```
3536 Пустое тело функции.
```

<a id="sym-1224240"></a>

## FAutomationSpecBase::xAfterEach

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3540 · function

```
void FAutomationSpecBase::xAfterEach(EAsyncExecution Execution,const FTimespan & Timeout,TFunction<void ()> DoWork)
```

AST · строки 3540–3543

```
3541 Пустое тело функции.
```

<a id="sym-1224241"></a>

## FAutomationSpecBase::xLatentAfterEach

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3545 · function

```
void FAutomationSpecBase::xLatentAfterEach(TFunction<void (const FDoneDelegate &)> DoWork)
```

AST · строки 3545–3548

```
3546 Пустое тело функции.
```

<a id="sym-1224242"></a>

## FAutomationSpecBase::xLatentAfterEach

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3550 · function

```
void FAutomationSpecBase::xLatentAfterEach(const FTimespan & Timeout,TFunction<void (const FDoneDelegate &)> DoWork)
```

AST · строки 3550–3553

```
3551 Пустое тело функции.
```

<a id="sym-1224243"></a>

## FAutomationSpecBase::xLatentAfterEach

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3555 · function

```
void FAutomationSpecBase::xLatentAfterEach(EAsyncExecution Execution,TFunction<void (const FDoneDelegate &)> DoWork)
```

AST · строки 3555–3558

```
3556 Пустое тело функции.
```

<a id="sym-1224244"></a>

## FAutomationSpecBase::xLatentAfterEach

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3560 · function

```
void FAutomationSpecBase::xLatentAfterEach(EAsyncExecution Execution,const FTimespan & Timeout,TFunction<void (const FDoneDelegate &)> DoWork)
```

AST · строки 3560–3563

```
3561 Пустое тело функции.
```

<a id="sym-1224245"></a>

## FAutomationSpecBase::AfterEach

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3565 · function

```
void FAutomationSpecBase::AfterEach(TFunction<void ()> DoWork)
```

AST · строки 3565–3569

```
3567 Объявляет — const TSharedRef<FSpecDefinitionScope> CurrentScope = DefinitionScopeStack.Last();
3568 Вызывает CurrentScope->AfterEach.Push(MakeShareable(new FSingleExecuteLatentCommand(this, DoWork)))
```

<a id="sym-1224246"></a>

## FAutomationSpecBase::AfterEach

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3571 · function

```
void FAutomationSpecBase::AfterEach(EAsyncExecution Execution,TFunction<void ()> DoWork)
```

AST · строки 3571–3575

```
3573 Объявляет — const TSharedRef<FSpecDefinitionScope> CurrentScope = DefinitionScopeStack.Last();
3574 Вызывает CurrentScope->AfterEach.Push(MakeShareable(new FAsyncLatentCommand(this, Execution, DoWork, DefaultTimeout)))
```

<a id="sym-1224247"></a>

## FAutomationSpecBase::AfterEach

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3577 · function

```
void FAutomationSpecBase::AfterEach(EAsyncExecution Execution,const FTimespan & Timeout,TFunction<void ()> DoWork)
```

AST · строки 3577–3581

```
3579 Объявляет — const TSharedRef<FSpecDefinitionScope> CurrentScope = DefinitionScopeStack.Last();
3580 Вызывает CurrentScope->AfterEach.Push(MakeShareable(new FAsyncLatentCommand(this, Execution, DoWork, Timeout)))
```

<a id="sym-1224248"></a>

## FAutomationSpecBase::LatentAfterEach

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3583 · function

```
void FAutomationSpecBase::LatentAfterEach(TFunction<void (const FDoneDelegate &)> DoWork)
```

AST · строки 3583–3587

```
3585 Объявляет — const TSharedRef<FSpecDefinitionScope> CurrentScope = DefinitionScopeStack.Last();
3586 Вызывает CurrentScope->AfterEach.Push(MakeShareable(new FUntilDoneLatentCommand(this, DoWork, DefaultTimeout)))
```

<a id="sym-1224249"></a>

## FAutomationSpecBase::LatentAfterEach

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3589 · function

```
void FAutomationSpecBase::LatentAfterEach(const FTimespan & Timeout,TFunction<void (const FDoneDelegate &)> DoWork)
```

AST · строки 3589–3593

```
3591 Объявляет — const TSharedRef<FSpecDefinitionScope> CurrentScope = DefinitionScopeStack.Last();
3592 Вызывает CurrentScope->AfterEach.Push(MakeShareable(new FUntilDoneLatentCommand(this, DoWork, Timeout)))
```

<a id="sym-1224250"></a>

## FAutomationSpecBase::LatentAfterEach

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3595 · function

```
void FAutomationSpecBase::LatentAfterEach(EAsyncExecution Execution,TFunction<void (const FDoneDelegate &)> DoWork)
```

AST · строки 3595–3599

```
3597 Объявляет — const TSharedRef<FSpecDefinitionScope> CurrentScope = DefinitionScopeStack.Last();
3598 Вызывает CurrentScope->AfterEach.Push(MakeShareable(new FAsyncUntilDoneLatentCommand(this, Execution, DoWork, DefaultTimeout)))
```

<a id="sym-1224251"></a>

## FAutomationSpecBase::LatentAfterEach

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3601 · function

```
void FAutomationSpecBase::LatentAfterEach(EAsyncExecution Execution,const FTimespan & Timeout,TFunction<void (const FDoneDelegate &)> DoWork)
```

AST · строки 3601–3605

```
3603 Объявляет — const TSharedRef<FSpecDefinitionScope> CurrentScope = DefinitionScopeStack.Last();
3604 Вызывает CurrentScope->AfterEach.Push(MakeShareable(new FAsyncUntilDoneLatentCommand(this, Execution, DoWork, Timeout)))
```

<a id="sym-1224252"></a>

## FAutomationSpecBase::EnsureDefinitions

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3615 · function

```
void FAutomationSpecBase::EnsureDefinitions() const
```

AST · строки 3615–3622

```
3617 Если (!bHasBeenDefined)
3619   Вызывает const_cast<FAutomationSpecBase*>(this)->Define()
3620   Вызывает const_cast<FAutomationSpecBase*>(this)->PostDefine()
```

<a id="sym-1224253"></a>

## FAutomationSpecBase::Define

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3624 · prototype

```
void FAutomationSpecBase::Define()
```

Явное объявление · строки 3624–3624

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1224254"></a>

## FAutomationSpecBase::PostDefine

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3626 · function

```
void FAutomationSpecBase::PostDefine()
```

AST · строки 3626–3690

```
3628 Объявляет — TArray<TSharedRef<FSpecDefinitionScope>> Stack;
3629 Вызывает Stack.Push(RootDefinitionScope.ToSharedRef())
3631 Объявляет — TArray<TSharedRef<IAutomationLatentCommand>> BeforeEach;
3632 Объявляет — TArray<TSharedRef<IAutomationLatentCommand>> AfterEach;
3634 Цикл с условием — while (Stack.Num() > 0)
3636   Объявляет — const TSharedRef<FSpecDefinitionScope> Scope = Stack.Last();
3638   Вызывает BeforeEach.Append(Scope->BeforeEach)
3639   Вызывает AfterEach.Append(Scope->AfterEach)
3641   Цикл — for (int32 ItIndex = 0; ItIndex < Scope->It.Num(); ItIndex++)
3643     Объявляет — TSharedRef<FSpecIt> It = Scope->It[ItIndex];
3645     Объявляет — TSharedRef<FSpec> Spec = MakeShareable(new FSpec());
3646     Записывает в Spec->Id значение It->Id
3647     Записывает в Spec->Description значение It->Description
3648     Записывает в Spec->Filename значение It->Filename
3649     Записывает в Spec->LineNumber значение It->LineNumber
3650     Вызывает Spec->Commands.Append(BeforeEach)
3651     Вызывает Spec->Commands.Add(It->Command)
3653     Цикл — for (int32 AfterEachIndex = AfterEach.Num() - 1; AfterEachIndex >= 0; AfterEachIndex--)
3655       Вызывает Spec->Commands.Add(AfterEach[AfterEachIndex])
3658     Вызывает check(!IdToSpecMap.Contains(Spec->Id))
3659     Вызывает IdToSpecMap.Add(Spec->Id, Spec)
3661   Вызывает Scope->It.Empty()
3663   Если (Scope->Children.Num() > 0)
3665     Вызывает Stack.Append(Scope->Children)
3666     Вызывает Scope->Children.Empty()
3668   Иначе
3670     Цикл с условием — while (Stack.Num() > 0 && Stack.Last()->Children.Num() == 0 && Stack.Last()->It.Num() == 0)
3672       Объявляет — const TSharedRef<FSpecDefinitionScope> PoppedScope = Stack.Pop();
3674       Если (PoppedScope->BeforeEach.Num() > 0)
3676         Вызывает BeforeEach.RemoveAt(BeforeEach.Num() - PoppedScope->BeforeEach.Num(), PoppedScope->BeforeEach.Num())
3679       Если (PoppedScope->AfterEach.Num() > 0)
3681         Вызывает AfterEach.RemoveAt(AfterEach.Num() - PoppedScope->AfterEach.Num(), PoppedScope->AfterEach.Num())
3687 Вызывает RootDefinitionScope.Reset()
3688 Вызывает DefinitionScopeStack.Reset()
3689 Записывает в bHasBeenDefined значение true
```

<a id="sym-1224255"></a>

## FAutomationSpecBase::Redefine

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3692 · function

```
void FAutomationSpecBase::Redefine()
```

AST · строки 3692–3702

```
3694 Вызывает Description.Empty()
3695 Вызывает IdToSpecMap.Empty()
3696 Вызывает RootDefinitionScope.Reset()
3697 Вызывает DefinitionScopeStack.Empty()
3698 Записывает в bHasBeenDefined значение false
3700 Записывает в RootDefinitionScope значение MakeShareable(new FSpecDefinitionScope())
3701 Вызывает DefinitionScopeStack.Push(RootDefinitionScope.ToSharedRef())
```

<a id="sym-1224256"></a>

## FAutomationSpecBase::PushDescription

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3706 · function

```
void FAutomationSpecBase::PushDescription(const FString & InDescription)
```

AST · строки 3706–3710

```
3708 Вызывает LLM_SCOPE_BYNAME(TEXT("AutomationTest/Framework"))
3709 Вызывает Description.Add(InDescription)
```

<a id="sym-1224257"></a>

## FAutomationSpecBase::PopDescription

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3712 · function

```
void FAutomationSpecBase::PopDescription(const FString & InDescription)
```

AST · строки 3712–3715

```
3714 Вызывает Description.RemoveAt(Description.Num() - 1)
```

<a id="sym-1224258"></a>

## FAutomationSpecBase::GetDescription

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3717 · function

```
FString FAutomationSpecBase::GetDescription() const
```

AST · строки 3717–3742

```
3719 Объявляет — FString CompleteDescription;
3720 Цикл — for (int32 Index = 0; Index < Description.Num(); ++Index)
3722   Если (Description[Index].IsEmpty())
3724     Переходит к следующей итерации — continue;
3727   Если (CompleteDescription.IsEmpty())
3729     Записывает в CompleteDescription значение Description[Index]
3731   Иначе
3731     Если (FChar::IsWhitespace(CompleteDescription[CompleteDescription.Len() - 1]) || FChar::IsWhitespace(Description[Index][0]))
3733       Записывает в CompleteDescription значение CompleteDescription + TEXT(".") + Description[Index]
3735     Иначе
3737       Записывает в CompleteDescription значение FString::Printf(TEXT("%s.%s"), *CompleteDescription, *Description[Index])
3741 Возвращает CompleteDescription
```

<a id="sym-1224259"></a>

## FAutomationSpecBase::GetId

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 3744 · function

```
FString FAutomationSpecBase::GetId() const
```

AST · строки 3744–3782

```
3746 Если (Description.Last().EndsWith(TEXT("]")))
3748   Объявляет — FString ItDescription = Description.Last();
3749   Вызывает ItDescription.RemoveAt(ItDescription.Len() - 1)
3751   Объявляет — int32 StartingBraceIndex = INDEX_NONE;
3752   Если (ItDescription.FindLastChar(TEXT('['), StartingBraceIndex) && StartingBraceIndex != ItDescription.Len() - 1)
3754     Объявляет — FString CommandId = ItDescription.RightChop(StartingBraceIndex + 1);
3755     Возвращает CommandId
3759 Объявляет — FString CompleteId;
3760 Цикл — for (int32 Index = 0; Index < Description.Num(); ++Index)
3762   Если (Description[Index].IsEmpty())
3764     Переходит к следующей итерации — continue;
3767   Если (CompleteId.IsEmpty())
3769     Записывает в CompleteId значение Description[Index]
3771   Иначе
3771     Если (FChar::IsWhitespace(CompleteId[CompleteId.Len() - 1]) || FChar::IsWhitespace(Description[Index][0]))
3773       Записывает в CompleteId значение CompleteId + Description[Index]
3775     Иначе
3777       Записывает в CompleteId значение FString::Printf(TEXT("%s %s"), *CompleteId, *Description[Index])
3781 Возвращает CompleteId
```

<a id="sym-1224260"></a>

## FFunctionLatentCommand::FFunctionLatentCommand

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 4741 · function

```
FFunctionLatentCommand::FFunctionLatentCommand(TFunction<bool ()> InLatentPredicate)
```

AST · строки 4741–4744

```
4742 Инициализирует — : LatentPredicate(MoveTemp(InLatentPredicate))
4743 Пустое тело функции.
```

<a id="sym-1224261"></a>

## FFunctionLatentCommand::~FFunctionLatentCommand

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 4746 · prototype

```
FFunctionLatentCommand::~FFunctionLatentCommand()
```

Явное объявление · строки 4746–4746

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1224262"></a>

## FFunctionLatentCommand::Update

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 4748 · function

```
bool FFunctionLatentCommand::Update()
```

Возвращает результат LatentPredicate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4748–4751

```
4750 Возвращает LatentPredicate()
```

<a id="sym-1224263"></a>

## FDelayedFunctionLatentCommand::FDelayedFunctionLatentCommand

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 4761 · function

```
FDelayedFunctionLatentCommand::FDelayedFunctionLatentCommand(TFunction<void ()> InCallback,float InDelay=0.1f)
```

AST · строки 4761–4764

```
4762 Инициализирует — : Callback(MoveTemp(InCallback)) , Delay(InDelay)
4764 Пустое тело функции.
```

<a id="sym-1224264"></a>

## FDelayedFunctionLatentCommand::Update

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 4766 · function

```
bool FDelayedFunctionLatentCommand::Update()
```

AST · строки 4766–4775

```
4768 Объявляет — double NewTime = FPlatformTime::Seconds();
4769 Если ( NewTime - StartTime >= Delay )
4771   Вызывает Callback()
4772   Возвращает true
4774 Возвращает false
```

<a id="sym-1224265"></a>

## FUntilCommand::FUntilCommand

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 4786 · function

```
FUntilCommand::FUntilCommand(TFunction<bool ()> InCallback,TFunction<bool ()> InTimeoutCallback,float InTimeout=5.0f)
```

AST · строки 4786–4790

```
4787 Инициализирует — : Callback(MoveTemp(InCallback)) , TimeoutCallback(MoveTemp(InTimeoutCallback)) , Timeout(InTimeout)
4790 Пустое тело функции.
```

<a id="sym-1224266"></a>

## FUntilCommand::__anonaa47d3300402

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 4794 · function

```
FUntilCommand::__anonaa47d3300402()
```

Лямбда AST · строки 4794–4794

```
4794 Захват лямбды — []
4794 Возвращает true
```

<a id="sym-1224267"></a>

## FUntilCommand::FUntilCommand

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 4792 · function

```
FUntilCommand::FUntilCommand(TFunction<bool ()> InCallback,float InTimeout=5.0f)
```

AST · строки 4792–4796

```
4793 Инициализирует — : Callback(MoveTemp(InCallback)) , TimeoutCallback([]() { return true; }) , Timeout(InTimeout)
4796 Пустое тело функции.
```

<a id="sym-1224268"></a>

## FUntilCommand::Update

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 4798 · function

```
bool FUntilCommand::Update()
```

AST · строки 4798–4813

```
4800 Если ( !Callback() )
4802   Объявляет — const double NewTime = FPlatformTime::Seconds();
4803   Если ( NewTime - StartTime >= Timeout )
4805     Вызывает TimeoutCallback()
4806     Возвращает true
4809   Возвращает false
4812 Возвращает true
```

<a id="sym-1224269"></a>

## IAutomationLatentCommandWithRetriesAndDelays::~IAutomationLatentCommandWithRetriesAndDelays

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 4830 · prototype

```
IAutomationLatentCommandWithRetriesAndDelays::~IAutomationLatentCommandWithRetriesAndDelays()
```

Явное объявление · строки 4830–4830

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1224270"></a>

## IAutomationLatentCommandWithRetriesAndDelays::CommandFailedDueToError

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 4832 · function

```
void IAutomationLatentCommandWithRetriesAndDelays::CommandFailedDueToError(const FString & ErrorMessage)
```

AST · строки 4832–4839

```
4835 Вызывает FAutomationTestFramework::Get().DequeueAllCommands()
4837 Вызывает UE_LOGF(LogLatentCommands, Error, "%ls", *ErrorMessage)
4838 Вызывает GetCurrentTest()->AddError(ErrorMessage)
```

<a id="sym-1224271"></a>

## IAutomationLatentCommandWithRetriesAndDelays::Update

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 4843 · function

```
bool IAutomationLatentCommandWithRetriesAndDelays::Update()
```

AST с фрагментами · строки 4843–4898

```
4845 Если (bHasUnlimitedRetries)
4848   Если (HasExceededMaxTotalRunTime())
4851     Объявляет — FString ErrorMessageText = FString::Printf( TEXT("%s has failed due to exceeding the max allowed run time of %f seconds. ") TEXT("This may be due to an error, or having a single command attempt to do ") TEXT("too many things. If this is not due to an error, consider breaking ") TEXT("up this command into multiple, smaller commands."), *GetTestAndCommandName(), MaxTotalRunTimeInSeconds);
4856     Вызывает CommandFailedDueToError(ErrorMessageText)
4857     Возвращает true
4861 Если (IsDelayTimerRunning())
4863   Возвращает false
4867 Операция — CurrentIteration++
4869 Если (!CanRetry())
4872   Объявляет — FString ErrorMessageText = FString::Printf(TEXT("%s Latent command with retries and delays has failed after %d retries"), *GetTestAndCommandName(), MaxRetries);
4873   Вызывает CommandFailedDueToError(ErrorMessageText)
4874   Возвращает true
4877 Вызывает ResetDelayTimer()
4880 Если (bHasUnlimitedRetries)
4882   Вызывает UE_LOGF(LogLatentCommands, Log, "%ls Executing Attempt %d.", *GetTestAndCommandName(), CurrentIteration)
4884 Иначе
4886   Вызывает UE_LOGF(LogLatentCommands, Log, "%ls Executing Attempt %d of %d.", *GetTestAndCommandName(), CurrentIteration, MaxRetries)
4889 Если (Execute())
4892   Вызывает UE_LOGF(LogLatentCommands, Log, "%ls Completed Successfully, total run time: %f seconds.", *GetTestAndCommandName(), GetCurrentRunTime())
4894   Возвращает true
4897 Возвращает false
```

<a id="sym-1224272"></a>

## IAutomationLatentCommandWithRetriesAndDelays::Execute

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 4902 · prototype

```
bool IAutomationLatentCommandWithRetriesAndDelays::Execute()
```

Явное объявление · строки 4902–4902

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1224273"></a>

## IAutomationLatentCommandWithRetriesAndDelays::IAutomationLatentCommandWithRetriesAndDelays

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 4912 · function

```
IAutomationLatentCommandWithRetriesAndDelays::IAutomationLatentCommandWithRetriesAndDelays()
```

AST · строки 4912–4912

```
4912 Пустое тело функции.
```

<a id="sym-1224274"></a>

## IAutomationLatentCommandWithRetriesAndDelays::IAutomationLatentCommandWithRetriesAndDelays

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 4915 · function

```
IAutomationLatentCommandWithRetriesAndDelays::IAutomationLatentCommandWithRetriesAndDelays(const FString InCommandClassName,const int32 InMaxRetries,const double InWaitTimeBetweenRuns)
```

AST · строки 4915–4931

```
4916 Инициализирует — :CommandClassName(InCommandClassName) , MaxRetries(InMaxRetries < 0 ? 0 : InMaxRetries) , bHasUnlimitedRetries(InMaxRetries == 0) , DelayTimeInSeconds(InWaitTimeBetweenRuns)
4922 Записывает в DelayStartTime значение FPlatformTime::Seconds() - InWaitTimeBetweenRuns
4925 Если (bHasUnlimitedRetries)
4928   Вызывает UE_LOGF(LogLatentCommands, Warning, "%ls has been set to Unlimited retries. Will be using MaxTotalRunTime to prevent " "running forever. Default time is set at 300 seconds. If this is not enough time, " "make sure to override this in your Execute() loop.", *GetTestAndCommandName())
```

<a id="sym-1224275"></a>

## IAutomationLatentCommandWithRetriesAndDelays::ResetDelayTimer

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 4934 · function

```
void IAutomationLatentCommandWithRetriesAndDelays::ResetDelayTimer()
```

AST · строки 4934–4937

```
4936 Записывает в DelayStartTime значение FPlatformTime::Seconds()
```

<a id="sym-1224276"></a>

## IAutomationLatentCommandWithRetriesAndDelays::IsDelayTimerRunning

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 4940 · function

```
bool IAutomationLatentCommandWithRetriesAndDelays::IsDelayTimerRunning() const
```

AST · строки 4940–4944

```
4943 Возвращает (FPlatformTime::Seconds() - DelayStartTime) < DelayTimeInSeconds
```

<a id="sym-1224277"></a>

## IAutomationLatentCommandWithRetriesAndDelays::HasExceededMaxTotalRunTime

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 4947 · function

```
bool IAutomationLatentCommandWithRetriesAndDelays::HasExceededMaxTotalRunTime()
```

AST · строки 4947–4950

```
4949 Возвращает MaxTotalRunTimeInSeconds - GetCurrentRunTime() < 0
```

<a id="sym-1224278"></a>

## IAutomationLatentCommandWithRetriesAndDelays::CanRetry

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 4954 · function

```
bool IAutomationLatentCommandWithRetriesAndDelays::CanRetry() const
```

AST · строки 4954–4957

```
4956 Возвращает (CurrentIteration <= MaxRetries) || MaxRetries == 0
```

<a id="sym-1224279"></a>

## IAutomationLatentCommandWithRetriesAndDelays::GetTestAndCommandName

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 4960 · function

```
FString IAutomationLatentCommandWithRetriesAndDelays::GetTestAndCommandName() const
```

AST · строки 4960–4964

```
4963 Возвращает FString::Printf(TEXT("Test: %s - Command: %s - "), *GetCurrentTest()->GetTestFullName(), *CommandClassName)
```

<a id="sym-1224280"></a>

## IAutomationLatentCommandWithRetriesAndDelays::GetCurrentTest

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 4966 · function

```
FAutomationTestBase * IAutomationLatentCommandWithRetriesAndDelays::GetCurrentTest() const
```

AST · строки 4966–4969

```
4968 Возвращает FAutomationTestFramework::Get().GetCurrentTest()
```

<a id="sym-1224281"></a>

## IAutomationLatentCommandWithRetriesAndDelays::OverrideMaxTotalRunTimeInSeconds

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 4971 · function

```
void IAutomationLatentCommandWithRetriesAndDelays::OverrideMaxTotalRunTimeInSeconds(double OverrideValue)
```

Выполняет присваивание MaxTotalRunTimeInSeconds из OverrideValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4971–4974

```
4973 Записывает в MaxTotalRunTimeInSeconds значение OverrideValue
```

<a id="sym-1224282"></a>

## AxisDisplayInfo::GetAxisDisplayCoordinateSystem

Source/Runtime/Core/Public/Misc/AxisDisplayInfo.h, строка 21 · prototype

```
EAxisList::Type AxisDisplayInfo::GetAxisDisplayCoordinateSystem()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198541)

Комментарий исходника

```
Gets the axis display coordinate system to use.

The return value may be driven by the config system and therefore
it should not be cached until the editor has finished loading.

@return The display coordinate system, either EAxisList::XYZ or EAxisList::LeftUpForward
```

<a id="sym-1224283"></a>

## AxisDisplayInfo::GetAxisDisplayName

Source/Runtime/Core/Public/Misc/AxisDisplayInfo.h, строка 32 · prototype

```
FText AxisDisplayInfo::GetAxisDisplayName(EAxisList::Type Axis)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198542)

Комментарий исходника

```
Gets the display name to use for the given axis.

The return value may be driven by the config system and therefore
it should not be cached until the editor has finished loading.

@param Axis The axis whose display name you are requesting
@return The display name corresponding to the given axis
```

<a id="sym-1224284"></a>

## AxisDisplayInfo::GetAxisDisplayNameShort

Source/Runtime/Core/Public/Misc/AxisDisplayInfo.h, строка 43 · prototype

```
FText AxisDisplayInfo::GetAxisDisplayNameShort(EAxisList::Type Axis)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198543)

Комментарий исходника

```
Gets the short display name to use for the given axis.

The return value may be driven by the config system and therefore
it should not be cached until the editor has finished loading.

@param Axis The axis whose short display name you are requesting
@return The short display name corresponding to the given axis
```

<a id="sym-1224285"></a>

## AxisDisplayInfo::GetAxisToolTip

Source/Runtime/Core/Public/Misc/AxisDisplayInfo.h, строка 45 · prototype

```
FText AxisDisplayInfo::GetAxisToolTip(EAxisList::Type Axis)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198544)

<a id="sym-1224286"></a>

## AxisDisplayInfo::GetAxisColor

Source/Runtime/Core/Public/Misc/AxisDisplayInfo.h, строка 56 · prototype

```
FLinearColor AxisDisplayInfo::GetAxisColor(EAxisList::Type Axis)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198545)

Комментарий исходника

```
Gets the color to use for the given axis.

The return value may be driven by the config system and therefore
it should not be cached until the editor has finished loading.

@param Axis The axis whose color you are requesting
@return The color corresponding to the given axis
```

<a id="sym-1224287"></a>

## AxisDisplayInfo::UseForwardRightUpDisplayNames

Source/Runtime/Core/Public/Misc/AxisDisplayInfo.h, строка 64 · prototype

```
bool AxisDisplayInfo::UseForwardRightUpDisplayNames()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198546)

Комментарий исходника

```
Gets whether or not the engine uses forward/right/up nomenclature for display names.

The return value may be driven by the config system and therefore
it should not be cached until the editor has finished loading.
```

<a id="sym-1224288"></a>

## AxisDisplayInfo::GetRotationAxisName

Source/Runtime/Core/Public/Misc/AxisDisplayInfo.h, строка 66 · prototype

```
FText AxisDisplayInfo::GetRotationAxisName(EAxisList::Type Axis)
```

Реализация для этой записи пока не установлена.

<a id="sym-1224289"></a>

## AxisDisplayInfo::GetRotationAxisNameShort

Source/Runtime/Core/Public/Misc/AxisDisplayInfo.h, строка 67 · prototype

```
FText AxisDisplayInfo::GetRotationAxisNameShort(EAxisList::Type Axis)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198547)

<a id="sym-1224290"></a>

## AxisDisplayInfo::GetRotationAxisToolTip

Source/Runtime/Core/Public/Misc/AxisDisplayInfo.h, строка 68 · prototype

```
FText AxisDisplayInfo::GetRotationAxisToolTip(EAxisList::Type Axis)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198548)

<a id="sym-1224291"></a>

## AxisDisplayInfo::GetTransformAxisSwizzle

Source/Runtime/Core/Public/Misc/AxisDisplayInfo.h, строка 76 · prototype

```
FIntVector4 AxisDisplayInfo::GetTransformAxisSwizzle()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198549)

Комментарий исходника

```
Default swizzle for displaying axis in transform displays
Swizzle maps from the default X, Y, Z, W positions to new position
{ 1, 2, 0, 3 } would map position 0 to fetch Y, position 1 to fetch Z, etc
```

<a id="sym-1224292"></a>

## IAxisDisplayInfo::~IAxisDisplayInfo

Source/Runtime/Core/Public/Misc/AxisDisplayInfo.h, строка 82 · prototype

```
IAxisDisplayInfo::~IAxisDisplayInfo()
```

Явное объявление · строки 82–82

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1224293"></a>

## IAxisDisplayInfo::GetModularFeatureName

Source/Runtime/Core/Public/Misc/AxisDisplayInfo.h, строка 84 · function

```
FName IAxisDisplayInfo::GetModularFeatureName()
```

AST · строки 84–88

```
86 Объявляет — static const FName Name = "AxisDisplayInfo";
87 Возвращает Name
```

<a id="sym-1224294"></a>

## IAxisDisplayInfo::GetAxisDisplayCoordinateSystem

Source/Runtime/Core/Public/Misc/AxisDisplayInfo.h, строка 98 · prototype

```
EAxisList::Type IAxisDisplayInfo::GetAxisDisplayCoordinateSystem() const
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1224295"></a>

## IAxisDisplayInfo::GetAxisToolTip

Source/Runtime/Core/Public/Misc/AxisDisplayInfo.h, строка 103 · prototype

```
FText IAxisDisplayInfo::GetAxisToolTip(EAxisList::Type Axis) const
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1224296"></a>

## IAxisDisplayInfo::GetAxisDisplayName

Source/Runtime/Core/Public/Misc/AxisDisplayInfo.h, строка 111 · prototype

```
FText IAxisDisplayInfo::GetAxisDisplayName(EAxisList::Type Axis)
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1224297"></a>

## IAxisDisplayInfo::GetAxisDisplayNameShort

Source/Runtime/Core/Public/Misc/AxisDisplayInfo.h, строка 119 · prototype

```
FText IAxisDisplayInfo::GetAxisDisplayNameShort(EAxisList::Type Axis)
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1224298"></a>

## IAxisDisplayInfo::GetAxisColor

Source/Runtime/Core/Public/Misc/AxisDisplayInfo.h, строка 127 · prototype

```
FLinearColor IAxisDisplayInfo::GetAxisColor(EAxisList::Type Axis)
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1224299"></a>

## IAxisDisplayInfo::GetRotationAxisToolTip

Source/Runtime/Core/Public/Misc/AxisDisplayInfo.h, строка 132 · prototype

```
FText IAxisDisplayInfo::GetRotationAxisToolTip(EAxisList::Type Axis) const
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1224300"></a>

## IAxisDisplayInfo::GetRotationAxisName

Source/Runtime/Core/Public/Misc/AxisDisplayInfo.h, строка 137 · prototype

```
FText IAxisDisplayInfo::GetRotationAxisName(EAxisList::Type Axis)
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1224301"></a>

## IAxisDisplayInfo::GetRotationAxisNameShort

Source/Runtime/Core/Public/Misc/AxisDisplayInfo.h, строка 142 · prototype

```
FText IAxisDisplayInfo::GetRotationAxisNameShort(EAxisList::Type Axis)
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1224302"></a>

## IAxisDisplayInfo::DefaultAxisComponentDisplaySwizzle

Source/Runtime/Core/Public/Misc/AxisDisplayInfo.h, строка 149 · prototype

```
FIntVector4 IAxisDisplayInfo::DefaultAxisComponentDisplaySwizzle() const
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1224303"></a>

## IAxisDisplayInfo::UseForwardRightUpDisplayNames

Source/Runtime/Core/Public/Misc/AxisDisplayInfo.h, строка 154 · prototype

```
bool IAxisDisplayInfo::UseForwardRightUpDisplayNames()
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1224304"></a>

## FBase64::Encode

Source/Runtime/Core/Public/Misc/Base64.h, строка 32 · prototype

```
FString FBase64::Encode(const FString & Source,EBase64Mode Mode=EBase64Mode::Standard)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198550)

Комментарий исходника

```
Encodes a FString into a Base64 string

@param Source The string data to convert
@param Mode The mode to use for encoding. Default is EBase64Mode::Standard

@return A string that encodes the binary data in a way that can be safely transmitted via various Internet protocols
```

<a id="sym-1224305"></a>

## FBase64::Encode

Source/Runtime/Core/Public/Misc/Base64.h, строка 42 · prototype

```
FString FBase64::Encode(const TArray<uint8> & Source,EBase64Mode Mode=EBase64Mode::Standard)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198551)

Комментарий исходника

```
Encodes a binary uint8 array into a Base64 string

@param Source The binary data to convert
@param Mode The mode to use for encoding. Default is EBase64Mode::Standard

@return A string that encodes the binary data in a way that can be safely transmitted via various Internet protocols
```

<a id="sym-1224306"></a>

## FBase64::Encode

Source/Runtime/Core/Public/Misc/Base64.h, строка 53 · prototype

```
FString FBase64::Encode(const uint8 * Source,uint32 Length,EBase64Mode Mode=EBase64Mode::Standard)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198552)

Комментарий исходника

```
Encodes the source into a Base64 string

@param Source The binary data to encode
@param Length Length of the binary data to be encoded
@param Mode The mode to use for encoding. Default is EBase64Mode::Standard

@return Base64 encoded string containing the binary data.
```

<a id="sym-1224307"></a>

## FBase64::Encode

Source/Runtime/Core/Public/Misc/Base64.h, строка 66 · prototype

```
uint32 FBase64::Encode(const uint8 * Source,uint32 Length,CharType * Dest,EBase64Mode Mode=EBase64Mode::Standard)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198553)

Комментарий исходника

```
Encodes the source into a Base64 string, storing it in a preallocated buffer.

@param Source The binary data to encode
@param Length Length of the binary data to be encoded
@param Dest Buffer to receive the encoded data. Must be large enough to contain the entire output data (see GetEncodedDataSize()). Can point to the same buffer as Source
@param Mode The mode to use for encoding. Default is EBase64Mode::Standard

@return The length of the encoded data
```

<a id="sym-1224308"></a>

## FBase64::GetEncodedDataSize

Source/Runtime/Core/Public/Misc/Base64.h, строка 75 · function

```
uint32 FBase64::GetEncodedDataSize(uint32 NumBytes)
```

AST · строки 75–78

```
77 Возвращает ((NumBytes + 2) / 3) * 4
```

<a id="sym-1224309"></a>

## FBase64::Decode

Source/Runtime/Core/Public/Misc/Base64.h, строка 89 · prototype

```
bool FBase64::Decode(const FString & Source,FString & OutDest,EBase64Mode Mode=EBase64Mode::Standard)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198557)

Комментарий исходника

```
Decodes a Base64 string into a FString

@param Source The Base64 encoded string
@param OutDest Receives the decoded string data
@param Mode The mode to use for decoding. Default is EBase64Mode::Standard

@return true if the buffer was decoded, false if it was invalid.
```

<a id="sym-1224310"></a>

## FBase64::Decode

Source/Runtime/Core/Public/Misc/Base64.h, строка 100 · prototype

```
bool FBase64::Decode(const FString & Source,TArray<uint8> & Dest,EBase64Mode Mode=EBase64Mode::Standard)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198558)

Комментарий исходника

```
Decodes a Base64 string into an array of bytes

@param Source The Base64 encoded string
@param Dest Array to receive the decoded data
@param Mode The mode to use for decoding. Default is EBase64Mode::Standard

@return true if the buffer was decoded, false if it was invalid.
```

<a id="sym-1224311"></a>

## FBase64::Decode

Source/Runtime/Core/Public/Misc/Base64.h, строка 113 · prototype

```
bool FBase64::Decode(const CharType * Source,uint32 Length,uint8 * Dest,EBase64Mode Mode=EBase64Mode::Standard)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198559)

Комментарий исходника

```
Decodes a Base64 string into a preallocated buffer

@param Source The Base64 encoded string
@param Length Length of the Base64 encoded string
@param Dest Buffer to receive the decoded data.  Must be large enough to contain the entire output data (see GetDecodedDataSize()). Can point to the same buffer as Source
@param Mode The mode to use for decoding. Default is EBase64Mode::Standard

@return true if the buffer was decoded, false if it was invalid.
```

<a id="sym-1224312"></a>

## FBase64::GetDecodedDataSize

Source/Runtime/Core/Public/Misc/Base64.h, строка 122 · prototype

```
uint32 FBase64::GetDecodedDataSize(const FString & Source)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198563)

Комментарий исходника

```
Determine the decoded data size for the incoming base64 encoded string

@param Source The Base64 encoded string

@return The size in bytes of the decoded data
```

<a id="sym-1224313"></a>

## FBase64::GetDecodedDataSize

Source/Runtime/Core/Public/Misc/Base64.h, строка 133 · prototype

```
uint32 FBase64::GetDecodedDataSize(const CharType * Source,uint32 Length)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198564)

Комментарий исходника

```
Determine the decoded data size for the incoming base64 encoded string

@param Source The Base64 encoded string
@param Length Length of the Base64 encoded string

@return The size in bytes of the decoded data
```

<a id="sym-1224314"></a>

## FBase64::GetMaxDecodedDataSize

Source/Runtime/Core/Public/Misc/Base64.h, строка 142 · function

```
uint32 FBase64::GetMaxDecodedDataSize(uint32 NumChars)
```

AST · строки 142–145

```
144 Возвращает ((NumChars * 3) + 3) / 4
```

<a id="sym-1224315"></a>

## FBufferedOutputDevice::SetVerbosity

Source/Runtime/Core/Public/Misc/BufferedOutputDevice.h, строка 21 · function

```
void FBufferedOutputDevice::SetVerbosity(ELogVerbosity::Type Verbosity)
```

Выполняет присваивание FilterLevel из Verbosity. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 21–21

```
21 Записывает в FilterLevel значение Verbosity
```

<a id="sym-1224316"></a>

## FBufferedOutputDevice::Serialize

Source/Runtime/Core/Public/Misc/BufferedOutputDevice.h, строка 22 · prototype

```
void FBufferedOutputDevice::Serialize(const TCHAR * InData,ELogVerbosity::Type Verbosity,const FName & Category)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198567)

<a id="sym-1224317"></a>

## FBufferedOutputDevice::GetContents

Source/Runtime/Core/Public/Misc/BufferedOutputDevice.h, строка 23 · prototype

```
void FBufferedOutputDevice::GetContents(TArray<FBufferedLine> & DestBuffer)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198568)

<a id="sym-1224318"></a>

## FBufferedOutputDevice::RedirectTo

Source/Runtime/Core/Public/Misc/BufferedOutputDevice.h, строка 26 · prototype

```
void FBufferedOutputDevice::RedirectTo(FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198569)

Комментарий исходника

```
Pushes buffered lines into the specified output device.
```

<a id="sym-1224319"></a>

## FBufferedOutputDevice::FBufferedOutputDevice

Source/Runtime/Core/Public/Misc/BufferedOutputDevice.h, строка 28 · prototype

```
FBufferedOutputDevice::FBufferedOutputDevice()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198565)

<a id="sym-1224320"></a>

## FBufferedOutputDevice::~FBufferedOutputDevice

Source/Runtime/Core/Public/Misc/BufferedOutputDevice.h, строка 29 · prototype

```
FBufferedOutputDevice::~FBufferedOutputDevice()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198566)

<a id="sym-1224321"></a>

## Internal::ByteSwapGeneric16

Source/Runtime/Core/Public/Misc/ByteSwap.h, строка 15 · function

```
UE_FORCEINLINE_HINT uint16 Internal::ByteSwapGeneric16(uint16 Value)
```

AST · строки 15–18

```
17 Возвращает (BYTESWAP_ORDER16_unsigned(Value))
```

<a id="sym-1224322"></a>

## Internal::ByteSwapGeneric32

Source/Runtime/Core/Public/Misc/ByteSwap.h, строка 20 · function

```
UE_FORCEINLINE_HINT uint32 Internal::ByteSwapGeneric32(uint32 Value)
```

AST · строки 20–23

```
22 Возвращает (BYTESWAP_ORDER32_unsigned(Value))
```

<a id="sym-1224323"></a>

## Internal::ByteSwapGeneric64

Source/Runtime/Core/Public/Misc/ByteSwap.h, строка 25 · function

```
uint64 Internal::ByteSwapGeneric64(uint64 Value)
```

AST · строки 25–30

```
27 Записывает в Value значение ((Value << 8) & 0xFF00FF00FF00FF00ULL ) | ((Value >> 8) & 0x00FF00FF00FF00FFULL)
28 Записывает в Value значение ((Value << 16) & 0xFFFF0000FFFF0000ULL ) | ((Value >> 16) & 0x0000FFFF0000FFFFULL)
29 Возвращает (Value << 32) | (Value >> 32)
```

<a id="sym-1224324"></a>

## BYTESWAP_ORDER16

Source/Runtime/Core/Public/Misc/ByteSwap.h, строка 50 · function

```
uint16 BYTESWAP_ORDER16(uint16 Val)
```

AST · строки 50–57

```
52 Ветка препроцессора — #if defined(UE_BYTESWAP_INTRINSIC_PRIVATE_16)
53   Возвращает UE_BYTESWAP_INTRINSIC_PRIVATE_16(Val)
54   Ветка препроцессора — #else
55     Возвращает Internal::ByteSwapGeneric16(Val)
```

<a id="sym-1224325"></a>

## BYTESWAP_ORDER16

Source/Runtime/Core/Public/Misc/ByteSwap.h, строка 59 · function

```
UE_FORCEINLINE_HINT int16 BYTESWAP_ORDER16(int16 Val)
```

AST · строки 59–62

```
61 Возвращает static_cast<int16>(BYTESWAP_ORDER16(static_cast<uint16>(Val)))
```

<a id="sym-1224326"></a>

## BYTESWAP_ORDER32

Source/Runtime/Core/Public/Misc/ByteSwap.h, строка 64 · function

```
uint32 BYTESWAP_ORDER32(uint32 Val)
```

AST · строки 64–71

```
66 Ветка препроцессора — #if defined(UE_BYTESWAP_INTRINSIC_PRIVATE_32)
67   Возвращает UE_BYTESWAP_INTRINSIC_PRIVATE_32(Val)
68   Ветка препроцессора — #else
69     Возвращает Internal::ByteSwapGeneric32(Val)
```

<a id="sym-1224327"></a>

## BYTESWAP_ORDER32

Source/Runtime/Core/Public/Misc/ByteSwap.h, строка 73 · function

```
UE_FORCEINLINE_HINT int32 BYTESWAP_ORDER32(int32 val)
```

AST · строки 73–76

```
75 Возвращает static_cast<int32>(BYTESWAP_ORDER32(static_cast<uint32>(val)))
```

<a id="sym-1224328"></a>

## BYTESWAP_ORDER64

Source/Runtime/Core/Public/Misc/ByteSwap.h, строка 78 · function

```
uint64 BYTESWAP_ORDER64(uint64 Value)
```

AST · строки 78–85

```
80 Ветка препроцессора — #if defined(UE_BYTESWAP_INTRINSIC_PRIVATE_64)
81   Возвращает UE_BYTESWAP_INTRINSIC_PRIVATE_64(Value)
82   Ветка препроцессора — #else
83     Возвращает Internal::ByteSwapGeneric64(Value)
```

<a id="sym-1224329"></a>

## BYTESWAP_ORDER64

Source/Runtime/Core/Public/Misc/ByteSwap.h, строка 87 · function

```
UE_FORCEINLINE_HINT int64 BYTESWAP_ORDER64(int64 Value)
```

AST · строки 87–90

```
89 Возвращает static_cast<int64>(BYTESWAP_ORDER64(static_cast<uint64>(Value)))
```

<a id="sym-1224330"></a>

## BYTESWAP_ORDERF

Source/Runtime/Core/Public/Misc/ByteSwap.h, строка 92 · function

```
float BYTESWAP_ORDERF(float val)
```

AST · строки 92–96

```
94 Объявляет — uint32 uval = BYTESWAP_ORDER32(*reinterpret_cast<const uint32*>(&val));
95 Возвращает *reinterpret_cast<const float*>(&uval)
```

<a id="sym-1224331"></a>

## BYTESWAP_ORDERD

Source/Runtime/Core/Public/Misc/ByteSwap.h, строка 98 · function

```
double BYTESWAP_ORDERD(double val)
```

AST · строки 98–102

```
100 Объявляет — uint64 uval = BYTESWAP_ORDER64(*reinterpret_cast<const uint64*>(&val));
101 Возвращает *reinterpret_cast<const double*>(&uval)
```

<a id="sym-1224332"></a>

## BYTESWAP_ORDER_TCHARARRAY

Source/Runtime/Core/Public/Misc/ByteSwap.h, строка 106 · function

```
UE_FORCEINLINE_HINT void BYTESWAP_ORDER_TCHARARRAY(TCHAR * str)
```

AST · строки 106–111

```
108 Операция — static_assert(sizeof(TCHAR) == 1, "Assuming TCHAR is 1 byte wide.");
```

<a id="sym-1224333"></a>

## BYTESWAP_ORDER_TCHARARRAY

Source/Runtime/Core/Public/Misc/ByteSwap.h, строка 115 · function

```
void BYTESWAP_ORDER_TCHARARRAY(TCHAR * str)
```

AST · строки 115–122

```
117 Операция — static_assert(sizeof(TCHAR) == sizeof(uint16), "Assuming TCHAR is 2 bytes wide.");
118 Цикл — for (TCHAR* c = str; *c; ++c)
120   Записывает в *c значение BYTESWAP_ORDER16(static_cast<uint16>(*c))
```

<a id="sym-1224334"></a>

## ByteSwap

Source/Runtime/Core/Public/Misc/ByteSwap.h, строка 152 · prototype

```
T ByteSwap(T Value)
```

Употребления имени в той же области · [строка 72](symbols-1237.md#sym-1236367) · [строка 83](symbols-1237.md#sym-1236369) · [строка 94](symbols-1237.md#sym-1236371)

Комментарий исходника

```
Implementations that better mix with generic template code.
```

<a id="sym-1224335"></a>

## ByteSwap

Source/Runtime/Core/Public/Misc/ByteSwap.h, строка 153 · function

```
int16 ByteSwap(int16 Value)
```

Возвращает результат BYTESWAP_ORDER16 с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–153

```
153 Возвращает BYTESWAP_ORDER16(Value)
```

<a id="sym-1224336"></a>

## ByteSwap

Source/Runtime/Core/Public/Misc/ByteSwap.h, строка 154 · function

```
uint16 ByteSwap(uint16 Value)
```

Возвращает результат BYTESWAP_ORDER16 с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–154

```
154 Возвращает BYTESWAP_ORDER16(Value)
```

<a id="sym-1224337"></a>

## ByteSwap

Source/Runtime/Core/Public/Misc/ByteSwap.h, строка 155 · function

```
int32 ByteSwap(int32 Value)
```

Возвращает результат BYTESWAP_ORDER32 с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–155

```
155 Возвращает BYTESWAP_ORDER32(Value)
```

<a id="sym-1224338"></a>

## ByteSwap

Source/Runtime/Core/Public/Misc/ByteSwap.h, строка 156 · function

```
uint32 ByteSwap(uint32 Value)
```

Возвращает результат BYTESWAP_ORDER32 с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–156

```
156 Возвращает BYTESWAP_ORDER32(Value)
```

<a id="sym-1224339"></a>

## ByteSwap

Source/Runtime/Core/Public/Misc/ByteSwap.h, строка 157 · function

```
int64 ByteSwap(int64 Value)
```

Возвращает результат BYTESWAP_ORDER64 с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–157

```
157 Возвращает BYTESWAP_ORDER64(Value)
```

<a id="sym-1224340"></a>

## ByteSwap

Source/Runtime/Core/Public/Misc/ByteSwap.h, строка 158 · function

```
uint64 ByteSwap(uint64 Value)
```

Возвращает результат BYTESWAP_ORDER64 с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–158

```
158 Возвращает BYTESWAP_ORDER64(Value)
```

<a id="sym-1224341"></a>

## ByteSwap

Source/Runtime/Core/Public/Misc/ByteSwap.h, строка 159 · function

```
float ByteSwap(float Value)
```

Возвращает результат BYTESWAP_ORDERF с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–159

```
159 Возвращает BYTESWAP_ORDERF(Value)
```

<a id="sym-1224342"></a>

## ByteSwap

Source/Runtime/Core/Public/Misc/ByteSwap.h, строка 160 · function

```
double ByteSwap(double Value)
```

Возвращает результат BYTESWAP_ORDERD с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–160

```
160 Возвращает BYTESWAP_ORDERD(Value)
```

<a id="sym-1224343"></a>

## ByteSwap

Source/Runtime/Core/Public/Misc/ByteSwap.h, строка 161 · function

```
char16_t ByteSwap(char16_t Value)
```

AST · строки 161–161

```
161 Возвращает static_cast<char16_t>(BYTESWAP_ORDER16(static_cast<uint16>(Value)))
```

<a id="sym-1224344"></a>

## StaticEnum

Source/Runtime/Core/Public/Misc/CString.h, строка 32 · prototype

```
UEnum * StaticEnum()
```

Реализация для этой записи пока не установлена.

<a id="sym-1224345"></a>

## StaticEnum

Source/Runtime/Core/Public/Misc/CString.h, строка 49 · prototype

```
UEnum * StaticEnum()
```

Реализация для этой записи пока не установлена.

<a id="sym-1224346"></a>

## FToBoolHelper::FromCStringAnsi

Source/Runtime/Core/Public/Misc/CString.h, строка 55 · prototype

```
bool FToBoolHelper::FromCStringAnsi(const ANSICHAR * String)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198570)

<a id="sym-1224347"></a>

## FToBoolHelper::FromCStringWide

Source/Runtime/Core/Public/Misc/CString.h, строка 56 · prototype

```
bool FToBoolHelper::FromCStringWide(const WIDECHAR * String)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198571)

<a id="sym-1224348"></a>

## FToBoolHelper::FromCStringUtf8

Source/Runtime/Core/Public/Misc/CString.h, строка 57 · prototype

```
bool FToBoolHelper::FromCStringUtf8(const UTF8CHAR * String)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198572)

<a id="sym-1224349"></a>

## TCString::IsPureAnsi

Source/Runtime/Core/Public/Misc/CString.h, строка 76 · function

```
bool TCString::IsPureAnsi(const CharType * Str)
```

AST · строки 76–108

```
78 Если (std::is_same_v<CharType, ANSICHAR>)
80   Возвращает true
82 Иначе
82   Если (std::is_same_v<CharType, WIDECHAR>)
84     Цикл — for (; *Str; Str++)
86       Если (*Str > 0x7f)
88         Возвращает false
91     Возвращает true
93   Иначе
93     Если (std::is_same_v<CharType, UTF8CHAR>)
95       Цикл — for (; *Str; Str++)
97         Если ((uint8)*Str > 0x7f)
99           Возвращает false
102       Возвращает true
104     Иначе
106       Операция — static_assert(sizeof(CharType) == 0, "Not supported");
```

<a id="sym-1224350"></a>

## TCString::IsPureAnsi

Source/Runtime/Core/Public/Misc/CString.h, строка 110 · function

```
bool TCString::IsPureAnsi(const CharType * Str,const SIZE_T StrLen)
```

AST · строки 110–142

```
112 Если (std::is_same_v<CharType, ANSICHAR>)
114   Возвращает true
116 Иначе
116   Если (std::is_same_v<CharType, WIDECHAR>)
118     Цикл — for (SIZE_T Idx = 0; Idx < StrLen; Idx++, Str++)
120       Если (*Str > 0x7f)
122         Возвращает false
125     Возвращает true
127   Иначе
127     Если (std::is_same_v<CharType, UTF8CHAR>)
129       Цикл — for (SIZE_T Idx = 0; Idx < StrLen; Idx++, Str++)
131         Если ((uint8)*Str > 0x7f)
133           Возвращает false
136       Возвращает true
138     Иначе
140       Операция — static_assert(sizeof(CharType) == 0, "Not supported");
```

<a id="sym-1224351"></a>

## TCString::IsNumeric

Source/Runtime/Core/Public/Misc/CString.h, строка 148 · function

```
bool TCString::IsNumeric(const CharType * Str)
```

AST · строки 148–175

```
150 Если (*Str == '-' || *Str == '+')
152   Операция — Str++
155 Объявляет — bool bHasDot = false;
156 Цикл с условием — while (*Str != '\0')
158   Если (*Str == '.')
160     Если (bHasDot)
162       Возвращает false
164     Записывает в bHasDot значение true
166   Иначе
166     Если (!TChar<CharType>::IsDigit(*Str))
168       Возвращает false
171   Операция — ++Str
174 Возвращает true
```

<a id="sym-1224352"></a>

## TCString::Strcpy

Source/Runtime/Core/Public/Misc/CString.h, строка 185 · prototype

```
UE_FORCEINLINE_HINT CharType * TCString::Strcpy(CharType * Dest,const CharType * Src)
```

Комментарий исходника

```
strcpy wrapper

@param Dest - destination string to copy to
@param Destcount - size of Dest in characters
@param Src - source string
@return destination string
```

<a id="sym-1224353"></a>

## TCString::Strcpy

Source/Runtime/Core/Public/Misc/CString.h, строка 190 · prototype

```
CharType * TCString::Strcpy(CharType * Dest,SIZE_T DestCount,const CharType * Src)
```

[Разбор связанной реализации](symbols-1225.md#sym-1224415)

Комментарий исходника

```
This version was deprecated because Strcpy taking a size field does not match the CRT strcpy, and on some platforms the size field was being ignored.
If the memzeroing causes a performance problem, request a new function StrcpyTruncate.
```

<a id="sym-1224354"></a>

## TCString::Strncpy

Source/Runtime/Core/Public/Misc/CString.h, строка 200 · prototype

```
CharType * TCString::Strncpy(CharType * Dest,const CharType * Src,SIZE_T MaxLen)
```

[Разбор связанной реализации](symbols-1225.md#sym-1224416)

Комментарий исходника

```
Copy a string with length checking. Behavior differs from strncpy in that last character is zeroed. 

@param Dest - destination buffer to copy to
@param Src - source buffer to copy from
@param MaxLen - max length of the buffer (including null-terminator)
@return pointer to resulting string buffer
```

<a id="sym-1224355"></a>

## TCString::Strcpy

Source/Runtime/Core/Public/Misc/CString.h, строка 211 · function

```
UE_FORCEINLINE_HINT CharType * TCString::Strcpy(CharType (& Dest)[DestCount],const CharType * Src)
```

Возвращает результат Strncpy с аргументами  Dest, Src, DestCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–214

```
213 Возвращает Strncpy( Dest, Src, DestCount)
```

<a id="sym-1224356"></a>

## TCString::Strcat

Source/Runtime/Core/Public/Misc/CString.h, строка 224 · prototype

```
UE_FORCEINLINE_HINT CharType * TCString::Strcat(CharType * Dest,const CharType * Src)
```

Комментарий исходника

```
strcat wrapper

@param Dest - destination string to copy to
@param Destcount - size of Dest in characters
@param Src - source string
@return destination string
```

<a id="sym-1224357"></a>

## TCString::Strcat

Source/Runtime/Core/Public/Misc/CString.h, строка 228 · prototype

```
CharType * TCString::Strcat(CharType * Dest,SIZE_T DestSize,const CharType * Src)
```

[Разбор связанной реализации](symbols-1225.md#sym-1224418)

Комментарий исходника

```
This version was deprecated because Strcat taking a size field does not match the CRT strcat, and on some platforms the size field was being ignored.
```

<a id="sym-1224358"></a>

## TCString::Strcat

Source/Runtime/Core/Public/Misc/CString.h, строка 239 · function

```
UE_FORCEINLINE_HINT CharType * TCString::Strcat(CharType (& Dest)[DestCount],const CharType * Src)
```

Возвращает результат StrncatTruncateDest с аргументами  Dest, DestCount, Src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–242

```
241 Возвращает StrncatTruncateDest( Dest, DestCount, Src)
```

<a id="sym-1224359"></a>

## TCString::Strncat

Source/Runtime/Core/Public/Misc/CString.h, строка 246 · function

```
CharType * TCString::Strncat(CharType * Dest,const CharType * Src,int32 DestSize)
```

Возвращает результат StrncatTruncateDest с аргументами Dest, DestSize, Src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–249

```
248 Возвращает StrncatTruncateDest(Dest, DestSize, Src)
```

<a id="sym-1224360"></a>

## TCString::StrncatTruncateSrc

Source/Runtime/Core/Public/Misc/CString.h, строка 262 · function

```
CharType * TCString::StrncatTruncateSrc(CharType * Dest,const CharType * Src,int32 SrcLen)
```

AST · строки 262–277

```
264 Если (SrcLen <= 0 || !*Src)
266   Возвращает Dest
268 Объявляет — CharType* NewDest = Dest + Strlen(Dest);
269 Объявляет — int32 AppendedCount = 0;
270 Тело цикла — do
272   Записывает в *NewDest++ значение *Src++
273   Операция — ++AppendedCount
270 Условие продолжения — (AppendedCount < SrcLen && *Src)
275 Записывает в *NewDest значение CharType(0)
276 Возвращает Dest
```

<a id="sym-1224361"></a>

## TCString::StrncatTruncateDest

Source/Runtime/Core/Public/Misc/CString.h, строка 290 · function

```
CharType * TCString::StrncatTruncateDest(CharType * Dest,int32 DestSize,const CharType * Src)
```

AST · строки 290–309

```
292 Если (!*Src)
294   Возвращает Dest
296 Объявляет — int32 Len = Strlen(Dest);
297 Если (Len + 1 >= DestSize)
299   Возвращает Dest
301 Объявляет — CharType* NewDest = Dest + Len;
302 Тело цикла — do
304   Записывает в *NewDest++ значение *Src++
305   Операция — ++Len
302 Условие продолжения — (*Src && Len + 1 < DestSize)
307 Записывает в *NewDest значение CharType(0)
308 Возвращает Dest
```

<a id="sym-1224362"></a>

## TCString::Strupr

Source/Runtime/Core/Public/Misc/CString.h, строка 318 · prototype

```
UE_FORCEINLINE_HINT CharType * TCString::Strupr(CharType * Dest,SIZE_T DestCount)
```

Комментарий исходника

```
strupr wrapper

@param Dest - destination string to convert
@param Destcount - size of Dest in characters
@return destination string
```

<a id="sym-1224363"></a>

## TCString::Strupr

Source/Runtime/Core/Public/Misc/CString.h, строка 329 · function

```
UE_FORCEINLINE_HINT CharType * TCString::Strupr(CharType (& Dest)[DestCount])
```

Возвращает результат Strupr с аргументами  Dest, DestCount . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 329–332

```
331 Возвращает Strupr( Dest, DestCount )
```

<a id="sym-1224364"></a>

## TCString::Strcmp

Source/Runtime/Core/Public/Misc/CString.h, строка 337 · prototype

```
UE_FORCEINLINE_HINT int32 TCString::Strcmp(const CharType * String1,const CharType * String2)
```

[Разбор связанной реализации](symbols-1225.md#sym-1224420)

Комментарий исходника

```
strcmp wrapper
```

<a id="sym-1224365"></a>

## TCString::Strncmp

Source/Runtime/Core/Public/Misc/CString.h, строка 342 · prototype

```
UE_FORCEINLINE_HINT int32 TCString::Strncmp(const CharType * String1,const CharType * String2,SIZE_T Count)
```

[Разбор связанной реализации](symbols-1225.md#sym-1224421)

Комментарий исходника

```
strncmp wrapper
```

<a id="sym-1224366"></a>

## TCString::Stricmp

Source/Runtime/Core/Public/Misc/CString.h, строка 347 · prototype

```
UE_FORCEINLINE_HINT int32 TCString::Stricmp(const CharType * String1,const CharType * String2)
```

[Разбор связанной реализации](symbols-1225.md#sym-1224422)

Комментарий исходника

```
stricmp wrapper
```

<a id="sym-1224367"></a>

## TCString::Strnicmp

Source/Runtime/Core/Public/Misc/CString.h, строка 352 · prototype

```
UE_FORCEINLINE_HINT int32 TCString::Strnicmp(const CharType * String1,const CharType * String2,SIZE_T Count)
```

[Разбор связанной реализации](symbols-1225.md#sym-1224423)

Комментарий исходника

```
strnicmp wrapper
```

<a id="sym-1224368"></a>

## TCString::Spc

Source/Runtime/Core/Public/Misc/CString.h, строка 361 · prototype

```
const CharType * TCString::Spc(int32 NumSpaces)
```

Комментарий исходника

```
Returns a static string that is filled with a variable number of spaces

@param NumSpaces Number of spaces to put into the string, max of 255

@return The string of NumSpaces spaces.
```

<a id="sym-1224369"></a>

## TCString::Tab

Source/Runtime/Core/Public/Misc/CString.h, строка 370 · prototype

```
const CharType * TCString::Tab(int32 NumTabs)
```

Комментарий исходника

```
Returns a static string that is filled with a variable number of tabs

@param NumTabs Number of tabs to put into the string, max of 255

@return The string of NumTabs tabs.
```

<a id="sym-1224370"></a>

## TCString::Strfind

Source/Runtime/Core/Public/Misc/CString.h, строка 375 · prototype

```
const CharType * TCString::Strfind(const CharType * Str,const CharType * Find,bool bSkipQuotedChars=false)
```

Комментарий исходника

```
Find string in string, case sensitive, requires non-alphanumeric lead-in.
```

<a id="sym-1224371"></a>

## TCString::Strifind

Source/Runtime/Core/Public/Misc/CString.h, строка 380 · prototype

```
const CharType * TCString::Strifind(const CharType * Str,const CharType * Find,bool bSkipQuotedChars=false)
```

Комментарий исходника

```
Find string in string, case insensitive, requires non-alphanumeric lead-in.
```

<a id="sym-1224372"></a>

## TCString::StrfindDelim

Source/Runtime/Core/Public/Misc/CString.h, строка 386 · prototype

```
const CharType * TCString::StrfindDelim(const CharType * Str,const CharType * Find,const CharType * Delim=LITERAL (CharType," \t,"))
```

Комментарий исходника

```
Finds string in string, case insensitive, requires the string be surrounded by one the specified
delimiters, or the start or end of the string.
```

<a id="sym-1224373"></a>

## TCString::Stristr

Source/Runtime/Core/Public/Misc/CString.h, строка 394 · prototype

```
const CharType * TCString::Stristr(const CharType * Str,const CharType * Find)
```

Комментарий исходника

```
Finds string in string, case insensitive 
@param Str The string to look through
@param Find The string to find inside Str
@return Position in Str if Find was found, otherwise, nullptr. If Find is non-null but empty, returns Str.
```

<a id="sym-1224374"></a>

## TCString::Stristr

Source/Runtime/Core/Public/Misc/CString.h, строка 402 · function

```
CharType * TCString::Stristr(CharType * Str,const CharType * Find)
```

AST · строки 402–402

```
402 Возвращает (CharType*)Stristr((const CharType*)Str, Find)
```

<a id="sym-1224375"></a>

## TCString::Strnistr

Source/Runtime/Core/Public/Misc/CString.h, строка 412 · prototype

```
const CharType * TCString::Strnistr(const CharType * Str,int32 InStrLen,const CharType * Find,int32 FindLen)
```

Комментарий исходника

```
Finds string in string, case insensitive
@param Str The character array to look through
@param InStrLen The length of the Str array
@param Find The character array to find inside Str
@param FindLen The length of the Find array
@return Position in Str if Find was found, otherwise, nullptr. If FindLen is 0, returns Str.
```

<a id="sym-1224376"></a>

## TCString::Strnistr

Source/Runtime/Core/Public/Misc/CString.h, строка 422 · function

```
CharType * TCString::Strnistr(CharType * Str,int32 InStrLen,const CharType * Find,int32 FindLen)
```

AST · строки 422–425

```
424 Возвращает (CharType*)Strnistr((const CharType*)Str, InStrLen, Find, FindLen)
```

<a id="sym-1224377"></a>

## TCString::Strnstr

Source/Runtime/Core/Public/Misc/CString.h, строка 435 · prototype

```
const CharType * TCString::Strnstr(const CharType * Str,int32 InStrLen,const CharType * Find,int32 FindLen)
```

Комментарий исходника

```
Finds string in string, case sensitive
@param Str The character array to look through
@param InStrLen The length of the Str array
@param Find The character array to find inside Str
@param FindLen The length of the Find array
@return Position in Str if Find was found, otherwise, nullptr. If FindLen is 0, returns Str.
```

<a id="sym-1224378"></a>

## TCString::Strnstr

Source/Runtime/Core/Public/Misc/CString.h, строка 445 · function

```
CharType * TCString::Strnstr(CharType * Str,int32 InStrLen,const CharType * Find,int32 FindLen)
```

AST · строки 445–448

```
447 Возвращает (CharType*)Strnstr((const CharType*)Str, InStrLen, Find, FindLen)
```

<a id="sym-1224379"></a>

## TCString::Strlen

Source/Runtime/Core/Public/Misc/CString.h, строка 453 · prototype

```
int32 TCString::Strlen(const CharType * String)
```

Комментарий исходника

```
strlen wrapper
```

<a id="sym-1224380"></a>

## TCString::Strnlen

Source/Runtime/Core/Public/Misc/CString.h, строка 461 · prototype

```
UE_FORCEINLINE_HINT int32 TCString::Strnlen(const CharType * String,SIZE_T StringSize)
```

[Разбор связанной реализации](symbols-1225.md#sym-1224426)

Комментарий исходника

```
Calculate the length of the string up to the given size.
@param String A possibly-null-terminated string in a character array with a size of at least StringSize.
@param StringSize The maximum number of characters to read from String.
@return Length The smaller of StringSize and the number of characters in String before a null character.
```

<a id="sym-1224381"></a>

## TCString::Strstr

Source/Runtime/Core/Public/Misc/CString.h, строка 466 · prototype

```
UE_FORCEINLINE_HINT const CharType * TCString::Strstr(const CharType * String,const CharType * Find)
```

Комментарий исходника

```
strstr wrapper
```

<a id="sym-1224382"></a>

## TCString::Strstr

Source/Runtime/Core/Public/Misc/CString.h, строка 467 · prototype

```
UE_FORCEINLINE_HINT CharType * TCString::Strstr(CharType * String,const CharType * Find)
```

Реализация для этой записи пока не установлена.

<a id="sym-1224383"></a>

## TCString::Strchr

Source/Runtime/Core/Public/Misc/CString.h, строка 472 · prototype

```
UE_FORCEINLINE_HINT const CharType * TCString::Strchr(const CharType * String,CharType c)
```

Комментарий исходника

```
strchr wrapper
```

<a id="sym-1224384"></a>

## TCString::Strchr

Source/Runtime/Core/Public/Misc/CString.h, строка 473 · prototype

```
UE_FORCEINLINE_HINT CharType * TCString::Strchr(CharType * String,CharType c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1224385"></a>

## TCString::Strrchr

Source/Runtime/Core/Public/Misc/CString.h, строка 478 · prototype

```
UE_FORCEINLINE_HINT const CharType * TCString::Strrchr(const CharType * String,CharType c)
```

Комментарий исходника

```
strrchr wrapper
```

<a id="sym-1224386"></a>

## TCString::Strrchr

Source/Runtime/Core/Public/Misc/CString.h, строка 479 · prototype

```
UE_FORCEINLINE_HINT CharType * TCString::Strrchr(CharType * String,CharType c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1224387"></a>

## TCString::Strrstr

Source/Runtime/Core/Public/Misc/CString.h, строка 484 · prototype

```
UE_FORCEINLINE_HINT const CharType * TCString::Strrstr(const CharType * String,const CharType * Find)
```

Комментарий исходника

```
strrstr wrapper
```

<a id="sym-1224388"></a>

## TCString::Strrstr

Source/Runtime/Core/Public/Misc/CString.h, строка 485 · prototype

```
CharType * TCString::Strrstr(CharType * String,const CharType * Find)
```

[Разбор связанной реализации](symbols-1225.md#sym-1224434)

<a id="sym-1224389"></a>

## TCString::Strspn

Source/Runtime/Core/Public/Misc/CString.h, строка 490 · prototype

```
int32 TCString::Strspn(const CharType * String,const CharType * Mask)
```

[Разбор связанной реализации](symbols-1225.md#sym-1224435)

Комментарий исходника

```
strspn wrapper
```

<a id="sym-1224390"></a>

## TCString::Strcspn

Source/Runtime/Core/Public/Misc/CString.h, строка 495 · prototype

```
int32 TCString::Strcspn(const CharType * String,const CharType * Mask)
```

[Разбор связанной реализации](symbols-1225.md#sym-1224436)

Комментарий исходника

```
strcspn wrapper
```

<a id="sym-1224391"></a>

## TCString::Atoi

Source/Runtime/Core/Public/Misc/CString.h, строка 500 · prototype

```
UE_FORCEINLINE_HINT int32 TCString::Atoi(const CharType * String)
```

[Разбор связанной реализации](symbols-1225.md#sym-1224437)

Комментарий исходника

```
atoi wrapper
```

<a id="sym-1224392"></a>

## TCString::Atoi64

Source/Runtime/Core/Public/Misc/CString.h, строка 505 · prototype

```
UE_FORCEINLINE_HINT int64 TCString::Atoi64(const CharType * String)
```

[Разбор связанной реализации](symbols-1225.md#sym-1224438)

Комментарий исходника

```
atoi64 wrapper
```

<a id="sym-1224393"></a>

## TCString::Atof

Source/Runtime/Core/Public/Misc/CString.h, строка 510 · prototype

```
UE_FORCEINLINE_HINT float TCString::Atof(const CharType * String)
```

[Разбор связанной реализации](symbols-1225.md#sym-1224439)

Комментарий исходника

```
atof wrapper
```

<a id="sym-1224394"></a>

## TCString::Atod

Source/Runtime/Core/Public/Misc/CString.h, строка 515 · prototype

```
UE_FORCEINLINE_HINT double TCString::Atod(const CharType * String)
```

[Разбор связанной реализации](symbols-1225.md#sym-1224440)

Комментарий исходника

```
atod wrapper
```

<a id="sym-1224395"></a>

## TCString::ToBool

Source/Runtime/Core/Public/Misc/CString.h, строка 524 · function

```
bool TCString::ToBool(const CharType * String)
```

AST · строки 524–543

```
526 Если (std::is_same_v<CharType, ANSICHAR>)
528   Возвращает FToBoolHelper::FromCStringAnsi(String)
530 Иначе
530   Если (std::is_same_v<CharType, WIDECHAR>)
532     Возвращает FToBoolHelper::FromCStringWide(String)
534   Иначе
534     Если (std::is_same_v<CharType, UTF8CHAR>)
536       Возвращает FToBoolHelper::FromCStringUtf8(String)
538     Иначе
540       Операция — static_assert(sizeof(CharType) == 0, "Not supported");
541       Возвращает false
```

<a id="sym-1224396"></a>

## TCString::Strtoi

Source/Runtime/Core/Public/Misc/CString.h, строка 548 · prototype

```
UE_FORCEINLINE_HINT int32 TCString::Strtoi(const CharType * Start,CharType ** End,int32 Base)
```

[Разбор связанной реализации](symbols-1225.md#sym-1224441)

Комментарий исходника

```
strtoi wrapper
```

<a id="sym-1224397"></a>

## TCString::Strtoi64

Source/Runtime/Core/Public/Misc/CString.h, строка 553 · prototype

```
UE_FORCEINLINE_HINT int64 TCString::Strtoi64(const CharType * Start,CharType ** End,int32 Base)
```

[Разбор связанной реализации](symbols-1225.md#sym-1224442)

Комментарий исходника

```
strtoi wrapper
```

<a id="sym-1224398"></a>

## TCString::Strtoui64

Source/Runtime/Core/Public/Misc/CString.h, строка 558 · prototype

```
UE_FORCEINLINE_HINT uint64 TCString::Strtoui64(const CharType * Start,CharType ** End,int32 Base)
```

[Разбор связанной реализации](symbols-1225.md#sym-1224443)

Комментарий исходника

```
strtoui wrapper
```

<a id="sym-1224399"></a>

## TCString::Strtok

Source/Runtime/Core/Public/Misc/CString.h, строка 563 · prototype

```
UE_FORCEINLINE_HINT CharType * TCString::Strtok(CharType * TokenString,const CharType * Delim,CharType ** Context)
```

Комментарий исходника

```
strtok wrapper
```

<a id="sym-1224400"></a>

## TCString::SprintfImpl

Source/Runtime/Core/Public/Misc/CString.h, строка 566 · prototype

```
int32 VARARGS TCString::SprintfImpl(CharType * Dest,const CharType * Fmt,...)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 583](symbols-1225.md#sym-1224402)

<a id="sym-1224401"></a>

## TCString::SnprintfImpl

Source/Runtime/Core/Public/Misc/CString.h, строка 567 · prototype

```
int32 VARARGS TCString::SnprintfImpl(CharType * Dest,int32 DestSize,const CharType * Fmt,...)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 595](symbols-1225.md#sym-1224403)

<a id="sym-1224402"></a>

## TCString::Sprintf

Source/Runtime/Core/Public/Misc/CString.h, строка 578 · function

```
int32 TCString::Sprintf(CharType * Dest,const FmtType & Fmt,Types...Args)
```

AST · строки 578–584

```
580 Операция — static_assert(TIsArrayOrRefOfTypeByPredicate<FmtType, TIsCharEncodingCompatibleWithCharType>::Value, "Formatting string must be a literal string of a char type compatible with the TCString type.");
581 Операция — static_assert((TIsValidVariadicFunctionArg<Types>::Value && ...), "Invalid argument(s) passed to TCString::Sprintf");
583 Возвращает SprintfImpl(Dest, (const CharType*)Fmt, Args...)
```

<a id="sym-1224403"></a>

## TCString::Snprintf

Source/Runtime/Core/Public/Misc/CString.h, строка 590 · function

```
int32 TCString::Snprintf(CharType * Dest,int32 DestSize,const FmtType & Fmt,Types...Args)
```

AST · строки 590–596

```
592 Операция — static_assert(TIsArrayOrRefOfTypeByPredicate<FmtType, TIsCharEncodingCompatibleWithCharType>::Value, "Formatting string must be a literal string of a char type compatible with the TCString type.");
593 Операция — static_assert((TIsValidVariadicFunctionArg<Types>::Value && ...), "Invalid argument(s) passed to TCString::Snprintf");
595 Возвращает SnprintfImpl(Dest, DestSize, (const CharType*)Fmt, Args...)
```

<a id="sym-1224404"></a>

## TCString::FormatV

Source/Runtime/Core/Public/Misc/CString.h, строка 618 · function

```
UE_REWRITE int32 TCString::FormatV(CharType * Dest,SIZE_T DestSize,const CharType * Format,va_list Args)
```

Возвращает результат FPlatformString::FormatV с аргументами Dest, DestSize, Format, Args. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 618–621

```
620 Возвращает FPlatformString::FormatV(Dest, DestSize, Format, Args)
```

<a id="sym-1224405"></a>

## TCString::GetVarArgs

Source/Runtime/Core/Public/Misc/CString.h, строка 632 · prototype

```
UE_FORCEINLINE_HINT int32 TCString::GetVarArgs(CharType * Dest,SIZE_T DestSize,const CharType * & Fmt,va_list ArgPtr)
```

[Разбор связанной реализации](symbols-1225.md#sym-1224445)

Комментарий исходника

```
Helper function to write formatted output using an argument list

@param Dest - destination string buffer
@param DestSize - size of destination buffer
@param Fmt - string to print
@param Args - argument list
@return number of characters written or -1 if truncated
```

<a id="sym-1224406"></a>

## TCString::Spc

Source/Runtime/Core/Public/Misc/CString.h, строка 658 · function

```
const typename TCString<T>::CharType * TCString::Spc(int32 NumSpaces)
```

AST · строки 658–662

```
660 Вызывает check(NumSpaces >= 0 && NumSpaces <= TCStringSpcHelper<T>::MAX_SPACES)
661 Возвращает TCStringSpcHelper<T>::SpcArray + TCStringSpcHelper<T>::MAX_SPACES - NumSpaces
```

<a id="sym-1224407"></a>

## TCString::Tab

Source/Runtime/Core/Public/Misc/CString.h, строка 665 · function

```
const typename TCString<T>::CharType * TCString::Tab(int32 NumTabs)
```

AST · строки 665–669

```
667 Вызывает check(NumTabs >= 0 && NumTabs <= TCStringSpcHelper<T>::MAX_TABS)
668 Возвращает TCStringSpcHelper<T>::TabArray + TCStringSpcHelper<T>::MAX_TABS - NumTabs
```

<a id="sym-1224408"></a>

## TCString::Strfind

Source/Runtime/Core/Public/Misc/CString.h, строка 675 · function

```
const typename TCString<T>::CharType * TCString::Strfind(const CharType * Str,const CharType * Find,bool bSkipQuotedChars)
```

AST · строки 675–720

```
677 Если (Find == NULL || Str == NULL)
679   Возвращает NULL
682 Объявляет — bool Alnum = 0;
683 Объявляет — CharType f = *Find;
684 Объявляет — int32 Length = Strlen(Find++) - 1;
685 Объявляет — CharType c = *Str++;
686 Если (bSkipQuotedChars)
688   Объявляет — bool bInQuotedStr = false;
689   Цикл с условием — while (c)
691     Если (!bInQuotedStr && !Alnum && c == f && !Strncmp(Str, Find, Length))
693       Возвращает Str - 1
695     Записывает в Alnum значение (c >= LITERAL(CharType, 'A') && c <= LITERAL(CharType, 'Z')) || (c >= LITERAL(CharType, 'a') && c <= LITERAL(CharType, 'z')) || (c >= LITERAL(CharType, '0') && c <= LITERAL(CharType, '9'))
698     Если (c == LITERAL(CharType, '"'))
700       Записывает в bInQuotedStr значение !bInQuotedStr
702     Записывает в c значение *Str++
705 Иначе
707   Цикл с условием — while (c)
709     Если (!Alnum && c == f && !Strncmp(Str, Find, Length))
711       Возвращает Str - 1
713     Записывает в Alnum значение (c >= LITERAL(CharType, 'A') && c <= LITERAL(CharType, 'Z')) || (c >= LITERAL(CharType, 'a') && c <= LITERAL(CharType, 'z')) || (c >= LITERAL(CharType, '0') && c <= LITERAL(CharType, '9'))
716     Записывает в c значение *Str++
719 Возвращает NULL
```

<a id="sym-1224409"></a>

## TCString::Strifind

Source/Runtime/Core/Public/Misc/CString.h, строка 726 · function

```
const typename TCString<T>::CharType * TCString::Strifind(const CharType * Str,const CharType * Find,bool bSkipQuotedChars)
```

AST · строки 726–778

```
728 Если ( Find == NULL || Str == NULL )
730   Возвращает NULL
733 Объявляет — bool Alnum = 0;
734 Объявляет — CharType f = ( *Find < LITERAL(CharType, 'a') || *Find > LITERAL(CharType, 'z') ) ? (*Find) : (CharType)(*Find + LITERAL(CharType,'A') - LITERAL(CharType,'a'));
735 Объявляет — int32 Length = Strlen(Find++)-1;
736 Объявляет — CharType c = *Str++;
738 Если (bSkipQuotedChars)
740   Объявляет — bool bInQuotedStr = false;
741   Цикл с условием — while( c )
743     Если ( c >= LITERAL(CharType, 'a') && c <= LITERAL(CharType, 'z') )
745       Обновляет c операцией += с LITERAL(CharType, 'A') - LITERAL(CharType, 'a')
747     Если ( !bInQuotedStr && !Alnum && c==f && !Strnicmp(Str,Find,Length) )
749       Возвращает Str-1
751     Записывает в Alnum значение (c>=LITERAL(CharType,'A') && c<=LITERAL(CharType,'Z')) || (c>=LITERAL(CharType,'0') && c<=LITERAL(CharType,'9'))
753     Если (c == LITERAL(CharType, '"'))
755       Записывает в bInQuotedStr значение !bInQuotedStr
757     Записывает в c значение *Str++
760 Иначе
762   Цикл с условием — while( c )
764     Если ( c >= LITERAL(CharType, 'a') && c <= LITERAL(CharType, 'z') )
766       Обновляет c операцией += с LITERAL(CharType, 'A') - LITERAL(CharType, 'a')
768     Если ( !Alnum && c==f && !Strnicmp(Str,Find,Length) )
770       Возвращает Str-1
772     Записывает в Alnum значение (c>=LITERAL(CharType,'A') && c<=LITERAL(CharType,'Z')) || (c>=LITERAL(CharType,'0') && c<=LITERAL(CharType,'9'))
774     Записывает в c значение *Str++
777 Возвращает NULL
```

<a id="sym-1224410"></a>

## TCString::StrfindDelim

Source/Runtime/Core/Public/Misc/CString.h, строка 785 · function

```
const typename TCString<T>::CharType * TCString::StrfindDelim(const CharType * Str,const CharType * Find,const CharType * Delim)
```

AST · строки 785–824

```
787 Если ( Find == NULL || Str == NULL )
789   Возвращает NULL
792 Объявляет — int32 Length = Strlen(Find);
793 Объявляет — const T* Found = Stristr(Str, Find);
794 Если ( Found )
797   Если ( (Found==Str || Strchr(Delim, Found[-1])!=NULL) && // either first char, or following a delim (Found[Length]==LITERAL(CharType,'\0') || Strchr(Delim, Found[Length])!=NULL) )
800     Возвращает Found
804   Цикл — for(;;)
806     Записывает в Str значение Found+1
807     Записывает в Found значение Stristr(Str, Find)
809     Если ( Found == NULL )
811       Возвращает NULL
815     Если ( (Strchr(Delim, Found[-1])!=NULL) && // match is following a delim (Found[Length]==LITERAL(CharType,'\0') || Strchr(Delim, Found[Length])!=NULL) )
818       Возвращает Found
823 Возвращает NULL
```

<a id="sym-1224411"></a>

## TCString::Stristr

Source/Runtime/Core/Public/Misc/CString.h, строка 833 · function

```
const typename TCString<T>::CharType * TCString::Stristr(const CharType * Str,const CharType * Find)
```

AST · строки 833–872

```
839 Если ( Find == nullptr || Str == nullptr )
841   Возвращает nullptr
845 Объявляет — CharType FindInitial = TChar<CharType>::ToUpper(*Find);
846 Если (!FindInitial)
849   Возвращает Str
852 Объявляет — int32 Length = Strlen(Find++) - 1;
854 Объявляет — CharType StrChar = *Str++;
856 Цикл с условием — while (StrChar)
859   Записывает в StrChar значение TChar<CharType>::ToUpper(StrChar)
861   Если (StrChar == FindInitial && !Strnicmp(Str, Find, Length))
864     Возвращает Str-1
867   Записывает в StrChar значение *Str++
871 Возвращает nullptr
```

<a id="sym-1224412"></a>

## TCString::Strnistr

Source/Runtime/Core/Public/Misc/CString.h, строка 875 · function

```
const typename TCString<T>::CharType * TCString::Strnistr(const CharType * Str,int32 InStrLen,const CharType * Find,int32 FindLen)
```

AST · строки 875–916

```
877 Если (FindLen <= 0)
879   Вызывает checkf(FindLen >= 0, TEXT("Invalid FindLen: %d"), FindLen)
880   Возвращает Str
882 Если (InStrLen < FindLen)
884   Вызывает checkf(InStrLen >= 0, TEXT("Invalid InStrLen: %d"), InStrLen)
885   Возвращает nullptr
887 Если (Find == nullptr || Str == nullptr)
889   Возвращает nullptr
893 Объявляет — CharType FindInitial = TChar<CharType>::ToUpper(*Find);
895 Объявляет — int32 FindSuffixLength = FindLen - 1;
896 Объявляет — const CharType* FindSuffix = Find + 1;
899 Объявляет — const CharType* StrLastChance = Str + InStrLen - FindLen;
900 Цикл с условием — while (Str <= StrLastChance)
902   Объявляет — CharType StrChar = *Str++;
905   Записывает в StrChar значение TChar<CharType>::ToUpper(StrChar)
907   Если (StrChar == FindInitial && !Strnicmp(Str, FindSuffix, FindSuffixLength))
910     Возвращает Str - 1
915 Возвращает nullptr
```

<a id="sym-1224413"></a>

## TCString::Strnstr

Source/Runtime/Core/Public/Misc/CString.h, строка 919 · function

```
const typename TCString<T>::CharType * TCString::Strnstr(const CharType * Str,int32 InStrLen,const CharType * Find,int32 FindLen)
```

AST · строки 919–1016

```
921 Если (FindLen <= 0)
923   Вызывает checkf(FindLen >= 0, TEXT("Invalid FindLen: %d"), FindLen)
924   Возвращает Str
926 Если (InStrLen < FindLen)
928   Вызывает checkf(InStrLen >= 0, TEXT("Invalid InStrLen: %d"), InStrLen)
929   Возвращает nullptr
931 Если (Find == nullptr || Str == nullptr)
933   Возвращает nullptr
937 Объявляет — const CharType FindInitial = *Find;
939 Объявляет — const int32 FindSuffixLength = FindLen - 1;
940 Объявляет — const CharType* FindSuffix = Find + 1;
943 Объявляет — const CharType* StrLastChance = Str + InStrLen - FindLen;
945 Если (sizeof(CharType) >= 1 && sizeof(CharType) <= 2)
947   Объявляет — constexpr uint64 SignBit = sizeof(CharType) == 1 ? 0x80ull : 0x8000ull;
948   Объявляет — constexpr uint64 Mask = sizeof(CharType) == 1 ? 0xFFull : 0xFFFFull;
949   Объявляет — constexpr uint64 Ones64 = sizeof(CharType) == 1 ? 0x0101010101010101ull : 0x0001000100010001ull;
950   Объявляет — constexpr uint64 Positive64 = sizeof(CharType) == 1 ? 0x7F7F7F7F7F7F7F7Full : 0x7FFF7FFF7FFF7FFFull;
951   Объявляет — constexpr uint64 SignBit64 = sizeof(CharType) == 1 ? 0x8080808080808080ull : 0x8000800080008000ull;
952   Объявляет — constexpr uint64 CharPer64 = sizeof(uint64) / sizeof(CharType);
953   Объявляет — constexpr uint64 BitPerChar = sizeof(CharType) == 1 ? 8 : 16;
955   Обновляет InStrLen операцией -= с FindSuffixLength
956   Если (InStrLen >= CharPer64)
959     Цикл — for (; (UPTRINT(Str) & (BitPerChar-1)) && InStrLen > 1; --InStrLen)
961       Объявляет — CharType StrChar = *Str++;
964       Если (StrChar == FindInitial && !TCString<CharType>::Strncmp(Str, FindSuffix, FindSuffixLength))
967         Возвращает Str - 1
972     Объявляет — const uint64 FindInitial64 = (uint64)FindInitial * Ones64;
974     Цикл — for (; InStrLen >= (int32)CharPer64; Str += CharPer64, InStrLen -= (int32)CharPer64)
976       Объявляет — uint64 StrValue = *(const uint64*)Str;
984       Записывает в StrValue значение ~(StrValue ^ FindInitial64)
985       Записывает в StrValue значение ((StrValue & Positive64) + Ones64) & (StrValue & SignBit64)
988       Если (StrValue)
990         Цикл — for (const CharType* InnerStr = Str; StrValue; StrValue >>= BitPerChar, ++InnerStr)
992           Если ((StrValue & Mask) == SignBit && !TCString<CharType>::Strncmp(InnerStr + 1, FindSuffix, FindSuffixLength))
994             Возвращает InnerStr
1002 Цикл с условием — while (Str <= StrLastChance)
1004   Объявляет — CharType StrChar = *Str++;
1007   Если (StrChar == FindInitial && !Strncmp(Str, FindSuffix, FindSuffixLength))
1010     Возвращает Str - 1
1015 Возвращает nullptr
```

<a id="sym-1224414"></a>

## TCString::Strcpy

Source/Runtime/Core/Public/Misc/CString.h, строка 1019 · function

```
UE_FORCEINLINE_HINT typename TCString<T>::CharType * TCString::Strcpy(CharType * Dest,const CharType * Src)
```

Возвращает результат FPlatformString::Strcpy с аргументами Dest, Src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1019–1022

```
1021 Возвращает FPlatformString::Strcpy(Dest, Src)
```

<a id="sym-1224415"></a>

## TCString::Strcpy

Source/Runtime/Core/Public/Misc/CString.h, строка 1025 · function

```
TCString<T>::CharType * TCString::Strcpy(CharType * Dest,SIZE_T DestCount,const CharType * Src)
```

AST с фрагментами · строки 1025–1030

```
1027 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return FPlatformString::Strcpy(Dest, DestCount, Src);
1029 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1224416"></a>

## TCString::Strncpy

Source/Runtime/Core/Public/Misc/CString.h, строка 1033 · function

```
TCString<T>::CharType * TCString::Strncpy(CharType * Dest,const CharType * Src,SIZE_T MaxLen)
```

AST · строки 1033–1037

```
1035 Вызывает FPlatformString::Strncpy(Dest, Src, MaxLen)
1036 Возвращает Dest
```

<a id="sym-1224417"></a>

## TCString::Strcat

Source/Runtime/Core/Public/Misc/CString.h, строка 1040 · function

```
UE_FORCEINLINE_HINT typename TCString<T>::CharType * TCString::Strcat(CharType * Dest,const CharType * Src)
```

Возвращает результат FPlatformString::Strcat с аргументами Dest, Src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1040–1043

```
1042 Возвращает FPlatformString::Strcat(Dest, Src)
```

<a id="sym-1224418"></a>

## TCString::Strcat

Source/Runtime/Core/Public/Misc/CString.h, строка 1046 · function

```
TCString<T>::CharType * TCString::Strcat(CharType * Dest,SIZE_T DestCount,const CharType * Src)
```

AST с фрагментами · строки 1046–1051

```
1048 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return FPlatformString::Strcat(Dest, DestCount, Src);
1050 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1224419"></a>

## TCString::Strupr

Source/Runtime/Core/Public/Misc/CString.h, строка 1054 · function

```
UE_FORCEINLINE_HINT typename TCString<T>::CharType * TCString::Strupr(CharType * Dest,SIZE_T DestCount)
```

Возвращает результат FPlatformString::Strupr с аргументами Dest, DestCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1054–1057

```
1056 Возвращает FPlatformString::Strupr(Dest, DestCount)
```

<a id="sym-1224420"></a>

## TCString::Strcmp

Source/Runtime/Core/Public/Misc/CString.h, строка 1060 · function

```
UE_FORCEINLINE_HINT int32 TCString::Strcmp(const CharType * String1,const CharType * String2)
```

Возвращает результат FPlatformString::Strcmp с аргументами String1, String2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1060–1063

```
1062 Возвращает FPlatformString::Strcmp(String1, String2)
```

<a id="sym-1224421"></a>

## TCString::Strncmp

Source/Runtime/Core/Public/Misc/CString.h, строка 1066 · function

```
UE_FORCEINLINE_HINT int32 TCString::Strncmp(const CharType * String1,const CharType * String2,SIZE_T Count)
```

Возвращает результат FPlatformString::Strncmp с аргументами String1, String2, Count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1066–1069

```
1068 Возвращает FPlatformString::Strncmp(String1, String2, Count)
```

<a id="sym-1224422"></a>

## TCString::Stricmp

Source/Runtime/Core/Public/Misc/CString.h, строка 1072 · function

```
UE_FORCEINLINE_HINT int32 TCString::Stricmp(const CharType * String1,const CharType * String2)
```

Возвращает результат FPlatformString::Stricmp с аргументами String1, String2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1072–1075

```
1074 Возвращает FPlatformString::Stricmp(String1, String2)
```

<a id="sym-1224423"></a>

## TCString::Strnicmp

Source/Runtime/Core/Public/Misc/CString.h, строка 1078 · function

```
UE_FORCEINLINE_HINT int32 TCString::Strnicmp(const CharType * String1,const CharType * String2,SIZE_T Count)
```

Возвращает результат FPlatformString::Strnicmp с аргументами String1, String2, Count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1078–1081

```
1080 Возвращает FPlatformString::Strnicmp(String1, String2, Count)
```

<a id="sym-1224424"></a>

## UE::Core::Private::Strlen32

Source/Runtime/Core/Public/Misc/CString.h, строка 1085 · prototype

```
int32 UE::Core::Private::Strlen32(const UTF32CHAR * String)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198573)

<a id="sym-1224425"></a>

## TCString::Strlen

Source/Runtime/Core/Public/Misc/CString.h, строка 1089 · function

```
UE_NODEBUG int32 TCString::Strlen(const CharType * String)
```

AST · строки 1089–1099

```
1091 Если (std::is_same_v<T, UTF32CHAR>)
1093   Возвращает UE::Core::Private::Strlen32(String)
1095 Иначе
1097   Возвращает FPlatformString::Strlen(String)
```

<a id="sym-1224426"></a>

## TCString::Strnlen

Source/Runtime/Core/Public/Misc/CString.h, строка 1102 · function

```
UE_FORCEINLINE_HINT int32 TCString::Strnlen(const CharType * String,SIZE_T StringSize)
```

Возвращает результат FPlatformString::Strnlen с аргументами String, StringSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1102–1105

```
1104 Возвращает FPlatformString::Strnlen(String, StringSize)
```

<a id="sym-1224427"></a>

## TCString::Strstr

Source/Runtime/Core/Public/Misc/CString.h, строка 1108 · function

```
UE_FORCEINLINE_HINT const typename TCString<T>::CharType * TCString::Strstr(const CharType * String,const CharType * Find)
```

Возвращает результат FPlatformString::Strstr с аргументами String, Find. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1108–1111

```
1110 Возвращает FPlatformString::Strstr(String, Find)
```

<a id="sym-1224428"></a>

## TCString::Strstr

Source/Runtime/Core/Public/Misc/CString.h, строка 1114 · function

```
UE_FORCEINLINE_HINT typename TCString<T>::CharType * TCString::Strstr(CharType * String,const CharType * Find)
```

AST · строки 1114–1117

```
1116 Возвращает (CharType*)FPlatformString::Strstr(String, Find)
```

<a id="sym-1224429"></a>

## TCString::Strchr

Source/Runtime/Core/Public/Misc/CString.h, строка 1120 · function

```
UE_FORCEINLINE_HINT const typename TCString<T>::CharType * TCString::Strchr(const CharType * String,CharType c)
```

Возвращает результат FPlatformString::Strchr с аргументами String, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1120–1123

```
1122 Возвращает FPlatformString::Strchr(String, c)
```

<a id="sym-1224430"></a>

## TCString::Strchr

Source/Runtime/Core/Public/Misc/CString.h, строка 1126 · function

```
UE_FORCEINLINE_HINT typename TCString<T>::CharType * TCString::Strchr(CharType * String,CharType c)
```

AST · строки 1126–1129

```
1128 Возвращает (CharType*)FPlatformString::Strchr(String, c)
```

<a id="sym-1224431"></a>

## TCString::Strrchr

Source/Runtime/Core/Public/Misc/CString.h, строка 1132 · function

```
UE_FORCEINLINE_HINT const typename TCString<T>::CharType * TCString::Strrchr(const CharType * String,CharType c)
```

Возвращает результат FPlatformString::Strrchr с аргументами String, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1132–1135

```
1134 Возвращает FPlatformString::Strrchr(String, c)
```

<a id="sym-1224432"></a>

## TCString::Strrchr

Source/Runtime/Core/Public/Misc/CString.h, строка 1138 · function

```
UE_FORCEINLINE_HINT typename TCString<T>::CharType * TCString::Strrchr(CharType * String,CharType c)
```

AST · строки 1138–1141

```
1140 Возвращает (CharType*)FPlatformString::Strrchr(String, c)
```

<a id="sym-1224433"></a>

## TCString::Strrstr

Source/Runtime/Core/Public/Misc/CString.h, строка 1144 · function

```
UE_FORCEINLINE_HINT const typename TCString<T>::CharType * TCString::Strrstr(const CharType * String,const CharType * Find)
```

AST · строки 1144–1147

```
1146 Возвращает Strrstr((CharType*)String, Find)
```

<a id="sym-1224434"></a>

## TCString::Strrstr

Source/Runtime/Core/Public/Misc/CString.h, строка 1150 · function

```
TCString<T>::CharType * TCString::Strrstr(CharType * String,const CharType * Find)
```

AST · строки 1150–1173

```
1152 Если (String == nullptr || Find == nullptr)
1154   Возвращает nullptr
1156 Если (*Find == (CharType)0)
1158   Возвращает String + Strlen(String)
1161 Объявляет — CharType* Result = nullptr;
1162 Цикл — for (;;)
1164   Объявляет — CharType* Found = Strstr(String, Find);
1165   Если (!Found)
1167     Возвращает Result
1170   Записывает в Result значение Found
1171   Записывает в String значение Found + 1
```

<a id="sym-1224435"></a>

## TCString::Strspn

Source/Runtime/Core/Public/Misc/CString.h, строка 1176 · function

```
int32 TCString::Strspn(const CharType * String,const CharType * Mask)
```

AST · строки 1176–1196

```
1178 Объявляет — const CharType* StringIt = String;
1179 Цикл с условием — while (*StringIt)
1181   Цикл — for (const CharType* MaskIt = Mask; *MaskIt; ++MaskIt)
1183     Если (*StringIt == *MaskIt)
1185       Переходит к метке — goto NextChar;
1189   Возвращает UE_PTRDIFF_TO_INT32(StringIt - String)
1191   Операция — NextChar: ++StringIt;
1195 Возвращает UE_PTRDIFF_TO_INT32(StringIt - String)
```

<a id="sym-1224436"></a>

## TCString::Strcspn

Source/Runtime/Core/Public/Misc/CString.h, строка 1199 · function

```
int32 TCString::Strcspn(const CharType * String,const CharType * Mask)
```

AST · строки 1199–1216

```
1201 Объявляет — const CharType* StringIt = String;
1202 Цикл с условием — while (*StringIt)
1204   Цикл — for (const CharType* MaskIt = Mask; *MaskIt; ++MaskIt)
1206     Если (*StringIt == *MaskIt)
1208       Возвращает UE_PTRDIFF_TO_INT32(StringIt - String)
1212   Операция — ++StringIt
1215 Возвращает UE_PTRDIFF_TO_INT32(StringIt - String)
```

<a id="sym-1224437"></a>

## TCString::Atoi

Source/Runtime/Core/Public/Misc/CString.h, строка 1219 · function

```
UE_FORCEINLINE_HINT int32 TCString::Atoi(const CharType * String)
```

Возвращает результат FPlatformString::Atoi с аргументами String. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1219–1222

```
1221 Возвращает FPlatformString::Atoi(String)
```

<a id="sym-1224438"></a>

## TCString::Atoi64

Source/Runtime/Core/Public/Misc/CString.h, строка 1225 · function

```
UE_FORCEINLINE_HINT int64 TCString::Atoi64(const CharType * String)
```

Возвращает результат FPlatformString::Atoi64 с аргументами String. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1225–1228

```
1227 Возвращает FPlatformString::Atoi64(String)
```

<a id="sym-1224439"></a>

## TCString::Atof

Source/Runtime/Core/Public/Misc/CString.h, строка 1231 · function

```
UE_FORCEINLINE_HINT float TCString::Atof(const CharType * String)
```

Возвращает результат FPlatformString::Atof с аргументами String. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1231–1234

```
1233 Возвращает FPlatformString::Atof(String)
```

<a id="sym-1224440"></a>

## TCString::Atod

Source/Runtime/Core/Public/Misc/CString.h, строка 1237 · function

```
UE_FORCEINLINE_HINT double TCString::Atod(const CharType * String)
```

Возвращает результат FPlatformString::Atod с аргументами String. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1237–1240

```
1239 Возвращает FPlatformString::Atod(String)
```

<a id="sym-1224441"></a>

## TCString::Strtoi

Source/Runtime/Core/Public/Misc/CString.h, строка 1243 · function

```
UE_FORCEINLINE_HINT int32 TCString::Strtoi(const CharType * Start,CharType ** End,int32 Base)
```

Возвращает результат FPlatformString::Strtoi с аргументами Start, End, Base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1243–1246

```
1245 Возвращает FPlatformString::Strtoi(Start, End, Base)
```

<a id="sym-1224442"></a>

## TCString::Strtoi64

Source/Runtime/Core/Public/Misc/CString.h, строка 1249 · function

```
UE_FORCEINLINE_HINT int64 TCString::Strtoi64(const CharType * Start,CharType ** End,int32 Base)
```

Возвращает результат FPlatformString::Strtoi64 с аргументами Start, End, Base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1249–1252

```
1251 Возвращает FPlatformString::Strtoi64(Start, End, Base)
```

<a id="sym-1224443"></a>

## TCString::Strtoui64

Source/Runtime/Core/Public/Misc/CString.h, строка 1255 · function

```
UE_FORCEINLINE_HINT uint64 TCString::Strtoui64(const CharType * Start,CharType ** End,int32 Base)
```

Возвращает результат FPlatformString::Strtoui64 с аргументами Start, End, Base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1255–1258

```
1257 Возвращает FPlatformString::Strtoui64(Start, End, Base)
```

<a id="sym-1224444"></a>

## TCString::Strtok

Source/Runtime/Core/Public/Misc/CString.h, строка 1262 · function

```
UE_FORCEINLINE_HINT typename TCString<T>::CharType * TCString::Strtok(CharType * TokenString,const CharType * Delim,CharType ** Context)
```

Возвращает результат FPlatformString::Strtok с аргументами TokenString, Delim, Context. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1262–1265

```
1264 Возвращает FPlatformString::Strtok(TokenString, Delim, Context)
```

<a id="sym-1224445"></a>

## TCString::GetVarArgs

Source/Runtime/Core/Public/Misc/CString.h, строка 1268 · function

```
UE_FORCEINLINE_HINT int32 TCString::GetVarArgs(CharType * Dest,SIZE_T DestSize,const CharType * & Fmt,va_list ArgPtr)
```

Возвращает результат FPlatformString::GetVarArgs с аргументами Dest, DestSize, Fmt, ArgPtr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1268–1271

```
1270 Возвращает FPlatformString::GetVarArgs(Dest, DestSize, Fmt, ArgPtr)
```

<a id="sym-1224446"></a>

## TCString::SprintfImpl

Source/Runtime/Core/Public/Misc/CString.h, строка 1274 · function

```
int32 TCString::SprintfImpl(CharType * Dest,const CharType * Fmt,...)
```

AST · строки 1274–1281

```
1276 Операция — static_assert(std::is_same_v<CharType, ANSICHAR> || std::is_same_v<CharType, WIDECHAR> || std::is_same_v<CharType, UTF8CHAR>, "Not supported");
1278 Объявляет — int32 Result = -1;
1279 Вызывает GET_TYPED_VARARGS_RESULT(CharType, Dest, MAX_SPRINTF, MAX_SPRINTF - 1, Fmt, Fmt, Result)
1280 Возвращает Result
```

<a id="sym-1224447"></a>

## TCString::SnprintfImpl

Source/Runtime/Core/Public/Misc/CString.h, строка 1284 · function

```
int32 TCString::SnprintfImpl(CharType * Dest,int32 DestSize,const CharType * Fmt,...)
```

AST · строки 1284–1291

```
1286 Операция — static_assert(std::is_same_v<CharType, ANSICHAR> || std::is_same_v<CharType, WIDECHAR> || std::is_same_v<CharType, UTF8CHAR>, "Not supported");
1288 Объявляет — int32 Result = -1;
1289 Вызывает GET_TYPED_VARARGS_RESULT(CharType, Dest, DestSize, DestSize - 1, Fmt, Fmt, Result)
1290 Возвращает Result
```

<a id="sym-1224448"></a>

## FChange::GetChangeType

Source/Runtime/Core/Public/Misc/Change.h, строка 42 · prototype

```
EChangeStyle FChange::GetChangeType()
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1224449"></a>

## FChange::Execute

Source/Runtime/Core/Public/Misc/Change.h, строка 45 · prototype

```
TUniquePtr<FChange> FChange::Execute(UObject * Object)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1224450"></a>

## FChange::Apply

Source/Runtime/Core/Public/Misc/Change.h, строка 48 · prototype

```
void FChange::Apply(UObject * Object)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1224451"></a>

## FChange::Revert

Source/Runtime/Core/Public/Misc/Change.h, строка 51 · prototype

```
void FChange::Revert(UObject * Object)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1224452"></a>

## FChange::HasExpired

Source/Runtime/Core/Public/Misc/Change.h, строка 54 · function

```
bool FChange::HasExpired(UObject * Object) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 54–54

```
54 Возвращает false
```

<a id="sym-1224453"></a>

## FChange::AddReferencedObjects

Source/Runtime/Core/Public/Misc/Change.h, строка 57 · function

```
void FChange::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-1224454"></a>

## FChange::ToString

Source/Runtime/Core/Public/Misc/Change.h, строка 60 · prototype

```
FString FChange::ToString() const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1224455"></a>

## FChange::PrintToLog

Source/Runtime/Core/Public/Misc/Change.h, строка 63 · prototype

```
void FChange::PrintToLog(FFeedbackContext & FeedbackContext,const int32 IndentLevel=0)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198585)

Комментарий исходника

```
Prints this change to the log, including sub-changes if there are any.  For compound changes, there might be multiple lines.  You should not need to override this function.
```

<a id="sym-1224456"></a>

## FChange::GetSize

Source/Runtime/Core/Public/Misc/Change.h, строка 82 · function

```
SIZE_T FChange::GetSize() const
```

AST · строки 82–82

```
82 Возвращает 0
```

<a id="sym-1224457"></a>

## FChange::~FChange

Source/Runtime/Core/Public/Misc/Change.h, строка 85 · prototype

```
FChange::~FChange()
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1224458"></a>

## FChange::FChange

Source/Runtime/Core/Public/Misc/Change.h, строка 90 · function

```
FChange::FChange()
```

AST · строки 90–92

```
91 Пустое тело функции.
```

<a id="sym-1224459"></a>

## FChange::FChange

Source/Runtime/Core/Public/Misc/Change.h, строка 96 · prototype

```
FChange::FChange(const FChange &)
```

Явное объявление · строки 96–96

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1224460"></a>

## FChange::operator =

Source/Runtime/Core/Public/Misc/Change.h, строка 97 · prototype

```
FChange & FChange::operator =(const FChange &)
```

Явное объявление · строки 97–97

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1224461"></a>

## FSwapChange::GetChangeType

Source/Runtime/Core/Public/Misc/Change.h, строка 113 · function

```
EChangeStyle FSwapChange::GetChangeType()
```

AST · строки 113–116

```
115 Возвращает FChange::EChangeStyle::InPlaceSwap
```

<a id="sym-1224462"></a>

## FSwapChange::Apply

Source/Runtime/Core/Public/Misc/Change.h, строка 119 · function

```
void FSwapChange::Apply(UObject * Object)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 119–122

```
121 Вызывает check(false)
```

<a id="sym-1224463"></a>

## FSwapChange::Revert

Source/Runtime/Core/Public/Misc/Change.h, строка 125 · function

```
void FSwapChange::Revert(UObject * Object)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 125–128

```
127 Вызывает check(false)
```

<a id="sym-1224464"></a>

## FCommandChange::GetChangeType

Source/Runtime/Core/Public/Misc/Change.h, строка 141 · function

```
EChangeStyle FCommandChange::GetChangeType()
```

AST · строки 141–144

```
143 Возвращает FChange::EChangeStyle::CommandPattern
```

<a id="sym-1224465"></a>

## FCommandChange::Execute

Source/Runtime/Core/Public/Misc/Change.h, строка 146 · function

```
TUniquePtr<FChange> FCommandChange::Execute(UObject * Object)
```

AST · строки 146–150

```
148 Вызывает check(false)
149 Возвращает nullptr
```

<a id="sym-1224466"></a>

## FCompoundChangeInput::FCompoundChangeInput

Source/Runtime/Core/Public/Misc/Change.h, строка 161 · function

```
FCompoundChangeInput::FCompoundChangeInput()
```

AST · строки 161–163

```
162 Пустое тело функции.
```

<a id="sym-1224467"></a>

## FCompoundChangeInput::FCompoundChangeInput

Source/Runtime/Core/Public/Misc/Change.h, строка 165 · function

```
FCompoundChangeInput::FCompoundChangeInput(FCompoundChangeInput && RHS)
```

AST · строки 165–168

```
166 Инициализирует — : Subchanges( MoveTemp( RHS.Subchanges ) )
167 Пустое тело функции.
```

<a id="sym-1224468"></a>

## FCompoundChangeInput::FCompoundChangeInput

Source/Runtime/Core/Public/Misc/Change.h, строка 175 · prototype

```
FCompoundChangeInput::FCompoundChangeInput(const FCompoundChangeInput &)
```

Явное объявление · строки 175–175

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1224469"></a>

## FCompoundChangeInput::operator =

Source/Runtime/Core/Public/Misc/Change.h, строка 176 · prototype

```
FCompoundChangeInput & FCompoundChangeInput::operator =(const FCompoundChangeInput &)
```

Явное объявление · строки 176–176

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1224470"></a>

## FCompoundChange::FCompoundChange

Source/Runtime/Core/Public/Misc/Change.h, строка 191 · function

```
FCompoundChange::FCompoundChange(FCompoundChangeInput && InitInput)
```

AST · строки 191–194

```
192 Инициализирует — : Input( MoveTemp( InitInput ) )
193 Пустое тело функции.
```

<a id="sym-1224471"></a>

## FCompoundChange::Execute

Source/Runtime/Core/Public/Misc/Change.h, строка 197 · prototype

```
TUniquePtr<FChange> FCompoundChange::Execute(UObject * Object)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198586)

Комментарий исходника

```
Parent class overrides
```

<a id="sym-1224472"></a>

## FCompoundChange::ToString

Source/Runtime/Core/Public/Misc/Change.h, строка 198 · prototype

```
FString FCompoundChange::ToString() const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198587)

<a id="sym-1224473"></a>

## FCompoundChange::PrintToLog

Source/Runtime/Core/Public/Misc/Change.h, строка 199 · prototype

```
void FCompoundChange::PrintToLog(class FFeedbackContext & FeedbackContext,const int32 IndentLevel=0)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198588)

<a id="sym-1224474"></a>

## FCompoundChange::FCompoundChange

Source/Runtime/Core/Public/Misc/Change.h, строка 209 · prototype

```
FCompoundChange::FCompoundChange(const FCompoundChange &)
```

Явное объявление · строки 209–209

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1224475"></a>

## FCompoundChange::operator =

Source/Runtime/Core/Public/Misc/Change.h, строка 210 · prototype

```
FCompoundChange & FCompoundChange::operator =(const FCompoundChange &)
```

Явное объявление · строки 210–210

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1224476"></a>

## TLiteral::Select

Source/Runtime/Core/Public/Misc/Char.h, строка 21 · function

```
const ANSICHAR TLiteral::Select(const ANSICHAR ansi,const WIDECHAR)
```

AST · строки 21–21

```
21 Возвращает ansi
```

<a id="sym-1224477"></a>

## TLiteral::Select

Source/Runtime/Core/Public/Misc/Char.h, строка 22 · function

```
const ANSICHAR * TLiteral::Select(const ANSICHAR * ansi,const WIDECHAR *)
```

AST · строки 22–22

```
22 Возвращает ansi
```

<a id="sym-1224478"></a>

## TLiteral::Select

Source/Runtime/Core/Public/Misc/Char.h, строка 27 · function

```
const WIDECHAR TLiteral::Select(const ANSICHAR,const WIDECHAR wide)
```

AST · строки 27–27

```
27 Возвращает wide
```

<a id="sym-1224479"></a>

## TLiteral::Select

Source/Runtime/Core/Public/Misc/Char.h, строка 28 · function

```
const WIDECHAR * TLiteral::Select(const ANSICHAR *,const WIDECHAR * wide)
```

AST · строки 28–28

```
28 Возвращает wide
```

<a id="sym-1224480"></a>

## TCharBase::IsLinebreak

Source/Runtime/Core/Public/Misc/Char.h, строка 45 · function

```
bool TCharBase::IsLinebreak(CharType Char)
```

AST · строки 45–49

```
47 Возвращает ((uint32(Char) - LineFeed) <= uint32(CarriageReturn - LineFeed)) | (Char == NextLine) | (Char == LineSeparator) | (Char == ParagraphSeparator)
```

<a id="sym-1224481"></a>

## TCharBase::IsLinebreak

Source/Runtime/Core/Public/Misc/Char.h, строка 61 · function

```
bool TCharBase::IsLinebreak(CharType Char)
```

AST · строки 61–64

```
63 Возвращает ((uint32(Char) - LineFeed) <= uint32(CarriageReturn - LineFeed))
```

<a id="sym-1224482"></a>

## TChar::ToUpper

Source/Runtime/Core/Public/Misc/Char.h, строка 80 · function

```
CharType TChar::ToUpper(CharType Char)
```

AST · строки 80–83

```
82 Возвращает (CharType)(ToUnsigned(Char) - ((uint32(Char) - 'a' < 26u) << 5))
```

<a id="sym-1224483"></a>

## TChar::ToLower

Source/Runtime/Core/Public/Misc/Char.h, строка 88 · function

```
CharType TChar::ToLower(CharType Char)
```

AST · строки 88–91

```
90 Возвращает (CharType)(ToUnsigned(Char) + ((uint32(Char) - 'A' < 26u) << 5))
```

<a id="sym-1224484"></a>

## TChar::IsUpper

Source/Runtime/Core/Public/Misc/Char.h, строка 93 · function

```
bool TChar::IsUpper(CharType Char)
```

AST · строки 93–112

```
95 Если (std::is_same_v<CharType, ANSICHAR>)
97   Возвращает ::isupper((unsigned char)Char) != 0
99 Иначе
99   Если (std::is_same_v<CharType, WIDECHAR>)
101     Возвращает ::iswupper(Char) != 0
103   Иначе
103     Если (std::is_same_v<CharType, UTF8CHAR>)
105       Возвращает ::isupper((unsigned char)Char) != 0
107     Иначе
109       Операция — static_assert(sizeof(CharType) == 0, "Not supported");
110       Возвращает false
```

<a id="sym-1224485"></a>

## TChar::IsLower

Source/Runtime/Core/Public/Misc/Char.h, строка 114 · function

```
bool TChar::IsLower(CharType Char)
```

AST · строки 114–133

```
116 Если (std::is_same_v<CharType, ANSICHAR>)
118   Возвращает ::islower((unsigned char)Char) != 0
120 Иначе
120   Если (std::is_same_v<CharType, WIDECHAR>)
122     Возвращает ::iswlower(Char) != 0
124   Иначе
124     Если (std::is_same_v<CharType, UTF8CHAR>)
126       Возвращает ::islower((unsigned char)Char) != 0
128     Иначе
130       Операция — static_assert(sizeof(CharType) == 0, "Not supported");
131       Возвращает false
```

<a id="sym-1224486"></a>

## TChar::IsAlpha

Source/Runtime/Core/Public/Misc/Char.h, строка 135 · function

```
bool TChar::IsAlpha(CharType Char)
```

AST · строки 135–154

```
137 Если (std::is_same_v<CharType, ANSICHAR>)
139   Возвращает ::isalpha((unsigned char)Char) != 0
141 Иначе
141   Если (std::is_same_v<CharType, WIDECHAR>)
143     Возвращает ::iswalpha(Char) != 0
145   Иначе
145     Если (std::is_same_v<CharType, UTF8CHAR>)
147       Возвращает ::isalpha((unsigned char)Char) != 0
149     Иначе
151       Операция — static_assert(sizeof(CharType) == 0, "Not supported");
152       Возвращает false
```

<a id="sym-1224487"></a>

## TChar::IsGraph

Source/Runtime/Core/Public/Misc/Char.h, строка 156 · function

```
bool TChar::IsGraph(CharType Char)
```

AST · строки 156–175

```
158 Если (std::is_same_v<CharType, ANSICHAR>)
160   Возвращает ::isgraph((unsigned char)Char) != 0
162 Иначе
162   Если (std::is_same_v<CharType, WIDECHAR>)
164     Возвращает ::iswgraph(Char) != 0
166   Иначе
166     Если (std::is_same_v<CharType, UTF8CHAR>)
168       Возвращает ::isgraph((unsigned char)Char) != 0
170     Иначе
172       Операция — static_assert(sizeof(CharType) == 0, "Not supported");
173       Возвращает false
```

<a id="sym-1224488"></a>

## TChar::IsPrint

Source/Runtime/Core/Public/Misc/Char.h, строка 177 · function

```
bool TChar::IsPrint(CharType Char)
```

AST · строки 177–196

```
179 Если (std::is_same_v<CharType, ANSICHAR>)
181   Возвращает ::isprint((unsigned char)Char) != 0
183 Иначе
183   Если (std::is_same_v<CharType, WIDECHAR>)
185     Возвращает ::iswprint(Char) != 0
187   Иначе
187     Если (std::is_same_v<CharType, UTF8CHAR>)
189       Возвращает ::isprint((unsigned char)Char) != 0
191     Иначе
193       Операция — static_assert(sizeof(CharType) == 0, "Not supported");
194       Возвращает false
```

<a id="sym-1224489"></a>

## TChar::IsPunct

Source/Runtime/Core/Public/Misc/Char.h, строка 198 · function

```
bool TChar::IsPunct(CharType Char)
```

AST · строки 198–217

```
200 Если (std::is_same_v<CharType, ANSICHAR>)
202   Возвращает ::ispunct((unsigned char)Char) != 0
204 Иначе
204   Если (std::is_same_v<CharType, WIDECHAR>)
206     Возвращает ::iswpunct(Char) != 0
208   Иначе
208     Если (std::is_same_v<CharType, UTF8CHAR>)
210       Возвращает ::ispunct((unsigned char)Char) != 0
212     Иначе
214       Операция — static_assert(sizeof(CharType) == 0, "Not supported");
215       Возвращает false
```

<a id="sym-1224490"></a>

## TChar::IsAlnum

Source/Runtime/Core/Public/Misc/Char.h, строка 219 · function

```
bool TChar::IsAlnum(CharType Char)
```

AST · строки 219–238

```
221 Если (std::is_same_v<CharType, ANSICHAR>)
223   Возвращает ::isalnum((unsigned char)Char) != 0
225 Иначе
225   Если (std::is_same_v<CharType, WIDECHAR>)
227     Возвращает ::iswalnum(Char) != 0
229   Иначе
229     Если (std::is_same_v<CharType, UTF8CHAR>)
231       Возвращает ::isalnum((unsigned char)Char) != 0
233     Иначе
235       Операция — static_assert(sizeof(CharType) == 0, "Not supported");
236       Возвращает false
```

<a id="sym-1224491"></a>

## TChar::IsDigit

Source/Runtime/Core/Public/Misc/Char.h, строка 240 · function

```
bool TChar::IsDigit(CharType Char)
```

AST · строки 240–259

```
242 Если (std::is_same_v<CharType, ANSICHAR>)
244   Возвращает ::isdigit((unsigned char)Char) != 0
246 Иначе
246   Если (std::is_same_v<CharType, WIDECHAR>)
248     Возвращает ::iswdigit(Char) != 0
250   Иначе
250     Если (std::is_same_v<CharType, UTF8CHAR>)
252       Возвращает ::isdigit((unsigned char)Char) != 0
254     Иначе
256       Операция — static_assert(sizeof(CharType) == 0, "Not supported");
257       Возвращает false
```

<a id="sym-1224492"></a>

## TChar::IsHexDigit

Source/Runtime/Core/Public/Misc/Char.h, строка 261 · function

```
bool TChar::IsHexDigit(CharType Char)
```

AST · строки 261–280

```
263 Если (std::is_same_v<CharType, ANSICHAR>)
265   Возвращает ::isxdigit((unsigned char)Char) != 0
267 Иначе
267   Если (std::is_same_v<CharType, WIDECHAR>)
269     Возвращает ::iswxdigit(Char) != 0
271   Иначе
271     Если (std::is_same_v<CharType, UTF8CHAR>)
273       Возвращает ::isxdigit((unsigned char)Char) != 0
275     Иначе
277       Операция — static_assert(sizeof(CharType) == 0, "Not supported");
278       Возвращает false
```

<a id="sym-1224493"></a>

## TChar::IsWhitespace

Source/Runtime/Core/Public/Misc/Char.h, строка 282 · function

```
bool TChar::IsWhitespace(CharType Char)
```

AST · строки 282–301

```
284 Если (std::is_same_v<CharType, ANSICHAR>)
286   Возвращает ::isspace((unsigned char)Char) != 0
288 Иначе
288   Если (std::is_same_v<CharType, WIDECHAR>)
290     Возвращает ::iswspace(Char) != 0
292   Иначе
292     Если (std::is_same_v<CharType, UTF8CHAR>)
294       Возвращает ::isspace((unsigned char)Char) != 0
296     Иначе
298       Операция — static_assert(sizeof(CharType) == 0, "Not supported");
299       Возвращает false
```

<a id="sym-1224494"></a>

## TChar::IsControl

Source/Runtime/Core/Public/Misc/Char.h, строка 303 · function

```
bool TChar::IsControl(CharType Char)
```

AST · строки 303–322

```
305 Если (std::is_same_v<CharType, ANSICHAR>)
307   Возвращает ::iscntrl((unsigned char)Char) != 0
309 Иначе
309   Если (std::is_same_v<CharType, WIDECHAR>)
311     Возвращает ::iswcntrl(Char) != 0
313   Иначе
313     Если (std::is_same_v<CharType, UTF8CHAR>)
315       Возвращает ::iscntrl((unsigned char)Char) != 0
317     Иначе
319       Операция — static_assert(sizeof(CharType) == 0, "Not supported");
320       Возвращает false
```

<a id="sym-1224495"></a>

## TChar::IsOctDigit

Source/Runtime/Core/Public/Misc/Char.h, строка 324 · function

```
bool TChar::IsOctDigit(CharType Char)
```

AST · строки 324–327

```
326 Возвращает uint32(Char) - '0' < 8u
```

<a id="sym-1224496"></a>

## TChar::ConvertCharDigitToInt

Source/Runtime/Core/Public/Misc/Char.h, строка 329 · function

```
int32 TChar::ConvertCharDigitToInt(CharType Char)
```

AST · строки 329–332

```
331 Возвращает static_cast<int32>(Char) - static_cast<int32>('0')
```

<a id="sym-1224497"></a>

## TChar::IsIdentifier

Source/Runtime/Core/Public/Misc/Char.h, строка 334 · function

```
bool TChar::IsIdentifier(CharType Char)
```

AST · строки 334–337

```
336 Возвращает IsAlnum(Char) || IsUnderscore(Char)
```

<a id="sym-1224498"></a>

## TChar::IsUnderscore

Source/Runtime/Core/Public/Misc/Char.h, строка 339 · function

```
bool TChar::IsUnderscore(CharType Char)
```

AST · строки 339–342

```
341 Возвращает Char == LITERAL(CharType, '_')
```

<a id="sym-1224499"></a>

## TChar::ToUnsigned

Source/Runtime/Core/Public/Misc/Char.h, строка 352 · function

```
UE_FORCEINLINE_HINT uint32 TChar::ToUnsigned(CharType Char)
```

AST · строки 352–355

```
354 Возвращает (typename TUnsignedIntType<sizeof(CharType)>::Type)Char
```

<a id="sym-1224500"></a>

## FCommandLine::Reset

Source/Runtime/Core/Public/Misc/CommandLine.h, строка 53 · prototype

```
void FCommandLine::Reset()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198593)

Комментарий исходника

```
Resets FCommandLine to an uninitialised state as if Set() has never been called
```

<a id="sym-1224501"></a>

## FCommandLine::Get

Source/Runtime/Core/Public/Misc/CommandLine.h, строка 58 · prototype

```
const TCHAR * FCommandLine::Get()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198594)

Комментарий исходника

```
Returns an edited version of the executable's command line with the game name and certain other parameters removed.
```

<a id="sym-1224502"></a>

## FCommandLine::GetForLogging

Source/Runtime/Core/Public/Misc/CommandLine.h, строка 63 · prototype

```
const TCHAR * FCommandLine::GetForLogging()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198595)

Комментарий исходника

```
Returns an edited version of the executable's command line.
```

<a id="sym-1224503"></a>

## FCommandLine::GetOriginal

Source/Runtime/Core/Public/Misc/CommandLine.h, строка 68 · prototype

```
const TCHAR * FCommandLine::GetOriginal()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198596)

Комментарий исходника

```
Returns the command line originally passed to the executable.
```

<a id="sym-1224504"></a>

## FCommandLine::GetOriginalForLogging

Source/Runtime/Core/Public/Misc/CommandLine.h, строка 73 · prototype

```
const TCHAR * FCommandLine::GetOriginalForLogging()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198597)

Комментарий исходника

```
Returns an edited version of the command line originally passed to the executable.
```

<a id="sym-1224505"></a>

## FCommandLine::IsInitialized

Source/Runtime/Core/Public/Misc/CommandLine.h, строка 78 · prototype

```
bool FCommandLine::IsInitialized()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198591)

Комментарий исходника

```
Checks if the command line has been initialized.
```

<a id="sym-1224506"></a>

## FCommandLine::GetCommandLineVersion

Source/Runtime/Core/Public/Misc/CommandLine.h, строка 83 · prototype

```
uint32 FCommandLine::GetCommandLineVersion()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198592)

Комментарий исходника

```
Gets a number representing this version of the command line, incremented each command line change
```

<a id="sym-1224507"></a>

## FCommandLine::Set

Source/Runtime/Core/Public/Misc/CommandLine.h, строка 88 · prototype

```
bool FCommandLine::Set(const TCHAR * NewCommandLine)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198598)

Комментарий исходника

```
Sets CmdLine to the string given
```

<a id="sym-1224508"></a>

## FCommandLine::Append

Source/Runtime/Core/Public/Misc/CommandLine.h, строка 94 · prototype

```
void FCommandLine::Append(const TCHAR * AppendString)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198599)

Комментарий исходника

```
Appends the passed string to the command line as it is (no space is added).
@param AppendString String that should be appended to the commandline.
```

<a id="sym-1224509"></a>

## FCommandLine::RegisterArgument

Source/Runtime/Core/Public/Misc/CommandLine.h, строка 102 · prototype

```
void FCommandLine::RegisterArgument(FStringView Name,ECommandLineArgumentFlags Flags,FStringView Description=FStringView ())
```

[Разбор связанной реализации](symbols-1199.md#sym-1198607)

Комментарий исходника

```
Registers a command line argument and associates it with a set of flags and optionally a description.

@param Name 				Argument name on the commandline that should be inherited.
@param Flags 				Flags to be associated with the argument.
```

<a id="sym-1224510"></a>

## FCommandLine::AddToSubprocessCommandLine

Source/Runtime/Core/Public/Misc/CommandLine.h, строка 111 · prototype

```
void FCommandLine::AddToSubprocessCommandLine(const TCHAR * Param,ECommandLineArgumentFlags ApplicationContextFlags)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198609)

Комментарий исходника

```
Adds a new parameter to subprocess command line. If Param
does not start with a space, one is added.

@param Param Command line param string.
@param ApplicationContextFlags The one or more application context flags to which this parameter applies.
```

<a id="sym-1224511"></a>

## FCommandLine::BuildSubprocessCommandLine

Source/Runtime/Core/Public/Misc/CommandLine.h, строка 120 · prototype

```
void FCommandLine::BuildSubprocessCommandLine(ECommandLineArgumentFlags ApplicationContextFlags,bool bOnlyInherited,FStringBuilderBase & OutCommandline)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198610)

Комментарий исходника

```
Builds a commandline of inheritable and subprocess arguments for a specified application context.

@param Flags 				The flags indicating the subprocess context we want a commandline for.
@param bOnlyInherited 	If true, only add inherited arguments, not explicitly supplied subprocess arguments.
@param OutCommandline 	[out] The composed commandline.
```

<a id="sym-1224512"></a>

## FCommandLine::RemoveExeName

Source/Runtime/Core/Public/Misc/CommandLine.h, строка 126 · prototype

```
const TCHAR * FCommandLine::RemoveExeName(const TCHAR * CmdLine)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198611)

Комментарий исходника

```
Removes the executable name from the passed CmdLine, denoted by parentheses.
Returns the CmdLine string without the executable name.
```

<a id="sym-1224513"></a>

## FCommandLine::Parse

Source/Runtime/Core/Public/Misc/CommandLine.h, строка 136 · prototype

```
void FCommandLine::Parse(const TCHAR * CmdLine,TArray<FString> & Tokens,TArray<FString> & Switches)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198612)

Комментарий исходника

```
Parses a string into tokens, separating switches (beginning with -) from
other parameters

@param	CmdLine		the string to parse
@param	Tokens		[out] filled with all parameters found in the string
@param	Switches	[out] filled with all switches found in the string
```

<a id="sym-1224514"></a>

## FCommandLine::IsCommandLineLoggingFiltered

Source/Runtime/Core/Public/Misc/CommandLine.h, строка 143 · prototype

```
bool FCommandLine::IsCommandLineLoggingFiltered()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198600)

Комментарий исходника

```
Checks if command line logging filtering is enabled

Returns true if logging filter is enabled
```

<a id="sym-1224515"></a>

## FCommandLine::BuildFromArgV

Source/Runtime/Core/Public/Misc/CommandLine.h, строка 149 · prototype

```
FString FCommandLine::BuildFromArgV(const WIDECHAR * Prefix,int32 ArgC,WIDECHAR * ArgV[],const WIDECHAR * Suffix)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198614)

Комментарий исходника

```
Builds a command line string from the ArgC/ArgV main() arguments, together with
an optional prefix or suffix, for adding additional command list arguments programmatically.
```

<a id="sym-1224516"></a>

## FCommandLine::BuildFromArgV

Source/Runtime/Core/Public/Misc/CommandLine.h, строка 150 · prototype

```
FString FCommandLine::BuildFromArgV(const ANSICHAR * Prefix,int32 ArgC,ANSICHAR * ArgV[],const ANSICHAR * Suffix)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198615)

<a id="sym-1224517"></a>

## FCommandLine::FilterCLIUsingGrammarBasedParser

Source/Runtime/Core/Public/Misc/CommandLine.h, строка 165 · prototype

```
bool FCommandLine::FilterCLIUsingGrammarBasedParser(TCHAR * OutLine,int32 MaxLen,const TCHAR * InLine,const TArrayView<FString> & AllowedList)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198601)

Комментарий исходника

```
FilterCLIUsingGrammarBasedParser parses CLI style arguments.
filters for commands or keys specified in the AllowedList
and writes the to the OutLine.
OutLine and InLine may be point to the same buffer.

@param OutLine [out] the destination of the filtered InLine
@param MaxLen  the maximum length the OutLIne can hold.
@param InLine  the CLI to be filtered.
@param AllowedList  the list of commands or key permitted to pass the filter.

Returns true if Outline was large enough to hold the filtered string, Otherwise returns false.
```

<a id="sym-1224518"></a>

## FCommandLine::ApplyCommandLineAllowList

Source/Runtime/Core/Public/Misc/CommandLine.h, строка 169 · prototype

```
void FCommandLine::ApplyCommandLineAllowList()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198603)

Комментарий исходника

```
Filters both the original and current command line list for approved only args
```

<a id="sym-1224519"></a>

## FCommandLine::FilterCommandLine

Source/Runtime/Core/Public/Misc/CommandLine.h, строка 171 · prototype

```
TArray<FString> FCommandLine::FilterCommandLine(TCHAR * CommandLine)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198604)

Комментарий исходника

```
Filters any command line args that aren't on the approved list
```

<a id="sym-1224520"></a>

## FCommandLine::FilterCommandLineForLogging

Source/Runtime/Core/Public/Misc/CommandLine.h, строка 173 · prototype

```
TArray<FString> FCommandLine::FilterCommandLineForLogging(TCHAR * CommandLine)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198605)

Комментарий исходника

```
Filters any command line args that are on the to-strip list
```

<a id="sym-1224521"></a>

## FCommandLine::BuildCommandLineAllowList

Source/Runtime/Core/Public/Misc/CommandLine.h, строка 175 · prototype

```
void FCommandLine::BuildCommandLineAllowList(TCHAR * CommandLine,uint32 Length,const TArray<FString> & FilteredArgs)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198606)

Комментарий исходника

```
Rebuilds the command line using the filtered args
```

<a id="sym-1224522"></a>

## FCommandLine::GetSubprocessCommandLine_Internal

Source/Runtime/Core/Public/Misc/CommandLine.h, строка 193 · prototype

```
FString & FCommandLine::GetSubprocessCommandLine_Internal(ECommandLineArgumentFlags ContextFlags)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198590)

Комментарий исходника

```
subprocess command lines
```

<a id="sym-1224523"></a>

## FCommandLine::AddToSubprocessCommandLine_Internal

Source/Runtime/Core/Public/Misc/CommandLine.h, строка 195 · prototype

```
void FCommandLine::AddToSubprocessCommandLine_Internal(const TCHAR * Param,ECommandLineArgumentFlags ApplicationContextFlags)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198608)

Комментарий исходника

```
add subprocess command lines
```

<a id="sym-1224524"></a>

## UE::ComparisonUtility::CompareWithNumericSuffix

Source/Runtime/Core/Public/Misc/ComparisonUtility.h, строка 13 · prototype

```
int32 UE::ComparisonUtility::CompareWithNumericSuffix(FName A,FName B)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198616)

Комментарий исходника

```
Compare the two names, correctly ordering any numeric suffixes they may have
```

<a id="sym-1224525"></a>

## UE::ComparisonUtility::CompareWithNumericSuffix

Source/Runtime/Core/Public/Misc/ComparisonUtility.h, строка 16 · prototype

```
int32 UE::ComparisonUtility::CompareWithNumericSuffix(FStringView A,FStringView B)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198617)

Комментарий исходника

```
Compare the two strings, correctly ordering any numeric suffixes they may have
```

<a id="sym-1224526"></a>

## UE::ComparisonUtility::CompareNaturalOrder

Source/Runtime/Core/Public/Misc/ComparisonUtility.h, строка 19 · prototype

```
int32 UE::ComparisonUtility::CompareNaturalOrder(FStringView A,FStringView B)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198619)

Комментарий исходника

```
Compare the two strings, correctly ordering any numeric components they may have
```

<a id="sym-1224527"></a>

## ECompilationResult::ToString

Source/Runtime/Core/Public/Misc/CompilationResult.h, строка 49 · function

```
const TCHAR * ECompilationResult::ToString(ECompilationResult::Type Result)
```

AST · строки 49–75

```
51 Выбор ветви — switch (Result)
53   Ветка ECompilationResult::UpToDate
54     Возвращает TEXT("UpToDate")
55   Ветка ECompilationResult::Canceled
56     Возвращает TEXT("Canceled")
57   Ветка ECompilationResult::Succeeded
58     Возвращает TEXT("Succeeded")
59   Ветка ECompilationResult::FailedDueToHeaderChange
60     Возвращает TEXT("FailedDueToHeaderChange")
61   Ветка ECompilationResult::OtherCompilationError
62     Возвращает TEXT("OtherCompilationError")
63   Ветка ECompilationResult::CrashOrAssert
64     Возвращает TEXT("CrashOrAssert")
65   Ветка ECompilationResult::LiveCodingLimitError
66     Возвращает TEXT("LiveCodingLimitError")
67   Ветка ECompilationResult::RulesError
68     Возвращает TEXT("RulesError")
69   Ветка ECompilationResult::ActionGraphInvalid
70     Возвращает TEXT("ActionGraphInvalid")
71   Ветка ECompilationResult::Unsupported
72     Возвращает TEXT("Unsupported")
73 Операция — ;
74 Возвращает TEXT("Unknown")
```

<a id="sym-1224528"></a>

## ECompilationResult::Failed

Source/Runtime/Core/Public/Misc/CompilationResult.h, строка 80 · function

```
bool ECompilationResult::Failed(ECompilationResult::Type Result)
```

AST · строки 80–83

```
82 Возвращает !(Result == ECompilationResult::Succeeded || Result == ECompilationResult::UpToDate)
```

<a id="sym-1224529"></a>

## FCompressedGrowableBuffer::FCompressedGrowableBuffer

Source/Runtime/Core/Public/Misc/CompressedGrowableBuffer.h, строка 22 · prototype

```
FCompressedGrowableBuffer::FCompressedGrowableBuffer(int32 MaxPendingBufferSize,FName CompressionFormat,ECompressionFlags CompressionFlags=COMPRESS_None)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198651)

Комментарий исходника

```
Constructor

@param	MaxPendingBufferSize	Max chunk size to compress in uncompressed bytes
@param	CompressionFlags		Compression flags to compress memory with
```

<a id="sym-1224530"></a>

## FCompressedGrowableBuffer::Lock

Source/Runtime/Core/Public/Misc/CompressedGrowableBuffer.h, строка 28 · prototype

```
void FCompressedGrowableBuffer::Lock()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198652)

Комментарий исходника

```
Locks the buffer for reading. Needs to be called before calls to Access and needs
to be matched up with Unlock call.
```

<a id="sym-1224531"></a>

## FCompressedGrowableBuffer::Unlock

Source/Runtime/Core/Public/Misc/CompressedGrowableBuffer.h, строка 32 · prototype

```
void FCompressedGrowableBuffer::Unlock()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198653)

Комментарий исходника

```
Unlocks the buffer and frees temporary resources used for accessing.
```

<a id="sym-1224532"></a>

## FCompressedGrowableBuffer::Append

Source/Runtime/Core/Public/Misc/CompressedGrowableBuffer.h, строка 42 · prototype

```
int32 FCompressedGrowableBuffer::Append(void * Data,int32 Size)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198654)

Комментарий исходника

```
Appends passed in data to the buffer. The data needs to be less than the max
pending buffer size. The code will assert on this assumption.	 

@param	Data	Data to append
@param	Size	Size of data in bytes.
@return	Offset of data, used for retrieval later on
```

<a id="sym-1224533"></a>

## FCompressedGrowableBuffer::Access

Source/Runtime/Core/Public/Misc/CompressedGrowableBuffer.h, строка 51 · prototype

```
void * FCompressedGrowableBuffer::Access(int32 Offset)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198655)

Комментарий исходника

```
Accesses the data at passed in offset and returns it. The memory is read-only and
memory will be freed in call to unlock. The lifetime of the data is till the next
call to Unlock, Append or Access

@param	Offset	Offset to return corresponding data for
```

<a id="sym-1224534"></a>

## FCompressedGrowableBuffer::Num

Source/Runtime/Core/Public/Misc/CompressedGrowableBuffer.h, строка 56 · function

```
int32 FCompressedGrowableBuffer::Num() const
```

AST · строки 56–59

```
58 Возвращает NumEntries
```

<a id="sym-1224535"></a>

## FCompressedGrowableBuffer::GetAllocatedSize

Source/Runtime/Core/Public/Misc/CompressedGrowableBuffer.h, строка 66 · function

```
SIZE_T FCompressedGrowableBuffer::GetAllocatedSize() const
```

AST · строки 66–72

```
68 Возвращает CompressedBuffer.GetAllocatedSize() + PendingCompressionBuffer.GetAllocatedSize() + DecompressedBuffer.GetAllocatedSize() + BookKeepingInfo.GetAllocatedSize()
```

<a id="sym-1224536"></a>

## FCompression::Init

Source/Runtime/Core/Public/Misc/Compression.h, строка 39 · prototype

```
void FCompression::Init(void)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198637)

<a id="sym-1224537"></a>

## FCompression::GetCompressorVersion

Source/Runtime/Core/Public/Misc/Compression.h, строка 55 · prototype

```
uint32 FCompression::GetCompressorVersion(FName FormatName)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198636)

Комментарий исходника

```
Returns a version number for a specified format

@param	FormatName					Compressor format name (eg NAME_Zlib)
@return								An interpretation of an internal version number for a specific format (different formats will have different layouts) this should change if a version is updated
```

<a id="sym-1224538"></a>

## FCompression::CompressMemoryBound

Source/Runtime/Core/Public/Misc/Compression.h, строка 70 · prototype

```
bool FCompression::CompressMemoryBound(FName InFormatName,int64 & OutBufferSizeRequired,int64 InUncompressedSizeBytes,uintptr_t InCompressionData=0)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198641)

Комментарий исходника

```
Thread-safe abstract compression routine to query buffer requirements for a compression operation.
This is the minimize size to allocate the buffer for CompressMemory (encoding).
Use GetMaximumCompressedSize at decode to know how large a compressed buffer may be.

Despite the name, this has nothing to do with how much memory will be allocated during compression.

@param	FormatName					Name of the compression format
@param	UncompressedSize			Size of uncompressed data in bytes
@param	CompressionData				Additional compression parameter - see comments a top of FCompression struct.
@param	OutBufferSizeRequired		The maximum possible bytes needed for compression of a data buffer of the given size.
@return  false if the bounds couldn't be determined - e.g. the format is unknown or the size isn't supported by the format.
```

<a id="sym-1224539"></a>

## FCompression::CompressMemoryBound

Source/Runtime/Core/Public/Misc/Compression.h, строка 73 · prototype

```
int32 FCompression::CompressMemoryBound(FName FormatName,int32 UncompressedSize,ECompressionFlags Flags=COMPRESS_NoFlags,int32 CompressionData=0)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198642)

Комментарий исходника

```
Thunks to the 64 bit, prefer that as this can only Fatal on error!
```

<a id="sym-1224540"></a>

## FCompression::GetMaximumCompressedSize

Source/Runtime/Core/Public/Misc/Compression.h, строка 88 · prototype

```
bool FCompression::GetMaximumCompressedSize(FName InFormatName,int64 & OutMaxCompressedSize,int64 InUncompressedSizeBytes,uintptr_t InCompressionData=0)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198640)

Комментарий исходника

```
Thread-safe abstract compression routine to query maximum compressed size that could be made. This is used for making buffers that could hold
any compressed buffer that started uncompressed with the given size. It's distinct from the buffer needed to compress! If you are calling CompressMemory then
you need to pass a buffer sized based on CompressMemoryBound!

CompressMemoryBound is strictly greater equal GetMaximumCompressedSize.

@param	FormatName					Name of the compression format
@param	OutMaxCompressedSize		The maximum possible size of valid compressed data made by this format
@param	InUncompressedSizeBytes		Size of uncompressed data in bytes	 
@param	CompressionData				Additional compression parameter - see comments a top of FCompression struct.
@return success
```

<a id="sym-1224541"></a>

## FCompression::CompressMemory

Source/Runtime/Core/Public/Misc/Compression.h, строка 105 · prototype

```
bool FCompression::CompressMemory(FName FormatName,void * CompressedBuffer,int64 & CompressedSize,const void * UncompressedBuffer,int64 UncompressedSize,ECompressionFlags Flags=COMPRESS_NoFlags,uintptr_t CompressionData=0)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198646)

Комментарий исходника

```
Thread-safe abstract compression routine. Compresses memory from uncompressed buffer and writes it to compressed
buffer. Updates CompressedSize with size of compressed data. Compression controlled by the passed in flags.
CompressMemory is expected to return true and write valid data even if it expanded bytes.
Always check CompressedSize >= UncompressedSize and fall back to uncompressed, or use CompressMemoryIfWorthDecompressing

@param	FormatName					Name of the compression format
@param	CompressedBuffer			Buffer compressed data is going to be written to
@param	CompressedSize	[in/out]	Size of CompressedBuffer, at exit will be size of compressed data
@param	UncompressedBuffer			Buffer containing uncompressed data
@param	UncompressedSize			Size of uncompressed data in bytes
@param	Flags						Flags to control what method to use and optionally control memory vs speed
@param	CompressionData				Additional compression parameter - see comments a top of FCompression struct.
@return true if compression succeeds, false if it fails because CompressedBuffer was too small or other reasons
```

<a id="sym-1224542"></a>

## FCompression::CompressMemory

Source/Runtime/Core/Public/Misc/Compression.h, строка 108 · prototype

```
bool FCompression::CompressMemory(FName FormatName,void * CompressedBuffer,int32 & CompressedSize,const void * UncompressedBuffer,int32 UncompressedSize,ECompressionFlags Flags=COMPRESS_NoFlags,int32 CompressionData=0)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198645)

Комментарий исходника

```
Thunks to 64 bit CompressMemory, favor that.
```

<a id="sym-1224543"></a>

## FCompression::CompressMemoryIfWorthDecompressing

Source/Runtime/Core/Public/Misc/Compression.h, строка 125 · prototype

```
bool FCompression::CompressMemoryIfWorthDecompressing(FName FormatName,bool & bOutWasCompressed,int64 MinBytesSaved,int32 MinPercentSaved,void * CompressedBuffer,int64 & CompressedSize,const void * UncompressedBuffer,int64 UncompressedSize,ECompressionFlags Flags=COMPRESS_NoFlags,uintptr_t CompressionData=0)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198644)

Комментарий исходника

```
Same as CompressMemory but evaluates if the compression gain is worth the runtime decode time.

@param	FormatName					Name of the compression format
@param	bOutWasCompressed [out]		Whether the compression was worth it. The data is still compressed.
@param	MinBytesSaved				Minimum amount of bytes which should be saved when performing compression, otherwise false is returned
@param	MinPercentSaved				Minimum percentage of the buffer which should be saved when performing compression, otherwise false is returned
@param	CompressedBuffer			Buffer compressed data is going to be written to
@param	CompressedSize	[in/out]	Size of CompressedBuffer, at exit will be size of compressed data
@param	UncompressedBuffer			Buffer containing uncompressed data
@param	UncompressedSize			Size of uncompressed data in bytes
@param	Flags						Flags to control what method to use and optionally control memory vs speed
@param	CompressionData				Additional compression parameter - see comments a top of FCompression struct.
@return true if compression succeeds, false if it fails because CompressedBuffer was too small or other reasons
```

<a id="sym-1224544"></a>

## FCompression::CompressMemoryIfWorthDecompressing

Source/Runtime/Core/Public/Misc/Compression.h, строка 128 · prototype

```
bool FCompression::CompressMemoryIfWorthDecompressing(FName FormatName,int32 MinBytesSaved,int32 MinPercentSaved,void * CompressedBuffer,int32 & CompressedSize,const void * UncompressedBuffer,int32 UncompressedSize,ECompressionFlags Flags=COMPRESS_NoFlags,int32 CompressionData=0)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198643)

Комментарий исходника

```
32 bit thunk. This legacy function doens't separate bOutWasCompressed vs general compress failure and will return false in both cases.
```

<a id="sym-1224545"></a>

## FCompression::UncompressMemory

Source/Runtime/Core/Public/Misc/Compression.h, строка 143 · prototype

```
bool FCompression::UncompressMemory(FName FormatName,void * UncompressedBuffer,int64 UncompressedSize,const void * CompressedBuffer,int64 CompressedSize,ECompressionFlags Flags=COMPRESS_NoFlags,uintptr_t CompressionData=0)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198648)

Комментарий исходника

```
Thread-safe abstract decompression routine. Uncompresses memory from compressed buffer and writes it to uncompressed
buffer. UncompressedSize is expected to be the exact size of the data after decompression.

@param	FormatName					Name of the compression format
@param	UncompressedBuffer			Buffer containing uncompressed data
@param	UncompressedSize			Size of uncompressed data in bytes
@param	CompressedBuffer			Buffer compressed data is going to be read from
@param	CompressedSize				Size of CompressedBuffer data in bytes
@param	Flags						Flags to control what method to use to decompress
@param	CompressionData				Additional decompression parameter (specifies BitWindow value for ZLIB compression format)
@return true if compression succeeds, false if it fails because CompressedBuffer was too small or other reasons
```

<a id="sym-1224546"></a>

## FCompression::UncompressMemoryStream

Source/Runtime/Core/Public/Misc/Compression.h, строка 149 · prototype

```
bool FCompression::UncompressMemoryStream(FName FormatName,void * UncompressedBuffer,int64 UncompressedSize,IMemoryReadStream * Stream,int64 StreamOffset,int64 CompressedSize,ECompressionFlags Flags=COMPRESS_NoFlags,uintptr_t CompressionData=0)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198650)

Комментарий исходника

```
Wraps UncompressMemory to provide access with a IMemoryReadStream interface, attempting to avoid copying in to a contiguous buffer doe decompression
if the format supports it. **If not, a CompressedSize temp buffer will be allocated.**
```

<a id="sym-1224547"></a>

## FCompression::GetCompressorDDCSuffix

Source/Runtime/Core/Public/Misc/Compression.h, строка 158 · prototype

```
FString FCompression::GetCompressorDDCSuffix(FName FormatName)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198647)

Комментарий исходника

```
Returns a string which can be used to identify if a format has become out of date

@param	FormatName					name of the format to retrieve the DDC suffix for
@return	unique DDC key string which will be different when the format is changed / updated
```

<a id="sym-1224548"></a>

## FCompression::IsFormatValid

Source/Runtime/Core/Public/Misc/Compression.h, строка 164 · prototype

```
bool FCompression::IsFormatValid(FName FormatName)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198656)

Комментарий исходника

```
Checks to see if a format will be usable, so that a fallback can be used
@param FormatName The name of the format to test
```

<a id="sym-1224549"></a>

## FCompression::VerifyCompressionFlagsValid

Source/Runtime/Core/Public/Misc/Compression.h, строка 170 · prototype

```
bool FCompression::VerifyCompressionFlagsValid(int32 InCompressionFlags)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198657)

Комментарий исходника

```
Verifies if the passed in value represents valid compression flags
@param InCompressionFlags Value to test
```

<a id="sym-1224550"></a>

## FCompression::GetCompressionFormatFromDeprecatedFlags

Source/Runtime/Core/Public/Misc/Compression.h, строка 174 · prototype

```
FName FCompression::GetCompressionFormatFromDeprecatedFlags(ECompressionFlags DeprecatedFlags)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198639)

Комментарий исходника

```
deprecating this because we "should", but all internal references to these flags were deprecated in 4.21 so hopefully no one is using them anymore!
```

<a id="sym-1224551"></a>

## FCompression::GetCompressionFormat

Source/Runtime/Core/Public/Misc/Compression.h, строка 181 · prototype

```
struct:ICompressionFormat * FCompression::GetCompressionFormat(FName Method,bool bErrorOnFailure=true)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198638)

Комментарий исходника

```
Find a compression format module by name, returning nullptr if no module found
```

<a id="sym-1224552"></a>

## UE::ConfigAccessTracking::FConfigAccessData::FConfigAccessData

Source/Runtime/Core/Public/Misc/ConfigAccessData.h, строка 31 · prototype

```
UE::ConfigAccessTracking::FConfigAccessData::FConfigAccessData()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1224553"></a>

## UE::ConfigAccessTracking::FConfigAccessData::FConfigAccessData

Source/Runtime/Core/Public/Misc/ConfigAccessData.h, строка 32 · prototype

```
UE::ConfigAccessTracking::FConfigAccessData::FConfigAccessData(ELoadType InLoadType,FName InConfigPlatform,FName InFileName,FName InSectionName,FName InValueName,const ITargetPlatform * InRequestingPlatform)
```

[Разбор связанной реализации](symbols-1225.md#sym-1224574)

<a id="sym-1224554"></a>

## UE::ConfigAccessTracking::FConfigAccessData::FConfigAccessData

Source/Runtime/Core/Public/Misc/ConfigAccessData.h, строка 34 · prototype

```
UE::ConfigAccessTracking::FConfigAccessData::FConfigAccessData(ELoadType InLoadType,FNameEntryId InConfigPlatform,FNameEntryId InFileName,FNameEntryId InSectionName,FMinimalName InValueName,const ITargetPlatform * InRequestingPlatform)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198659)

<a id="sym-1224555"></a>

## UE::ConfigAccessTracking::FConfigAccessData::FConfigAccessData

Source/Runtime/Core/Public/Misc/ConfigAccessData.h, строка 36 · prototype

```
UE::ConfigAccessTracking::FConfigAccessData::FConfigAccessData(ELoadType InLoadType,FNameEntryId InConfigPlatform,FNameEntryId InFileName)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198658)

<a id="sym-1224556"></a>

## UE::ConfigAccessTracking::FConfigAccessData::GetConfigPlatform

Source/Runtime/Core/Public/Misc/ConfigAccessData.h, строка 38 · prototype

```
FName UE::ConfigAccessTracking::FConfigAccessData::GetConfigPlatform() const
```

[Разбор связанной реализации](symbols-1225.md#sym-1224575)

<a id="sym-1224557"></a>

## UE::ConfigAccessTracking::FConfigAccessData::GetFileName

Source/Runtime/Core/Public/Misc/ConfigAccessData.h, строка 39 · prototype

```
FName UE::ConfigAccessTracking::FConfigAccessData::GetFileName() const
```

[Разбор связанной реализации](symbols-1225.md#sym-1224576)

<a id="sym-1224558"></a>

## UE::ConfigAccessTracking::FConfigAccessData::GetSectionName

Source/Runtime/Core/Public/Misc/ConfigAccessData.h, строка 40 · prototype

```
FName UE::ConfigAccessTracking::FConfigAccessData::GetSectionName() const
```

[Разбор связанной реализации](symbols-1225.md#sym-1224577)

<a id="sym-1224559"></a>

## UE::ConfigAccessTracking::FConfigAccessData::GetValueName

Source/Runtime/Core/Public/Misc/ConfigAccessData.h, строка 41 · prototype

```
FName UE::ConfigAccessTracking::FConfigAccessData::GetValueName() const
```

[Разбор связанной реализации](symbols-1225.md#sym-1224578)

<a id="sym-1224560"></a>

## UE::ConfigAccessTracking::FConfigAccessData::GetFileOnlyData

Source/Runtime/Core/Public/Misc/ConfigAccessData.h, строка 43 · prototype

```
FConfigAccessData UE::ConfigAccessTracking::FConfigAccessData::GetFileOnlyData() const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198660)

<a id="sym-1224561"></a>

## UE::ConfigAccessTracking::FConfigAccessData::GetPathOnlyData

Source/Runtime/Core/Public/Misc/ConfigAccessData.h, строка 44 · prototype

```
FConfigAccessData UE::ConfigAccessTracking::FConfigAccessData::GetPathOnlyData() const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198661)

<a id="sym-1224562"></a>

## UE::ConfigAccessTracking::FConfigAccessData::FullPathToString

Source/Runtime/Core/Public/Misc/ConfigAccessData.h, строка 45 · prototype

```
FString UE::ConfigAccessTracking::FConfigAccessData::FullPathToString() const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198662)

<a id="sym-1224563"></a>

## UE::ConfigAccessTracking::FConfigAccessData::AppendFullPath

Source/Runtime/Core/Public/Misc/ConfigAccessData.h, строка 46 · prototype

```
void UE::ConfigAccessTracking::FConfigAccessData::AppendFullPath(FStringBuilderBase & Out) const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198663)

<a id="sym-1224564"></a>

## UE::ConfigAccessTracking::FConfigAccessData::Parse

Source/Runtime/Core/Public/Misc/ConfigAccessData.h, строка 52 · prototype

```
FConfigAccessData UE::ConfigAccessTracking::FConfigAccessData::Parse(FStringView Text)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198664)

Комментарий исходника

```
"ConfigSystem.<Editor>.../../../Engine/Config/ConsoleVariables.ini:[Section]:Value"
  -> "ConfigSystem", "<Editor>", "../../../Engine/Config/ConsoleVariables.ini", "Section", "Value"
```

<a id="sym-1224565"></a>

## UE::ConfigAccessTracking::FConfigAccessData::IsSameConfigFile

Source/Runtime/Core/Public/Misc/ConfigAccessData.h, строка 55 · prototype

```
bool UE::ConfigAccessTracking::FConfigAccessData::IsSameConfigFile(const FConfigAccessData & Other) const
```

[Разбор связанной реализации](symbols-1225.md#sym-1224580)

<a id="sym-1224566"></a>

## UE::ConfigAccessTracking::FConfigAccessData::operator ==

Source/Runtime/Core/Public/Misc/ConfigAccessData.h, строка 56 · prototype

```
bool UE::ConfigAccessTracking::FConfigAccessData::operator ==(const FConfigAccessData & Other) const
```

[Разбор связанной реализации](symbols-1225.md#sym-1224581)

<a id="sym-1224567"></a>

## UE::ConfigAccessTracking::FConfigAccessData::operator !=

Source/Runtime/Core/Public/Misc/ConfigAccessData.h, строка 57 · prototype

```
bool UE::ConfigAccessTracking::FConfigAccessData::operator !=(const FConfigAccessData & Other) const
```

[Разбор связанной реализации](symbols-1225.md#sym-1224582)

<a id="sym-1224568"></a>

## UE::ConfigAccessTracking::FConfigAccessData::operator <

Source/Runtime/Core/Public/Misc/ConfigAccessData.h, строка 58 · prototype

```
bool UE::ConfigAccessTracking::FConfigAccessData::operator <(const FConfigAccessData & Other) const
```

[Разбор связанной реализации](symbols-1225.md#sym-1224583)

<a id="sym-1224569"></a>

## UE::ConfigAccessTracking::EscapeConfigTrackingTokenToString

Source/Runtime/Core/Public/Misc/ConfigAccessData.h, строка 61 · prototype

```
void UE::ConfigAccessTracking::EscapeConfigTrackingTokenToString(FName Token,FStringBuilderBase & Result)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198665)

<a id="sym-1224570"></a>

## UE::ConfigAccessTracking::EscapeConfigTrackingTokenAppendString

Source/Runtime/Core/Public/Misc/ConfigAccessData.h, строка 62 · prototype

```
void UE::ConfigAccessTracking::EscapeConfigTrackingTokenAppendString(FName Token,FStringBuilderBase & Result)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198666)

<a id="sym-1224571"></a>

## UE::ConfigAccessTracking::TryTokenizeConfigTrackingString

Source/Runtime/Core/Public/Misc/ConfigAccessData.h, строка 63 · prototype

```
bool UE::ConfigAccessTracking::TryTokenizeConfigTrackingString(FStringView Text,TArrayView<FStringBuilderBase * > OutTokens)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198667)

<a id="sym-1224572"></a>

## LexToString

Source/Runtime/Core/Public/Misc/ConfigAccessData.h, строка 70 · prototype

```
const TCHAR * LexToString(UE::ConfigAccessTracking::ELoadType LoadType)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198668)

Комментарий исходника

```
Convert ELoadType -> text
```

<a id="sym-1224573"></a>

## LexFromString

Source/Runtime/Core/Public/Misc/ConfigAccessData.h, строка 73 · prototype

```
void LexFromString(UE::ConfigAccessTracking::ELoadType & OutLoadType,FStringView Text)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198669)

Комментарий исходника

```
Convert text -> ELoadType
```

<a id="sym-1224574"></a>

## UE::ConfigAccessTracking::FConfigAccessData::FConfigAccessData

Source/Runtime/Core/Public/Misc/ConfigAccessData.h, строка 82 · function

```
UE::ConfigAccessTracking::FConfigAccessData::FConfigAccessData(ELoadType InLoadType,FName InConfigPlatform,FName InFileName,FName InSectionName,FName InValueName,const ITargetPlatform * InRequestingPlatform)
```

AST · строки 82–87

```
84 Инициализирует — : FConfigAccessData(InLoadType, InConfigPlatform.GetComparisonIndex(), InFileName.GetComparisonIndex(), InSectionName.GetComparisonIndex(), FMinimalName(InValueName), InRequestingPlatform)
86 Пустое тело функции.
```

<a id="sym-1224575"></a>

## UE::ConfigAccessTracking::FConfigAccessData::GetConfigPlatform

Source/Runtime/Core/Public/Misc/ConfigAccessData.h, строка 89 · function

```
FName UE::ConfigAccessTracking::FConfigAccessData::GetConfigPlatform() const
```

Возвращает результат FName с аргументами ConfigPlatform, ConfigPlatform, NAME_NO_NUMBER_INTERNAL. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает FName(ConfigPlatform, ConfigPlatform, NAME_NO_NUMBER_INTERNAL)
```

<a id="sym-1224576"></a>

## UE::ConfigAccessTracking::FConfigAccessData::GetFileName

Source/Runtime/Core/Public/Misc/ConfigAccessData.h, строка 94 · function

```
FName UE::ConfigAccessTracking::FConfigAccessData::GetFileName() const
```

Возвращает результат FName с аргументами FileName, FileName, NAME_NO_NUMBER_INTERNAL. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает FName(FileName, FileName, NAME_NO_NUMBER_INTERNAL)
```

<a id="sym-1224577"></a>

## UE::ConfigAccessTracking::FConfigAccessData::GetSectionName

Source/Runtime/Core/Public/Misc/ConfigAccessData.h, строка 99 · function

```
FName UE::ConfigAccessTracking::FConfigAccessData::GetSectionName() const
```

Возвращает результат FName с аргументами SectionName, SectionName, NAME_NO_NUMBER_INTERNAL. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает FName(SectionName, SectionName, NAME_NO_NUMBER_INTERNAL)
```

<a id="sym-1224578"></a>

## UE::ConfigAccessTracking::FConfigAccessData::GetValueName

Source/Runtime/Core/Public/Misc/ConfigAccessData.h, строка 104 · function

```
FName UE::ConfigAccessTracking::FConfigAccessData::GetValueName() const
```

Возвращает результат FName с аргументами ValueName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает FName(ValueName)
```

<a id="sym-1224579"></a>

## UE::ConfigAccessTracking::GetTypeHash

Source/Runtime/Core/Public/Misc/ConfigAccessData.h, строка 109 · function

```
uint32 UE::ConfigAccessTracking::GetTypeHash(const UE::ConfigAccessTracking::FConfigAccessData & Data)
```

AST · строки 109–118

```
111 Объявляет — uint32 Hash = static_cast<uint32>(Data.LoadType);
112 Записывает в Hash значение HashCombineFast(Hash, Data.ConfigPlatform.ToUnstableInt())
113 Записывает в Hash значение HashCombineFast(Hash, Data.FileName.ToUnstableInt())
114 Записывает в Hash значение HashCombineFast(Hash, Data.SectionName.ToUnstableInt())
115 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Data.ValueName))
116 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Data.RequestingPlatform))
117 Возвращает Hash
```

<a id="sym-1224580"></a>

## UE::ConfigAccessTracking::FConfigAccessData::IsSameConfigFile

Source/Runtime/Core/Public/Misc/ConfigAccessData.h, строка 120 · function

```
bool UE::ConfigAccessTracking::FConfigAccessData::IsSameConfigFile(const FConfigAccessData & Other) const
```

AST · строки 120–123

```
122 Возвращает LoadType == Other.LoadType && ConfigPlatform == Other.ConfigPlatform && FileName == Other.FileName
```

<a id="sym-1224581"></a>

## UE::ConfigAccessTracking::FConfigAccessData::operator ==

Source/Runtime/Core/Public/Misc/ConfigAccessData.h, строка 125 · function

```
bool UE::ConfigAccessTracking::FConfigAccessData::operator ==(const FConfigAccessData & Other) const
```

AST · строки 125–130

```
127 Возвращает LoadType == Other.LoadType && ConfigPlatform == Other.ConfigPlatform && FileName == Other.FileName && SectionName == Other.SectionName && ValueName == Other.ValueName && RequestingPlatform == Other.RequestingPlatform
```

<a id="sym-1224582"></a>

## UE::ConfigAccessTracking::FConfigAccessData::operator !=

Source/Runtime/Core/Public/Misc/ConfigAccessData.h, строка 132 · function

```
bool UE::ConfigAccessTracking::FConfigAccessData::operator !=(const FConfigAccessData & Other) const
```

AST · строки 132–135

```
134 Возвращает !(*this == Other)
```

<a id="sym-1224583"></a>

## UE::ConfigAccessTracking::FConfigAccessData::operator <

Source/Runtime/Core/Public/Misc/ConfigAccessData.h, строка 137 · function

```
bool UE::ConfigAccessTracking::FConfigAccessData::operator <(const FConfigAccessData & Other) const
```

AST · строки 137–172

```
139 Если (LoadType != Other.LoadType)
141   Возвращает static_cast<uint32>(LoadType) < static_cast<uint32>(Other.LoadType)
143 Если (ConfigPlatform != Other.ConfigPlatform)
145   Возвращает ConfigPlatform.LexicalLess(Other.ConfigPlatform)
147 Если (FileName != Other.FileName)
149   Возвращает FileName.LexicalLess(Other.FileName)
151 Если (SectionName != Other.SectionName)
153   Возвращает SectionName.LexicalLess(Other.SectionName)
155 Если (ValueName != Other.ValueName)
157   Возвращает FName(ValueName).LexicalLess(FName(Other.ValueName))
159 Если (RequestingPlatform != Other.RequestingPlatform)
161   Если (RequestingPlatform == nullptr)
163     Возвращает true
165   Если (Other.RequestingPlatform == nullptr)
167     Возвращает false
169   Возвращает RequestingPlatform->PlatformName() < Other.RequestingPlatform->PlatformName()
171 Возвращает false
```

<a id="sym-1224584"></a>

## UE::ConfigAccessTracking::FFile::FFile

Source/Runtime/Core/Public/Misc/ConfigAccessTracking.h, строка 65 · prototype

```
UE::ConfigAccessTracking::FFile::FFile(const FConfigFile * InConfigFile)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198670)

<a id="sym-1224585"></a>

## UE::ConfigAccessTracking::FFile::GetFilenameToLoad

Source/Runtime/Core/Public/Misc/ConfigAccessTracking.h, строка 66 · prototype

```
FName UE::ConfigAccessTracking::FFile::GetFilenameToLoad() const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198671)

<a id="sym-1224586"></a>

## UE::ConfigAccessTracking::FFile::GetPlatformName

Source/Runtime/Core/Public/Misc/ConfigAccessTracking.h, строка 67 · prototype

```
FName UE::ConfigAccessTracking::FFile::GetPlatformName()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198672)

<a id="sym-1224587"></a>

## UE::ConfigAccessTracking::FFile::SetAsLoadTypeConfigSystem

Source/Runtime/Core/Public/Misc/ConfigAccessTracking.h, строка 68 · prototype

```
void UE::ConfigAccessTracking::FFile::SetAsLoadTypeConfigSystem(FConfigCacheIni & ConfigSystem,FConfigFile & ConfigFile)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198673)

<a id="sym-1224588"></a>

## UE::ConfigAccessTracking::FSection::FSection

Source/Runtime/Core/Public/Misc/ConfigAccessTracking.h, строка 93 · prototype

```
UE::ConfigAccessTracking::FSection::FSection(FFile & InFileAccess,FStringView InSectionName)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198674)

<a id="sym-1224589"></a>

## UE::ConfigAccessTracking::FConfigValueReadCallbackId::IsValid

Source/Runtime/Core/Public/Misc/ConfigAccessTracking.h, строка 107 · function

```
bool UE::ConfigAccessTracking::FConfigValueReadCallbackId::IsValid()
```

Результат определяет оператор != для левого операнда Id и правого операнда -1.

AST · строки 107–107

```
107 Возвращает Id != -1
```

<a id="sym-1224590"></a>

## UE::ConfigAccessTracking::AddConfigValueReadCallback

Source/Runtime/Core/Public/Misc/ConfigAccessTracking.h, строка 111 · prototype

```
FConfigValueReadCallbackId UE::ConfigAccessTracking::AddConfigValueReadCallback(FConfigValueReadCallbackFunc Callback)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198686)

Комментарий исходника

```
Subscribe to events sent whenever any FConfigValue is read.
```

<a id="sym-1224591"></a>

## UE::ConfigAccessTracking::RemoveConfigValueReadCallback

Source/Runtime/Core/Public/Misc/ConfigAccessTracking.h, строка 113 · prototype

```
void UE::ConfigAccessTracking::RemoveConfigValueReadCallback(FConfigValueReadCallbackId DelegateHandle)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198687)

Комментарий исходника

```
Remove a subscriber that was added via FConfigValue.
```

<a id="sym-1224592"></a>

## UE::ConfigAccessTracking::FIgnoreScope::FIgnoreScope

Source/Runtime/Core/Public/Misc/ConfigAccessTracking.h, строка 119 · prototype

```
UE::ConfigAccessTracking::FIgnoreScope::FIgnoreScope()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198675)

<a id="sym-1224593"></a>

## UE::ConfigAccessTracking::FIgnoreScope::~FIgnoreScope

Source/Runtime/Core/Public/Misc/ConfigAccessTracking.h, строка 120 · prototype

```
UE::ConfigAccessTracking::FIgnoreScope::~FIgnoreScope()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198676)

<a id="sym-1224594"></a>

## UE::ConfigAccessTracking::Private::OnConfigValueReadInternal

Source/Runtime/Core/Public/Misc/ConfigAccessTracking.h, строка 135 · prototype

```
void UE::ConfigAccessTracking::Private::OnConfigValueReadInternal(UE::ConfigAccessTracking::FSection * Section,FMinimalName ValueName,const FConfigValue & ConfigValue)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198685)

<a id="sym-1224595"></a>

## UE::ConfigAccessTracking::Private::OnConfigValueRead

Source/Runtime/Core/Public/Misc/ConfigAccessTracking.h, строка 138 · function

```
void UE::ConfigAccessTracking::Private::OnConfigValueRead(UE::ConfigAccessTracking::FSection * Section,FMinimalName ValueName,const FConfigValue & ConfigValue)
```

AST · строки 138–145

```
141 Если (ConfigValueReadCallbackQuantity.load(std::memory_order_acquire) > 0)
143   Вызывает OnConfigValueReadInternal(Section, ValueName, ConfigValue)
```

<a id="sym-1224596"></a>

## UE::ConfigAccessTracking::FIgnoreScope::FIgnoreScope

Source/Runtime/Core/Public/Misc/ConfigAccessTracking.h, строка 163 · function

```
UE::ConfigAccessTracking::FIgnoreScope::FIgnoreScope()
```

AST · строки 163–163

```
163 Пустое тело функции.
```

<a id="sym-1224597"></a>

## UE::ConfigAccessTracking::FIgnoreScope::~FIgnoreScope

Source/Runtime/Core/Public/Misc/ConfigAccessTracking.h, строка 164 · prototype

```
UE::ConfigAccessTracking::FIgnoreScope::~FIgnoreScope()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198676)

<a id="sym-1224598"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 54 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogConfig,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1224599"></a>

## GetSectionAccess

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 126 · prototype

```
UE::ConfigAccessTracking::FSection * GetSectionAccess(const FConfigSection * InSection)
```

[Разбор связанной реализации](symbols-1225.md#sym-1224902)

<a id="sym-1224600"></a>

## FConfigValue::FConfigValue

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 158 · function

```
FConfigValue::FConfigValue()
```

AST · строки 158–160

```
159 Инициализирует — : FConfigValue(nullptr, NAME_None)
160 Пустое тело функции.
```

<a id="sym-1224601"></a>

## FConfigValue::FConfigValue

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 162 · function

```
FConfigValue::FConfigValue(const FConfigSection * InSection,FName InValueName,EValueType Type=EValueType::Combined)
```

AST · строки 162–169

```
163 Инициализирует — : ValueType(Type) #if UE_WITH_CONFIG_TRACKING , SectionAccess(GetSectionAccess(InSection)) , ValueName(InValueName)
168 Пустое тело функции.
```

<a id="sym-1224602"></a>

## FConfigValue::FConfigValue

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 171 · function

```
FConfigValue::FConfigValue(const TCHAR * InValue,EValueType Type=EValueType::Combined)
```

AST · строки 171–173

```
172 Инициализирует — : FConfigValue(nullptr, NAME_None, InValue, Type)
173 Пустое тело функции.
```

<a id="sym-1224603"></a>

## FConfigValue::FConfigValue

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 175 · function

```
FConfigValue::FConfigValue(const FConfigSection * InSection,FName InValueName,const TCHAR * InValue,EValueType Type=EValueType::Combined)
```

AST · строки 175–185

```
176 Инициализирует — : SavedValue(InValue) , ValueType(Type) #if UE_WITH_CONFIG_TRACKING , SectionAccess(GetSectionAccess(InSection)) , ValueName(InValueName)
183 Записывает в SavedValueHash значение FTextLocalizationResource::HashString(SavedValue)
184 Записывает в bExpandOnDemand значение NeedsToExpandValue()
```

<a id="sym-1224604"></a>

## FConfigValue::FConfigValue

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 187 · function

```
FConfigValue::FConfigValue(const FString & InValue,EValueType Type=EValueType::Combined)
```

AST · строки 187–189

```
188 Инициализирует — : FConfigValue(nullptr, NAME_None, InValue, Type)
189 Пустое тело функции.
```

<a id="sym-1224605"></a>

## FConfigValue::FConfigValue

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 191 · function

```
FConfigValue::FConfigValue(const FConfigSection * InSection,FName InValueName,const FString & InValue,EValueType Type=EValueType::Combined)
```

AST · строки 191–201

```
192 Инициализирует — : SavedValue(InValue) , ValueType(Type) #if UE_WITH_CONFIG_TRACKING , SectionAccess(GetSectionAccess(InSection)) , ValueName(InValueName)
199 Записывает в SavedValueHash значение FTextLocalizationResource::HashString(SavedValue)
200 Записывает в bExpandOnDemand значение NeedsToExpandValue()
```

<a id="sym-1224606"></a>

## FConfigValue::FConfigValue

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 203 · function

```
FConfigValue::FConfigValue(FString && InValue,EValueType Type=EValueType::Combined)
```

AST · строки 203–205

```
204 Инициализирует — : FConfigValue(nullptr, NAME_None, MoveTemp(InValue), Type)
205 Пустое тело функции.
```

<a id="sym-1224607"></a>

## FConfigValue::FConfigValue

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 207 · function

```
FConfigValue::FConfigValue(const FConfigSection * InSection,FName InValueName,FString && InValue,EValueType Type=EValueType::Combined)
```

AST · строки 207–217

```
208 Инициализирует — : SavedValue(MoveTemp(InValue)) , ValueType(Type) #if UE_WITH_CONFIG_TRACKING , SectionAccess(GetSectionAccess(InSection)) , ValueName(InValueName)
215 Записывает в SavedValueHash значение FTextLocalizationResource::HashString(SavedValue)
216 Записывает в bExpandOnDemand значение NeedsToExpandValue()
```

<a id="sym-1224608"></a>

## FConfigValue::FConfigValue

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 219 · function

```
FConfigValue::FConfigValue(const FConfigValue & InConfigValue)
```

AST · строки 219–230

```
220 Инициализирует — : SavedValue(InConfigValue.SavedValue) , SavedValueHash(InConfigValue.SavedValueHash) , ValueType(InConfigValue.ValueType) , bExpandOnDemand(InConfigValue.bExpandOnDemand) #if UE_WITH_CONFIG_TRACKING , SectionAccess(InConfigValue.SectionAccess) , ValueName(InConfigValue.ValueName)
228 Пустое тело функции.
```

<a id="sym-1224609"></a>

## FConfigValue::FConfigValue

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 232 · function

```
FConfigValue::FConfigValue(FConfigValue && InConfigValue)
```

AST · строки 232–243

```
233 Инициализирует — : SavedValue(MoveTemp(InConfigValue.SavedValue)) , SavedValueHash(InConfigValue.SavedValueHash) , ValueType(InConfigValue.ValueType) , bExpandOnDemand(InConfigValue.bExpandOnDemand) #if UE_WITH_CONFIG_TRACKING , SectionAccess(MoveTemp(InConfigValue.SectionAccess)) , ValueName(InConfigValue.ValueName)
241 Пустое тело функции.
```

<a id="sym-1224610"></a>

## FConfigValue::operator =

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 245 · function

```
FConfigValue & FConfigValue::operator =(FConfigValue && RHS)
```

Границы Ctags · строки 245–257

```
247 Записывает в SavedValue значение MoveTemp(RHS.SavedValue)
248 Записывает в SavedValueHash значение RHS.SavedValueHash
249 Записывает в ValueType значение RHS.ValueType
250 Записывает в bExpandOnDemand значение RHS.bExpandOnDemand
251 Ветка препроцессора — #if UE_WITH_CONFIG_TRACKING
252   Записывает в SectionAccess значение MoveTemp(RHS.SectionAccess)
253   Записывает в ValueName значение RHS.ValueName
256 Возвращает *this
```

<a id="sym-1224611"></a>

## FConfigValue::operator =

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 259 · function

```
FConfigValue & FConfigValue::operator =(const FConfigValue & RHS)
```

Границы Ctags · строки 259–271

```
261 Записывает в SavedValue значение RHS.SavedValue
262 Записывает в SavedValueHash значение RHS.SavedValueHash
263 Записывает в ValueType значение RHS.ValueType
264 Записывает в bExpandOnDemand значение RHS.bExpandOnDemand
265 Ветка препроцессора — #if UE_WITH_CONFIG_TRACKING
266   Записывает в SectionAccess значение RHS.SectionAccess
267   Записывает в ValueName значение RHS.ValueName
270 Возвращает *this
```

<a id="sym-1224612"></a>

## FConfigValue::operator =

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 273 · function

```
FConfigValue & FConfigValue::operator =(const TCHAR * RHS)
```

Границы Ctags · строки 273–277

```
275 Записывает в *this значение FString(RHS)
276 Возвращает *this
```

<a id="sym-1224613"></a>

## FConfigValue::operator =

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 278 · function

```
FConfigValue & FConfigValue::operator =(const FString & RHS)
```

Границы Ctags · строки 278–282

```
280 Записывает в *this значение FString(RHS)
281 Возвращает *this
```

<a id="sym-1224614"></a>

## FConfigValue::operator =

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 283 · function

```
FConfigValue & FConfigValue::operator =(FString && RHS)
```

Границы Ctags · строки 283–289

```
285 Записывает в SavedValue значение MoveTemp(RHS)
286 Записывает в SavedValueHash значение FTextLocalizationResource::HashString(SavedValue)
287 Записывает в bExpandOnDemand значение NeedsToExpandValue()
288 Возвращает *this
```

<a id="sym-1224615"></a>

## FConfigValue::GetValue

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 292 · function

```
FString FConfigValue::GetValue() const
```

AST · строки 292–298

```
294 Ветка препроцессора — #if UE_WITH_CONFIG_TRACKING
295   Вызывает UE::ConfigAccessTracking::Private::OnConfigValueRead(SectionAccess, ValueName, *this)
297 Возвращает bExpandOnDemand ? ExpandValue(SavedValue) : SavedValue
```

<a id="sym-1224616"></a>

## FConfigValue::GetSavedValue

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 301 · function

```
const FString & FConfigValue::GetSavedValue() const
```

Границы Ctags · строки 301–307

```
303 Ветка препроцессора — #if UE_WITH_CONFIG_TRACKING
304   Вызывает UE::ConfigAccessTracking::Private::OnConfigValueRead(SectionAccess, ValueName, *this)
306 Возвращает SavedValue
```

<a id="sym-1224617"></a>

## FConfigValue::SetSectionAccess

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 309 · function

```
void FConfigValue::SetSectionAccess(UE::ConfigAccessTracking::FSection * InSectionAccess)
```

Выполняет присваивание SectionAccess из InSectionAccess. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 309–312

```
311 Записывает в SectionAccess значение InSectionAccess
```

<a id="sym-1224618"></a>

## FConfigValue::operator ==

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 315 · function

```
bool FConfigValue::operator ==(const FConfigValue & Other) const
```

Результат определяет оператор == для левого операнда SavedValueHash и правого операнда Other.SavedValueHash.

AST · строки 315–315

```
315 Возвращает SavedValueHash == Other.SavedValueHash
```

<a id="sym-1224619"></a>

## FConfigValue::operator !=

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 316 · function

```
bool FConfigValue::operator !=(const FConfigValue & Other) const
```

AST · строки 316–316

```
316 Возвращает !(FConfigValue::operator==(Other))
```

<a id="sym-1224620"></a>

## operator <<

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 318 · function

```
FArchive & operator <<(FArchive & Ar,FConfigValue & ConfigValue)
```

Границы Ctags · строки 318–322

```
320 Операция — FStructuredArchiveFromArchive(Ar).GetSlot() << ConfigValue
321 Возвращает Ar
```

<a id="sym-1224621"></a>

## operator <<

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 324 · function

```
void operator <<(FStructuredArchive::FSlot Slot,FConfigValue & ConfigValue)
```

AST · строки 324–332

```
326 Операция — Slot << ConfigValue.SavedValue
328 Если (Slot.GetUnderlyingArchive().IsLoading())
330   Записывает в ConfigValue.bExpandOnDemand значение ConfigValue.NeedsToExpandValue()
```

<a id="sym-1224622"></a>

## FConfigValue::ExpandValue

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 342 · prototype

```
bool FConfigValue::ExpandValue(const FString & InCollapsedValue,FString & OutExpandedValue)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198698)

Комментарий исходника

```
Given a collapsed config value, try and produce an expanded version of it (removing any placeholder tokens).

@param InCollapsedValue		The collapsed config value to try and expand.
@param OutExpandedValue		String to fill with the expanded version of the config value.

@return true if expansion occurred, false if the collapsed and expanded values are equal.
```

<a id="sym-1224623"></a>

## FConfigValue::ExpandValue

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 351 · prototype

```
FString FConfigValue::ExpandValue(const FString & InCollapsedValue)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198700)

Комментарий исходника

```
Given a collapsed config value, try and produce an expanded version of it (removing any placeholder tokens).

@param InCollapsedValue		The collapsed config value to try and expand.

@return The expanded version of the config value.
```

<a id="sym-1224624"></a>

## FConfigValue::CollapseValue

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 361 · prototype

```
bool FConfigValue::CollapseValue(const FString & InExpandedValue,FString & OutCollapsedValue)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198702)

Комментарий исходника

```
Given an expanded config value, try and produce a collapsed version of it (adding any placeholder tokens).

@param InExpandedValue		The expanded config value to try and expand.
@param OutCollapsedValue		String to fill with the collapsed version of the config value.

@return true if collapsing occurred, false if the collapsed and expanded values are equal.
```

<a id="sym-1224625"></a>

## FConfigValue::CollapseValue

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 370 · prototype

```
FString FConfigValue::CollapseValue(const FString & InExpandedValue)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198704)

Комментарий исходника

```
Given an expanded config value, try and produce a collapsed version of it (adding any placeholder tokens).

@param InExpandedValue		The expanded config value to try and expand.

@return The collapsed version of the config value.
```

<a id="sym-1224626"></a>

## FConfigValue::GetValueForWriting

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 377 · function

```
UE_FORCEINLINE_HINT FString FConfigValue::GetValueForWriting() const
```

AST · строки 377–380

```
379 Возвращает bExpandOnDemand ? ExpandValue(SavedValue) : SavedValue
```

<a id="sym-1224627"></a>

## FConfigValue::GetSavedValueForWriting

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 387 · function

```
const FString & FConfigValue::GetSavedValueForWriting() const
```

Границы Ctags · строки 387–390

```
389 Возвращает SavedValue
```

<a id="sym-1224628"></a>

## FConfigValue::NeedsToExpandValue

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 394 · prototype

```
bool FConfigValue::NeedsToExpandValue()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198701)

Комментарий исходника

```
Internal version of ExpandValue that expands SavedValue into ExpandedValue, or produces an empty ExpandedValue if no expansion occurred.
```

<a id="sym-1224629"></a>

## FConfigSection::FConfigSection

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 415 · function

```
FConfigSection::FConfigSection()
```

AST · строки 415–418

```
416 Инициализирует — : FConfigSection(nullptr)
417 Пустое тело функции.
```

<a id="sym-1224630"></a>

## FConfigSection::FConfigSection

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 420 · function

```
FConfigSection::FConfigSection(UE::ConfigAccessTracking::FSection * InSectionAccess)
```

Границы Ctags · строки 420–425

```
424 Пустое тело функции.
```

<a id="sym-1224631"></a>

## FConfigSection::HasQuotes

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 434 · prototype

```
bool FConfigSection::HasQuotes(const FString & Test)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198717)

Комментарий исходника

```
Check whether the input string is surrounded by quotes

@param Test The string to check

@return true if the input string is surrounded by quotes
```

<a id="sym-1224632"></a>

## FConfigSection::operator ==

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 435 · prototype

```
bool FConfigSection::operator ==(const FConfigSection & Other) const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198718)

<a id="sym-1224633"></a>

## FConfigSection::operator !=

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 436 · prototype

```
bool FConfigSection::operator !=(const FConfigSection & Other) const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198719)

<a id="sym-1224634"></a>

## FConfigSection::HandleAddCommand

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 439 · prototype

```
void FConfigSection::HandleAddCommand(FName ValueName,FString && Value,bool bAppendValueIfNotArrayOfStructsKeyUsed)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198723)

Комментарий исходника

```
process the '+' and '.' commands, takingf into account ArrayOfStruct unique keys
```

<a id="sym-1224635"></a>

## FConfigSection::HandleArrayOfKeyedStructsCommand

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 441 · prototype

```
bool FConfigSection::HandleArrayOfKeyedStructsCommand(FName Key,FString && Value)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198724)

<a id="sym-1224636"></a>

## FConfigSection::MultiFind

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 444 · function

```
void FConfigSection::MultiFind(const FName Key,TArray<FConfigValue,Allocator> & OutValues,const bool bMaintainOrder=false) const
```

Передаёт управление FConfigSectionMap::MultiFind с аргументами Key, OutValues, bMaintainOrder. Сам вызов записан как отдельная инструкция.

AST · строки 444–447

```
446 Вызывает FConfigSectionMap::MultiFind(Key, OutValues, bMaintainOrder)
```

<a id="sym-1224637"></a>

## FConfigSection::MultiFind

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 450 · function

```
void FConfigSection::MultiFind(const FName Key,TArray<FString,Allocator> & OutValues,const bool bMaintainOrder=false) const
```

AST · строки 450–461

```
452 Цикл — for (typename ElementSetType::TConstKeyIterator It(Pairs, Key); It; ++It)
454   Вызывает OutValues.Add(It->Value.GetValue())
457 Если (bMaintainOrder)
459   Вызывает Algo::Reverse(OutValues)
```

<a id="sym-1224638"></a>

## FConfigSection::GetString

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 463 · prototype

```
bool FConfigSection::GetString(const TCHAR * Key,FString & Value) const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198725)

<a id="sym-1224639"></a>

## FConfigSection::GetText

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 464 · prototype

```
bool FConfigSection::GetText(const TCHAR * Section,const TCHAR * Key,FText & Value) const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198726)

<a id="sym-1224640"></a>

## FConfigSection::GetInt

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 465 · prototype

```
bool FConfigSection::GetInt(const TCHAR * Key,int32 & Value) const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198727)

<a id="sym-1224641"></a>

## FConfigSection::GetUInt

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 466 · prototype

```
bool FConfigSection::GetUInt(const TCHAR * Key,uint32 & Value) const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198728)

<a id="sym-1224642"></a>

## FConfigSection::GetFloat

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 467 · prototype

```
bool FConfigSection::GetFloat(const TCHAR * Key,float & Value) const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198729)

<a id="sym-1224643"></a>

## FConfigSection::GetDouble

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 468 · prototype

```
bool FConfigSection::GetDouble(const TCHAR * Key,double & Value) const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198730)

<a id="sym-1224644"></a>

## FConfigSection::GetInt64

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 469 · prototype

```
bool FConfigSection::GetInt64(const TCHAR * Key,int64 & Value) const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198731)

<a id="sym-1224645"></a>

## FConfigSection::GetBool

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 470 · prototype

```
bool FConfigSection::GetBool(const TCHAR * Key,bool & Value) const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198732)

<a id="sym-1224646"></a>

## FConfigSection::GetArray

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 471 · prototype

```
int32 FConfigSection::GetArray(const TCHAR * Key,TArray<FString> & Value) const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198733)

<a id="sym-1224647"></a>

## FConfigSection::AreSectionsEqualForWriting

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 491 · prototype

```
bool FConfigSection::AreSectionsEqualForWriting(const FConfigSection & A,const FConfigSection & B)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198720)

<a id="sym-1224648"></a>

## FConfigCommandStream::ProcessCommand

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 546 · prototype

```
void FConfigCommandStream::ProcessCommand(SectionType * Section,FStringView SectionName,FConfigValue::EValueType Command,FName Key,FString && Value)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198809)

<a id="sym-1224649"></a>

## FConfigCommandStream::FindOrAddSectionInternal

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 547 · prototype

```
FConfigCommandStreamSection * FConfigCommandStream::FindOrAddSectionInternal(const FString & SectionName)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198810)

<a id="sym-1224650"></a>

## FConfigCommandStream::FillFileFromDisk

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 548 · prototype

```
bool FConfigCommandStream::FillFileFromDisk(const FString & Filename,bool bHandleSymbolCommands)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198808)

<a id="sym-1224651"></a>

## FConfigCommandStream::Shrink

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 550 · prototype

```
void FConfigCommandStream::Shrink()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198811)

<a id="sym-1224652"></a>

## FConfigFile::FConfigFile

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 623 · prototype

```
FConfigFile::FConfigFile()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198740)

<a id="sym-1224653"></a>

## FConfigFile::FConfigFile

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 624 · function

```
FConfigFile::FConfigFile(int32)
```

AST · строки 624–624

```
624 Пустое тело функции.
```

<a id="sym-1224654"></a>

## FConfigFile::~FConfigFile

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 625 · prototype

```
FConfigFile::~FConfigFile()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198741)

<a id="sym-1224655"></a>

## FConfigFile::FConfigFile

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 626 · prototype

```
FConfigFile::FConfigFile(const FConfigFile & Other)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198742)

<a id="sym-1224656"></a>

## FConfigFile::FConfigFile

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 627 · prototype

```
FConfigFile::FConfigFile(FConfigFile && Other)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198743)

<a id="sym-1224657"></a>

## FConfigFile::operator =

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 628 · prototype

```
FConfigFile & FConfigFile::operator =(const FConfigFile & Other)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198744)

<a id="sym-1224658"></a>

## FConfigFile::operator =

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 629 · prototype

```
FConfigFile & FConfigFile::operator =(FConfigFile && Other)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198745)

<a id="sym-1224659"></a>

## FConfigFile::FindOrAddConfigSection

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 632 · prototype

```
const FConfigSection * FConfigFile::FindOrAddConfigSection(const FString & Name)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198752)

Комментарий исходника

```
looks for a section by name, and creates an empty one if it can't be found
```

<a id="sym-1224660"></a>

## FConfigFile::FindSection

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 634 · function

```
const FConfigSection * FConfigFile::FindSection(const FString & SectionName) const
```

AST · строки 634–638

```
636 Объявляет — UE::TReadScopeLock ScopeLock(ConfigFileMapLock);
637 Возвращает FConfigFileMap::Find(SectionName)
```

<a id="sym-1224661"></a>

## FConfigFile::Num

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 640 · function

```
int32 FConfigFile::Num() const
```

AST · строки 640–644

```
642 Объявляет — UE::TReadScopeLock ScopeLock(ConfigFileMapLock);
643 Возвращает FConfigFileMap::Num()
```

<a id="sym-1224662"></a>

## FConfigFile::IsEmpty

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 646 · function

```
bool FConfigFile::IsEmpty() const
```

AST · строки 646–650

```
648 Объявляет — UE::TReadScopeLock ScopeLock(ConfigFileMapLock);
649 Возвращает FConfigFileMap::IsEmpty()
```

<a id="sym-1224663"></a>

## FConfigFile::Empty

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 652 · function

```
void FConfigFile::Empty(int32 ExpectedNumElements=0)
```

AST · строки 652–656

```
654 Объявляет — UE::TWriteScopeLock ScopeLock(ConfigFileMapLock);
655 Вызывает FConfigFileMap::Empty(ExpectedNumElements)
```

<a id="sym-1224664"></a>

## FConfigFile::Contains

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 658 · function

```
bool FConfigFile::Contains(const FString & SectionName) const
```

AST · строки 658–662

```
660 Объявляет — UE::TReadScopeLock ScopeLock(ConfigFileMapLock);
661 Возвращает FConfigFileMap::Contains(SectionName)
```

<a id="sym-1224665"></a>

## FConfigFile::GetKeys

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 664 · function

```
int32 FConfigFile::GetKeys(TArray<FString> & Keys) const
```

AST · строки 664–668

```
666 Объявляет — UE::TReadScopeLock ScopeLock(ConfigFileMapLock);
667 Возвращает FConfigFileMap::GetKeys(Keys)
```

<a id="sym-1224666"></a>

## FConfigFile::GetKeys

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 670 · function

```
int32 FConfigFile::GetKeys(TSet<FString> & Keys) const
```

AST · строки 670–674

```
672 Объявляет — UE::TReadScopeLock ScopeLock(ConfigFileMapLock);
673 Возвращает FConfigFileMap::GetKeys(Keys)
```

<a id="sym-1224667"></a>

## FConfigFile::Remove

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 676 · function

```
int32 FConfigFile::Remove(KeyInitType InKey)
```

AST · строки 676–680

```
678 Объявляет — UE::TWriteScopeLock ScopeLock(ConfigFileMapLock);
679 Возвращает FConfigFileMap::Remove(InKey)
```

<a id="sym-1224668"></a>

## FConfigFile::Add

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 682 · function

```
ValueType & FConfigFile::Add(const KeyType & InKey,const ValueType & InValue)
```

Границы Ctags · строки 682–686

```
684 Объявляет — UE::TWriteScopeLock ScopeLock(ConfigFileMapLock);
685 Возвращает FConfigFileMap::Add(InKey, InValue)
```

<a id="sym-1224669"></a>

## FConfigFile::Add

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 688 · function

```
ValueType & FConfigFile::Add(const KeyType & InKey,ValueType && InValue)
```

Границы Ctags · строки 688–692

```
690 Объявляет — UE::TWriteScopeLock ScopeLock(ConfigFileMapLock);
691 Возвращает FConfigFileMap::Add(InKey, MoveTempIfPossible(InValue))
```

<a id="sym-1224670"></a>

## FConfigFile::Add

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 694 · function

```
ValueType & FConfigFile::Add(KeyType && InKey,const ValueType & InValue)
```

Границы Ctags · строки 694–698

```
696 Объявляет — UE::TWriteScopeLock ScopeLock(ConfigFileMapLock);
697 Возвращает FConfigFileMap::Add(MoveTempIfPossible(InKey), InValue)
```

<a id="sym-1224671"></a>

## FConfigFile::Add

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 700 · function

```
ValueType & FConfigFile::Add(KeyType && InKey,ValueType && InValue)
```

Границы Ctags · строки 700–704

```
702 Объявляет — UE::TWriteScopeLock ScopeLock(ConfigFileMapLock);
703 Возвращает FConfigFileMap::Add(MoveTempIfPossible(InKey), MoveTempIfPossible(InValue))
```

<a id="sym-1224672"></a>

## FConfigFile::Append

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 706 · function

```
void FConfigFile::Append(TMap<FString,FConfigSection> Other)
```

AST · строки 706–710

```
708 Объявляет — UE::TWriteScopeLock ScopeLock(ConfigFileMapLock);
709 Вызывает FConfigFileMap::Append(MoveTemp(Other))
```

<a id="sym-1224673"></a>

## FConfigFile::Reset

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 712 · function

```
void FConfigFile::Reset()
```

AST · строки 712–716

```
714 Объявляет — UE::TWriteScopeLock ScopeLock(ConfigFileMapLock);
715 Вызывает FConfigFileMap::Reset()
```

<a id="sym-1224674"></a>

## FConfigFile::begin

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 718 · function

```
TRangedForConstIterator FConfigFile::begin() const
```

AST · строки 718–722

```
720 Объявляет — UE::TReadScopeLock ScopeLock(ConfigFileMapLock);
721 Возвращает TRangedForConstIterator(Pairs.begin())
```

<a id="sym-1224675"></a>

## FConfigFile::end

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 724 · function

```
TRangedForConstIterator FConfigFile::end() const
```

AST · строки 724–728

```
726 Объявляет — UE::TReadScopeLock ScopeLock(ConfigFileMapLock);
727 Возвращает TRangedForConstIterator(Pairs.end())
```

<a id="sym-1224676"></a>

## FConfigFile::operator ==

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 732 · prototype

```
bool FConfigFile::operator ==(const FConfigFile & Other) const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198749)

<a id="sym-1224677"></a>

## FConfigFile::operator !=

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 733 · prototype

```
bool FConfigFile::operator !=(const FConfigFile & Other) const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198750)

<a id="sym-1224678"></a>

## FConfigFile::Combine

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 735 · prototype

```
bool FConfigFile::Combine(const FString & Filename,bool bHandleSymbolCommands=true)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198753)

<a id="sym-1224679"></a>

## FConfigFile::CombineFromBuffer

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 736 · prototype

```
void FConfigFile::CombineFromBuffer(const FString & Buffer,const FString & FileHint,bool bHandleSymbolCommands=true)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198770)

<a id="sym-1224680"></a>

## FConfigFile::Read

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 737 · prototype

```
void FConfigFile::Read(const FString & Filename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198772)

<a id="sym-1224681"></a>

## FConfigFile::ApplyFile

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 743 · prototype

```
bool FConfigFile::ApplyFile(const FConfigCommandStream * File)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198762)

Комментарий исходника

```
Apply the contents of the given file (which must have non-Combined ValueTypes stored in it, it is a logic error otherwise and will assert)
The values in this file will be Combined type
```

<a id="sym-1224682"></a>

## FConfigFile::WriteTempFileThenMove

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 746 · prototype

```
bool FConfigFile::WriteTempFileThenMove()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198780)

Комментарий исходника

```
Whether to write a temp file then move it to it's destination when saving.
```

<a id="sym-1224683"></a>

## FConfigFile::Write

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 749 · prototype

```
bool FConfigFile::Write(const FString & Filename,bool bDoRemoteWrite=true,const FString & PrefixText=FString ())
```

[Разбор связанной реализации](symbols-1199.md#sym-1198781)

Комментарий исходника

```
Write this ConfigFile to the given Filename, constructed the text from the config sections in *this, prepended by the optional PrefixText
```

<a id="sym-1224684"></a>

## FConfigFile::WriteToString

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 754 · prototype

```
void FConfigFile::WriteToString(FString & InOutText,const FString & SimulatedFilename=FString (),const FString & PrefixText=FString ())
```

[Разбор связанной реализации](symbols-1199.md#sym-1198782)

Комментарий исходника

```
Write this ConfigFile to the given string, constructed the text from the config sections in *this, prepended by the optional PrefixText 
@param SimulatedFilename - If writing a default hierarchal ini, can be used to correctly deduce position in the hierarchy
```

<a id="sym-1224685"></a>

## FConfigFile::IsADefaultIniWrite

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 758 · prototype

```
bool FConfigFile::IsADefaultIniWrite(const FString & Filename,int32 & OutIniCombineThreshold) const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198783)

Комментарий исходника

```
Determine if writing a default hierarchal ini, and deduce position in the hierarchy
```

<a id="sym-1224686"></a>

## FConfigFile::WriteInternal

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 773 · prototype

```
bool FConfigFile::WriteInternal(const FString & Filename,bool bDoRemoteWrite,TMap<FString,FString> & InOutSectionTexts,const TArray<FString> & InSectionOrder,FString * OriginalContents)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198784)

Комментарий исходника

```
Write a ConfigFile to the given Filename, constructed from the given SectionTexts, in the given order, with sections in *this overriding sections in SectionTexts
@param Filename - The file to write to
@param bDoRemoteWrite - If true, also write the file to FRemoteConfig::Get()
@param InOutSectionTexts - A map from section name to existing text for that section; text does not include the name of the section.
 Entries in the TMap that also exist in *this will be updated.
 If the empty string is present, it will be written out first (it is interpreted as a prefix before the first section)
@param InSectionOrder - List of section names in the order in which each section should be written to disk, from e.g. the existing file.
 Any section in this array that is not found in InOutSectionTexts will be ignored.
 Any section in InOutSectionTexts that is not in this array will be appended to the end.
 Duplicate entries are ignored; the first found index is used.
@param OriginalContents - [optional] If set, and the string matches the generated string to write out, we skip the write to disk (it will return true)
@return TRUE if the write was successful
```

<a id="sym-1224687"></a>

## FConfigFile::WriteToStringInternal

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 788 · prototype

```
void FConfigFile::WriteToStringInternal(FString & InOutText,bool bIsADefaultIniWrite,int32 IniCombineThreshold,TMap<FString,FString> & InOutSectionTexts,const TArray<FString> & InSectionOrder)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198785)

Комментарий исходника

```
Write a ConfigFile to InOutText, constructed from the given SectionTexts, in the given order, with sections in *this overriding sections in SectionTexts
@param InOutText - The string to write to
@param bIsADefaultIniWrite - If true, force all properties to be written
@param IniCombineThreshold - Cutoff level for combining ini (to prevent applying changes from the same ini that we're writing)
@param InOutSectionTexts - A map from section name to existing text for that section; text does not include the name of the section.
 Entries in the TMap that also exist in *this will be updated.
 If the empty string is present, it will be written out first (it is interpreted as a prefix before the first section)
@param InSectionOrder - List of section names in the order in which each section should be written to disk, from e.g. the existing file.
 Any section in this array that is not found in InOutSectionTexts will be ignored.
 Any section in InOutSectionTexts that is not in this array will be appended to the end.
 Duplicate entries are ignored; the first found index is used.
@return TRUE if the write was successful
```

<a id="sym-1224688"></a>

## FConfigFile::Cleanup

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 792 · prototype

```
void FConfigFile::Cleanup()
```

Комментарий исходника

```
Delete all of the inner ConfigFiles, for destruction or preparing to re-read
```

<a id="sym-1224689"></a>

## FConfigFile::Shrink

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 794 · prototype

```
void FConfigFile::Shrink()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198754)

<a id="sym-1224690"></a>

## FConfigFile::FillFileFromBuffer

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 796 · prototype

```
void FConfigFile::FillFileFromBuffer(FStringView Buffer,bool bHandleSymbolCommands,const FString & FileHint)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198768)

<a id="sym-1224691"></a>

## FConfigFile::FillFileFromDisk

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 797 · prototype

```
bool FConfigFile::FillFileFromDisk(const FString & Filename,bool bHandleSymbolCommands)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198769)

<a id="sym-1224692"></a>

## FConfigFile::ProcessCommand

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 798 · prototype

```
void FConfigFile::ProcessCommand(FConfigSection * Section,FStringView SectionName,FConfigValue::EValueType Command,FName Key,FString && Value)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198763)

<a id="sym-1224693"></a>

## FConfigFile::FindOrAddSectionInternal

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 800 · prototype

```
FConfigSection * FConfigFile::FindOrAddSectionInternal(const FString & SectionName)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198751)

<a id="sym-1224694"></a>

## FConfigFile::FindInternal

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 802 · function

```
FConfigSection * FConfigFile::FindInternal(const FString & SectionName)
```

AST · строки 802–806

```
804 Объявляет — UE::TReadScopeLock ScopeLock(ConfigFileMapLock);
805 Возвращает FConfigFileMap::Find(SectionName)
```

<a id="sym-1224695"></a>

## FConfigFile::Dump

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 813 · prototype

```
void FConfigFile::Dump(FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198788)

<a id="sym-1224696"></a>

## FConfigFile::GetString

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 815 · function

```
bool FConfigFile::GetString(const TCHAR * Section,const TCHAR * Key,FString & Value) const
```

AST · строки 815–822

```
817 Если (const FConfigSection* ConfigSection = FindSection(Section))
819   Возвращает ConfigSection->GetString(Key, Value)
821 Возвращает false
```

<a id="sym-1224697"></a>

## FConfigFile::GetText

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 824 · function

```
bool FConfigFile::GetText(const TCHAR * Section,const TCHAR * Key,FText & Value) const
```

AST · строки 824–831

```
826 Если (const FConfigSection* ConfigSection = FindSection(Section))
828   Возвращает ConfigSection->GetText(Section, Key, Value)
830 Возвращает false
```

<a id="sym-1224698"></a>

## FConfigFile::GetInt

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 833 · function

```
bool FConfigFile::GetInt(const TCHAR * Section,const TCHAR * Key,int32 & Value) const
```

AST · строки 833–840

```
835 Если (const FConfigSection* ConfigSection = FindSection(Section))
837   Возвращает ConfigSection->GetInt(Key, Value)
839 Возвращает false
```

<a id="sym-1224699"></a>

## FConfigFile::GetUInt

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 842 · function

```
bool FConfigFile::GetUInt(const TCHAR * Section,const TCHAR * Key,uint32 & Value) const
```

AST · строки 842–849

```
844 Если (const FConfigSection* ConfigSection = FindSection(Section))
846   Возвращает ConfigSection->GetUInt(Key, Value)
848 Возвращает false
```

<a id="sym-1224700"></a>

## FConfigFile::GetFloat

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 851 · function

```
bool FConfigFile::GetFloat(const TCHAR * Section,const TCHAR * Key,float & Value) const
```

AST · строки 851–858

```
853 Если (const FConfigSection* ConfigSection = FindSection(Section))
855   Возвращает ConfigSection->GetFloat(Key, Value)
857 Возвращает false
```

<a id="sym-1224701"></a>

## FConfigFile::GetDouble

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 860 · function

```
bool FConfigFile::GetDouble(const TCHAR * Section,const TCHAR * Key,double & Value) const
```

AST · строки 860–867

```
862 Если (const FConfigSection* ConfigSection = FindSection(Section))
864   Возвращает ConfigSection->GetDouble(Key, Value)
866 Возвращает false
```

<a id="sym-1224702"></a>

## FConfigFile::GetInt64

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 869 · function

```
bool FConfigFile::GetInt64(const TCHAR * Section,const TCHAR * Key,int64 & Value) const
```

AST · строки 869–876

```
871 Если (const FConfigSection* ConfigSection = FindSection(Section))
873   Возвращает ConfigSection->GetInt64(Key, Value)
875 Возвращает false
```

<a id="sym-1224703"></a>

## FConfigFile::GetBool

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 878 · function

```
bool FConfigFile::GetBool(const TCHAR * Section,const TCHAR * Key,bool & Value) const
```

AST · строки 878–885

```
880 Если (const FConfigSection* ConfigSection = FindSection(Section))
882   Возвращает ConfigSection->GetBool(Key, Value)
884 Возвращает false
```

<a id="sym-1224704"></a>

## FConfigFile::GetArray

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 887 · prototype

```
int32 FConfigFile::GetArray(const TCHAR * Section,const TCHAR * Key,TArray<FString> & Value) const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198789)

<a id="sym-1224705"></a>

## FConfigFile::GetValue

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 890 · function

```
bool FConfigFile::GetValue(const TCHAR * Section,const TCHAR * Key,FString & Value) const
```

Возвращает результат GetString с аргументами Section, Key, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 890–893

```
892 Возвращает GetString(Section, Key, Value)
```

<a id="sym-1224706"></a>

## FConfigFile::GetValue

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 894 · function

```
bool FConfigFile::GetValue(const TCHAR * Section,const TCHAR * Key,FText & Value) const
```

Возвращает результат GetText с аргументами Section, Key, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 894–897

```
896 Возвращает GetText(Section, Key, Value)
```

<a id="sym-1224707"></a>

## FConfigFile::GetValue

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 898 · function

```
bool FConfigFile::GetValue(const TCHAR * Section,const TCHAR * Key,int32 & Value) const
```

Возвращает результат GetInt с аргументами Section, Key, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 898–901

```
900 Возвращает GetInt(Section, Key, Value)
```

<a id="sym-1224708"></a>

## FConfigFile::GetValue

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 902 · function

```
bool FConfigFile::GetValue(const TCHAR * Section,const TCHAR * Key,float & Value) const
```

Возвращает результат GetFloat с аргументами Section, Key, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 902–905

```
904 Возвращает GetFloat(Section, Key, Value)
```

<a id="sym-1224709"></a>

## FConfigFile::GetValue

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 906 · function

```
bool FConfigFile::GetValue(const TCHAR * Section,const TCHAR * Key,double & Value) const
```

Возвращает результат GetDouble с аргументами Section, Key, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 906–909

```
908 Возвращает GetDouble(Section, Key, Value)
```

<a id="sym-1224710"></a>

## FConfigFile::GetValue

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 910 · function

```
bool FConfigFile::GetValue(const TCHAR * Section,const TCHAR * Key,int64 & Value) const
```

Возвращает результат GetInt64 с аргументами Section, Key, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 910–913

```
912 Возвращает GetInt64(Section, Key, Value)
```

<a id="sym-1224711"></a>

## FConfigFile::GetValue

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 914 · function

```
bool FConfigFile::GetValue(const TCHAR * Section,const TCHAR * Key,bool & Value) const
```

Возвращает результат GetBool с аргументами Section, Key, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 914–917

```
916 Возвращает GetBool(Section, Key, Value)
```

<a id="sym-1224712"></a>

## FConfigFile::GetValue

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 918 · function

```
int32 FConfigFile::GetValue(const TCHAR * Section,const TCHAR * Key,TArray<FString> & Value) const
```

Возвращает результат GetArray с аргументами Section, Key, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 918–921

```
920 Возвращает GetArray(Section, Key, Value)
```

<a id="sym-1224713"></a>

## FConfigFile::DoesSectionExist

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 923 · prototype

```
bool FConfigFile::DoesSectionExist(const TCHAR * Section) const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198790)

<a id="sym-1224714"></a>

## FConfigFile::SetString

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 925 · prototype

```
void FConfigFile::SetString(const TCHAR * Section,const TCHAR * Key,const TCHAR * Value)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198791)

<a id="sym-1224715"></a>

## FConfigFile::SetText

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 926 · prototype

```
void FConfigFile::SetText(const TCHAR * Section,const TCHAR * Key,const FText & Value)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198792)

<a id="sym-1224716"></a>

## FConfigFile::SetFloat

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 927 · prototype

```
void FConfigFile::SetFloat(const TCHAR * Section,const TCHAR * Key,float Value)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198793)

<a id="sym-1224717"></a>

## FConfigFile::SetDouble

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 928 · prototype

```
void FConfigFile::SetDouble(const TCHAR * Section,const TCHAR * Key,double Value)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198794)

<a id="sym-1224718"></a>

## FConfigFile::SetBool

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 929 · prototype

```
void FConfigFile::SetBool(const TCHAR * Section,const TCHAR * Key,bool Value)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198795)

<a id="sym-1224719"></a>

## FConfigFile::SetInt64

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 930 · prototype

```
void FConfigFile::SetInt64(const TCHAR * Section,const TCHAR * Key,const int64 Value)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198796)

<a id="sym-1224720"></a>

## FConfigFile::SetArray

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 931 · prototype

```
void FConfigFile::SetArray(const TCHAR * Section,const TCHAR * Key,const TArray<FString> & Value)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198797)

<a id="sym-1224721"></a>

## FConfigFile::SetInSection

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 938 · prototype

```
bool FConfigFile::SetInSection(const TCHAR * SectionName,FName Key,const FString & Value)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198798)

Комментарий исходника

```
Sets the given key/value pair to the Section in the given File. This will replace any existing values (as if ResetKeyInSection had been called)
@return true if the section was modified
```

<a id="sym-1224722"></a>

## FConfigFile::AddToSection

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 945 · prototype

```
bool FConfigFile::AddToSection(const TCHAR * Section,FName Key,const FString & Value)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198799)

Комментарий исходника

```
Adds the given key/value pair to the Section. This will always add this pair to the section, even if the pair already exists.
This is equivalent to the . operator in .ini files
@return true if the section was modified
```

<a id="sym-1224723"></a>

## FConfigFile::AddUniqueToSection

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 952 · prototype

```
bool FConfigFile::AddUniqueToSection(const TCHAR * Section,FName Key,const FString & Value)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198800)

Комментарий исходника

```
Adds the given key/value pair to the Section, if the pair didn't already exist
This is equivalent to the + operator in .ini files
@return true if the section was modified
```

<a id="sym-1224724"></a>

## FConfigFile::RemoveKeyFromSection

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 959 · prototype

```
bool FConfigFile::RemoveKeyFromSection(const TCHAR * Section,FName Key)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198801)

Комментарий исходника

```
Removes every entry in the Section that has Key, no matter what the Value is
This is equivalent to the ! operator in .ini files
@return true if the section was modified
```

<a id="sym-1224725"></a>

## FConfigFile::RemoveFromSection

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 966 · prototype

```
bool FConfigFile::RemoveFromSection(const TCHAR * Section,FName Key,const FString & Value)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198802)

Комментарий исходника

```
Removes every  entry in the Section that has the Key/Value pair
This is equivalent to the - operator in .ini files (although it will remove all instances of the pair, not just a single one)
@return true if the section was modified
```

<a id="sym-1224726"></a>

## FConfigFile::ResetKeyInSection

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 975 · prototype

```
bool FConfigFile::ResetKeyInSection(const TCHAR * Section,FName Key)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198803)

Комментарий исходника

```
Similar to RemvoeKeyFromSection, but if this File's changes are being tracked, then we remove all changes to the
the key that have been tracked. This would be used to remove enries in a layer so that the values from previous layers
are used, unmodified. "Reset To Defaults"
This is equivalent to deleting the keys from a .ini file
@return true if the section was modified
```

<a id="sym-1224727"></a>

## FConfigFile::ProcessInputFileContents

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 983 · prototype

```
void FConfigFile::ProcessInputFileContents(FStringView Contents,const FString & FileHint)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198771)

Комментарий исходника

```
Process the contents of an .ini file that has been read into an FString

@param Filename Name of the .ini file the contents came from
@param Contents Contents of the .ini file
```

<a id="sym-1224728"></a>

## FConfigFile::AddMissingProperties

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 986 · prototype

```
void FConfigFile::AddMissingProperties(const FConfigFile & InSourceFile)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198787)

Комментарий исходника

```
Adds any properties that exist in InSourceFile that this config file is missing
```

<a id="sym-1224729"></a>

## FConfigFile::UpdateSections

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1000 · prototype

```
void FConfigFile::UpdateSections(const TCHAR * DiskFilename,const TCHAR * IniRootName=nullptr,const TCHAR * OverridePlatform=nullptr)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198974)

Комментарий исходника

```
Saves only the sections in this FConfigFile into the given file. All other sections in the file are left alone. The sections in this
file are completely replaced. If IniRootName is specified, the current section settings are diffed against the file in the hierarchy up
to right before this file (so, if you are saving DefaultEngine.ini, and IniRootName is "Engine", then Base.ini and BaseEngine.ini
will be loaded, and only differences against that will be saved into DefaultEngine.ini)

======================================
@todo: This currently doesn't work with array properties!! It will output the entire array, and without + notation!!
======================================

@param IniRootName the name (like "Engine") to use to load a .ini hierarchy to diff against
```

<a id="sym-1224730"></a>

## FConfigFile::UpdateSinglePropertyInSection

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1005 · prototype

```
bool FConfigFile::UpdateSinglePropertyInSection(const TCHAR * DiskFilename,const TCHAR * PropertyName,const TCHAR * SectionName)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198976)

Комментарий исходника

```
Update a single property in the config file, for the section that is specified.
```

<a id="sym-1224731"></a>

## FConfigFile::ProcessSourceAndCheckAgainstBackup

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1013 · prototype

```
void FConfigFile::ProcessSourceAndCheckAgainstBackup()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198805)

Комментарий исходника

```
Check the source hierarchy which was loaded without any user changes from the Config/Saved dir.
If anything in the default/base options have changed, we need to ensure that these propagate through
to the final config so they are not potentially ignored
```

<a id="sym-1224732"></a>

## FConfigFile::ShouldExportQuotedString

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1016 · prototype

```
bool FConfigFile::ShouldExportQuotedString(const FString & PropertyValue)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198773)

Комментарий исходника

```
Checks if the PropertyValue should be exported in quotes when writing the ini to disk.
```

<a id="sym-1224733"></a>

## FConfigFile::GenerateExportedPropertyLine

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1019 · prototype

```
FString FConfigFile::GenerateExportedPropertyLine(const FString & PropertyName,const FString & PropertyValue)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198774)

Комментарий исходника

```
Generate a correctly escaped line to add to the config file for the given property
```

<a id="sym-1224734"></a>

## FConfigFile::AppendExportedPropertyLine

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1022 · prototype

```
void FConfigFile::AppendExportedPropertyLine(FString & Out,const FString & PropertyName,const FString & PropertyValue)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198775)

Комментарий исходника

```
Append a correctly escaped line to add to the config file for the given property
```

<a id="sym-1224735"></a>

## FConfigFile::OverrideFromCommandline

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1025 · prototype

```
void FConfigFile::OverrideFromCommandline(FConfigFile * File,const FString & Filename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198777)

Комментарий исходника

```
Checks the command line for any overridden config settings
```

<a id="sym-1224736"></a>

## FConfigFile::OverrideFromCommandline

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1026 · prototype

```
void FConfigFile::OverrideFromCommandline(FConfigCommandStream * File,const FString & Filename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198776)

<a id="sym-1224737"></a>

## FConfigFile::OverrideFileFromCommandline

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1029 · prototype

```
bool FConfigFile::OverrideFileFromCommandline(FString & Filename)
```

Комментарий исходника

```
Checks the command line for any overridden config file settings
```

<a id="sym-1224738"></a>

## FConfigFile::AddDynamicLayerToHierarchy

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1033 · prototype

```
void FConfigFile::AddDynamicLayerToHierarchy(const FString & Filename)
```

Комментарий исходника

```
UE_DEPRECATED(5.4, "Use FConfigCacheIni::FindBranch (recommended) or FConfigFile.Branch (quick fix) to call AddDynamicLayerToHierarchy (or the other functions to add plugins to configs) ")
```

<a id="sym-1224739"></a>

## FConfigFile::SuppressReporting

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1038 · prototype

```
void FConfigFile::SuppressReporting()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198747)

<a id="sym-1224740"></a>

## FConfigFile::GetFileAccess

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1039 · prototype

```
UE::ConfigAccessTracking::FFile * FConfigFile::GetFileAccess() const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198748)

<a id="sym-1224741"></a>

## FConfigFile::SaveSourceToBackupFile

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1046 · prototype

```
void FConfigFile::SaveSourceToBackupFile()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198804)

Комментарий исходника

```
Save the source hierarchy which was loaded out to a backup file so we can check future changes in the base/default configs
```

<a id="sym-1224742"></a>

## FConfigFile::ProcessPropertyAndWriteForDefaults

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1058 · prototype

```
void FConfigFile::ProcessPropertyAndWriteForDefaults(int32 IniCombineThreshold,const TArray<const FConfigValue * > & InCompletePropertyToProcess,FString & OutText,const FString & SectionName,const FString & PropertyName)
```

Комментарий исходника

```
Process the property for Writing to a default file. We will need to check for array operations, as default ini's rely on this
being correct to function properly

@param IniCombineThreshold - Cutoff level for combining ini (to prevent applying changes from the same ini that we're writing)
@param InCompletePropertyToProcess - The complete property which we need to process for saving.
@param OutText - The stream we are processing the array to
@param SectionName - The section name the array property is being written to
@param PropertyName - The property name of the array
```

<a id="sym-1224743"></a>

## FConfigFile::AddStaticLayersToHierarchy

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1067 · prototype

```
void FConfigFile::AddStaticLayersToHierarchy(const TCHAR * InBaseIniName,const TCHAR * InPlatformName,const TCHAR * EngineConfigDir,const TCHAR * SourceConfigDir)
```

Комментарий исходника

```
Creates a chain of ini filenames to load and combine.

@param InBaseIniName Ini name.
@param InPlatformName Platform name, nullptr means to use the current platform
@param OutHierarchy An array which is to receive the generated hierarchy of ini filenames.
```

<a id="sym-1224744"></a>

## FConfigFile::AddStaticLayersToHierarchy

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1068 · prototype

```
void FConfigFile::AddStaticLayersToHierarchy(FConfigContext & Context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1224745"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1080 · prototype

```
DECLARE_DELEGATE_TwoParams(FKeyValueSink,const TCHAR *,const TCHAR *)
```

Явное объявление · строки 1080–1080

```
Объявляет одноадресный делегат. Аргументы объявления — (FKeyValueSink,const TCHAR *,const TCHAR *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1224746"></a>

## FConfigBranch::FConfigBranch

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1126 · prototype

```
FConfigBranch::FConfigBranch()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198812)

Комментарий исходника

```
Standard branch that will be used by, say, GConfig to hold the inis for Engine, Game, etc
```

<a id="sym-1224747"></a>

## FConfigBranch::FConfigBranch

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1129 · prototype

```
FConfigBranch::FConfigBranch(const FConfigFile & ExistingFile)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198813)

Комментарий исходника

```
A "dummy" branch used to manage a single external FConfigFile
```

<a id="sym-1224748"></a>

## FConfigBranch::AddDynamicLayerToHierarchy

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1178 · prototype

```
bool FConfigBranch::AddDynamicLayerToHierarchy(const FString & Filename,FConfigModificationTracker * ModificationTracker=nullptr,const TSet<FString> * GlobalConfigFileCache=nullptr,const TSet<FString> * PluginConfigFileCache=nullptr)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198817)

Комментарий исходника

```
Appends a new INI file to the SourceIniHierarchy and combines it with the current contents
Additonally, returns the FConfigFIle object that contains just the loaded sections
Can return the modified sections if the callers wants to reloadconfig on classes
```

<a id="sym-1224749"></a>

## FConfigBranch::AddDynamicLayersToHierarchy

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1179 · prototype

```
bool FConfigBranch::AddDynamicLayersToHierarchy(const TArray<FDynamicLayerInfo> & Layers,FConfigModificationTracker * ModificationTracker=nullptr,const TSet<FString> * GlobalConfigFileCache=nullptr,const TSet<FString> * PluginConfigFileCache=nullptr,bool bForceFullDynamicLayerUpdate=false)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198818)

<a id="sym-1224750"></a>

## FConfigBranch::AddDynamicLayerStringToHierarchy

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1182 · prototype

```
bool FConfigBranch::AddDynamicLayerStringToHierarchy(const FString & Filename,const FString & Contents,FName Tag=NAME_None,DynamicLayerPriority Priority=DynamicLayerPriority::Unknown,FConfigModificationTracker * ModificationTracker=nullptr)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198819)

Комментарий исходника

```
Add a preloaded string as a dynamic layer (useful for hotfixing)
```

<a id="sym-1224751"></a>

## FConfigBranch::RemoveDynamicLayerFromHierarchy

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1187 · prototype

```
bool FConfigBranch::RemoveDynamicLayerFromHierarchy(const FString & Filename,FConfigModificationTracker * ModificationTracker=nullptr)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198820)

Комментарий исходника

```
Removes a dyanmic file from the hierarchy and recalculates the branch's IniMemoryFile
Can return the modified sections if the callers wants to reloadconfig on classes
```

<a id="sym-1224752"></a>

## FConfigBranch::RemoveDynamicLayersFromHierarchy

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1188 · prototype

```
bool FConfigBranch::RemoveDynamicLayersFromHierarchy(const TArray<FString> & Filenames,FConfigModificationTracker * ModificationTracker=nullptr)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198821)

<a id="sym-1224753"></a>

## FConfigBranch::SafeUnload

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1194 · prototype

```
void FConfigBranch::SafeUnload()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198823)

Комментарий исходника

```
Frees up the static layer memory, which can be useful if a branch is loaded from, cached, and never used again. However,
if something does try to access it, it will reload in-place (can hitch your game, so be aware)
```

<a id="sym-1224754"></a>

## FConfigBranch::SafeReload

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1195 · prototype

```
void FConfigBranch::SafeReload()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198824)

<a id="sym-1224755"></a>

## FConfigBranch::UpdateInactiveTimer

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1200 · prototype

```
void FConfigBranch::UpdateInactiveTimer()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198825)

Комментарий исходника

```
Updates the inactive timer to the current time
```

<a id="sym-1224756"></a>

## FConfigBranch::ReapplyLayers

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1205 · prototype

```
void FConfigBranch::ReapplyLayers()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198826)

Комментарий исходника

```
Recalculate the usable values from all static and dynamic layers. Useful if you update a layer and need to see results in 
the InMemoryFile (ie what GConfig->GetXXX returns)
```

<a id="sym-1224757"></a>

## FConfigBranch::MergeStaticLayersUpTo

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1212 · prototype

```
bool FConfigBranch::MergeStaticLayersUpTo(const FString & LayerNameSubstring,FConfigFile & OutFile) const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198827)

Комментарий исходника

```
Apply all static layers up, but not including, the given layer name substring (so passing "DefaultEngine" will give all values before the DefaultEngine layer)
This only works if static layers are being tracked (generally in the editor and not client builds - see EBranchReplayMethod::FullReplay)
@return true if the layer was found, or false if the layer name was not found (which means all static layers will be combined and returned)
```

<a id="sym-1224758"></a>

## FConfigBranch::MergeStaticLayersUpToAndIncluding

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1217 · prototype

```
bool FConfigBranch::MergeStaticLayersUpToAndIncluding(const FString & LayerNameSubstring,FConfigFile & OutFile) const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198828)

Комментарий исходника

```
Same as MergeStaticLayersUpTo, but includes the passed in layer
```

<a id="sym-1224759"></a>

## FConfigBranch::GetStaticLayer

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1222 · prototype

```
const FConfigCommandStream * FConfigBranch::GetStaticLayer(const FString & LayerSubstring) const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198829)

Комментарий исходника

```
Find the static layer that first matches the substring (or full) name of the layer filename
```

<a id="sym-1224760"></a>

## FConfigBranch::RemoveSection

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1230 · prototype

```
bool FConfigBranch::RemoveSection(const TCHAR * Section)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198830)

Комментарий исходника

```
Removes the section completely from all layers of this branch 
This is destructive! It will not reload on demand (like SafeUnload does). Use this only when you know you will _never_ need
the values in the section again!
@return true if anything was removed
```

<a id="sym-1224761"></a>

## FConfigBranch::Delete

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1236 · prototype

```
bool FConfigBranch::Delete()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198831)

Комментарий исходника

```
Deletes the final saved branch file, such as "Saved/Config/Windows/Engine.ini".
@return Whether the file was successfully deleted.
```

<a id="sym-1224762"></a>

## FConfigBranch::Flush

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1238 · prototype

```
void FConfigBranch::Flush()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198835)

<a id="sym-1224763"></a>

## FConfigBranch::Shrink

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1240 · prototype

```
void FConfigBranch::Shrink()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198832)

<a id="sym-1224764"></a>

## FConfigBranch::Dump

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1242 · prototype

```
void FConfigBranch::Dump(FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198836)

<a id="sym-1224765"></a>

## FConfigBranch::RunOnEachFile

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1248 · prototype

```
void FConfigBranch::RunOnEachFile(TFunction<void (FConfigFile & File,const FString & Name)> Func)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198815)

Комментарий исходника

```
Run a function on every file in the branch
```

<a id="sym-1224766"></a>

## FConfigBranch::RunOnEachCommandStream

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1249 · prototype

```
void FConfigBranch::RunOnEachCommandStream(TFunction<void (FConfigCommandStream & File,const FString & Name)> Func)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198816)

<a id="sym-1224767"></a>

## FConfigBranch::InitFiles

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1252 · prototype

```
void FConfigBranch::InitFiles()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198814)

<a id="sym-1224768"></a>

## FConfigBranch::RemoveTagsFromHierarchy

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1254 · prototype

```
void FConfigBranch::RemoveTagsFromHierarchy(const TArray<FName> & Tags,FConfigModificationTracker * ModificationTracker)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198822)

<a id="sym-1224769"></a>

## FConfigBranch::TSAN_ATOMIC

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1259 · prototype

```
FConfigBranch::TSAN_ATOMIC(double)
```

[Одноимённые определения макроса](macros.md#macro-1881)

Комментарий исходника

```
when we last Found the branch to pull data from it, this is used to unload after it's been unused for some time
```

<a id="sym-1224770"></a>

## FConfigCacheIni::FConfigCacheIni

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1268 · prototype

```
FConfigCacheIni::FConfigCacheIni(EConfigCacheType Type,FName PlatformName=NAME_None,bool bInGloballyRegistered=false)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198839)

Комментарий исходника

```
Basic functions.
```

<a id="sym-1224771"></a>

## FConfigCacheIni::FConfigCacheIni

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1271 · prototype

```
FConfigCacheIni::FConfigCacheIni()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198840)

Комментарий исходника

```
DO NOT USE. This constructor is for internal usage only for hot-reload purposes.
```

<a id="sym-1224772"></a>

## FConfigCacheIni::~FConfigCacheIni

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1273 · prototype

```
FConfigCacheIni::~FConfigCacheIni()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198841)

<a id="sym-1224773"></a>

## FConfigCacheIni::DisableFileOperations

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1278 · prototype

```
void FConfigCacheIni::DisableFileOperations()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198856)

Комментарий исходника

```
Disables any file IO by the config cache system
```

<a id="sym-1224774"></a>

## FConfigCacheIni::EnableFileOperations

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1283 · prototype

```
void FConfigCacheIni::EnableFileOperations()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198857)

Комментарий исходника

```
Re-enables file IO by the config cache system
```

<a id="sym-1224775"></a>

## FConfigCacheIni::AreFileOperationsDisabled

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1288 · prototype

```
bool FConfigCacheIni::AreFileOperationsDisabled()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198858)

Комментарий исходника

```
Returns whether or not file operations are disabled
```

<a id="sym-1224776"></a>

## FConfigCacheIni::IsReadyForUse

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1293 · function

```
bool FConfigCacheIni::IsReadyForUse()
```

AST · строки 1293–1296

```
1295 Возвращает bIsReadyForUse
```

<a id="sym-1224777"></a>

## FConfigCacheIni::IsGloballyRegistered

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1299 · function

```
bool FConfigCacheIni::IsGloballyRegistered() const
```

AST · строки 1299–1302

```
1301 Возвращает bGloballyRegistered
```

<a id="sym-1224778"></a>

## FConfigCacheIni::Tick

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1307 · prototype

```
void FConfigCacheIni::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198843)

Комментарий исходника

```
Allow for periodic cleanup or other tasks
```

<a id="sym-1224779"></a>

## FConfigCacheIni::Parse1ToNSectionOfStrings

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1327 · prototype

```
void FConfigCacheIni::Parse1ToNSectionOfStrings(const TCHAR * Section,const TCHAR * KeyOne,const TCHAR * KeyN,TMap<FString,TArray<FString>> & OutMap,const FString & Filename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198860)

Комментарий исходника

```
Prases apart an ini section that contains a list of 1-to-N mappings of strings in the following format
 [PerMapPackages]
 MapName=Map1
 Package=PackageA
 Package=PackageB
 MapName=Map2
 Package=PackageC
 Package=PackageD

@param Section Name of section to look in
@param KeyOne Key to use for the 1 in the 1-to-N (MapName in the above example)
@param KeyN Key to use for the N in the 1-to-N (Package in the above example)
@param OutMap Map containing parsed results
@param Filename Filename to use to find the section

NOTE: The function naming is weird because you can't apparently have an overridden function differnt only by template type params
```

<a id="sym-1224780"></a>

## FConfigCacheIni::Parse1ToNSectionOfNames

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1347 · prototype

```
void FConfigCacheIni::Parse1ToNSectionOfNames(const TCHAR * Section,const TCHAR * KeyOne,const TCHAR * KeyN,TMap<FName,TArray<FName>> & OutMap,const FString & Filename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198859)

Комментарий исходника

```
Parses apart an ini section that contains a list of 1-to-N mappings of names in the following format
 [PerMapPackages]
 MapName=Map1
 Package=PackageA
 Package=PackageB
 MapName=Map2
 Package=PackageC
 Package=PackageD

@param Section Name of section to look in
@param KeyOne Key to use for the 1 in the 1-to-N (MapName in the above example)
@param KeyN Key to use for the N in the 1-to-N (Package in the above example)
@param OutMap Map containing parsed results
@param Filename Filename to use to find the section

NOTE: The function naming is weird because you can't apparently have an overridden function differnt only by template type params
```

<a id="sym-1224781"></a>

## FConfigCacheIni::FindConfigFile

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1356 · prototype

```
FConfigFile * FConfigCacheIni::FindConfigFile(const FString & Filename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198849)

Комментарий исходника

```
Finds the in-memory config file for a config cache filename.

@param A known key like GEngineIni, or the return value of GetConfigFilename

@return The existing config file or null if it does not exist in memory
```

<a id="sym-1224782"></a>

## FConfigCacheIni::Find

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1365 · prototype

```
FConfigFile * FConfigCacheIni::Find(const FString & InFilename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198850)

Комментарий исходника

```
Finds, loads, or creates the in-memory config file for a config cache filename.

@param A known key like GEngineIni, or the return value of GetConfigFilename

@return A new or existing config file
```

<a id="sym-1224783"></a>

## FConfigCacheIni::ContainsConfigFile

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1372 · prototype

```
bool FConfigCacheIni::ContainsConfigFile(const FConfigFile * ConfigFile) const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198853)

Комментарий исходника

```
Reports whether an FConfigFile* is pointing to a config file inside of this
Used for downstream functions to check whether a config file they were passed came from this ConfigCacheIni or from
a different source such as LoadLocalIniFile
```

<a id="sym-1224784"></a>

## FConfigCacheIni::FindConfigFileWithBaseName

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1375 · prototype

```
FConfigFile * FConfigCacheIni::FindConfigFileWithBaseName(FName BaseName)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198851)

Комментарий исходника

```
Finds Config file that matches the base name such as "Engine"
```

<a id="sym-1224785"></a>

## FConfigCacheIni::Add

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1377 · prototype

```
FConfigFile & FConfigCacheIni::Add(const FString & Filename,const FConfigFile & File)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198852)

<a id="sym-1224786"></a>

## FConfigCacheIni::FindBranch

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1380 · prototype

```
FConfigBranch * FConfigCacheIni::FindBranch(FName BaseIniName,const FString & Filename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198846)

Комментарий исходника

```
Finds an FConfigBranch, using base name or a filename (can pass in NAME_None or empty string as needed)
```

<a id="sym-1224787"></a>

## FConfigCacheIni::FindBranchWithNoReload

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1383 · prototype

```
FConfigBranch * FConfigCacheIni::FindBranchWithNoReload(FName BaseIniName,const FString & Filename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198844)

Комментарий исходника

```
Same as FindBranch, but this will not reload a formerly SafeUnload'd branch
```

<a id="sym-1224788"></a>

## FConfigCacheIni::FindBranchWithDynamicLayerTag

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1386 · prototype

```
FConfigBranch * FConfigCacheIni::FindBranchWithDynamicLayerTag(FName BaseIniName,FName Tag)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198845)

Комментарий исходника

```
Same as FindBranch, but only if the provided tag is found for one of its dynamic layers
```

<a id="sym-1224789"></a>

## FConfigCacheIni::AddNewBranch

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1389 · prototype

```
FConfigBranch & FConfigCacheIni::AddNewBranch(const FString & Filename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198847)

Комментарий исходника

```
Create a new branch for FIlename, and return it
```

<a id="sym-1224790"></a>

## FConfigCacheIni::Remove

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1391 · prototype

```
int32 FConfigCacheIni::Remove(const FString & Filename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198848)

<a id="sym-1224791"></a>

## FConfigCacheIni::GetFilenames

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1393 · prototype

```
TArray<FString> FConfigCacheIni::GetFilenames()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198854)

<a id="sym-1224792"></a>

## FConfigCacheIni::Flush

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1395 · prototype

```
bool FConfigCacheIni::Flush(bool bRemoveFromCache,const FString & Filename=TEXT (""))
```

[Разбор связанной реализации](symbols-1199.md#sym-1198855)

<a id="sym-1224793"></a>

## FConfigCacheIni::LoadFile

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1397 · prototype

```
void FConfigCacheIni::LoadFile(const FString & InFilename,const FConfigFile * Fallback=NULL,const TCHAR * PlatformString=NULL)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198861)

<a id="sym-1224794"></a>

## FConfigCacheIni::SetFile

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1398 · prototype

```
void FConfigCacheIni::SetFile(const FString & InFilename,const FConfigFile * NewConfigFile)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198862)

<a id="sym-1224795"></a>

## FConfigCacheIni::UnloadFile

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1399 · prototype

```
void FConfigCacheIni::UnloadFile(const FString & Filename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198863)

<a id="sym-1224796"></a>

## FConfigCacheIni::Detach

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1400 · prototype

```
void FConfigCacheIni::Detach(const FString & Filename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198864)

<a id="sym-1224797"></a>

## FConfigCacheIni::GetString

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1402 · prototype

```
bool FConfigCacheIni::GetString(const TCHAR * Section,const TCHAR * Key,FString & Value,const FString & Filename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198866)

<a id="sym-1224798"></a>

## FConfigCacheIni::GetText

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1403 · prototype

```
bool FConfigCacheIni::GetText(const TCHAR * Section,const TCHAR * Key,FText & Value,const FString & Filename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198867)

<a id="sym-1224799"></a>

## FConfigCacheIni::GetSection

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1404 · prototype

```
bool FConfigCacheIni::GetSection(const TCHAR * Section,TArray<FString> & Result,const FString & Filename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198868)

<a id="sym-1224800"></a>

## FConfigCacheIni::DoesSectionExist

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1405 · prototype

```
bool FConfigCacheIni::DoesSectionExist(const TCHAR * Section,const FString & Filename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198870)

<a id="sym-1224801"></a>

## FConfigCacheIni::GetSection

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1407 · prototype

```
const FConfigSection * FConfigCacheIni::GetSection(const TCHAR * Section,const bool Force,const FString & Filename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198869)

<a id="sym-1224802"></a>

## FConfigCacheIni::SetString

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1408 · prototype

```
void FConfigCacheIni::SetString(const TCHAR * Section,const TCHAR * Key,const TCHAR * Value,const FString & Filename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198871)

<a id="sym-1224803"></a>

## FConfigCacheIni::SetText

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1409 · prototype

```
void FConfigCacheIni::SetText(const TCHAR * Section,const TCHAR * Key,const FText & Value,const FString & Filename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198872)

<a id="sym-1224804"></a>

## FConfigCacheIni::RemoveKey

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1410 · prototype

```
bool FConfigCacheIni::RemoveKey(const TCHAR * Section,const TCHAR * Key,const FString & Filename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198873)

<a id="sym-1224805"></a>

## FConfigCacheIni::EmptySection

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1411 · prototype

```
bool FConfigCacheIni::EmptySection(const TCHAR * Section,const FString & Filename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198876)

<a id="sym-1224806"></a>

## FConfigCacheIni::EmptySectionsMatchingString

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1412 · prototype

```
bool FConfigCacheIni::EmptySectionsMatchingString(const TCHAR * SectionString,const FString & Filename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198877)

<a id="sym-1224807"></a>

## FConfigCacheIni::GetConfigFilename

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1422 · prototype

```
FString FConfigCacheIni::GetConfigFilename(const TCHAR * BaseIniName)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198878)

Комментарий исходника

```
For a base ini name, gets the config cache filename key that is used by other functions like Find.
This will be the base name for known configs like Engine and the destination filename for others.

@param IniBaseName Base name of the .ini (Engine, Game, CustomSystem)

@return Filename key used by other cache functions
```

<a id="sym-1224808"></a>

## FConfigCacheIni::GetConfigFilenames

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1429 · prototype

```
void FConfigCacheIni::GetConfigFilenames(TArray<FString> & ConfigFilenames)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198879)

Комментарий исходника

```
Retrieve a list of all of the config files stored in the cache

@param ConfigFilenames Out array to receive the list of filenames
```

<a id="sym-1224809"></a>

## FConfigCacheIni::GetSectionNames

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1439 · prototype

```
bool FConfigCacheIni::GetSectionNames(const FString & Filename,TArray<FString> & out_SectionNames)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198880)

Комментарий исходника

```
Retrieve the names for all sections contained in the file specified by Filename

@param	Filename			the file to retrieve section names from
@param	out_SectionNames	will receive the list of section names

@return	true if the file specified was successfully found;
```

<a id="sym-1224810"></a>

## FConfigCacheIni::GetPerObjectConfigSections

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1451 · prototype

```
bool FConfigCacheIni::GetPerObjectConfigSections(const FString & Filename,const FString & SearchClass,TArray<FString> & out_SectionNames,int32 MaxResults=1024)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198881)

Комментарий исходника

```
Retrieve the names of sections which contain data for the specified PerObjectConfig class.

@param	Filename			the file to retrieve section names from
@param	SearchClass			the name of the PerObjectConfig class to retrieve sections for.
@param	out_SectionNames	will receive the list of section names that correspond to PerObjectConfig sections of the specified class
@param	MaxResults			the maximum number of section names to retrieve

@return	true if the file specified was found and it contained at least 1 section for the specified class
```

<a id="sym-1224811"></a>

## FConfigCacheIni::Exit

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1453 · prototype

```
void FConfigCacheIni::Exit()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198882)

<a id="sym-1224812"></a>

## FConfigCacheIni::Dump

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1461 · prototype

```
void FConfigCacheIni::Dump(FOutputDevice & Ar,const TCHAR * IniName=NULL)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198884)

Комментарий исходника

```
Prints out the entire config set, or just a single file if an ini is specified

@param Ar the device to write to
@param IniName An optional ini name to restrict the writing to (Engine or WrangleContent) - meant to be used with "final" .ini files (not Default*)
```

<a id="sym-1224813"></a>

## FConfigCacheIni::ShowMemoryUsage

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1468 · prototype

```
void FConfigCacheIni::ShowMemoryUsage(FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198945)

Комментарий исходника

```
Dumps memory stats for each file in the config cache to the specified archive.

@param	Ar	the output device to dump the results to
```

<a id="sym-1224814"></a>

## FConfigCacheIni::GetMaxMemoryUsage

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1475 · prototype

```
SIZE_T FConfigCacheIni::GetMaxMemoryUsage()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198946)

Комментарий исходника

```
USed to get the max memory usage for the FConfigCacheIni

@return the amount of memory in byes
```

<a id="sym-1224815"></a>

## FConfigCacheIni::ForEachEntry

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1481 · prototype

```
bool FConfigCacheIni::ForEachEntry(const FKeyValueSink & Visitor,const TCHAR * Section,const FString & Filename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198947)

Комментарий исходника

```
allows to iterate through all key value pairs
@return false:error e.g. Section or Filename not found
```

<a id="sym-1224816"></a>

## FConfigCacheIni::GetStr

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1484 · prototype

```
FString FConfigCacheIni::GetStr(const TCHAR * Section,const TCHAR * Key,const FString & Filename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198885)

Комментарий исходника

```
Derived functions.
```

<a id="sym-1224817"></a>

## FConfigCacheIni::GetInt

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1490 · prototype

```
bool FConfigCacheIni::GetInt(const TCHAR * Section,const TCHAR * Key,int32 & Value,const FString & Filename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198886)

<a id="sym-1224818"></a>

## FConfigCacheIni::GetInt64

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1497 · prototype

```
bool FConfigCacheIni::GetInt64(const TCHAR * Section,const TCHAR * Key,int64 & Value,const FString & Filename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198887)

<a id="sym-1224819"></a>

## FConfigCacheIni::GetFloat

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1504 · prototype

```
bool FConfigCacheIni::GetFloat(const TCHAR * Section,const TCHAR * Key,float & Value,const FString & Filename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198888)

<a id="sym-1224820"></a>

## FConfigCacheIni::GetDouble

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1511 · prototype

```
bool FConfigCacheIni::GetDouble(const TCHAR * Section,const TCHAR * Key,double & Value,const FString & Filename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198889)

<a id="sym-1224821"></a>

## FConfigCacheIni::GetBool

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1518 · prototype

```
bool FConfigCacheIni::GetBool(const TCHAR * Section,const TCHAR * Key,bool & Value,const FString & Filename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198890)

<a id="sym-1224822"></a>

## FConfigCacheIni::GetArray

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1525 · prototype

```
int32 FConfigCacheIni::GetArray(const TCHAR * Section,const TCHAR * Key,TArray<FString> & out_Arr,const FString & Filename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198891)

<a id="sym-1224823"></a>

## FConfigCacheIni::GetSingleLineArray

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1538 · prototype

```
int32 FConfigCacheIni::GetSingleLineArray(const TCHAR * Section,const TCHAR * Key,TArray<FString> & out_Arr,const FString & Filename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198892)

Комментарий исходника

```
Loads a "delimited" list of strings
@param Section - Section of the ini file to load from
@param Key - The key in the section of the ini file to load
@param out_Arr - Array to load into
@param Filename - Ini file to load from
```

<a id="sym-1224824"></a>

## FConfigCacheIni::GetColor

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1545 · prototype

```
bool FConfigCacheIni::GetColor(const TCHAR * Section,const TCHAR * Key,FColor & Value,const FString & Filename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198893)

<a id="sym-1224825"></a>

## FConfigCacheIni::GetVector2D

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1552 · prototype

```
bool FConfigCacheIni::GetVector2D(const TCHAR * Section,const TCHAR * Key,FVector2D & Value,const FString & Filename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198894)

<a id="sym-1224826"></a>

## FConfigCacheIni::GetVector

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1557 · prototype

```
bool FConfigCacheIni::GetVector(const TCHAR * Section,const TCHAR * Key,FVector & Value,const FString & Filename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198895)

<a id="sym-1224827"></a>

## FConfigCacheIni::GetVector4

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1564 · prototype

```
bool FConfigCacheIni::GetVector4(const TCHAR * Section,const TCHAR * Key,FVector4 & Value,const FString & Filename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198896)

<a id="sym-1224828"></a>

## FConfigCacheIni::GetRotator

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1571 · prototype

```
bool FConfigCacheIni::GetRotator(const TCHAR * Section,const TCHAR * Key,FRotator & Value,const FString & Filename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198897)

<a id="sym-1224829"></a>

## FConfigCacheIni::GetValue

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1580 · function

```
bool FConfigCacheIni::GetValue(const TCHAR * Section,const TCHAR * Key,FString & Value,const FString & Filename)
```

Возвращает результат GetString с аргументами Section, Key, Value, Filename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1580–1583

```
1582 Возвращает GetString(Section, Key, Value, Filename)
```

<a id="sym-1224830"></a>

## FConfigCacheIni::GetValue

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1584 · function

```
bool FConfigCacheIni::GetValue(const TCHAR * Section,const TCHAR * Key,FText & Value,const FString & Filename)
```

Возвращает результат GetText с аргументами Section, Key, Value, Filename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1584–1587

```
1586 Возвращает GetText(Section, Key, Value, Filename)
```

<a id="sym-1224831"></a>

## FConfigCacheIni::GetValue

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1588 · function

```
bool FConfigCacheIni::GetValue(const TCHAR * Section,const TCHAR * Key,int32 & Value,const FString & Filename)
```

Возвращает результат GetInt с аргументами Section, Key, Value, Filename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1588–1591

```
1590 Возвращает GetInt(Section, Key, Value, Filename)
```

<a id="sym-1224832"></a>

## FConfigCacheIni::GetValue

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1592 · function

```
bool FConfigCacheIni::GetValue(const TCHAR * Section,const TCHAR * Key,float & Value,const FString & Filename)
```

Возвращает результат GetFloat с аргументами Section, Key, Value, Filename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1592–1595

```
1594 Возвращает GetFloat(Section, Key, Value, Filename)
```

<a id="sym-1224833"></a>

## FConfigCacheIni::GetValue

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1596 · function

```
bool FConfigCacheIni::GetValue(const TCHAR * Section,const TCHAR * Key,bool & Value,const FString & Filename)
```

Возвращает результат GetBool с аргументами Section, Key, Value, Filename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1596–1599

```
1598 Возвращает GetBool(Section, Key, Value, Filename)
```

<a id="sym-1224834"></a>

## FConfigCacheIni::GetValue

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1600 · function

```
int32 FConfigCacheIni::GetValue(const TCHAR * Section,const TCHAR * Key,TArray<FString> & Value,const FString & Filename)
```

Возвращает результат GetArray с аргументами Section, Key, Value, Filename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1600–1603

```
1602 Возвращает GetArray(Section, Key, Value, Filename)
```

<a id="sym-1224835"></a>

## FConfigCacheIni::GetIntOrDefault

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1609 · function

```
int32 FConfigCacheIni::GetIntOrDefault(const TCHAR * Section,const TCHAR * Key,const int32 DefaultValue,const FString & Filename)
```

AST · строки 1609–1614

```
1611 Объявляет — int32 Value = DefaultValue;
1612 Вызывает GetInt(Section,Key,Value,Filename)
1613 Возвращает Value
```

<a id="sym-1224836"></a>

## FConfigCacheIni::GetFloatOrDefault

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1615 · function

```
float FConfigCacheIni::GetFloatOrDefault(const TCHAR * Section,const TCHAR * Key,const float DefaultValue,const FString & Filename)
```

AST · строки 1615–1620

```
1617 Объявляет — float Value = DefaultValue;
1618 Вызывает GetFloat(Section,Key,Value,Filename)
1619 Возвращает Value
```

<a id="sym-1224837"></a>

## FConfigCacheIni::GetBoolOrDefault

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1621 · function

```
bool FConfigCacheIni::GetBoolOrDefault(const TCHAR * Section,const TCHAR * Key,const bool DefaultValue,const FString & Filename)
```

AST · строки 1621–1626

```
1623 Объявляет — bool Value = DefaultValue;
1624 Вызывает GetBool(Section,Key,Value,Filename)
1625 Возвращает Value
```

<a id="sym-1224838"></a>

## FConfigCacheIni::GetStringOrDefault

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1627 · function

```
FString FConfigCacheIni::GetStringOrDefault(const TCHAR * Section,const TCHAR * Key,const FString & DefaultValue,const FString & Filename)
```

AST · строки 1627–1638

```
1629 Объявляет — FString Value;
1630 Если ( GetString(Section,Key,Value,Filename) )
1632   Возвращает Value
1634 Иначе
1636   Возвращает DefaultValue
```

<a id="sym-1224839"></a>

## FConfigCacheIni::GetTextOrDefault

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1639 · function

```
FText FConfigCacheIni::GetTextOrDefault(const TCHAR * Section,const TCHAR * Key,const FText & DefaultValue,const FString & Filename)
```

AST · строки 1639–1650

```
1641 Объявляет — FText Value;
1642 Если ( GetText(Section,Key,Value,Filename) )
1644   Возвращает Value
1646 Иначе
1648   Возвращает DefaultValue
```

<a id="sym-1224840"></a>

## FConfigCacheIni::SetInt

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1652 · prototype

```
void FConfigCacheIni::SetInt(const TCHAR * Section,const TCHAR * Key,int32 Value,const FString & Filename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198898)

<a id="sym-1224841"></a>

## FConfigCacheIni::SetFloat

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1659 · prototype

```
void FConfigCacheIni::SetFloat(const TCHAR * Section,const TCHAR * Key,float Value,const FString & Filename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198899)

<a id="sym-1224842"></a>

## FConfigCacheIni::SetDouble

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1666 · prototype

```
void FConfigCacheIni::SetDouble(const TCHAR * Section,const TCHAR * Key,double Value,const FString & Filename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198900)

<a id="sym-1224843"></a>

## FConfigCacheIni::SetBool

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1673 · prototype

```
void FConfigCacheIni::SetBool(const TCHAR * Section,const TCHAR * Key,bool Value,const FString & Filename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198901)

<a id="sym-1224844"></a>

## FConfigCacheIni::SetArray

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1680 · prototype

```
void FConfigCacheIni::SetArray(const TCHAR * Section,const TCHAR * Key,const TArray<FString> & Value,const FString & Filename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198902)

<a id="sym-1224845"></a>

## FConfigCacheIni::SetSingleLineArray

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1693 · prototype

```
void FConfigCacheIni::SetSingleLineArray(const TCHAR * Section,const TCHAR * Key,const TArray<FString> & In_Arr,const FString & Filename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198903)

Комментарий исходника

```
Saves a "delimited" list of strings
@param Section - Section of the ini file to save to
@param Key - The key in the section of the ini file to save
@param out_Arr - Array to save from
@param Filename - Ini file to save to
```

<a id="sym-1224846"></a>

## FConfigCacheIni::SetColor

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1700 · prototype

```
void FConfigCacheIni::SetColor(const TCHAR * Section,const TCHAR * Key,FColor Value,const FString & Filename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198904)

<a id="sym-1224847"></a>

## FConfigCacheIni::SetVector2D

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1707 · prototype

```
void FConfigCacheIni::SetVector2D(const TCHAR * Section,const TCHAR * Key,FVector2D Value,const FString & Filename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198905)

<a id="sym-1224848"></a>

## FConfigCacheIni::SetVector

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1712 · prototype

```
void FConfigCacheIni::SetVector(const TCHAR * Section,const TCHAR * Key,FVector Value,const FString & Filename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198906)

<a id="sym-1224849"></a>

## FConfigCacheIni::SetVector4

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1719 · prototype

```
void FConfigCacheIni::SetVector4(const TCHAR * Section,const TCHAR * Key,const FVector4 & Value,const FString & Filename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198907)

<a id="sym-1224850"></a>

## FConfigCacheIni::SetRotator

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1726 · prototype

```
void FConfigCacheIni::SetRotator(const TCHAR * Section,const TCHAR * Key,FRotator Value,const FString & Filename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198908)

<a id="sym-1224851"></a>

## FConfigCacheIni::SetInSection

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1739 · prototype

```
bool FConfigCacheIni::SetInSection(const TCHAR * Section,FName Key,const FString & Value,const FString & Filename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198911)

Комментарий исходника

```
Sets the given key/value pair to the Section in the given File. This will replace any existing values (as if ResetKeyInSection had been called)
@return true if the section was modified
```

<a id="sym-1224852"></a>

## FConfigCacheIni::SetInSectionOfStaticLayer

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1740 · prototype

```
bool FConfigCacheIni::SetInSectionOfStaticLayer(const TCHAR * Section,FName Key,const FString & Value,const FString & BranchName,const FString & LayerSubstring,bool bWriteFile)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198912)

<a id="sym-1224853"></a>

## FConfigCacheIni::AddToSection

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1747 · prototype

```
bool FConfigCacheIni::AddToSection(const TCHAR * Section,FName Key,const FString & Value,const FString & Filename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198914)

Комментарий исходника

```
Adds the given key/value pair to the Section in the given File. This will always add this pair to the section, even if the pair already exists.
This is equivalent to the . operator in .ini files
@return true if the section was modified
```

<a id="sym-1224854"></a>

## FConfigCacheIni::AddToSectionOfStaticLayer

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1748 · prototype

```
bool FConfigCacheIni::AddToSectionOfStaticLayer(const TCHAR * Section,FName Key,const FString & Value,const FString & BranchName,const FString & LayerSubstring,bool bWriteFile)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198915)

<a id="sym-1224855"></a>

## FConfigCacheIni::AddUniqueToSection

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1755 · prototype

```
bool FConfigCacheIni::AddUniqueToSection(const TCHAR * Section,FName Key,const FString & Value,const FString & Filename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198917)

Комментарий исходника

```
Adds the given key/value pair to the Section in the given File, if the pair didn't already exist
This is equivalent to the + operator in .ini files
@return true if the section was modified
```

<a id="sym-1224856"></a>

## FConfigCacheIni::AddUniqueToSectionOfStaticLayer

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1756 · prototype

```
bool FConfigCacheIni::AddUniqueToSectionOfStaticLayer(const TCHAR * Section,FName Key,const FString & Value,const FString & BranchName,const FString & LayerSubstring,bool bWriteFile)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198918)

<a id="sym-1224857"></a>

## FConfigCacheIni::RemoveKeyFromSection

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1763 · prototype

```
bool FConfigCacheIni::RemoveKeyFromSection(const TCHAR * Section,FName Key,const FString & Filename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198920)

Комментарий исходника

```
Removes every entry in the Section in the given File that has Key, no matter what the Value is
This is equivalent to the ! operator in .ini files
@return true if the section was modified
```

<a id="sym-1224858"></a>

## FConfigCacheIni::RemoveKeyFromSectionOfStaticLayer

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1764 · prototype

```
bool FConfigCacheIni::RemoveKeyFromSectionOfStaticLayer(const TCHAR * Section,FName Key,const FString & BranchName,const FString & LayerSubstring,bool bWriteFile)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198921)

<a id="sym-1224859"></a>

## FConfigCacheIni::RemoveFromSection

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1771 · prototype

```
bool FConfigCacheIni::RemoveFromSection(const TCHAR * Section,FName Key,const FString & Value,const FString & Filename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198923)

Комментарий исходника

```
Removes every  entry in the Section in the given File that has the Key/Value pair
This is equivalent to the - operator in .ini files (although it will remove all instances of the pair, not just a single one)
@return true if the section was modified
```

<a id="sym-1224860"></a>

## FConfigCacheIni::RemoveFromSectionOfStaticLayer

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1772 · prototype

```
bool FConfigCacheIni::RemoveFromSectionOfStaticLayer(const TCHAR * Section,FName Key,const FString & Value,const FString & BranchName,const FString & LayerSubstring,bool bWriteFile)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198924)

<a id="sym-1224861"></a>

## FConfigCacheIni::ResetKeyInSection

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1781 · prototype

```
bool FConfigCacheIni::ResetKeyInSection(const TCHAR * Section,FName Key,const FString & Filename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198926)

Комментарий исходника

```
Similar to RemvoeKeyFromSection, but if this File's changes are being tracked, then we remove all changes to the
the key that have been tracked. This would be used to remove enries in a layer so that the values from previous layers
are used, unmodified. "Reset To Defaults"
This is equivalent to deleting the keys from a .ini file
@return true if the section was modified
```

<a id="sym-1224862"></a>

## FConfigCacheIni::ResetKeyInSectionOfStaticLayer

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1782 · prototype

```
bool FConfigCacheIni::ResetKeyInSectionOfStaticLayer(const TCHAR * Section,FName Key,const FString & BranchName,const FString & LayerSubstring,bool bWriteFile)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198927)

<a id="sym-1224863"></a>

## FConfigCacheIni::SetArrayInSectionOfStaticLayer

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1784 · prototype

```
bool FConfigCacheIni::SetArrayInSectionOfStaticLayer(const TCHAR * Section,FName Key,const TArray<FString> & Values,bool bClearArray,const FString & BranchName,const FString & LayerSubstring,bool bWriteFile)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198929)

<a id="sym-1224864"></a>

## FConfigCacheIni::SafeUnloadBranch

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1789 · prototype

```
bool FConfigCacheIni::SafeUnloadBranch(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198874)

Комментарий исходника

```
Clears out the memory of a branch, but can reload it on demand if needed
```

<a id="sym-1224865"></a>

## FConfigCacheIni::RemoveSectionFromBranch

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1797 · prototype

```
bool FConfigCacheIni::RemoveSectionFromBranch(const TCHAR * Section,const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198875)

Комментарий исходника

```
Removes the section completely from all layers of a branch. 
This is destructive! It will not reload on demand (like SafeUnloadBranch does). Use this only when you know you will _never_ need
the values in the section again!
@return true if anything was removed
```

<a id="sym-1224866"></a>

## FConfigCacheIni::InitializeConfigSystem

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1805 · prototype

```
void FConfigCacheIni::InitializeConfigSystem()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198964)

Комментарий исходника

```
Creates GConfig, loads the standard global ini files (Engine, Editor, etc),
fills out GEngineIni, etc. and marks GConfig as ready for use
```

<a id="sym-1224867"></a>

## FConfigCacheIni::GetCustomConfigString

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1812 · prototype

```
const FString & FConfigCacheIni::GetCustomConfigString()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198965)

Комментарий исходника

```
Returns the Custom Config string, which if set will load additional config files from Config/Custom/{CustomConfig}/DefaultX.ini to allow different types of builds.
It can be set from a game Target.cs file with CustomConfig = "Name".
Or in development, it can be overridden with a -CustomConfig=Name command line parameter.
```

<a id="sym-1224868"></a>

## FConfigCacheIni::GetDestIniFilename

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1823 · prototype

```
FString FConfigCacheIni::GetDestIniFilename(const TCHAR * BaseIniName,const TCHAR * PlatformName,const TCHAR * GeneratedConfigDir)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198948)

Комментарий исходника

```
Calculates the name of a dest (generated) .ini file for a given base (ie Engine, Game, etc)

@param IniBaseName Base name of the .ini (Engine, Game)
@param PlatformName Name of the platform to get the .ini path for (nullptr means to use the current platform)
@param GeneratedConfigDir The base folder that will contain the generated config files.

@return Standardized .ini filename
```

<a id="sym-1224869"></a>

## FConfigCacheIni::LoadGlobalIniFile

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1843 · prototype

```
bool FConfigCacheIni::LoadGlobalIniFile(FString & FinalIniFilename,const TCHAR * BaseIniName,const TCHAR * Platform=NULL,bool bForceReload=false,bool bRequireDefaultIni=false,bool bAllowGeneratedIniWhenCooked=true,bool bAllowRemoteConfig=true,const TCHAR * GeneratedConfigDir=* FPaths::GeneratedConfigDir (),FConfigCacheIni * ConfigSystem=GConfig)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198966)

Комментарий исходника

```
Loads and generates a destination ini file and adds it to GConfig:
  - Looking on commandline for override source/dest .ini filenames
  - Generating the name for the engine to refer to the ini
  - Loading a source .ini file hierarchy
  - Filling out an FConfigFile
  - Save the generated ini
  - Adds the FConfigFile to GConfig

@param FinalIniFilename The output name of the generated .ini file (in Game\Saved\Config)
@param BaseIniName The "base" ini name, with no extension (ie, Engine, Game, etc)
@param Platform The platform to load the .ini for (if NULL, uses current)
@param bForceReload If true, the destination .in will be regenerated from the source, otherwise this will only process if the dest isn't in GConfig
@param bRequireDefaultIni If true, the Default*.ini file is required to exist when generating the final ini file.
@param bAllowGeneratedIniWhenCooked If true, the engine will attempt to load the generated/user INI file when loading cooked games
@param GeneratedConfigDir The location where generated config files are made.
@return true if the final ini was created successfully.
```

<a id="sym-1224870"></a>

## FConfigCacheIni::LoadLocalIniFile

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1857 · prototype

```
bool FConfigCacheIni::LoadLocalIniFile(FConfigFile & ConfigFile,const TCHAR * IniName,bool bIsBaseIniName,const TCHAR * Platform=NULL,bool bForceReload=false)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198967)

Комментарий исходника

```
Load an ini file directly into an FConfigFile, and nothing is written to GConfig or disk. 
The passed in .ini name can be a "base" (Engine, Game) which will be modified by platform and/or commandline override,
or it can be a full ini filename (ie WrangleContent) loaded from the Source config directory

@param ConfigFile The output object to fill
@param IniName Either a Base ini name (Engine) or a full ini name (WrangleContent). NO PATH OR EXTENSION SHOULD BE USED!
@param bIsBaseIniName true if IniName is a Base name, which can be overridden on commandline, etc.
@param Platform The platform to use for Base ini names, NULL means to use the current platform
@param bForceReload force reload the ini file from disk this is required if you make changes to the ini file not using the config system as the hierarchy cache will not be updated in this case
@return true if the ini file was loaded successfully
```

<a id="sym-1224871"></a>

## FConfigCacheIni::LoadExternalIniFile

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1876 · prototype

```
bool FConfigCacheIni::LoadExternalIniFile(FConfigFile & ConfigFile,const TCHAR * IniName,const TCHAR * EngineConfigDir,const TCHAR * SourceConfigDir,bool bIsBaseIniName,const TCHAR * Platform=NULL,bool bForceReload=false,bool bWriteDestIni=false,bool bAllowGeneratedIniWhenCooked=true,const TCHAR * GeneratedConfigDir=* FPaths::GeneratedConfigDir ())
```

[Разбор связанной реализации](symbols-1199.md#sym-1198968)

Комментарий исходника

```
Load an ini file directly into an FConfigFile from the specified config folders, optionally writing to disk. 
The passed in .ini name can be a "base" (Engine, Game) which will be modified by platform and/or commandline override,
or it can be a full ini filename (ie WrangleContent) loaded from the Source config directory

@param ConfigFile The output object to fill
@param IniName Either a Base ini name (Engine) or a full ini name (WrangleContent). NO PATH OR EXTENSION SHOULD BE USED!
@param EngineConfigDir Engine config directory.
@param SourceConfigDir Game config directory.
@param bIsBaseIniName true if IniName is a Base name, which can be overridden on commandline, etc.
@param Platform The platform to use for Base ini names
@param bForceReload force reload the ini file from disk this is required if you make changes to the ini file not using the config system as the hierarchy cache will not be updated in this case
@param bWriteDestIni write out a destination ini file to the Saved folder, only valid if bIsBaseIniName is true
@param bAllowGeneratedIniWhenCooked If true, the engine will attempt to load the generated/user INI file when loading cooked games
@param GeneratedConfigDir The location where generated config files are made.
@return true if the ini file was loaded successfully
```

<a id="sym-1224872"></a>

## FConfigCacheIni::LoadConsoleVariablesFromINI

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1883 · prototype

```
void FConfigCacheIni::LoadConsoleVariablesFromINI()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198971)

Комментарий исходника

```
Needs to be called after GConfig is set and LoadCoalescedFile was called.
Loads the state of console variables.
Works even if the variable is registered after the ini file was loaded.
```

<a id="sym-1224873"></a>

## FConfigCacheIni::NormalizeConfigIniPath

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1913 · prototype

```
FString FConfigCacheIni::NormalizeConfigIniPath(const FString & NonNormalizedPath)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198972)

Комментарий исходника

```
Normalizes file paths to INI files.

If an INI file is accessed with multiple paths, then we can run into issues where we cache multiple versions
of the file. Specifically, any updates to the file may only be applied to one cached version, and could cause
changes to be lost.

E.G.

	// Standard path.
	C:\ProjectDir\Engine\Config\DefaultEngine.ini

	// Lowercase drive, and an extra slash between ProjectDir and Engine.
	c:\ProjectDir\\Engine\Confg\DefaultEngine.ini

	// Relative to a project binary.
	..\..\..\ConfigDefaultEngine.ini

	The paths above could all be used to reference the same ini file (namely, DefaultEngine.ini).
	However, they would end up generating unique entries in the GConfigCache.
	That means any modifications to *one* of the entries would not propagate to the others, and if
	any / all of the ini files are saved, they will stomp changes to the other entries.

	We can prevent these types of issues by enforcing normalized paths when accessing configs.

@param NonNormalizedPath	The path to the INI file we want to access.
@return A normalized version of the path (may be the same as the input).
```

<a id="sym-1224874"></a>

## FConfigCacheIni::FindOrLoadPlatformConfig

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1924 · prototype

```
FConfigFile * FConfigCacheIni::FindOrLoadPlatformConfig(FConfigFile & LocalFile,const TCHAR * IniName,const TCHAR * Platform=NULL)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198970)

Комментарий исходника

```
This helper function searches the cache before trying to load the ini file using LoadLocalIniFile. 
Note that the returned FConfigFile pointer must have the same lifetime as the passed in LocalFile.

@param LocalFile The output object to fill. If the FConfigFile is found in the cache, this won't be used.
@param IniName Either a Base ini name (Engine) or a full ini name (WrangleContent). NO PATH OR EXTENSION SHOULD BE USED!
@param Platform The platform to use for Base ini names, NULL means to use the current platform
@return FConfigFile Found or loaded FConfigFile
```

<a id="sym-1224875"></a>

## FConfigCacheIni::FindPlatformConfig

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1933 · prototype

```
FConfigFile * FConfigCacheIni::FindPlatformConfig(const TCHAR * IniName,const TCHAR * Platform)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198969)

Комментарий исходника

```
Attempts to find the platform config in the cache.

@param IniName Either a Base ini name (Engine) or a full ini name (WrangleContent). NO PATH OR EXTENSION SHOULD BE USED!
@param Platform The platform to use for Base ini names, NULL means to use the current platform
@return FConfigFile Found FConfigFile
```

<a id="sym-1224876"></a>

## FConfigCacheIni::SaveCurrentStateForBootstrap

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1938 · prototype

```
void FConfigCacheIni::SaveCurrentStateForBootstrap(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198949)

Комментарий исходника

```
Save the current config cache state into a file for bootstrapping other processes.
```

<a id="sym-1224877"></a>

## FConfigCacheIni::Serialize

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1940 · prototype

```
void FConfigCacheIni::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198950)

<a id="sym-1224878"></a>

## FConfigCacheIni::FKnownConfigFiles::FKnownConfigFiles

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1945 · prototype

```
FConfigCacheIni::FKnownConfigFiles::FKnownConfigFiles()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198958)

<a id="sym-1224879"></a>

## FConfigCacheIni::FKnownConfigFiles::SetGlobalIniStringsFromMembers

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1951 · prototype

```
void FConfigCacheIni::FKnownConfigFiles::SetGlobalIniStringsFromMembers()
```

Комментарий исходника

```
setup GEngineIni based on this structure's values
```

<a id="sym-1224880"></a>

## FConfigCacheIni::FKnownConfigFiles::GetFile

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1954 · prototype

```
const FConfigFile * FConfigCacheIni::FKnownConfigFiles::GetFile(FName Name)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198954)

Комментарий исходника

```
given an name ("Engine") return the FConfigFile for it
```

<a id="sym-1224881"></a>

## FConfigCacheIni::FKnownConfigFiles::GetMutableFile

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1956 · prototype

```
FConfigFile * FConfigCacheIni::FKnownConfigFiles::GetMutableFile(FName Name)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198955)

Комментарий исходника

```
given an name ("Engine") return the modifiable FConfigFile for it
```

<a id="sym-1224882"></a>

## FConfigCacheIni::FKnownConfigFiles::GetBranch

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1959 · prototype

```
FConfigBranch * FConfigCacheIni::FKnownConfigFiles::GetBranch(FName Name)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198956)

Комментарий исходника

```
given an name ("Engine") return the modifiable FConfigBranch
```

<a id="sym-1224883"></a>

## FConfigCacheIni::FKnownConfigFiles::GetFilename

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1962 · prototype

```
const FString & FConfigCacheIni::FKnownConfigFiles::GetFilename(FName Name)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198957)

Комментарий исходника

```
get the disk-based filename for the given known ini name
```

<a id="sym-1224884"></a>

## FConfigCacheIni::InitializeKnownConfigFiles

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1975 · prototype

```
bool FConfigCacheIni::InitializeKnownConfigFiles(FConfigContext & Context)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198952)

Комментарий исходника

```
Load the standard (used on all platforms) ini files, like Engine, Input, etc

@param FConfigContext The loading context that controls the destination of the loaded ini files

return True if the engine ini was loaded
```

<a id="sym-1224885"></a>

## FConfigCacheIni::IsKnownConfigName

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1981 · prototype

```
bool FConfigCacheIni::IsKnownConfigName(FName ConfigName)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198953)

Комментарий исходника

```
Returns true if the given name is one of the known configs, where the matching G****Ini property is going to match the 
base name ("Engine" returns true, which means GEngineIni's value is just "Engine")
```

<a id="sym-1224886"></a>

## FConfigCacheIni::CreateGConfigFromSaved

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1986 · prototype

```
bool FConfigCacheIni::CreateGConfigFromSaved(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198961)

Комментарий исходника

```
Create GConfig from a saved file
```

<a id="sym-1224887"></a>

## FConfigCacheIni::ForPlatform

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1992 · prototype

```
FConfigCacheIni * FConfigCacheIni::ForPlatform(FName PlatformName)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198990)

Комментарий исходника

```
Retrieve the fully processed ini system for another platform. The editor will start loading these 
in the background on startup
```

<a id="sym-1224888"></a>

## FConfigCacheIni::ClearOtherPlatformConfigs

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 1997 · prototype

```
void FConfigCacheIni::ClearOtherPlatformConfigs()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198991)

Комментарий исходника

```
Wipe all cached platform configs. Next ForPlatform call will load on-demand the platform configs
```

<a id="sym-1224889"></a>

## FConfigCacheIni::RegisterPlugin

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 2002 · prototype

```
void FConfigCacheIni::RegisterPlugin(FName PluginName,const FString & PluginDir,const TArray<FString> & ChildPluginDirs,DynamicLayerPriority Priority,bool bIncludePluginNameInBranchName)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198992)

Комментарий исходника

```
Tell GConfig and the ForPlatform config systems about a plugin location
```

<a id="sym-1224890"></a>

## FConfigCacheIni::AddPluginToAllBranches

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 2004 · prototype

```
void FConfigCacheIni::AddPluginToAllBranches(FName PluginName,FConfigModificationTracker * ModificationTracker=nullptr)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198977)

<a id="sym-1224891"></a>

## FConfigCacheIni::AddMultiplePluginsToAllBranches

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 2005 · prototype

```
void FConfigCacheIni::AddMultiplePluginsToAllBranches(const TArray<FName> & PluginName,FConfigModificationTracker * ModificationTracker=nullptr)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198979)

<a id="sym-1224892"></a>

## FConfigCacheIni::RemoveTagFromAllBranches

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 2006 · prototype

```
void FConfigCacheIni::RemoveTagFromAllBranches(FName Tag,FConfigModificationTracker * ModificationTracker=nullptr)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198978)

<a id="sym-1224893"></a>

## FConfigCacheIni::RemoveMultipleTagsFromAllBranches

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 2007 · prototype

```
void FConfigCacheIni::RemoveMultipleTagsFromAllBranches(const TArray<FName> & Tags,FConfigModificationTracker * ModificationTracker=nullptr)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198980)

<a id="sym-1224894"></a>

## FConfigCacheIni::PreInitializePlatformPlugins

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 2013 · prototype

```
void FConfigCacheIni::PreInitializePlatformPlugins()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198988)

Комментарий исходника

```
Initializes configs and plugins for every supported platform on worker threads. This function can be
called prior to normal platform initialization to speed up the full initialization process.
```

<a id="sym-1224895"></a>

## FConfigCacheIni::GetStagedPluginConfigCache

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 2019 · prototype

```
const TSet<FString> * FConfigCacheIni::GetStagedPluginConfigCache(FName PluginName) const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198984)

Комментарий исходника

```
Finds the Staged Plugin ConfigCache if it exists from a PluginName
  Returns a pointer to the cache if it exists, a nullptr if not
```

<a id="sym-1224896"></a>

## FConfigCacheIni::GetStagedGlobalConfigCache

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 2024 · prototype

```
const TSet<FString> * FConfigCacheIni::GetStagedGlobalConfigCache() const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198985)

Комментарий исходника

```
Returns the staged global config cache
```

<a id="sym-1224897"></a>

## FConfigCacheIni::AsyncInitializeConfigForPlatforms

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 2029 · prototype

```
void FConfigCacheIni::AsyncInitializeConfigForPlatforms()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198986)

Комментарий исходника

```
We only auto-initialize other platform configs in the editor to not slow down programs like ShaderCOmpileWorker
```

<a id="sym-1224898"></a>

## FConfigCacheIni::SerializeStateForBootstrap_Impl

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 2033 · prototype

```
void FConfigCacheIni::SerializeStateForBootstrap_Impl(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198951)

Комментарий исходника

```
Serialize a bootstrapping state into or from an archive
```

<a id="sym-1224899"></a>

## FConfigCacheIni::AddPluginsToBranches

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 2036 · prototype

```
void FConfigCacheIni::AddPluginsToBranches(const TArray<FName> & PluginNames,FConfigModificationTracker * ModificationTracker)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198981)

<a id="sym-1224900"></a>

## FConfigCacheIni::RemoveTagsFromBranches

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 2037 · prototype

```
void FConfigCacheIni::RemoveTagsFromBranches(const TArray<FName> & Tags,FConfigModificationTracker * ModificationTracker)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198983)

<a id="sym-1224901"></a>

## FConfigCacheIni::IsConfigBranchNameInNeverUnloadList

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 2040 · prototype

```
bool FConfigCacheIni::IsConfigBranchNameInNeverUnloadList(const FName & ConfigBranchName)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198842)

Комментарий исходника

```
Does this ConfigBranch IniName appear in our disallowed removal list *
```

<a id="sym-1224902"></a>

## GetSectionAccess

Source/Runtime/Core/Public/Misc/ConfigCacheIni.h, строка 2096 · function

```
UE::ConfigAccessTracking::FSection * GetSectionAccess(const FConfigSection * InSection)
```

AST · строки 2096–2099

```
2098 Возвращает InSection ? InSection->SectionAccess.GetReference() : nullptr
```

<a id="sym-1224903"></a>

## FConfigContext::ReadIntoLocalFile

Source/Runtime/Core/Public/Misc/ConfigContext.h, строка 38 · function

```
FConfigContext FConfigContext::ReadIntoLocalFile(FConfigFile & DestConfigFile,const FString & Platform=FString ())
```

Возвращает результат FConfigContext с аргументами nullptr, true, Platform, &DestConfigFile. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает FConfigContext(nullptr, true, Platform, &DestConfigFile)
```

<a id="sym-1224904"></a>

## FConfigContext::ReadSingleIntoLocalFile

Source/Runtime/Core/Public/Misc/ConfigContext.h, строка 46 · function

```
FConfigContext FConfigContext::ReadSingleIntoLocalFile(FConfigFile & DestConfigFile,const FString & Platform=FString ())
```

Возвращает результат FConfigContext с аргументами nullptr, false, Platform, &DestConfigFile. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает FConfigContext(nullptr, false, Platform, &DestConfigFile)
```

<a id="sym-1224905"></a>

## FConfigContext::ReadIntoGConfig

Source/Runtime/Core/Public/Misc/ConfigContext.h, строка 54 · function

```
FConfigContext FConfigContext::ReadIntoGConfig()
```

AST · строки 54–57

```
56 Возвращает FConfigContext(GConfig, true, FString())
```

<a id="sym-1224906"></a>

## FConfigContext::ForceReloadIntoGConfig

Source/Runtime/Core/Public/Misc/ConfigContext.h, строка 62 · function

```
FConfigContext FConfigContext::ForceReloadIntoGConfig()
```

AST · строки 62–67

```
64 Объявляет — FConfigContext Context(GConfig, true, FString());
65 Записывает в Context.bForceReload значение true
66 Возвращает Context
```

<a id="sym-1224907"></a>

## FConfigContext::ReadSingleIntoGConfig

Source/Runtime/Core/Public/Misc/ConfigContext.h, строка 72 · function

```
FConfigContext FConfigContext::ReadSingleIntoGConfig()
```

AST · строки 72–75

```
74 Возвращает FConfigContext(GConfig, false, FString())
```

<a id="sym-1224908"></a>

## FConfigContext::ReadIntoConfigSystem

Source/Runtime/Core/Public/Misc/ConfigContext.h, строка 80 · function

```
FConfigContext FConfigContext::ReadIntoConfigSystem(FConfigCacheIni * ConfigSystem,const FString & Platform)
```

Возвращает результат FConfigContext с аргументами ConfigSystem, true, Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает FConfigContext(ConfigSystem, true, Platform)
```

<a id="sym-1224909"></a>

## FConfigContext::ReadSingleIntoConfigSystem

Source/Runtime/Core/Public/Misc/ConfigContext.h, строка 88 · function

```
FConfigContext FConfigContext::ReadSingleIntoConfigSystem(FConfigCacheIni * ConfigSystem,const FString & Platform)
```

Возвращает результат FConfigContext с аргументами GConfig, false, Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает FConfigContext(GConfig, false, Platform)
```

<a id="sym-1224910"></a>

## FConfigContext::ReadIntoPluginFile

Source/Runtime/Core/Public/Misc/ConfigContext.h, строка 96 · function

```
FConfigContext FConfigContext::ReadIntoPluginFile(FConfigFile & DestConfigFile,const FString & PluginRootDir,const TArray<FString> & ChildPluginsBaseDirs,const FString & Platform=FString ())
```

AST · строки 96–110

```
98 Объявляет — FConfigContext Context(nullptr, true, Platform, &DestConfigFile);
99 Записывает в Context.bIsForPlugin значение true
100 Записывает в Context.PluginRootDir значение PluginRootDir
101 Записывает в Context.ChildPluginBaseDirs значение ChildPluginsBaseDirs
107 Записывает в Context.bWriteDestIni значение true
109 Возвращает Context
```

<a id="sym-1224911"></a>

## FConfigContext::ReadPluginIntoConfigSystem

Source/Runtime/Core/Public/Misc/ConfigContext.h, строка 115 · function

```
FConfigContext FConfigContext::ReadPluginIntoConfigSystem(FConfigCacheIni * ConfigSystem,FName PluginName,const FString & PluginRootDir,const TArray<FString> & ChildPluginsBaseDirs)
```

AST · строки 115–124

```
117 Объявляет — FConfigContext Context(ConfigSystem, true, FString());
118 Записывает в Context.bIsForPlugin значение true
119 Записывает в Context.PluginRootDir значение PluginRootDir
120 Записывает в Context.ChildPluginBaseDirs значение ChildPluginsBaseDirs
121 Записывает в Context.ConfigFileTag значение PluginName
123 Возвращает Context
```

<a id="sym-1224912"></a>

## FConfigContext::ReadPluginToModifyConfigSystem

Source/Runtime/Core/Public/Misc/ConfigContext.h, строка 129 · function

```
FConfigContext FConfigContext::ReadPluginToModifyConfigSystem(FConfigCacheIni * ConfigSystem,DynamicLayerPriority Priority,FName PluginName,const FString & PluginRootDir,const TArray<FString> & ChildPluginsBaseDirs,FConfigModificationTracker * ChangeTracker=nullptr)
```

AST · строки 129–141

```
131 Объявляет — FConfigContext Context(ConfigSystem, true, FString());
132 Записывает в Context.bIsForPlugin значение true
133 Записывает в Context.bIsForPluginModification значение true
134 Записывает в Context.PluginRootDir значение PluginRootDir
135 Записывает в Context.ChildPluginBaseDirs значение ChildPluginsBaseDirs
136 Записывает в Context.ConfigFileTag значение PluginName
137 Записывает в Context.ChangeTracker значение ChangeTracker
138 Записывает в Context.PluginModificationPriority значение Priority
140 Возвращает Context
```

<a id="sym-1224913"></a>

## FConfigContext::ReadUpToBeforeFile

Source/Runtime/Core/Public/Misc/ConfigContext.h, строка 147 · function

```
FConfigContext FConfigContext::ReadUpToBeforeFile(FConfigFile & DestConfigFile,const FString & Platform,const FString & StartSkippingAtFilename)
```

AST · строки 147–152

```
149 Объявляет — FConfigContext Context(nullptr, true, Platform, &DestConfigFile);
150 Записывает в Context.StartSkippingAtFilename значение StartSkippingAtFilename
151 Возвращает Context
```

<a id="sym-1224914"></a>

## FConfigContext::FixupBranchAfterBinaryConfig

Source/Runtime/Core/Public/Misc/ConfigContext.h, строка 158 · function

```
FConfigContext FConfigContext::FixupBranchAfterBinaryConfig()
```

AST · строки 158–164

```
160 Объявляет — FConfigContext Context(GConfig, true, FString());
161 Записывает в Context.bIsFixingUpAfterBinaryConfig значение true
162 Записывает в Context.bForceReload значение true
163 Возвращает Context
```

<a id="sym-1224915"></a>

## FConfigContext::EnsureRequiredGlobalPathsHaveBeenInitialized

Source/Runtime/Core/Public/Misc/ConfigContext.h, строка 171 · prototype

```
void FConfigContext::EnsureRequiredGlobalPathsHaveBeenInitialized()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199026)

Комментарий исходника

```
Call to make before attempting parallel config init
```

<a id="sym-1224916"></a>

## FConfigContext::VisualizeHierarchy

Source/Runtime/Core/Public/Misc/ConfigContext.h, строка 174 · prototype

```
void FConfigContext::VisualizeHierarchy(FOutputDevice & Ar,const TCHAR * IniName,const TCHAR * OverridePlatform,const TCHAR * OverrideProjectOrProgramDataDir,const TCHAR * OverridePluginDir=nullptr,const TArray<FString> * ChildPluginBaseDirs=nullptr)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199027)

Комментарий исходника

```
Log out the config full hierarchy of a file, with various overrides to see other projects/platforms/etc hierarchies
```

<a id="sym-1224917"></a>

## FConfigContext::VisualizeHierarchy

Source/Runtime/Core/Public/Misc/ConfigContext.h, строка 177 · prototype

```
void FConfigContext::VisualizeHierarchy(FOutputDevice & Ar,const TCHAR * IniName)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199028)

Комментарий исходника

```
Visualize an existing hierarchy
```

<a id="sym-1224918"></a>

## FConfigContext::Load

Source/Runtime/Core/Public/Misc/ConfigContext.h, строка 183 · prototype

```
bool FConfigContext::Load(const TCHAR * IniName)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199009)

Комментарий исходника

```
Use the context to perform the actual load operation. Note that this is where you specify the Ini name (for instance "Engine"), meaning
you can use the same context for multiple configs (Engine, Game, Input, etc)
```

<a id="sym-1224919"></a>

## FConfigContext::Load

Source/Runtime/Core/Public/Misc/ConfigContext.h, строка 189 · prototype

```
bool FConfigContext::Load(const TCHAR * IniName,FString & OutFilename)
```

Комментарий исходника

```
Use the context to perform the actual load operation as above, but will return the generated final ini filename (in the case of GConfig, this would
be the key used to look up into GConfig, for example)
```

<a id="sym-1224920"></a>

## FConfigContext::GetPerPlatformDirs

Source/Runtime/Core/Public/Misc/ConfigContext.h, строка 202 · prototype

```
const FPerPlatformDirs & FConfigContext::GetPerPlatformDirs(const FString & PlatformName)
```

Комментарий исходника

```
Return the paths to use to find hierarchical config files for the given platform (note that these are independent of the ini name)
```

<a id="sym-1224921"></a>

## FConfigContext::~FConfigContext

Source/Runtime/Core/Public/Misc/ConfigContext.h, строка 204 · prototype

```
FConfigContext::~FConfigContext()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199003)

<a id="sym-1224922"></a>

## FConfigContext::FConfigContext

Source/Runtime/Core/Public/Misc/ConfigContext.h, строка 270 · prototype

```
FConfigContext::FConfigContext(FConfigCacheIni * InConfigSystem,bool InIsHierarchicalConfig,const FString & InPlatform,FConfigFile * DestConfigFile=nullptr)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199002)

<a id="sym-1224923"></a>

## FConfigContext::ResetBaseIni

Source/Runtime/Core/Public/Misc/ConfigContext.h, строка 274 · prototype

```
FConfigContext & FConfigContext::ResetBaseIni(const TCHAR * InBaseIniName)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199005)

<a id="sym-1224924"></a>

## FConfigContext::CachePaths

Source/Runtime/Core/Public/Misc/ConfigContext.h, строка 275 · prototype

```
void FConfigContext::CachePaths()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199004)

<a id="sym-1224925"></a>

## FConfigContext::PrepareForLoad

Source/Runtime/Core/Public/Misc/ConfigContext.h, строка 277 · prototype

```
bool FConfigContext::PrepareForLoad(bool & bPerformLoad)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199012)

<a id="sym-1224926"></a>

## FConfigContext::PerformLoad

Source/Runtime/Core/Public/Misc/ConfigContext.h, строка 278 · prototype

```
bool FConfigContext::PerformLoad()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199013)

<a id="sym-1224927"></a>

## FConfigContext::PerformSingleFileLoad

Source/Runtime/Core/Public/Misc/ConfigContext.h, строка 279 · prototype

```
bool FConfigContext::PerformSingleFileLoad()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199011)

<a id="sym-1224928"></a>

## FConfigContext::AddStaticLayersToHierarchy

Source/Runtime/Core/Public/Misc/ConfigContext.h, строка 281 · prototype

```
void FConfigContext::AddStaticLayersToHierarchy(TArray<FString> * GatheredLayerFilenames=nullptr,bool bIsForLogging=false)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199019)

<a id="sym-1224929"></a>

## FConfigContext::LoadIniFileHierarchy

Source/Runtime/Core/Public/Misc/ConfigContext.h, строка 282 · prototype

```
bool FConfigContext::LoadIniFileHierarchy()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199022)

<a id="sym-1224930"></a>

## FConfigContext::GenerateDestIniFile

Source/Runtime/Core/Public/Misc/ConfigContext.h, строка 283 · prototype

```
bool FConfigContext::GenerateDestIniFile()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199023)

<a id="sym-1224931"></a>

## FConfigContext::PerformFinalExpansions

Source/Runtime/Core/Public/Misc/ConfigContext.h, строка 285 · prototype

```
FString FConfigContext::PerformFinalExpansions(const FString & InString,const FString & Platform)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199017)

<a id="sym-1224932"></a>

## FConfigContext::LogVariables

Source/Runtime/Core/Public/Misc/ConfigContext.h, строка 287 · prototype

```
void FConfigContext::LogVariables(const TCHAR * InBaseIniName,const FString & Platform)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199018)

<a id="sym-1224933"></a>

## DoesConfigFileExistWrapper

Source/Runtime/Core/Public/Misc/ConfigContext.h, строка 290 · prototype

```
bool DoesConfigFileExistWrapper(const TCHAR * IniFile,const TSet<FString> * IniCacheSet=nullptr,const TSet<FString> * PrimaryConfigFileCache=nullptr,const TSet<FString> * SecondaryConfigFileCache=nullptr)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198706)

<a id="sym-1224934"></a>

## FConfigFileHierarchy::FConfigFileHierarchy

Source/Runtime/Core/Public/Misc/ConfigTypes.h, строка 16 · prototype

```
FConfigFileHierarchy::FConfigFileHierarchy()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199024)

<a id="sym-1224935"></a>

## operator <<

Source/Runtime/Core/Public/Misc/ConfigTypes.h, строка 18 · function

```
FArchive & operator <<(FArchive & Ar,FConfigFileHierarchy & ConfigFileHierarchy)
```

Границы Ctags · строки 18–22

```
20 Операция — Ar << static_cast<FConfigFileHierarchy::Super&>(ConfigFileHierarchy)
21 Возвращает Ar
```

<a id="sym-1224936"></a>

## FConfigFileHierarchy::AddStaticLayer

Source/Runtime/Core/Public/Misc/ConfigTypes.h, строка 26 · prototype

```
int32 FConfigFileHierarchy::AddStaticLayer(const FString & Filename,int32 LayerIndex,int32 ExpansionIndex,int32 PlatformIndex,int32 Flags)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199025)

<a id="sym-1224937"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/Misc/ConfigTypes.h, строка 50 · prototype

```
ENUM_CLASS_FLAGS(EConfigLayerFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1224938"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/Misc/ConfigTypes.h, строка 85 · prototype

```
ENUM_CLASS_FLAGS(EConfigExpansionFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1224939"></a>

## UE::DynamicConfig::PerformDynamicConfig

Source/Runtime/Core/Public/Misc/ConfigUtilities.h, строка 22 · prototype

```
void UE::DynamicConfig::PerformDynamicConfig(FName Tag,TFunction<void (class FConfigModificationTracker *)> PerformModification,TFunction<void (FConfigModificationTracker *)> PostModification=nullptr)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199047)

<a id="sym-1224940"></a>

## UE::ConfigUtilities::OnSetCVarFromIniEntry

Source/Runtime/Core/Public/Misc/ConfigUtilities.h, строка 43 · prototype

```
void UE::ConfigUtilities::OnSetCVarFromIniEntry(const TCHAR * IniFile,const TCHAR * Key,const TCHAR * Value,uint32 SetBy,bool bAllowCheating=false,bool bNoLogging=false,FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199055)

Комментарий исходника

```
Single function to set a cvar from ini (handing friendly names, cheats for shipping and message about cheats in non shipping)
```

<a id="sym-1224941"></a>

## UE::ConfigUtilities::ApplyCVarsFromBootHotfix

Source/Runtime/Core/Public/Misc/ConfigUtilities.h, строка 48 · prototype

```
void UE::ConfigUtilities::ApplyCVarsFromBootHotfix()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199053)

Комментарий исходника

```
When boot the game, use this function to apply cvars from last saved file from hotfix
```

<a id="sym-1224942"></a>

## UE::ConfigUtilities::ApplyCVarSettingsFromIni

Source/Runtime/Core/Public/Misc/ConfigUtilities.h, строка 56 · prototype

```
void UE::ConfigUtilities::ApplyCVarSettingsFromIni(const TCHAR * InSectionBaseName,const TCHAR * InIniFilename,uint32 SetBy,bool bAllowCheating=false,FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199056)

Комментарий исходника

```
Helper function to read the contents of an ini file and a specified group of cvar parameters, where sections in the ini file are marked [InName]
@param InSectionBaseName - The base name of the section to apply cvars from
@param InIniFilename - The ini filename
@param SetBy anything in ECVF_LastSetMask e.g. ECVF_SetByScalability
```

<a id="sym-1224943"></a>

## UE::ConfigUtilities::SaveCVarForNextBoot

Source/Runtime/Core/Public/Misc/ConfigUtilities.h, строка 59 · prototype

```
void UE::ConfigUtilities::SaveCVarForNextBoot(const TCHAR * Key,const TCHAR * Value)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199050)

<a id="sym-1224944"></a>

## UE::ConfigUtilities::ApplyCVarOfDllFromBootHotfix

Source/Runtime/Core/Public/Misc/ConfigUtilities.h, строка 62 · prototype

```
void UE::ConfigUtilities::ApplyCVarOfDllFromBootHotfix(const TCHAR * Key,IConsoleObject * Obj)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199054)

<a id="sym-1224945"></a>

## UE::ConfigUtilities::ForEachCVarInSectionFromIni

Source/Runtime/Core/Public/Misc/ConfigUtilities.h, строка 71 · prototype

```
void UE::ConfigUtilities::ForEachCVarInSectionFromIni(const TCHAR * InSectionName,const TCHAR * InIniFilename,TFunction<void (IConsoleVariable * CVar,const FString & KeyString,const FString & ValueString)> InEvaluationFunction)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199057)

Комментарий исходника

```
Helper function to operate a user defined function for each CVar key/value pair in the specified section in an ini file
@param InSectionName - The name of the section to apply cvars from
@param InIniFilename - The ini filename
@param InEvaluationFunction - The evaluation function to be called for each key/value pair
```

<a id="sym-1224946"></a>

## UE::ConfigUtilities::RecordApplyCVarSettingsFromIni

Source/Runtime/Core/Public/Misc/ConfigUtilities.h, строка 81 · prototype

```
void UE::ConfigUtilities::RecordApplyCVarSettingsFromIni()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199073)

Комментарий исходника

```
Helper function to start recording ApplyCVarSettings function calls
uses these to generate a history of applied ini settings sections
```

<a id="sym-1224947"></a>

## UE::ConfigUtilities::ReapplyRecordedCVarSettingsFromIni

Source/Runtime/Core/Public/Misc/ConfigUtilities.h, строка 86 · prototype

```
void UE::ConfigUtilities::ReapplyRecordedCVarSettingsFromIni()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199074)

Комментарий исходника

```
Helper function to reapply inis which have been applied after RecordCVarIniHistory was called
```

<a id="sym-1224948"></a>

## UE::ConfigUtilities::DeleteRecordedCVarSettingsFromIni

Source/Runtime/Core/Public/Misc/ConfigUtilities.h, строка 91 · prototype

```
void UE::ConfigUtilities::DeleteRecordedCVarSettingsFromIni()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199075)

Комментарий исходника

```
Helper function to clean up ini history
```

<a id="sym-1224949"></a>

## UE::ConfigUtilities::RecordConfigReadsFromIni

Source/Runtime/Core/Public/Misc/ConfigUtilities.h, строка 96 · prototype

```
void UE::ConfigUtilities::RecordConfigReadsFromIni()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199076)

Комментарий исходника

```
Helper function to start recording config reads
```

<a id="sym-1224950"></a>

## UE::ConfigUtilities::DumpRecordedConfigReadsFromIni

Source/Runtime/Core/Public/Misc/ConfigUtilities.h, строка 101 · prototype

```
void UE::ConfigUtilities::DumpRecordedConfigReadsFromIni()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199077)

Комментарий исходника

```
Helper function to dump config reads to csv after RecordConfigReadsFromIni was called
```

<a id="sym-1224951"></a>

## UE::ConfigUtilities::DeleteRecordedConfigReadsFromIni

Source/Runtime/Core/Public/Misc/ConfigUtilities.h, строка 106 · prototype

```
void UE::ConfigUtilities::DeleteRecordedConfigReadsFromIni()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199078)

Комментарий исходника

```
Helper function to clean up config read history
```

<a id="sym-1224952"></a>

## UE::ConfigUtilities::ConvertValueFromHumanFriendlyValue

Source/Runtime/Core/Public/Misc/ConfigUtilities.h, строка 111 · prototype

```
const TCHAR * UE::ConfigUtilities::ConvertValueFromHumanFriendlyValue(const TCHAR * Value)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199048)

Комментарий исходника

```
Helper function to deal with "True","False","Yes","No","On","Off"
```

<a id="sym-1224953"></a>

## IAsyncTaskNotificationImpl::~IAsyncTaskNotificationImpl

Source/Runtime/Core/Public/Misc/CoreAsyncTaskNotificationImpl.h, строка 24 · prototype

```
IAsyncTaskNotificationImpl::~IAsyncTaskNotificationImpl()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1224954"></a>

## IAsyncTaskNotificationImpl::Initialize

Source/Runtime/Core/Public/Misc/CoreAsyncTaskNotificationImpl.h, строка 29 · prototype

```
void IAsyncTaskNotificationImpl::Initialize(const FAsyncTaskNotificationConfig & InConfig)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1224955"></a>

## IAsyncTaskNotificationImpl::SetTitleText

Source/Runtime/Core/Public/Misc/CoreAsyncTaskNotificationImpl.h, строка 34 · prototype

```
void IAsyncTaskNotificationImpl::SetTitleText(const FText & InTitleText,const bool bClearProgressText)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1224956"></a>

## IAsyncTaskNotificationImpl::SetProgressText

Source/Runtime/Core/Public/Misc/CoreAsyncTaskNotificationImpl.h, строка 39 · prototype

```
void IAsyncTaskNotificationImpl::SetProgressText(const FText & InProgressText)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1224957"></a>

## IAsyncTaskNotificationImpl::SetPromptText

Source/Runtime/Core/Public/Misc/CoreAsyncTaskNotificationImpl.h, строка 44 · prototype

```
void IAsyncTaskNotificationImpl::SetPromptText(const FText & InPromptText)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1224958"></a>

## IAsyncTaskNotificationImpl::SetHyperlink

Source/Runtime/Core/Public/Misc/CoreAsyncTaskNotificationImpl.h, строка 49 · prototype

```
void IAsyncTaskNotificationImpl::SetHyperlink(const FSimpleDelegate & InHyperlink,const FText & InHyperlinkText)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1224959"></a>

## IAsyncTaskNotificationImpl::SetComplete

Source/Runtime/Core/Public/Misc/CoreAsyncTaskNotificationImpl.h, строка 54 · prototype

```
void IAsyncTaskNotificationImpl::SetComplete(const bool bSuccess)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1224960"></a>

## IAsyncTaskNotificationImpl::SetComplete

Source/Runtime/Core/Public/Misc/CoreAsyncTaskNotificationImpl.h, строка 59 · prototype

```
void IAsyncTaskNotificationImpl::SetComplete(const FText & InTitleText,const FText & InProgressText,const bool bSuccess)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1224961"></a>

## IAsyncTaskNotificationImpl::SetNotificationState

Source/Runtime/Core/Public/Misc/CoreAsyncTaskNotificationImpl.h, строка 64 · prototype

```
void IAsyncTaskNotificationImpl::SetNotificationState(const FAsyncNotificationStateData & InState)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1224962"></a>

## IAsyncTaskNotificationImpl::SetCanCancel

Source/Runtime/Core/Public/Misc/CoreAsyncTaskNotificationImpl.h, строка 69 · prototype

```
void IAsyncTaskNotificationImpl::SetCanCancel(const TAttribute<bool> & InCanCancel)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1224963"></a>

## IAsyncTaskNotificationImpl::SetKeepOpenOnSuccess

Source/Runtime/Core/Public/Misc/CoreAsyncTaskNotificationImpl.h, строка 74 · prototype

```
void IAsyncTaskNotificationImpl::SetKeepOpenOnSuccess(const TAttribute<bool> & InKeepOpenOnSuccess)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1224964"></a>

## IAsyncTaskNotificationImpl::SetKeepOpenOnFailure

Source/Runtime/Core/Public/Misc/CoreAsyncTaskNotificationImpl.h, строка 79 · prototype

```
void IAsyncTaskNotificationImpl::SetKeepOpenOnFailure(const TAttribute<bool> & InKeepOpenOnFailure)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1224965"></a>

## IAsyncTaskNotificationImpl::GetPromptAction

Source/Runtime/Core/Public/Misc/CoreAsyncTaskNotificationImpl.h, строка 85 · prototype

```
EAsyncTaskNotificationPromptAction IAsyncTaskNotificationImpl::GetPromptAction() const
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1224966"></a>

## FCoreAsyncTaskNotificationImpl::FCoreAsyncTaskNotificationImpl

Source/Runtime/Core/Public/Misc/CoreAsyncTaskNotificationImpl.h, строка 94 · prototype

```
FCoreAsyncTaskNotificationImpl::FCoreAsyncTaskNotificationImpl()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199079)

<a id="sym-1224967"></a>

## FCoreAsyncTaskNotificationImpl::~FCoreAsyncTaskNotificationImpl

Source/Runtime/Core/Public/Misc/CoreAsyncTaskNotificationImpl.h, строка 95 · prototype

```
FCoreAsyncTaskNotificationImpl::~FCoreAsyncTaskNotificationImpl()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199080)

<a id="sym-1224968"></a>

## FCoreAsyncTaskNotificationImpl::Initialize

Source/Runtime/Core/Public/Misc/CoreAsyncTaskNotificationImpl.h, строка 98 · prototype

```
void FCoreAsyncTaskNotificationImpl::Initialize(const FAsyncTaskNotificationConfig & InConfig)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199081)

Комментарий исходника

```
~ IAsyncTaskNotificationImpl
```

<a id="sym-1224969"></a>

## FCoreAsyncTaskNotificationImpl::SetTitleText

Source/Runtime/Core/Public/Misc/CoreAsyncTaskNotificationImpl.h, строка 99 · prototype

```
void FCoreAsyncTaskNotificationImpl::SetTitleText(const FText & InTitleText,const bool bClearProgressText)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199082)

<a id="sym-1224970"></a>

## FCoreAsyncTaskNotificationImpl::SetProgressText

Source/Runtime/Core/Public/Misc/CoreAsyncTaskNotificationImpl.h, строка 100 · prototype

```
void FCoreAsyncTaskNotificationImpl::SetProgressText(const FText & InProgressText)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199083)

<a id="sym-1224971"></a>

## FCoreAsyncTaskNotificationImpl::SetPromptText

Source/Runtime/Core/Public/Misc/CoreAsyncTaskNotificationImpl.h, строка 101 · prototype

```
void FCoreAsyncTaskNotificationImpl::SetPromptText(const FText & InPromptText)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199084)

<a id="sym-1224972"></a>

## FCoreAsyncTaskNotificationImpl::SetHyperlink

Source/Runtime/Core/Public/Misc/CoreAsyncTaskNotificationImpl.h, строка 102 · prototype

```
void FCoreAsyncTaskNotificationImpl::SetHyperlink(const FSimpleDelegate & InHyperlink,const FText & InHyperlinkText)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199085)

<a id="sym-1224973"></a>

## FCoreAsyncTaskNotificationImpl::SetComplete

Source/Runtime/Core/Public/Misc/CoreAsyncTaskNotificationImpl.h, строка 103 · prototype

```
void FCoreAsyncTaskNotificationImpl::SetComplete(const bool bSuccess)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199086)

<a id="sym-1224974"></a>

## FCoreAsyncTaskNotificationImpl::SetComplete

Source/Runtime/Core/Public/Misc/CoreAsyncTaskNotificationImpl.h, строка 104 · prototype

```
void FCoreAsyncTaskNotificationImpl::SetComplete(const FText & InTitleText,const FText & InProgressText,const bool bSuccess)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199087)

<a id="sym-1224975"></a>

## FCoreAsyncTaskNotificationImpl::SetNotificationState

Source/Runtime/Core/Public/Misc/CoreAsyncTaskNotificationImpl.h, строка 105 · prototype

```
void FCoreAsyncTaskNotificationImpl::SetNotificationState(const FAsyncNotificationStateData & InState)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199088)

<a id="sym-1224976"></a>

## FCoreAsyncTaskNotificationImpl::SetCanCancel

Source/Runtime/Core/Public/Misc/CoreAsyncTaskNotificationImpl.h, строка 106 · prototype

```
void FCoreAsyncTaskNotificationImpl::SetCanCancel(const TAttribute<bool> & InCanCancel)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199089)

<a id="sym-1224977"></a>

## FCoreAsyncTaskNotificationImpl::SetKeepOpenOnSuccess

Source/Runtime/Core/Public/Misc/CoreAsyncTaskNotificationImpl.h, строка 107 · prototype

```
void FCoreAsyncTaskNotificationImpl::SetKeepOpenOnSuccess(const TAttribute<bool> & InKeepOpenOnSuccess)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199090)

<a id="sym-1224978"></a>

## FCoreAsyncTaskNotificationImpl::SetKeepOpenOnFailure

Source/Runtime/Core/Public/Misc/CoreAsyncTaskNotificationImpl.h, строка 108 · prototype

```
void FCoreAsyncTaskNotificationImpl::SetKeepOpenOnFailure(const TAttribute<bool> & InKeepOpenOnFailure)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199091)

<a id="sym-1224979"></a>

## FCoreAsyncTaskNotificationImpl::GetPromptAction

Source/Runtime/Core/Public/Misc/CoreAsyncTaskNotificationImpl.h, строка 109 · prototype

```
EAsyncTaskNotificationPromptAction FCoreAsyncTaskNotificationImpl::GetPromptAction() const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199092)

<a id="sym-1224980"></a>

## FCoreAsyncTaskNotificationImpl::UpdateNotification

Source/Runtime/Core/Public/Misc/CoreAsyncTaskNotificationImpl.h, строка 113 · prototype

```
void FCoreAsyncTaskNotificationImpl::UpdateNotification()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199093)

Комментарий исходника

```
Update the notification (the critical section is held while this function is called)
```

<a id="sym-1224981"></a>

## FCoreAsyncTaskNotificationImpl::LogNotification

Source/Runtime/Core/Public/Misc/CoreAsyncTaskNotificationImpl.h, строка 134 · prototype

```
void FCoreAsyncTaskNotificationImpl::LogNotification()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199094)

Комментарий исходника

```
Log the current notification state (if any, and if enabled)
```

<a id="sym-1224982"></a>

## FAsyncTaskNotificationFactory::Get

Source/Runtime/Core/Public/Misc/CoreAsyncTaskNotificationImpl.h, строка 157 · prototype

```
FAsyncTaskNotificationFactory & FAsyncTaskNotificationFactory::Get()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199095)

Комментарий исходника

```
Get the factory singleton.
```

<a id="sym-1224983"></a>

## FAsyncTaskNotificationFactory::RegisterFactory

Source/Runtime/Core/Public/Misc/CoreAsyncTaskNotificationImpl.h, строка 162 · prototype

```
void FAsyncTaskNotificationFactory::RegisterFactory(const FName InName,const FFactoryFunc & InFunc)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199096)

Комментарий исходника

```
Register a factory function.
```

<a id="sym-1224984"></a>

## FAsyncTaskNotificationFactory::UnregisterFactory

Source/Runtime/Core/Public/Misc/CoreAsyncTaskNotificationImpl.h, строка 167 · prototype

```
void FAsyncTaskNotificationFactory::UnregisterFactory(const FName InName)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199097)

Комментарий исходника

```
Unregister a factory function.
```

<a id="sym-1224985"></a>

## FAsyncTaskNotificationFactory::InvokeFactory

Source/Runtime/Core/Public/Misc/CoreAsyncTaskNotificationImpl.h, строка 173 · prototype

```
FImplPointerType FAsyncTaskNotificationFactory::InvokeFactory() const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199099)

Комментарий исходника

```
Invoke the active factory function (if any), or return a default instance.
```

<a id="sym-1224986"></a>

## FCrashOverrideParameters::~FCrashOverrideParameters

Source/Runtime/Core/Public/Misc/CoreDelegates.h, строка 74 · prototype

```
FCrashOverrideParameters::~FCrashOverrideParameters()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199128)

<a id="sym-1224987"></a>

## FCoreDelegates::GetOnAsyncLoadPackage

Source/Runtime/Core/Public/Misc/CoreDelegates.h, строка 104 · prototype

```
TTSMulticastDelegate<void (FStringView)> & FCoreDelegates::GetOnAsyncLoadPackage()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199125)

Комментарий исходника

```
Thread-safe callback that is called on the same thread that LoadPackageAsync is issued from.
```

<a id="sym-1224988"></a>

## FCoreDelegates::GetHotfixDelegate

Source/Runtime/Core/Public/Misc/CoreDelegates.h, строка 109 · prototype

```
TDelegate<void (void *,int32)> & FCoreDelegates::GetHotfixDelegate(EHotfixDelegates::Type HotFix)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199100)

Комментарий исходника

```
get a hotfix delegate
```

<a id="sym-1224989"></a>

## FCoreDelegates::GetOnPakFileMounted2

Source/Runtime/Core/Public/Misc/CoreDelegates.h, строка 137 · prototype

```
TTSMulticastDelegate<void (const IPakFile &)> & FCoreDelegates::GetOnPakFileMounted2()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199102)

Комментарий исходника

```
After a pakfile is mounted this is called
```

<a id="sym-1224990"></a>

## FCoreDelegates::GetOnPakFileUnmounting

Source/Runtime/Core/Public/Misc/CoreDelegates.h, строка 140 · prototype

```
TTSMulticastDelegate<void (const IPakFile &)> & FCoreDelegates::GetOnPakFileUnmounting()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199103)

Комментарий исходника

```
Before a pakfile is unmounted this is called
```

<a id="sym-1224991"></a>

## FCoreDelegates::GetOnPakFileUnmounted

Source/Runtime/Core/Public/Misc/CoreDelegates.h, строка 143 · prototype

```
TTSMulticastDelegate<void (const IPakFile &)> & FCoreDelegates::GetOnPakFileUnmounted()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199104)

Комментарий исходника

```
After a pakfile is unmounted this is called
```

<a id="sym-1224992"></a>

## FCoreDelegates::GetOnFileOpenedForReadFromPakFile

Source/Runtime/Core/Public/Misc/CoreDelegates.h, строка 155 · prototype

```
TTSMulticastDelegate<void (const TCHAR * PakFile,const TCHAR * FileName)> & FCoreDelegates::GetOnFileOpenedForReadFromPakFile()
```

Комментарий исходника

```
When a file is opened for read from a pak file.
```

<a id="sym-1224993"></a>

## FCoreDelegates::GetRegisterEncryptionKeyMulticastDelegate

Source/Runtime/Core/Public/Misc/CoreDelegates.h, строка 182 · prototype

```
TMulticastDelegate<void (const FGuid &,const FAES::FAESKey &)> & FCoreDelegates::GetRegisterEncryptionKeyMulticastDelegate()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199108)

<a id="sym-1224994"></a>

## FCoreDelegates::GetPakEncryptionKeyDelegate

Source/Runtime/Core/Public/Misc/CoreDelegates.h, строка 183 · prototype

```
TDelegate<void (uint8[32])> & FCoreDelegates::GetPakEncryptionKeyDelegate()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199109)

<a id="sym-1224995"></a>

## FCoreDelegates::GetPakSigningKeysDelegate

Source/Runtime/Core/Public/Misc/CoreDelegates.h, строка 184 · prototype

```
TDelegate<void (TArray<uint8> &,TArray<uint8> &)> & FCoreDelegates::GetPakSigningKeysDelegate()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199110)

<a id="sym-1224996"></a>

## FCoreDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Core/Public/Misc/CoreDelegates.h, строка 199 · prototype

```
FCoreDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FPrePostSlateModalWithContextDelegate,const FModalWindowContext &)
```

Явное объявление · строки 199–199

```
Объявляет многоадресный делегат. Аргументы объявления — (FPrePostSlateModalWithContextDelegate,const FModalWindowContext &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1224997"></a>

## FCoreDelegates::GetOnPostEngineInit

Source/Runtime/Core/Public/Misc/CoreDelegates.h, строка 237 · prototype

```
FSimpleMulticastDelegate & FCoreDelegates::GetOnPostEngineInit()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199112)

Комментарий исходника

```
Called at the end of UEngine::Init, right before loading PostEngineInit modules for both normal execution and commandlets
```

<a id="sym-1224998"></a>

## FCoreDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Core/Public/Misc/CoreDelegates.h, строка 317 · prototype

```
FCoreDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnNetworkConnectionChanged,ENetworkConnectionType)
```

Явное объявление · строки 317–317

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNetworkConnectionChanged,ENetworkConnectionType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1224999"></a>

## FCoreDelegates::TSCountPreLoadConfigFileRespondersDelegate

Source/Runtime/Core/Public/Misc/CoreDelegates.h, строка 320 · prototype

```
TTSMulticastDelegate<void (const TCHAR * IniFilename,int32 & ResponderCount)> & FCoreDelegates::TSCountPreLoadConfigFileRespondersDelegate()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 403](symbols-1199.md#sym-1198706)

<a id="sym-1225000"></a>

## FCoreDelegates::TSPreLoadConfigFileDelegate

Source/Runtime/Core/Public/Misc/CoreDelegates.h, строка 321 · prototype

```
TTSMulticastDelegate<void (const TCHAR * IniFilename,FString & LoadedContents)> & FCoreDelegates::TSPreLoadConfigFileDelegate()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 486](symbols-1199.md#sym-1198707)

