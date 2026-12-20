# Записи 1825001–1826000

[По модулям](README.md) · [Предыдущий том](symbols-1825.md) · [Следующий том](symbols-1827.md)

<a id="sym-1825001"></a>

## Locale::getLocaleCache

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 1043 · prototype

```
Locale * Locale::getLocaleCache(void)
```

Комментарий исходника

```
Initialize the locale cache for commonly used locales
```

<a id="sym-1825002"></a>

## Locale::initBaseName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 1053 · prototype

```
void Locale::initBaseName(UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825003"></a>

## Locale::getLocale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 1057 · prototype

```
const Locale & Locale::getLocale(int locid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825004"></a>

## Locale::operator !=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 1072 · function

```
UBool Locale::operator !=(const Locale & other) const
```

AST · строки 1072–1075

```
1074 Возвращает !operator==(other)
```

<a id="sym-1825005"></a>

## Locale::toLanguageTag

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 1079 · function

```
StringClass Locale::toLanguageTag(UErrorCode & status) const
```

AST · строки 1079–1085

```
1081 Объявляет — StringClass result;
1082 Объявляет — StringByteSink<StringClass> sink(&result);
1083 Вызывает toLanguageTag(sink, status)
1084 Возвращает result
```

<a id="sym-1825006"></a>

## Locale::getCountry

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 1089 · function

```
const char * Locale::getCountry() const
```

AST · строки 1089–1092

```
1091 Возвращает country
```

<a id="sym-1825007"></a>

## Locale::getLanguage

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 1095 · function

```
const char * Locale::getLanguage() const
```

AST · строки 1095–1098

```
1097 Возвращает language
```

<a id="sym-1825008"></a>

## Locale::getScript

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 1101 · function

```
const char * Locale::getScript() const
```

AST · строки 1101–1104

```
1103 Возвращает script
```

<a id="sym-1825009"></a>

## Locale::getVariant

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 1107 · function

```
const char * Locale::getVariant() const
```

AST · строки 1107–1110

```
1109 Возвращает &baseName[variantBegin]
```

<a id="sym-1825010"></a>

## Locale::getName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 1113 · function

```
const char * Locale::getName() const
```

AST · строки 1113–1116

```
1115 Возвращает fullName
```

<a id="sym-1825011"></a>

## Locale::getKeywords

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 1121 · function

```
void Locale::getKeywords(OutputIterator iterator,UErrorCode & status) const
```

AST · строки 1121–1135

```
1123 Объявляет — LocalPointer<StringEnumeration> keys(createKeywords(status));
1124 Если (U_FAILURE(status))
1125   Завершает вызов без значения
1127 Цикл — for (;;)
1128   Объявляет — int32_t resultLength;
1129   Объявляет — const char* buffer = keys->next(&resultLength, status);
1130   Если (U_FAILURE(status) || buffer == nullptr)
1131     Завершает вызов без значения
1133   Записывает в *iterator++ значение StringClass(buffer, resultLength)
```

<a id="sym-1825012"></a>

## Locale::getUnicodeKeywords

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 1138 · function

```
void Locale::getUnicodeKeywords(OutputIterator iterator,UErrorCode & status) const
```

AST · строки 1138–1152

```
1140 Объявляет — LocalPointer<StringEnumeration> keys(createUnicodeKeywords(status));
1141 Если (U_FAILURE(status))
1142   Завершает вызов без значения
1144 Цикл — for (;;)
1145   Объявляет — int32_t resultLength;
1146   Объявляет — const char* buffer = keys->next(&resultLength, status);
1147   Если (U_FAILURE(status) || buffer == nullptr)
1148     Завершает вызов без значения
1150   Записывает в *iterator++ значение StringClass(buffer, resultLength)
```

<a id="sym-1825013"></a>

## Locale::getKeywordValue

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 1155 · function

```
StringClass Locale::getKeywordValue(StringPiece keywordName,UErrorCode & status) const
```

AST · строки 1155–1161

```
1157 Объявляет — StringClass result;
1158 Объявляет — StringByteSink<StringClass> sink(&result);
1159 Вызывает getKeywordValue(keywordName, sink, status)
1160 Возвращает result
```

<a id="sym-1825014"></a>

## Locale::getUnicodeKeywordValue

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 1164 · function

```
StringClass Locale::getUnicodeKeywordValue(StringPiece keywordName,UErrorCode & status) const
```

AST · строки 1164–1170

```
1166 Объявляет — StringClass result;
1167 Объявляет — StringByteSink<StringClass> sink(&result);
1168 Вызывает getUnicodeKeywordValue(keywordName, sink, status)
1169 Возвращает result
```

<a id="sym-1825015"></a>

## Locale::isBogus

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 1175 · function

```
UBool Locale::isBogus(void) const
```

AST · строки 1175–1177

```
1176 Возвращает fIsBogus
```

<a id="sym-1825016"></a>

## MeasureFormat::MeasureFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measfmt.h, строка 110 · prototype

```
MeasureFormat::MeasureFormat(const Locale & locale,UMeasureFormatWidth width,UErrorCode & status)
```

Комментарий исходника

```
Constructor.
<p>
<strong>NOTE:</strong> New users are strongly encouraged to use
{@link icu::number::NumberFormatter} instead of NumberFormat.
@stable ICU 53
```

<a id="sym-1825017"></a>

## MeasureFormat::MeasureFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measfmt.h, строка 120 · prototype

```
MeasureFormat::MeasureFormat(const Locale & locale,UMeasureFormatWidth width,NumberFormat * nfToAdopt,UErrorCode & status)
```

Комментарий исходника

```
Constructor.
<p>
<strong>NOTE:</strong> New users are strongly encouraged to use
{@link icu::number::NumberFormatter} instead of NumberFormat.
@stable ICU 53
```

<a id="sym-1825018"></a>

## MeasureFormat::MeasureFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measfmt.h, строка 130 · prototype

```
MeasureFormat::MeasureFormat(const MeasureFormat & other)
```

Комментарий исходника

```
Copy constructor.
@stable ICU 3.0
```

<a id="sym-1825019"></a>

## MeasureFormat::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measfmt.h, строка 136 · prototype

```
MeasureFormat & MeasureFormat::operator =(const MeasureFormat & rhs)
```

Комментарий исходника

```
Assignment operator.
@stable ICU 3.0
```

<a id="sym-1825020"></a>

## MeasureFormat::~MeasureFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measfmt.h, строка 142 · prototype

```
MeasureFormat::~MeasureFormat()
```

Комментарий исходника

```
Destructor.
@stable ICU 3.0
```

<a id="sym-1825021"></a>

## MeasureFormat::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measfmt.h, строка 148 · prototype

```
UBool MeasureFormat::operator ==(const Format & other) const
```

Комментарий исходника

```
Return true if given Format objects are semantically equal.
@stable ICU 53
```

<a id="sym-1825022"></a>

## MeasureFormat::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measfmt.h, строка 154 · prototype

```
Format * MeasureFormat::clone() const
```

Комментарий исходника

```
Clones this object polymorphically.
@stable ICU 53
```

<a id="sym-1825023"></a>

## MeasureFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measfmt.h, строка 160 · prototype

```
UnicodeString & MeasureFormat::format(const Formattable & obj,UnicodeString & appendTo,FieldPosition & pos,UErrorCode & status) const
```

Комментарий исходника

```
Formats object to produce a string.
@stable ICU 53
```

<a id="sym-1825024"></a>

## MeasureFormat::parseObject

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measfmt.h, строка 172 · prototype

```
void MeasureFormat::parseObject(const UnicodeString & source,Formattable & reslt,ParsePosition & pos) const
```

Комментарий исходника

```
Parse a string to produce an object. This implementation sets
status to U_UNSUPPORTED_ERROR.

@draft ICU 53
```

<a id="sym-1825025"></a>

## MeasureFormat::formatMeasures

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measfmt.h, строка 193 · prototype

```
UnicodeString & MeasureFormat::formatMeasures(const Measure * measures,int32_t measureCount,UnicodeString & appendTo,FieldPosition & pos,UErrorCode & status) const
```

Комментарий исходника

```
Formats measure objects to produce a string. An example of such a
formatted string is 3 meters, 3.5 centimeters. Measure objects appear
in the formatted string in the same order they appear in the "measures"
array. The NumberFormat of this object is used only to format the amount
of the very last measure. The other amounts are formatted with zero
decimal places while rounding toward zero.
@param measures array of measure objects.
@param measureCount the number of measure objects.
@param appendTo formatted string appended here.
@param pos the field position.
@param status the error.
@return appendTo reference

@stable ICU 53
```

<a id="sym-1825026"></a>

## MeasureFormat::formatMeasurePerUnit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measfmt.h, строка 213 · prototype

```
UnicodeString & MeasureFormat::formatMeasurePerUnit(const Measure & measure,const MeasureUnit & perUnit,UnicodeString & appendTo,FieldPosition & pos,UErrorCode & status) const
```

Комментарий исходника

```
Formats a single measure per unit. An example of such a
formatted string is 3.5 meters per second.
@param measure The measure object. In above example, 3.5 meters.
@param perUnit The per unit. In above example, it is
       `*%MeasureUnit::createSecond(status)`.
@param appendTo formatted string appended here.
@param pos the field position.
@param status the error.
@return appendTo reference

@stable ICU 55
```

<a id="sym-1825027"></a>

## MeasureFormat::getUnitDisplayName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measfmt.h, строка 231 · prototype

```
UnicodeString MeasureFormat::getUnitDisplayName(const MeasureUnit & unit,UErrorCode & status) const
```

Комментарий исходника

```
Gets the display name of the specified {@link MeasureUnit} corresponding to the current
locale and format width.
@param unit  The unit for which to get a display name.
@param status the error.
@return  The display name in the locale and width specified in
         the MeasureFormat constructor, or null if there is no display name available
         for the specified unit.

@stable ICU 58
```

<a id="sym-1825028"></a>

## MeasureFormat::createCurrencyFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measfmt.h, строка 245 · prototype

```
MeasureFormat * U_EXPORT2 MeasureFormat::createCurrencyFormat(const Locale & locale,UErrorCode & ec)
```

Комментарий исходника

```
Return a formatter for CurrencyAmount objects in the given
locale.
<p>
<strong>NOTE:</strong> New users are strongly encouraged to use
{@link icu::number::NumberFormatter} instead of NumberFormat.
@param locale desired locale
@param ec input-output error code
@return a formatter object, or NULL upon error
@stable ICU 3.0
```

<a id="sym-1825029"></a>

## MeasureFormat::createCurrencyFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measfmt.h, строка 258 · prototype

```
MeasureFormat * U_EXPORT2 MeasureFormat::createCurrencyFormat(UErrorCode & ec)
```

Комментарий исходника

```
Return a formatter for CurrencyAmount objects in the default
locale.
<p>
<strong>NOTE:</strong> New users are strongly encouraged to use
{@link icu::number::NumberFormatter} instead of NumberFormat.
@param ec input-output error code
@return a formatter object, or NULL upon error
@stable ICU 3.0
```

<a id="sym-1825030"></a>

## MeasureFormat::getStaticClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measfmt.h, строка 271 · prototype

```
UClassID U_EXPORT2 MeasureFormat::getStaticClassID(void)
```

Комментарий исходника

```
Return the class ID for this class. This is useful only for comparing to
a return value from getDynamicClassID(). For example:
<pre>
.   Base* polymorphic_pointer = createPolymorphicObject();
.   if (polymorphic_pointer->getDynamicClassID() ==
.       erived::getStaticClassID()) ...
</pre>
@return          The class ID for all objects of this class.
@stable ICU 53
```

<a id="sym-1825031"></a>

## MeasureFormat::getDynamicClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measfmt.h, строка 284 · prototype

```
UClassID MeasureFormat::getDynamicClassID(void) const
```

Комментарий исходника

```
Returns a unique class ID POLYMORPHICALLY. Pure virtual override. This
method is to implement a simple version of RTTI, since not all C++
compilers support genuine RTTI. Polymorphic operator==() and clone()
methods call this method.

@return          The class ID for this object. All objects of a
                 given class have the same class ID.  Objects of
                 other classes have different class IDs.
@stable ICU 53
```

<a id="sym-1825032"></a>

## MeasureFormat::MeasureFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measfmt.h, строка 291 · prototype

```
MeasureFormat::MeasureFormat()
```

Комментарий исходника

```
Default constructor.
@stable ICU 3.0
```

<a id="sym-1825033"></a>

## MeasureFormat::initMeasureFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measfmt.h, строка 300 · prototype

```
void MeasureFormat::initMeasureFormat(const Locale & locale,UMeasureFormatWidth width,NumberFormat * nfToAdopt,UErrorCode & status)
```

Комментарий исходника

```
ICU use only.
Initialize or change MeasureFormat class from subclass.
@internal.
```

<a id="sym-1825034"></a>

## MeasureFormat::setMeasureFormatLocale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measfmt.h, строка 312 · prototype

```
UBool MeasureFormat::setMeasureFormatLocale(const Locale & locale,UErrorCode & status)
```

Комментарий исходника

```
ICU use only.
Allows subclass to change locale. Note that this method also changes
the NumberFormat object. Returns TRUE if locale changed; FALSE if no
change was made.
@internal.
```

<a id="sym-1825035"></a>

## MeasureFormat::adoptNumberFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measfmt.h, строка 319 · prototype

```
void MeasureFormat::adoptNumberFormat(NumberFormat * nfToAdopt,UErrorCode & status)
```

Комментарий исходника

```
ICU use only.
Let subclass change NumberFormat.
@internal.
```

<a id="sym-1825036"></a>

## MeasureFormat::getNumberFormatInternal

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measfmt.h, строка 325 · prototype

```
const NumberFormat & MeasureFormat::getNumberFormatInternal() const
```

Комментарий исходника

```
ICU use only.
@internal.
```

<a id="sym-1825037"></a>

## MeasureFormat::getCurrencyFormatInternal

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measfmt.h, строка 332 · prototype

```
const NumberFormat & MeasureFormat::getCurrencyFormatInternal() const
```

Комментарий исходника

```
ICU use only.
Always returns the short form currency formatter.
@internal.
```

<a id="sym-1825038"></a>

## MeasureFormat::getPluralRules

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measfmt.h, строка 338 · prototype

```
const PluralRules & MeasureFormat::getPluralRules() const
```

Комментарий исходника

```
ICU use only.
@internal.
```

<a id="sym-1825039"></a>

## MeasureFormat::getLocale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measfmt.h, строка 344 · prototype

```
Locale MeasureFormat::getLocale(UErrorCode & status) const
```

Комментарий исходника

```
ICU use only.
@internal.
```

<a id="sym-1825040"></a>

## MeasureFormat::getLocaleID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measfmt.h, строка 350 · prototype

```
const char * MeasureFormat::getLocaleID(UErrorCode & status) const
```

Комментарий исходника

```
ICU use only.
@internal.
```

<a id="sym-1825041"></a>

## MeasureFormat::formatMeasure

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measfmt.h, строка 365 · prototype

```
UnicodeString & MeasureFormat::formatMeasure(const Measure & measure,const NumberFormat & nf,UnicodeString & appendTo,FieldPosition & pos,UErrorCode & status) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1825042"></a>

## MeasureFormat::formatMeasuresSlowTrack

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measfmt.h, строка 372 · prototype

```
UnicodeString & MeasureFormat::formatMeasuresSlowTrack(const Measure * measures,int32_t measureCount,UnicodeString & appendTo,FieldPosition & pos,UErrorCode & status) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1825043"></a>

## MeasureFormat::formatNumeric

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measfmt.h, строка 379 · prototype

```
UnicodeString & MeasureFormat::formatNumeric(const Formattable * hms,int32_t bitMap,UnicodeString & appendTo,UErrorCode & status) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1825044"></a>

## MeasureFormat::formatNumeric

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measfmt.h, строка 386 · prototype

```
UnicodeString & MeasureFormat::formatNumeric(UDate date,const DateFormat & dateFmt,UDateFormatField smallestField,const Formattable & smallestAmount,UnicodeString & appendTo,UErrorCode & status) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1825045"></a>

## MeasureUnit::MeasureUnit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 46 · prototype

```
MeasureUnit::MeasureUnit()
```

Комментарий исходника

```
Default constructor.
Populates the instance with the base dimensionless unit.
@stable ICU 3.0
```

<a id="sym-1825046"></a>

## MeasureUnit::MeasureUnit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 52 · prototype

```
MeasureUnit::MeasureUnit(const MeasureUnit & other)
```

Комментарий исходника

```
Copy constructor.
@stable ICU 3.0
```

<a id="sym-1825047"></a>

## MeasureUnit::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 58 · prototype

```
MeasureUnit & MeasureUnit::operator =(const MeasureUnit & other)
```

Комментарий исходника

```
Assignment operator.
@stable ICU 3.0
```

<a id="sym-1825048"></a>

## MeasureUnit::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 65 · prototype

```
UObject * MeasureUnit::clone() const
```

Комментарий исходника

```
Returns a polymorphic clone of this object.  The result will
have the same class as returned by getDynamicClassID().
@stable ICU 3.0
```

<a id="sym-1825049"></a>

## MeasureUnit::~MeasureUnit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 71 · prototype

```
MeasureUnit::~MeasureUnit()
```

Комментарий исходника

```
Destructor
@stable ICU 3.0
```

<a id="sym-1825050"></a>

## MeasureUnit::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 78 · prototype

```
UBool MeasureUnit::operator ==(const UObject & other) const
```

Комментарий исходника

```
Equality operator.  Return true if this object is equal
to the given object.
@stable ICU 3.0
```

<a id="sym-1825051"></a>

## MeasureUnit::operator !=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 85 · function

```
UBool MeasureUnit::operator !=(const UObject & other) const
```

AST · строки 85–87

```
86 Возвращает !(*this == other)
```

<a id="sym-1825052"></a>

## MeasureUnit::getType

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 93 · prototype

```
const char * MeasureUnit::getType() const
```

Комментарий исходника

```
Get the type.
@stable ICU 53
```

<a id="sym-1825053"></a>

## MeasureUnit::getSubtype

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 99 · prototype

```
const char * MeasureUnit::getSubtype() const
```

Комментарий исходника

```
Get the sub type.
@stable ICU 53
```

<a id="sym-1825054"></a>

## MeasureUnit::getAvailable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 112 · prototype

```
int32_t MeasureUnit::getAvailable(MeasureUnit * destArray,int32_t destCapacity,UErrorCode & errorCode)
```

Комментарий исходника

```
getAvailable gets all of the available units.
If there are too many units to fit into destCapacity then the
error code is set to U_BUFFER_OVERFLOW_ERROR.

@param destArray destination buffer.
@param destCapacity number of MeasureUnit instances available at dest.
@param errorCode ICU error code.
@return number of available units.
@stable ICU 53
```

<a id="sym-1825055"></a>

## MeasureUnit::getAvailable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 129 · prototype

```
int32_t MeasureUnit::getAvailable(const char * type,MeasureUnit * destArray,int32_t destCapacity,UErrorCode & errorCode)
```

Комментарий исходника

```
getAvailable gets all of the available units for a specific type.
If there are too many units to fit into destCapacity then the
error code is set to U_BUFFER_OVERFLOW_ERROR.

@param type the type
@param destArray destination buffer.
@param destCapacity number of MeasureUnit instances available at dest.
@param errorCode ICU error code.
@return number of available units for type.
@stable ICU 53
```

<a id="sym-1825056"></a>

## MeasureUnit::getAvailableTypes

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 143 · prototype

```
StringEnumeration * MeasureUnit::getAvailableTypes(UErrorCode & errorCode)
```

Комментарий исходника

```
getAvailableTypes gets all of the available types. Caller owns the
returned StringEnumeration and must delete it when finished using it.

@param errorCode ICU error code.
@return the types.
@stable ICU 53
```

<a id="sym-1825057"></a>

## MeasureUnit::getStaticClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 156 · prototype

```
UClassID U_EXPORT2 MeasureUnit::getStaticClassID(void)
```

Комментарий исходника

```
Return the class ID for this class. This is useful only for comparing to
a return value from getDynamicClassID(). For example:
<pre>
.   Base* polymorphic_pointer = createPolymorphicObject();
.   if (polymorphic_pointer->getDynamicClassID() ==
.       Derived::getStaticClassID()) ...
</pre>
@return          The class ID for all objects of this class.
@stable ICU 53
```

<a id="sym-1825058"></a>

## MeasureUnit::getDynamicClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 169 · prototype

```
UClassID MeasureUnit::getDynamicClassID(void) const
```

Комментарий исходника

```
Returns a unique class ID POLYMORPHICALLY. Pure virtual override. This
method is to implement a simple version of RTTI, since not all C++
compilers support genuine RTTI. Polymorphic operator==() and clone()
methods call this method.

@return          The class ID for this object. All objects of a
                 given class have the same class ID.  Objects of
                 other classes have different class IDs.
@stable ICU 53
```

<a id="sym-1825059"></a>

## MeasureUnit::getIndex

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 178 · prototype

```
int32_t MeasureUnit::getIndex() const
```

Комментарий исходника

```
ICU use only.
Returns associated array index for this measure unit. Only valid for
non-currency measure units.
@internal
```

<a id="sym-1825060"></a>

## MeasureUnit::getIndexCount

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 185 · prototype

```
int32_t MeasureUnit::getIndexCount()
```

Комментарий исходника

```
ICU use only.
Returns maximum value from getIndex plus 1.
@internal
```

<a id="sym-1825061"></a>

## MeasureUnit::internalGetIndexForTypeAndSubtype

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 193 · prototype

```
int32_t MeasureUnit::internalGetIndexForTypeAndSubtype(const char * type,const char * subtype)
```

Комментарий исходника

```
ICU use only.
@return the unit.getIndex() of the unit which has this unit.getType() and unit.getSubtype(),
        or a negative value if there is no such unit
@internal
```

<a id="sym-1825062"></a>

## MeasureUnit::resolveUnitPerUnit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 199 · prototype

```
MeasureUnit MeasureUnit::resolveUnitPerUnit(const MeasureUnit & unit,const MeasureUnit & perUnit,bool * isResolved)
```

Комментарий исходника

```
ICU use only.
@internal
```

<a id="sym-1825063"></a>

## MeasureUnit::createGForce

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 218 · prototype

```
MeasureUnit * MeasureUnit::createGForce(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of acceleration: g-force.
Caller owns returned value and must free it.
Also see {@link #getGForce()}.
@param status ICU error code.
@stable ICU 53
```

<a id="sym-1825064"></a>

## MeasureUnit::getGForce

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 226 · prototype

```
MeasureUnit MeasureUnit::getGForce()
```

Комментарий исходника

```
Returns by value, unit of acceleration: g-force.
Also see {@link #createGForce()}.
@draft ICU 64
```

<a id="sym-1825065"></a>

## MeasureUnit::createMeterPerSecondSquared

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 236 · prototype

```
MeasureUnit * MeasureUnit::createMeterPerSecondSquared(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of acceleration: meter-per-second-squared.
Caller owns returned value and must free it.
Also see {@link #getMeterPerSecondSquared()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825066"></a>

## MeasureUnit::getMeterPerSecondSquared

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 244 · prototype

```
MeasureUnit MeasureUnit::getMeterPerSecondSquared()
```

Комментарий исходника

```
Returns by value, unit of acceleration: meter-per-second-squared.
Also see {@link #createMeterPerSecondSquared()}.
@draft ICU 64
```

<a id="sym-1825067"></a>

## MeasureUnit::createArcMinute

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 254 · prototype

```
MeasureUnit * MeasureUnit::createArcMinute(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of angle: arc-minute.
Caller owns returned value and must free it.
Also see {@link #getArcMinute()}.
@param status ICU error code.
@stable ICU 53
```

<a id="sym-1825068"></a>

## MeasureUnit::getArcMinute

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 262 · prototype

```
MeasureUnit MeasureUnit::getArcMinute()
```

Комментарий исходника

```
Returns by value, unit of angle: arc-minute.
Also see {@link #createArcMinute()}.
@draft ICU 64
```

<a id="sym-1825069"></a>

## MeasureUnit::createArcSecond

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 272 · prototype

```
MeasureUnit * MeasureUnit::createArcSecond(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of angle: arc-second.
Caller owns returned value and must free it.
Also see {@link #getArcSecond()}.
@param status ICU error code.
@stable ICU 53
```

<a id="sym-1825070"></a>

## MeasureUnit::getArcSecond

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 280 · prototype

```
MeasureUnit MeasureUnit::getArcSecond()
```

Комментарий исходника

```
Returns by value, unit of angle: arc-second.
Also see {@link #createArcSecond()}.
@draft ICU 64
```

<a id="sym-1825071"></a>

## MeasureUnit::createDegree

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 290 · prototype

```
MeasureUnit * MeasureUnit::createDegree(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of angle: degree.
Caller owns returned value and must free it.
Also see {@link #getDegree()}.
@param status ICU error code.
@stable ICU 53
```

<a id="sym-1825072"></a>

## MeasureUnit::getDegree

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 298 · prototype

```
MeasureUnit MeasureUnit::getDegree()
```

Комментарий исходника

```
Returns by value, unit of angle: degree.
Also see {@link #createDegree()}.
@draft ICU 64
```

<a id="sym-1825073"></a>

## MeasureUnit::createRadian

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 308 · prototype

```
MeasureUnit * MeasureUnit::createRadian(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of angle: radian.
Caller owns returned value and must free it.
Also see {@link #getRadian()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825074"></a>

## MeasureUnit::getRadian

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 316 · prototype

```
MeasureUnit MeasureUnit::getRadian()
```

Комментарий исходника

```
Returns by value, unit of angle: radian.
Also see {@link #createRadian()}.
@draft ICU 64
```

<a id="sym-1825075"></a>

## MeasureUnit::createRevolutionAngle

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 326 · prototype

```
MeasureUnit * MeasureUnit::createRevolutionAngle(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of angle: revolution.
Caller owns returned value and must free it.
Also see {@link #getRevolutionAngle()}.
@param status ICU error code.
@stable ICU 56
```

<a id="sym-1825076"></a>

## MeasureUnit::getRevolutionAngle

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 334 · prototype

```
MeasureUnit MeasureUnit::getRevolutionAngle()
```

Комментарий исходника

```
Returns by value, unit of angle: revolution.
Also see {@link #createRevolutionAngle()}.
@draft ICU 64
```

<a id="sym-1825077"></a>

## MeasureUnit::createAcre

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 344 · prototype

```
MeasureUnit * MeasureUnit::createAcre(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of area: acre.
Caller owns returned value and must free it.
Also see {@link #getAcre()}.
@param status ICU error code.
@stable ICU 53
```

<a id="sym-1825078"></a>

## MeasureUnit::getAcre

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 352 · prototype

```
MeasureUnit MeasureUnit::getAcre()
```

Комментарий исходника

```
Returns by value, unit of area: acre.
Also see {@link #createAcre()}.
@draft ICU 64
```

<a id="sym-1825079"></a>

## MeasureUnit::createDunam

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 363 · prototype

```
MeasureUnit * MeasureUnit::createDunam(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of area: dunam.
Caller owns returned value and must free it.
Also see {@link #getDunam()}.
@param status ICU error code.
@draft ICU 64
```

<a id="sym-1825080"></a>

## MeasureUnit::getDunam

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 370 · prototype

```
MeasureUnit MeasureUnit::getDunam()
```

Комментарий исходника

```
Returns by value, unit of area: dunam.
Also see {@link #createDunam()}.
@draft ICU 64
```

<a id="sym-1825081"></a>

## MeasureUnit::createHectare

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 380 · prototype

```
MeasureUnit * MeasureUnit::createHectare(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of area: hectare.
Caller owns returned value and must free it.
Also see {@link #getHectare()}.
@param status ICU error code.
@stable ICU 53
```

<a id="sym-1825082"></a>

## MeasureUnit::getHectare

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 388 · prototype

```
MeasureUnit MeasureUnit::getHectare()
```

Комментарий исходника

```
Returns by value, unit of area: hectare.
Also see {@link #createHectare()}.
@draft ICU 64
```

<a id="sym-1825083"></a>

## MeasureUnit::createSquareCentimeter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 398 · prototype

```
MeasureUnit * MeasureUnit::createSquareCentimeter(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of area: square-centimeter.
Caller owns returned value and must free it.
Also see {@link #getSquareCentimeter()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825084"></a>

## MeasureUnit::getSquareCentimeter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 406 · prototype

```
MeasureUnit MeasureUnit::getSquareCentimeter()
```

Комментарий исходника

```
Returns by value, unit of area: square-centimeter.
Also see {@link #createSquareCentimeter()}.
@draft ICU 64
```

<a id="sym-1825085"></a>

## MeasureUnit::createSquareFoot

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 416 · prototype

```
MeasureUnit * MeasureUnit::createSquareFoot(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of area: square-foot.
Caller owns returned value and must free it.
Also see {@link #getSquareFoot()}.
@param status ICU error code.
@stable ICU 53
```

<a id="sym-1825086"></a>

## MeasureUnit::getSquareFoot

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 424 · prototype

```
MeasureUnit MeasureUnit::getSquareFoot()
```

Комментарий исходника

```
Returns by value, unit of area: square-foot.
Also see {@link #createSquareFoot()}.
@draft ICU 64
```

<a id="sym-1825087"></a>

## MeasureUnit::createSquareInch

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 434 · prototype

```
MeasureUnit * MeasureUnit::createSquareInch(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of area: square-inch.
Caller owns returned value and must free it.
Also see {@link #getSquareInch()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825088"></a>

## MeasureUnit::getSquareInch

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 442 · prototype

```
MeasureUnit MeasureUnit::getSquareInch()
```

Комментарий исходника

```
Returns by value, unit of area: square-inch.
Also see {@link #createSquareInch()}.
@draft ICU 64
```

<a id="sym-1825089"></a>

## MeasureUnit::createSquareKilometer

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 452 · prototype

```
MeasureUnit * MeasureUnit::createSquareKilometer(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of area: square-kilometer.
Caller owns returned value and must free it.
Also see {@link #getSquareKilometer()}.
@param status ICU error code.
@stable ICU 53
```

<a id="sym-1825090"></a>

## MeasureUnit::getSquareKilometer

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 460 · prototype

```
MeasureUnit MeasureUnit::getSquareKilometer()
```

Комментарий исходника

```
Returns by value, unit of area: square-kilometer.
Also see {@link #createSquareKilometer()}.
@draft ICU 64
```

<a id="sym-1825091"></a>

## MeasureUnit::createSquareMeter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 470 · prototype

```
MeasureUnit * MeasureUnit::createSquareMeter(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of area: square-meter.
Caller owns returned value and must free it.
Also see {@link #getSquareMeter()}.
@param status ICU error code.
@stable ICU 53
```

<a id="sym-1825092"></a>

## MeasureUnit::getSquareMeter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 478 · prototype

```
MeasureUnit MeasureUnit::getSquareMeter()
```

Комментарий исходника

```
Returns by value, unit of area: square-meter.
Also see {@link #createSquareMeter()}.
@draft ICU 64
```

<a id="sym-1825093"></a>

## MeasureUnit::createSquareMile

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 488 · prototype

```
MeasureUnit * MeasureUnit::createSquareMile(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of area: square-mile.
Caller owns returned value and must free it.
Also see {@link #getSquareMile()}.
@param status ICU error code.
@stable ICU 53
```

<a id="sym-1825094"></a>

## MeasureUnit::getSquareMile

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 496 · prototype

```
MeasureUnit MeasureUnit::getSquareMile()
```

Комментарий исходника

```
Returns by value, unit of area: square-mile.
Also see {@link #createSquareMile()}.
@draft ICU 64
```

<a id="sym-1825095"></a>

## MeasureUnit::createSquareYard

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 506 · prototype

```
MeasureUnit * MeasureUnit::createSquareYard(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of area: square-yard.
Caller owns returned value and must free it.
Also see {@link #getSquareYard()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825096"></a>

## MeasureUnit::getSquareYard

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 514 · prototype

```
MeasureUnit MeasureUnit::getSquareYard()
```

Комментарий исходника

```
Returns by value, unit of area: square-yard.
Also see {@link #createSquareYard()}.
@draft ICU 64
```

<a id="sym-1825097"></a>

## MeasureUnit::createKarat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 524 · prototype

```
MeasureUnit * MeasureUnit::createKarat(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of concentr: karat.
Caller owns returned value and must free it.
Also see {@link #getKarat()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825098"></a>

## MeasureUnit::getKarat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 532 · prototype

```
MeasureUnit MeasureUnit::getKarat()
```

Комментарий исходника

```
Returns by value, unit of concentr: karat.
Also see {@link #createKarat()}.
@draft ICU 64
```

<a id="sym-1825099"></a>

## MeasureUnit::createMilligramPerDeciliter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 542 · prototype

```
MeasureUnit * MeasureUnit::createMilligramPerDeciliter(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of concentr: milligram-per-deciliter.
Caller owns returned value and must free it.
Also see {@link #getMilligramPerDeciliter()}.
@param status ICU error code.
@stable ICU 57
```

<a id="sym-1825100"></a>

## MeasureUnit::getMilligramPerDeciliter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 550 · prototype

```
MeasureUnit MeasureUnit::getMilligramPerDeciliter()
```

Комментарий исходника

```
Returns by value, unit of concentr: milligram-per-deciliter.
Also see {@link #createMilligramPerDeciliter()}.
@draft ICU 64
```

<a id="sym-1825101"></a>

## MeasureUnit::createMillimolePerLiter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 560 · prototype

```
MeasureUnit * MeasureUnit::createMillimolePerLiter(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of concentr: millimole-per-liter.
Caller owns returned value and must free it.
Also see {@link #getMillimolePerLiter()}.
@param status ICU error code.
@stable ICU 57
```

<a id="sym-1825102"></a>

## MeasureUnit::getMillimolePerLiter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 568 · prototype

```
MeasureUnit MeasureUnit::getMillimolePerLiter()
```

Комментарий исходника

```
Returns by value, unit of concentr: millimole-per-liter.
Also see {@link #createMillimolePerLiter()}.
@draft ICU 64
```

<a id="sym-1825103"></a>

## MeasureUnit::createMole

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 579 · prototype

```
MeasureUnit * MeasureUnit::createMole(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of concentr: mole.
Caller owns returned value and must free it.
Also see {@link #getMole()}.
@param status ICU error code.
@draft ICU 64
```

<a id="sym-1825104"></a>

## MeasureUnit::getMole

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 586 · prototype

```
MeasureUnit MeasureUnit::getMole()
```

Комментарий исходника

```
Returns by value, unit of concentr: mole.
Also see {@link #createMole()}.
@draft ICU 64
```

<a id="sym-1825105"></a>

## MeasureUnit::createPartPerMillion

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 596 · prototype

```
MeasureUnit * MeasureUnit::createPartPerMillion(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of concentr: part-per-million.
Caller owns returned value and must free it.
Also see {@link #getPartPerMillion()}.
@param status ICU error code.
@stable ICU 57
```

<a id="sym-1825106"></a>

## MeasureUnit::getPartPerMillion

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 604 · prototype

```
MeasureUnit MeasureUnit::getPartPerMillion()
```

Комментарий исходника

```
Returns by value, unit of concentr: part-per-million.
Also see {@link #createPartPerMillion()}.
@draft ICU 64
```

<a id="sym-1825107"></a>

## MeasureUnit::createPercent

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 615 · prototype

```
MeasureUnit * MeasureUnit::createPercent(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of concentr: percent.
Caller owns returned value and must free it.
Also see {@link #getPercent()}.
@param status ICU error code.
@draft ICU 63
```

<a id="sym-1825108"></a>

## MeasureUnit::getPercent

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 624 · prototype

```
MeasureUnit MeasureUnit::getPercent()
```

Комментарий исходника

```
Returns by value, unit of concentr: percent.
Also see {@link #createPercent()}.
@draft ICU 64
```

<a id="sym-1825109"></a>

## MeasureUnit::createPermille

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 635 · prototype

```
MeasureUnit * MeasureUnit::createPermille(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of concentr: permille.
Caller owns returned value and must free it.
Also see {@link #getPermille()}.
@param status ICU error code.
@draft ICU 63
```

<a id="sym-1825110"></a>

## MeasureUnit::getPermille

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 644 · prototype

```
MeasureUnit MeasureUnit::getPermille()
```

Комментарий исходника

```
Returns by value, unit of concentr: permille.
Also see {@link #createPermille()}.
@draft ICU 64
```

<a id="sym-1825111"></a>

## MeasureUnit::createPermyriad

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 655 · prototype

```
MeasureUnit * MeasureUnit::createPermyriad(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of concentr: permyriad.
Caller owns returned value and must free it.
Also see {@link #getPermyriad()}.
@param status ICU error code.
@draft ICU 64
```

<a id="sym-1825112"></a>

## MeasureUnit::getPermyriad

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 662 · prototype

```
MeasureUnit MeasureUnit::getPermyriad()
```

Комментарий исходника

```
Returns by value, unit of concentr: permyriad.
Also see {@link #createPermyriad()}.
@draft ICU 64
```

<a id="sym-1825113"></a>

## MeasureUnit::createLiterPer100Kilometers

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 672 · prototype

```
MeasureUnit * MeasureUnit::createLiterPer100Kilometers(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of consumption: liter-per-100kilometers.
Caller owns returned value and must free it.
Also see {@link #getLiterPer100Kilometers()}.
@param status ICU error code.
@stable ICU 56
```

<a id="sym-1825114"></a>

## MeasureUnit::getLiterPer100Kilometers

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 680 · prototype

```
MeasureUnit MeasureUnit::getLiterPer100Kilometers()
```

Комментарий исходника

```
Returns by value, unit of consumption: liter-per-100kilometers.
Also see {@link #createLiterPer100Kilometers()}.
@draft ICU 64
```

<a id="sym-1825115"></a>

## MeasureUnit::createLiterPerKilometer

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 690 · prototype

```
MeasureUnit * MeasureUnit::createLiterPerKilometer(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of consumption: liter-per-kilometer.
Caller owns returned value and must free it.
Also see {@link #getLiterPerKilometer()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825116"></a>

## MeasureUnit::getLiterPerKilometer

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 698 · prototype

```
MeasureUnit MeasureUnit::getLiterPerKilometer()
```

Комментарий исходника

```
Returns by value, unit of consumption: liter-per-kilometer.
Also see {@link #createLiterPerKilometer()}.
@draft ICU 64
```

<a id="sym-1825117"></a>

## MeasureUnit::createMilePerGallon

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 708 · prototype

```
MeasureUnit * MeasureUnit::createMilePerGallon(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of consumption: mile-per-gallon.
Caller owns returned value and must free it.
Also see {@link #getMilePerGallon()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825118"></a>

## MeasureUnit::getMilePerGallon

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 716 · prototype

```
MeasureUnit MeasureUnit::getMilePerGallon()
```

Комментарий исходника

```
Returns by value, unit of consumption: mile-per-gallon.
Also see {@link #createMilePerGallon()}.
@draft ICU 64
```

<a id="sym-1825119"></a>

## MeasureUnit::createMilePerGallonImperial

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 726 · prototype

```
MeasureUnit * MeasureUnit::createMilePerGallonImperial(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of consumption: mile-per-gallon-imperial.
Caller owns returned value and must free it.
Also see {@link #getMilePerGallonImperial()}.
@param status ICU error code.
@stable ICU 57
```

<a id="sym-1825120"></a>

## MeasureUnit::getMilePerGallonImperial

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 734 · prototype

```
MeasureUnit MeasureUnit::getMilePerGallonImperial()
```

Комментарий исходника

```
Returns by value, unit of consumption: mile-per-gallon-imperial.
Also see {@link #createMilePerGallonImperial()}.
@draft ICU 64
```

<a id="sym-1825121"></a>

## MeasureUnit::createBit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 744 · prototype

```
MeasureUnit * MeasureUnit::createBit(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of digital: bit.
Caller owns returned value and must free it.
Also see {@link #getBit()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825122"></a>

## MeasureUnit::getBit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 752 · prototype

```
MeasureUnit MeasureUnit::getBit()
```

Комментарий исходника

```
Returns by value, unit of digital: bit.
Also see {@link #createBit()}.
@draft ICU 64
```

<a id="sym-1825123"></a>

## MeasureUnit::createByte

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 762 · prototype

```
MeasureUnit * MeasureUnit::createByte(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of digital: byte.
Caller owns returned value and must free it.
Also see {@link #getByte()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825124"></a>

## MeasureUnit::getByte

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 770 · prototype

```
MeasureUnit MeasureUnit::getByte()
```

Комментарий исходника

```
Returns by value, unit of digital: byte.
Also see {@link #createByte()}.
@draft ICU 64
```

<a id="sym-1825125"></a>

## MeasureUnit::createGigabit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 780 · prototype

```
MeasureUnit * MeasureUnit::createGigabit(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of digital: gigabit.
Caller owns returned value and must free it.
Also see {@link #getGigabit()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825126"></a>

## MeasureUnit::getGigabit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 788 · prototype

```
MeasureUnit MeasureUnit::getGigabit()
```

Комментарий исходника

```
Returns by value, unit of digital: gigabit.
Also see {@link #createGigabit()}.
@draft ICU 64
```

<a id="sym-1825127"></a>

## MeasureUnit::createGigabyte

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 798 · prototype

```
MeasureUnit * MeasureUnit::createGigabyte(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of digital: gigabyte.
Caller owns returned value and must free it.
Also see {@link #getGigabyte()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825128"></a>

## MeasureUnit::getGigabyte

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 806 · prototype

```
MeasureUnit MeasureUnit::getGigabyte()
```

Комментарий исходника

```
Returns by value, unit of digital: gigabyte.
Also see {@link #createGigabyte()}.
@draft ICU 64
```

<a id="sym-1825129"></a>

## MeasureUnit::createKilobit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 816 · prototype

```
MeasureUnit * MeasureUnit::createKilobit(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of digital: kilobit.
Caller owns returned value and must free it.
Also see {@link #getKilobit()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825130"></a>

## MeasureUnit::getKilobit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 824 · prototype

```
MeasureUnit MeasureUnit::getKilobit()
```

Комментарий исходника

```
Returns by value, unit of digital: kilobit.
Also see {@link #createKilobit()}.
@draft ICU 64
```

<a id="sym-1825131"></a>

## MeasureUnit::createKilobyte

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 834 · prototype

```
MeasureUnit * MeasureUnit::createKilobyte(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of digital: kilobyte.
Caller owns returned value and must free it.
Also see {@link #getKilobyte()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825132"></a>

## MeasureUnit::getKilobyte

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 842 · prototype

```
MeasureUnit MeasureUnit::getKilobyte()
```

Комментарий исходника

```
Returns by value, unit of digital: kilobyte.
Also see {@link #createKilobyte()}.
@draft ICU 64
```

<a id="sym-1825133"></a>

## MeasureUnit::createMegabit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 852 · prototype

```
MeasureUnit * MeasureUnit::createMegabit(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of digital: megabit.
Caller owns returned value and must free it.
Also see {@link #getMegabit()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825134"></a>

## MeasureUnit::getMegabit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 860 · prototype

```
MeasureUnit MeasureUnit::getMegabit()
```

Комментарий исходника

```
Returns by value, unit of digital: megabit.
Also see {@link #createMegabit()}.
@draft ICU 64
```

<a id="sym-1825135"></a>

## MeasureUnit::createMegabyte

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 870 · prototype

```
MeasureUnit * MeasureUnit::createMegabyte(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of digital: megabyte.
Caller owns returned value and must free it.
Also see {@link #getMegabyte()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825136"></a>

## MeasureUnit::getMegabyte

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 878 · prototype

```
MeasureUnit MeasureUnit::getMegabyte()
```

Комментарий исходника

```
Returns by value, unit of digital: megabyte.
Also see {@link #createMegabyte()}.
@draft ICU 64
```

<a id="sym-1825137"></a>

## MeasureUnit::createPetabyte

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 889 · prototype

```
MeasureUnit * MeasureUnit::createPetabyte(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of digital: petabyte.
Caller owns returned value and must free it.
Also see {@link #getPetabyte()}.
@param status ICU error code.
@draft ICU 63
```

<a id="sym-1825138"></a>

## MeasureUnit::getPetabyte

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 898 · prototype

```
MeasureUnit MeasureUnit::getPetabyte()
```

Комментарий исходника

```
Returns by value, unit of digital: petabyte.
Also see {@link #createPetabyte()}.
@draft ICU 64
```

<a id="sym-1825139"></a>

## MeasureUnit::createTerabit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 908 · prototype

```
MeasureUnit * MeasureUnit::createTerabit(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of digital: terabit.
Caller owns returned value and must free it.
Also see {@link #getTerabit()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825140"></a>

## MeasureUnit::getTerabit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 916 · prototype

```
MeasureUnit MeasureUnit::getTerabit()
```

Комментарий исходника

```
Returns by value, unit of digital: terabit.
Also see {@link #createTerabit()}.
@draft ICU 64
```

<a id="sym-1825141"></a>

## MeasureUnit::createTerabyte

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 926 · prototype

```
MeasureUnit * MeasureUnit::createTerabyte(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of digital: terabyte.
Caller owns returned value and must free it.
Also see {@link #getTerabyte()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825142"></a>

## MeasureUnit::getTerabyte

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 934 · prototype

```
MeasureUnit MeasureUnit::getTerabyte()
```

Комментарий исходника

```
Returns by value, unit of digital: terabyte.
Also see {@link #createTerabyte()}.
@draft ICU 64
```

<a id="sym-1825143"></a>

## MeasureUnit::createCentury

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 944 · prototype

```
MeasureUnit * MeasureUnit::createCentury(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of duration: century.
Caller owns returned value and must free it.
Also see {@link #getCentury()}.
@param status ICU error code.
@stable ICU 56
```

<a id="sym-1825144"></a>

## MeasureUnit::getCentury

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 952 · prototype

```
MeasureUnit MeasureUnit::getCentury()
```

Комментарий исходника

```
Returns by value, unit of duration: century.
Also see {@link #createCentury()}.
@draft ICU 64
```

<a id="sym-1825145"></a>

## MeasureUnit::createDay

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 962 · prototype

```
MeasureUnit * MeasureUnit::createDay(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of duration: day.
Caller owns returned value and must free it.
Also see {@link #getDay()}.
@param status ICU error code.
@stable ICU 53
```

<a id="sym-1825146"></a>

## MeasureUnit::getDay

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 970 · prototype

```
MeasureUnit MeasureUnit::getDay()
```

Комментарий исходника

```
Returns by value, unit of duration: day.
Also see {@link #createDay()}.
@draft ICU 64
```

<a id="sym-1825147"></a>

## MeasureUnit::createDayPerson

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 981 · prototype

```
MeasureUnit * MeasureUnit::createDayPerson(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of duration: day-person.
Caller owns returned value and must free it.
Also see {@link #getDayPerson()}.
@param status ICU error code.
@draft ICU 64
```

<a id="sym-1825148"></a>

## MeasureUnit::getDayPerson

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 990 · prototype

```
MeasureUnit MeasureUnit::getDayPerson()
```

Комментарий исходника

```
Returns by value, unit of duration: day-person.
Also see {@link #createDayPerson()}.
@draft ICU 64
```

<a id="sym-1825149"></a>

## MeasureUnit::createHour

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1000 · prototype

```
MeasureUnit * MeasureUnit::createHour(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of duration: hour.
Caller owns returned value and must free it.
Also see {@link #getHour()}.
@param status ICU error code.
@stable ICU 53
```

<a id="sym-1825150"></a>

## MeasureUnit::getHour

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1008 · prototype

```
MeasureUnit MeasureUnit::getHour()
```

Комментарий исходника

```
Returns by value, unit of duration: hour.
Also see {@link #createHour()}.
@draft ICU 64
```

<a id="sym-1825151"></a>

## MeasureUnit::createMicrosecond

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1018 · prototype

```
MeasureUnit * MeasureUnit::createMicrosecond(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of duration: microsecond.
Caller owns returned value and must free it.
Also see {@link #getMicrosecond()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825152"></a>

## MeasureUnit::getMicrosecond

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1026 · prototype

```
MeasureUnit MeasureUnit::getMicrosecond()
```

Комментарий исходника

```
Returns by value, unit of duration: microsecond.
Also see {@link #createMicrosecond()}.
@draft ICU 64
```

<a id="sym-1825153"></a>

## MeasureUnit::createMillisecond

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1036 · prototype

```
MeasureUnit * MeasureUnit::createMillisecond(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of duration: millisecond.
Caller owns returned value and must free it.
Also see {@link #getMillisecond()}.
@param status ICU error code.
@stable ICU 53
```

<a id="sym-1825154"></a>

## MeasureUnit::getMillisecond

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1044 · prototype

```
MeasureUnit MeasureUnit::getMillisecond()
```

Комментарий исходника

```
Returns by value, unit of duration: millisecond.
Also see {@link #createMillisecond()}.
@draft ICU 64
```

<a id="sym-1825155"></a>

## MeasureUnit::createMinute

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1054 · prototype

```
MeasureUnit * MeasureUnit::createMinute(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of duration: minute.
Caller owns returned value and must free it.
Also see {@link #getMinute()}.
@param status ICU error code.
@stable ICU 53
```

<a id="sym-1825156"></a>

## MeasureUnit::getMinute

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1062 · prototype

```
MeasureUnit MeasureUnit::getMinute()
```

Комментарий исходника

```
Returns by value, unit of duration: minute.
Also see {@link #createMinute()}.
@draft ICU 64
```

<a id="sym-1825157"></a>

## MeasureUnit::createMonth

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1072 · prototype

```
MeasureUnit * MeasureUnit::createMonth(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of duration: month.
Caller owns returned value and must free it.
Also see {@link #getMonth()}.
@param status ICU error code.
@stable ICU 53
```

<a id="sym-1825158"></a>

## MeasureUnit::getMonth

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1080 · prototype

```
MeasureUnit MeasureUnit::getMonth()
```

Комментарий исходника

```
Returns by value, unit of duration: month.
Also see {@link #createMonth()}.
@draft ICU 64
```

<a id="sym-1825159"></a>

## MeasureUnit::createMonthPerson

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1091 · prototype

```
MeasureUnit * MeasureUnit::createMonthPerson(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of duration: month-person.
Caller owns returned value and must free it.
Also see {@link #getMonthPerson()}.
@param status ICU error code.
@draft ICU 64
```

<a id="sym-1825160"></a>

## MeasureUnit::getMonthPerson

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1100 · prototype

```
MeasureUnit MeasureUnit::getMonthPerson()
```

Комментарий исходника

```
Returns by value, unit of duration: month-person.
Also see {@link #createMonthPerson()}.
@draft ICU 64
```

<a id="sym-1825161"></a>

## MeasureUnit::createNanosecond

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1110 · prototype

```
MeasureUnit * MeasureUnit::createNanosecond(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of duration: nanosecond.
Caller owns returned value and must free it.
Also see {@link #getNanosecond()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825162"></a>

## MeasureUnit::getNanosecond

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1118 · prototype

```
MeasureUnit MeasureUnit::getNanosecond()
```

Комментарий исходника

```
Returns by value, unit of duration: nanosecond.
Also see {@link #createNanosecond()}.
@draft ICU 64
```

<a id="sym-1825163"></a>

## MeasureUnit::createSecond

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1128 · prototype

```
MeasureUnit * MeasureUnit::createSecond(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of duration: second.
Caller owns returned value and must free it.
Also see {@link #getSecond()}.
@param status ICU error code.
@stable ICU 53
```

<a id="sym-1825164"></a>

## MeasureUnit::getSecond

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1136 · prototype

```
MeasureUnit MeasureUnit::getSecond()
```

Комментарий исходника

```
Returns by value, unit of duration: second.
Also see {@link #createSecond()}.
@draft ICU 64
```

<a id="sym-1825165"></a>

## MeasureUnit::createWeek

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1146 · prototype

```
MeasureUnit * MeasureUnit::createWeek(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of duration: week.
Caller owns returned value and must free it.
Also see {@link #getWeek()}.
@param status ICU error code.
@stable ICU 53
```

<a id="sym-1825166"></a>

## MeasureUnit::getWeek

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1154 · prototype

```
MeasureUnit MeasureUnit::getWeek()
```

Комментарий исходника

```
Returns by value, unit of duration: week.
Also see {@link #createWeek()}.
@draft ICU 64
```

<a id="sym-1825167"></a>

## MeasureUnit::createWeekPerson

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1165 · prototype

```
MeasureUnit * MeasureUnit::createWeekPerson(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of duration: week-person.
Caller owns returned value and must free it.
Also see {@link #getWeekPerson()}.
@param status ICU error code.
@draft ICU 64
```

<a id="sym-1825168"></a>

## MeasureUnit::getWeekPerson

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1174 · prototype

```
MeasureUnit MeasureUnit::getWeekPerson()
```

Комментарий исходника

```
Returns by value, unit of duration: week-person.
Also see {@link #createWeekPerson()}.
@draft ICU 64
```

<a id="sym-1825169"></a>

## MeasureUnit::createYear

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1184 · prototype

```
MeasureUnit * MeasureUnit::createYear(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of duration: year.
Caller owns returned value and must free it.
Also see {@link #getYear()}.
@param status ICU error code.
@stable ICU 53
```

<a id="sym-1825170"></a>

## MeasureUnit::getYear

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1192 · prototype

```
MeasureUnit MeasureUnit::getYear()
```

Комментарий исходника

```
Returns by value, unit of duration: year.
Also see {@link #createYear()}.
@draft ICU 64
```

<a id="sym-1825171"></a>

## MeasureUnit::createYearPerson

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1203 · prototype

```
MeasureUnit * MeasureUnit::createYearPerson(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of duration: year-person.
Caller owns returned value and must free it.
Also see {@link #getYearPerson()}.
@param status ICU error code.
@draft ICU 64
```

<a id="sym-1825172"></a>

## MeasureUnit::getYearPerson

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1212 · prototype

```
MeasureUnit MeasureUnit::getYearPerson()
```

Комментарий исходника

```
Returns by value, unit of duration: year-person.
Also see {@link #createYearPerson()}.
@draft ICU 64
```

<a id="sym-1825173"></a>

## MeasureUnit::createAmpere

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1222 · prototype

```
MeasureUnit * MeasureUnit::createAmpere(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of electric: ampere.
Caller owns returned value and must free it.
Also see {@link #getAmpere()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825174"></a>

## MeasureUnit::getAmpere

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1230 · prototype

```
MeasureUnit MeasureUnit::getAmpere()
```

Комментарий исходника

```
Returns by value, unit of electric: ampere.
Also see {@link #createAmpere()}.
@draft ICU 64
```

<a id="sym-1825175"></a>

## MeasureUnit::createMilliampere

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1240 · prototype

```
MeasureUnit * MeasureUnit::createMilliampere(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of electric: milliampere.
Caller owns returned value and must free it.
Also see {@link #getMilliampere()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825176"></a>

## MeasureUnit::getMilliampere

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1248 · prototype

```
MeasureUnit MeasureUnit::getMilliampere()
```

Комментарий исходника

```
Returns by value, unit of electric: milliampere.
Also see {@link #createMilliampere()}.
@draft ICU 64
```

<a id="sym-1825177"></a>

## MeasureUnit::createOhm

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1258 · prototype

```
MeasureUnit * MeasureUnit::createOhm(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of electric: ohm.
Caller owns returned value and must free it.
Also see {@link #getOhm()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825178"></a>

## MeasureUnit::getOhm

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1266 · prototype

```
MeasureUnit MeasureUnit::getOhm()
```

Комментарий исходника

```
Returns by value, unit of electric: ohm.
Also see {@link #createOhm()}.
@draft ICU 64
```

<a id="sym-1825179"></a>

## MeasureUnit::createVolt

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1276 · prototype

```
MeasureUnit * MeasureUnit::createVolt(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of electric: volt.
Caller owns returned value and must free it.
Also see {@link #getVolt()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825180"></a>

## MeasureUnit::getVolt

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1284 · prototype

```
MeasureUnit MeasureUnit::getVolt()
```

Комментарий исходника

```
Returns by value, unit of electric: volt.
Also see {@link #createVolt()}.
@draft ICU 64
```

<a id="sym-1825181"></a>

## MeasureUnit::createBritishThermalUnit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1295 · prototype

```
MeasureUnit * MeasureUnit::createBritishThermalUnit(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of energy: british-thermal-unit.
Caller owns returned value and must free it.
Also see {@link #getBritishThermalUnit()}.
@param status ICU error code.
@draft ICU 64
```

<a id="sym-1825182"></a>

## MeasureUnit::getBritishThermalUnit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1302 · prototype

```
MeasureUnit MeasureUnit::getBritishThermalUnit()
```

Комментарий исходника

```
Returns by value, unit of energy: british-thermal-unit.
Also see {@link #createBritishThermalUnit()}.
@draft ICU 64
```

<a id="sym-1825183"></a>

## MeasureUnit::createCalorie

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1312 · prototype

```
MeasureUnit * MeasureUnit::createCalorie(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of energy: calorie.
Caller owns returned value and must free it.
Also see {@link #getCalorie()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825184"></a>

## MeasureUnit::getCalorie

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1320 · prototype

```
MeasureUnit MeasureUnit::getCalorie()
```

Комментарий исходника

```
Returns by value, unit of energy: calorie.
Also see {@link #createCalorie()}.
@draft ICU 64
```

<a id="sym-1825185"></a>

## MeasureUnit::createElectronvolt

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1331 · prototype

```
MeasureUnit * MeasureUnit::createElectronvolt(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of energy: electronvolt.
Caller owns returned value and must free it.
Also see {@link #getElectronvolt()}.
@param status ICU error code.
@draft ICU 64
```

<a id="sym-1825186"></a>

## MeasureUnit::getElectronvolt

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1338 · prototype

```
MeasureUnit MeasureUnit::getElectronvolt()
```

Комментарий исходника

```
Returns by value, unit of energy: electronvolt.
Also see {@link #createElectronvolt()}.
@draft ICU 64
```

<a id="sym-1825187"></a>

## MeasureUnit::createFoodcalorie

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1348 · prototype

```
MeasureUnit * MeasureUnit::createFoodcalorie(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of energy: foodcalorie.
Caller owns returned value and must free it.
Also see {@link #getFoodcalorie()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825188"></a>

## MeasureUnit::getFoodcalorie

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1356 · prototype

```
MeasureUnit MeasureUnit::getFoodcalorie()
```

Комментарий исходника

```
Returns by value, unit of energy: foodcalorie.
Also see {@link #createFoodcalorie()}.
@draft ICU 64
```

<a id="sym-1825189"></a>

## MeasureUnit::createJoule

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1366 · prototype

```
MeasureUnit * MeasureUnit::createJoule(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of energy: joule.
Caller owns returned value and must free it.
Also see {@link #getJoule()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825190"></a>

## MeasureUnit::getJoule

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1374 · prototype

```
MeasureUnit MeasureUnit::getJoule()
```

Комментарий исходника

```
Returns by value, unit of energy: joule.
Also see {@link #createJoule()}.
@draft ICU 64
```

<a id="sym-1825191"></a>

## MeasureUnit::createKilocalorie

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1384 · prototype

```
MeasureUnit * MeasureUnit::createKilocalorie(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of energy: kilocalorie.
Caller owns returned value and must free it.
Also see {@link #getKilocalorie()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825192"></a>

## MeasureUnit::getKilocalorie

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1392 · prototype

```
MeasureUnit MeasureUnit::getKilocalorie()
```

Комментарий исходника

```
Returns by value, unit of energy: kilocalorie.
Also see {@link #createKilocalorie()}.
@draft ICU 64
```

<a id="sym-1825193"></a>

## MeasureUnit::createKilojoule

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1402 · prototype

```
MeasureUnit * MeasureUnit::createKilojoule(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of energy: kilojoule.
Caller owns returned value and must free it.
Also see {@link #getKilojoule()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825194"></a>

## MeasureUnit::getKilojoule

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1410 · prototype

```
MeasureUnit MeasureUnit::getKilojoule()
```

Комментарий исходника

```
Returns by value, unit of energy: kilojoule.
Also see {@link #createKilojoule()}.
@draft ICU 64
```

<a id="sym-1825195"></a>

## MeasureUnit::createKilowattHour

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1420 · prototype

```
MeasureUnit * MeasureUnit::createKilowattHour(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of energy: kilowatt-hour.
Caller owns returned value and must free it.
Also see {@link #getKilowattHour()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825196"></a>

## MeasureUnit::getKilowattHour

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1428 · prototype

```
MeasureUnit MeasureUnit::getKilowattHour()
```

Комментарий исходника

```
Returns by value, unit of energy: kilowatt-hour.
Also see {@link #createKilowattHour()}.
@draft ICU 64
```

<a id="sym-1825197"></a>

## MeasureUnit::createNewton

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1439 · prototype

```
MeasureUnit * MeasureUnit::createNewton(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of force: newton.
Caller owns returned value and must free it.
Also see {@link #getNewton()}.
@param status ICU error code.
@draft ICU 64
```

<a id="sym-1825198"></a>

## MeasureUnit::getNewton

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1446 · prototype

```
MeasureUnit MeasureUnit::getNewton()
```

Комментарий исходника

```
Returns by value, unit of force: newton.
Also see {@link #createNewton()}.
@draft ICU 64
```

<a id="sym-1825199"></a>

## MeasureUnit::createPoundForce

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1457 · prototype

```
MeasureUnit * MeasureUnit::createPoundForce(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of force: pound-force.
Caller owns returned value and must free it.
Also see {@link #getPoundForce()}.
@param status ICU error code.
@draft ICU 64
```

<a id="sym-1825200"></a>

## MeasureUnit::getPoundForce

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1464 · prototype

```
MeasureUnit MeasureUnit::getPoundForce()
```

Комментарий исходника

```
Returns by value, unit of force: pound-force.
Also see {@link #createPoundForce()}.
@draft ICU 64
```

<a id="sym-1825201"></a>

## MeasureUnit::createGigahertz

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1474 · prototype

```
MeasureUnit * MeasureUnit::createGigahertz(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of frequency: gigahertz.
Caller owns returned value and must free it.
Also see {@link #getGigahertz()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825202"></a>

## MeasureUnit::getGigahertz

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1482 · prototype

```
MeasureUnit MeasureUnit::getGigahertz()
```

Комментарий исходника

```
Returns by value, unit of frequency: gigahertz.
Also see {@link #createGigahertz()}.
@draft ICU 64
```

<a id="sym-1825203"></a>

## MeasureUnit::createHertz

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1492 · prototype

```
MeasureUnit * MeasureUnit::createHertz(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of frequency: hertz.
Caller owns returned value and must free it.
Also see {@link #getHertz()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825204"></a>

## MeasureUnit::getHertz

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1500 · prototype

```
MeasureUnit MeasureUnit::getHertz()
```

Комментарий исходника

```
Returns by value, unit of frequency: hertz.
Also see {@link #createHertz()}.
@draft ICU 64
```

<a id="sym-1825205"></a>

## MeasureUnit::createKilohertz

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1510 · prototype

```
MeasureUnit * MeasureUnit::createKilohertz(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of frequency: kilohertz.
Caller owns returned value and must free it.
Also see {@link #getKilohertz()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825206"></a>

## MeasureUnit::getKilohertz

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1518 · prototype

```
MeasureUnit MeasureUnit::getKilohertz()
```

Комментарий исходника

```
Returns by value, unit of frequency: kilohertz.
Also see {@link #createKilohertz()}.
@draft ICU 64
```

<a id="sym-1825207"></a>

## MeasureUnit::createMegahertz

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1528 · prototype

```
MeasureUnit * MeasureUnit::createMegahertz(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of frequency: megahertz.
Caller owns returned value and must free it.
Also see {@link #getMegahertz()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825208"></a>

## MeasureUnit::getMegahertz

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1536 · prototype

```
MeasureUnit MeasureUnit::getMegahertz()
```

Комментарий исходника

```
Returns by value, unit of frequency: megahertz.
Also see {@link #createMegahertz()}.
@draft ICU 64
```

<a id="sym-1825209"></a>

## MeasureUnit::createAstronomicalUnit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1546 · prototype

```
MeasureUnit * MeasureUnit::createAstronomicalUnit(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of length: astronomical-unit.
Caller owns returned value and must free it.
Also see {@link #getAstronomicalUnit()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825210"></a>

## MeasureUnit::getAstronomicalUnit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1554 · prototype

```
MeasureUnit MeasureUnit::getAstronomicalUnit()
```

Комментарий исходника

```
Returns by value, unit of length: astronomical-unit.
Also see {@link #createAstronomicalUnit()}.
@draft ICU 64
```

<a id="sym-1825211"></a>

## MeasureUnit::createCentimeter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1564 · prototype

```
MeasureUnit * MeasureUnit::createCentimeter(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of length: centimeter.
Caller owns returned value and must free it.
Also see {@link #getCentimeter()}.
@param status ICU error code.
@stable ICU 53
```

<a id="sym-1825212"></a>

## MeasureUnit::getCentimeter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1572 · prototype

```
MeasureUnit MeasureUnit::getCentimeter()
```

Комментарий исходника

```
Returns by value, unit of length: centimeter.
Also see {@link #createCentimeter()}.
@draft ICU 64
```

<a id="sym-1825213"></a>

## MeasureUnit::createDecimeter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1582 · prototype

```
MeasureUnit * MeasureUnit::createDecimeter(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of length: decimeter.
Caller owns returned value and must free it.
Also see {@link #getDecimeter()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825214"></a>

## MeasureUnit::getDecimeter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1590 · prototype

```
MeasureUnit MeasureUnit::getDecimeter()
```

Комментарий исходника

```
Returns by value, unit of length: decimeter.
Also see {@link #createDecimeter()}.
@draft ICU 64
```

<a id="sym-1825215"></a>

## MeasureUnit::createFathom

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1600 · prototype

```
MeasureUnit * MeasureUnit::createFathom(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of length: fathom.
Caller owns returned value and must free it.
Also see {@link #getFathom()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825216"></a>

## MeasureUnit::getFathom

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1608 · prototype

```
MeasureUnit MeasureUnit::getFathom()
```

Комментарий исходника

```
Returns by value, unit of length: fathom.
Also see {@link #createFathom()}.
@draft ICU 64
```

<a id="sym-1825217"></a>

## MeasureUnit::createFoot

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1618 · prototype

```
MeasureUnit * MeasureUnit::createFoot(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of length: foot.
Caller owns returned value and must free it.
Also see {@link #getFoot()}.
@param status ICU error code.
@stable ICU 53
```

<a id="sym-1825218"></a>

## MeasureUnit::getFoot

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1626 · prototype

```
MeasureUnit MeasureUnit::getFoot()
```

Комментарий исходника

```
Returns by value, unit of length: foot.
Also see {@link #createFoot()}.
@draft ICU 64
```

<a id="sym-1825219"></a>

## MeasureUnit::createFurlong

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1636 · prototype

```
MeasureUnit * MeasureUnit::createFurlong(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of length: furlong.
Caller owns returned value and must free it.
Also see {@link #getFurlong()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825220"></a>

## MeasureUnit::getFurlong

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1644 · prototype

```
MeasureUnit MeasureUnit::getFurlong()
```

Комментарий исходника

```
Returns by value, unit of length: furlong.
Also see {@link #createFurlong()}.
@draft ICU 64
```

<a id="sym-1825221"></a>

## MeasureUnit::createInch

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1654 · prototype

```
MeasureUnit * MeasureUnit::createInch(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of length: inch.
Caller owns returned value and must free it.
Also see {@link #getInch()}.
@param status ICU error code.
@stable ICU 53
```

<a id="sym-1825222"></a>

## MeasureUnit::getInch

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1662 · prototype

```
MeasureUnit MeasureUnit::getInch()
```

Комментарий исходника

```
Returns by value, unit of length: inch.
Also see {@link #createInch()}.
@draft ICU 64
```

<a id="sym-1825223"></a>

## MeasureUnit::createKilometer

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1672 · prototype

```
MeasureUnit * MeasureUnit::createKilometer(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of length: kilometer.
Caller owns returned value and must free it.
Also see {@link #getKilometer()}.
@param status ICU error code.
@stable ICU 53
```

<a id="sym-1825224"></a>

## MeasureUnit::getKilometer

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1680 · prototype

```
MeasureUnit MeasureUnit::getKilometer()
```

Комментарий исходника

```
Returns by value, unit of length: kilometer.
Also see {@link #createKilometer()}.
@draft ICU 64
```

<a id="sym-1825225"></a>

## MeasureUnit::createLightYear

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1690 · prototype

```
MeasureUnit * MeasureUnit::createLightYear(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of length: light-year.
Caller owns returned value and must free it.
Also see {@link #getLightYear()}.
@param status ICU error code.
@stable ICU 53
```

<a id="sym-1825226"></a>

## MeasureUnit::getLightYear

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1698 · prototype

```
MeasureUnit MeasureUnit::getLightYear()
```

Комментарий исходника

```
Returns by value, unit of length: light-year.
Also see {@link #createLightYear()}.
@draft ICU 64
```

<a id="sym-1825227"></a>

## MeasureUnit::createMeter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1708 · prototype

```
MeasureUnit * MeasureUnit::createMeter(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of length: meter.
Caller owns returned value and must free it.
Also see {@link #getMeter()}.
@param status ICU error code.
@stable ICU 53
```

<a id="sym-1825228"></a>

## MeasureUnit::getMeter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1716 · prototype

```
MeasureUnit MeasureUnit::getMeter()
```

Комментарий исходника

```
Returns by value, unit of length: meter.
Also see {@link #createMeter()}.
@draft ICU 64
```

<a id="sym-1825229"></a>

## MeasureUnit::createMicrometer

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1726 · prototype

```
MeasureUnit * MeasureUnit::createMicrometer(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of length: micrometer.
Caller owns returned value and must free it.
Also see {@link #getMicrometer()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825230"></a>

## MeasureUnit::getMicrometer

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1734 · prototype

```
MeasureUnit MeasureUnit::getMicrometer()
```

Комментарий исходника

```
Returns by value, unit of length: micrometer.
Also see {@link #createMicrometer()}.
@draft ICU 64
```

<a id="sym-1825231"></a>

## MeasureUnit::createMile

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1744 · prototype

```
MeasureUnit * MeasureUnit::createMile(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of length: mile.
Caller owns returned value and must free it.
Also see {@link #getMile()}.
@param status ICU error code.
@stable ICU 53
```

<a id="sym-1825232"></a>

## MeasureUnit::getMile

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1752 · prototype

```
MeasureUnit MeasureUnit::getMile()
```

Комментарий исходника

```
Returns by value, unit of length: mile.
Also see {@link #createMile()}.
@draft ICU 64
```

<a id="sym-1825233"></a>

## MeasureUnit::createMileScandinavian

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1762 · prototype

```
MeasureUnit * MeasureUnit::createMileScandinavian(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of length: mile-scandinavian.
Caller owns returned value and must free it.
Also see {@link #getMileScandinavian()}.
@param status ICU error code.
@stable ICU 56
```

<a id="sym-1825234"></a>

## MeasureUnit::getMileScandinavian

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1770 · prototype

```
MeasureUnit MeasureUnit::getMileScandinavian()
```

Комментарий исходника

```
Returns by value, unit of length: mile-scandinavian.
Also see {@link #createMileScandinavian()}.
@draft ICU 64
```

<a id="sym-1825235"></a>

## MeasureUnit::createMillimeter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1780 · prototype

```
MeasureUnit * MeasureUnit::createMillimeter(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of length: millimeter.
Caller owns returned value and must free it.
Also see {@link #getMillimeter()}.
@param status ICU error code.
@stable ICU 53
```

<a id="sym-1825236"></a>

## MeasureUnit::getMillimeter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1788 · prototype

```
MeasureUnit MeasureUnit::getMillimeter()
```

Комментарий исходника

```
Returns by value, unit of length: millimeter.
Also see {@link #createMillimeter()}.
@draft ICU 64
```

<a id="sym-1825237"></a>

## MeasureUnit::createNanometer

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1798 · prototype

```
MeasureUnit * MeasureUnit::createNanometer(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of length: nanometer.
Caller owns returned value and must free it.
Also see {@link #getNanometer()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825238"></a>

## MeasureUnit::getNanometer

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1806 · prototype

```
MeasureUnit MeasureUnit::getNanometer()
```

Комментарий исходника

```
Returns by value, unit of length: nanometer.
Also see {@link #createNanometer()}.
@draft ICU 64
```

<a id="sym-1825239"></a>

## MeasureUnit::createNauticalMile

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1816 · prototype

```
MeasureUnit * MeasureUnit::createNauticalMile(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of length: nautical-mile.
Caller owns returned value and must free it.
Also see {@link #getNauticalMile()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825240"></a>

## MeasureUnit::getNauticalMile

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1824 · prototype

```
MeasureUnit MeasureUnit::getNauticalMile()
```

Комментарий исходника

```
Returns by value, unit of length: nautical-mile.
Also see {@link #createNauticalMile()}.
@draft ICU 64
```

<a id="sym-1825241"></a>

## MeasureUnit::createParsec

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1834 · prototype

```
MeasureUnit * MeasureUnit::createParsec(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of length: parsec.
Caller owns returned value and must free it.
Also see {@link #getParsec()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825242"></a>

## MeasureUnit::getParsec

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1842 · prototype

```
MeasureUnit MeasureUnit::getParsec()
```

Комментарий исходника

```
Returns by value, unit of length: parsec.
Also see {@link #createParsec()}.
@draft ICU 64
```

<a id="sym-1825243"></a>

## MeasureUnit::createPicometer

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1852 · prototype

```
MeasureUnit * MeasureUnit::createPicometer(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of length: picometer.
Caller owns returned value and must free it.
Also see {@link #getPicometer()}.
@param status ICU error code.
@stable ICU 53
```

<a id="sym-1825244"></a>

## MeasureUnit::getPicometer

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1860 · prototype

```
MeasureUnit MeasureUnit::getPicometer()
```

Комментарий исходника

```
Returns by value, unit of length: picometer.
Also see {@link #createPicometer()}.
@draft ICU 64
```

<a id="sym-1825245"></a>

## MeasureUnit::createPoint

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1870 · prototype

```
MeasureUnit * MeasureUnit::createPoint(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of length: point.
Caller owns returned value and must free it.
Also see {@link #getPoint()}.
@param status ICU error code.
@stable ICU 59
```

<a id="sym-1825246"></a>

## MeasureUnit::getPoint

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1878 · prototype

```
MeasureUnit MeasureUnit::getPoint()
```

Комментарий исходника

```
Returns by value, unit of length: point.
Also see {@link #createPoint()}.
@draft ICU 64
```

<a id="sym-1825247"></a>

## MeasureUnit::createSolarRadius

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1889 · prototype

```
MeasureUnit * MeasureUnit::createSolarRadius(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of length: solar-radius.
Caller owns returned value and must free it.
Also see {@link #getSolarRadius()}.
@param status ICU error code.
@draft ICU 64
```

<a id="sym-1825248"></a>

## MeasureUnit::getSolarRadius

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1896 · prototype

```
MeasureUnit MeasureUnit::getSolarRadius()
```

Комментарий исходника

```
Returns by value, unit of length: solar-radius.
Also see {@link #createSolarRadius()}.
@draft ICU 64
```

<a id="sym-1825249"></a>

## MeasureUnit::createYard

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1906 · prototype

```
MeasureUnit * MeasureUnit::createYard(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of length: yard.
Caller owns returned value and must free it.
Also see {@link #getYard()}.
@param status ICU error code.
@stable ICU 53
```

<a id="sym-1825250"></a>

## MeasureUnit::getYard

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1914 · prototype

```
MeasureUnit MeasureUnit::getYard()
```

Комментарий исходника

```
Returns by value, unit of length: yard.
Also see {@link #createYard()}.
@draft ICU 64
```

<a id="sym-1825251"></a>

## MeasureUnit::createLux

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1924 · prototype

```
MeasureUnit * MeasureUnit::createLux(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of light: lux.
Caller owns returned value and must free it.
Also see {@link #getLux()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825252"></a>

## MeasureUnit::getLux

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1932 · prototype

```
MeasureUnit MeasureUnit::getLux()
```

Комментарий исходника

```
Returns by value, unit of light: lux.
Also see {@link #createLux()}.
@draft ICU 64
```

<a id="sym-1825253"></a>

## MeasureUnit::createSolarLuminosity

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1943 · prototype

```
MeasureUnit * MeasureUnit::createSolarLuminosity(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of light: solar-luminosity.
Caller owns returned value and must free it.
Also see {@link #getSolarLuminosity()}.
@param status ICU error code.
@draft ICU 64
```

<a id="sym-1825254"></a>

## MeasureUnit::getSolarLuminosity

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1950 · prototype

```
MeasureUnit MeasureUnit::getSolarLuminosity()
```

Комментарий исходника

```
Returns by value, unit of light: solar-luminosity.
Also see {@link #createSolarLuminosity()}.
@draft ICU 64
```

<a id="sym-1825255"></a>

## MeasureUnit::createCarat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1960 · prototype

```
MeasureUnit * MeasureUnit::createCarat(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of mass: carat.
Caller owns returned value and must free it.
Also see {@link #getCarat()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825256"></a>

## MeasureUnit::getCarat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1968 · prototype

```
MeasureUnit MeasureUnit::getCarat()
```

Комментарий исходника

```
Returns by value, unit of mass: carat.
Also see {@link #createCarat()}.
@draft ICU 64
```

<a id="sym-1825257"></a>

## MeasureUnit::createDalton

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1979 · prototype

```
MeasureUnit * MeasureUnit::createDalton(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of mass: dalton.
Caller owns returned value and must free it.
Also see {@link #getDalton()}.
@param status ICU error code.
@draft ICU 64
```

<a id="sym-1825258"></a>

## MeasureUnit::getDalton

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1986 · prototype

```
MeasureUnit MeasureUnit::getDalton()
```

Комментарий исходника

```
Returns by value, unit of mass: dalton.
Also see {@link #createDalton()}.
@draft ICU 64
```

<a id="sym-1825259"></a>

## MeasureUnit::createEarthMass

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 1997 · prototype

```
MeasureUnit * MeasureUnit::createEarthMass(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of mass: earth-mass.
Caller owns returned value and must free it.
Also see {@link #getEarthMass()}.
@param status ICU error code.
@draft ICU 64
```

<a id="sym-1825260"></a>

## MeasureUnit::getEarthMass

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2004 · prototype

```
MeasureUnit MeasureUnit::getEarthMass()
```

Комментарий исходника

```
Returns by value, unit of mass: earth-mass.
Also see {@link #createEarthMass()}.
@draft ICU 64
```

<a id="sym-1825261"></a>

## MeasureUnit::createGram

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2014 · prototype

```
MeasureUnit * MeasureUnit::createGram(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of mass: gram.
Caller owns returned value and must free it.
Also see {@link #getGram()}.
@param status ICU error code.
@stable ICU 53
```

<a id="sym-1825262"></a>

## MeasureUnit::getGram

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2022 · prototype

```
MeasureUnit MeasureUnit::getGram()
```

Комментарий исходника

```
Returns by value, unit of mass: gram.
Also see {@link #createGram()}.
@draft ICU 64
```

<a id="sym-1825263"></a>

## MeasureUnit::createKilogram

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2032 · prototype

```
MeasureUnit * MeasureUnit::createKilogram(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of mass: kilogram.
Caller owns returned value and must free it.
Also see {@link #getKilogram()}.
@param status ICU error code.
@stable ICU 53
```

<a id="sym-1825264"></a>

## MeasureUnit::getKilogram

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2040 · prototype

```
MeasureUnit MeasureUnit::getKilogram()
```

Комментарий исходника

```
Returns by value, unit of mass: kilogram.
Also see {@link #createKilogram()}.
@draft ICU 64
```

<a id="sym-1825265"></a>

## MeasureUnit::createMetricTon

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2050 · prototype

```
MeasureUnit * MeasureUnit::createMetricTon(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of mass: metric-ton.
Caller owns returned value and must free it.
Also see {@link #getMetricTon()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825266"></a>

## MeasureUnit::getMetricTon

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2058 · prototype

```
MeasureUnit MeasureUnit::getMetricTon()
```

Комментарий исходника

```
Returns by value, unit of mass: metric-ton.
Also see {@link #createMetricTon()}.
@draft ICU 64
```

<a id="sym-1825267"></a>

## MeasureUnit::createMicrogram

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2068 · prototype

```
MeasureUnit * MeasureUnit::createMicrogram(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of mass: microgram.
Caller owns returned value and must free it.
Also see {@link #getMicrogram()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825268"></a>

## MeasureUnit::getMicrogram

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2076 · prototype

```
MeasureUnit MeasureUnit::getMicrogram()
```

Комментарий исходника

```
Returns by value, unit of mass: microgram.
Also see {@link #createMicrogram()}.
@draft ICU 64
```

<a id="sym-1825269"></a>

## MeasureUnit::createMilligram

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2086 · prototype

```
MeasureUnit * MeasureUnit::createMilligram(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of mass: milligram.
Caller owns returned value and must free it.
Also see {@link #getMilligram()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825270"></a>

## MeasureUnit::getMilligram

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2094 · prototype

```
MeasureUnit MeasureUnit::getMilligram()
```

Комментарий исходника

```
Returns by value, unit of mass: milligram.
Also see {@link #createMilligram()}.
@draft ICU 64
```

<a id="sym-1825271"></a>

## MeasureUnit::createOunce

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2104 · prototype

```
MeasureUnit * MeasureUnit::createOunce(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of mass: ounce.
Caller owns returned value and must free it.
Also see {@link #getOunce()}.
@param status ICU error code.
@stable ICU 53
```

<a id="sym-1825272"></a>

## MeasureUnit::getOunce

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2112 · prototype

```
MeasureUnit MeasureUnit::getOunce()
```

Комментарий исходника

```
Returns by value, unit of mass: ounce.
Also see {@link #createOunce()}.
@draft ICU 64
```

<a id="sym-1825273"></a>

## MeasureUnit::createOunceTroy

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2122 · prototype

```
MeasureUnit * MeasureUnit::createOunceTroy(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of mass: ounce-troy.
Caller owns returned value and must free it.
Also see {@link #getOunceTroy()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825274"></a>

## MeasureUnit::getOunceTroy

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2130 · prototype

```
MeasureUnit MeasureUnit::getOunceTroy()
```

Комментарий исходника

```
Returns by value, unit of mass: ounce-troy.
Also see {@link #createOunceTroy()}.
@draft ICU 64
```

<a id="sym-1825275"></a>

## MeasureUnit::createPound

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2140 · prototype

```
MeasureUnit * MeasureUnit::createPound(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of mass: pound.
Caller owns returned value and must free it.
Also see {@link #getPound()}.
@param status ICU error code.
@stable ICU 53
```

<a id="sym-1825276"></a>

## MeasureUnit::getPound

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2148 · prototype

```
MeasureUnit MeasureUnit::getPound()
```

Комментарий исходника

```
Returns by value, unit of mass: pound.
Also see {@link #createPound()}.
@draft ICU 64
```

<a id="sym-1825277"></a>

## MeasureUnit::createSolarMass

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2159 · prototype

```
MeasureUnit * MeasureUnit::createSolarMass(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of mass: solar-mass.
Caller owns returned value and must free it.
Also see {@link #getSolarMass()}.
@param status ICU error code.
@draft ICU 64
```

<a id="sym-1825278"></a>

## MeasureUnit::getSolarMass

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2166 · prototype

```
MeasureUnit MeasureUnit::getSolarMass()
```

Комментарий исходника

```
Returns by value, unit of mass: solar-mass.
Also see {@link #createSolarMass()}.
@draft ICU 64
```

<a id="sym-1825279"></a>

## MeasureUnit::createStone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2176 · prototype

```
MeasureUnit * MeasureUnit::createStone(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of mass: stone.
Caller owns returned value and must free it.
Also see {@link #getStone()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825280"></a>

## MeasureUnit::getStone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2184 · prototype

```
MeasureUnit MeasureUnit::getStone()
```

Комментарий исходника

```
Returns by value, unit of mass: stone.
Also see {@link #createStone()}.
@draft ICU 64
```

<a id="sym-1825281"></a>

## MeasureUnit::createTon

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2194 · prototype

```
MeasureUnit * MeasureUnit::createTon(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of mass: ton.
Caller owns returned value and must free it.
Also see {@link #getTon()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825282"></a>

## MeasureUnit::getTon

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2202 · prototype

```
MeasureUnit MeasureUnit::getTon()
```

Комментарий исходника

```
Returns by value, unit of mass: ton.
Also see {@link #createTon()}.
@draft ICU 64
```

<a id="sym-1825283"></a>

## MeasureUnit::createGigawatt

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2212 · prototype

```
MeasureUnit * MeasureUnit::createGigawatt(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of power: gigawatt.
Caller owns returned value and must free it.
Also see {@link #getGigawatt()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825284"></a>

## MeasureUnit::getGigawatt

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2220 · prototype

```
MeasureUnit MeasureUnit::getGigawatt()
```

Комментарий исходника

```
Returns by value, unit of power: gigawatt.
Also see {@link #createGigawatt()}.
@draft ICU 64
```

<a id="sym-1825285"></a>

## MeasureUnit::createHorsepower

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2230 · prototype

```
MeasureUnit * MeasureUnit::createHorsepower(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of power: horsepower.
Caller owns returned value and must free it.
Also see {@link #getHorsepower()}.
@param status ICU error code.
@stable ICU 53
```

<a id="sym-1825286"></a>

## MeasureUnit::getHorsepower

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2238 · prototype

```
MeasureUnit MeasureUnit::getHorsepower()
```

Комментарий исходника

```
Returns by value, unit of power: horsepower.
Also see {@link #createHorsepower()}.
@draft ICU 64
```

<a id="sym-1825287"></a>

## MeasureUnit::createKilowatt

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2248 · prototype

```
MeasureUnit * MeasureUnit::createKilowatt(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of power: kilowatt.
Caller owns returned value and must free it.
Also see {@link #getKilowatt()}.
@param status ICU error code.
@stable ICU 53
```

<a id="sym-1825288"></a>

## MeasureUnit::getKilowatt

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2256 · prototype

```
MeasureUnit MeasureUnit::getKilowatt()
```

Комментарий исходника

```
Returns by value, unit of power: kilowatt.
Also see {@link #createKilowatt()}.
@draft ICU 64
```

<a id="sym-1825289"></a>

## MeasureUnit::createMegawatt

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2266 · prototype

```
MeasureUnit * MeasureUnit::createMegawatt(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of power: megawatt.
Caller owns returned value and must free it.
Also see {@link #getMegawatt()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825290"></a>

## MeasureUnit::getMegawatt

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2274 · prototype

```
MeasureUnit MeasureUnit::getMegawatt()
```

Комментарий исходника

```
Returns by value, unit of power: megawatt.
Also see {@link #createMegawatt()}.
@draft ICU 64
```

<a id="sym-1825291"></a>

## MeasureUnit::createMilliwatt

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2284 · prototype

```
MeasureUnit * MeasureUnit::createMilliwatt(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of power: milliwatt.
Caller owns returned value and must free it.
Also see {@link #getMilliwatt()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825292"></a>

## MeasureUnit::getMilliwatt

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2292 · prototype

```
MeasureUnit MeasureUnit::getMilliwatt()
```

Комментарий исходника

```
Returns by value, unit of power: milliwatt.
Also see {@link #createMilliwatt()}.
@draft ICU 64
```

<a id="sym-1825293"></a>

## MeasureUnit::createWatt

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2302 · prototype

```
MeasureUnit * MeasureUnit::createWatt(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of power: watt.
Caller owns returned value and must free it.
Also see {@link #getWatt()}.
@param status ICU error code.
@stable ICU 53
```

<a id="sym-1825294"></a>

## MeasureUnit::getWatt

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2310 · prototype

```
MeasureUnit MeasureUnit::getWatt()
```

Комментарий исходника

```
Returns by value, unit of power: watt.
Also see {@link #createWatt()}.
@draft ICU 64
```

<a id="sym-1825295"></a>

## MeasureUnit::createAtmosphere

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2321 · prototype

```
MeasureUnit * MeasureUnit::createAtmosphere(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of pressure: atmosphere.
Caller owns returned value and must free it.
Also see {@link #getAtmosphere()}.
@param status ICU error code.
@draft ICU 63
```

<a id="sym-1825296"></a>

## MeasureUnit::getAtmosphere

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2330 · prototype

```
MeasureUnit MeasureUnit::getAtmosphere()
```

Комментарий исходника

```
Returns by value, unit of pressure: atmosphere.
Also see {@link #createAtmosphere()}.
@draft ICU 64
```

<a id="sym-1825297"></a>

## MeasureUnit::createHectopascal

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2340 · prototype

```
MeasureUnit * MeasureUnit::createHectopascal(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of pressure: hectopascal.
Caller owns returned value and must free it.
Also see {@link #getHectopascal()}.
@param status ICU error code.
@stable ICU 53
```

<a id="sym-1825298"></a>

## MeasureUnit::getHectopascal

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2348 · prototype

```
MeasureUnit MeasureUnit::getHectopascal()
```

Комментарий исходника

```
Returns by value, unit of pressure: hectopascal.
Also see {@link #createHectopascal()}.
@draft ICU 64
```

<a id="sym-1825299"></a>

## MeasureUnit::createInchHg

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2358 · prototype

```
MeasureUnit * MeasureUnit::createInchHg(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of pressure: inch-hg.
Caller owns returned value and must free it.
Also see {@link #getInchHg()}.
@param status ICU error code.
@stable ICU 53
```

<a id="sym-1825300"></a>

## MeasureUnit::getInchHg

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2366 · prototype

```
MeasureUnit MeasureUnit::getInchHg()
```

Комментарий исходника

```
Returns by value, unit of pressure: inch-hg.
Also see {@link #createInchHg()}.
@draft ICU 64
```

<a id="sym-1825301"></a>

## MeasureUnit::createKilopascal

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2377 · prototype

```
MeasureUnit * MeasureUnit::createKilopascal(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of pressure: kilopascal.
Caller owns returned value and must free it.
Also see {@link #getKilopascal()}.
@param status ICU error code.
@draft ICU 64
```

<a id="sym-1825302"></a>

## MeasureUnit::getKilopascal

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2384 · prototype

```
MeasureUnit MeasureUnit::getKilopascal()
```

Комментарий исходника

```
Returns by value, unit of pressure: kilopascal.
Also see {@link #createKilopascal()}.
@draft ICU 64
```

<a id="sym-1825303"></a>

## MeasureUnit::createMegapascal

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2395 · prototype

```
MeasureUnit * MeasureUnit::createMegapascal(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of pressure: megapascal.
Caller owns returned value and must free it.
Also see {@link #getMegapascal()}.
@param status ICU error code.
@draft ICU 64
```

<a id="sym-1825304"></a>

## MeasureUnit::getMegapascal

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2402 · prototype

```
MeasureUnit MeasureUnit::getMegapascal()
```

Комментарий исходника

```
Returns by value, unit of pressure: megapascal.
Also see {@link #createMegapascal()}.
@draft ICU 64
```

<a id="sym-1825305"></a>

## MeasureUnit::createMillibar

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2412 · prototype

```
MeasureUnit * MeasureUnit::createMillibar(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of pressure: millibar.
Caller owns returned value and must free it.
Also see {@link #getMillibar()}.
@param status ICU error code.
@stable ICU 53
```

<a id="sym-1825306"></a>

## MeasureUnit::getMillibar

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2420 · prototype

```
MeasureUnit MeasureUnit::getMillibar()
```

Комментарий исходника

```
Returns by value, unit of pressure: millibar.
Also see {@link #createMillibar()}.
@draft ICU 64
```

<a id="sym-1825307"></a>

## MeasureUnit::createMillimeterOfMercury

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2430 · prototype

```
MeasureUnit * MeasureUnit::createMillimeterOfMercury(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of pressure: millimeter-of-mercury.
Caller owns returned value and must free it.
Also see {@link #getMillimeterOfMercury()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825308"></a>

## MeasureUnit::getMillimeterOfMercury

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2438 · prototype

```
MeasureUnit MeasureUnit::getMillimeterOfMercury()
```

Комментарий исходника

```
Returns by value, unit of pressure: millimeter-of-mercury.
Also see {@link #createMillimeterOfMercury()}.
@draft ICU 64
```

<a id="sym-1825309"></a>

## MeasureUnit::createPoundPerSquareInch

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2448 · prototype

```
MeasureUnit * MeasureUnit::createPoundPerSquareInch(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of pressure: pound-per-square-inch.
Caller owns returned value and must free it.
Also see {@link #getPoundPerSquareInch()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825310"></a>

## MeasureUnit::getPoundPerSquareInch

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2456 · prototype

```
MeasureUnit MeasureUnit::getPoundPerSquareInch()
```

Комментарий исходника

```
Returns by value, unit of pressure: pound-per-square-inch.
Also see {@link #createPoundPerSquareInch()}.
@draft ICU 64
```

<a id="sym-1825311"></a>

## MeasureUnit::createKilometerPerHour

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2466 · prototype

```
MeasureUnit * MeasureUnit::createKilometerPerHour(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of speed: kilometer-per-hour.
Caller owns returned value and must free it.
Also see {@link #getKilometerPerHour()}.
@param status ICU error code.
@stable ICU 53
```

<a id="sym-1825312"></a>

## MeasureUnit::getKilometerPerHour

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2474 · prototype

```
MeasureUnit MeasureUnit::getKilometerPerHour()
```

Комментарий исходника

```
Returns by value, unit of speed: kilometer-per-hour.
Also see {@link #createKilometerPerHour()}.
@draft ICU 64
```

<a id="sym-1825313"></a>

## MeasureUnit::createKnot

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2484 · prototype

```
MeasureUnit * MeasureUnit::createKnot(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of speed: knot.
Caller owns returned value and must free it.
Also see {@link #getKnot()}.
@param status ICU error code.
@stable ICU 56
```

<a id="sym-1825314"></a>

## MeasureUnit::getKnot

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2492 · prototype

```
MeasureUnit MeasureUnit::getKnot()
```

Комментарий исходника

```
Returns by value, unit of speed: knot.
Also see {@link #createKnot()}.
@draft ICU 64
```

<a id="sym-1825315"></a>

## MeasureUnit::createMeterPerSecond

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2502 · prototype

```
MeasureUnit * MeasureUnit::createMeterPerSecond(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of speed: meter-per-second.
Caller owns returned value and must free it.
Also see {@link #getMeterPerSecond()}.
@param status ICU error code.
@stable ICU 53
```

<a id="sym-1825316"></a>

## MeasureUnit::getMeterPerSecond

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2510 · prototype

```
MeasureUnit MeasureUnit::getMeterPerSecond()
```

Комментарий исходника

```
Returns by value, unit of speed: meter-per-second.
Also see {@link #createMeterPerSecond()}.
@draft ICU 64
```

<a id="sym-1825317"></a>

## MeasureUnit::createMilePerHour

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2520 · prototype

```
MeasureUnit * MeasureUnit::createMilePerHour(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of speed: mile-per-hour.
Caller owns returned value and must free it.
Also see {@link #getMilePerHour()}.
@param status ICU error code.
@stable ICU 53
```

<a id="sym-1825318"></a>

## MeasureUnit::getMilePerHour

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2528 · prototype

```
MeasureUnit MeasureUnit::getMilePerHour()
```

Комментарий исходника

```
Returns by value, unit of speed: mile-per-hour.
Also see {@link #createMilePerHour()}.
@draft ICU 64
```

<a id="sym-1825319"></a>

## MeasureUnit::createCelsius

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2538 · prototype

```
MeasureUnit * MeasureUnit::createCelsius(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of temperature: celsius.
Caller owns returned value and must free it.
Also see {@link #getCelsius()}.
@param status ICU error code.
@stable ICU 53
```

<a id="sym-1825320"></a>

## MeasureUnit::getCelsius

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2546 · prototype

```
MeasureUnit MeasureUnit::getCelsius()
```

Комментарий исходника

```
Returns by value, unit of temperature: celsius.
Also see {@link #createCelsius()}.
@draft ICU 64
```

<a id="sym-1825321"></a>

## MeasureUnit::createFahrenheit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2556 · prototype

```
MeasureUnit * MeasureUnit::createFahrenheit(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of temperature: fahrenheit.
Caller owns returned value and must free it.
Also see {@link #getFahrenheit()}.
@param status ICU error code.
@stable ICU 53
```

<a id="sym-1825322"></a>

## MeasureUnit::getFahrenheit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2564 · prototype

```
MeasureUnit MeasureUnit::getFahrenheit()
```

Комментарий исходника

```
Returns by value, unit of temperature: fahrenheit.
Also see {@link #createFahrenheit()}.
@draft ICU 64
```

<a id="sym-1825323"></a>

## MeasureUnit::createGenericTemperature

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2574 · prototype

```
MeasureUnit * MeasureUnit::createGenericTemperature(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of temperature: generic.
Caller owns returned value and must free it.
Also see {@link #getGenericTemperature()}.
@param status ICU error code.
@stable ICU 56
```

<a id="sym-1825324"></a>

## MeasureUnit::getGenericTemperature

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2582 · prototype

```
MeasureUnit MeasureUnit::getGenericTemperature()
```

Комментарий исходника

```
Returns by value, unit of temperature: generic.
Also see {@link #createGenericTemperature()}.
@draft ICU 64
```

<a id="sym-1825325"></a>

## MeasureUnit::createKelvin

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2592 · prototype

```
MeasureUnit * MeasureUnit::createKelvin(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of temperature: kelvin.
Caller owns returned value and must free it.
Also see {@link #getKelvin()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825326"></a>

## MeasureUnit::getKelvin

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2600 · prototype

```
MeasureUnit MeasureUnit::getKelvin()
```

Комментарий исходника

```
Returns by value, unit of temperature: kelvin.
Also see {@link #createKelvin()}.
@draft ICU 64
```

<a id="sym-1825327"></a>

## MeasureUnit::createNewtonMeter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2611 · prototype

```
MeasureUnit * MeasureUnit::createNewtonMeter(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of torque: newton-meter.
Caller owns returned value and must free it.
Also see {@link #getNewtonMeter()}.
@param status ICU error code.
@draft ICU 64
```

<a id="sym-1825328"></a>

## MeasureUnit::getNewtonMeter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2618 · prototype

```
MeasureUnit MeasureUnit::getNewtonMeter()
```

Комментарий исходника

```
Returns by value, unit of torque: newton-meter.
Also see {@link #createNewtonMeter()}.
@draft ICU 64
```

<a id="sym-1825329"></a>

## MeasureUnit::createPoundFoot

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2629 · prototype

```
MeasureUnit * MeasureUnit::createPoundFoot(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of torque: pound-foot.
Caller owns returned value and must free it.
Also see {@link #getPoundFoot()}.
@param status ICU error code.
@draft ICU 64
```

<a id="sym-1825330"></a>

## MeasureUnit::getPoundFoot

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2636 · prototype

```
MeasureUnit MeasureUnit::getPoundFoot()
```

Комментарий исходника

```
Returns by value, unit of torque: pound-foot.
Also see {@link #createPoundFoot()}.
@draft ICU 64
```

<a id="sym-1825331"></a>

## MeasureUnit::createAcreFoot

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2646 · prototype

```
MeasureUnit * MeasureUnit::createAcreFoot(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of volume: acre-foot.
Caller owns returned value and must free it.
Also see {@link #getAcreFoot()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825332"></a>

## MeasureUnit::getAcreFoot

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2654 · prototype

```
MeasureUnit MeasureUnit::getAcreFoot()
```

Комментарий исходника

```
Returns by value, unit of volume: acre-foot.
Also see {@link #createAcreFoot()}.
@draft ICU 64
```

<a id="sym-1825333"></a>

## MeasureUnit::createBarrel

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2665 · prototype

```
MeasureUnit * MeasureUnit::createBarrel(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of volume: barrel.
Caller owns returned value and must free it.
Also see {@link #getBarrel()}.
@param status ICU error code.
@draft ICU 64
```

<a id="sym-1825334"></a>

## MeasureUnit::getBarrel

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2672 · prototype

```
MeasureUnit MeasureUnit::getBarrel()
```

Комментарий исходника

```
Returns by value, unit of volume: barrel.
Also see {@link #createBarrel()}.
@draft ICU 64
```

<a id="sym-1825335"></a>

## MeasureUnit::createBushel

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2682 · prototype

```
MeasureUnit * MeasureUnit::createBushel(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of volume: bushel.
Caller owns returned value and must free it.
Also see {@link #getBushel()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825336"></a>

## MeasureUnit::getBushel

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2690 · prototype

```
MeasureUnit MeasureUnit::getBushel()
```

Комментарий исходника

```
Returns by value, unit of volume: bushel.
Also see {@link #createBushel()}.
@draft ICU 64
```

<a id="sym-1825337"></a>

## MeasureUnit::createCentiliter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2700 · prototype

```
MeasureUnit * MeasureUnit::createCentiliter(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of volume: centiliter.
Caller owns returned value and must free it.
Also see {@link #getCentiliter()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825338"></a>

## MeasureUnit::getCentiliter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2708 · prototype

```
MeasureUnit MeasureUnit::getCentiliter()
```

Комментарий исходника

```
Returns by value, unit of volume: centiliter.
Also see {@link #createCentiliter()}.
@draft ICU 64
```

<a id="sym-1825339"></a>

## MeasureUnit::createCubicCentimeter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2718 · prototype

```
MeasureUnit * MeasureUnit::createCubicCentimeter(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of volume: cubic-centimeter.
Caller owns returned value and must free it.
Also see {@link #getCubicCentimeter()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825340"></a>

## MeasureUnit::getCubicCentimeter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2726 · prototype

```
MeasureUnit MeasureUnit::getCubicCentimeter()
```

Комментарий исходника

```
Returns by value, unit of volume: cubic-centimeter.
Also see {@link #createCubicCentimeter()}.
@draft ICU 64
```

<a id="sym-1825341"></a>

## MeasureUnit::createCubicFoot

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2736 · prototype

```
MeasureUnit * MeasureUnit::createCubicFoot(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of volume: cubic-foot.
Caller owns returned value and must free it.
Also see {@link #getCubicFoot()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825342"></a>

## MeasureUnit::getCubicFoot

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2744 · prototype

```
MeasureUnit MeasureUnit::getCubicFoot()
```

Комментарий исходника

```
Returns by value, unit of volume: cubic-foot.
Also see {@link #createCubicFoot()}.
@draft ICU 64
```

<a id="sym-1825343"></a>

## MeasureUnit::createCubicInch

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2754 · prototype

```
MeasureUnit * MeasureUnit::createCubicInch(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of volume: cubic-inch.
Caller owns returned value and must free it.
Also see {@link #getCubicInch()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825344"></a>

## MeasureUnit::getCubicInch

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2762 · prototype

```
MeasureUnit MeasureUnit::getCubicInch()
```

Комментарий исходника

```
Returns by value, unit of volume: cubic-inch.
Also see {@link #createCubicInch()}.
@draft ICU 64
```

<a id="sym-1825345"></a>

## MeasureUnit::createCubicKilometer

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2772 · prototype

```
MeasureUnit * MeasureUnit::createCubicKilometer(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of volume: cubic-kilometer.
Caller owns returned value and must free it.
Also see {@link #getCubicKilometer()}.
@param status ICU error code.
@stable ICU 53
```

<a id="sym-1825346"></a>

## MeasureUnit::getCubicKilometer

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2780 · prototype

```
MeasureUnit MeasureUnit::getCubicKilometer()
```

Комментарий исходника

```
Returns by value, unit of volume: cubic-kilometer.
Also see {@link #createCubicKilometer()}.
@draft ICU 64
```

<a id="sym-1825347"></a>

## MeasureUnit::createCubicMeter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2790 · prototype

```
MeasureUnit * MeasureUnit::createCubicMeter(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of volume: cubic-meter.
Caller owns returned value and must free it.
Also see {@link #getCubicMeter()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825348"></a>

## MeasureUnit::getCubicMeter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2798 · prototype

```
MeasureUnit MeasureUnit::getCubicMeter()
```

Комментарий исходника

```
Returns by value, unit of volume: cubic-meter.
Also see {@link #createCubicMeter()}.
@draft ICU 64
```

<a id="sym-1825349"></a>

## MeasureUnit::createCubicMile

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2808 · prototype

```
MeasureUnit * MeasureUnit::createCubicMile(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of volume: cubic-mile.
Caller owns returned value and must free it.
Also see {@link #getCubicMile()}.
@param status ICU error code.
@stable ICU 53
```

<a id="sym-1825350"></a>

## MeasureUnit::getCubicMile

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2816 · prototype

```
MeasureUnit MeasureUnit::getCubicMile()
```

Комментарий исходника

```
Returns by value, unit of volume: cubic-mile.
Also see {@link #createCubicMile()}.
@draft ICU 64
```

<a id="sym-1825351"></a>

## MeasureUnit::createCubicYard

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2826 · prototype

```
MeasureUnit * MeasureUnit::createCubicYard(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of volume: cubic-yard.
Caller owns returned value and must free it.
Also see {@link #getCubicYard()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825352"></a>

## MeasureUnit::getCubicYard

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2834 · prototype

```
MeasureUnit MeasureUnit::getCubicYard()
```

Комментарий исходника

```
Returns by value, unit of volume: cubic-yard.
Also see {@link #createCubicYard()}.
@draft ICU 64
```

<a id="sym-1825353"></a>

## MeasureUnit::createCup

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2844 · prototype

```
MeasureUnit * MeasureUnit::createCup(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of volume: cup.
Caller owns returned value and must free it.
Also see {@link #getCup()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825354"></a>

## MeasureUnit::getCup

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2852 · prototype

```
MeasureUnit MeasureUnit::getCup()
```

Комментарий исходника

```
Returns by value, unit of volume: cup.
Also see {@link #createCup()}.
@draft ICU 64
```

<a id="sym-1825355"></a>

## MeasureUnit::createCupMetric

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2862 · prototype

```
MeasureUnit * MeasureUnit::createCupMetric(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of volume: cup-metric.
Caller owns returned value and must free it.
Also see {@link #getCupMetric()}.
@param status ICU error code.
@stable ICU 56
```

<a id="sym-1825356"></a>

## MeasureUnit::getCupMetric

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2870 · prototype

```
MeasureUnit MeasureUnit::getCupMetric()
```

Комментарий исходника

```
Returns by value, unit of volume: cup-metric.
Also see {@link #createCupMetric()}.
@draft ICU 64
```

<a id="sym-1825357"></a>

## MeasureUnit::createDeciliter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2880 · prototype

```
MeasureUnit * MeasureUnit::createDeciliter(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of volume: deciliter.
Caller owns returned value and must free it.
Also see {@link #getDeciliter()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825358"></a>

## MeasureUnit::getDeciliter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2888 · prototype

```
MeasureUnit MeasureUnit::getDeciliter()
```

Комментарий исходника

```
Returns by value, unit of volume: deciliter.
Also see {@link #createDeciliter()}.
@draft ICU 64
```

<a id="sym-1825359"></a>

## MeasureUnit::createFluidOunce

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2898 · prototype

```
MeasureUnit * MeasureUnit::createFluidOunce(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of volume: fluid-ounce.
Caller owns returned value and must free it.
Also see {@link #getFluidOunce()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825360"></a>

## MeasureUnit::getFluidOunce

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2906 · prototype

```
MeasureUnit MeasureUnit::getFluidOunce()
```

Комментарий исходника

```
Returns by value, unit of volume: fluid-ounce.
Also see {@link #createFluidOunce()}.
@draft ICU 64
```

<a id="sym-1825361"></a>

## MeasureUnit::createFluidOunceImperial

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2917 · prototype

```
MeasureUnit * MeasureUnit::createFluidOunceImperial(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of volume: fluid-ounce-imperial.
Caller owns returned value and must free it.
Also see {@link #getFluidOunceImperial()}.
@param status ICU error code.
@draft ICU 64
```

<a id="sym-1825362"></a>

## MeasureUnit::getFluidOunceImperial

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2924 · prototype

```
MeasureUnit MeasureUnit::getFluidOunceImperial()
```

Комментарий исходника

```
Returns by value, unit of volume: fluid-ounce-imperial.
Also see {@link #createFluidOunceImperial()}.
@draft ICU 64
```

<a id="sym-1825363"></a>

## MeasureUnit::createGallon

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2934 · prototype

```
MeasureUnit * MeasureUnit::createGallon(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of volume: gallon.
Caller owns returned value and must free it.
Also see {@link #getGallon()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825364"></a>

## MeasureUnit::getGallon

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2942 · prototype

```
MeasureUnit MeasureUnit::getGallon()
```

Комментарий исходника

```
Returns by value, unit of volume: gallon.
Also see {@link #createGallon()}.
@draft ICU 64
```

<a id="sym-1825365"></a>

## MeasureUnit::createGallonImperial

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2952 · prototype

```
MeasureUnit * MeasureUnit::createGallonImperial(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of volume: gallon-imperial.
Caller owns returned value and must free it.
Also see {@link #getGallonImperial()}.
@param status ICU error code.
@stable ICU 57
```

<a id="sym-1825366"></a>

## MeasureUnit::getGallonImperial

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2960 · prototype

```
MeasureUnit MeasureUnit::getGallonImperial()
```

Комментарий исходника

```
Returns by value, unit of volume: gallon-imperial.
Also see {@link #createGallonImperial()}.
@draft ICU 64
```

<a id="sym-1825367"></a>

## MeasureUnit::createHectoliter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2970 · prototype

```
MeasureUnit * MeasureUnit::createHectoliter(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of volume: hectoliter.
Caller owns returned value and must free it.
Also see {@link #getHectoliter()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825368"></a>

## MeasureUnit::getHectoliter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2978 · prototype

```
MeasureUnit MeasureUnit::getHectoliter()
```

Комментарий исходника

```
Returns by value, unit of volume: hectoliter.
Also see {@link #createHectoliter()}.
@draft ICU 64
```

<a id="sym-1825369"></a>

## MeasureUnit::createLiter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2988 · prototype

```
MeasureUnit * MeasureUnit::createLiter(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of volume: liter.
Caller owns returned value and must free it.
Also see {@link #getLiter()}.
@param status ICU error code.
@stable ICU 53
```

<a id="sym-1825370"></a>

## MeasureUnit::getLiter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 2996 · prototype

```
MeasureUnit MeasureUnit::getLiter()
```

Комментарий исходника

```
Returns by value, unit of volume: liter.
Also see {@link #createLiter()}.
@draft ICU 64
```

<a id="sym-1825371"></a>

## MeasureUnit::createMegaliter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 3006 · prototype

```
MeasureUnit * MeasureUnit::createMegaliter(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of volume: megaliter.
Caller owns returned value and must free it.
Also see {@link #getMegaliter()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825372"></a>

## MeasureUnit::getMegaliter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 3014 · prototype

```
MeasureUnit MeasureUnit::getMegaliter()
```

Комментарий исходника

```
Returns by value, unit of volume: megaliter.
Also see {@link #createMegaliter()}.
@draft ICU 64
```

<a id="sym-1825373"></a>

## MeasureUnit::createMilliliter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 3024 · prototype

```
MeasureUnit * MeasureUnit::createMilliliter(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of volume: milliliter.
Caller owns returned value and must free it.
Also see {@link #getMilliliter()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825374"></a>

## MeasureUnit::getMilliliter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 3032 · prototype

```
MeasureUnit MeasureUnit::getMilliliter()
```

Комментарий исходника

```
Returns by value, unit of volume: milliliter.
Also see {@link #createMilliliter()}.
@draft ICU 64
```

<a id="sym-1825375"></a>

## MeasureUnit::createPint

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 3042 · prototype

```
MeasureUnit * MeasureUnit::createPint(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of volume: pint.
Caller owns returned value and must free it.
Also see {@link #getPint()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825376"></a>

## MeasureUnit::getPint

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 3050 · prototype

```
MeasureUnit MeasureUnit::getPint()
```

Комментарий исходника

```
Returns by value, unit of volume: pint.
Also see {@link #createPint()}.
@draft ICU 64
```

<a id="sym-1825377"></a>

## MeasureUnit::createPintMetric

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 3060 · prototype

```
MeasureUnit * MeasureUnit::createPintMetric(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of volume: pint-metric.
Caller owns returned value and must free it.
Also see {@link #getPintMetric()}.
@param status ICU error code.
@stable ICU 56
```

<a id="sym-1825378"></a>

## MeasureUnit::getPintMetric

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 3068 · prototype

```
MeasureUnit MeasureUnit::getPintMetric()
```

Комментарий исходника

```
Returns by value, unit of volume: pint-metric.
Also see {@link #createPintMetric()}.
@draft ICU 64
```

<a id="sym-1825379"></a>

## MeasureUnit::createQuart

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 3078 · prototype

```
MeasureUnit * MeasureUnit::createQuart(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of volume: quart.
Caller owns returned value and must free it.
Also see {@link #getQuart()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825380"></a>

## MeasureUnit::getQuart

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 3086 · prototype

```
MeasureUnit MeasureUnit::getQuart()
```

Комментарий исходника

```
Returns by value, unit of volume: quart.
Also see {@link #createQuart()}.
@draft ICU 64
```

<a id="sym-1825381"></a>

## MeasureUnit::createTablespoon

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 3096 · prototype

```
MeasureUnit * MeasureUnit::createTablespoon(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of volume: tablespoon.
Caller owns returned value and must free it.
Also see {@link #getTablespoon()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825382"></a>

## MeasureUnit::getTablespoon

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 3104 · prototype

```
MeasureUnit MeasureUnit::getTablespoon()
```

Комментарий исходника

```
Returns by value, unit of volume: tablespoon.
Also see {@link #createTablespoon()}.
@draft ICU 64
```

<a id="sym-1825383"></a>

## MeasureUnit::createTeaspoon

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 3114 · prototype

```
MeasureUnit * MeasureUnit::createTeaspoon(UErrorCode & status)
```

Комментарий исходника

```
Returns by pointer, unit of volume: teaspoon.
Caller owns returned value and must free it.
Also see {@link #getTeaspoon()}.
@param status ICU error code.
@stable ICU 54
```

<a id="sym-1825384"></a>

## MeasureUnit::getTeaspoon

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 3122 · prototype

```
MeasureUnit MeasureUnit::getTeaspoon()
```

Комментарий исходника

```
Returns by value, unit of volume: teaspoon.
Also see {@link #createTeaspoon()}.
@draft ICU 64
```

<a id="sym-1825385"></a>

## MeasureUnit::initTime

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 3135 · prototype

```
void MeasureUnit::initTime(const char * timeId)
```

Комментарий исходника

```
For ICU use only.
@internal
```

<a id="sym-1825386"></a>

## MeasureUnit::initCurrency

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 3141 · prototype

```
void MeasureUnit::initCurrency(const char * isoCurrency)
```

Комментарий исходника

```
For ICU use only.
@internal
```

<a id="sym-1825387"></a>

## MeasureUnit::initNoUnit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 3147 · prototype

```
void MeasureUnit::initNoUnit(const char * subtype)
```

Комментарий исходника

```
For ICU use only.
@internal
```

<a id="sym-1825388"></a>

## MeasureUnit::MeasureUnit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 3156 · function

```
MeasureUnit::MeasureUnit(int32_t typeId,int32_t subTypeId)
```

AST · строки 3156–3158

```
3156 Инициализирует — : fTypeId(typeId), fSubTypeId(subTypeId)
3157 Записывает в fCurrency[0] значение 0
```

<a id="sym-1825389"></a>

## MeasureUnit::setTo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 3159 · prototype

```
void MeasureUnit::setTo(int32_t typeId,int32_t subTypeId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825390"></a>

## MeasureUnit::getOffset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 3160 · prototype

```
int32_t MeasureUnit::getOffset() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1825391"></a>

## MeasureUnit::create

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measunit.h, строка 3161 · prototype

```
MeasureUnit * MeasureUnit::create(int typeId,int subTypeId,UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825392"></a>

## Measure::Measure

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measure.h, строка 55 · prototype

```
Measure::Measure(const Formattable & number,MeasureUnit * adoptedUnit,UErrorCode & ec)
```

Комментарий исходника

```
Construct an object with the given numeric amount and the given
unit.  After this call, the caller must not delete the given
unit object.
@param number a numeric object; amount.isNumeric() must be TRUE
@param adoptedUnit the unit object, which must not be NULL
@param ec input-output error code. If the amount or the unit
is invalid, then this will be set to a failing value.
@stable ICU 3.0
```

<a id="sym-1825393"></a>

## Measure::Measure

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measure.h, строка 62 · prototype

```
Measure::Measure(const Measure & other)
```

Комментарий исходника

```
Copy constructor
@stable ICU 3.0
```

<a id="sym-1825394"></a>

## Measure::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measure.h, строка 68 · prototype

```
Measure & Measure::operator =(const Measure & other)
```

Комментарий исходника

```
Assignment operator
@stable ICU 3.0
```

<a id="sym-1825395"></a>

## Measure::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measure.h, строка 75 · prototype

```
UObject * Measure::clone() const
```

Комментарий исходника

```
Return a polymorphic clone of this object.  The result will
have the same class as returned by getDynamicClassID().
@stable ICU 3.0
```

<a id="sym-1825396"></a>

## Measure::~Measure

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measure.h, строка 81 · prototype

```
Measure::~Measure()
```

Комментарий исходника

```
Destructor
@stable ICU 3.0
```

<a id="sym-1825397"></a>

## Measure::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measure.h, строка 88 · prototype

```
UBool Measure::operator ==(const UObject & other) const
```

Комментарий исходника

```
Equality operator.  Return true if this object is equal
to the given object.
@stable ICU 3.0
```

<a id="sym-1825398"></a>

## Measure::getNumber

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measure.h, строка 96 · prototype

```
const Formattable & Measure::getNumber() const
```

[Разбор связанной реализации](symbols-1826.md#sym-1825403)

Комментарий исходника

```
Return a reference to the numeric value of this object.  The
numeric value may be of any numeric type supported by
Formattable.
@stable ICU 3.0
```

<a id="sym-1825399"></a>

## Measure::getUnit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measure.h, строка 102 · prototype

```
const MeasureUnit & Measure::getUnit() const
```

[Разбор связанной реализации](symbols-1826.md#sym-1825404)

Комментарий исходника

```
Return a reference to the unit of this object.
@stable ICU 3.0
```

<a id="sym-1825400"></a>

## Measure::getStaticClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measure.h, строка 115 · prototype

```
UClassID U_EXPORT2 Measure::getStaticClassID(void)
```

Комментарий исходника

```
Return the class ID for this class. This is useful only for comparing to
a return value from getDynamicClassID(). For example:
<pre>
.   Base* polymorphic_pointer = createPolymorphicObject();
.   if (polymorphic_pointer->getDynamicClassID() ==
.       erived::getStaticClassID()) ...
</pre>
@return          The class ID for all objects of this class.
@stable ICU 53
```

<a id="sym-1825401"></a>

## Measure::getDynamicClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measure.h, строка 128 · prototype

```
UClassID Measure::getDynamicClassID(void) const
```

Комментарий исходника

```
Returns a unique class ID POLYMORPHICALLY. Pure virtual override. This
method is to implement a simple version of RTTI, since not all C++
compilers support genuine RTTI. Polymorphic operator==() and clone()
methods call this method.

@return          The class ID for this object. All objects of a
                 given class have the same class ID.  Objects of
                 other classes have different class IDs.
@stable ICU 53
```

<a id="sym-1825402"></a>

## Measure::Measure

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measure.h, строка 135 · prototype

```
Measure::Measure()
```

Комментарий исходника

```
Default constructor.
@stable ICU 3.0
```

<a id="sym-1825403"></a>

## Measure::getNumber

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measure.h, строка 150 · function

```
const Formattable & Measure::getNumber() const
```

Границы Ctags · строки 150–152

```
151 Возвращает number
```

<a id="sym-1825404"></a>

## Measure::getUnit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/measure.h, строка 154 · function

```
const MeasureUnit & Measure::getUnit() const
```

Границы Ctags · строки 154–156

```
155 Возвращает *unit
```

<a id="sym-1825405"></a>

## MessagePattern::MessagePattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 370 · prototype

```
MessagePattern::MessagePattern(UErrorCode & errorCode)
```

Комментарий исходника

```
Constructs an empty MessagePattern with default UMessagePatternApostropheMode.
@param errorCode Standard ICU error code. Its input value must
                 pass the U_SUCCESS() test, or else the function returns
                 immediately. Check for U_FAILURE() on output or use with
                 function chaining. (See User Guide for details.)
@stable ICU 4.8
```

<a id="sym-1825406"></a>

## MessagePattern::MessagePattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 381 · prototype

```
MessagePattern::MessagePattern(UMessagePatternApostropheMode mode,UErrorCode & errorCode)
```

Комментарий исходника

```
Constructs an empty MessagePattern.
@param mode Explicit UMessagePatternApostropheMode.
@param errorCode Standard ICU error code. Its input value must
                 pass the U_SUCCESS() test, or else the function returns
                 immediately. Check for U_FAILURE() on output or use with
                 function chaining. (See User Guide for details.)
@stable ICU 4.8
```

<a id="sym-1825407"></a>

## MessagePattern::MessagePattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 401 · prototype

```
MessagePattern::MessagePattern(const UnicodeString & pattern,UParseError * parseError,UErrorCode & errorCode)
```

Комментарий исходника

```
Constructs a MessagePattern with default UMessagePatternApostropheMode and
parses the MessageFormat pattern string.
@param pattern a MessageFormat pattern string
@param parseError Struct to receive information on the position
                  of an error within the pattern.
                  Can be NULL.
@param errorCode Standard ICU error code. Its input value must
                 pass the U_SUCCESS() test, or else the function returns
                 immediately. Check for U_FAILURE() on output or use with
                 function chaining. (See User Guide for details.)
TODO: turn @throws into UErrorCode specifics?
@throws IllegalArgumentException for syntax errors in the pattern string
@throws IndexOutOfBoundsException if certain limits are exceeded
        (e.g., argument number too high, argument name too long, etc.)
@throws NumberFormatException if a number could not be parsed
@stable ICU 4.8
```

<a id="sym-1825408"></a>

## MessagePattern::MessagePattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 408 · prototype

```
MessagePattern::MessagePattern(const MessagePattern & other)
```

Комментарий исходника

```
Copy constructor.
@param other Object to copy.
@stable ICU 4.8
```

<a id="sym-1825409"></a>

## MessagePattern::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 416 · prototype

```
MessagePattern & MessagePattern::operator =(const MessagePattern & other)
```

Комментарий исходника

```
Assignment operator.
@param other Object to copy.
@return *this=other
@stable ICU 4.8
```

<a id="sym-1825410"></a>

## MessagePattern::~MessagePattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 422 · prototype

```
MessagePattern::~MessagePattern()
```

Комментарий исходника

```
Destructor.
@stable ICU 4.8
```

<a id="sym-1825411"></a>

## MessagePattern::parse

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 441 · prototype

```
MessagePattern & MessagePattern::parse(const UnicodeString & pattern,UParseError * parseError,UErrorCode & errorCode)
```

Комментарий исходника

```
Parses a MessageFormat pattern string.
@param pattern a MessageFormat pattern string
@param parseError Struct to receive information on the position
                  of an error within the pattern.
                  Can be NULL.
@param errorCode Standard ICU error code. Its input value must
                 pass the U_SUCCESS() test, or else the function returns
                 immediately. Check for U_FAILURE() on output or use with
                 function chaining. (See User Guide for details.)
@return *this
@throws IllegalArgumentException for syntax errors in the pattern string
@throws IndexOutOfBoundsException if certain limits are exceeded
        (e.g., argument number too high, argument name too long, etc.)
@throws NumberFormatException if a number could not be parsed
@stable ICU 4.8
```

<a id="sym-1825412"></a>

## MessagePattern::parseChoiceStyle

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 461 · prototype

```
MessagePattern & MessagePattern::parseChoiceStyle(const UnicodeString & pattern,UParseError * parseError,UErrorCode & errorCode)
```

Комментарий исходника

```
Parses a ChoiceFormat pattern string.
@param pattern a ChoiceFormat pattern string
@param parseError Struct to receive information on the position
                  of an error within the pattern.
                  Can be NULL.
@param errorCode Standard ICU error code. Its input value must
                 pass the U_SUCCESS() test, or else the function returns
                 immediately. Check for U_FAILURE() on output or use with
                 function chaining. (See User Guide for details.)
@return *this
@throws IllegalArgumentException for syntax errors in the pattern string
@throws IndexOutOfBoundsException if certain limits are exceeded
        (e.g., argument number too high, argument name too long, etc.)
@throws NumberFormatException if a number could not be parsed
@stable ICU 4.8
```

<a id="sym-1825413"></a>

## MessagePattern::parsePluralStyle

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 481 · prototype

```
MessagePattern & MessagePattern::parsePluralStyle(const UnicodeString & pattern,UParseError * parseError,UErrorCode & errorCode)
```

Комментарий исходника

```
Parses a PluralFormat pattern string.
@param pattern a PluralFormat pattern string
@param parseError Struct to receive information on the position
                  of an error within the pattern.
                  Can be NULL.
@param errorCode Standard ICU error code. Its input value must
                 pass the U_SUCCESS() test, or else the function returns
                 immediately. Check for U_FAILURE() on output or use with
                 function chaining. (See User Guide for details.)
@return *this
@throws IllegalArgumentException for syntax errors in the pattern string
@throws IndexOutOfBoundsException if certain limits are exceeded
        (e.g., argument number too high, argument name too long, etc.)
@throws NumberFormatException if a number could not be parsed
@stable ICU 4.8
```

<a id="sym-1825414"></a>

## MessagePattern::parseSelectStyle

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 501 · prototype

```
MessagePattern & MessagePattern::parseSelectStyle(const UnicodeString & pattern,UParseError * parseError,UErrorCode & errorCode)
```

Комментарий исходника

```
Parses a SelectFormat pattern string.
@param pattern a SelectFormat pattern string
@param parseError Struct to receive information on the position
                  of an error within the pattern.
                  Can be NULL.
@param errorCode Standard ICU error code. Its input value must
                 pass the U_SUCCESS() test, or else the function returns
                 immediately. Check for U_FAILURE() on output or use with
                 function chaining. (See User Guide for details.)
@return *this
@throws IllegalArgumentException for syntax errors in the pattern string
@throws IndexOutOfBoundsException if certain limits are exceeded
        (e.g., argument number too high, argument name too long, etc.)
@throws NumberFormatException if a number could not be parsed
@stable ICU 4.8
```

<a id="sym-1825415"></a>

## MessagePattern::clear

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 509 · prototype

```
void MessagePattern::clear()
```

Комментарий исходника

```
Clears this MessagePattern.
countParts() will return 0.
@stable ICU 4.8
```

<a id="sym-1825416"></a>

## MessagePattern::clearPatternAndSetApostropheMode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 517 · function

```
void MessagePattern::clearPatternAndSetApostropheMode(UMessagePatternApostropheMode mode)
```

AST · строки 517–520

```
518 Вызывает clear()
519 Записывает в aposMode значение mode
```

<a id="sym-1825417"></a>

## MessagePattern::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 527 · prototype

```
UBool MessagePattern::operator ==(const MessagePattern & other) const
```

Комментарий исходника

```
@param other another object to compare with.
@return TRUE if this object is equivalent to the other one.
@stable ICU 4.8
```

<a id="sym-1825418"></a>

## MessagePattern::operator !=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 534 · function

```
UBool MessagePattern::operator !=(const MessagePattern & other) const
```

AST · строки 534–536

```
535 Возвращает !operator==(other)
```

<a id="sym-1825419"></a>

## MessagePattern::hashCode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 542 · prototype

```
int32_t MessagePattern::hashCode() const
```

Комментарий исходника

```
@return A hash code for this object.
@stable ICU 4.8
```

<a id="sym-1825420"></a>

## MessagePattern::getApostropheMode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 548 · function

```
UMessagePatternApostropheMode MessagePattern::getApostropheMode() const
```

AST · строки 548–550

```
549 Возвращает aposMode
```

<a id="sym-1825421"></a>

## MessagePattern::getPatternString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 559 · function

```
const UnicodeString & MessagePattern::getPatternString() const
```

Границы Ctags · строки 559–561

```
560 Возвращает msg
```

<a id="sym-1825422"></a>

## MessagePattern::hasNamedArguments

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 568 · function

```
UBool MessagePattern::hasNamedArguments() const
```

AST · строки 568–570

```
569 Возвращает hasArgNames
```

<a id="sym-1825423"></a>

## MessagePattern::hasNumberedArguments

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 577 · function

```
UBool MessagePattern::hasNumberedArguments() const
```

AST · строки 577–579

```
578 Возвращает hasArgNumbers
```

<a id="sym-1825424"></a>

## MessagePattern::validateArgumentName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 592 · prototype

```
int32_t MessagePattern::validateArgumentName(const UnicodeString & name)
```

Комментарий исходника

```
Validates and parses an argument name or argument number string.
An argument name must be a "pattern identifier", that is, it must contain
no Unicode Pattern_Syntax or Pattern_White_Space characters.
If it only contains ASCII digits, then it must be a small integer with no leading zero.
@param name Input string.
@return &gt;=0 if the name is a valid number,
        ARG_NAME_NOT_NUMBER (-1) if it is a "pattern identifier" but not all ASCII digits,
        ARG_NAME_NOT_VALID (-2) if it is neither.
@stable ICU 4.8
```

<a id="sym-1825425"></a>

## MessagePattern::autoQuoteApostropheDeep

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 604 · prototype

```
UnicodeString MessagePattern::autoQuoteApostropheDeep() const
```

Комментарий исходника

```
Returns a version of the parsed pattern string where each ASCII apostrophe
is doubled (escaped) if it is not already, and if it is not interpreted as quoting syntax.
<p>
For example, this turns "I don't '{know}' {gender,select,female{h''er}other{h'im}}."
into "I don''t '{know}' {gender,select,female{h''er}other{h''im}}."
@return the deep-auto-quoted version of the parsed pattern string.
@see MessageFormat.autoQuoteApostrophe()
@stable ICU 4.8
```

<a id="sym-1825426"></a>

## MessagePattern::countParts

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 614 · function

```
int32_t MessagePattern::countParts() const
```

AST · строки 614–616

```
615 Возвращает partsLength
```

<a id="sym-1825427"></a>

## MessagePattern::getPart

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 624 · function

```
const Part & MessagePattern::getPart(int32_t i) const
```

Возвращает результат индексирования parts значением i. Проверка допустимости индекса внутри оператора [] зависит от типа parts.

Границы Ctags · строки 624–626

```
625 Возвращает parts[i]
```

<a id="sym-1825428"></a>

## MessagePattern::getPartType

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 635 · function

```
UMessagePatternPartType MessagePattern::getPartType(int32_t i) const
```

AST · строки 635–637

```
636 Возвращает getPart(i).type
```

<a id="sym-1825429"></a>

## MessagePattern::getPatternIndex

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 646 · function

```
int32_t MessagePattern::getPatternIndex(int32_t partIndex) const
```

AST · строки 646–648

```
647 Возвращает getPart(partIndex).index
```

<a id="sym-1825430"></a>

## MessagePattern::getSubstring

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 657 · function

```
UnicodeString MessagePattern::getSubstring(const Part & part) const
```

Возвращает результат msg.tempSubString с аргументами part.index, part.length. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 657–659

```
658 Возвращает msg.tempSubString(part.index, part.length)
```

<a id="sym-1825431"></a>

## MessagePattern::partSubstringMatches

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 668 · function

```
UBool MessagePattern::partSubstringMatches(const Part & part,const UnicodeString & s) const
```

AST · строки 668–670

```
669 Возвращает 0==msg.compare(part.index, part.length, s)
```

<a id="sym-1825432"></a>

## MessagePattern::getNumericValue

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 678 · prototype

```
double MessagePattern::getNumericValue(const Part & part) const
```

Комментарий исходника

```
Returns the numeric value associated with an ARG_INT or ARG_DOUBLE.
@param part a part of this MessagePattern.
@return the part's numeric value, or UMSGPAT_NO_NUMERIC_VALUE if this is not a numeric part.
@stable ICU 4.8
```

<a id="sym-1825433"></a>

## MessagePattern::getPluralOffset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 686 · prototype

```
double MessagePattern::getPluralOffset(int32_t pluralStart) const
```

Комментарий исходника

```
Returns the "offset:" value of a PluralFormat argument, or 0 if none is specified.
@param pluralStart the index of the first PluralFormat argument style part. (0..countParts()-1)
@return the "offset:" value.
@stable ICU 4.8
```

<a id="sym-1825434"></a>

## MessagePattern::getLimitPartIndex

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 696 · function

```
int32_t MessagePattern::getLimitPartIndex(int32_t start) const
```

AST · строки 696–702

```
697 Объявляет — int32_t limit=getPart(start).limitPartIndex;
698 Если (limit<start)
699   Возвращает start
701 Возвращает limit
```

<a id="sym-1825435"></a>

## MessagePattern::Part::Part

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 717 · function

```
MessagePattern::Part::Part()
```

AST · строки 717–717

```
717 Пустое тело функции.
```

<a id="sym-1825436"></a>

## MessagePattern::Part::getType

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 724 · function

```
UMessagePatternPartType MessagePattern::Part::getType() const
```

AST · строки 724–726

```
725 Возвращает type
```

<a id="sym-1825437"></a>

## MessagePattern::Part::getIndex

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 733 · function

```
int32_t MessagePattern::Part::getIndex() const
```

AST · строки 733–735

```
734 Возвращает index
```

<a id="sym-1825438"></a>

## MessagePattern::Part::getLength

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 743 · function

```
int32_t MessagePattern::Part::getLength() const
```

AST · строки 743–745

```
744 Возвращает length
```

<a id="sym-1825439"></a>

## MessagePattern::Part::getLimit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 753 · function

```
int32_t MessagePattern::Part::getLimit() const
```

AST · строки 753–755

```
754 Возвращает index+length
```

<a id="sym-1825440"></a>

## MessagePattern::Part::getValue

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 763 · function

```
int32_t MessagePattern::Part::getValue() const
```

AST · строки 763–765

```
764 Возвращает value
```

<a id="sym-1825441"></a>

## MessagePattern::Part::getArgType

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 773 · function

```
UMessagePatternArgType MessagePattern::Part::getArgType() const
```

AST · строки 773–780

```
774 Объявляет — UMessagePatternPartType msgType=getType();
775 Если (msgType ==UMSGPAT_PART_TYPE_ARG_START || msgType ==UMSGPAT_PART_TYPE_ARG_LIMIT)
776   Возвращает (UMessagePatternArgType)value
777 Иначе
778   Возвращает UMSGPAT_ARG_TYPE_NONE
```

<a id="sym-1825442"></a>

## MessagePattern::Part::hasNumericValue

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 789 · function

```
UBool MessagePattern::Part::hasNumericValue(UMessagePatternPartType type)
```

AST · строки 789–791

```
790 Возвращает type==UMSGPAT_PART_TYPE_ARG_INT || type==UMSGPAT_PART_TYPE_ARG_DOUBLE
```

<a id="sym-1825443"></a>

## MessagePattern::Part::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 798 · prototype

```
UBool MessagePattern::Part::operator ==(const Part & other) const
```

Комментарий исходника

```
@param other another object to compare with.
@return TRUE if this object is equivalent to the other one.
@stable ICU 4.8
```

<a id="sym-1825444"></a>

## MessagePattern::Part::operator !=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 805 · function

```
UBool MessagePattern::Part::operator !=(const Part & other) const
```

AST · строки 805–807

```
806 Возвращает !operator==(other)
```

<a id="sym-1825445"></a>

## MessagePattern::Part::hashCode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 813 · function

```
int32_t MessagePattern::Part::hashCode() const
```

AST · строки 813–815

```
814 Возвращает ((type*37+index)*37+length)*37+value
```

<a id="sym-1825446"></a>

## MessagePattern::preParse

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 833 · prototype

```
void MessagePattern::preParse(const UnicodeString & pattern,UParseError * parseError,UErrorCode & errorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825447"></a>

## MessagePattern::postParse

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 835 · prototype

```
void MessagePattern::postParse()
```

Реализация для этой записи пока не установлена.

<a id="sym-1825448"></a>

## MessagePattern::parseMessage

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 837 · prototype

```
int32_t MessagePattern::parseMessage(int32_t index,int32_t msgStartLength,int32_t nestingLevel,UMessagePatternArgType parentType,UParseError * parseError,UErrorCode & errorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825449"></a>

## MessagePattern::parseArg

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 841 · prototype

```
int32_t MessagePattern::parseArg(int32_t index,int32_t argStartLength,int32_t nestingLevel,UParseError * parseError,UErrorCode & errorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825450"></a>

## MessagePattern::parseSimpleStyle

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 844 · prototype

```
int32_t MessagePattern::parseSimpleStyle(int32_t index,UParseError * parseError,UErrorCode & errorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825451"></a>

## MessagePattern::parseChoiceStyle

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 846 · prototype

```
int32_t MessagePattern::parseChoiceStyle(int32_t index,int32_t nestingLevel,UParseError * parseError,UErrorCode & errorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825452"></a>

## MessagePattern::parsePluralOrSelectStyle

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 849 · prototype

```
int32_t MessagePattern::parsePluralOrSelectStyle(UMessagePatternArgType argType,int32_t index,int32_t nestingLevel,UParseError * parseError,UErrorCode & errorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825453"></a>

## MessagePattern::parseArgNumber

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 860 · prototype

```
int32_t MessagePattern::parseArgNumber(const UnicodeString & s,int32_t start,int32_t limit)
```

Комментарий исходника

```
Validates and parses an argument name or argument number string.
This internal method assumes that the input substring is a "pattern identifier".
@return &gt;=0 if the name is a valid number,
        ARG_NAME_NOT_NUMBER (-1) if it is a "pattern identifier" but not all ASCII digits,
        ARG_NAME_NOT_VALID (-2) if it is neither.
@see #validateArgumentName(String)
```

<a id="sym-1825454"></a>

## MessagePattern::parseArgNumber

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 862 · function

```
int32_t MessagePattern::parseArgNumber(int32_t start,int32_t limit)
```

Возвращает результат parseArgNumber с аргументами msg, start, limit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 862–864

```
863 Возвращает parseArgNumber(msg, start, limit)
```

<a id="sym-1825455"></a>

## MessagePattern::parseDouble

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 874 · prototype

```
void MessagePattern::parseDouble(int32_t start,int32_t limit,UBool allowInfinity,UParseError * parseError,UErrorCode & errorCode)
```

Комментарий исходника

```
Parses a number from the specified message substring.
@param start start index into the message string
@param limit limit index into the message string, must be start<limit
@param allowInfinity TRUE if U+221E is allowed (for ChoiceFormat)
@param parseError
@param errorCode
```

<a id="sym-1825456"></a>

## MessagePattern::skipWhiteSpace

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 880 · prototype

```
int32_t MessagePattern::skipWhiteSpace(int32_t index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825457"></a>

## MessagePattern::skipIdentifier

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 882 · prototype

```
int32_t MessagePattern::skipIdentifier(int32_t index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825458"></a>

## MessagePattern::skipDouble

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 888 · prototype

```
int32_t MessagePattern::skipDouble(int32_t index)
```

Комментарий исходника

```
Skips a sequence of characters that could occur in a double value.
Does not fully parse or validate the value.
```

<a id="sym-1825459"></a>

## MessagePattern::isArgTypeChar

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 890 · prototype

```
UBool MessagePattern::isArgTypeChar(UChar32 c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825460"></a>

## MessagePattern::isChoice

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 892 · prototype

```
UBool MessagePattern::isChoice(int32_t index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825461"></a>

## MessagePattern::isPlural

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 894 · prototype

```
UBool MessagePattern::isPlural(int32_t index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825462"></a>

## MessagePattern::isSelect

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 896 · prototype

```
UBool MessagePattern::isSelect(int32_t index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825463"></a>

## MessagePattern::isOrdinal

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 898 · prototype

```
UBool MessagePattern::isOrdinal(int32_t index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825464"></a>

## MessagePattern::inMessageFormatPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 904 · prototype

```
UBool MessagePattern::inMessageFormatPattern(int32_t nestingLevel)
```

Комментарий исходника

```
@return TRUE if we are inside a MessageFormat (sub-)pattern,
        as opposed to inside a top-level choice/plural/select pattern.
```

<a id="sym-1825465"></a>

## MessagePattern::inTopLevelChoiceMessage

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 910 · prototype

```
UBool MessagePattern::inTopLevelChoiceMessage(int32_t nestingLevel,UMessagePatternArgType parentType)
```

Комментарий исходника

```
@return TRUE if we are in a MessageFormat sub-pattern
        of a top-level ChoiceFormat pattern.
```

<a id="sym-1825466"></a>

## MessagePattern::addPart

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 912 · prototype

```
void MessagePattern::addPart(UMessagePatternPartType type,int32_t index,int32_t length,int32_t value,UErrorCode & errorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825467"></a>

## MessagePattern::addLimitPart

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 915 · prototype

```
void MessagePattern::addLimitPart(int32_t start,UMessagePatternPartType type,int32_t index,int32_t length,int32_t value,UErrorCode & errorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825468"></a>

## MessagePattern::addArgDoublePart

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 919 · prototype

```
void MessagePattern::addArgDoublePart(double numericValue,int32_t start,int32_t length,UErrorCode & errorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825469"></a>

## MessagePattern::setParseError

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 921 · prototype

```
void MessagePattern::setParseError(UParseError * parseError,int32_t index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825470"></a>

## MessagePattern::init

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 923 · prototype

```
UBool MessagePattern::init(UErrorCode & errorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825471"></a>

## MessagePattern::copyStorage

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/messagepattern.h, строка 924 · prototype

```
UBool MessagePattern::copyStorage(const MessagePattern & other,UErrorCode & errorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825472"></a>

## MessageFormat::MessageFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 370 · prototype

```
MessageFormat::MessageFormat(const UnicodeString & pattern,UErrorCode & status)
```

Комментарий исходника

```
Constructs a new MessageFormat using the given pattern and the
default locale.

@param pattern   Pattern used to construct object.
@param status    Input/output error code.  If the
                 pattern cannot be parsed, set to failure code.
@stable ICU 2.0
```

<a id="sym-1825473"></a>

## MessageFormat::MessageFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 381 · prototype

```
MessageFormat::MessageFormat(const UnicodeString & pattern,const Locale & newLocale,UErrorCode & status)
```

Комментарий исходника

```
Constructs a new MessageFormat using the given pattern and locale.
@param pattern   Pattern used to construct object.
@param newLocale The locale to use for formatting dates and numbers.
@param status    Input/output error code.  If the
                 pattern cannot be parsed, set to failure code.
@stable ICU 2.0
```

<a id="sym-1825474"></a>

## MessageFormat::MessageFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 394 · prototype

```
MessageFormat::MessageFormat(const UnicodeString & pattern,const Locale & newLocale,UParseError & parseError,UErrorCode & status)
```

Комментарий исходника

```
Constructs a new MessageFormat using the given pattern and locale.
@param pattern   Pattern used to construct object.
@param newLocale The locale to use for formatting dates and numbers.
@param parseError Struct to receive information on the position
                  of an error within the pattern.
@param status    Input/output error code.  If the
                 pattern cannot be parsed, set to failure code.
@stable ICU 2.0
```

<a id="sym-1825475"></a>

## MessageFormat::MessageFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 402 · prototype

```
MessageFormat::MessageFormat(const MessageFormat &)
```

Комментарий исходника

```
Constructs a new MessageFormat from an existing one.
@stable ICU 2.0
```

<a id="sym-1825476"></a>

## MessageFormat::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 408 · prototype

```
const MessageFormat & MessageFormat::operator =(const MessageFormat &)
```

Комментарий исходника

```
Assignment operator.
@stable ICU 2.0
```

<a id="sym-1825477"></a>

## MessageFormat::~MessageFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 414 · prototype

```
MessageFormat::~MessageFormat()
```

Комментарий исходника

```
Destructor.
@stable ICU 2.0
```

<a id="sym-1825478"></a>

## MessageFormat::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 421 · prototype

```
Format * MessageFormat::clone(void) const
```

Комментарий исходника

```
Clones this Format object polymorphically.  The caller owns the
result and should delete it when done.
@stable ICU 2.0
```

<a id="sym-1825479"></a>

## MessageFormat::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 430 · prototype

```
UBool MessageFormat::operator ==(const Format & other) const
```

Комментарий исходника

```
Returns true if the given Format objects are semantically equal.
Objects of different subclasses are considered unequal.
@param other  the object to be compared with.
@return       true if the given Format objects are semantically equal.
@stable ICU 2.0
```

<a id="sym-1825480"></a>

## MessageFormat::setLocale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 437 · prototype

```
void MessageFormat::setLocale(const Locale & theLocale)
```

Комментарий исходника

```
Sets the locale to be used for creating argument Format objects.
@param theLocale    the new locale value to be set.
@stable ICU 2.0
```

<a id="sym-1825481"></a>

## MessageFormat::getLocale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 445 · prototype

```
const Locale & MessageFormat::getLocale(void) const
```

Комментарий исходника

```
Gets the locale used for creating argument Format objects.
format information.
@return    the locale of the object.
@stable ICU 2.0
```

<a id="sym-1825482"></a>

## MessageFormat::applyPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 455 · prototype

```
void MessageFormat::applyPattern(const UnicodeString & pattern,UErrorCode & status)
```

Комментарий исходника

```
Applies the given pattern string to this message format.

@param pattern   The pattern to be applied.
@param status    Input/output error code.  If the
                 pattern cannot be parsed, set to failure code.
@stable ICU 2.0
```

<a id="sym-1825483"></a>

## MessageFormat::applyPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 467 · prototype

```
void MessageFormat::applyPattern(const UnicodeString & pattern,UParseError & parseError,UErrorCode & status)
```

Комментарий исходника

```
Applies the given pattern string to this message format.

@param pattern    The pattern to be applied.
@param parseError Struct to receive information on the position
                  of an error within the pattern.
@param status    Input/output error code.  If the
                 pattern cannot be parsed, set to failure code.
@stable ICU 2.0
```

<a id="sym-1825484"></a>

## MessageFormat::applyPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 489 · prototype

```
void MessageFormat::applyPattern(const UnicodeString & pattern,UMessagePatternApostropheMode aposMode,UParseError * parseError,UErrorCode & status)
```

Комментарий исходника

```
Sets the UMessagePatternApostropheMode and the pattern used by this message format.
Parses the pattern and caches Format objects for simple argument types.
Patterns and their interpretation are specified in the
<a href="#patterns">class description</a>.
<p>
This method is best used only once on a given object to avoid confusion about the mode,
and after constructing the object with an empty pattern string to minimize overhead.

@param pattern    The pattern to be applied.
@param aposMode   The new apostrophe mode.
@param parseError Struct to receive information on the position
                  of an error within the pattern.
                  Can be NULL.
@param status    Input/output error code.  If the
                 pattern cannot be parsed, set to failure code.
@stable ICU 4.8
```

<a id="sym-1825485"></a>

## MessageFormat::getApostropheMode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 498 · function

```
UMessagePatternApostropheMode MessageFormat::getApostropheMode() const
```

Возвращает результат msgPattern.getApostropheMode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 498–500

```
499 Возвращает msgPattern.getApostropheMode()
```

<a id="sym-1825486"></a>

## MessageFormat::toPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 510 · prototype

```
UnicodeString & MessageFormat::toPattern(UnicodeString & appendTo) const
```

Комментарий исходника

```
Returns a pattern that can be used to recreate this object.

@param appendTo  Output parameter to receive the pattern.
                 Result is appended to existing contents.
@return          Reference to 'appendTo' parameter.
@stable ICU 2.0
```

<a id="sym-1825487"></a>

## MessageFormat::adoptFormats

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 528 · prototype

```
void MessageFormat::adoptFormats(Format ** formatsToAdopt,int32_t count)
```

Комментарий исходника

```
Sets subformats.
See the class description about format numbering.
The caller should not delete the Format objects after this call.
<EM>The array formatsToAdopt is not itself adopted.</EM> Its
ownership is retained by the caller. If the call fails because
memory cannot be allocated, then the formats will be deleted
by this method, and this object will remain unchanged.

<p>If this format uses named arguments, the new formats are discarded
and this format remains unchanged.

@stable ICU 2.0
@param formatsToAdopt    the format to be adopted.
@param count             the size of the array.
```

<a id="sym-1825488"></a>

## MessageFormat::setFormats

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 544 · prototype

```
void MessageFormat::setFormats(const Format ** newFormats,int32_t cnt)
```

Комментарий исходника

```
Sets subformats.
See the class description about format numbering.
Each item in the array is cloned into the internal array.
If the call fails because memory cannot be allocated, then this
object will remain unchanged.

<p>If this format uses named arguments, the new formats are discarded
and this format remains unchanged.

@stable ICU 2.0
@param newFormats the new format to be set.
@param cnt        the size of the array.
```

<a id="sym-1825489"></a>

## MessageFormat::adoptFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 561 · prototype

```
void MessageFormat::adoptFormat(int32_t formatNumber,Format * formatToAdopt)
```

Комментарий исходника

```
Sets one subformat.
See the class description about format numbering.
The caller should not delete the Format object after this call.
If the number is over the number of formats already set,
the item will be deleted and ignored.

<p>If this format uses named arguments, the new format is discarded
and this format remains unchanged.

@stable ICU 2.0
@param formatNumber     index of the subformat.
@param formatToAdopt    the format to be adopted.
```

<a id="sym-1825490"></a>

## MessageFormat::setFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 572 · prototype

```
void MessageFormat::setFormat(int32_t formatNumber,const Format & format)
```

Комментарий исходника

```
Sets one subformat.
See the class description about format numbering.
If the number is over the number of formats already set,
the item will be ignored.
@param formatNumber     index of the subformat.
@param format    the format to be set.
@stable ICU 2.0
```

<a id="sym-1825491"></a>

## MessageFormat::getFormatNames

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 582 · prototype

```
StringEnumeration * MessageFormat::getFormatNames(UErrorCode & status)
```

Комментарий исходника

```
Gets format names. This function returns formatNames in StringEnumerations
which can be used with getFormat() and setFormat() to export formattable
array from current MessageFormat to another.  It is the caller's responsibility
to delete the returned formatNames.
@param status  output param set to success/failure code.
@stable ICU 4.0
```

<a id="sym-1825492"></a>

## MessageFormat::getFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 597 · prototype

```
Format * MessageFormat::getFormat(const UnicodeString & formatName,UErrorCode & status)
```

Комментарий исходника

```
Gets subformat pointer for given format name.
This function supports both named and numbered
arguments. If numbered, the formatName is the
corresponding UnicodeStrings (e.g. "0", "1", "2"...).
The returned Format object should not be deleted by the caller,
nor should the ponter of other object .  The pointer and its
contents remain valid only until the next call to any method
of this class is made with this object.
@param formatName the name or number specifying a format
@param status  output param set to success/failure code.
@stable ICU 4.0
```

<a id="sym-1825493"></a>

## MessageFormat::setFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 612 · prototype

```
void MessageFormat::setFormat(const UnicodeString & formatName,const Format & format,UErrorCode & status)
```

Комментарий исходника

```
Sets one subformat for given format name.
See the class description about format name.
This function supports both named and numbered
arguments-- if numbered, the formatName is the
corresponding UnicodeStrings (e.g. "0", "1", "2"...).
If there is no matched formatName or wrong type,
the item will be ignored.
@param formatName  Name of the subformat.
@param format      the format to be set.
@param status  output param set to success/failure code.
@stable ICU 4.0
```

<a id="sym-1825494"></a>

## MessageFormat::adoptFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 628 · prototype

```
void MessageFormat::adoptFormat(const UnicodeString & formatName,Format * formatToAdopt,UErrorCode & status)
```

Комментарий исходника

```
Sets one subformat for given format name.
See the class description about format name.
This function supports both named and numbered
arguments-- if numbered, the formatName is the
corresponding UnicodeStrings (e.g. "0", "1", "2"...).
If there is no matched formatName or wrong type,
the item will be ignored.
The caller should not delete the Format object after this call.
@param formatName  Name of the subformat.
@param formatToAdopt  Format to be adopted.
@param status      output param set to success/failure code.
@stable ICU 4.0
```

<a id="sym-1825495"></a>

## MessageFormat::getFormats

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 642 · prototype

```
const Format ** MessageFormat::getFormats(int32_t & count) const
```

Комментарий исходника

```
Gets an array of subformats of this object.  The returned array
should not be deleted by the caller, nor should the pointers
within the array.  The array and its contents remain valid only
until the next call to this format. See the class description
about format numbering.

@param count output parameter to receive the size of the array
@return an array of count Format* objects, or NULL if out of
memory.  Any or all of the array elements may be NULL.
@stable ICU 2.0
```

<a id="sym-1825496"></a>

## MessageFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 664 · prototype

```
UnicodeString & MessageFormat::format(const Formattable * source,int32_t count,UnicodeString & appendTo,FieldPosition & ignore,UErrorCode & status) const
```

Комментарий исходника

```
Formats the given array of arguments into a user-readable string.
Does not take ownership of the Formattable* array or its contents.

<p>If this format uses named arguments, appendTo is unchanged and
status is set to U_ILLEGAL_ARGUMENT_ERROR.

@param source    An array of objects to be formatted.
@param count     The number of elements of 'source'.
@param appendTo  Output parameter to receive result.
                 Result is appended to existing contents.
@param ignore    Not used; inherited from base class API.
@param status    Input/output error code.  If the
                 pattern cannot be parsed, set to failure code.
@return          Reference to 'appendTo' parameter.
@stable ICU 2.0
```

<a id="sym-1825497"></a>

## MessageFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 687 · prototype

```
UnicodeString & MessageFormat::format(const UnicodeString & pattern,const Formattable * arguments,int32_t count,UnicodeString & appendTo,UErrorCode & status)
```

Комментарий исходника

```
Formats the given array of arguments into a user-readable string
using the given pattern.

<p>If this format uses named arguments, appendTo is unchanged and
status is set to U_ILLEGAL_ARGUMENT_ERROR.

@param pattern   The pattern.
@param arguments An array of objects to be formatted.
@param count     The number of elements of 'source'.
@param appendTo  Output parameter to receive result.
                 Result is appended to existing contents.
@param status    Input/output error code.  If the
                 pattern cannot be parsed, set to failure code.
@return          Reference to 'appendTo' parameter.
@stable ICU 2.0
```

<a id="sym-1825498"></a>

## MessageFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 713 · prototype

```
UnicodeString & MessageFormat::format(const Formattable & obj,UnicodeString & appendTo,FieldPosition & pos,UErrorCode & status) const
```

Комментарий исходника

```
Formats the given array of arguments into a user-readable
string.  The array must be stored within a single Formattable
object of type kArray. If the Formattable object type is not of
type kArray, then returns a failing UErrorCode.

<p>If this format uses named arguments, appendTo is unchanged and
status is set to U_ILLEGAL_ARGUMENT_ERROR.

@param obj       A Formattable of type kArray containing
                 arguments to be formatted.
@param appendTo  Output parameter to receive result.
                 Result is appended to existing contents.
@param pos       On input: an alignment field, if desired.
                 On output: the offsets of the alignment field.
@param status    Input/output error code.  If the
                 pattern cannot be parsed, set to failure code.
@return          Reference to 'appendTo' parameter.
@stable ICU 2.0
```

<a id="sym-1825499"></a>

## MessageFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 736 · prototype

```
UnicodeString & MessageFormat::format(const UnicodeString * argumentNames,const Formattable * arguments,int32_t count,UnicodeString & appendTo,UErrorCode & status) const
```

Комментарий исходника

```
Formats the given array of arguments into a user-defined argument name
array. This function supports both named and numbered
arguments-- if numbered, the formatName is the
corresponding UnicodeStrings (e.g. "0", "1", "2"...).

@param argumentNames argument name array
@param arguments An array of objects to be formatted.
@param count     The number of elements of 'argumentNames' and
                 arguments.  The number of argumentNames and arguments
                 must be the same.
@param appendTo  Output parameter to receive result.
                 Result is appended to existing contents.
@param status    Input/output error code.  If the
                 pattern cannot be parsed, set to failure code.
@return          Reference to 'appendTo' parameter.
@stable ICU 4.0
```

<a id="sym-1825500"></a>

## MessageFormat::parse

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 754 · prototype

```
Formattable * MessageFormat::parse(const UnicodeString & source,ParsePosition & pos,int32_t & count) const
```

Комментарий исходника

```
Parses the given string into an array of output arguments.

@param source    String to be parsed.
@param pos       On input, starting position for parse. On output,
                 final position after parse.  Unchanged if parse
                 fails.
@param count     Output parameter to receive the number of arguments
                 parsed.
@return an array of parsed arguments.  The caller owns both
the array and its contents.
@stable ICU 2.0
```

<a id="sym-1825501"></a>

## MessageFormat::parse

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 773 · prototype

```
Formattable * MessageFormat::parse(const UnicodeString & source,int32_t & count,UErrorCode & status) const
```

Комментарий исходника

```
Parses the given string into an array of output arguments.

<p>If this format uses named arguments, status is set to
U_ARGUMENT_TYPE_MISMATCH.

@param source    String to be parsed.
@param count     Output param to receive size of returned array.
@param status    Input/output error code.  If the
                 pattern cannot be parsed, set to failure code.
@return an array of parsed arguments.  The caller owns both
the array and its contents. Returns NULL if status is not U_ZERO_ERROR.

@stable ICU 2.0
```

<a id="sym-1825502"></a>

## MessageFormat::parseObject

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 789 · prototype

```
void MessageFormat::parseObject(const UnicodeString & source,Formattable & result,ParsePosition & pos) const
```

Комментарий исходника

```
Parses the given string into an array of output arguments
stored within a single Formattable of type kArray.

@param source    The string to be parsed into an object.
@param result    Formattable to be set to the parse result.
                 If parse fails, return contents are undefined.
@param pos       On input, starting position for parse. On output,
                 final position after parse.  Unchanged if parse
                 fails.
@stable ICU 2.0
```

<a id="sym-1825503"></a>

## MessageFormat::autoQuoteApostrophe

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 812 · prototype

```
UnicodeString MessageFormat::autoQuoteApostrophe(const UnicodeString & pattern,UErrorCode & status)
```

Комментарий исходника

```
Convert an 'apostrophe-friendly' pattern into a standard
pattern.  Standard patterns treat all apostrophes as
quotes, which is problematic in some languages, e.g.
French, where apostrophe is commonly used.  This utility
assumes that only an unpaired apostrophe immediately before
a brace is a true quote.  Other unpaired apostrophes are paired,
and the resulting standard pattern string is returned.

<p><b>Note</b> it is not guaranteed that the returned pattern
is indeed a valid pattern.  The only effect is to convert
between patterns having different quoting semantics.

@param pattern the 'apostrophe-friendly' patttern to convert
@param status    Input/output error code.  If the pattern
                 cannot be parsed, the failure code is set.
@return the standard equivalent of the original pattern
@stable ICU 3.4
```

<a id="sym-1825504"></a>

## MessageFormat::usesNamedArguments

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 823 · prototype

```
UBool MessageFormat::usesNamedArguments() const
```

Комментарий исходника

```
Returns true if this MessageFormat uses named arguments,
and false otherwise.  See class description.

@return true if named arguments are used.
@stable ICU 4.0
```

<a id="sym-1825505"></a>

## MessageFormat::getArgTypeCount

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 837 · prototype

```
int32_t MessageFormat::getArgTypeCount() const
```

Комментарий исходника

```
This API is for ICU internal use only.
Please do not use it.

Returns argument types count in the parsed pattern.
Used to distinguish pattern "{0} d" and "d".

@return           The number of formattable types in the pattern
@internal
```

<a id="sym-1825506"></a>

## MessageFormat::getDynamicClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 851 · prototype

```
UClassID MessageFormat::getDynamicClassID(void) const
```

Комментарий исходника

```
Returns a unique class ID POLYMORPHICALLY.  Pure virtual override.
This method is to implement a simple version of RTTI, since not all
C++ compilers support genuine RTTI.  Polymorphic operator==() and
clone() methods call this method.

@return          The class ID for this object. All objects of a
                 given class have the same class ID.  Objects of
                 other classes have different class IDs.
@stable ICU 2.0
```

<a id="sym-1825507"></a>

## MessageFormat::getStaticClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 864 · prototype

```
UClassID U_EXPORT2 MessageFormat::getStaticClassID(void)
```

Комментарий исходника

```
Return the class ID for this class.  This is useful only for
comparing to a return value from getDynamicClassID().  For example:
<pre>
.   Base* polymorphic_pointer = createPolymorphicObject();
.   if (polymorphic_pointer->getDynamicClassID() ==
.      Derived::getStaticClassID()) ...
</pre>
@return          The class ID for all objects of this class.
@stable ICU 2.0
```

<a id="sym-1825508"></a>

## MessageFormat::equalFormats

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 877 · prototype

```
UBool MessageFormat::equalFormats(const void * left,const void * right)
```

Комментарий исходника

```
Compares two Format objects. This is used for constructing the hash
tables.

@param left pointer to a Format object. Must not be NULL.
@param right pointer to a Format object. Must not be NULL.

@return whether the two objects are the same
@internal
```

<a id="sym-1825509"></a>

## MessageFormat::MessageFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 887 · prototype

```
MessageFormat::MessageFormat()
```

Вхождение вызова · строки 887–887

```
887 В теле другой функции вызывается MessageFormat(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1825510"></a>

## MessageFormat::PluralSelectorProvider::PluralSelectorProvider

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 897 · prototype

```
MessageFormat::PluralSelectorProvider::PluralSelectorProvider(const MessageFormat & mf,UPluralType type)
```

Вхождение вызова · строки 897–897

```
897 В теле другой функции вызывается PluralSelectorProvider(const MessageFormat &mf, UPluralType type). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1825511"></a>

## MessageFormat::PluralSelectorProvider::~PluralSelectorProvider

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 898 · prototype

```
MessageFormat::PluralSelectorProvider::~PluralSelectorProvider()
```

Реализация для этой записи пока не установлена.

<a id="sym-1825512"></a>

## MessageFormat::PluralSelectorProvider::select

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 899 · prototype

```
UnicodeString MessageFormat::PluralSelectorProvider::select(void * ctx,double number,UErrorCode & ec) const
```

[Одноимённые определения макроса](macros.md#macro-2340)

<a id="sym-1825513"></a>

## MessageFormat::PluralSelectorProvider::reset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 901 · prototype

```
void MessageFormat::PluralSelectorProvider::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1825514"></a>

## MessageFormat::allocateArgTypes

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 928 · prototype

```
UBool MessageFormat::allocateArgTypes(int32_t capacity,UErrorCode & status)
```

Комментарий исходника

```
Variable-size array management
```

<a id="sym-1825515"></a>

## MessageFormat::getDefaultNumberFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 950 · prototype

```
const NumberFormat * MessageFormat::getDefaultNumberFormat(UErrorCode &) const
```

Комментарий исходника

```
Method to retrieve default formats (or NULL on failure).
These are semantically const, but may modify *this.
```

<a id="sym-1825516"></a>

## MessageFormat::getDefaultDateFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 951 · prototype

```
const DateFormat * MessageFormat::getDefaultDateFormat(UErrorCode &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1825517"></a>

## MessageFormat::findKeyword

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 959 · prototype

```
int32_t MessageFormat::findKeyword(const UnicodeString & s,const char16_t * const * list)
```

Комментарий исходника

```
Finds the word s, in the keyword list and returns the located index.
@param s the keyword to be searched for.
@param list the list of keywords to be searched with.
@return the index of the list which matches the keyword s.
```

<a id="sym-1825518"></a>

## MessageFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 967 · prototype

```
UnicodeString & MessageFormat::format(const Formattable * arguments,const UnicodeString * argumentNames,int32_t cnt,UnicodeString & appendTo,FieldPosition * pos,UErrorCode & status) const
```

Комментарий исходника

```
Thin wrapper around the format(... AppendableWrapper ...) variant.
Wraps the destination UnicodeString into an AppendableWrapper and
supplies default values for some other parameters.
```

<a id="sym-1825519"></a>

## MessageFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 991 · prototype

```
void MessageFormat::format(int32_t msgStart,const void * plNumber,const Formattable * arguments,const UnicodeString * argumentNames,int32_t cnt,AppendableWrapper & appendTo,FieldPosition * pos,UErrorCode & success) const
```

Комментарий исходника

```
Formats the arguments and writes the result into the
AppendableWrapper, updates the field position.

@param msgStart      Index to msgPattern part to start formatting from.
@param plNumber      NULL except when formatting a plural argument sub-message
                     where a '#' is replaced by the format string for this number.
@param arguments     The formattable objects array. (Must not be NULL.)
@param argumentNames NULL if numbered values are used. Otherwise the same
                     length as "arguments", and each entry is the name of the
                     corresponding argument in "arguments".
@param cnt           The length of arguments (and of argumentNames if that is not NULL).
@param appendTo      Output parameter to receive the result.
                     The result string is appended to existing contents.
@param pos           Field position status.
@param success       The error code status.
```

<a id="sym-1825520"></a>

## MessageFormat::getArgName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 1000 · prototype

```
UnicodeString MessageFormat::getArgName(int32_t partIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825521"></a>

## MessageFormat::setArgStartFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 1002 · prototype

```
void MessageFormat::setArgStartFormat(int32_t argStart,Format * formatter,UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825522"></a>

## MessageFormat::setCustomArgStartFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 1004 · prototype

```
void MessageFormat::setCustomArgStartFormat(int32_t argStart,Format * formatter,UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825523"></a>

## MessageFormat::nextTopLevelArgStart

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 1006 · prototype

```
int32_t MessageFormat::nextTopLevelArgStart(int32_t partIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1825524"></a>

## MessageFormat::argNameMatches

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 1008 · prototype

```
UBool MessageFormat::argNameMatches(int32_t partIndex,const UnicodeString & argName,int32_t argNumber)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825525"></a>

## MessageFormat::cacheExplicitFormats

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 1010 · prototype

```
void MessageFormat::cacheExplicitFormats(UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825526"></a>

## MessageFormat::skipLeadingSpaces

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 1012 · prototype

```
int32_t MessageFormat::skipLeadingSpaces(UnicodeString & style)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825527"></a>

## MessageFormat::createAppropriateFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 1014 · prototype

```
Format * MessageFormat::createAppropriateFormat(UnicodeString & type,UnicodeString & style,Formattable::Type & formattableType,UParseError & parseError,UErrorCode & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825528"></a>

## MessageFormat::getArgFromListByName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 1020 · prototype

```
const Formattable * MessageFormat::getArgFromListByName(const Formattable * arguments,const UnicodeString * argumentNames,int32_t cnt,UnicodeString & name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1825529"></a>

## MessageFormat::parse

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 1024 · prototype

```
Formattable * MessageFormat::parse(int32_t msgStart,const UnicodeString & source,ParsePosition & pos,int32_t & count,UErrorCode & ec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1825530"></a>

## MessageFormat::updateMetaData

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 1030 · prototype

```
FieldPosition * MessageFormat::updateMetaData(AppendableWrapper & dest,int32_t prevLength,FieldPosition * fp,const Formattable * argId) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1825531"></a>

## MessageFormat::findOtherSubMessage

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 1038 · prototype

```
int32_t MessageFormat::findOtherSubMessage(int32_t partIndex) const
```

Комментарий исходника

```
Finds the "other" sub-message.
@param partIndex the index of the first PluralFormat argument style part.
@return the "other" sub-message start part index.
```

<a id="sym-1825532"></a>

## MessageFormat::findFirstPluralNumberArg

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 1045 · prototype

```
int32_t MessageFormat::findFirstPluralNumberArg(int32_t msgStart,const UnicodeString & argName) const
```

Комментарий исходника

```
Returns the ARG_START index of the first occurrence of the plural number in a sub-message.
Returns -1 if it is a REPLACE_NUMBER.
Returns 0 if there is neither.
```

<a id="sym-1825533"></a>

## MessageFormat::getCachedFormatter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 1047 · prototype

```
Format * MessageFormat::getCachedFormatter(int32_t argumentNumber) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1825534"></a>

## MessageFormat::getLiteralStringUntilNextArgument

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 1049 · prototype

```
UnicodeString MessageFormat::getLiteralStringUntilNextArgument(int32_t from) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1825535"></a>

## MessageFormat::copyObjects

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 1051 · prototype

```
void MessageFormat::copyObjects(const MessageFormat & that,UErrorCode & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825536"></a>

## MessageFormat::formatComplexSubMessage

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 1053 · prototype

```
void MessageFormat::formatComplexSubMessage(int32_t msgStart,const void * plNumber,const Formattable * arguments,const UnicodeString * argumentNames,int32_t cnt,AppendableWrapper & appendTo,UErrorCode & success) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1825537"></a>

## MessageFormat::createIntegerFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 1064 · prototype

```
NumberFormat * MessageFormat::createIntegerFormat(const Locale & locale,UErrorCode & status) const
```

Комментарий исходника

```
Convenience method that ought to be in NumberFormat
```

<a id="sym-1825538"></a>

## MessageFormat::getArgTypeList

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 1073 · function

```
const Formattable::Type * MessageFormat::getArgTypeList(int32_t & listCount) const
```

AST · строки 1073–1076

```
1074 Записывает в listCount значение argTypeCount
1075 Возвращает argTypes
```

<a id="sym-1825539"></a>

## MessageFormat::resetPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 1081 · prototype

```
void MessageFormat::resetPattern()
```

Комментарий исходника

```
Resets the internal MessagePattern, and other associated caches.
```

<a id="sym-1825540"></a>

## MessageFormat::DummyFormat::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 1089 · prototype

```
UBool MessageFormat::DummyFormat::operator ==(const Format &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1825541"></a>

## MessageFormat::DummyFormat::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 1090 · prototype

```
Format * MessageFormat::DummyFormat::clone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1825542"></a>

## MessageFormat::DummyFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 1091 · prototype

```
UnicodeString & MessageFormat::DummyFormat::format(const Formattable & obj,UnicodeString & appendTo,UErrorCode & status) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1825543"></a>

## MessageFormat::DummyFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 1094 · prototype

```
UnicodeString & MessageFormat::DummyFormat::format(const Formattable &,UnicodeString & appendTo,FieldPosition &,UErrorCode & status) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1825544"></a>

## MessageFormat::DummyFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 1098 · prototype

```
UnicodeString & MessageFormat::DummyFormat::format(const Formattable & obj,UnicodeString & appendTo,FieldPositionIterator * posIter,UErrorCode & status) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1825545"></a>

## MessageFormat::DummyFormat::parseObject

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/msgfmt.h, строка 1102 · prototype

```
void MessageFormat::DummyFormat::parseObject(const UnicodeString &,Formattable &,ParsePosition &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1825546"></a>

## Normalizer2::~Normalizer2

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normalizer2.h, строка 89 · prototype

```
Normalizer2::~Normalizer2()
```

Комментарий исходника

```
Destructor.
@stable ICU 4.4
```

<a id="sym-1825547"></a>

## Normalizer2::getNFCInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normalizer2.h, строка 103 · prototype

```
const Normalizer2 * Normalizer2::getNFCInstance(UErrorCode & errorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825548"></a>

## Normalizer2::getNFDInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normalizer2.h, строка 117 · prototype

```
const Normalizer2 * Normalizer2::getNFDInstance(UErrorCode & errorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825549"></a>

## Normalizer2::getNFKCInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normalizer2.h, строка 131 · prototype

```
const Normalizer2 * Normalizer2::getNFKCInstance(UErrorCode & errorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825550"></a>

## Normalizer2::getNFKDInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normalizer2.h, строка 145 · prototype

```
const Normalizer2 * Normalizer2::getNFKDInstance(UErrorCode & errorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825551"></a>

## Normalizer2::getNFKCCasefoldInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normalizer2.h, строка 159 · prototype

```
const Normalizer2 * Normalizer2::getNFKCCasefoldInstance(UErrorCode & errorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825552"></a>

## Normalizer2::getInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normalizer2.h, строка 183 · prototype

```
const Normalizer2 * Normalizer2::getInstance(const char * packageName,const char * name,UNormalization2Mode mode,UErrorCode & errorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825553"></a>

## Normalizer2::normalize

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normalizer2.h, строка 199 · function

```
UnicodeString Normalizer2::normalize(const UnicodeString & src,UErrorCode & errorCode) const
```

AST · строки 199–203

```
200 Объявляет — UnicodeString result;
201 Вызывает normalize(src, result, errorCode)
202 Возвращает result
```

<a id="sym-1825554"></a>

## Normalizer2::normalize

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normalizer2.h, строка 218 · prototype

```
UnicodeString & Normalizer2::normalize(const UnicodeString & src,UnicodeString & dest,UErrorCode & errorCode) const
```

Явное объявление · строки 218–218

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1825555"></a>

## Normalizer2::normalizeUTF8

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normalizer2.h, строка 247 · prototype

```
void Normalizer2::normalizeUTF8(uint32_t options,StringPiece src,ByteSink & sink,Edits * edits,UErrorCode & errorCode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1825556"></a>

## Normalizer2::normalizeSecondAndAppend

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normalizer2.h, строка 265 · prototype

```
UnicodeString & Normalizer2::normalizeSecondAndAppend(UnicodeString & first,const UnicodeString & second,UErrorCode & errorCode) const
```

Явное объявление · строки 265–265

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1825557"></a>

## Normalizer2::append

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normalizer2.h, строка 283 · prototype

```
UnicodeString & Normalizer2::append(UnicodeString & first,const UnicodeString & second,UErrorCode & errorCode) const
```

Явное объявление · строки 283–283

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1825558"></a>

## Normalizer2::getDecomposition

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normalizer2.h, строка 301 · prototype

```
UBool Normalizer2::getDecomposition(UChar32 c,UnicodeString & decomposition) const
```

Явное объявление · строки 301–301

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1825559"></a>

## Normalizer2::getRawDecomposition

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normalizer2.h, строка 328 · prototype

```
UBool Normalizer2::getRawDecomposition(UChar32 c,UnicodeString & decomposition) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1825560"></a>

## Normalizer2::composePair

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normalizer2.h, строка 346 · prototype

```
UChar32 Normalizer2::composePair(UChar32 a,UChar32 b) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1825561"></a>

## Normalizer2::getCombiningClass

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normalizer2.h, строка 357 · prototype

```
uint8_t Normalizer2::getCombiningClass(UChar32 c) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1825562"></a>

## Normalizer2::isNormalized

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normalizer2.h, строка 374 · prototype

```
UBool Normalizer2::isNormalized(const UnicodeString & s,UErrorCode & errorCode) const
```

Явное объявление · строки 374–374

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1825563"></a>

## Normalizer2::isNormalizedUTF8

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normalizer2.h, строка 397 · prototype

```
UBool Normalizer2::isNormalizedUTF8(StringPiece s,UErrorCode & errorCode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1825564"></a>

## Normalizer2::quickCheck

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normalizer2.h, строка 416 · prototype

```
UNormalizationCheckResult Normalizer2::quickCheck(const UnicodeString & s,UErrorCode & errorCode) const
```

Явное объявление · строки 416–416

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1825565"></a>

## Normalizer2::spanQuickCheckYes

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normalizer2.h, строка 441 · prototype

```
int32_t Normalizer2::spanQuickCheckYes(const UnicodeString & s,UErrorCode & errorCode) const
```

Явное объявление · строки 441–441

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1825566"></a>

## Normalizer2::hasBoundaryBefore

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normalizer2.h, строка 456 · prototype

```
UBool Normalizer2::hasBoundaryBefore(UChar32 c) const
```

Явное объявление · строки 456–456

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1825567"></a>

## Normalizer2::hasBoundaryAfter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normalizer2.h, строка 472 · prototype

```
UBool Normalizer2::hasBoundaryAfter(UChar32 c) const
```

Явное объявление · строки 472–472

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1825568"></a>

## Normalizer2::isInert

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normalizer2.h, строка 487 · prototype

```
UBool Normalizer2::isInert(UChar32 c) const
```

Явное объявление · строки 487–487

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1825569"></a>

## FilteredNormalizer2::FilteredNormalizer2

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normalizer2.h, строка 513 · function

```
FilteredNormalizer2::FilteredNormalizer2(const Normalizer2 & n2,const UnicodeSet & filterSet)
```

AST · строки 513–514

```
513 Инициализирует — : norm2(n2), set(filterSet)
514 Пустое тело функции.
```

<a id="sym-1825570"></a>

## FilteredNormalizer2::~FilteredNormalizer2

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normalizer2.h, строка 520 · prototype

```
FilteredNormalizer2::~FilteredNormalizer2()
```

Комментарий исходника

```
Destructor.
@stable ICU 4.4
```

<a id="sym-1825571"></a>

## FilteredNormalizer2::normalize

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normalizer2.h, строка 536 · prototype

```
UnicodeString & FilteredNormalizer2::normalize(const UnicodeString & src,UnicodeString & dest,UErrorCode & errorCode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1825572"></a>

## FilteredNormalizer2::normalizeUTF8

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normalizer2.h, строка 565 · prototype

```
void FilteredNormalizer2::normalizeUTF8(uint32_t options,StringPiece src,ByteSink & sink,Edits * edits,UErrorCode & errorCode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1825573"></a>

## FilteredNormalizer2::normalizeSecondAndAppend

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normalizer2.h, строка 583 · prototype

```
UnicodeString & FilteredNormalizer2::normalizeSecondAndAppend(UnicodeString & first,const UnicodeString & second,UErrorCode & errorCode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1825574"></a>

## FilteredNormalizer2::append

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normalizer2.h, строка 601 · prototype

```
UnicodeString & FilteredNormalizer2::append(UnicodeString & first,const UnicodeString & second,UErrorCode & errorCode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1825575"></a>

## FilteredNormalizer2::getDecomposition

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normalizer2.h, строка 617 · prototype

```
UBool FilteredNormalizer2::getDecomposition(UChar32 c,UnicodeString & decomposition) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1825576"></a>

## FilteredNormalizer2::getRawDecomposition

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normalizer2.h, строка 631 · prototype

```
UBool FilteredNormalizer2::getRawDecomposition(UChar32 c,UnicodeString & decomposition) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1825577"></a>

## FilteredNormalizer2::composePair

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normalizer2.h, строка 644 · prototype

```
UChar32 FilteredNormalizer2::composePair(UChar32 a,UChar32 b) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1825578"></a>

## FilteredNormalizer2::getCombiningClass

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normalizer2.h, строка 655 · prototype

```
uint8_t FilteredNormalizer2::getCombiningClass(UChar32 c) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1825579"></a>

## FilteredNormalizer2::isNormalized

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normalizer2.h, строка 669 · prototype

```
UBool FilteredNormalizer2::isNormalized(const UnicodeString & s,UErrorCode & errorCode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1825580"></a>

## FilteredNormalizer2::isNormalizedUTF8

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normalizer2.h, строка 692 · prototype

```
UBool FilteredNormalizer2::isNormalizedUTF8(StringPiece s,UErrorCode & errorCode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1825581"></a>

## FilteredNormalizer2::quickCheck

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normalizer2.h, строка 705 · prototype

```
UNormalizationCheckResult FilteredNormalizer2::quickCheck(const UnicodeString & s,UErrorCode & errorCode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1825582"></a>

## FilteredNormalizer2::spanQuickCheckYes

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normalizer2.h, строка 718 · prototype

```
int32_t FilteredNormalizer2::spanQuickCheckYes(const UnicodeString & s,UErrorCode & errorCode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1825583"></a>

## FilteredNormalizer2::hasBoundaryBefore

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normalizer2.h, строка 728 · prototype

```
UBool FilteredNormalizer2::hasBoundaryBefore(UChar32 c) const
```

Комментарий исходника

```
Tests if the character always has a normalization boundary before it,
regardless of context.
For details see the Normalizer2 base class documentation.
@param c character to test
@return TRUE if c has a normalization boundary before it
@stable ICU 4.4
```

<a id="sym-1825584"></a>

## FilteredNormalizer2::hasBoundaryAfter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normalizer2.h, строка 738 · prototype

```
UBool FilteredNormalizer2::hasBoundaryAfter(UChar32 c) const
```

Комментарий исходника

```
Tests if the character always has a normalization boundary after it,
regardless of context.
For details see the Normalizer2 base class documentation.
@param c character to test
@return TRUE if c has a normalization boundary after it
@stable ICU 4.4
```

<a id="sym-1825585"></a>

## FilteredNormalizer2::isInert

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normalizer2.h, строка 747 · prototype

```
UBool FilteredNormalizer2::isInert(UChar32 c) const
```

Комментарий исходника

```
Tests if the character is normalization-inert.
For details see the Normalizer2 base class documentation.
@param c character to test
@return TRUE if c is normalization-inert
@stable ICU 4.4
```

<a id="sym-1825586"></a>

## FilteredNormalizer2::normalize

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normalizer2.h, строка 750 · prototype

```
UnicodeString & FilteredNormalizer2::normalize(const UnicodeString & src,UnicodeString & dest,USetSpanCondition spanCondition,UErrorCode & errorCode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1825587"></a>

## FilteredNormalizer2::normalizeUTF8

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normalizer2.h, строка 756 · prototype

```
void FilteredNormalizer2::normalizeUTF8(uint32_t options,const char * src,int32_t length,ByteSink & sink,Edits * edits,USetSpanCondition spanCondition,UErrorCode & errorCode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1825588"></a>

## FilteredNormalizer2::normalizeSecondAndAppend

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normalizer2.h, строка 762 · prototype

```
UnicodeString & FilteredNormalizer2::normalizeSecondAndAppend(UnicodeString & first,const UnicodeString & second,UBool doNormalize,UErrorCode & errorCode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1825589"></a>

## Normalizer::Normalizer

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normlzr.h, строка 158 · prototype

```
Normalizer::Normalizer(const UnicodeString & str,UNormalizationMode mode)
```

Комментарий исходника

```
Creates a new <code>Normalizer</code> object for iterating over the
normalized form of a given string.
<p>
@param str   The string to be normalized.  The normalization
             will start at the beginning of the string.

@param mode  The normalization mode.
@deprecated ICU 56 Use Normalizer2 instead.
```

<a id="sym-1825590"></a>

## Normalizer::Normalizer

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normlzr.h, строка 171 · prototype

```
Normalizer::Normalizer(ConstChar16Ptr str,int32_t length,UNormalizationMode mode)
```

Комментарий исходника

```
Creates a new <code>Normalizer</code> object for iterating over the
normalized form of a given string.
<p>
@param str   The string to be normalized.  The normalization
             will start at the beginning of the string.

@param length Length of the string, or -1 if NUL-terminated.
@param mode  The normalization mode.
@deprecated ICU 56 Use Normalizer2 instead.
```

<a id="sym-1825591"></a>

## Normalizer::Normalizer

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normlzr.h, строка 183 · prototype

```
Normalizer::Normalizer(const CharacterIterator & iter,UNormalizationMode mode)
```

Комментарий исходника

```
Creates a new <code>Normalizer</code> object for iterating over the
normalized form of the given text.
<p>
@param iter  The input text to be normalized.  The normalization
             will start at the beginning of the string.

@param mode  The normalization mode.
@deprecated ICU 56 Use Normalizer2 instead.
```

<a id="sym-1825592"></a>

## Normalizer::Normalizer

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normlzr.h, строка 191 · prototype

```
Normalizer::Normalizer(const Normalizer & copy)
```

Комментарий исходника

```
Copy constructor.
@param copy The object to be copied.
@deprecated ICU 56 Use Normalizer2 instead.
```

<a id="sym-1825593"></a>

## Normalizer::~Normalizer

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normlzr.h, строка 197 · prototype

```
Normalizer::~Normalizer()
```

Комментарий исходника

```
Destructor
@deprecated ICU 56 Use Normalizer2 instead.
```

<a id="sym-1825594"></a>

## Normalizer::normalize

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normlzr.h, строка 219 · prototype

```
void U_EXPORT2 Normalizer::normalize(const UnicodeString & source,UNormalizationMode mode,int32_t options,UnicodeString & result,UErrorCode & status)
```

Комментарий исходника

```
Normalizes a <code>UnicodeString</code> according to the specified normalization mode.
This is a wrapper for unorm_normalize(), using UnicodeString's.

The <code>options</code> parameter specifies which optional
<code>Normalizer</code> features are to be enabled for this operation.

@param source    the input string to be normalized.
@param mode      the normalization mode
@param options   the optional features to be enabled (0 for no options)
@param result    The normalized string (on output).
@param status    The error code.
@deprecated ICU 56 Use Normalizer2 instead.
```

<a id="sym-1825595"></a>

## Normalizer::compose

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normlzr.h, строка 241 · prototype

```
void U_EXPORT2 Normalizer::compose(const UnicodeString & source,UBool compat,int32_t options,UnicodeString & result,UErrorCode & status)
```

Комментарий исходника

```
Compose a <code>UnicodeString</code>.
This is equivalent to normalize() with mode UNORM_NFC or UNORM_NFKC.
This is a wrapper for unorm_normalize(), using UnicodeString's.

The <code>options</code> parameter specifies which optional
<code>Normalizer</code> features are to be enabled for this operation.

@param source    the string to be composed.
@param compat    Perform compatibility decomposition before composition.
                 If this argument is <code>FALSE</code>, only canonical
                 decomposition will be performed.
@param options   the optional features to be enabled (0 for no options)
@param result    The composed string (on output).
@param status    The error code.
@deprecated ICU 56 Use Normalizer2 instead.
```

<a id="sym-1825596"></a>

## Normalizer::decompose

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normlzr.h, строка 263 · prototype

```
void U_EXPORT2 Normalizer::decompose(const UnicodeString & source,UBool compat,int32_t options,UnicodeString & result,UErrorCode & status)
```

Комментарий исходника

```
Static method to decompose a <code>UnicodeString</code>.
This is equivalent to normalize() with mode UNORM_NFD or UNORM_NFKD.
This is a wrapper for unorm_normalize(), using UnicodeString's.

The <code>options</code> parameter specifies which optional
<code>Normalizer</code> features are to be enabled for this operation.

@param source    the string to be decomposed.
@param compat    Perform compatibility decomposition.
                 If this argument is <code>FALSE</code>, only canonical
                 decomposition will be performed.
@param options   the optional features to be enabled (0 for no options)
@param result    The decomposed string (on output).
@param status    The error code.
@deprecated ICU 56 Use Normalizer2 instead.
```

<a id="sym-1825597"></a>

## Normalizer::quickCheck

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normlzr.h, строка 289 · prototype

```
UNormalizationCheckResult Normalizer::quickCheck(const UnicodeString & source,UNormalizationMode mode,UErrorCode & status)
```

[Разбор связанной реализации](symbols-1826.md#sym-1825634)

<a id="sym-1825598"></a>

## Normalizer::quickCheck

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normlzr.h, строка 305 · prototype

```
UNormalizationCheckResult Normalizer::quickCheck(const UnicodeString & source,UNormalizationMode mode,int32_t options,UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825599"></a>

## Normalizer::isNormalized

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normlzr.h, строка 328 · prototype

```
UBool Normalizer::isNormalized(const UnicodeString & src,UNormalizationMode mode,UErrorCode & errorCode)
```

[Разбор связанной реализации](symbols-1826.md#sym-1825635)

<a id="sym-1825600"></a>

## Normalizer::isNormalized

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normlzr.h, строка 346 · prototype

```
UBool Normalizer::isNormalized(const UnicodeString & src,UNormalizationMode mode,int32_t options,UErrorCode & errorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825601"></a>

## Normalizer::concatenate

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normlzr.h, строка 378 · prototype

```
UnicodeString & U_EXPORT2 Normalizer::concatenate(const UnicodeString & left,const UnicodeString & right,UnicodeString & result,UNormalizationMode mode,int32_t options,UErrorCode & errorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825602"></a>

## Normalizer::compare

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normlzr.h, строка 449 · prototype

```
int32_t Normalizer::compare(const UnicodeString & s1,const UnicodeString & s2,uint32_t options,UErrorCode & errorCode)
```

[Разбор связанной реализации](symbols-1826.md#sym-1825636)

<a id="sym-1825603"></a>

## Normalizer::current

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normlzr.h, строка 466 · prototype

```
UChar32 Normalizer::current(void)
```

Комментарий исходника

```
Return the current character in the normalized text.
current() may need to normalize some text at getIndex().
The getIndex() is not changed.

@return the current normalized code point
@deprecated ICU 56 Use Normalizer2 instead.
```

<a id="sym-1825604"></a>

## Normalizer::first

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normlzr.h, строка 476 · prototype

```
UChar32 Normalizer::first(void)
```

Комментарий исходника

```
Return the first character in the normalized text.
This is equivalent to setIndexOnly(startIndex()) followed by next().
(Post-increment semantics.)

@return the first normalized code point
@deprecated ICU 56 Use Normalizer2 instead.
```

<a id="sym-1825605"></a>

## Normalizer::last

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normlzr.h, строка 486 · prototype

```
UChar32 Normalizer::last(void)
```

Комментарий исходника

```
Return the last character in the normalized text.
This is equivalent to setIndexOnly(endIndex()) followed by previous().
(Pre-decrement semantics.)

@return the last normalized code point
@deprecated ICU 56 Use Normalizer2 instead.
```

<a id="sym-1825606"></a>

## Normalizer::next

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normlzr.h, строка 502 · prototype

```
UChar32 Normalizer::next(void)
```

Комментарий исходника

```
Return the next character in the normalized text.
(Post-increment semantics.)
If the end of the text has already been reached, DONE is returned.
The DONE value could be confused with a U+FFFF non-character code point
in the text. If this is possible, you can test getIndex()<endIndex()
before calling next(), or (getIndex()<endIndex() || last()!=DONE)
after calling next(). (Calling last() will change the iterator state!)

The C API unorm_next() is more efficient and does not have this ambiguity.

@return the next normalized code point
@deprecated ICU 56 Use Normalizer2 instead.
```

<a id="sym-1825607"></a>

## Normalizer::previous

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normlzr.h, строка 518 · prototype

```
UChar32 Normalizer::previous(void)
```

Комментарий исходника

```
Return the previous character in the normalized text and decrement.
(Pre-decrement semantics.)
If the beginning of the text has already been reached, DONE is returned.
The DONE value could be confused with a U+FFFF non-character code point
in the text. If this is possible, you can test
(getIndex()>startIndex() || first()!=DONE). (Calling first() will change
the iterator state!)

The C API unorm_previous() is more efficient and does not have this ambiguity.

@return the previous normalized code point
@deprecated ICU 56 Use Normalizer2 instead.
```

<a id="sym-1825608"></a>

## Normalizer::setIndexOnly

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normlzr.h, строка 529 · prototype

```
void Normalizer::setIndexOnly(int32_t index)
```

Комментарий исходника

```
Set the iteration position in the input text that is being normalized,
without any immediate normalization.
After setIndexOnly(), getIndex() will return the same index that is
specified here.

@param index the desired index in the input text.
@deprecated ICU 56 Use Normalizer2 instead.
```

<a id="sym-1825609"></a>

## Normalizer::reset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normlzr.h, строка 536 · prototype

```
void Normalizer::reset(void)
```

Комментарий исходника

```
Reset the index to the beginning of the text.
This is equivalent to setIndexOnly(startIndex)).
@deprecated ICU 56 Use Normalizer2 instead.
```

<a id="sym-1825610"></a>

## Normalizer::getIndex

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normlzr.h, строка 552 · prototype

```
int32_t Normalizer::getIndex(void) const
```

Комментарий исходника

```
Retrieve the current iteration position in the input text that is
being normalized.

A following call to next() will return a normalized code point from
the input text at or after this index.

After a call to previous(), getIndex() will point at or before the
position in the input text where the normalized code point
was returned from with previous().

@return the current index in the input text
@deprecated ICU 56 Use Normalizer2 instead.
```

<a id="sym-1825611"></a>

## Normalizer::startIndex

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normlzr.h, строка 562 · prototype

```
int32_t Normalizer::startIndex(void) const
```

Комментарий исходника

```
Retrieve the index of the start of the input text. This is the begin index
of the <code>CharacterIterator</code> or the start (i.e. index 0) of the string
over which this <code>Normalizer</code> is iterating.

@return the smallest index in the input text where the Normalizer operates
@deprecated ICU 56 Use Normalizer2 instead.
```

<a id="sym-1825612"></a>

## Normalizer::endIndex

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normlzr.h, строка 574 · prototype

```
int32_t Normalizer::endIndex(void) const
```

Комментарий исходника

```
Retrieve the index of the end of the input text. This is the end index
of the <code>CharacterIterator</code> or the length of the string
over which this <code>Normalizer</code> is iterating.
This end index is exclusive, i.e., the Normalizer operates only on characters
before this index.

@return the first index in the input text where the Normalizer does not operate
@deprecated ICU 56 Use Normalizer2 instead.
```

<a id="sym-1825613"></a>

## Normalizer::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normlzr.h, строка 584 · prototype

```
UBool Normalizer::operator ==(const Normalizer & that) const
```

Комментарий исходника

```
Returns TRUE when both iterators refer to the same character in the same
input text.

@param that a Normalizer object to compare this one to
@return comparison result
@deprecated ICU 56 Use Normalizer2 instead.
```

<a id="sym-1825614"></a>

## Normalizer::operator !=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normlzr.h, строка 594 · prototype

```
UBool Normalizer::operator !=(const Normalizer & that) const
```

[Разбор связанной реализации](symbols-1826.md#sym-1825633)

Комментарий исходника

```
Returns FALSE when both iterators refer to the same character in the same
input text.

@param that a Normalizer object to compare this one to
@return comparison result
@deprecated ICU 56 Use Normalizer2 instead.
```

<a id="sym-1825615"></a>

## Normalizer::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normlzr.h, строка 602 · prototype

```
Normalizer * Normalizer::clone(void) const
```

Комментарий исходника

```
Returns a pointer to a new Normalizer that is a clone of this one.
The caller is responsible for deleting the new clone.
@return a pointer to a new Normalizer
@deprecated ICU 56 Use Normalizer2 instead.
```

<a id="sym-1825616"></a>

## Normalizer::hashCode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normlzr.h, строка 610 · prototype

```
int32_t Normalizer::hashCode(void) const
```

Комментарий исходника

```
Generates a hash code for this iterator.

@return the hash code
@deprecated ICU 56 Use Normalizer2 instead.
```

<a id="sym-1825617"></a>

## Normalizer::setMode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normlzr.h, строка 631 · prototype

```
void Normalizer::setMode(UNormalizationMode newMode)
```

Комментарий исходника

```
Set the normalization mode for this object.
<p>
<b>Note:</b>If the normalization mode is changed while iterating
over a string, calls to {@link #next() } and {@link #previous() } may
return previously buffers characters in the old normalization mode
until the iteration is able to re-sync at the next base character.
It is safest to call {@link #setIndexOnly }, {@link #reset() },
{@link #setText }, {@link #first() },
{@link #last() }, etc. after calling <code>setMode</code>.
<p>
@param newMode the new mode for this <code>Normalizer</code>.
@see #getUMode
@deprecated ICU 56 Use Normalizer2 instead.
```

<a id="sym-1825618"></a>

## Normalizer::getUMode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normlzr.h, строка 643 · prototype

```
UNormalizationMode Normalizer::getUMode(void) const
```

Комментарий исходника

```
Return the normalization mode for this object.

This is an unusual name because there used to be a getMode() that
returned a different type.

@return the mode for this <code>Normalizer</code>
@see #setMode
@deprecated ICU 56 Use Normalizer2 instead.
```

<a id="sym-1825619"></a>

## Normalizer::setOption

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normlzr.h, строка 661 · prototype

```
void Normalizer::setOption(int32_t option,UBool value)
```

Комментарий исходника

```
Set options that affect this <code>Normalizer</code>'s operation.
Options do not change the basic composition or decomposition operation
that is being performed, but they control whether
certain optional portions of the operation are done.
Currently the only available option is obsolete.

It is possible to specify multiple options that are all turned on or off.

@param   option  the option(s) whose value is/are to be set.
@param   value   the new setting for the option.  Use <code>TRUE</code> to
                 turn the option(s) on and <code>FALSE</code> to turn it/them off.

@see #getOption
@deprecated ICU 56 Use Normalizer2 instead.
```

<a id="sym-1825620"></a>

## Normalizer::getOption

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normlzr.h, строка 674 · prototype

```
UBool Normalizer::getOption(int32_t option) const
```

Комментарий исходника

```
Determine whether an option is turned on or off.
If multiple options are specified, then the result is TRUE if any
of them are set.
<p>
@param option the option(s) that are to be checked
@return TRUE if any of the option(s) are set
@see #setOption
@deprecated ICU 56 Use Normalizer2 instead.
```

<a id="sym-1825621"></a>

## Normalizer::setText

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normlzr.h, строка 684 · prototype

```
void Normalizer::setText(const UnicodeString & newText,UErrorCode & status)
```

Комментарий исходника

```
Set the input text over which this <code>Normalizer</code> will iterate.
The iteration position is set to the beginning.

@param newText a string that replaces the current input text
@param status a UErrorCode
@deprecated ICU 56 Use Normalizer2 instead.
```

<a id="sym-1825622"></a>

## Normalizer::setText

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normlzr.h, строка 695 · prototype

```
void Normalizer::setText(const CharacterIterator & newText,UErrorCode & status)
```

Комментарий исходника

```
Set the input text over which this <code>Normalizer</code> will iterate.
The iteration position is set to the beginning.

@param newText a CharacterIterator object that replaces the current input text
@param status a UErrorCode
@deprecated ICU 56 Use Normalizer2 instead.
```

<a id="sym-1825623"></a>

## Normalizer::setText

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normlzr.h, строка 707 · prototype

```
void Normalizer::setText(ConstChar16Ptr newText,int32_t length,UErrorCode & status)
```

Комментарий исходника

```
Set the input text over which this <code>Normalizer</code> will iterate.
The iteration position is set to the beginning.

@param newText a string that replaces the current input text
@param length the length of the string, or -1 if NUL-terminated
@param status a UErrorCode
@deprecated ICU 56 Use Normalizer2 instead.
```

<a id="sym-1825624"></a>

## Normalizer::getText

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normlzr.h, строка 716 · prototype

```
void Normalizer::getText(UnicodeString & result)
```

Комментарий исходника

```
Copies the input text into the UnicodeString argument.

@param result Receives a copy of the text under iteration.
@deprecated ICU 56 Use Normalizer2 instead.
```

<a id="sym-1825625"></a>

## Normalizer::getStaticClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normlzr.h, строка 723 · prototype

```
UClassID U_EXPORT2 Normalizer::getStaticClassID()
```

Комментарий исходника

```
ICU "poor man's RTTI", returns a UClassID for this class.
@returns a UClassID for this class.
@deprecated ICU 56 Use Normalizer2 instead.
```

<a id="sym-1825626"></a>

## Normalizer::getDynamicClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normlzr.h, строка 731 · prototype

```
UClassID Normalizer::getDynamicClassID() const
```

Комментарий исходника

```
ICU "poor man's RTTI", returns a UClassID for the actual class.
@return a UClassID for the actual class.
@deprecated ICU 56 Use Normalizer2 instead.
```

<a id="sym-1825627"></a>

## Normalizer::Normalizer

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normlzr.h, строка 738 · prototype

```
Normalizer::Normalizer()
```

Вхождение вызова · строки 738–738

```
738 В теле другой функции вызывается Normalizer(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1825628"></a>

## Normalizer::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normlzr.h, строка 739 · prototype

```
Normalizer & Normalizer::operator =(const Normalizer & that)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825629"></a>

## Normalizer::nextNormalize

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normlzr.h, строка 743 · prototype

```
UBool Normalizer::nextNormalize()
```

Комментарий исходника

```
Private utility methods for iteration
For documentation, see the source code
```

<a id="sym-1825630"></a>

## Normalizer::previousNormalize

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normlzr.h, строка 744 · prototype

```
UBool Normalizer::previousNormalize()
```

Реализация для этой записи пока не установлена.

<a id="sym-1825631"></a>

## Normalizer::init

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normlzr.h, строка 746 · prototype

```
void Normalizer::init()
```

Реализация для этой записи пока не установлена.

<a id="sym-1825632"></a>

## Normalizer::clearBuffer

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normlzr.h, строка 747 · prototype

```
void Normalizer::clearBuffer(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825633"></a>

## Normalizer::operator !=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normlzr.h, строка 776 · function

```
UBool Normalizer::operator !=(const Normalizer & other) const
```

AST · строки 776–777

```
777 Возвращает ! operator==(other)
```

<a id="sym-1825634"></a>

## Normalizer::quickCheck

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normlzr.h, строка 780 · function

```
UNormalizationCheckResult Normalizer::quickCheck(const UnicodeString & source,UNormalizationMode mode,UErrorCode & status)
```

Возвращает результат quickCheck с аргументами source, mode, 0, status. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 780–784

```
783 Возвращает quickCheck(source, mode, 0, status)
```

<a id="sym-1825635"></a>

## Normalizer::isNormalized

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normlzr.h, строка 787 · function

```
UBool Normalizer::isNormalized(const UnicodeString & source,UNormalizationMode mode,UErrorCode & status)
```

Возвращает результат isNormalized с аргументами source, mode, 0, status. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 787–791

```
790 Возвращает isNormalized(source, mode, 0, status)
```

<a id="sym-1825636"></a>

## Normalizer::compare

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/normlzr.h, строка 795 · function

```
int32_t Normalizer::compare(const UnicodeString & s1,const UnicodeString & s2,uint32_t options,UErrorCode & errorCode)
```

AST · строки 795–803

```
799 Возвращает unorm_compare(toUCharPtr(s1.getBuffer()), s1.length(), toUCharPtr(s2.getBuffer()), s2.length(), options, &errorCode)
```

<a id="sym-1825637"></a>

## NoUnit::base

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/nounit.h, строка 40 · prototype

```
NoUnit U_EXPORT2 NoUnit::base()
```

Комментарий исходника

```
Returns an instance for the base unit (dimensionless and no scaling).

@return               a NoUnit instance
@draft ICU 60
```

<a id="sym-1825638"></a>

## NoUnit::percent

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/nounit.h, строка 48 · prototype

```
NoUnit U_EXPORT2 NoUnit::percent()
```

Комментарий исходника

```
Returns an instance for percent, or 1/100 of a base unit.

@return               a NoUnit instance
@draft ICU 60
```

<a id="sym-1825639"></a>

## NoUnit::permille

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/nounit.h, строка 56 · prototype

```
NoUnit U_EXPORT2 NoUnit::permille()
```

Комментарий исходника

```
Returns an instance for permille, or 1/1000 of a base unit.

@return               a NoUnit instance
@draft ICU 60
```

<a id="sym-1825640"></a>

## NoUnit::NoUnit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/nounit.h, строка 62 · prototype

```
NoUnit::NoUnit(const NoUnit & other)
```

Комментарий исходника

```
Copy operator.
@draft ICU 60
```

<a id="sym-1825641"></a>

## NoUnit::~NoUnit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/nounit.h, строка 68 · prototype

```
NoUnit::~NoUnit()
```

Комментарий исходника

```
Destructor.
@draft ICU 60
```

<a id="sym-1825642"></a>

## NoUnit::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/nounit.h, строка 75 · prototype

```
UObject * NoUnit::clone() const
```

Комментарий исходника

```
Return a polymorphic clone of this object.  The result will
have the same class as returned by getDynamicClassID().
@draft ICU 60
```

<a id="sym-1825643"></a>

## NoUnit::getDynamicClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/nounit.h, строка 85 · prototype

```
UClassID NoUnit::getDynamicClassID() const
```

Комментарий исходника

```
Returns a unique class ID for this object POLYMORPHICALLY.
This method implements a simple form of RTTI used by ICU.
@return The class ID for this object. All objects of a given
class have the same class ID.  Objects of other classes have
different class IDs.
@draft ICU 60
```

<a id="sym-1825644"></a>

## NoUnit::getStaticClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/nounit.h, строка 93 · prototype

```
UClassID U_EXPORT2 NoUnit::getStaticClassID()
```

Комментарий исходника

```
Returns the class ID for this class. This is used to compare to
the return value of getDynamicClassID().
@return The class ID for all objects of this class.
@draft ICU 60
```

<a id="sym-1825645"></a>

## NoUnit::NoUnit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/nounit.h, строка 100 · prototype

```
NoUnit::NoUnit(const char * subtype)
```

Комментарий исходника

```
Constructor
@internal (private)
```

<a id="sym-1825646"></a>

## number::impl::touchRangeLocales

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 163 · prototype

```
void number::impl::touchRangeLocales(impl::RangeMacroProps & macros)
```

Комментарий исходника

```
Used for NumberRangeFormatter and implemented in numrange_fluent.cpp.
Declared here so it can be friended.

@internal
```

<a id="sym-1825647"></a>

## number::Notation::scientific

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 212 · prototype

```
ScientificNotation number::Notation::scientific()
```

Комментарий исходника

```
Print the number using scientific notation (also known as scientific form, standard index form, or standard form
in the UK). The format for scientific notation varies by locale; for example, many Western locales display the
number in the form "#E0", where the number is displayed with one digit before the decimal separator, zero or more
digits after the decimal separator, and the corresponding power of 10 displayed after the "E".

<p>
Example outputs in <em>en-US</em> when printing 8.765E4 through 8.765E-3:

<pre>
8.765E4
8.765E3
8.765E2
8.765E1
8.765E0
8.765E-1
8.765E-2
8.765E-3
0E0
</pre>

@return A ScientificNotation for chaining or passing to the NumberFormatter notation() setter.
@draft ICU 60
```

<a id="sym-1825648"></a>

## number::Notation::engineering

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 236 · prototype

```
ScientificNotation number::Notation::engineering()
```

Комментарий исходника

```
Print the number using engineering notation, a variant of scientific notation in which the exponent must be
divisible by 3.

<p>
Example outputs in <em>en-US</em> when printing 8.765E4 through 8.765E-3:

<pre>
87.65E3
8.765E3
876.5E0
87.65E0
8.765E0
876.5E-3
87.65E-3
8.765E-3
0E0
</pre>

@return A ScientificNotation for chaining or passing to the NumberFormatter notation() setter.
@draft ICU 60
```

<a id="sym-1825649"></a>

## number::Notation::compactShort

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 279 · prototype

```
CompactNotation number::Notation::compactShort()
```

Комментарий исходника

```
Print the number using short-form compact notation.

<p>
<em>Compact notation</em>, defined in Unicode Technical Standard #35 Part 3 Section 2.4.1, prints numbers with
localized prefixes or suffixes corresponding to different powers of ten. Compact notation is similar to
engineering notation in how it scales numbers.

<p>
Compact notation is ideal for displaying large numbers (over ~1000) to humans while at the same time minimizing
screen real estate.

<p>
In short form, the powers of ten are abbreviated. In <em>en-US</em>, the abbreviations are "K" for thousands, "M"
for millions, "B" for billions, and "T" for trillions. Example outputs in <em>en-US</em> when printing 8.765E7
through 8.765E0:

<pre>
88M
8.8M
876K
88K
8.8K
876
88
8.8
</pre>

<p>
When compact notation is specified without an explicit rounding precision, numbers are rounded off to the closest
integer after scaling the number by the corresponding power of 10, but with a digit shown after the decimal
separator if there is only one digit before the decimal separator. The default compact notation rounding precision
is equivalent to:

<pre>
Precision::integer().withMinDigits(2)
</pre>

@return A CompactNotation for passing to the NumberFormatter notation() setter.
@draft ICU 60
```

<a id="sym-1825650"></a>

## number::Notation::compactLong

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 303 · prototype

```
CompactNotation number::Notation::compactLong()
```

Комментарий исходника

```
Print the number using long-form compact notation. For more information on compact notation, see
{@link #compactShort}.

<p>
In long form, the powers of ten are spelled out fully. Example outputs in <em>en-US</em> when printing 8.765E7
through 8.765E0:

<pre>
88 million
8.8 million
876 thousand
88 thousand
8.8 thousand
876
88
8.8
</pre>

@return A CompactNotation for passing to the NumberFormatter notation() setter.
@draft ICU 60
```

<a id="sym-1825651"></a>

## number::Notation::simple

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 329 · prototype

```
SimpleNotation number::Notation::simple()
```

Комментарий исходника

```
Print the number using simple notation without any scaling by powers of ten. This is the default behavior.

<p>
Since this is the default behavior, this method needs to be called only when it is necessary to override a
previous setting.

<p>
Example outputs in <em>en-US</em> when printing 8.765E7 through 8.765E0:

<pre>
87,650,000
8,765,000
876,500
87,650
8,765
876.5
87.65
8.765
</pre>

@return A SimpleNotation for passing to the NumberFormatter notation() setter.
@draft ICU 60
```

<a id="sym-1825652"></a>

## number::Notation::Notation

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 359 · function

```
number::Notation::Notation(const NotationType & type,const NotationUnion & union_)
```

AST · строки 359–359

```
359 Инициализирует — : fType(type), fUnion(union_)
359 Пустое тело функции.
```

<a id="sym-1825653"></a>

## number::Notation::Notation

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 361 · function

```
number::Notation::Notation(UErrorCode errorCode)
```

AST · строки 361–363

```
361 Инициализирует — : fType(NTN_ERROR)
362 Записывает в fUnion.errorCode значение errorCode
```

<a id="sym-1825654"></a>

## number::Notation::Notation

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 365 · function

```
number::Notation::Notation()
```

AST · строки 365–365

```
365 Инициализирует — : fType(NTN_SIMPLE), fUnion()
365 Пустое тело функции.
```

<a id="sym-1825655"></a>

## number::Notation::copyErrorTo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 367 · function

```
UBool number::Notation::copyErrorTo(UErrorCode & status) const
```

AST · строки 367–373

```
368 Если (fType == NTN_ERROR)
369   Записывает в status значение fUnion.errorCode
370   Возвращает TRUE
372 Возвращает FALSE
```

<a id="sym-1825656"></a>

## number::ScientificNotation::withMinExponentDigits

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 411 · prototype

```
ScientificNotation number::ScientificNotation::withMinExponentDigits(int32_t minExponentDigits) const
```

Комментарий исходника

```
Sets the minimum number of digits to show in the exponent of scientific notation, padding with zeros if
necessary. Useful for fixed-width display.

<p>
For example, with minExponentDigits=2, the number 123 will be printed as "1.23E02" in <em>en-US</em> instead of
the default "1.23E2".

@param minExponentDigits
           The minimum number of digits to show in the exponent.
@return A ScientificNotation, for chaining.
@draft ICU 60
```

<a id="sym-1825657"></a>

## number::ScientificNotation::withExponentSignDisplay

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 426 · prototype

```
ScientificNotation number::ScientificNotation::withExponentSignDisplay(UNumberSignDisplay exponentSignDisplay) const
```

Комментарий исходника

```
Sets whether to show the sign on positive and negative exponents in scientific notation. The default is AUTO,
showing the minus sign but not the plus sign.

<p>
For example, with exponentSignDisplay=ALWAYS, the number 123 will be printed as "1.23E+2" in <em>en-US</em>
instead of the default "1.23E2".

@param exponentSignDisplay
           The strategy for displaying the sign in the exponent.
@return A ScientificNotation, for chaining.
@draft ICU 60
```

<a id="sym-1825658"></a>

## number::ScientificNotation::ScientificNotation

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 433 · prototype

```
number::ScientificNotation::ScientificNotation(int8_t fEngineeringInterval,bool fRequireMinInt,impl::digits_t fMinExponentDigits,UNumberSignDisplay fExponentSignDisplay)
```

Комментарий исходника

```
Raw constructor for NumberPropertyMapper
```

<a id="sym-1825659"></a>

## number::Precision::unlimited

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 477 · prototype

```
Precision number::Precision::unlimited()
```

Комментарий исходника

```
Show all available digits to full precision.

<p>
<strong>NOTE:</strong> When formatting a <em>double</em>, this method, along with {@link #minFraction} and
{@link #minSignificantDigits}, will trigger complex algorithm similar to <em>Dragon4</em> to determine the
low-order digits and the number of digits to display based on the value of the double.
If the number of fraction places or significant digits can be bounded, consider using {@link #maxFraction}
or {@link #maxSignificantDigits} instead to maximize performance.
For more information, read the following blog post.

<p>
http://www.serpentine.com/blog/2011/06/29/here-be-dragons-advances-in-problems-you-didnt-even-know-you-had/

@return A Precision for chaining or passing to the NumberFormatter precision() setter.
@draft ICU 60
```

<a id="sym-1825660"></a>

## number::Precision::integer

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 485 · prototype

```
FractionPrecision number::Precision::integer()
```

Комментарий исходника

```
Show numbers rounded if necessary to the nearest integer.

@return A FractionPrecision for chaining or passing to the NumberFormatter precision() setter.
@draft ICU 60
```

<a id="sym-1825661"></a>

## number::Precision::fixedFraction

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 514 · prototype

```
FractionPrecision number::Precision::fixedFraction(int32_t minMaxFractionPlaces)
```

Комментарий исходника

```
Show numbers rounded if necessary to a certain number of fraction places (numerals after the decimal separator).
Additionally, pad with zeros to ensure that this number of places are always shown.

<p>
Example output with minMaxFractionPlaces = 3:

<p>
87,650.000<br>
8,765.000<br>
876.500<br>
87.650<br>
8.765<br>
0.876<br>
0.088<br>
0.009<br>
0.000 (zero)

<p>
This method is equivalent to {@link #minMaxFraction} with both arguments equal.

@param minMaxFractionPlaces
           The minimum and maximum number of numerals to display after the decimal separator (rounding if too
           long or padding with zeros if too short).
@return A FractionPrecision for chaining or passing to the NumberFormatter precision() setter.
@draft ICU 60
```

<a id="sym-1825662"></a>

## number::Precision::minFraction

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 529 · prototype

```
FractionPrecision number::Precision::minFraction(int32_t minFractionPlaces)
```

Комментарий исходника

```
Always show at least a certain number of fraction places after the decimal separator, padding with zeros if
necessary. Do not perform rounding (display numbers to their full precision).

<p>
<strong>NOTE:</strong> If you are formatting <em>doubles</em>, see the performance note in {@link #unlimited}.

@param minFractionPlaces
           The minimum number of numerals to display after the decimal separator (padding with zeros if
           necessary).
@return A FractionPrecision for chaining or passing to the NumberFormatter precision() setter.
@draft ICU 60
```

<a id="sym-1825663"></a>

## number::Precision::maxFraction

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 541 · prototype

```
FractionPrecision number::Precision::maxFraction(int32_t maxFractionPlaces)
```

Комментарий исходника

```
Show numbers rounded if necessary to a certain number of fraction places (numerals after the decimal separator).
Unlike the other fraction rounding strategies, this strategy does <em>not</em> pad zeros to the end of the
number.

@param maxFractionPlaces
           The maximum number of numerals to display after the decimal mark (rounding if necessary).
@return A FractionPrecision for chaining or passing to the NumberFormatter precision() setter.
@draft ICU 60
```

<a id="sym-1825664"></a>

## number::Precision::minMaxFraction

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 556 · prototype

```
FractionPrecision number::Precision::minMaxFraction(int32_t minFractionPlaces,int32_t maxFractionPlaces)
```

Комментарий исходника

```
Show numbers rounded if necessary to a certain number of fraction places (numerals after the decimal separator);
in addition, always show at least a certain number of places after the decimal separator, padding with zeros if
necessary.

@param minFractionPlaces
           The minimum number of numerals to display after the decimal separator (padding with zeros if
           necessary).
@param maxFractionPlaces
           The maximum number of numerals to display after the decimal separator (rounding if necessary).
@return A FractionPrecision for chaining or passing to the NumberFormatter precision() setter.
@draft ICU 60
```

<a id="sym-1825665"></a>

## number::Precision::fixedSignificantDigits

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 571 · prototype

```
SignificantDigitsPrecision number::Precision::fixedSignificantDigits(int32_t minMaxSignificantDigits)
```

Комментарий исходника

```
Show numbers rounded if necessary to a certain number of significant digits or significant figures. Additionally,
pad with zeros to ensure that this number of significant digits/figures are always shown.

<p>
This method is equivalent to {@link #minMaxSignificantDigits} with both arguments equal.

@param minMaxSignificantDigits
           The minimum and maximum number of significant digits to display (rounding if too long or padding with
           zeros if too short).
@return A precision for chaining or passing to the NumberFormatter precision() setter.
@draft ICU 62
```

<a id="sym-1825666"></a>

## number::Precision::minSignificantDigits

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 585 · prototype

```
SignificantDigitsPrecision number::Precision::minSignificantDigits(int32_t minSignificantDigits)
```

Комментарий исходника

```
Always show at least a certain number of significant digits/figures, padding with zeros if necessary. Do not
perform rounding (display numbers to their full precision).

<p>
<strong>NOTE:</strong> If you are formatting <em>doubles</em>, see the performance note in {@link #unlimited}.

@param minSignificantDigits
           The minimum number of significant digits to display (padding with zeros if too short).
@return A precision for chaining or passing to the NumberFormatter precision() setter.
@draft ICU 62
```

<a id="sym-1825667"></a>

## number::Precision::maxSignificantDigits

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 595 · prototype

```
SignificantDigitsPrecision number::Precision::maxSignificantDigits(int32_t maxSignificantDigits)
```

Комментарий исходника

```
Show numbers rounded if necessary to a certain number of significant digits/figures.

@param maxSignificantDigits
           The maximum number of significant digits to display (rounding if too long).
@return A precision for chaining or passing to the NumberFormatter precision() setter.
@draft ICU 62
```

<a id="sym-1825668"></a>

## number::Precision::minMaxSignificantDigits

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 608 · prototype

```
SignificantDigitsPrecision number::Precision::minMaxSignificantDigits(int32_t minSignificantDigits,int32_t maxSignificantDigits)
```

Комментарий исходника

```
Show numbers rounded if necessary to a certain number of significant digits/figures; in addition, always show at
least a certain number of significant digits, padding with zeros if necessary.

@param minSignificantDigits
           The minimum number of significant digits to display (padding with zeros if necessary).
@param maxSignificantDigits
           The maximum number of significant digits to display (rounding if necessary).
@return A precision for chaining or passing to the NumberFormatter precision() setter.
@draft ICU 62
```

<a id="sym-1825669"></a>

## number::Precision::increment

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 630 · prototype

```
IncrementPrecision number::Precision::increment(double roundingIncrement)
```

Комментарий исходника

```
Show numbers rounded if necessary to the closest multiple of a certain rounding increment. For example, if the
rounding increment is 0.5, then round 1.2 to 1 and round 1.3 to 1.5.

<p>
In order to ensure that numbers are padded to the appropriate number of fraction places, call
withMinFraction() on the return value of this method.
For example, to round to the nearest 0.5 and always display 2 numerals after the
decimal separator (to display 1.2 as "1.00" and 1.3 as "1.50"), you can run:

<pre>
Precision::increment(0.5).withMinFraction(2)
</pre>

@param roundingIncrement
           The increment to which to round numbers.
@return A precision for chaining or passing to the NumberFormatter precision() setter.
@draft ICU 60
```

<a id="sym-1825670"></a>

## number::Precision::currency

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 649 · prototype

```
CurrencyPrecision number::Precision::currency(UCurrencyUsage currencyUsage)
```

Комментарий исходника

```
Show numbers rounded and padded according to the rules for the currency unit. The most common
rounding precision settings for currencies include <code>Precision::fixedFraction(2)</code>,
<code>Precision::integer()</code>, and <code>Precision::increment(0.05)</code> for cash transactions
("nickel rounding").

<p>
The exact rounding details will be resolved at runtime based on the currency unit specified in the
NumberFormatter chain. To round according to the rules for one currency while displaying the symbol for another
currency, the withCurrency() method can be called on the return value of this method.

@param currencyUsage
           Either STANDARD (for digital transactions) or CASH (for transactions where the rounding increment may
           be limited by the available denominations of cash or coins).
@return A CurrencyPrecision for chaining or passing to the NumberFormatter precision() setter.
@draft ICU 60
```

<a id="sym-1825671"></a>

## number::Precision::Precision

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 707 · function

```
number::Precision::Precision(const PrecisionType & type,const PrecisionUnion & union_,UNumberFormatRoundingMode roundingMode)
```

AST · строки 707–709

```
709 Инициализирует — : fType(type), fUnion(union_), fRoundingMode(roundingMode)
709 Пустое тело функции.
```

<a id="sym-1825672"></a>

## number::Precision::Precision

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 711 · function

```
number::Precision::Precision(UErrorCode errorCode)
```

AST · строки 711–713

```
711 Инициализирует — : fType(RND_ERROR)
712 Записывает в fUnion.errorCode значение errorCode
```

<a id="sym-1825673"></a>

## number::Precision::Precision

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 715 · function

```
number::Precision::Precision()
```

AST · строки 715–715

```
715 Инициализирует — : fType(RND_BOGUS)
715 Пустое тело функции.
```

<a id="sym-1825674"></a>

## number::Precision::isBogus

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 717 · function

```
bool number::Precision::isBogus() const
```

Результат определяет оператор == для левого операнда fType и правого операнда RND_BOGUS.

AST · строки 717–719

```
718 Возвращает fType == RND_BOGUS
```

<a id="sym-1825675"></a>

## number::Precision::copyErrorTo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 721 · function

```
UBool number::Precision::copyErrorTo(UErrorCode & status) const
```

AST · строки 721–727

```
722 Если (fType == RND_ERROR)
723   Записывает в status значение fUnion.errorCode
724   Возвращает TRUE
726 Возвращает FALSE
```

<a id="sym-1825676"></a>

## number::Precision::withCurrency

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 730 · prototype

```
Precision number::Precision::withCurrency(const CurrencyUnit & currency,UErrorCode & status) const
```

Комментарий исходника

```
On the parent type so that this method can be called internally on Precision instances.
```

<a id="sym-1825677"></a>

## number::Precision::constructFraction

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 732 · prototype

```
FractionPrecision number::Precision::constructFraction(int32_t minFrac,int32_t maxFrac)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825678"></a>

## number::Precision::constructSignificant

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 734 · prototype

```
Precision number::Precision::constructSignificant(int32_t minSig,int32_t maxSig)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825679"></a>

## number::Precision::constructFractionSignificant

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 737 · prototype

```
Precision number::Precision::constructFractionSignificant(const FractionPrecision & base,int32_t minSig,int32_t maxSig)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825680"></a>

## number::Precision::constructIncrement

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 739 · prototype

```
IncrementPrecision number::Precision::constructIncrement(double increment,int32_t minFrac)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825681"></a>

## number::Precision::constructCurrency

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 741 · prototype

```
CurrencyPrecision number::Precision::constructCurrency(UCurrencyUsage usage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825682"></a>

## number::Precision::constructPassThrough

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 743 · prototype

```
Precision number::Precision::constructPassThrough()
```

Реализация для этой записи пока не установлена.

<a id="sym-1825683"></a>

## number::FractionPrecision::withMinDigits

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 794 · prototype

```
Precision number::FractionPrecision::withMinDigits(int32_t minSignificantDigits) const
```

Комментарий исходника

```
Ensure that no less than this number of significant digits are retained when rounding according to fraction
rules.

<p>
For example, with integer rounding, the number 3.141 becomes "3". However, with minimum figures set to 2, 3.141
becomes "3.1" instead.

<p>
This setting does not affect the number of trailing zeros. For example, 3.01 would print as "3", not "3.0".

@param minSignificantDigits
           The number of significant figures to guarantee.
@return A precision for chaining or passing to the NumberFormatter precision() setter.
@draft ICU 60
```

<a id="sym-1825684"></a>

## number::FractionPrecision::withMaxDigits

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 813 · prototype

```
Precision number::FractionPrecision::withMaxDigits(int32_t maxSignificantDigits) const
```

Комментарий исходника

```
Ensure that no more than this number of significant digits are retained when rounding according to fraction
rules.

<p>
For example, with integer rounding, the number 123.4 becomes "123". However, with maximum figures set to 2, 123.4
becomes "120" instead.

<p>
This setting does not affect the number of trailing zeros. For example, with fixed fraction of 2, 123.4 would
become "120.00".

@param maxSignificantDigits
           Round the number to no more than this number of significant figures.
@return A precision for chaining or passing to the NumberFormatter precision() setter.
@draft ICU 60
```

<a id="sym-1825685"></a>

## number::CurrencyPrecision::withCurrency

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 851 · prototype

```
Precision number::CurrencyPrecision::withCurrency(const CurrencyUnit & currency) const
```

Комментарий исходника

```
Associates a currency with this rounding precision.

<p>
<strong>Calling this method is <em>not required</em></strong>, because the currency specified in unit()
is automatically applied to currency rounding precisions. However,
this method enables you to override that automatic association.

<p>
This method also enables numbers to be formatted using currency rounding rules without explicitly using a
currency format.

@param currency
           The currency to associate with this rounding precision.
@return A precision for chaining or passing to the NumberFormatter precision() setter.
@draft ICU 60
```

<a id="sym-1825686"></a>

## number::IncrementPrecision::withMinFraction

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 887 · prototype

```
Precision number::IncrementPrecision::withMinFraction(int32_t minFrac) const
```

Комментарий исходника

```
Specifies the minimum number of fraction digits to render after the decimal separator, padding with zeros if
necessary.  By default, no trailing zeros are added.

<p>
For example, if the rounding increment is 0.5 and minFrac is 2, then the resulting strings include "0.00",
"0.50", "1.00", and "1.50".

<p>
Note: In ICU4J, this functionality is accomplished via the scale of the BigDecimal rounding increment.

@param minFrac The minimum number of digits after the decimal separator.
@return A precision for chaining or passing to the NumberFormatter precision() setter.
@draft ICU 60
```

<a id="sym-1825687"></a>

## number::IntegerWidth::zeroFillTo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 919 · prototype

```
IntegerWidth number::IntegerWidth::zeroFillTo(int32_t minInt)
```

Комментарий исходника

```
Pad numbers at the beginning with zeros to guarantee a certain number of numerals before the decimal separator.

<p>
For example, with minInt=3, the number 55 will get printed as "055".

@param minInt
           The minimum number of places before the decimal separator.
@return An IntegerWidth for chaining or passing to the NumberFormatter integerWidth() setter.
@draft ICU 60
```

<a id="sym-1825688"></a>

## number::IntegerWidth::truncateAt

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 932 · prototype

```
IntegerWidth number::IntegerWidth::truncateAt(int32_t maxInt)
```

Комментарий исходника

```
Truncate numbers exceeding a certain number of numerals before the decimal separator.

For example, with maxInt=3, the number 1234 will get printed as "234".

@param maxInt
           The maximum number of places before the decimal separator. maxInt == -1 means no
           truncation.
@return An IntegerWidth for passing to the NumberFormatter integerWidth() setter.
@draft ICU 60
```

<a id="sym-1825689"></a>

## number::IntegerWidth::IntegerWidth

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 945 · prototype

```
number::IntegerWidth::IntegerWidth(impl::digits_t minInt,impl::digits_t maxInt,bool formatFailIfMoreThanMaxDigits)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825690"></a>

## number::IntegerWidth::IntegerWidth

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 947 · function

```
number::IntegerWidth::IntegerWidth(UErrorCode errorCode)
```

AST · строки 947–950

```
948 Записывает в fUnion.errorCode значение errorCode
949 Записывает в fHasError значение true
```

<a id="sym-1825691"></a>

## number::IntegerWidth::IntegerWidth

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 952 · function

```
number::IntegerWidth::IntegerWidth()
```

Выполняет присваивание fUnion.minMaxInt.fMinInt из -1. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 952–954

```
953 Записывает в fUnion.minMaxInt.fMinInt значение -1
```

<a id="sym-1825692"></a>

## number::IntegerWidth::standard

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 957 · function

```
IntegerWidth number::IntegerWidth::standard()
```

Возвращает результат IntegerWidth::zeroFillTo с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 957–959

```
958 Возвращает IntegerWidth::zeroFillTo(1)
```

<a id="sym-1825693"></a>

## number::IntegerWidth::isBogus

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 961 · function

```
bool number::IntegerWidth::isBogus() const
```

AST · строки 961–963

```
962 Возвращает !fHasError && fUnion.minMaxInt.fMinInt == -1
```

<a id="sym-1825694"></a>

## number::IntegerWidth::copyErrorTo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 965 · function

```
UBool number::IntegerWidth::copyErrorTo(UErrorCode & status) const
```

AST · строки 965–971

```
966 Если (fHasError)
967   Записывает в status значение fUnion.errorCode
968   Возвращает TRUE
970 Возвращает FALSE
```

<a id="sym-1825695"></a>

## number::IntegerWidth::apply

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 973 · prototype

```
void number::IntegerWidth::apply(impl::DecimalQuantity & quantity,UErrorCode & status) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1825696"></a>

## number::IntegerWidth::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 975 · prototype

```
bool number::IntegerWidth::operator ==(const IntegerWidth & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1825697"></a>

## number::Scale::none

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1007 · prototype

```
Scale number::Scale::none()
```

Комментарий исходника

```
Do not change the value of numbers when formatting or parsing.

@return A Scale to prevent any multiplication.
@draft ICU 62
```

<a id="sym-1825698"></a>

## number::Scale::powerOfTen

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1019 · prototype

```
Scale number::Scale::powerOfTen(int32_t power)
```

Комментарий исходника

```
Multiply numbers by a power of ten before formatting. Useful for combining with a percent unit:

<pre>
NumberFormatter::with().unit(NoUnit::percent()).multiplier(Scale::powerOfTen(2))
</pre>

@return A Scale for passing to the setter in NumberFormatter.
@draft ICU 62
```

<a id="sym-1825699"></a>

## number::Scale::byDecimal

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1033 · prototype

```
Scale number::Scale::byDecimal(StringPiece multiplicand)
```

Комментарий исходника

```
Multiply numbers by an arbitrary value before formatting. Useful for unit conversions.

This method takes a string in a decimal number format with syntax
as defined in the Decimal Arithmetic Specification, available at
http://speleotrove.com/decimal

Also see the version of this method that takes a double.

@return A Scale for passing to the setter in NumberFormatter.
@draft ICU 62
```

<a id="sym-1825700"></a>

## number::Scale::byDouble

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1043 · prototype

```
Scale number::Scale::byDouble(double multiplicand)
```

Комментарий исходника

```
Multiply numbers by an arbitrary value before formatting. Useful for unit conversions.

This method takes a double; also see the version of this method that takes an exact decimal.

@return A Scale for passing to the setter in NumberFormatter.
@draft ICU 62
```

<a id="sym-1825701"></a>

## number::Scale::byDoubleAndPowerOfTen

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1051 · prototype

```
Scale number::Scale::byDoubleAndPowerOfTen(double multiplicand,int32_t power)
```

Комментарий исходника

```
Multiply a number by both a power of ten and by an arbitrary double value.

@return A Scale for passing to the setter in NumberFormatter.
@draft ICU 62
```

<a id="sym-1825702"></a>

## number::Scale::Scale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1057 · prototype

```
number::Scale::Scale(const Scale & other)
```

Комментарий исходника

```
@draft ICU 62
```

<a id="sym-1825703"></a>

## number::Scale::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1060 · prototype

```
Scale & number::Scale::operator =(const Scale & other)
```

Комментарий исходника

```
@draft ICU 62
```

<a id="sym-1825704"></a>

## number::Scale::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1066 · prototype

```
Scale & number::Scale::operator =(Scale && src)
```

Комментарий исходника

```
@draft ICU 62
```

<a id="sym-1825705"></a>

## number::Scale::~Scale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1069 · prototype

```
number::Scale::~Scale()
```

Комментарий исходника

```
@draft ICU 62
```

<a id="sym-1825706"></a>

## number::Scale::Scale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1073 · prototype

```
number::Scale::Scale(int32_t magnitude,impl::DecNum * arbitraryToAdopt)
```

Комментарий исходника

```
@internal
```

<a id="sym-1825707"></a>

## number::Scale::Scale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1081 · function

```
number::Scale::Scale(UErrorCode error)
```

AST · строки 1081–1081

```
1081 Инициализирует — : fMagnitude(0), fArbitrary(nullptr), fError(error)
1081 Пустое тело функции.
```

<a id="sym-1825708"></a>

## number::Scale::Scale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1083 · function

```
number::Scale::Scale()
```

AST · строки 1083–1083

```
1083 Инициализирует — : fMagnitude(0), fArbitrary(nullptr), fError(U_ZERO_ERROR)
1083 Пустое тело функции.
```

<a id="sym-1825709"></a>

## number::Scale::isValid

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1085 · function

```
bool number::Scale::isValid() const
```

AST · строки 1085–1087

```
1086 Возвращает fMagnitude != 0 || fArbitrary != nullptr
```

<a id="sym-1825710"></a>

## number::Scale::copyErrorTo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1089 · function

```
UBool number::Scale::copyErrorTo(UErrorCode & status) const
```

AST · строки 1089–1095

```
1090 Если (fError != U_ZERO_ERROR)
1091   Записывает в status значение fError
1092   Возвращает TRUE
1094 Возвращает FALSE
```

<a id="sym-1825711"></a>

## number::Scale::applyTo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1097 · prototype

```
void number::Scale::applyTo(impl::DecimalQuantity & quantity) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1825712"></a>

## number::Scale::applyReciprocalTo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1099 · prototype

```
void number::Scale::applyReciprocalTo(impl::DecimalQuantity & quantity) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1825713"></a>

## number::impl::SymbolsWrapper::SymbolsWrapper

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1126 · function

```
number::impl::SymbolsWrapper::SymbolsWrapper()
```

AST · строки 1126–1126

```
1126 Инициализирует — : fType(SYMPTR_NONE), fPtr{nullptr}
1126 Пустое тело функции.
```

<a id="sym-1825714"></a>

## number::impl::SymbolsWrapper::SymbolsWrapper

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1129 · prototype

```
number::impl::SymbolsWrapper::SymbolsWrapper(const SymbolsWrapper & other)
```

Комментарий исходника

```
@internal
```

<a id="sym-1825715"></a>

## number::impl::SymbolsWrapper::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1132 · prototype

```
SymbolsWrapper & number::impl::SymbolsWrapper::operator =(const SymbolsWrapper & other)
```

Комментарий исходника

```
@internal
```

<a id="sym-1825716"></a>

## number::impl::SymbolsWrapper::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1138 · prototype

```
SymbolsWrapper & number::impl::SymbolsWrapper::operator =(SymbolsWrapper && src)
```

Комментарий исходника

```
@internal
```

<a id="sym-1825717"></a>

## number::impl::SymbolsWrapper::~SymbolsWrapper

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1141 · prototype

```
number::impl::SymbolsWrapper::~SymbolsWrapper()
```

Комментарий исходника

```
@internal
```

<a id="sym-1825718"></a>

## number::impl::SymbolsWrapper::setTo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1149 · prototype

```
void number::impl::SymbolsWrapper::setTo(const DecimalFormatSymbols & dfs)
```

Комментарий исходника

```
The provided object is copied, but we do not adopt it.
@internal
```

<a id="sym-1825719"></a>

## number::impl::SymbolsWrapper::setTo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1155 · prototype

```
void number::impl::SymbolsWrapper::setTo(const NumberingSystem * ns)
```

Комментарий исходника

```
Adopt the provided object.
@internal
```

<a id="sym-1825720"></a>

## number::impl::SymbolsWrapper::isDecimalFormatSymbols

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1161 · prototype

```
bool number::impl::SymbolsWrapper::isDecimalFormatSymbols() const
```

Комментарий исходника

```
Whether the object is currently holding a DecimalFormatSymbols.
@internal
```

<a id="sym-1825721"></a>

## number::impl::SymbolsWrapper::isNumberingSystem

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1167 · prototype

```
bool number::impl::SymbolsWrapper::isNumberingSystem() const
```

Комментарий исходника

```
Whether the object is currently holding a NumberingSystem.
@internal
```

<a id="sym-1825722"></a>

## number::impl::SymbolsWrapper::getDecimalFormatSymbols

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1173 · prototype

```
const DecimalFormatSymbols * number::impl::SymbolsWrapper::getDecimalFormatSymbols() const
```

Комментарий исходника

```
Get the DecimalFormatSymbols pointer. No ownership change.
@internal
```

<a id="sym-1825723"></a>

## number::impl::SymbolsWrapper::getNumberingSystem

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1179 · prototype

```
const NumberingSystem * number::impl::SymbolsWrapper::getNumberingSystem() const
```

Комментарий исходника

```
Get the NumberingSystem pointer. No ownership change.
@internal
```

<a id="sym-1825724"></a>

## number::impl::SymbolsWrapper::copyErrorTo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1184 · function

```
UBool number::impl::SymbolsWrapper::copyErrorTo(UErrorCode & status) const
```

AST · строки 1184–1193

```
1185 Если (fType == SYMPTR_DFS && fPtr.dfs == nullptr)
1186   Записывает в status значение U_MEMORY_ALLOCATION_ERROR
1187   Возвращает TRUE
1188 Иначе
1188   Если (fType == SYMPTR_NS && fPtr.ns == nullptr)
1189     Записывает в status значение U_MEMORY_ALLOCATION_ERROR
1190     Возвращает TRUE
1192 Возвращает FALSE
```

<a id="sym-1825725"></a>

## number::impl::SymbolsWrapper::doCopyFrom

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1205 · prototype

```
void number::impl::SymbolsWrapper::doCopyFrom(const SymbolsWrapper & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825726"></a>

## number::impl::SymbolsWrapper::doMoveFrom

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1207 · prototype

```
void number::impl::SymbolsWrapper::doMoveFrom(SymbolsWrapper && src)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825727"></a>

## number::impl::SymbolsWrapper::doCleanup

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1209 · prototype

```
void number::impl::SymbolsWrapper::doCleanup()
```

Реализация для этой записи пока не установлена.

<a id="sym-1825728"></a>

## number::impl::Grouper::forStrategy

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1218 · prototype

```
Grouper number::impl::Grouper::forStrategy(UNumberGroupingStrategy grouping)
```

Комментарий исходника

```
@internal
```

<a id="sym-1825729"></a>

## number::impl::Grouper::forProperties

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1224 · prototype

```
Grouper number::impl::Grouper::forProperties(const DecimalFormatProperties & properties)
```

Комментарий исходника

```
Resolve the values in Properties to a Grouper object.
@internal
```

<a id="sym-1825730"></a>

## number::impl::Grouper::Grouper

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1229 · function

```
number::impl::Grouper::Grouper(int16_t grouping1,int16_t grouping2,int16_t minGrouping,UNumberGroupingStrategy strategy)
```

AST · строки 1229–1233

```
1230 Инициализирует — : fGrouping1(grouping1), fGrouping2(grouping2), fMinGrouping(minGrouping), fStrategy(strategy)
1233 Пустое тело функции.
```

<a id="sym-1825731"></a>

## number::impl::Grouper::getPrimary

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1237 · prototype

```
int16_t number::impl::Grouper::getPrimary() const
```

Комментарий исходника

```
@internal
```

<a id="sym-1825732"></a>

## number::impl::Grouper::getSecondary

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1240 · prototype

```
int16_t number::impl::Grouper::getSecondary() const
```

Комментарий исходника

```
@internal
```

<a id="sym-1825733"></a>

## number::impl::Grouper::Grouper

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1269 · function

```
number::impl::Grouper::Grouper()
```

AST · строки 1269–1269

```
1269 Инициализирует — : fGrouping1(-3)
1269 Пустое тело функции.
```

<a id="sym-1825734"></a>

## number::impl::Grouper::isBogus

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1271 · function

```
bool number::impl::Grouper::isBogus() const
```

Результат определяет оператор == для левого операнда fGrouping1 и правого операнда -3.

AST · строки 1271–1273

```
1272 Возвращает fGrouping1 == -3
```

<a id="sym-1825735"></a>

## number::impl::Grouper::setLocaleData

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1276 · prototype

```
void number::impl::Grouper::setLocaleData(const impl::ParsedPatternInfo & patternInfo,const Locale & locale)
```

Комментарий исходника

```
NON-CONST: mutates the current instance.
```

<a id="sym-1825736"></a>

## number::impl::Grouper::groupAtPosition

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1278 · prototype

```
bool number::impl::Grouper::groupAtPosition(int32_t position,const impl::DecimalQuantity & value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1825737"></a>

## number::impl::Padder::none

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1300 · prototype

```
Padder number::impl::Padder::none()
```

Комментарий исходника

```
@internal
```

<a id="sym-1825738"></a>

## number::impl::Padder::codePoints

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1303 · prototype

```
Padder number::impl::Padder::codePoints(UChar32 cp,int32_t targetWidth,UNumberFormatPadPosition position)
```

Комментарий исходника

```
@internal
```

<a id="sym-1825739"></a>

## number::impl::Padder::forProperties

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1307 · prototype

```
Padder number::impl::Padder::forProperties(const DecimalFormatProperties & properties)
```

Комментарий исходника

```
@internal
```

<a id="sym-1825740"></a>

## number::impl::Padder::Padder

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1319 · prototype

```
number::impl::Padder::Padder(UChar32 cp,int32_t width,UNumberFormatPadPosition position)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825741"></a>

## number::impl::Padder::Padder

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1321 · prototype

```
number::impl::Padder::Padder(int32_t width)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825742"></a>

## number::impl::Padder::Padder

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1323 · function

```
number::impl::Padder::Padder(UErrorCode errorCode)
```

AST · строки 1323–1325

```
1323 Инициализирует — : fWidth(-3)
1324 Записывает в fUnion.errorCode значение errorCode
```

<a id="sym-1825743"></a>

## number::impl::Padder::Padder

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1327 · function

```
number::impl::Padder::Padder()
```

AST · строки 1327–1327

```
1327 Инициализирует — : fWidth(-2)
1327 Пустое тело функции.
```

<a id="sym-1825744"></a>

## number::impl::Padder::isBogus

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1329 · function

```
bool number::impl::Padder::isBogus() const
```

Результат определяет оператор == для левого операнда fWidth и правого операнда -2.

AST · строки 1329–1331

```
1330 Возвращает fWidth == -2
```

<a id="sym-1825745"></a>

## number::impl::Padder::copyErrorTo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1333 · function

```
UBool number::impl::Padder::copyErrorTo(UErrorCode & status) const
```

AST · строки 1333–1339

```
1334 Если (fWidth == -3)
1335   Записывает в status значение fUnion.errorCode
1336   Возвращает TRUE
1338 Возвращает FALSE
```

<a id="sym-1825746"></a>

## number::impl::Padder::isValid

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1341 · function

```
bool number::impl::Padder::isValid() const
```

Результат определяет оператор > для левого операнда fWidth и правого операнда 0.

AST · строки 1341–1343

```
1342 Возвращает fWidth > 0
```

<a id="sym-1825747"></a>

## number::impl::Padder::padAndApply

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1345 · prototype

```
int32_t number::impl::Padder::padAndApply(const impl::Modifier & mod1,const impl::Modifier & mod2,impl::NumberStringBuilder & string,int32_t leftIndex,int32_t rightIndex,UErrorCode & status) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1825748"></a>

## number::impl::MacroProps::copyErrorTo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1425 · function

```
bool number::impl::MacroProps::copyErrorTo(UErrorCode & status) const
```

AST · строки 1425–1429

```
1426 Возвращает notation.copyErrorTo(status) || precision.copyErrorTo(status) || padder.copyErrorTo(status) || integerWidth.copyErrorTo(status) || symbols.copyErrorTo(status) || scale.copyErrorTo(status)
```

<a id="sym-1825749"></a>

## number::NumberFormatterSettings::notation

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1470 · prototype

```
Derived number::NumberFormatterSettings::notation(const Notation & notation) const
```

Комментарий исходника

```
Specifies the notation style (simple, scientific, or compact) for rendering numbers.

<ul>
<li>Simple notation: "12,300"
<li>Scientific notation: "1.23E4"
<li>Compact notation: "12K"
</ul>

<p>
All notation styles will be properly localized with locale data, and all notation styles are compatible with
units, rounding precisions, and other number formatter settings.

<p>
Pass this method the return value of a {@link Notation} factory method. For example:

<pre>
NumberFormatter::with().notation(Notation::compactShort())
</pre>

The default is to use simple notation.

@param notation
           The notation strategy to use.
@return The fluent chain.
@see Notation
@draft ICU 60
```

<a id="sym-1825750"></a>

## number::NumberFormatterSettings::notation

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1481 · prototype

```
Derived number::NumberFormatterSettings::notation(const Notation & notation)
```

Комментарий исходника

```
Overload of notation() for use on an rvalue reference.

@param notation
           The notation strategy to use.
@return The fluent chain.
@see #notation
@draft ICU 62
```

<a id="sym-1825751"></a>

## number::NumberFormatterSettings::unit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1526 · prototype

```
Derived number::NumberFormatterSettings::unit(const icu::MeasureUnit & unit) const
```

Комментарий исходника

```
Specifies the unit (unit of measure, currency, or percent) to associate with rendered numbers.

<ul>
<li>Unit of measure: "12.3 meters"
<li>Currency: "$12.30"
<li>Percent: "12.3%"
</ul>

All units will be properly localized with locale data, and all units are compatible with notation styles,
rounding precisions, and other number formatter settings.

Pass this method any instance of {@link MeasureUnit}. For units of measure:

<pre>
NumberFormatter::with().unit(MeasureUnit::getMeter())
</pre>

Currency:

<pre>
NumberFormatter::with().unit(CurrencyUnit(u"USD", status))
</pre>

Percent:

<pre>
NumberFormatter::with().unit(NoUnit.percent())
</pre>

See {@link #perUnit} for information on how to format strings like "5 meters per second".

The default is to render without units (equivalent to NoUnit.base()).

@param unit
           The unit to render.
@return The fluent chain.
@see MeasureUnit
@see Currency
@see NoUnit
@see #perUnit
@draft ICU 60
```

<a id="sym-1825752"></a>

## number::NumberFormatterSettings::unit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1537 · prototype

```
Derived number::NumberFormatterSettings::unit(const icu::MeasureUnit & unit)
```

Комментарий исходника

```
Overload of unit() for use on an rvalue reference.

@param unit
           The unit to render.
@return The fluent chain.
@see #unit
@draft ICU 62
```

<a id="sym-1825753"></a>

## number::NumberFormatterSettings::adoptUnit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1552 · prototype

```
Derived number::NumberFormatterSettings::adoptUnit(icu::MeasureUnit * unit) const
```

Комментарий исходника

```
Like unit(), but takes ownership of a pointer.  Convenient for use with the MeasureFormat factory
methods that return pointers that need ownership.

Note: consider using the MeasureFormat factory methods that return by value.

@param unit
           The unit to render.
@return The fluent chain.
@see #unit
@see MeasureUnit
@draft ICU 60
```

<a id="sym-1825754"></a>

## number::NumberFormatterSettings::adoptUnit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1563 · prototype

```
Derived number::NumberFormatterSettings::adoptUnit(icu::MeasureUnit * unit)
```

Комментарий исходника

```
Overload of adoptUnit() for use on an rvalue reference.

@param unit
           The unit to render.
@return The fluent chain.
@see #adoptUnit
@draft ICU 62
```

<a id="sym-1825755"></a>

## number::NumberFormatterSettings::perUnit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1587 · prototype

```
Derived number::NumberFormatterSettings::perUnit(const icu::MeasureUnit & perUnit) const
```

Комментарий исходника

```
Sets a unit to be used in the denominator. For example, to format "3 m/s", pass METER to the unit and SECOND to
the perUnit.

Pass this method any instance of {@link MeasureUnit}. Example:

<pre>
NumberFormatter::with()
     .unit(MeasureUnit::getMeter())
     .perUnit(MeasureUnit::getSecond())
</pre>

The default is not to display any unit in the denominator.

If a per-unit is specified without a primary unit via {@link #unit}, the behavior is undefined.

@param perUnit
           The unit to render in the denominator.
@return The fluent chain
@see #unit
@draft ICU 61
```

<a id="sym-1825756"></a>

## number::NumberFormatterSettings::perUnit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1598 · prototype

```
Derived number::NumberFormatterSettings::perUnit(const icu::MeasureUnit & perUnit)
```

Комментарий исходника

```
Overload of perUnit() for use on an rvalue reference.

@param perUnit
           The unit to render in the denominator.
@return The fluent chain.
@see #perUnit
@draft ICU 62
```

<a id="sym-1825757"></a>

## number::NumberFormatterSettings::adoptPerUnit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1613 · prototype

```
Derived number::NumberFormatterSettings::adoptPerUnit(icu::MeasureUnit * perUnit) const
```

Комментарий исходника

```
Like perUnit(), but takes ownership of a pointer.  Convenient for use with the MeasureFormat factory
methods that return pointers that need ownership.

Note: consider using the MeasureFormat factory methods that return by value.

@param perUnit
           The unit to render in the denominator.
@return The fluent chain.
@see #perUnit
@see MeasureUnit
@draft ICU 61
```

<a id="sym-1825758"></a>

## number::NumberFormatterSettings::adoptPerUnit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1624 · prototype

```
Derived number::NumberFormatterSettings::adoptPerUnit(icu::MeasureUnit * perUnit)
```

Комментарий исходника

```
Overload of adoptPerUnit() for use on an rvalue reference.

@param perUnit
           The unit to render in the denominator.
@return The fluent chain.
@see #adoptPerUnit
@draft ICU 62
```

<a id="sym-1825759"></a>

## number::NumberFormatterSettings::precision

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1656 · prototype

```
Derived number::NumberFormatterSettings::precision(const Precision & precision) const
```

Комментарий исходника

```
Specifies the rounding precision to use when formatting numbers.

<ul>
<li>Round to 3 decimal places: "3.142"
<li>Round to 3 significant figures: "3.14"
<li>Round to the closest nickel: "3.15"
<li>Do not perform rounding: "3.1415926..."
</ul>

<p>
Pass this method the return value of one of the factory methods on {@link Precision}. For example:

<pre>
NumberFormatter::with().precision(Precision::fixedFraction(2))
</pre>

<p>
In most cases, the default rounding strategy is to round to 6 fraction places; i.e.,
<code>Precision.maxFraction(6)</code>. The exceptions are if compact notation is being used, then the compact
notation rounding strategy is used (see {@link Notation#compactShort} for details), or if the unit is a currency,
then standard currency rounding is used, which varies from currency to currency (see {@link Precision#currency} for
details).

@param precision
           The rounding precision to use.
@return The fluent chain.
@see Precision
@draft ICU 62
```

<a id="sym-1825760"></a>

## number::NumberFormatterSettings::precision

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1667 · prototype

```
Derived number::NumberFormatterSettings::precision(const Precision & precision)
```

Комментарий исходника

```
Overload of precision() for use on an rvalue reference.

@param precision
           The rounding precision to use.
@return The fluent chain.
@see #precision
@draft ICU 62
```

<a id="sym-1825761"></a>

## number::NumberFormatterSettings::roundingMode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1687 · prototype

```
Derived number::NumberFormatterSettings::roundingMode(UNumberFormatRoundingMode roundingMode) const
```

Комментарий исходника

```
Specifies how to determine the direction to round a number when it has more digits than fit in the
desired precision.  When formatting 1.235:

<ul>
<li>Ceiling rounding mode with integer precision: "2"
<li>Half-down rounding mode with 2 fixed fraction digits: "1.23"
<li>Half-up rounding mode with 2 fixed fraction digits: "1.24"
</ul>

The default is HALF_EVEN. For more information on rounding mode, see the ICU userguide here:

http://userguide.icu-project.org/formatparse/numbers/rounding-modes

@param roundingMode The rounding mode to use.
@return The fluent chain.
@draft ICU 62
```

<a id="sym-1825762"></a>

## number::NumberFormatterSettings::roundingMode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1697 · prototype

```
Derived number::NumberFormatterSettings::roundingMode(UNumberFormatRoundingMode roundingMode)
```

Комментарий исходника

```
Overload of roundingMode() for use on an rvalue reference.

@param roundingMode The rounding mode to use.
@return The fluent chain.
@see #roundingMode
@draft ICU 62
```

<a id="sym-1825763"></a>

## number::NumberFormatterSettings::grouping

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1726 · prototype

```
Derived number::NumberFormatterSettings::grouping(UNumberGroupingStrategy strategy) const
```

Комментарий исходника

```
Specifies the grouping strategy to use when formatting numbers.

<ul>
<li>Default grouping: "12,300" and "1,230"
<li>Grouping with at least 2 digits: "12,300" and "1230"
<li>No grouping: "12300" and "1230"
</ul>

<p>
The exact grouping widths will be chosen based on the locale.

<p>
Pass this method an element from the {@link UNumberGroupingStrategy} enum. For example:

<pre>
NumberFormatter::with().grouping(UNUM_GROUPING_MIN2)
</pre>

The default is to perform grouping according to locale data; most locales, but not all locales,
enable it by default.

@param strategy
           The grouping strategy to use.
@return The fluent chain.
@draft ICU 61
```

<a id="sym-1825764"></a>

## number::NumberFormatterSettings::grouping

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1737 · prototype

```
Derived number::NumberFormatterSettings::grouping(UNumberGroupingStrategy strategy)
```

Комментарий исходника

```
Overload of grouping() for use on an rvalue reference.

@param strategy
           The grouping strategy to use.
@return The fluent chain.
@see #grouping
@draft ICU 62
```

<a id="sym-1825765"></a>

## number::NumberFormatterSettings::integerWidth

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1763 · prototype

```
Derived number::NumberFormatterSettings::integerWidth(const IntegerWidth & style) const
```

Комментарий исходника

```
Specifies the minimum and maximum number of digits to render before the decimal mark.

<ul>
<li>Zero minimum integer digits: ".08"
<li>One minimum integer digit: "0.08"
<li>Two minimum integer digits: "00.08"
</ul>

<p>
Pass this method the return value of {@link IntegerWidth#zeroFillTo}. For example:

<pre>
NumberFormatter::with().integerWidth(IntegerWidth::zeroFillTo(2))
</pre>

The default is to have one minimum integer digit.

@param style
           The integer width to use.
@return The fluent chain.
@see IntegerWidth
@draft ICU 60
```

<a id="sym-1825766"></a>

## number::NumberFormatterSettings::integerWidth

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1774 · prototype

```
Derived number::NumberFormatterSettings::integerWidth(const IntegerWidth & style)
```

Комментарий исходника

```
Overload of integerWidth() for use on an rvalue reference.

@param style
           The integer width to use.
@return The fluent chain.
@see #integerWidth
@draft ICU 62
```

<a id="sym-1825767"></a>

## number::NumberFormatterSettings::symbols

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1816 · prototype

```
Derived number::NumberFormatterSettings::symbols(const DecimalFormatSymbols & symbols) const
```

Комментарий исходника

```
Specifies the symbols (decimal separator, grouping separator, percent sign, numerals, etc.) to use when rendering
numbers.

<ul>
<li><em>en_US</em> symbols: "12,345.67"
<li><em>fr_FR</em> symbols: "12&nbsp;345,67"
<li><em>de_CH</em> symbols: "12’345.67"
<li><em>my_MY</em> symbols: "၁၂,၃၄၅.၆၇"
</ul>

<p>
Pass this method an instance of {@link DecimalFormatSymbols}. For example:

<pre>
NumberFormatter::with().symbols(DecimalFormatSymbols(Locale("de_CH"), status))
</pre>

<p>
<strong>Note:</strong> DecimalFormatSymbols automatically chooses the best numbering system based on the locale.
In the examples above, the first three are using the Latin numbering system, and the fourth is using the Myanmar
numbering system.

<p>
<strong>Note:</strong> The instance of DecimalFormatSymbols will be copied: changes made to the symbols object
after passing it into the fluent chain will not be seen.

<p>
<strong>Note:</strong> Calling this method will override any previously specified DecimalFormatSymbols
or NumberingSystem.

<p>
The default is to choose the symbols based on the locale specified in the fluent chain.

@param symbols
           The DecimalFormatSymbols to use.
@return The fluent chain.
@see DecimalFormatSymbols
@draft ICU 60
```

<a id="sym-1825768"></a>

## number::NumberFormatterSettings::symbols

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1827 · prototype

```
Derived number::NumberFormatterSettings::symbols(const DecimalFormatSymbols & symbols)
```

Комментарий исходника

```
Overload of symbols() for use on an rvalue reference.

@param symbols
           The DecimalFormatSymbols to use.
@return The fluent chain.
@see #symbols
@draft ICU 62
```

<a id="sym-1825769"></a>

## number::NumberFormatterSettings::adoptSymbols

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1862 · prototype

```
Derived number::NumberFormatterSettings::adoptSymbols(NumberingSystem * symbols) const
```

Комментарий исходника

```
Specifies that the given numbering system should be used when fetching symbols.

<ul>
<li>Latin numbering system: "12,345"
<li>Myanmar numbering system: "၁၂,၃၄၅"
<li>Math Sans Bold numbering system: "𝟭𝟮,𝟯𝟰𝟱"
</ul>

<p>
Pass this method an instance of {@link NumberingSystem}. For example, to force the locale to always use the Latin
alphabet numbering system (ASCII digits):

<pre>
NumberFormatter::with().adoptSymbols(NumberingSystem::createInstanceByName("latn", status))
</pre>

<p>
<strong>Note:</strong> Calling this method will override any previously specified DecimalFormatSymbols
or NumberingSystem.

<p>
The default is to choose the best numbering system for the locale.

<p>
This method takes ownership of a pointer in order to work nicely with the NumberingSystem factory methods.

@param symbols
           The NumberingSystem to use.
@return The fluent chain.
@see NumberingSystem
@draft ICU 60
```

<a id="sym-1825770"></a>

## number::NumberFormatterSettings::adoptSymbols

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1873 · prototype

```
Derived number::NumberFormatterSettings::adoptSymbols(NumberingSystem * symbols)
```

Комментарий исходника

```
Overload of adoptSymbols() for use on an rvalue reference.

@param symbols
           The NumberingSystem to use.
@return The fluent chain.
@see #adoptSymbols
@draft ICU 62
```

<a id="sym-1825771"></a>

## number::NumberFormatterSettings::unitWidth

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1900 · prototype

```
Derived number::NumberFormatterSettings::unitWidth(UNumberUnitWidth width) const
```

Комментарий исходника

```
Sets the width of the unit (measure unit or currency).  Most common values:

<ul>
<li>Short: "$12.00", "12 m"
<li>ISO Code: "USD 12.00"
<li>Full name: "12.00 US dollars", "12 meters"
</ul>

<p>
Pass an element from the {@link UNumberUnitWidth} enum to this setter. For example:

<pre>
NumberFormatter::with().unitWidth(UNumberUnitWidth::UNUM_UNIT_WIDTH_FULL_NAME)
</pre>

<p>
The default is the SHORT width.

@param width
           The width to use when rendering numbers.
@return The fluent chain
@see UNumberUnitWidth
@draft ICU 60
```

<a id="sym-1825772"></a>

## number::NumberFormatterSettings::unitWidth

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1911 · prototype

```
Derived number::NumberFormatterSettings::unitWidth(UNumberUnitWidth width)
```

Комментарий исходника

```
Overload of unitWidth() for use on an rvalue reference.

@param width
           The width to use when rendering numbers.
@return The fluent chain.
@see #unitWidth
@draft ICU 62
```

<a id="sym-1825773"></a>

## number::NumberFormatterSettings::sign

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1938 · prototype

```
Derived number::NumberFormatterSettings::sign(UNumberSignDisplay style) const
```

Комментарий исходника

```
Sets the plus/minus sign display strategy. Most common values:

<ul>
<li>Auto: "123", "-123"
<li>Always: "+123", "-123"
<li>Accounting: "$123", "($123)"
</ul>

<p>
Pass an element from the {@link UNumberSignDisplay} enum to this setter. For example:

<pre>
NumberFormatter::with().sign(UNumberSignDisplay::UNUM_SIGN_ALWAYS)
</pre>

<p>
The default is AUTO sign display.

@param style
           The sign display strategy to use when rendering numbers.
@return The fluent chain
@see UNumberSignDisplay
@draft ICU 60
```

<a id="sym-1825774"></a>

## number::NumberFormatterSettings::sign

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1949 · prototype

```
Derived number::NumberFormatterSettings::sign(UNumberSignDisplay style)
```

Комментарий исходника

```
Overload of sign() for use on an rvalue reference.

@param style
           The sign display strategy to use when rendering numbers.
@return The fluent chain.
@see #sign
@draft ICU 62
```

<a id="sym-1825775"></a>

## number::NumberFormatterSettings::decimal

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1976 · prototype

```
Derived number::NumberFormatterSettings::decimal(UNumberDecimalSeparatorDisplay style) const
```

Комментарий исходника

```
Sets the decimal separator display strategy. This affects integer numbers with no fraction part. Most common
values:

<ul>
<li>Auto: "1"
<li>Always: "1."
</ul>

<p>
Pass an element from the {@link UNumberDecimalSeparatorDisplay} enum to this setter. For example:

<pre>
NumberFormatter::with().decimal(UNumberDecimalSeparatorDisplay::UNUM_DECIMAL_SEPARATOR_ALWAYS)
</pre>

<p>
The default is AUTO decimal separator display.

@param style
           The decimal separator display strategy to use when rendering numbers.
@return The fluent chain
@see UNumberDecimalSeparatorDisplay
@draft ICU 60
```

<a id="sym-1825776"></a>

## number::NumberFormatterSettings::decimal

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 1987 · prototype

```
Derived number::NumberFormatterSettings::decimal(UNumberDecimalSeparatorDisplay style)
```

Комментарий исходника

```
Overload of decimal() for use on an rvalue reference.

@param style
           The decimal separator display strategy to use when rendering numbers.
@return The fluent chain.
@see #decimal
@draft ICU 62
```

<a id="sym-1825777"></a>

## number::NumberFormatterSettings::scale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2013 · prototype

```
Derived number::NumberFormatterSettings::scale(const Scale & scale) const
```

Комментарий исходника

```
Sets a scale (multiplier) to be used to scale the number by an arbitrary amount before formatting.
Most common values:

<ul>
<li>Multiply by 100: useful for percentages.
<li>Multiply by an arbitrary value: useful for unit conversions.
</ul>

<p>
Pass an element from a {@link Scale} factory method to this setter. For example:

<pre>
NumberFormatter::with().scale(Scale::powerOfTen(2))
</pre>

<p>
The default is to not apply any multiplier.

@param scale
           The scale to apply when rendering numbers.
@return The fluent chain
@draft ICU 62
```

<a id="sym-1825778"></a>

## number::NumberFormatterSettings::scale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2024 · prototype

```
Derived number::NumberFormatterSettings::scale(const Scale & scale)
```

Комментарий исходника

```
Overload of scale() for use on an rvalue reference.

@param scale
           The scale to apply when rendering numbers.
@return The fluent chain.
@see #scale
@draft ICU 62
```

<a id="sym-1825779"></a>

## number::NumberFormatterSettings::padding

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2033 · prototype

```
Derived number::NumberFormatterSettings::padding(const impl::Padder & padder) const
```

Комментарий исходника

```
Set the padding strategy. May be added in the future; see #13338.

@internal ICU 60: This API is ICU internal only.
```

<a id="sym-1825780"></a>

## number::NumberFormatterSettings::padding

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2036 · prototype

```
Derived number::NumberFormatterSettings::padding(const impl::Padder & padder)
```

Комментарий исходника

```
@internal
```

<a id="sym-1825781"></a>

## number::NumberFormatterSettings::threshold

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2044 · prototype

```
Derived number::NumberFormatterSettings::threshold(int32_t threshold) const
```

Комментарий исходника

```
Internal fluent setter to support a custom regulation threshold. A threshold of 1 causes the data structures to
be built right away. A threshold of 0 prevents the data structures from being built.

@internal ICU 60: This API is ICU internal only.
```

<a id="sym-1825782"></a>

## number::NumberFormatterSettings::threshold

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2047 · prototype

```
Derived number::NumberFormatterSettings::threshold(int32_t threshold)
```

Комментарий исходника

```
@internal
```

<a id="sym-1825783"></a>

## number::NumberFormatterSettings::macros

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2054 · prototype

```
Derived number::NumberFormatterSettings::macros(const impl::MacroProps & macros) const
```

Комментарий исходника

```
Internal fluent setter to overwrite the entire macros object.

@internal ICU 60: This API is ICU internal only.
```

<a id="sym-1825784"></a>

## number::NumberFormatterSettings::macros

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2057 · prototype

```
Derived number::NumberFormatterSettings::macros(const impl::MacroProps & macros)
```

Комментарий исходника

```
@internal
```

<a id="sym-1825785"></a>

## number::NumberFormatterSettings::macros

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2060 · prototype

```
Derived number::NumberFormatterSettings::macros(impl::MacroProps && macros) const
```

Комментарий исходника

```
@internal
```

<a id="sym-1825786"></a>

## number::NumberFormatterSettings::macros

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2063 · prototype

```
Derived number::NumberFormatterSettings::macros(impl::MacroProps && macros)
```

Комментарий исходника

```
@internal
```

<a id="sym-1825787"></a>

## number::NumberFormatterSettings::toSkeleton

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2081 · prototype

```
UnicodeString number::NumberFormatterSettings::toSkeleton(UErrorCode & status) const
```

Комментарий исходника

```
Creates a skeleton string representation of this number formatter. A skeleton string is a
locale-agnostic serialized form of a number formatter.

Not all options are capable of being represented in the skeleton string; for example, a
DecimalFormatSymbols object. If any such option is encountered, the error code is set to
U_UNSUPPORTED_ERROR.

The returned skeleton is in normalized form, such that two number formatters with equivalent
behavior should produce the same skeleton.

@return A number skeleton string with behavior corresponding to this number formatter.
@draft ICU 62
```

<a id="sym-1825788"></a>

## number::NumberFormatterSettings::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2094 · prototype

```
LocalPointer<Derived> number::NumberFormatterSettings::clone() const
```

Комментарий исходника

```
Returns the current (Un)LocalizedNumberFormatter as a LocalPointer
wrapping a heap-allocated copy of the current object.

This is equivalent to new-ing the move constructor with a value object
as the argument.

@return A wrapped (Un)LocalizedNumberFormatter pointer, or a wrapped
        nullptr on failure.
@draft ICU 64
```

<a id="sym-1825789"></a>

## number::NumberFormatterSettings::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2103 · prototype

```
LocalPointer<Derived> number::NumberFormatterSettings::clone()
```

Комментарий исходника

```
Overload of clone for use on an rvalue reference.

@return A wrapped (Un)LocalizedNumberFormatter pointer, or a wrapped
        nullptr on failure.
@draft ICU 64
```

<a id="sym-1825790"></a>

## number::NumberFormatterSettings::copyErrorTo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2111 · function

```
UBool number::NumberFormatterSettings::copyErrorTo(UErrorCode & outErrorCode) const
```

AST · строки 2111–2118

```
2112 Если (U_FAILURE(outErrorCode))
2114   Возвращает TRUE
2116 Вызывает fMacros.copyErrorTo(outErrorCode)
2117 Возвращает U_FAILURE(outErrorCode)
```

<a id="sym-1825791"></a>

## number::NumberFormatterSettings::NumberFormatterSettings

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2126 · prototype

```
number::NumberFormatterSettings::NumberFormatterSettings()
```

Явное объявление · строки 2126–2126

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1825792"></a>

## number::UnlocalizedNumberFormatter::locale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2157 · prototype

```
LocalizedNumberFormatter number::UnlocalizedNumberFormatter::locale(const icu::Locale & locale) const
```

Комментарий исходника

```
Associate the given locale with the number formatter. The locale is used for picking the appropriate symbols,
formats, and other data for number display.

@param locale
           The locale to use when loading data for number formatting.
@return The fluent chain.
@draft ICU 60
```

<a id="sym-1825793"></a>

## number::UnlocalizedNumberFormatter::locale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2168 · prototype

```
LocalizedNumberFormatter number::UnlocalizedNumberFormatter::locale(const icu::Locale & locale)
```

Комментарий исходника

```
Overload of locale() for use on an rvalue reference.

@param locale
           The locale to use when loading data for number formatting.
@return The fluent chain.
@see #locale
@draft ICU 62
```

<a id="sym-1825794"></a>

## number::UnlocalizedNumberFormatter::UnlocalizedNumberFormatter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2175 · prototype

```
number::UnlocalizedNumberFormatter::UnlocalizedNumberFormatter()
```

Явное объявление · строки 2175–2175

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1825795"></a>

## number::UnlocalizedNumberFormatter::UnlocalizedNumberFormatter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2181 · prototype

```
number::UnlocalizedNumberFormatter::UnlocalizedNumberFormatter(const UnlocalizedNumberFormatter & other)
```

Комментарий исходника

```
Returns a copy of this UnlocalizedNumberFormatter.
@draft ICU 60
```

<a id="sym-1825796"></a>

## number::UnlocalizedNumberFormatter::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2194 · prototype

```
UnlocalizedNumberFormatter & number::UnlocalizedNumberFormatter::operator =(const UnlocalizedNumberFormatter & other)
```

Комментарий исходника

```
Copy assignment operator.
@draft ICU 62
```

<a id="sym-1825797"></a>

## number::UnlocalizedNumberFormatter::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2201 · prototype

```
UnlocalizedNumberFormatter & number::UnlocalizedNumberFormatter::operator =(UnlocalizedNumberFormatter && src)
```

Комментарий исходника

```
Move assignment operator:
The source UnlocalizedNumberFormatter will be left in a valid but undefined state.
@draft ICU 62
```

<a id="sym-1825798"></a>

## number::UnlocalizedNumberFormatter::UnlocalizedNumberFormatter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2204 · prototype

```
number::UnlocalizedNumberFormatter::UnlocalizedNumberFormatter(const NumberFormatterSettings<UnlocalizedNumberFormatter> & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825799"></a>

## number::LocalizedNumberFormatter::formatInt

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2238 · prototype

```
FormattedNumber number::LocalizedNumberFormatter::formatInt(int64_t value,UErrorCode & status) const
```

Комментарий исходника

```
Format the given integer number to a string using the settings specified in the NumberFormatter fluent
setting chain.

@param value
           The number to format.
@param status
           Set to an ErrorCode if one occurred in the setter chain or during formatting.
@return A FormattedNumber object; call .toString() to get the string.
@draft ICU 60
```

<a id="sym-1825800"></a>

## number::LocalizedNumberFormatter::formatDouble

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2251 · prototype

```
FormattedNumber number::LocalizedNumberFormatter::formatDouble(double value,UErrorCode & status) const
```

Комментарий исходника

```
Format the given float or double to a string using the settings specified in the NumberFormatter fluent setting
chain.

@param value
           The number to format.
@param status
           Set to an ErrorCode if one occurred in the setter chain or during formatting.
@return A FormattedNumber object; call .toString() to get the string.
@draft ICU 60
```

<a id="sym-1825801"></a>

## number::LocalizedNumberFormatter::formatDecimal

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2267 · prototype

```
FormattedNumber number::LocalizedNumberFormatter::formatDecimal(StringPiece value,UErrorCode & status) const
```

Комментарий исходника

```
Format the given decimal number to a string using the settings
specified in the NumberFormatter fluent setting chain.
The syntax of the unformatted number is a "numeric string"
as defined in the Decimal Arithmetic Specification, available at
http://speleotrove.com/decimal

@param value
           The number to format.
@param status
           Set to an ErrorCode if one occurred in the setter chain or during formatting.
@return A FormattedNumber object; call .toString() to get the string.
@draft ICU 60
```

<a id="sym-1825802"></a>

## number::LocalizedNumberFormatter::formatDecimalQuantity

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2274 · prototype

```
FormattedNumber number::LocalizedNumberFormatter::formatDecimalQuantity(const impl::DecimalQuantity & dq,UErrorCode & status) const
```

Комментарий исходника

```
Internal method.
@internal
```

<a id="sym-1825803"></a>

## number::LocalizedNumberFormatter::getAffixImpl

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2279 · prototype

```
void number::LocalizedNumberFormatter::getAffixImpl(bool isPrefix,bool isNegative,UnicodeString & result,UErrorCode & status) const
```

Комментарий исходника

```
Internal method for DecimalFormat compatibility.
@internal
```

<a id="sym-1825804"></a>

## number::LocalizedNumberFormatter::getCompiled

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2285 · prototype

```
const impl::NumberFormatterImpl * number::LocalizedNumberFormatter::getCompiled() const
```

Комментарий исходника

```
Internal method for testing.
@internal
```

<a id="sym-1825805"></a>

## number::LocalizedNumberFormatter::getCallCount

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2291 · prototype

```
int32_t number::LocalizedNumberFormatter::getCallCount() const
```

Комментарий исходника

```
Internal method for testing.
@internal
```

<a id="sym-1825806"></a>

## number::LocalizedNumberFormatter::toFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2308 · prototype

```
Format * number::LocalizedNumberFormatter::toFormat(UErrorCode & status) const
```

Комментарий исходника

```
Creates a representation of this LocalizedNumberFormat as an icu::Format, enabling the use
of this number formatter with APIs that need an object of that type, such as MessageFormat.

This API is not intended to be used other than for enabling API compatibility. The formatDouble,
formatInt, and formatDecimal methods should normally be used when formatting numbers, not the Format
object returned by this method.

The caller owns the returned object and must delete it when finished.

@return A Format wrapping this LocalizedNumberFormatter.
@draft ICU 62
```

<a id="sym-1825807"></a>

## number::LocalizedNumberFormatter::LocalizedNumberFormatter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2315 · prototype

```
number::LocalizedNumberFormatter::LocalizedNumberFormatter()
```

Явное объявление · строки 2315–2315

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1825808"></a>

## number::LocalizedNumberFormatter::LocalizedNumberFormatter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2321 · prototype

```
number::LocalizedNumberFormatter::LocalizedNumberFormatter(const LocalizedNumberFormatter & other)
```

Комментарий исходника

```
Returns a copy of this LocalizedNumberFormatter.
@draft ICU 60
```

<a id="sym-1825809"></a>

## number::LocalizedNumberFormatter::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2334 · prototype

```
LocalizedNumberFormatter & number::LocalizedNumberFormatter::operator =(const LocalizedNumberFormatter & other)
```

Комментарий исходника

```
Copy assignment operator.
@draft ICU 62
```

<a id="sym-1825810"></a>

## number::LocalizedNumberFormatter::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2341 · prototype

```
LocalizedNumberFormatter & number::LocalizedNumberFormatter::operator =(LocalizedNumberFormatter && src)
```

Комментарий исходника

```
Move assignment operator:
The source LocalizedNumberFormatter will be left in a valid but undefined state.
@draft ICU 62
```

<a id="sym-1825811"></a>

## number::LocalizedNumberFormatter::formatImpl

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2357 · prototype

```
void number::LocalizedNumberFormatter::formatImpl(impl::UFormattedNumberData * results,UErrorCode & status) const
```

Комментарий исходника

```
This is the core entrypoint to the number formatting pipeline. It performs self-regulation: a static code path
for the first few calls, and compiling a more efficient data structure if called repeatedly.

<p>
This function is very hot, being called in every call to the number formatting pipeline.

@param results
           The results object. This method will mutate it to save the results.
@param status
@internal
```

<a id="sym-1825812"></a>

## number::LocalizedNumberFormatter::~LocalizedNumberFormatter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2365 · prototype

```
number::LocalizedNumberFormatter::~LocalizedNumberFormatter()
```

Комментарий исходника

```
Destruct this LocalizedNumberFormatter, cleaning up any memory it might own.
@draft ICU 60
```

<a id="sym-1825813"></a>

## number::LocalizedNumberFormatter::LocalizedNumberFormatter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2373 · prototype

```
number::LocalizedNumberFormatter::LocalizedNumberFormatter(const NumberFormatterSettings<LocalizedNumberFormatter> & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825814"></a>

## number::LocalizedNumberFormatter::LocalizedNumberFormatter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2377 · prototype

```
number::LocalizedNumberFormatter::LocalizedNumberFormatter(const impl::MacroProps & macros,const Locale & locale)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825815"></a>

## number::LocalizedNumberFormatter::LocalizedNumberFormatter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2379 · prototype

```
number::LocalizedNumberFormatter::LocalizedNumberFormatter(impl::MacroProps && macros,const Locale & locale)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825816"></a>

## number::LocalizedNumberFormatter::clear

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2381 · prototype

```
void number::LocalizedNumberFormatter::clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1825817"></a>

## number::LocalizedNumberFormatter::lnfMoveHelper

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2383 · prototype

```
void number::LocalizedNumberFormatter::lnfMoveHelper(LocalizedNumberFormatter && src)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825818"></a>

## number::LocalizedNumberFormatter::computeCompiled

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2388 · prototype

```
bool number::LocalizedNumberFormatter::computeCompiled(UErrorCode & status) const
```

Комментарий исходника

```
@return true if the compiled formatter is available.
```

<a id="sym-1825819"></a>

## number::FormattedNumber::FormattedNumber

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2413 · function

```
number::FormattedNumber::FormattedNumber()
```

AST · строки 2413–2414

```
2414 Инициализирует — : fData(nullptr), fErrorCode(U_INVALID_STATE_ERROR)
2414 Пустое тело функции.
```

<a id="sym-1825820"></a>

## number::FormattedNumber::FormattedNumber

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2429 · prototype

```
number::FormattedNumber::FormattedNumber(const FormattedNumber &)
```

Явное объявление · строки 2429–2429

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1825821"></a>

## number::FormattedNumber::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2432 · prototype

```
FormattedNumber & number::FormattedNumber::operator =(const FormattedNumber &)
```

Явное объявление · строки 2432–2432

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1825822"></a>

## number::FormattedNumber::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2438 · prototype

```
FormattedNumber & number::FormattedNumber::operator =(FormattedNumber && src)
```

Комментарий исходника

```
Move assignment: Leaves the source FormattedNumber in an undefined state.
@draft ICU 62
```

<a id="sym-1825823"></a>

## number::FormattedNumber::toString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2448 · prototype

```
UnicodeString number::FormattedNumber::toString(UErrorCode & status) const
```

Комментарий исходника

```
@copybrief FormattedValue::toString()

For more information, see FormattedValue::toString()

@draft ICU 62
```

<a id="sym-1825824"></a>

## number::FormattedNumber::toTempString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2452 · prototype

```
UnicodeString number::FormattedNumber::toTempString(UErrorCode & status) const
```

Комментарий исходника

```
@copydoc FormattedValue::toTempString()
```

<a id="sym-1825825"></a>

## number::FormattedNumber::appendTo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2462 · prototype

```
Appendable & number::FormattedNumber::appendTo(Appendable & appendable,UErrorCode & status) const
```

Комментарий исходника

```
@copybrief FormattedValue::appendTo()

For more information, see FormattedValue::appendTo()

@draft ICU 62
```

<a id="sym-1825826"></a>

## number::FormattedNumber::nextPosition

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2466 · prototype

```
UBool number::FormattedNumber::nextPosition(ConstrainedFieldPosition & cfpos,UErrorCode & status) const
```

Комментарий исходника

```
@copydoc FormattedValue::nextPosition()
```

<a id="sym-1825827"></a>

## number::FormattedNumber::nextFieldPosition

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2501 · prototype

```
UBool number::FormattedNumber::nextFieldPosition(FieldPosition & fieldPosition,UErrorCode & status) const
```

Комментарий исходника

```
Determines the start (inclusive) and end (exclusive) indices of the next occurrence of the given
<em>field</em> in the output string. This allows you to determine the locations of, for example,
the integer part, fraction part, or symbols.

This is a simpler but less powerful alternative to {@link #nextPosition}.

If a field occurs just once, calling this method will find that occurrence and return it. If a
field occurs multiple times, this method may be called repeatedly with the following pattern:

<pre>
FieldPosition fpos(UNUM_GROUPING_SEPARATOR_FIELD);
while (formattedNumber.nextFieldPosition(fpos, status)) {
  // do something with fpos.
}
</pre>

This method is useful if you know which field to query. If you want all available field position
information, use {@link #nextPosition} or {@link #getAllFieldPositions}.

@param fieldPosition
           Input+output variable. On input, the "field" property determines which field to look
           up, and the "beginIndex" and "endIndex" properties determine where to begin the search.
           On output, the "beginIndex" is set to the beginning of the first occurrence of the
           field with either begin or end indices after the input indices; "endIndex" is set to
           the end of that occurrence of the field (exclusive index). If a field position is not
           found, the method returns FALSE and the FieldPosition may or may not be changed.
@param status
           Set if an error occurs while populating the FieldPosition.
@return TRUE if a new occurrence of the field was found; FALSE otherwise.
@draft ICU 62
@see UNumberFormatFields
```

<a id="sym-1825828"></a>

## number::FormattedNumber::getAllFieldPositions

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2518 · prototype

```
void number::FormattedNumber::getAllFieldPositions(FieldPositionIterator & iterator,UErrorCode & status) const
```

Комментарий исходника

```
Export the formatted number to a FieldPositionIterator. This allows you to determine which characters in
the output string correspond to which <em>fields</em>, such as the integer part, fraction part, and sign.

This is an alternative to the more powerful #nextPosition() API.

If information on only one field is needed, use #nextPosition() or #nextFieldPosition() instead.

@param iterator
           The FieldPositionIterator to populate with all of the fields present in the formatted number.
@param status
           Set if an error occurs while populating the FieldPositionIterator.
@draft ICU 62
@see UNumberFormatFields
```

<a id="sym-1825829"></a>

## number::FormattedNumber::getDecimalQuantity

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2526 · prototype

```
void number::FormattedNumber::getDecimalQuantity(impl::DecimalQuantity & output,UErrorCode & status) const
```

Комментарий исходника

```
Gets the raw DecimalQuantity for plural rule selection.
 @internal
```

<a id="sym-1825830"></a>

## number::FormattedNumber::getAllFieldPositionsImpl

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2532 · prototype

```
void number::FormattedNumber::getAllFieldPositionsImpl(FieldPositionIteratorHandler & fpih,UErrorCode & status) const
```

Комментарий исходника

```
Populates the mutable builder type FieldPositionIteratorHandler.
@internal
```

<a id="sym-1825831"></a>

## number::FormattedNumber::FormattedNumber

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2547 · function

```
number::FormattedNumber::FormattedNumber(impl::UFormattedNumberData * results)
```

AST · строки 2547–2548

```
2548 Инициализирует — : fData(results), fErrorCode(U_ZERO_ERROR)
2548 Пустое тело функции.
```

<a id="sym-1825832"></a>

## number::FormattedNumber::FormattedNumber

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2550 · function

```
number::FormattedNumber::FormattedNumber(UErrorCode errorCode)
```

AST · строки 2550–2551

```
2551 Инициализирует — : fData(nullptr), fErrorCode(errorCode)
2551 Пустое тело функции.
```

<a id="sym-1825833"></a>

## number::NumberFormatter::with

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2574 · prototype

```
UnlocalizedNumberFormatter number::NumberFormatter::with()
```

Комментарий исходника

```
Call this method at the beginning of a NumberFormatter fluent chain in which the locale is not currently known at
the call site.

@return An {@link UnlocalizedNumberFormatter}, to be used for chaining.
@draft ICU 60
```

<a id="sym-1825834"></a>

## number::NumberFormatter::withLocale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2585 · prototype

```
LocalizedNumberFormatter number::NumberFormatter::withLocale(const Locale & locale)
```

Комментарий исходника

```
Call this method at the beginning of a NumberFormatter fluent chain in which the locale is known at the call
site.

@param locale
           The locale from which to load formats and symbols for number formatting.
@return A {@link LocalizedNumberFormatter}, to be used for chaining.
@draft ICU 60
```

<a id="sym-1825835"></a>

## number::NumberFormatter::forSkeleton

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2601 · prototype

```
UnlocalizedNumberFormatter number::NumberFormatter::forSkeleton(const UnicodeString & skeleton,UErrorCode & status)
```

Комментарий исходника

```
Call this method at the beginning of a NumberFormatter fluent chain to create an instance based
on a given number skeleton string.

It is possible for an error to occur while parsing. See the overload of this method if you are
interested in the location of a possible parse error.

@param skeleton
           The skeleton string off of which to base this NumberFormatter.
@param status
           Set to U_NUMBER_SKELETON_SYNTAX_ERROR if the skeleton was invalid.
@return An UnlocalizedNumberFormatter, to be used for chaining.
@draft ICU 62
```

<a id="sym-1825836"></a>

## number::NumberFormatter::forSkeleton

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2620 · prototype

```
UnlocalizedNumberFormatter number::NumberFormatter::forSkeleton(const UnicodeString & skeleton,UParseError & perror,UErrorCode & status)
```

Комментарий исходника

```
Call this method at the beginning of a NumberFormatter fluent chain to create an instance based
on a given number skeleton string.

If an error occurs while parsing the skeleton string, the offset into the skeleton string at
which the error occurred will be saved into the UParseError, if provided.

@param skeleton
           The skeleton string off of which to base this NumberFormatter.
@param perror
           A parse error struct populated if an error occurs when parsing.
               If no error occurs, perror.offset will be set to -1.
@param status
           Set to U_NUMBER_SKELETON_SYNTAX_ERROR if the skeleton was invalid.
@return An UnlocalizedNumberFormatter, to be used for chaining.
@draft ICU 64
```

<a id="sym-1825837"></a>

## number::NumberFormatter::NumberFormatter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberformatter.h, строка 2626 · prototype

```
number::NumberFormatter::NumberFormatter()
```

Явное объявление · строки 2626–2626

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1825838"></a>

## number::impl::RangeMacroProps::copyErrorTo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 232 · function

```
bool number::impl::RangeMacroProps::copyErrorTo(UErrorCode & status) const
```

AST · строки 232–234

```
233 Возвращает formatter1.copyErrorTo(status) || formatter2.copyErrorTo(status)
```

<a id="sym-1825839"></a>

## number::NumberRangeFormatterSettings::numberFormatterBoth

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 259 · prototype

```
Derived number::NumberRangeFormatterSettings::numberFormatterBoth(const UnlocalizedNumberFormatter & formatter) const
```

Комментарий исходника

```
Sets the NumberFormatter instance to use for the numbers in the range. The same formatter is applied to both
sides of the range.
<p>
The NumberFormatter instances must not have a locale applied yet; the locale specified on the
NumberRangeFormatter will be used.

@param formatter
           The formatter to use for both numbers in the range.
@return The fluent chain.
@draft ICU 63
```

<a id="sym-1825840"></a>

## number::NumberRangeFormatterSettings::numberFormatterBoth

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 270 · prototype

```
Derived number::NumberRangeFormatterSettings::numberFormatterBoth(const UnlocalizedNumberFormatter & formatter)
```

Комментарий исходника

```
Overload of numberFormatterBoth() for use on an rvalue reference.

@param formatter
           The formatter to use for both numbers in the range.
@return The fluent chain.
@see #numberFormatterBoth
@draft ICU 63
```

<a id="sym-1825841"></a>

## number::NumberRangeFormatterSettings::numberFormatterBoth

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 281 · prototype

```
Derived number::NumberRangeFormatterSettings::numberFormatterBoth(UnlocalizedNumberFormatter && formatter) const
```

Комментарий исходника

```
Overload of numberFormatterBoth() for use on an rvalue reference.

@param formatter
           The formatter to use for both numbers in the range.
@return The fluent chain.
@see #numberFormatterBoth
@draft ICU 63
```

<a id="sym-1825842"></a>

## number::NumberRangeFormatterSettings::numberFormatterBoth

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 292 · prototype

```
Derived number::NumberRangeFormatterSettings::numberFormatterBoth(UnlocalizedNumberFormatter && formatter)
```

Комментарий исходника

```
Overload of numberFormatterBoth() for use on an rvalue reference.

@param formatter
           The formatter to use for both numbers in the range.
@return The fluent chain.
@see #numberFormatterBoth
@draft ICU 63
```

<a id="sym-1825843"></a>

## number::NumberRangeFormatterSettings::numberFormatterFirst

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 305 · prototype

```
Derived number::NumberRangeFormatterSettings::numberFormatterFirst(const UnlocalizedNumberFormatter & formatterFirst) const
```

Комментарий исходника

```
Sets the NumberFormatter instance to use for the first number in the range.
<p>
The NumberFormatter instances must not have a locale applied yet; the locale specified on the
NumberRangeFormatter will be used.

@param formatterFirst
           The formatter to use for the first number in the range.
@return The fluent chain.
@draft ICU 63
```

<a id="sym-1825844"></a>

## number::NumberRangeFormatterSettings::numberFormatterFirst

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 316 · prototype

```
Derived number::NumberRangeFormatterSettings::numberFormatterFirst(const UnlocalizedNumberFormatter & formatterFirst)
```

Комментарий исходника

```
Overload of numberFormatterFirst() for use on an rvalue reference.

@param formatterFirst
           The formatter to use for the first number in the range.
@return The fluent chain.
@see #numberFormatterFirst
@draft ICU 63
```

<a id="sym-1825845"></a>

## number::NumberRangeFormatterSettings::numberFormatterFirst

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 327 · prototype

```
Derived number::NumberRangeFormatterSettings::numberFormatterFirst(UnlocalizedNumberFormatter && formatterFirst) const
```

Комментарий исходника

```
Overload of numberFormatterFirst() for use on an rvalue reference.

@param formatterFirst
           The formatter to use for the first number in the range.
@return The fluent chain.
@see #numberFormatterFirst
@draft ICU 63
```

<a id="sym-1825846"></a>

## number::NumberRangeFormatterSettings::numberFormatterFirst

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 338 · prototype

```
Derived number::NumberRangeFormatterSettings::numberFormatterFirst(UnlocalizedNumberFormatter && formatterFirst)
```

Комментарий исходника

```
Overload of numberFormatterFirst() for use on an rvalue reference.

@param formatterFirst
           The formatter to use for the first number in the range.
@return The fluent chain.
@see #numberFormatterFirst
@draft ICU 63
```

<a id="sym-1825847"></a>

## number::NumberRangeFormatterSettings::numberFormatterSecond

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 351 · prototype

```
Derived number::NumberRangeFormatterSettings::numberFormatterSecond(const UnlocalizedNumberFormatter & formatterSecond) const
```

Комментарий исходника

```
Sets the NumberFormatter instance to use for the second number in the range.
<p>
The NumberFormatter instances must not have a locale applied yet; the locale specified on the
NumberRangeFormatter will be used.

@param formatterSecond
           The formatter to use for the second number in the range.
@return The fluent chain.
@draft ICU 63
```

<a id="sym-1825848"></a>

## number::NumberRangeFormatterSettings::numberFormatterSecond

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 362 · prototype

```
Derived number::NumberRangeFormatterSettings::numberFormatterSecond(const UnlocalizedNumberFormatter & formatterSecond)
```

Комментарий исходника

```
Overload of numberFormatterSecond() for use on an rvalue reference.

@param formatterSecond
           The formatter to use for the second number in the range.
@return The fluent chain.
@see #numberFormatterSecond
@draft ICU 63
```

<a id="sym-1825849"></a>

## number::NumberRangeFormatterSettings::numberFormatterSecond

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 373 · prototype

```
Derived number::NumberRangeFormatterSettings::numberFormatterSecond(UnlocalizedNumberFormatter && formatterSecond) const
```

Комментарий исходника

```
Overload of numberFormatterSecond() for use on an rvalue reference.

@param formatterSecond
           The formatter to use for the second number in the range.
@return The fluent chain.
@see #numberFormatterSecond
@draft ICU 63
```

<a id="sym-1825850"></a>

## number::NumberRangeFormatterSettings::numberFormatterSecond

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 384 · prototype

```
Derived number::NumberRangeFormatterSettings::numberFormatterSecond(UnlocalizedNumberFormatter && formatterSecond)
```

Комментарий исходника

```
Overload of numberFormatterSecond() for use on an rvalue reference.

@param formatterSecond
           The formatter to use for the second number in the range.
@return The fluent chain.
@see #numberFormatterSecond
@draft ICU 63
```

<a id="sym-1825851"></a>

## number::NumberRangeFormatterSettings::collapse

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 403 · prototype

```
Derived number::NumberRangeFormatterSettings::collapse(UNumberRangeCollapse collapse) const
```

Комментарий исходника

```
Sets the aggressiveness of "collapsing" fields across the range separator. Possible values:
<p>
<ul>
<li>ALL: "3-5K miles"</li>
<li>UNIT: "3K - 5K miles"</li>
<li>NONE: "3K miles - 5K miles"</li>
<li>AUTO: usually UNIT or NONE, depending on the locale and formatter settings</li>
</ul>
<p>
The default value is AUTO.

@param collapse
           The collapsing strategy to use for this range.
@return The fluent chain.
@draft ICU 63
```

<a id="sym-1825852"></a>

## number::NumberRangeFormatterSettings::collapse

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 414 · prototype

```
Derived number::NumberRangeFormatterSettings::collapse(UNumberRangeCollapse collapse)
```

Комментарий исходника

```
Overload of collapse() for use on an rvalue reference.

@param collapse
           The collapsing strategy to use for this range.
@return The fluent chain.
@see #collapse
@draft ICU 63
```

<a id="sym-1825853"></a>

## number::NumberRangeFormatterSettings::identityFallback

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 436 · prototype

```
Derived number::NumberRangeFormatterSettings::identityFallback(UNumberRangeIdentityFallback identityFallback) const
```

Комментарий исходника

```
Sets the behavior when the two sides of the range are the same. This could happen if the same two numbers are
passed to the formatRange function, or if different numbers are passed to the function but they become the same
after rounding rules are applied. Possible values:
<p>
<ul>
<li>SINGLE_VALUE: "5 miles"</li>
<li>APPROXIMATELY_OR_SINGLE_VALUE: "~5 miles" or "5 miles", depending on whether the number was the same before
rounding was applied</li>
<li>APPROXIMATELY: "~5 miles"</li>
<li>RANGE: "5-5 miles" (with collapse=UNIT)</li>
</ul>
<p>
The default value is APPROXIMATELY.

@param identityFallback
           The strategy to use when formatting two numbers that end up being the same.
@return The fluent chain.
@draft ICU 63
```

<a id="sym-1825854"></a>

## number::NumberRangeFormatterSettings::identityFallback

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 447 · prototype

```
Derived number::NumberRangeFormatterSettings::identityFallback(UNumberRangeIdentityFallback identityFallback)
```

Комментарий исходника

```
Overload of identityFallback() for use on an rvalue reference.

@param identityFallback
           The strategy to use when formatting two numbers that end up being the same.
@return The fluent chain.
@see #identityFallback
@draft ICU 63
```

<a id="sym-1825855"></a>

## number::NumberRangeFormatterSettings::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 460 · prototype

```
LocalPointer<Derived> number::NumberRangeFormatterSettings::clone() const
```

Комментарий исходника

```
Returns the current (Un)LocalizedNumberRangeFormatter as a LocalPointer
wrapping a heap-allocated copy of the current object.

This is equivalent to new-ing the move constructor with a value object
as the argument.

@return A wrapped (Un)LocalizedNumberRangeFormatter pointer, or a wrapped
        nullptr on failure.
@draft ICU 64
```

<a id="sym-1825856"></a>

## number::NumberRangeFormatterSettings::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 469 · prototype

```
LocalPointer<Derived> number::NumberRangeFormatterSettings::clone()
```

Комментарий исходника

```
Overload of clone for use on an rvalue reference.

@return A wrapped (Un)LocalizedNumberRangeFormatter pointer, or a wrapped
        nullptr on failure.
@draft ICU 64
```

<a id="sym-1825857"></a>

## number::NumberRangeFormatterSettings::copyErrorTo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 477 · function

```
UBool number::NumberRangeFormatterSettings::copyErrorTo(UErrorCode & outErrorCode) const
```

AST · строки 477–484

```
478 Если (U_FAILURE(outErrorCode))
480   Возвращает TRUE
482 Вызывает fMacros.copyErrorTo(outErrorCode)
483 Возвращает U_FAILURE(outErrorCode)
```

<a id="sym-1825858"></a>

## number::NumberRangeFormatterSettings::NumberRangeFormatterSettings

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 492 · prototype

```
number::NumberRangeFormatterSettings::NumberRangeFormatterSettings()
```

Явное объявление · строки 492–492

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1825859"></a>

## number::UnlocalizedNumberRangeFormatter::locale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 519 · prototype

```
LocalizedNumberRangeFormatter number::UnlocalizedNumberRangeFormatter::locale(const icu::Locale & locale) const
```

Комментарий исходника

```
Associate the given locale with the number range formatter. The locale is used for picking the
appropriate symbols, formats, and other data for number display.

@param locale
           The locale to use when loading data for number formatting.
@return The fluent chain.
@draft ICU 63
```

<a id="sym-1825860"></a>

## number::UnlocalizedNumberRangeFormatter::locale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 530 · prototype

```
LocalizedNumberRangeFormatter number::UnlocalizedNumberRangeFormatter::locale(const icu::Locale & locale)
```

Комментарий исходника

```
Overload of locale() for use on an rvalue reference.

@param locale
           The locale to use when loading data for number formatting.
@return The fluent chain.
@see #locale
@draft ICU 63
```

<a id="sym-1825861"></a>

## number::UnlocalizedNumberRangeFormatter::UnlocalizedNumberRangeFormatter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 537 · prototype

```
number::UnlocalizedNumberRangeFormatter::UnlocalizedNumberRangeFormatter()
```

Явное объявление · строки 537–537

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1825862"></a>

## number::UnlocalizedNumberRangeFormatter::UnlocalizedNumberRangeFormatter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 543 · prototype

```
number::UnlocalizedNumberRangeFormatter::UnlocalizedNumberRangeFormatter(const UnlocalizedNumberRangeFormatter & other)
```

Комментарий исходника

```
Returns a copy of this UnlocalizedNumberRangeFormatter.
@draft ICU 63
```

<a id="sym-1825863"></a>

## number::UnlocalizedNumberRangeFormatter::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 556 · prototype

```
UnlocalizedNumberRangeFormatter & number::UnlocalizedNumberRangeFormatter::operator =(const UnlocalizedNumberRangeFormatter & other)
```

Комментарий исходника

```
Copy assignment operator.
@draft ICU 63
```

<a id="sym-1825864"></a>

## number::UnlocalizedNumberRangeFormatter::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 563 · prototype

```
UnlocalizedNumberRangeFormatter & number::UnlocalizedNumberRangeFormatter::operator =(UnlocalizedNumberRangeFormatter && src)
```

Комментарий исходника

```
Move assignment operator:
The source UnlocalizedNumberRangeFormatter will be left in a valid but undefined state.
@draft ICU 63
```

<a id="sym-1825865"></a>

## number::UnlocalizedNumberRangeFormatter::UnlocalizedNumberRangeFormatter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 566 · prototype

```
number::UnlocalizedNumberRangeFormatter::UnlocalizedNumberRangeFormatter(const NumberRangeFormatterSettings<UnlocalizedNumberRangeFormatter> & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825866"></a>

## number::LocalizedNumberRangeFormatter::formatFormattableRange

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 603 · prototype

```
FormattedNumberRange number::LocalizedNumberRangeFormatter::formatFormattableRange(const Formattable & first,const Formattable & second,UErrorCode & status) const
```

Комментарий исходника

```
Format the given Formattables to a string using the settings specified in the NumberRangeFormatter fluent setting
chain.

@param first
           The first number in the range, usually to the left in LTR locales.
@param second
           The second number in the range, usually to the right in LTR locales.
@param status
           Set if an error occurs while formatting.
@return A FormattedNumberRange object; call .toString() to get the string.
@draft ICU 63
```

<a id="sym-1825867"></a>

## number::LocalizedNumberRangeFormatter::LocalizedNumberRangeFormatter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 611 · prototype

```
number::LocalizedNumberRangeFormatter::LocalizedNumberRangeFormatter()
```

Явное объявление · строки 611–611

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1825868"></a>

## number::LocalizedNumberRangeFormatter::LocalizedNumberRangeFormatter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 617 · prototype

```
number::LocalizedNumberRangeFormatter::LocalizedNumberRangeFormatter(const LocalizedNumberRangeFormatter & other)
```

Комментарий исходника

```
Returns a copy of this LocalizedNumberRangeFormatter.
@draft ICU 63
```

<a id="sym-1825869"></a>

## number::LocalizedNumberRangeFormatter::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 630 · prototype

```
LocalizedNumberRangeFormatter & number::LocalizedNumberRangeFormatter::operator =(const LocalizedNumberRangeFormatter & other)
```

Комментарий исходника

```
Copy assignment operator.
@draft ICU 63
```

<a id="sym-1825870"></a>

## number::LocalizedNumberRangeFormatter::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 637 · prototype

```
LocalizedNumberRangeFormatter & number::LocalizedNumberRangeFormatter::operator =(LocalizedNumberRangeFormatter && src)
```

Комментарий исходника

```
Move assignment operator:
The source LocalizedNumberRangeFormatter will be left in a valid but undefined state.
@draft ICU 63
```

<a id="sym-1825871"></a>

## number::LocalizedNumberRangeFormatter::formatImpl

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 651 · prototype

```
void number::LocalizedNumberRangeFormatter::formatImpl(impl::UFormattedNumberRangeData & results,bool equalBeforeRounding,UErrorCode & status) const
```

Комментарий исходника

```
@param results
           The results object. This method will mutate it to save the results.
@param equalBeforeRounding
           Whether the number was equal before copying it into a DecimalQuantity.
           Used for determining the identity fallback behavior.
@param status
           Set if an error occurs while formatting.
@internal
```

<a id="sym-1825872"></a>

## number::LocalizedNumberRangeFormatter::~LocalizedNumberRangeFormatter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 660 · prototype

```
number::LocalizedNumberRangeFormatter::~LocalizedNumberRangeFormatter()
```

Комментарий исходника

```
Destruct this LocalizedNumberRangeFormatter, cleaning up any memory it might own.
@draft ICU 63
```

<a id="sym-1825873"></a>

## number::LocalizedNumberRangeFormatter::getFormatter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 665 · prototype

```
const impl::NumberRangeFormatterImpl * number::LocalizedNumberRangeFormatter::getFormatter(UErrorCode & stauts) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1825874"></a>

## number::LocalizedNumberRangeFormatter::LocalizedNumberRangeFormatter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 667 · prototype

```
number::LocalizedNumberRangeFormatter::LocalizedNumberRangeFormatter(const NumberRangeFormatterSettings<LocalizedNumberRangeFormatter> & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825875"></a>

## number::LocalizedNumberRangeFormatter::LocalizedNumberRangeFormatter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 673 · prototype

```
number::LocalizedNumberRangeFormatter::LocalizedNumberRangeFormatter(const impl::RangeMacroProps & macros,const Locale & locale)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825876"></a>

## number::LocalizedNumberRangeFormatter::LocalizedNumberRangeFormatter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 675 · prototype

```
number::LocalizedNumberRangeFormatter::LocalizedNumberRangeFormatter(impl::RangeMacroProps && macros,const Locale & locale)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825877"></a>

## number::LocalizedNumberRangeFormatter::clear

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 677 · prototype

```
void number::LocalizedNumberRangeFormatter::clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1825878"></a>

## number::FormattedNumberRange::toString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 705 · prototype

```
UnicodeString number::FormattedNumberRange::toString(UErrorCode & status) const
```

Комментарий исходника

```
@copybrief FormattedValue::toString()

For more information, see FormattedValue::toString()

@draft ICU 63
```

<a id="sym-1825879"></a>

## number::FormattedNumberRange::toTempString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 709 · prototype

```
UnicodeString number::FormattedNumberRange::toTempString(UErrorCode & status) const
```

Комментарий исходника

```
@copydoc FormattedValue::toTempString()
```

<a id="sym-1825880"></a>

## number::FormattedNumberRange::appendTo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 719 · prototype

```
Appendable & number::FormattedNumberRange::appendTo(Appendable & appendable,UErrorCode & status) const
```

Комментарий исходника

```
@copybrief FormattedValue::appendTo()

For more information, see FormattedValue::appendTo()

@draft ICU 63
```

<a id="sym-1825881"></a>

## number::FormattedNumberRange::nextPosition

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 723 · prototype

```
UBool number::FormattedNumberRange::nextPosition(ConstrainedFieldPosition & cfpos,UErrorCode & status) const
```

Комментарий исходника

```
@copydoc FormattedValue::nextPosition()
```

<a id="sym-1825882"></a>

## number::FormattedNumberRange::nextFieldPosition

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 754 · prototype

```
UBool number::FormattedNumberRange::nextFieldPosition(FieldPosition & fieldPosition,UErrorCode & status) const
```

Комментарий исходника

```
Determines the start (inclusive) and end (exclusive) indices of the next occurrence of the given
<em>field</em> in the output string. This allows you to determine the locations of, for example,
the integer part, fraction part, or symbols.

If both sides of the range have the same field, the field will occur twice, once before the
range separator and once after the range separator, if applicable.

If a field occurs just once, calling this method will find that occurrence and return it. If a
field occurs multiple times, this method may be called repeatedly with the following pattern:

<pre>
FieldPosition fpos(UNUM_INTEGER_FIELD);
while (formattedNumberRange.nextFieldPosition(fpos, status)) {
  // do something with fpos.
}
</pre>

This method is useful if you know which field to query. If you want all available field position
information, use #getAllFieldPositions().

@param fieldPosition
           Input+output variable. See {@link FormattedNumber#nextFieldPosition}.
@param status
           Set if an error occurs while populating the FieldPosition.
@return TRUE if a new occurrence of the field was found; FALSE otherwise.
@draft ICU 63
@see UNumberFormatFields
```

<a id="sym-1825883"></a>

## number::FormattedNumberRange::getAllFieldPositions

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 769 · prototype

```
void number::FormattedNumberRange::getAllFieldPositions(FieldPositionIterator & iterator,UErrorCode & status) const
```

Комментарий исходника

```
Export the formatted number range to a FieldPositionIterator. This allows you to determine which characters in
the output string correspond to which <em>fields</em>, such as the integer part, fraction part, and sign.

If information on only one field is needed, use #nextFieldPosition() instead.

@param iterator
           The FieldPositionIterator to populate with all of the fields present in the formatted number.
@param status
           Set if an error occurs while populating the FieldPositionIterator.
@draft ICU 63
@see UNumberFormatFields
```

<a id="sym-1825884"></a>

## number::FormattedNumberRange::getFirstDecimal

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 785 · prototype

```
UnicodeString number::FormattedNumberRange::getFirstDecimal(UErrorCode & status) const
```

Комментарий исходника

```
Export the first formatted number as a decimal number. This endpoint
is useful for obtaining the exact number being printed after scaling
and rounding have been applied by the number range formatting pipeline.

The syntax of the unformatted number is a "numeric string"
as defined in the Decimal Arithmetic Specification, available at
http://speleotrove.com/decimal

@return A decimal representation of the first formatted number.
@draft ICU 63
@see NumberRangeFormatter
@see #getSecondDecimal
```

<a id="sym-1825885"></a>

## number::FormattedNumberRange::getSecondDecimal

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 801 · prototype

```
UnicodeString number::FormattedNumberRange::getSecondDecimal(UErrorCode & status) const
```

Комментарий исходника

```
Export the second formatted number as a decimal number. This endpoint
is useful for obtaining the exact number being printed after scaling
and rounding have been applied by the number range formatting pipeline.

The syntax of the unformatted number is a "numeric string"
as defined in the Decimal Arithmetic Specification, available at
http://speleotrove.com/decimal

@return A decimal representation of the second formatted number.
@draft ICU 63
@see NumberRangeFormatter
@see #getFirstDecimal
```

<a id="sym-1825886"></a>

## number::FormattedNumberRange::getIdentityResult

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 812 · prototype

```
UNumberRangeIdentityResult number::FormattedNumberRange::getIdentityResult(UErrorCode & status) const
```

Комментарий исходника

```
Returns whether the pair of numbers was successfully formatted as a range or whether an identity fallback was
used. For example, if the first and second number were the same either before or after rounding occurred, an
identity fallback was used.

@return An indication the resulting identity situation in the formatted number range.
@draft ICU 63
@see UNumberRangeIdentityFallback
```

<a id="sym-1825887"></a>

## number::FormattedNumberRange::FormattedNumberRange

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 817 · prototype

```
number::FormattedNumberRange::FormattedNumberRange(const FormattedNumberRange &)
```

Явное объявление · строки 817–817

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1825888"></a>

## number::FormattedNumberRange::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 822 · prototype

```
FormattedNumberRange & number::FormattedNumberRange::operator =(const FormattedNumberRange &)
```

Явное объявление · строки 822–822

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1825889"></a>

## number::FormattedNumberRange::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 836 · prototype

```
FormattedNumberRange & number::FormattedNumberRange::operator =(FormattedNumberRange && src)
```

Комментарий исходника

```
Move assignment:
Leaves the source FormattedNumberRange in an undefined state.
@draft ICU 63
```

<a id="sym-1825890"></a>

## number::FormattedNumberRange::~FormattedNumberRange

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 842 · prototype

```
number::FormattedNumberRange::~FormattedNumberRange()
```

Комментарий исходника

```
Destruct an instance of FormattedNumberRange, cleaning up any memory it might own.
@draft ICU 63
```

<a id="sym-1825891"></a>

## number::FormattedNumberRange::FormattedNumberRange

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 855 · function

```
number::FormattedNumberRange::FormattedNumberRange(impl::UFormattedNumberRangeData * results)
```

AST · строки 855–856

```
856 Инициализирует — : fData(results), fErrorCode(U_ZERO_ERROR)
856 Пустое тело функции.
```

<a id="sym-1825892"></a>

## number::FormattedNumberRange::FormattedNumberRange

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 858 · function

```
number::FormattedNumberRange::FormattedNumberRange(UErrorCode errorCode)
```

AST · строки 858–859

```
859 Инициализирует — : fData(nullptr), fErrorCode(errorCode)
859 Пустое тело функции.
```

<a id="sym-1825893"></a>

## number::FormattedNumberRange::getAllFieldPositionsImpl

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 861 · prototype

```
void number::FormattedNumberRange::getAllFieldPositionsImpl(FieldPositionIteratorHandler & fpih,UErrorCode & status) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1825894"></a>

## number::NumberRangeFormatter::with

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 881 · prototype

```
UnlocalizedNumberRangeFormatter number::NumberRangeFormatter::with()
```

Комментарий исходника

```
Call this method at the beginning of a NumberRangeFormatter fluent chain in which the locale is not currently
known at the call site.

@return An {@link UnlocalizedNumberRangeFormatter}, to be used for chaining.
@draft ICU 63
```

<a id="sym-1825895"></a>

## number::NumberRangeFormatter::withLocale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 892 · prototype

```
LocalizedNumberRangeFormatter number::NumberRangeFormatter::withLocale(const Locale & locale)
```

Комментарий исходника

```
Call this method at the beginning of a NumberRangeFormatter fluent chain in which the locale is known at the call
site.

@param locale
           The locale from which to load formats and symbols for number range formatting.
@return A {@link LocalizedNumberRangeFormatter}, to be used for chaining.
@draft ICU 63
```

<a id="sym-1825896"></a>

## number::NumberRangeFormatter::NumberRangeFormatter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numberrangeformatter.h, строка 897 · prototype

```
number::NumberRangeFormatter::NumberRangeFormatter()
```

Явное объявление · строки 897–897

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1825897"></a>

## NumberFormat::~NumberFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 261 · prototype

```
NumberFormat::~NumberFormat()
```

Комментарий исходника

```
Destructor.
@stable ICU 2.0
```

<a id="sym-1825898"></a>

## NumberFormat::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 269 · prototype

```
UBool NumberFormat::operator ==(const Format & other) const
```

Комментарий исходника

```
Return true if the given Format objects are semantically equal.
Objects of different subclasses are considered unequal.
@return    true if the given Format objects are semantically equal.
@stable ICU 2.0
```

<a id="sym-1825899"></a>

## NumberFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 289 · prototype

```
UnicodeString & NumberFormat::format(const Formattable & obj,UnicodeString & appendTo,FieldPosition & pos,UErrorCode & status) const
```

Комментарий исходника

```
Format an object to produce a string.  This method handles
Formattable objects with numeric types. If the Formattable
object type is not a numeric type, then it returns a failing
UErrorCode.

@param obj       The object to format.
@param appendTo  Output parameter to receive result.
                 Result is appended to existing contents.
@param pos       On input: an alignment field, if desired.
                 On output: the offsets of the alignment field.
@param status    Output param filled with success/failure status.
@return          Reference to 'appendTo' parameter.
@stable ICU 2.0
```

<a id="sym-1825900"></a>

## NumberFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 310 · prototype

```
UnicodeString & NumberFormat::format(const Formattable & obj,UnicodeString & appendTo,FieldPositionIterator * posIter,UErrorCode & status) const
```

Комментарий исходника

```
Format an object to produce a string.  This method handles
Formattable objects with numeric types. If the Formattable
object type is not a numeric type, then it returns a failing
UErrorCode.

@param obj       The object to format.
@param appendTo  Output parameter to receive result.
                 Result is appended to existing contents.
@param posIter   On return, can be used to iterate over positions
                 of fields generated by this format call.  Can be
                 NULL.
@param status    Output param filled with success/failure status.
@return          Reference to 'appendTo' parameter.
@stable ICU 4.4
```

<a id="sym-1825901"></a>

## NumberFormat::parseObject

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 343 · prototype

```
void NumberFormat::parseObject(const UnicodeString & source,Formattable & result,ParsePosition & parse_pos) const
```

Комментарий исходника

```
Parse a string to produce an object.  This methods handles
parsing of numeric strings into Formattable objects with numeric
types.
<P>
Before calling, set parse_pos.index to the offset you want to
start parsing at in the source. After calling, parse_pos.index
indicates the position after the successfully parsed text.  If
an error occurs, parse_pos.index is unchanged.
<P>
When parsing, leading whitespace is discarded (with successful
parse), while trailing whitespace is left as is.
<P>
See Format::parseObject() for more.

@param source    The string to be parsed into an object.
@param result    Formattable to be set to the parse result.
                 If parse fails, return contents are undefined.
@param parse_pos The position to start parsing at. Upon return
                 this param is set to the position after the
                 last character successfully parsed. If the
                 source is not parsed successfully, this param
                 will remain unchanged.
@return          A newly created Formattable* object, or NULL
                 on failure.  The caller owns this and should
                 delete it when done.
@stable ICU 2.0
```

<a id="sym-1825902"></a>

## NumberFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 357 · prototype

```
UnicodeString & NumberFormat::format(double number,UnicodeString & appendTo) const
```

Комментарий исходника

```
Format a double number. These methods call the NumberFormat
pure virtual format() methods with the default FieldPosition.

@param number    The value to be formatted.
@param appendTo  Output parameter to receive result.
                 Result is appended to existing contents.
@return          Reference to 'appendTo' parameter.
@stable ICU 2.0
```

<a id="sym-1825903"></a>

## NumberFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 370 · prototype

```
UnicodeString & NumberFormat::format(int32_t number,UnicodeString & appendTo) const
```

Комментарий исходника

```
Format a long number. These methods call the NumberFormat
pure virtual format() methods with the default FieldPosition.

@param number    The value to be formatted.
@param appendTo  Output parameter to receive result.
                 Result is appended to existing contents.
@return          Reference to 'appendTo' parameter.
@stable ICU 2.0
```

<a id="sym-1825904"></a>

## NumberFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 383 · prototype

```
UnicodeString & NumberFormat::format(int64_t number,UnicodeString & appendTo) const
```

Комментарий исходника

```
Format an int64 number. These methods call the NumberFormat
pure virtual format() methods with the default FieldPosition.

@param number    The value to be formatted.
@param appendTo  Output parameter to receive result.
                 Result is appended to existing contents.
@return          Reference to 'appendTo' parameter.
@stable ICU 2.8
```

<a id="sym-1825905"></a>

## NumberFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 398 · prototype

```
UnicodeString & NumberFormat::format(double number,UnicodeString & appendTo,FieldPosition & pos) const
```

Явное объявление · строки 398–398

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1825906"></a>

## NumberFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 415 · prototype

```
UnicodeString & NumberFormat::format(double number,UnicodeString & appendTo,FieldPosition & pos,UErrorCode & status) const
```

Комментарий исходника

```
Format a double number. By default, the parent function simply
calls the base class and does not return an error status.
Therefore, the status may be ignored in some subclasses.

@param number    The value to be formatted.
@param appendTo  Output parameter to receive result.
                 Result is appended to existing contents.
@param pos       On input: an alignment field, if desired.
                 On output: the offsets of the alignment field.
@param status    error status
@return          Reference to 'appendTo' parameter.
@internal
```

<a id="sym-1825907"></a>

## NumberFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 433 · prototype

```
UnicodeString & NumberFormat::format(double number,UnicodeString & appendTo,FieldPositionIterator * posIter,UErrorCode & status) const
```

Комментарий исходника

```
Format a double number. Subclasses must implement
this method.

@param number    The value to be formatted.
@param appendTo  Output parameter to receive result.
                 Result is appended to existing contents.
@param posIter   On return, can be used to iterate over positions
                 of fields generated by this format call.
                 Can be NULL.
@param status    Output param filled with success/failure status.
@return          Reference to 'appendTo' parameter.
@stable ICU 4.4
```

<a id="sym-1825908"></a>

## NumberFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 449 · prototype

```
UnicodeString & NumberFormat::format(int32_t number,UnicodeString & appendTo,FieldPosition & pos) const
```

Явное объявление · строки 449–449

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1825909"></a>

## NumberFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 466 · prototype

```
UnicodeString & NumberFormat::format(int32_t number,UnicodeString & appendTo,FieldPosition & pos,UErrorCode & status) const
```

Комментарий исходника

```
Format a long number. Concrete subclasses may override
this function to provide status return.

@param number    The value to be formatted.
@param appendTo  Output parameter to receive result.
                 Result is appended to existing contents.
@param pos       On input: an alignment field, if desired.
                 On output: the offsets of the alignment field.
@param status the output status.
@return          Reference to 'appendTo' parameter.
@internal
```

<a id="sym-1825910"></a>

## NumberFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 485 · prototype

```
UnicodeString & NumberFormat::format(int32_t number,UnicodeString & appendTo,FieldPositionIterator * posIter,UErrorCode & status) const
```

Комментарий исходника

```
Format an int32 number. Subclasses must implement
this method.

@param number    The value to be formatted.
@param appendTo  Output parameter to receive result.
                 Result is appended to existing contents.
@param posIter   On return, can be used to iterate over positions
                 of fields generated by this format call.
                 Can be NULL.
@param status    Output param filled with success/failure status.
@return          Reference to 'appendTo' parameter.
@stable ICU 4.4
```

<a id="sym-1825911"></a>

## NumberFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 502 · prototype

```
UnicodeString & NumberFormat::format(int64_t number,UnicodeString & appendTo,FieldPosition & pos) const
```

Комментарий исходника

```
Format an int64 number. (Not abstract to retain compatibility
with earlier releases, however subclasses should override this
method as it just delegates to format(int32_t number...);

@param number    The value to be formatted.
@param appendTo  Output parameter to receive result.
                 Result is appended to existing contents.
@param pos       On input: an alignment field, if desired.
                 On output: the offsets of the alignment field.
@return          Reference to 'appendTo' parameter.
@stable ICU 2.8
```

<a id="sym-1825912"></a>

## NumberFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 520 · prototype

```
UnicodeString & NumberFormat::format(int64_t number,UnicodeString & appendTo,FieldPosition & pos,UErrorCode & status) const
```

Комментарий исходника

```
Format an int64 number. (Not abstract to retain compatibility
with earlier releases, however subclasses should override this
method as it just delegates to format(int32_t number...);

@param number    The value to be formatted.
@param appendTo  Output parameter to receive result.
                 Result is appended to existing contents.
@param pos       On input: an alignment field, if desired.
                 On output: the offsets of the alignment field.
@param status    Output param filled with success/failure status.
@return          Reference to 'appendTo' parameter.
@internal
```

<a id="sym-1825913"></a>

## NumberFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 538 · prototype

```
UnicodeString & NumberFormat::format(int64_t number,UnicodeString & appendTo,FieldPositionIterator * posIter,UErrorCode & status) const
```

Комментарий исходника

```
Format an int64 number. Subclasses must implement
this method.

@param number    The value to be formatted.
@param appendTo  Output parameter to receive result.
                 Result is appended to existing contents.
@param posIter   On return, can be used to iterate over positions
                 of fields generated by this format call.
                 Can be NULL.
@param status    Output param filled with success/failure status.
@return          Reference to 'appendTo' parameter.
@stable ICU 4.4
```

<a id="sym-1825914"></a>

## NumberFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 559 · prototype

```
UnicodeString & NumberFormat::format(StringPiece number,UnicodeString & appendTo,FieldPositionIterator * posIter,UErrorCode & status) const
```

Комментарий исходника

```
Format a decimal number. Subclasses must implement
this method.  The syntax of the unformatted number is a "numeric string"
as defined in the Decimal Arithmetic Specification, available at
http://speleotrove.com/decimal

@param number    The unformatted number, as a string, to be formatted.
@param appendTo  Output parameter to receive result.
                 Result is appended to existing contents.
@param posIter   On return, can be used to iterate over positions
                 of fields generated by this format call.
                 Can be NULL.
@param status    Output param filled with success/failure status.
@return          Reference to 'appendTo' parameter.
@stable ICU 4.4
```

<a id="sym-1825915"></a>

## NumberFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 583 · prototype

```
UnicodeString & NumberFormat::format(const number::impl::DecimalQuantity & number,UnicodeString & appendTo,FieldPositionIterator * posIter,UErrorCode & status) const
```

Комментарий исходника

```
Format a decimal number.
The number is a DecimalQuantity wrapper onto a floating point decimal number.
The default implementation in NumberFormat converts the decimal number
to a double and formats that.  Subclasses of NumberFormat that want
to specifically handle big decimal numbers must override this method.
class DecimalFormat does so.

@param number    The number, a DecimalQuantity format Decimal Floating Point.
@param appendTo  Output parameter to receive result.
                 Result is appended to existing contents.
@param posIter   On return, can be used to iterate over positions
                 of fields generated by this format call.
@param status    Output param filled with success/failure status.
@return          Reference to 'appendTo' parameter.
@internal
```

<a id="sym-1825916"></a>

## NumberFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 605 · prototype

```
UnicodeString & NumberFormat::format(const number::impl::DecimalQuantity & number,UnicodeString & appendTo,FieldPosition & pos,UErrorCode & status) const
```

Комментарий исходника

```
Format a decimal number.
The number is a DecimalQuantity wrapper onto a floating point decimal number.
The default implementation in NumberFormat converts the decimal number
to a double and formats that.  Subclasses of NumberFormat that want
to specifically handle big decimal numbers must override this method.
class DecimalFormat does so.

@param number    The number, a DecimalQuantity format Decimal Floating Point.
@param appendTo  Output parameter to receive result.
                 Result is appended to existing contents.
@param pos       On input: an alignment field, if desired.
                 On output: the offsets of the alignment field.
@param status    Output param filled with success/failure status.
@return          Reference to 'appendTo' parameter.
@internal
```

<a id="sym-1825917"></a>

## NumberFormat::parse

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 629 · prototype

```
void NumberFormat::parse(const UnicodeString & text,Formattable & result,ParsePosition & parsePosition) const
```

Явное объявление · строки 629–629

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1825918"></a>

## NumberFormat::parse

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 646 · prototype

```
void NumberFormat::parse(const UnicodeString & text,Formattable & result,UErrorCode & status) const
```

Комментарий исходника

```
Parse a string as a numeric value, and return a Formattable
numeric object. This method parses integers only if IntegerOnly
is set.

@param text          The text to be parsed.
@param result        Formattable to be set to the parse result.
                     If parse fails, return contents are undefined.
@param status        Output parameter set to a failure error code
                     when a failure occurs.
@see                 NumberFormat::isParseIntegerOnly
@stable ICU 2.0
```

<a id="sym-1825919"></a>

## NumberFormat::parseCurrency

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 669 · prototype

```
CurrencyAmount * NumberFormat::parseCurrency(const UnicodeString & text,ParsePosition & pos) const
```

Комментарий исходника

```
Parses text from the given string as a currency amount.  Unlike
the parse() method, this method will attempt to parse a generic
currency name, searching for a match of this object's locale's
currency display names, or for a 3-letter ISO currency code.
This method will fail if this format is not a currency format,
that is, if it does not contain the currency pattern symbol
(U+00A4) in its prefix or suffix.

@param text the string to parse
@param pos  input-output position; on input, the position within text
            to match; must have 0 <= pos.getIndex() < text.length();
            on output, the position after the last matched character.
            If the parse fails, the position in unchanged upon output.
@return     if parse succeeds, a pointer to a newly-created CurrencyAmount
            object (owned by the caller) containing information about
            the parsed currency; if parse fails, this is NULL.
@stable ICU 49
```

<a id="sym-1825920"></a>

## NumberFormat::isParseIntegerOnly

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 683 · prototype

```
UBool NumberFormat::isParseIntegerOnly(void) const
```

Комментарий исходника

```
Return true if this format will parse numbers as integers
only.  For example in the English locale, with ParseIntegerOnly
true, the string "1234." would be parsed as the integer value
1234 and parsing would stop at the "." character.  Of course,
the exact format accepted by the parse operation is locale
dependant and determined by sub-classes of NumberFormat.
@return    true if this format will parse numbers as integers
           only.
@stable ICU 2.0
```

<a id="sym-1825921"></a>

## NumberFormat::setParseIntegerOnly

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 692 · prototype

```
void NumberFormat::setParseIntegerOnly(UBool value)
```

Комментарий исходника

```
Sets whether or not numbers should be parsed as integers only.
@param value    set True, this format will parse numbers as integers
                only.
@see isParseIntegerOnly
@stable ICU 2.0
```

<a id="sym-1825922"></a>

## NumberFormat::setLenient

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 701 · prototype

```
void NumberFormat::setLenient(UBool enable)
```

Комментарий исходника

```
Sets whether lenient parsing should be enabled (it is off by default).

@param enable \c TRUE if lenient parsing should be used,
              \c FALSE otherwise.
@stable ICU 4.8
```

<a id="sym-1825923"></a>

## NumberFormat::isLenient

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 711 · prototype

```
UBool NumberFormat::isLenient(void) const
```

Комментарий исходника

```
Returns whether lenient parsing is enabled (it is off by default).

@return \c TRUE if lenient parsing is enabled,
        \c FALSE otherwise.
@see #setLenient
@stable ICU 4.8
```

<a id="sym-1825924"></a>

## NumberFormat::createInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 721 · prototype

```
NumberFormat * U_EXPORT2 NumberFormat::createInstance(UErrorCode &)
```

Комментарий исходника

```
Create a default style NumberFormat for the current default locale.
The default formatting style is locale dependent.
<p>
<strong>NOTE:</strong> New users are strongly encouraged to use
{@link icu::number::NumberFormatter} instead of NumberFormat.
@stable ICU 2.0
```

<a id="sym-1825925"></a>

## NumberFormat::createInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 732 · prototype

```
NumberFormat * U_EXPORT2 NumberFormat::createInstance(const Locale & inLocale,UErrorCode &)
```

Комментарий исходника

```
Create a default style NumberFormat for the specified locale.
The default formatting style is locale dependent.
@param inLocale    the given locale.
<p>
<strong>NOTE:</strong> New users are strongly encouraged to use
{@link icu::number::NumberFormatter} instead of NumberFormat.
@stable ICU 2.0
```

<a id="sym-1825926"></a>

## NumberFormat::createInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 746 · prototype

```
NumberFormat * U_EXPORT2 NumberFormat::createInstance(const Locale & desiredLocale,UNumberFormatStyle style,UErrorCode & errorCode)
```

Комментарий исходника

```
Create a specific style NumberFormat for the specified locale.
<p>
<strong>NOTE:</strong> New users are strongly encouraged to use
{@link icu::number::NumberFormatter} instead of NumberFormat.
@param desiredLocale    the given locale.
@param style            the given style.
@param errorCode        Output param filled with success/failure status.
@return                 A new NumberFormat instance.
@stable ICU 4.8
```

<a id="sym-1825927"></a>

## NumberFormat::internalCreateInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 757 · prototype

```
NumberFormat * NumberFormat::internalCreateInstance(const Locale & desiredLocale,UNumberFormatStyle style,UErrorCode & errorCode)
```

Комментарий исходника

```
ICU use only.
Creates NumberFormat instance without using the cache.
@internal
```

<a id="sym-1825928"></a>

## NumberFormat::createSharedInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 769 · prototype

```
const SharedNumberFormat * U_EXPORT2 NumberFormat::createSharedInstance(const Locale & inLocale,UNumberFormatStyle style,UErrorCode & status)
```

Комментарий исходника

```
ICU use only.
Returns handle to the shared, cached NumberFormat instance for given
locale. On success, caller must call removeRef() on returned value
once it is done with the shared instance.
@internal
```

<a id="sym-1825929"></a>

## NumberFormat::createCurrencyInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 781 · prototype

```
NumberFormat * U_EXPORT2 NumberFormat::createCurrencyInstance(UErrorCode &)
```

Комментарий исходника

```
Returns a currency format for the current default locale.
<p>
<strong>NOTE:</strong> New users are strongly encouraged to use
{@link icu::number::NumberFormatter} instead of NumberFormat.
@stable ICU 2.0
```

<a id="sym-1825930"></a>

## NumberFormat::createCurrencyInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 791 · prototype

```
NumberFormat * U_EXPORT2 NumberFormat::createCurrencyInstance(const Locale & inLocale,UErrorCode &)
```

Комментарий исходника

```
Returns a currency format for the specified locale.
<p>
<strong>NOTE:</strong> New users are strongly encouraged to use
{@link icu::number::NumberFormatter} instead of NumberFormat.
@param inLocale    the given locale.
@stable ICU 2.0
```

<a id="sym-1825931"></a>

## NumberFormat::createPercentInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 801 · prototype

```
NumberFormat * U_EXPORT2 NumberFormat::createPercentInstance(UErrorCode &)
```

Комментарий исходника

```
Returns a percentage format for the current default locale.
<p>
<strong>NOTE:</strong> New users are strongly encouraged to use
{@link icu::number::NumberFormatter} instead of NumberFormat.
@stable ICU 2.0
```

<a id="sym-1825932"></a>

## NumberFormat::createPercentInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 811 · prototype

```
NumberFormat * U_EXPORT2 NumberFormat::createPercentInstance(const Locale & inLocale,UErrorCode &)
```

Комментарий исходника

```
Returns a percentage format for the specified locale.
<p>
<strong>NOTE:</strong> New users are strongly encouraged to use
{@link icu::number::NumberFormatter} instead of NumberFormat.
@param inLocale    the given locale.
@stable ICU 2.0
```

<a id="sym-1825933"></a>

## NumberFormat::createScientificInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 821 · prototype

```
NumberFormat * U_EXPORT2 NumberFormat::createScientificInstance(UErrorCode &)
```

Комментарий исходника

```
Returns a scientific format for the current default locale.
<p>
<strong>NOTE:</strong> New users are strongly encouraged to use
{@link icu::number::NumberFormatter} instead of NumberFormat.
@stable ICU 2.0
```

<a id="sym-1825934"></a>

## NumberFormat::createScientificInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 831 · prototype

```
NumberFormat * U_EXPORT2 NumberFormat::createScientificInstance(const Locale & inLocale,UErrorCode &)
```

Комментарий исходника

```
Returns a scientific format for the specified locale.
<p>
<strong>NOTE:</strong> New users are strongly encouraged to use
{@link icu::number::NumberFormatter} instead of NumberFormat.
@param inLocale    the given locale.
@stable ICU 2.0
```

<a id="sym-1825935"></a>

## NumberFormat::getAvailableLocales

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 839 · prototype

```
const Locale * U_EXPORT2 NumberFormat::getAvailableLocales(int32_t & count)
```

Комментарий исходника

```
Get the set of Locales for which NumberFormats are installed.
@param count    Output param to receive the size of the locales
@stable ICU 2.0
```

<a id="sym-1825936"></a>

## NumberFormat::registerFactory

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 852 · prototype

```
URegistryKey U_EXPORT2 NumberFormat::registerFactory(NumberFormatFactory * toAdopt,UErrorCode & status)
```

Комментарий исходника

```
Register a new NumberFormatFactory.  The factory will be adopted.
Because ICU may choose to cache NumberFormat objects internally,
this must be called at application startup, prior to any calls to
NumberFormat::createInstance to avoid undefined behavior.
@param toAdopt the NumberFormatFactory instance to be adopted
@param status the in/out status code, no special meanings are assigned
@return a registry key that can be used to unregister this factory
@stable ICU 2.6
```

<a id="sym-1825937"></a>

## NumberFormat::unregister

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 866 · prototype

```
UBool U_EXPORT2 NumberFormat::unregister(URegistryKey key,UErrorCode & status)
```

Комментарий исходника

```
Unregister a previously-registered NumberFormatFactory using the key returned from the
register call.  Key becomes invalid after a successful call and should not be used again.
The NumberFormatFactory corresponding to the key will be deleted.
Because ICU may choose to cache NumberFormat objects internally,
this should be called during application shutdown, after all calls to
NumberFormat::createInstance to avoid undefined behavior.
@param key the registry key returned by a previous call to registerFactory
@param status the in/out status code, no special meanings are assigned
@return TRUE if the factory for the key was successfully unregistered
@stable ICU 2.6
```

<a id="sym-1825938"></a>

## NumberFormat::getAvailableLocales

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 874 · prototype

```
StringEnumeration * U_EXPORT2 NumberFormat::getAvailableLocales(void)
```

Комментарий исходника

```
Return a StringEnumeration over the locales available at the time of the call,
including registered locales.
@return a StringEnumeration over the locales available at the time of the call
@stable ICU 2.6
```

<a id="sym-1825939"></a>

## NumberFormat::isGroupingUsed

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 886 · prototype

```
UBool NumberFormat::isGroupingUsed(void) const
```

Комментарий исходника

```
Returns true if grouping is used in this format. For example,
in the English locale, with grouping on, the number 1234567
might be formatted as "1,234,567". The grouping separator as
well as the size of each group is locale dependent and is
determined by sub-classes of NumberFormat.
@see setGroupingUsed
@stable ICU 2.0
```

<a id="sym-1825940"></a>

## NumberFormat::setGroupingUsed

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 894 · prototype

```
void NumberFormat::setGroupingUsed(UBool newValue)
```

Комментарий исходника

```
Set whether or not grouping will be used in this format.
@param newValue    True, grouping will be used in this format.
@see getGroupingUsed
@stable ICU 2.0
```

<a id="sym-1825941"></a>

## NumberFormat::getMaximumIntegerDigits

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 904 · prototype

```
int32_t NumberFormat::getMaximumIntegerDigits(void) const
```

Комментарий исходника

```
Returns the maximum number of digits allowed in the integer portion of a
number.
@return     the maximum number of digits allowed in the integer portion of a
            number.
@see setMaximumIntegerDigits
@stable ICU 2.0
```

<a id="sym-1825942"></a>

## NumberFormat::setMaximumIntegerDigits

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 918 · prototype

```
void NumberFormat::setMaximumIntegerDigits(int32_t newValue)
```

Комментарий исходника

```
Sets the maximum number of digits allowed in the integer portion of a
number. maximumIntegerDigits must be >= minimumIntegerDigits.  If the
new value for maximumIntegerDigits is less than the current value
of minimumIntegerDigits, then minimumIntegerDigits will also be set to
the new value.

@param newValue    the new value for the maximum number of digits
                   allowed in the integer portion of a number.
@see getMaximumIntegerDigits
@stable ICU 2.0
```

<a id="sym-1825943"></a>

## NumberFormat::getMinimumIntegerDigits

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 928 · prototype

```
int32_t NumberFormat::getMinimumIntegerDigits(void) const
```

Комментарий исходника

```
Returns the minimum number of digits allowed in the integer portion of a
number.
@return    the minimum number of digits allowed in the integer portion of a
           number.
@see setMinimumIntegerDigits
@stable ICU 2.0
```

<a id="sym-1825944"></a>

## NumberFormat::setMinimumIntegerDigits

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 940 · prototype

```
void NumberFormat::setMinimumIntegerDigits(int32_t newValue)
```

Комментарий исходника

```
Sets the minimum number of digits allowed in the integer portion of a
number. minimumIntegerDigits must be &lt;= maximumIntegerDigits.  If the
new value for minimumIntegerDigits exceeds the current value
of maximumIntegerDigits, then maximumIntegerDigits will also be set to
the new value.
@param newValue    the new value to be set.
@see getMinimumIntegerDigits
@stable ICU 2.0
```

<a id="sym-1825945"></a>

## NumberFormat::getMaximumFractionDigits

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 950 · prototype

```
int32_t NumberFormat::getMaximumFractionDigits(void) const
```

Комментарий исходника

```
Returns the maximum number of digits allowed in the fraction portion of a
number.
@return    the maximum number of digits allowed in the fraction portion of a
           number.
@see setMaximumFractionDigits
@stable ICU 2.0
```

<a id="sym-1825946"></a>

## NumberFormat::setMaximumFractionDigits

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 962 · prototype

```
void NumberFormat::setMaximumFractionDigits(int32_t newValue)
```

Комментарий исходника

```
Sets the maximum number of digits allowed in the fraction portion of a
number. maximumFractionDigits must be >= minimumFractionDigits.  If the
new value for maximumFractionDigits is less than the current value
of minimumFractionDigits, then minimumFractionDigits will also be set to
the new value.
@param newValue    the new value to be set.
@see getMaximumFractionDigits
@stable ICU 2.0
```

<a id="sym-1825947"></a>

## NumberFormat::getMinimumFractionDigits

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 972 · prototype

```
int32_t NumberFormat::getMinimumFractionDigits(void) const
```

Комментарий исходника

```
Returns the minimum number of digits allowed in the fraction portion of a
number.
@return    the minimum number of digits allowed in the fraction portion of a
           number.
@see setMinimumFractionDigits
@stable ICU 2.0
```

<a id="sym-1825948"></a>

## NumberFormat::setMinimumFractionDigits

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 984 · prototype

```
void NumberFormat::setMinimumFractionDigits(int32_t newValue)
```

Комментарий исходника

```
Sets the minimum number of digits allowed in the fraction portion of a
number. minimumFractionDigits must be &lt;= maximumFractionDigits.   If the
new value for minimumFractionDigits exceeds the current value
of maximumFractionDigits, then maximumIntegerDigits will also be set to
the new value
@param newValue    the new value to be set.
@see getMinimumFractionDigits
@stable ICU 2.0
```

<a id="sym-1825949"></a>

## NumberFormat::setCurrency

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 998 · prototype

```
void NumberFormat::setCurrency(const char16_t * theCurrency,UErrorCode & ec)
```

Комментарий исходника

```
Sets the currency used to display currency
amounts.  This takes effect immediately, if this format is a
currency format.  If this format is not a currency format, then
the currency is used if and when this object becomes a
currency format.
@param theCurrency a 3-letter ISO code indicating new currency
to use.  It need not be null-terminated.  May be the empty
string or NULL to indicate no currency.
@param ec input-output error code
@stable ICU 3.0
```

<a id="sym-1825950"></a>

## NumberFormat::getCurrency

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 1007 · prototype

```
const char16_t * NumberFormat::getCurrency() const
```

Комментарий исходника

```
Gets the currency used to display currency
amounts.  This may be an empty string for some subclasses.
@return a 3-letter null-terminated ISO code indicating
the currency in use, or a pointer to the empty string.
@stable ICU 2.6
```

<a id="sym-1825951"></a>

## NumberFormat::setContext

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 1018 · prototype

```
void NumberFormat::setContext(UDisplayContext value,UErrorCode & status)
```

Комментарий исходника

```
Set a particular UDisplayContext value in the formatter, such as
UDISPCTX_CAPITALIZATION_FOR_STANDALONE.
@param value The UDisplayContext value to set.
@param status Input/output status. If at entry this indicates a failure
              status, the function will do nothing; otherwise this will be
              updated with any new status from the function.
@stable ICU 53
```

<a id="sym-1825952"></a>

## NumberFormat::getContext

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 1030 · prototype

```
UDisplayContext NumberFormat::getContext(UDisplayContextType type,UErrorCode & status) const
```

Комментарий исходника

```
Get the formatter's UDisplayContext value for the specified UDisplayContextType,
such as UDISPCTX_TYPE_CAPITALIZATION.
@param type The UDisplayContextType whose value to return
@param status Input/output status. If at entry this indicates a failure
              status, the function will do nothing; otherwise this will be
              updated with any new status from the function.
@return The UDisplayContextValue for the specified type.
@stable ICU 53
```

<a id="sym-1825953"></a>

## NumberFormat::getRoundingMode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 1038 · prototype

```
ERoundingMode NumberFormat::getRoundingMode(void) const
```

Комментарий исходника

```
Get the rounding mode. This will always return NumberFormat::ERoundingMode::kRoundUnnecessary
if the subclass does not support rounding. 
@return A rounding mode
@stable ICU 60
```

<a id="sym-1825954"></a>

## NumberFormat::setRoundingMode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 1045 · prototype

```
void NumberFormat::setRoundingMode(ERoundingMode roundingMode)
```

Комментарий исходника

```
Set the rounding mode. If a subclass does not support rounding, this will do nothing.
@param roundingMode A rounding mode
@stable ICU 60
```

<a id="sym-1825955"></a>

## NumberFormat::getStaticClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 1057 · prototype

```
UClassID U_EXPORT2 NumberFormat::getStaticClassID(void)
```

Комментарий исходника

```
Return the class ID for this class.  This is useful for
comparing to a return value from getDynamicClassID(). Note that,
because NumberFormat is an abstract base class, no fully constructed object
will have the class ID returned by NumberFormat::getStaticClassID().
@return The class ID for all objects of this class.
@stable ICU 2.0
```

<a id="sym-1825956"></a>

## NumberFormat::getDynamicClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 1070 · prototype

```
UClassID NumberFormat::getDynamicClassID(void) const
```

Явное объявление · строки 1070–1070

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1825957"></a>

## NumberFormat::NumberFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 1078 · prototype

```
NumberFormat::NumberFormat()
```

Комментарий исходника

```
Default constructor for subclass use only.
@stable ICU 2.0
```

<a id="sym-1825958"></a>

## NumberFormat::NumberFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 1084 · prototype

```
NumberFormat::NumberFormat(const NumberFormat &)
```

Комментарий исходника

```
Copy constructor.
@stable ICU 2.0
```

<a id="sym-1825959"></a>

## NumberFormat::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 1090 · prototype

```
NumberFormat & NumberFormat::operator =(const NumberFormat &)
```

Комментарий исходника

```
Assignment operator.
@stable ICU 2.0
```

<a id="sym-1825960"></a>

## NumberFormat::getEffectiveCurrency

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 1100 · prototype

```
void NumberFormat::getEffectiveCurrency(char16_t * result,UErrorCode & ec) const
```

Комментарий исходника

```
Returns the currency in effect for this formatter.  Subclasses
should override this method as needed.  Unlike getCurrency(),
this method should never return "".
@result output parameter for null-terminated result, which must
have a capacity of at least 4
@internal
```

<a id="sym-1825961"></a>

## NumberFormat::makeInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 1109 · prototype

```
NumberFormat * NumberFormat::makeInstance(const Locale & desiredLocale,UNumberFormatStyle style,UBool mustBeDecimalFormat,UErrorCode & errorCode)
```

Комментарий исходника

```
Creates the specified number format style of the desired locale.
If mustBeDecimalFormat is TRUE, then the returned pointer is
either a DecimalFormat or it is NULL.
@internal
```

<a id="sym-1825962"></a>

## NumberFormat::isStyleSupported

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 1117 · prototype

```
UBool NumberFormat::isStyleSupported(UNumberFormatStyle style)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825963"></a>

## NumberFormat::makeInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 1126 · prototype

```
NumberFormat * NumberFormat::makeInstance(const Locale & desiredLocale,UNumberFormatStyle style,UErrorCode & errorCode)
```

Комментарий исходника

```
Creates the specified decimal format style of the desired locale.
@param desiredLocale    the given locale.
@param style            the given style.
@param errorCode        Output param filled with success/failure status.
@return                 A new NumberFormat instance.
```

<a id="sym-1825964"></a>

## NumberFormatFactory::~NumberFormatFactory

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 1172 · prototype

```
NumberFormatFactory::~NumberFormatFactory()
```

Комментарий исходника

```
Destructor
@stable ICU 3.0
```

<a id="sym-1825965"></a>

## NumberFormatFactory::visible

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 1180 · prototype

```
UBool NumberFormatFactory::visible(void) const
```

Явное объявление · строки 1180–1180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1825966"></a>

## NumberFormatFactory::getSupportedIDs

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 1187 · prototype

```
const UnicodeString * NumberFormatFactory::getSupportedIDs(int32_t & count,UErrorCode & status) const
```

Явное объявление · строки 1187–1187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1825967"></a>

## NumberFormatFactory::createFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 1196 · prototype

```
NumberFormat * NumberFormatFactory::createFormat(const Locale & loc,UNumberFormatStyle formatType)
```

Явное объявление · строки 1196–1196

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1825968"></a>

## SimpleNumberFormatFactory::SimpleNumberFormatFactory

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 1221 · prototype

```
SimpleNumberFormatFactory::SimpleNumberFormatFactory(const Locale & locale,UBool visible=TRUE)
```

Комментарий исходника

```
@stable ICU 2.6
```

<a id="sym-1825969"></a>

## SimpleNumberFormatFactory::~SimpleNumberFormatFactory

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 1226 · prototype

```
SimpleNumberFormatFactory::~SimpleNumberFormatFactory()
```

Комментарий исходника

```
@stable ICU 3.0
```

<a id="sym-1825970"></a>

## SimpleNumberFormatFactory::visible

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 1231 · prototype

```
UBool SimpleNumberFormatFactory::visible(void) const
```

Комментарий исходника

```
@stable ICU 2.6
```

<a id="sym-1825971"></a>

## SimpleNumberFormatFactory::getSupportedIDs

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 1236 · prototype

```
const UnicodeString * SimpleNumberFormatFactory::getSupportedIDs(int32_t & count,UErrorCode & status) const
```

Комментарий исходника

```
@stable ICU 2.6
```

<a id="sym-1825972"></a>

## NumberFormat::isParseIntegerOnly

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 1243 · function

```
UBool NumberFormat::isParseIntegerOnly() const
```

AST · строки 1243–1246

```
1245 Возвращает fParseIntegerOnly
```

<a id="sym-1825973"></a>

## NumberFormat::isLenient

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numfmt.h, строка 1249 · function

```
UBool NumberFormat::isLenient() const
```

AST · строки 1249–1252

```
1251 Возвращает fLenient
```

<a id="sym-1825974"></a>

## NumberingSystem::NumberingSystem

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numsys.h, строка 66 · prototype

```
NumberingSystem::NumberingSystem()
```

Комментарий исходника

```
Default Constructor.

@stable ICU 4.2
```

<a id="sym-1825975"></a>

## NumberingSystem::NumberingSystem

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numsys.h, строка 72 · prototype

```
NumberingSystem::NumberingSystem(const NumberingSystem & other)
```

Комментарий исходника

```
Copy constructor.
@stable ICU 4.2
```

<a id="sym-1825976"></a>

## NumberingSystem::~NumberingSystem

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numsys.h, строка 78 · prototype

```
NumberingSystem::~NumberingSystem()
```

Комментарий исходника

```
Destructor.
@stable ICU 4.2
```

<a id="sym-1825977"></a>

## NumberingSystem::createInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numsys.h, строка 86 · prototype

```
NumberingSystem * U_EXPORT2 NumberingSystem::createInstance(const Locale & inLocale,UErrorCode & status)
```

Комментарий исходника

```
Create the default numbering system associated with the specified locale.
@param inLocale The given locale.
@param status ICU status
@stable ICU 4.2
```

<a id="sym-1825978"></a>

## NumberingSystem::createInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numsys.h, строка 92 · prototype

```
NumberingSystem * U_EXPORT2 NumberingSystem::createInstance(UErrorCode & status)
```

Комментарий исходника

```
Create the default numbering system associated with the default locale.
@stable ICU 4.2
```

<a id="sym-1825979"></a>

## NumberingSystem::createInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numsys.h, строка 103 · prototype

```
NumberingSystem * U_EXPORT2 NumberingSystem::createInstance(int32_t radix,UBool isAlgorithmic,const UnicodeString & description,UErrorCode & status)
```

Комментарий исходника

```
Create a numbering system using the specified radix, type, and description. 
@param radix         The radix (base) for this numbering system.
@param isAlgorithmic TRUE if the numbering system is algorithmic rather than numeric.
@param description   The string representing the set of digits used in a numeric system, or the name of the RBNF
                     ruleset to be used in an algorithmic system.
@param status ICU status
@stable ICU 4.2
```

<a id="sym-1825980"></a>

## NumberingSystem::getAvailableNames

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numsys.h, строка 114 · prototype

```
StringEnumeration * U_EXPORT2 NumberingSystem::getAvailableNames(UErrorCode & status)
```

Комментарий исходника

```
Return a StringEnumeration over all the names of numbering systems known to ICU.
The numbering system names will be in alphabetical (invariant) order.

The returned StringEnumeration is owned by the caller, who must delete it when
finished with it.

@stable ICU 4.2
```

<a id="sym-1825981"></a>

## NumberingSystem::createInstanceByName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numsys.h, строка 130 · prototype

```
NumberingSystem * U_EXPORT2 NumberingSystem::createInstanceByName(const char * name,UErrorCode & status)
```

Комментарий исходника

```
Create a numbering system from one of the predefined numbering systems specified
by CLDR and known to ICU, such as "latn", "arabext", or "hanidec"; the full list
is returned by unumsys_openAvailableNames. Note that some of the names listed at
http://unicode.org/repos/cldr/tags/latest/common/bcp47/number.xml - e.g.
default, native, traditional, finance - do not identify specific numbering systems,
but rather key values that may only be used as part of a locale, which in turn
defines how they are mapped to a specific numbering system such as "latn" or "hant".

@param name   The name of the numbering system.
@param status ICU status; set to U_UNSUPPORTED_ERROR if numbering system not found.
@return The NumberingSystem instance, or nullptr if not found.
@stable ICU 4.2
```

<a id="sym-1825982"></a>

## NumberingSystem::getRadix

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numsys.h, строка 139 · prototype

```
int32_t NumberingSystem::getRadix() const
```

Комментарий исходника

```
Returns the radix of this numbering system. Simple positional numbering systems
typically have radix 10, but might have a radix of e.g. 16 for hexadecimal. The
radix is less well-defined for non-positional algorithmic systems.
@stable ICU 4.2
```

<a id="sym-1825983"></a>

## NumberingSystem::getName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numsys.h, строка 149 · prototype

```
const char * NumberingSystem::getName() const
```

Комментарий исходника

```
Returns the name of this numbering system if it was created using one of the predefined names
known to ICU.  Otherwise, returns NULL.
The predefined names are identical to the numbering system names as defined by
the BCP47 definition in Unicode CLDR.
See also, http://www.unicode.org/repos/cldr/tags/latest/common/bcp47/number.xml
@stable ICU 4.6
```

<a id="sym-1825984"></a>

## NumberingSystem::getDescription

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numsys.h, строка 161 · prototype

```
UnicodeString NumberingSystem::getDescription() const
```

Комментарий исходника

```
Returns the description string of this numbering system. For simple
positional systems this is the ordered string of digits (with length matching
the radix), e.g. "\u3007\u4E00\u4E8C\u4E09\u56DB\u4E94\u516D\u4E03\u516B\u4E5D"
for "hanidec"; it would be "0123456789ABCDEF" for hexadecimal. For
algorithmic systems this is the name of the RBNF ruleset used for formatting,
e.g. "zh/SpelloutRules/%spellout-cardinal" for "hans" or "%greek-upper" for
"grek".
@stable ICU 4.2
```

<a id="sym-1825985"></a>

## NumberingSystem::isAlgorithmic

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numsys.h, строка 172 · prototype

```
UBool NumberingSystem::isAlgorithmic() const
```

Комментарий исходника

```
Returns TRUE if the given numbering system is algorithmic

@return         TRUE if the numbering system is algorithmic.
                Otherwise, return FALSE.
@stable ICU 4.2
```

<a id="sym-1825986"></a>

## NumberingSystem::getStaticClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numsys.h, строка 180 · prototype

```
UClassID U_EXPORT2 NumberingSystem::getStaticClassID(void)
```

Комментарий исходника

```
ICU "poor man's RTTI", returns a UClassID for this class.

@stable ICU 4.2
```

<a id="sym-1825987"></a>

## NumberingSystem::getDynamicClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numsys.h, строка 187 · prototype

```
UClassID NumberingSystem::getDynamicClassID() const
```

Комментарий исходника

```
ICU "poor man's RTTI", returns a UClassID for the actual class.

@stable ICU 4.2
```

<a id="sym-1825988"></a>

## NumberingSystem::setRadix

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numsys.h, строка 196 · prototype

```
void NumberingSystem::setRadix(int32_t radix)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825989"></a>

## NumberingSystem::setAlgorithmic

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numsys.h, строка 198 · prototype

```
void NumberingSystem::setAlgorithmic(UBool algorithmic)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825990"></a>

## NumberingSystem::setDesc

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numsys.h, строка 200 · prototype

```
void NumberingSystem::setDesc(const UnicodeString & desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825991"></a>

## NumberingSystem::setName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numsys.h, строка 202 · prototype

```
void NumberingSystem::setName(const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825992"></a>

## NumberingSystem::isValidDigitString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numsys.h, строка 204 · prototype

```
UBool NumberingSystem::isValidDigitString(const UnicodeString & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1825993"></a>

## NumberingSystem::hasContiguousDecimalDigits

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/numsys.h, строка 206 · prototype

```
UBool NumberingSystem::hasContiguousDecimalDigits() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1825994"></a>

## ParsePosition::ParsePosition

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/parsepos.h, строка 55 · function

```
ParsePosition::ParsePosition()
```

AST · строки 55–59

```
56 Инициализирует — : UObject(), index(0), errorIndex(-1)
59 Пустое тело функции.
```

<a id="sym-1825995"></a>

## ParsePosition::ParsePosition

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/parsepos.h, строка 66 · function

```
ParsePosition::ParsePosition(int32_t newIndex)
```

AST · строки 66–70

```
67 Инициализирует — : UObject(), index(newIndex), errorIndex(-1)
70 Пустое тело функции.
```

<a id="sym-1825996"></a>

## ParsePosition::ParsePosition

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/parsepos.h, строка 77 · function

```
ParsePosition::ParsePosition(const ParsePosition & copy)
```

AST · строки 77–81

```
78 Инициализирует — : UObject(copy), index(copy.index), errorIndex(copy.errorIndex)
81 Пустое тело функции.
```

<a id="sym-1825997"></a>

## ParsePosition::~ParsePosition

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/parsepos.h, строка 87 · prototype

```
ParsePosition::~ParsePosition()
```

Комментарий исходника

```
Destructor
@stable ICU 2.0
```

<a id="sym-1825998"></a>

## ParsePosition::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/parsepos.h, строка 93 · prototype

```
ParsePosition & ParsePosition::operator =(const ParsePosition & copy)
```

[Разбор связанной реализации](symbols-1827.md#sym-1826008)

Комментарий исходника

```
Assignment operator
@stable ICU 2.0
```

<a id="sym-1825999"></a>

## ParsePosition::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/parsepos.h, строка 100 · prototype

```
UBool ParsePosition::operator ==(const ParsePosition & that) const
```

[Разбор связанной реализации](symbols-1827.md#sym-1826009)

Комментарий исходника

```
Equality operator.
@return TRUE if the two parse positions are equal, FALSE otherwise.
@stable ICU 2.0
```

<a id="sym-1826000"></a>

## ParsePosition::operator !=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/parsepos.h, строка 107 · prototype

```
UBool ParsePosition::operator !=(const ParsePosition & that) const
```

[Разбор связанной реализации](symbols-1827.md#sym-1826010)

Комментарий исходника

```
Equality operator.
@return TRUE if the two parse positions are not equal, FALSE otherwise.
@stable ICU 2.0
```

