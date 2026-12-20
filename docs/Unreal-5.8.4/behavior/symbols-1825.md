# Записи 1824001–1825000

[По модулям](README.md) · [Предыдущий том](symbols-1824.md) · [Следующий том](symbols-1826.md)

<a id="sym-1824001"></a>

## Collator::safeClone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/coll.h, строка 982 · prototype

```
Collator * Collator::safeClone(void) const
```

Комментарий исходника

```
Same as clone().
The base class implementation simply calls clone().
@return a copy of this object, owned by the caller
@see clone()
@deprecated ICU 50 no need to have two methods for cloning
```

<a id="sym-1824002"></a>

## Collator::getSortKey

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/coll.h, строка 1000 · prototype

```
int32_t Collator::getSortKey(const UnicodeString & source,uint8_t * result,int32_t resultLength) const
```

Явное объявление · строки 1000–1000

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1824003"></a>

## Collator::getSortKey

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/coll.h, строка 1023 · prototype

```
int32_t Collator::getSortKey(const char16_t * source,int32_t sourceLength,uint8_t * result,int32_t resultLength) const
```

Явное объявление · строки 1023–1023

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1824004"></a>

## Collator::getBound

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/coll.h, строка 1063 · prototype

```
int32_t U_EXPORT2 Collator::getBound(const uint8_t * source,int32_t sourceLength,UColBoundMode boundType,uint32_t noOfLevels,uint8_t * result,int32_t resultLength,UErrorCode & status)
```

Комментарий исходника

```
Produce a bound for a given sortkey and a number of levels.
Return value is always the number of bytes needed, regardless of
whether the result buffer was big enough or even valid.<br>
Resulting bounds can be used to produce a range of strings that are
between upper and lower bounds. For example, if bounds are produced
for a sortkey of string "smith", strings between upper and lower
bounds with one level would include "Smith", "SMITH", "sMiTh".<br>
There are two upper bounds that can be produced. If UCOL_BOUND_UPPER
is produced, strings matched would be as above. However, if bound
produced using UCOL_BOUND_UPPER_LONG is used, the above example will
also match "Smithsonian" and similar.<br>
For more on usage, see example in cintltst/capitst.c in procedure
TestBounds.
Sort keys may be compared using <TT>strcmp</TT>.
@param source The source sortkey.
@param sourceLength The length of source, or -1 if null-terminated.
                    (If an unmodified sortkey is passed, it is always null
                     terminated).
@param boundType Type of bound required. It can be UCOL_BOUND_LOWER, which
                 produces a lower inclusive bound, UCOL_BOUND_UPPER, that
                 produces upper bound that matches strings of the same length
                 or UCOL_BOUND_UPPER_LONG that matches strings that have the
                 same starting substring as the source string.
@param noOfLevels  Number of levels required in the resulting bound (for most
                   uses, the recommended value is 1). See users guide for
                   explanation on number of levels a sortkey can have.
@param result A pointer to a buffer to receive the resulting sortkey.
@param resultLength The maximum size of result.
@param status Used for returning error code if something went wrong. If the
              number of levels requested is higher than the number of levels
              in the source key, a warning (U_SORT_KEY_TOO_SHORT_WARNING) is
              issued.
@return The size needed to fully store the bound.
@see ucol_keyHashCode
@stable ICU 2.1
```

<a id="sym-1824005"></a>

## Collator::Collator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/coll.h, строка 1083 · prototype

```
Collator::Collator()
```

Комментарий исходника

```
Default constructor.
Constructor is different from the old default Collator constructor.
The task for determing the default collation strength and normalization
mode is left to the child class.
@stable ICU 2.0
```

<a id="sym-1824006"></a>

## Collator::Collator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/coll.h, строка 1097 · prototype

```
Collator::Collator(UCollationStrength collationStrength,UNormalizationMode decompositionMode)
```

Комментарий исходника

```
Constructor.
Empty constructor, does not handle the arguments.
This constructor is done for backward compatibility with 1.7 and 1.8.
The task for handling the argument collation strength and normalization
mode is left to the child class.
@param collationStrength collation strength
@param decompositionMode
@deprecated ICU 2.4. Subclasses should use the default constructor
instead and handle the strength and normalization mode themselves.
```

<a id="sym-1824007"></a>

## Collator::Collator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/coll.h, строка 1106 · prototype

```
Collator::Collator(const Collator & other)
```

Комментарий исходника

```
Copy constructor.
@param other Collator object to be copied from
@stable ICU 2.0
```

<a id="sym-1824008"></a>

## Collator::setLocales

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/coll.h, строка 1116 · prototype

```
void Collator::setLocales(const Locale & requestedLocale,const Locale & validLocale,const Locale & actualLocale)
```

Комментарий исходника

```
Used internally by registration to define the requested and valid locales.
@param requestedLocale the requested locale
@param validLocale the valid locale
@param actualLocale the actual locale
@internal
```

<a id="sym-1824009"></a>

## Collator::internalGetShortDefinitionString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/coll.h, строка 1141 · prototype

```
int32_t Collator::internalGetShortDefinitionString(const char * locale,char * buffer,int32_t capacity,UErrorCode & status) const
```

Комментарий исходника

```
Get the short definition string for a collator. This internal API harvests the collator's
 locale and the attribute set and produces a string that can be used for opening
 a collator with the same attributes using the ucol_openFromShortString API.
 This string will be normalized.
 The structure and the syntax of the string is defined in the "Naming collators"
 section of the users guide:
 http://userguide.icu-project.org/collation/concepts#TOC-Collator-naming-scheme
 This function supports preflighting.

 This is internal, and intended to be used with delegate converters.

 @param locale a locale that will appear as a collators locale in the resulting
               short string definition. If NULL, the locale will be harvested
               from the collator.
 @param buffer space to hold the resulting string
 @param capacity capacity of the buffer
 @param status for returning errors. All the preflighting errors are featured
 @return length of the resulting string
 @see ucol_openFromShortString
 @see ucol_normalizeShortDefinitionString
 @see ucol_getShortDefinitionString
 @internal
```

<a id="sym-1824010"></a>

## Collator::internalCompareUTF8

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/coll.h, строка 1150 · prototype

```
UCollationResult Collator::internalCompareUTF8(const char * left,int32_t leftLength,const char * right,int32_t rightLength,UErrorCode & errorCode) const
```

Комментарий исходника

```
Implements ucol_strcollUTF8().
@internal
```

<a id="sym-1824011"></a>

## Collator::internalNextSortKeyPart

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/coll.h, строка 1160 · prototype

```
int32_t Collator::internalNextSortKeyPart(UCharIterator * iter,uint32_t state[2],uint8_t * dest,int32_t count,UErrorCode & errorCode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1824012"></a>

## Collator::fromUCollator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/coll.h, строка 1166 · function

```
Collator * Collator::fromUCollator(UCollator * uc)
```

AST · строки 1166–1168

```
1167 Возвращает reinterpret_cast<Collator *>(uc)
```

<a id="sym-1824013"></a>

## Collator::fromUCollator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/coll.h, строка 1170 · function

```
const Collator * Collator::fromUCollator(const UCollator * uc)
```

AST · строки 1170–1172

```
1171 Возвращает reinterpret_cast<const Collator *>(uc)
```

<a id="sym-1824014"></a>

## Collator::toUCollator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/coll.h, строка 1174 · function

```
UCollator * Collator::toUCollator()
```

AST · строки 1174–1176

```
1175 Возвращает reinterpret_cast<UCollator *>(this)
```

<a id="sym-1824015"></a>

## Collator::toUCollator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/coll.h, строка 1178 · function

```
const UCollator * Collator::toUCollator() const
```

AST · строки 1178–1180

```
1179 Возвращает reinterpret_cast<const UCollator *>(this)
```

<a id="sym-1824016"></a>

## Collator::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/coll.h, строка 1187 · prototype

```
Collator & Collator::operator =(const Collator & other)
```

Комментарий исходника

```
Assignment operator. Private for now.
```

<a id="sym-1824017"></a>

## Collator::makeInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/coll.h, строка 1193 · prototype

```
Collator * Collator::makeInstance(const Locale & desiredLocale,UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824018"></a>

## CollatorFactory::~CollatorFactory

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/coll.h, строка 1221 · prototype

```
CollatorFactory::~CollatorFactory()
```

Комментарий исходника

```
Destructor
@stable ICU 3.0
```

<a id="sym-1824019"></a>

## CollatorFactory::visible

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/coll.h, строка 1230 · prototype

```
UBool CollatorFactory::visible(void) const
```

Комментарий исходника

```
Return true if this factory is visible.  Default is true.
If not visible, the locales supported by this factory will not
be listed by getAvailableLocales.
@return true if the factory is visible.
@stable ICU 2.6
```

<a id="sym-1824020"></a>

## CollatorFactory::createCollator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/coll.h, строка 1239 · prototype

```
Collator * CollatorFactory::createCollator(const Locale & loc)
```

Явное объявление · строки 1239–1239

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1824021"></a>

## CollatorFactory::getDisplayName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/coll.h, строка 1251 · prototype

```
UnicodeString & CollatorFactory::getDisplayName(const Locale & objectLocale,const Locale & displayLocale,UnicodeString & result)
```

Комментарий исходника

```
Return the name of the collator for the objectLocale, localized for the displayLocale.
If objectLocale is not supported, or the factory is not visible, set the result string
to bogus.
@param objectLocale the locale identifying the collator
@param displayLocale the locale for which the display name of the collator should be localized
@param result an output parameter for the display name, set to bogus if not supported.
@return the display name
@stable ICU 2.6
```

<a id="sym-1824022"></a>

## CollatorFactory::getSupportedIDs

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/coll.h, строка 1264 · prototype

```
const UnicodeString * CollatorFactory::getSupportedIDs(int32_t & count,UErrorCode & status)
```

Явное объявление · строки 1264–1264

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1824023"></a>

## CompactDecimalFormat::createInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/compactdecimalformat.h, строка 73 · prototype

```
CompactDecimalFormat * U_EXPORT2 CompactDecimalFormat::createInstance(const Locale & inLocale,UNumberCompactStyle style,UErrorCode & status)
```

Комментарий исходника

```
Returns a compact decimal instance for specified locale.

**NOTE:** New users are strongly encouraged to use
`number::NumberFormatter` instead of NumberFormat.
@param inLocale the given locale.
@param style whether to use short or long style.
@param status error code returned  here.
@stable ICU 51
```

<a id="sym-1824024"></a>

## CompactDecimalFormat::CompactDecimalFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/compactdecimalformat.h, строка 82 · prototype

```
CompactDecimalFormat::CompactDecimalFormat(const CompactDecimalFormat & source)
```

Комментарий исходника

```
Copy constructor.

@param source    the DecimalFormat object to be copied from.
@stable ICU 51
```

<a id="sym-1824025"></a>

## CompactDecimalFormat::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/compactdecimalformat.h, строка 96 · prototype

```
CompactDecimalFormat & CompactDecimalFormat::operator =(const CompactDecimalFormat & rhs)
```

Комментарий исходника

```
Assignment operator.

@param rhs    the DecimalFormat object to be copied.
@stable ICU 51
```

<a id="sym-1824026"></a>

## CompactDecimalFormat::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/compactdecimalformat.h, строка 105 · prototype

```
Format * CompactDecimalFormat::clone() const
```

Комментарий исходника

```
Clone this Format object polymorphically. The caller owns the
result and should delete it when done.

@return    a polymorphic copy of this CompactDecimalFormat.
@stable ICU 51
```

<a id="sym-1824027"></a>

## CompactDecimalFormat::parse

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/compactdecimalformat.h, строка 118 · prototype

```
void CompactDecimalFormat::parse(const UnicodeString & text,Formattable & result,ParsePosition & parsePosition) const
```

Комментарий исходника

```
CompactDecimalFormat does not support parsing. This implementation
does nothing.
@param text           Unused.
@param result         Does not change.
@param parsePosition  Does not change.
@see Formattable
@stable ICU 51
```

<a id="sym-1824028"></a>

## CompactDecimalFormat::parse

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/compactdecimalformat.h, строка 130 · prototype

```
void CompactDecimalFormat::parse(const UnicodeString & text,Formattable & result,UErrorCode & status) const
```

Комментарий исходника

```
CompactDecimalFormat does not support parsing. This implementation
sets status to U_UNSUPPORTED_ERROR

@param text      Unused.
@param result    Does not change.
@param status    Always set to U_UNSUPPORTED_ERROR.
@stable ICU 51
```

<a id="sym-1824029"></a>

## CompactDecimalFormat::parseCurrency

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/compactdecimalformat.h, строка 153 · prototype

```
CurrencyAmount * CompactDecimalFormat::parseCurrency(const UnicodeString & text,ParsePosition & pos) const
```

Комментарий исходника

```
Parses text from the given string as a currency amount.  Unlike
the parse() method, this method will attempt to parse a generic
currency name, searching for a match of this object's locale's
currency display names, or for a 3-letter ISO currency code.
This method will fail if this format is not a currency format,
that is, if it does not contain the currency pattern symbol
(U+00A4) in its prefix or suffix. This implementation always returns
NULL.

@param text the string to parse
@param pos  input-output position; on input, the position within text
            to match; must have 0 <= pos.getIndex() < text.length();
            on output, the position after the last matched character.
            If the parse fails, the position in unchanged upon output.
@return     if parse succeeds, a pointer to a newly-created CurrencyAmount
            object (owned by the caller) containing information about
            the parsed currency; if parse fails, this is NULL.
@internal
```

<a id="sym-1824030"></a>

## CompactDecimalFormat::getStaticClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/compactdecimalformat.h, строка 167 · prototype

```
UClassID U_EXPORT2 CompactDecimalFormat::getStaticClassID()
```

Комментарий исходника

```
Return the class ID for this class.  This is useful only for
comparing to a return value from getDynamicClassID().  For example:
<pre>
.      Base* polymorphic_pointer = createPolymorphicObject();
.      if (polymorphic_pointer->getDynamicClassID() ==
.          Derived::getStaticClassID()) ...
</pre>
@return          The class ID for all objects of this class.
@stable ICU 51
```

<a id="sym-1824031"></a>

## CompactDecimalFormat::getDynamicClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/compactdecimalformat.h, строка 180 · prototype

```
UClassID CompactDecimalFormat::getDynamicClassID() const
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
@stable ICU 51
```

<a id="sym-1824032"></a>

## CompactDecimalFormat::CompactDecimalFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/compactdecimalformat.h, строка 183 · prototype

```
CompactDecimalFormat::CompactDecimalFormat(const Locale & inLocale,UNumberCompactStyle style,UErrorCode & status)
```

Вхождение вызова · строки 183–183

```
183 В теле другой функции вызывается CompactDecimalFormat(const Locale& inLocale, UNumberCompactStyle style, UErrorCode& status). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1824033"></a>

## CurrencyAmount::CurrencyAmount

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/curramt.h, строка 49 · prototype

```
CurrencyAmount::CurrencyAmount(const Formattable & amount,ConstChar16Ptr isoCode,UErrorCode & ec)
```

Комментарий исходника

```
Construct an object with the given numeric amount and the given
ISO currency code.
@param amount a numeric object; amount.isNumeric() must be TRUE
@param isoCode the 3-letter ISO 4217 currency code; must not be
NULL and must have length 3
@param ec input-output error code. If the amount or the isoCode
is invalid, then this will be set to a failing value.
@stable ICU 3.0
```

<a id="sym-1824034"></a>

## CurrencyAmount::CurrencyAmount

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/curramt.h, строка 62 · prototype

```
CurrencyAmount::CurrencyAmount(double amount,ConstChar16Ptr isoCode,UErrorCode & ec)
```

Комментарий исходника

```
Construct an object with the given numeric amount and the given
ISO currency code.
@param amount the amount of the given currency
@param isoCode the 3-letter ISO 4217 currency code; must not be
NULL and must have length 3
@param ec input-output error code. If the isoCode is invalid,
then this will be set to a failing value.
@stable ICU 3.0
```

<a id="sym-1824035"></a>

## CurrencyAmount::CurrencyAmount

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/curramt.h, строка 69 · prototype

```
CurrencyAmount::CurrencyAmount(const CurrencyAmount & other)
```

Комментарий исходника

```
Copy constructor
@stable ICU 3.0
```

<a id="sym-1824036"></a>

## CurrencyAmount::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/curramt.h, строка 75 · prototype

```
CurrencyAmount & CurrencyAmount::operator =(const CurrencyAmount & other)
```

Комментарий исходника

```
Assignment operator
@stable ICU 3.0
```

<a id="sym-1824037"></a>

## CurrencyAmount::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/curramt.h, строка 82 · prototype

```
UObject * CurrencyAmount::clone() const
```

Комментарий исходника

```
Return a polymorphic clone of this object.  The result will
have the same class as returned by getDynamicClassID().
@stable ICU 3.0
```

<a id="sym-1824038"></a>

## CurrencyAmount::~CurrencyAmount

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/curramt.h, строка 88 · prototype

```
CurrencyAmount::~CurrencyAmount()
```

Комментарий исходника

```
Destructor
@stable ICU 3.0
```

<a id="sym-1824039"></a>

## CurrencyAmount::getDynamicClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/curramt.h, строка 98 · prototype

```
UClassID CurrencyAmount::getDynamicClassID() const
```

Комментарий исходника

```
Returns a unique class ID for this object POLYMORPHICALLY.
This method implements a simple form of RTTI used by ICU.
@return The class ID for this object. All objects of a given
class have the same class ID.  Objects of other classes have
different class IDs.
@stable ICU 3.0
```

<a id="sym-1824040"></a>

## CurrencyAmount::getStaticClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/curramt.h, строка 106 · prototype

```
UClassID U_EXPORT2 CurrencyAmount::getStaticClassID()
```

Комментарий исходника

```
Returns the class ID for this class. This is used to compare to
the return value of getDynamicClassID().
@return The class ID for all objects of this class.
@stable ICU 3.0
```

<a id="sym-1824041"></a>

## CurrencyAmount::getCurrency

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/curramt.h, строка 112 · prototype

```
const CurrencyUnit & CurrencyAmount::getCurrency() const
```

[Разбор связанной реализации](symbols-1825.md#sym-1824043)

Комментарий исходника

```
Return the currency unit object of this object.
@stable ICU 3.0
```

<a id="sym-1824042"></a>

## CurrencyAmount::getISOCurrency

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/curramt.h, строка 118 · prototype

```
const char16_t * CurrencyAmount::getISOCurrency() const
```

[Разбор связанной реализации](symbols-1825.md#sym-1824044)

Комментарий исходника

```
Return the ISO currency code of this object.
@stable ICU 3.0
```

<a id="sym-1824043"></a>

## CurrencyAmount::getCurrency

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/curramt.h, строка 121 · function

```
const CurrencyUnit & CurrencyAmount::getCurrency() const
```

Границы Ctags · строки 121–123

```
122 Возвращает (const CurrencyUnit&) getUnit()
```

<a id="sym-1824044"></a>

## CurrencyAmount::getISOCurrency

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/curramt.h, строка 125 · function

```
const char16_t * CurrencyAmount::getISOCurrency() const
```

AST · строки 125–127

```
126 Возвращает getCurrency().getISOCurrency()
```

<a id="sym-1824045"></a>

## CurrencyPluralInfo::CurrencyPluralInfo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/currpinf.h, строка 54 · prototype

```
CurrencyPluralInfo::CurrencyPluralInfo(UErrorCode & status)
```

Комментарий исходника

```
Create a CurrencyPluralInfo object for the default locale.
@param status output param set to success/failure code on exit
@stable ICU 4.2
```

<a id="sym-1824046"></a>

## CurrencyPluralInfo::CurrencyPluralInfo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/currpinf.h, строка 62 · prototype

```
CurrencyPluralInfo::CurrencyPluralInfo(const Locale & locale,UErrorCode & status)
```

Комментарий исходника

```
Create a CurrencyPluralInfo object for the given locale.
@param locale the locale
@param status output param set to success/failure code on exit
@stable ICU 4.2
```

<a id="sym-1824047"></a>

## CurrencyPluralInfo::CurrencyPluralInfo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/currpinf.h, строка 69 · prototype

```
CurrencyPluralInfo::CurrencyPluralInfo(const CurrencyPluralInfo & info)
```

Комментарий исходника

```
Copy constructor

@stable ICU 4.2
```

<a id="sym-1824048"></a>

## CurrencyPluralInfo::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/currpinf.h, строка 77 · prototype

```
CurrencyPluralInfo & CurrencyPluralInfo::operator =(const CurrencyPluralInfo & info)
```

Комментарий исходника

```
Assignment operator

@stable ICU 4.2
```

<a id="sym-1824049"></a>

## CurrencyPluralInfo::~CurrencyPluralInfo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/currpinf.h, строка 85 · prototype

```
CurrencyPluralInfo::~CurrencyPluralInfo()
```

Комментарий исходника

```
Destructor

@stable ICU 4.2
```

<a id="sym-1824050"></a>

## CurrencyPluralInfo::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/currpinf.h, строка 93 · prototype

```
UBool CurrencyPluralInfo::operator ==(const CurrencyPluralInfo & info) const
```

Комментарий исходника

```
Equal operator.

@stable ICU 4.2
```

<a id="sym-1824051"></a>

## CurrencyPluralInfo::operator !=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/currpinf.h, строка 101 · prototype

```
UBool CurrencyPluralInfo::operator !=(const CurrencyPluralInfo & info) const
```

[Разбор связанной реализации](symbols-1825.md#sym-1824066)

Комментарий исходника

```
Not equal operator

@stable ICU 4.2
```

<a id="sym-1824052"></a>

## CurrencyPluralInfo::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/currpinf.h, строка 109 · prototype

```
CurrencyPluralInfo * CurrencyPluralInfo::clone() const
```

Комментарий исходника

```
Clone

@stable ICU 4.2
```

<a id="sym-1824053"></a>

## CurrencyPluralInfo::getPluralRules

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/currpinf.h, строка 118 · prototype

```
const PluralRules * CurrencyPluralInfo::getPluralRules() const
```

Комментарий исходника

```
Gets plural rules of this locale, used for currency plural format

@return plural rule
@stable ICU 4.2
```

<a id="sym-1824054"></a>

## CurrencyPluralInfo::getCurrencyPluralPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/currpinf.h, строка 129 · prototype

```
UnicodeString & CurrencyPluralInfo::getCurrencyPluralPattern(const UnicodeString & pluralCount,UnicodeString & result) const
```

Комментарий исходника

```
Given a plural count, gets currency plural pattern of this locale, 
used for currency plural format

@param  pluralCount currency plural count
@param  result      output param to receive the pattern
@return a currency plural pattern based on plural count
@stable ICU 4.2
```

<a id="sym-1824055"></a>

## CurrencyPluralInfo::getLocale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/currpinf.h, строка 138 · prototype

```
const Locale & CurrencyPluralInfo::getLocale() const
```

Комментарий исходника

```
Get locale 

@return locale
@stable ICU 4.2
```

<a id="sym-1824056"></a>

## CurrencyPluralInfo::setPluralRules

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/currpinf.h, строка 151 · prototype

```
void CurrencyPluralInfo::setPluralRules(const UnicodeString & ruleDescription,UErrorCode & status)
```

Комментарий исходника

```
Set plural rules.
The plural rule is set when CurrencyPluralInfo
instance is created.
You can call this method to reset plural rules only if you want
to modify the default plural rule of the locale.

@param ruleDescription new plural rule description
@param status output param set to success/failure code on exit
@stable ICU 4.2
```

<a id="sym-1824057"></a>

## CurrencyPluralInfo::setCurrencyPluralPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/currpinf.h, строка 167 · prototype

```
void CurrencyPluralInfo::setCurrencyPluralPattern(const UnicodeString & pluralCount,const UnicodeString & pattern,UErrorCode & status)
```

Комментарий исходника

```
Set currency plural pattern.
The currency plural pattern is set when CurrencyPluralInfo
instance is created.
You can call this method to reset currency plural pattern only if 
you want to modify the default currency plural pattern of the locale.

@param pluralCount the plural count for which the currency pattern will 
                   be overridden.
@param pattern     the new currency plural pattern
@param status      output param set to success/failure code on exit
@stable ICU 4.2
```

<a id="sym-1824058"></a>

## CurrencyPluralInfo::setLocale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/currpinf.h, строка 178 · prototype

```
void CurrencyPluralInfo::setLocale(const Locale & loc,UErrorCode & status)
```

Комментарий исходника

```
Set locale

@param loc     the new locale to set
@param status  output param set to success/failure code on exit
@stable ICU 4.2
```

<a id="sym-1824059"></a>

## CurrencyPluralInfo::getDynamicClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/currpinf.h, строка 185 · prototype

```
UClassID CurrencyPluralInfo::getDynamicClassID() const
```

Комментарий исходника

```
ICU "poor man's RTTI", returns a UClassID for the actual class.

@stable ICU 4.2
```

<a id="sym-1824060"></a>

## CurrencyPluralInfo::getStaticClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/currpinf.h, строка 192 · prototype

```
UClassID U_EXPORT2 CurrencyPluralInfo::getStaticClassID()
```

Комментарий исходника

```
ICU "poor man's RTTI", returns a UClassID for this class.

@stable ICU 4.2
```

<a id="sym-1824061"></a>

## CurrencyPluralInfo::initialize

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/currpinf.h, строка 198 · prototype

```
void CurrencyPluralInfo::initialize(const Locale & loc,UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824062"></a>

## CurrencyPluralInfo::setupCurrencyPluralPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/currpinf.h, строка 200 · prototype

```
void CurrencyPluralInfo::setupCurrencyPluralPattern(const Locale & loc,UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824063"></a>

## CurrencyPluralInfo::deleteHash

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/currpinf.h, строка 207 · prototype

```
void CurrencyPluralInfo::deleteHash(Hashtable * hTable)
```

Комментарий исходника

```
delete hash table

@param hTable  hash table to be deleted
```

<a id="sym-1824064"></a>

## CurrencyPluralInfo::initHash

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/currpinf.h, строка 216 · prototype

```
Hashtable * CurrencyPluralInfo::initHash(UErrorCode & status)
```

Комментарий исходника

```
initialize hash table

@param status   output param set to success/failure code on exit
@return         hash table initialized
```

<a id="sym-1824065"></a>

## CurrencyPluralInfo::copyHash

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/currpinf.h, строка 227 · prototype

```
void CurrencyPluralInfo::copyHash(const Hashtable * source,Hashtable * target,UErrorCode & status)
```

Комментарий исходника

```
copy hash table

@param source   the source to copy from
@param target   the target to copy to
@param status   error code
```

<a id="sym-1824066"></a>

## CurrencyPluralInfo::operator !=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/currpinf.h, строка 261 · function

```
UBool CurrencyPluralInfo::operator !=(const CurrencyPluralInfo & info) const
```

AST · строки 261–263

```
262 Возвращает !operator==(info)
```

<a id="sym-1824067"></a>

## CurrencyUnit::CurrencyUnit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/currunit.h, строка 43 · prototype

```
CurrencyUnit::CurrencyUnit()
```

Комментарий исходника

```
Default constructor.  Initializes currency code to "XXX" (no currency).
@stable ICU 60
```

<a id="sym-1824068"></a>

## CurrencyUnit::CurrencyUnit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/currunit.h, строка 55 · prototype

```
CurrencyUnit::CurrencyUnit(ConstChar16Ptr isoCode,UErrorCode & ec)
```

Комментарий исходника

```
Construct an object with the given ISO currency code.

@param isoCode the 3-letter ISO 4217 currency code; must have
length 3 and need not be NUL-terminated. If NULL, the currency
is initialized to the unknown currency XXX.
@param ec input-output error code. If the isoCode is invalid,
then this will be set to a failing value.
@stable ICU 3.0
```

<a id="sym-1824069"></a>

## CurrencyUnit::CurrencyUnit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/currunit.h, строка 67 · prototype

```
CurrencyUnit::CurrencyUnit(StringPiece isoCode,UErrorCode & ec)
```

Комментарий исходника

```
Construct an object with the given ISO currency code.

@param isoCode the 3-letter ISO 4217 currency code; must have
length 3. If invalid, the currency is initialized to XXX.
@param ec input-output error code. If the isoCode is invalid,
then this will be set to a failing value.
@draft ICU 64
```

<a id="sym-1824070"></a>

## CurrencyUnit::CurrencyUnit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/currunit.h, строка 74 · prototype

```
CurrencyUnit::CurrencyUnit(const CurrencyUnit & other)
```

Комментарий исходника

```
Copy constructor
@stable ICU 3.0
```

<a id="sym-1824071"></a>

## CurrencyUnit::CurrencyUnit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/currunit.h, строка 84 · prototype

```
CurrencyUnit::CurrencyUnit(const MeasureUnit & measureUnit,UErrorCode & ec)
```

Комментарий исходника

```
Copy constructor from MeasureUnit. This constructor allows you to
restore a CurrencyUnit that was sliced to MeasureUnit.

@param measureUnit The MeasureUnit to copy from.
@param ec Set to a failing value if the MeasureUnit is not a currency.
@stable ICU 60
```

<a id="sym-1824072"></a>

## CurrencyUnit::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/currunit.h, строка 90 · prototype

```
CurrencyUnit & CurrencyUnit::operator =(const CurrencyUnit & other)
```

Комментарий исходника

```
Assignment operator
@stable ICU 3.0
```

<a id="sym-1824073"></a>

## CurrencyUnit::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/currunit.h, строка 97 · prototype

```
UObject * CurrencyUnit::clone() const
```

Комментарий исходника

```
Return a polymorphic clone of this object.  The result will
have the same class as returned by getDynamicClassID().
@stable ICU 3.0
```

<a id="sym-1824074"></a>

## CurrencyUnit::~CurrencyUnit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/currunit.h, строка 103 · prototype

```
CurrencyUnit::~CurrencyUnit()
```

Комментарий исходника

```
Destructor
@stable ICU 3.0
```

<a id="sym-1824075"></a>

## CurrencyUnit::getDynamicClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/currunit.h, строка 113 · prototype

```
UClassID CurrencyUnit::getDynamicClassID() const
```

Комментарий исходника

```
Returns a unique class ID for this object POLYMORPHICALLY.
This method implements a simple form of RTTI used by ICU.
@return The class ID for this object. All objects of a given
class have the same class ID.  Objects of other classes have
different class IDs.
@stable ICU 3.0
```

<a id="sym-1824076"></a>

## CurrencyUnit::getStaticClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/currunit.h, строка 121 · prototype

```
UClassID U_EXPORT2 CurrencyUnit::getStaticClassID()
```

Комментарий исходника

```
Returns the class ID for this class. This is used to compare to
the return value of getDynamicClassID().
@return The class ID for all objects of this class.
@stable ICU 3.0
```

<a id="sym-1824077"></a>

## CurrencyUnit::getISOCurrency

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/currunit.h, строка 127 · prototype

```
const char16_t * CurrencyUnit::getISOCurrency() const
```

[Разбор связанной реализации](symbols-1825.md#sym-1824078)

Комментарий исходника

```
Return the ISO currency code of this object.
@stable ICU 3.0
```

<a id="sym-1824078"></a>

## CurrencyUnit::getISOCurrency

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/currunit.h, строка 136 · function

```
const char16_t * CurrencyUnit::getISOCurrency() const
```

AST · строки 136–138

```
137 Возвращает isoCode
```

<a id="sym-1824079"></a>

## DateFormat::~DateFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/datefmt.h, строка 222 · prototype

```
DateFormat::~DateFormat()
```

Комментарий исходника

```
Destructor.
@stable ICU 2.0
```

<a id="sym-1824080"></a>

## DateFormat::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/datefmt.h, строка 228 · prototype

```
UBool DateFormat::operator ==(const Format &) const
```

Комментарий исходника

```
Equality operator.  Returns true if the two formats have the same behavior.
@stable ICU 2.0
```

<a id="sym-1824081"></a>

## DateFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/datefmt.h, строка 247 · prototype

```
UnicodeString & DateFormat::format(const Formattable & obj,UnicodeString & appendTo,FieldPosition & pos,UErrorCode & status) const
```

Комментарий исходника

```
Format an object to produce a string. This method handles Formattable
objects with a UDate type. If a the Formattable object type is not a Date,
then it returns a failing UErrorCode.

@param obj       The object to format. Must be a Date.
@param appendTo  Output parameter to receive result.
                 Result is appended to existing contents.
@param pos       On input: an alignment field, if desired.
                 On output: the offsets of the alignment field.
@param status    Output param filled with success/failure status.
@return          Reference to 'appendTo' parameter.
@stable ICU 2.0
```

<a id="sym-1824082"></a>

## DateFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/datefmt.h, строка 267 · prototype

```
UnicodeString & DateFormat::format(const Formattable & obj,UnicodeString & appendTo,FieldPositionIterator * posIter,UErrorCode & status) const
```

Комментарий исходника

```
Format an object to produce a string. This method handles Formattable
objects with a UDate type. If a the Formattable object type is not a Date,
then it returns a failing UErrorCode.

@param obj       The object to format. Must be a Date.
@param appendTo  Output parameter to receive result.
                 Result is appended to existing contents.
@param posIter   On return, can be used to iterate over positions
                 of fields generated by this format call.  Field values
                 are defined in UDateFormatField.  Can be NULL.
@param status    Output param filled with success/failure status.
@return          Reference to 'appendTo' parameter.
@stable ICU 4.4
```

<a id="sym-1824083"></a>

## DateFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/datefmt.h, строка 304 · prototype

```
UnicodeString & DateFormat::format(Calendar & cal,UnicodeString & appendTo,FieldPosition & fieldPosition) const
```

Явное объявление · строки 304–304

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1824084"></a>

## DateFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/datefmt.h, строка 326 · prototype

```
UnicodeString & DateFormat::format(Calendar & cal,UnicodeString & appendTo,FieldPositionIterator * posIter,UErrorCode & status) const
```

Комментарий исходника

```
Formats a date into a date/time string. Subclasses should implement this method.

@param cal       Calendar set to the date and time to be formatted
                 into a date/time string.  When the calendar type is
                 different from the internal calendar held by this
                 DateFormat instance, the date and the time zone will
                 be inherited from the input calendar, but other calendar
                 field values will be calculated by the internal calendar.
@param appendTo  Output parameter to receive result.
                 Result is appended to existing contents.
@param posIter   On return, can be used to iterate over positions
                 of fields generated by this format call.  Field values
                 are defined in UDateFormatField.  Can be NULL.
@param status    error status.
@return          Reference to 'appendTo' parameter.
@stable ICU 4.4
```

<a id="sym-1824085"></a>

## DateFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/datefmt.h, строка 357 · prototype

```
UnicodeString & DateFormat::format(UDate date,UnicodeString & appendTo,FieldPosition & fieldPosition) const
```

Комментарий исходника

```
Formats a UDate into a date/time string.
<P>
On input, the FieldPosition parameter may have its "field" member filled with
an enum value specifying a field.  On output, the FieldPosition will be filled
in with the text offsets for that field.
<P> For example, given a time text
"1996.07.10 AD at 15:08:56 PDT", if the given fieldPosition.field is
UDAT_YEAR_FIELD, the offsets fieldPosition.beginIndex and
statfieldPositionus.getEndIndex will be set to 0 and 4, respectively.
<P> Notice
that if the same time field appears more than once in a pattern, the status will
be set for the first occurence of that time field. For instance,
formatting a UDate to the time string "1 PM PDT (Pacific Daylight Time)"
using the pattern "h a z (zzzz)" and the alignment field
DateFormat::TIMEZONE_FIELD, the offsets fieldPosition.beginIndex and
fieldPosition.getEndIndex will be set to 5 and 8, respectively, for the first
occurence of the timezone pattern character 'z'.

@param date          UDate to be formatted into a date/time string.
@param appendTo      Output parameter to receive result.
                     Result is appended to existing contents.
@param fieldPosition On input: an alignment field, if desired (see examples above)
                     On output: the offsets of the alignment field (see examples above)
@return              Reference to 'appendTo' parameter.
@stable ICU 2.0
```

<a id="sym-1824086"></a>

## DateFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/datefmt.h, строка 374 · prototype

```
UnicodeString & DateFormat::format(UDate date,UnicodeString & appendTo,FieldPositionIterator * posIter,UErrorCode & status) const
```

Комментарий исходника

```
Formats a UDate into a date/time string.

@param date      UDate to be formatted into a date/time string.
@param appendTo  Output parameter to receive result.
                 Result is appended to existing contents.
@param posIter   On return, can be used to iterate over positions
                 of fields generated by this format call.  Field values
                 are defined in UDateFormatField.  Can be NULL.
@param status    error status.
@return          Reference to 'appendTo' parameter.
@stable ICU 4.4
```

<a id="sym-1824087"></a>

## DateFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/datefmt.h, строка 389 · prototype

```
UnicodeString & DateFormat::format(UDate date,UnicodeString & appendTo) const
```

Комментарий исходника

```
Formats a UDate into a date/time string. If there is a problem, you won't
know, using this method. Use the overloaded format() method which takes a
FieldPosition& to detect formatting problems.

@param date      The UDate value to be formatted into a string.
@param appendTo  Output parameter to receive result.
                 Result is appended to existing contents.
@return          Reference to 'appendTo' parameter.
@stable ICU 2.0
```

<a id="sym-1824088"></a>

## DateFormat::parse

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/datefmt.h, строка 425 · prototype

```
UDate DateFormat::parse(const UnicodeString & text,UErrorCode & status) const
```

Комментарий исходника

```
Parse a date/time string. For example, a time text "07/10/96 4:5 PM, PDT"
will be parsed into a UDate that is equivalent to Date(837039928046).
Parsing begins at the beginning of the string and proceeds as far as
possible.  Assuming no parse errors were encountered, this function
doesn't return any information about how much of the string was consumed
by the parsing.  If you need that information, use the version of
parse() that takes a ParsePosition.
<P>
By default, parsing is lenient: If the input is not in the form used by
this object's format method but can still be parsed as a date, then the
parse succeeds. Clients may insist on strict adherence to the format by
calling setLenient(false).
@see DateFormat::setLenient(boolean)
<P>
Note that the normal date formats associated with some calendars - such
as the Chinese lunar calendar - do not specify enough fields to enable
dates to be parsed unambiguously. In the case of the Chinese lunar
calendar, while the year within the current 60-year cycle is specified,
the number of such cycles since the start date of the calendar (in the
ERA field of the Calendar object) is not normally part of the format,
and parsing may assume the wrong era. For cases such as this it is
recommended that clients parse using the method
parse(const UnicodeString&, Calendar& cal, ParsePosition&)
with the Calendar passed in set to the current date, or to a date
within the era/cycle that should be assumed if absent in the format.

@param text      The date/time string to be parsed into a UDate value.
@param status    Output param to be set to success/failure code. If
                 'text' cannot be parsed, it will be set to a failure
                 code.
@return          The parsed UDate value, if successful.
@stable ICU 2.0
```

<a id="sym-1824089"></a>

## DateFormat::parse

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/datefmt.h, строка 454 · prototype

```
void DateFormat::parse(const UnicodeString & text,Calendar & cal,ParsePosition & pos) const
```

Явное объявление · строки 454–454

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1824090"></a>

## DateFormat::parse

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/datefmt.h, строка 488 · prototype

```
UDate DateFormat::parse(const UnicodeString & text,ParsePosition & pos) const
```

Комментарий исходника

```
Parse a date/time string beginning at the given parse position. For
example, a time text "07/10/96 4:5 PM, PDT" will be parsed into a Date
that is equivalent to Date(837039928046).
<P>
By default, parsing is lenient: If the input is not in the form used by
this object's format method but can still be parsed as a date, then the
parse succeeds. Clients may insist on strict adherence to the format by
calling setLenient(false).
@see DateFormat::setLenient(boolean)
<P>
Note that the normal date formats associated with some calendars - such
as the Chinese lunar calendar - do not specify enough fields to enable
dates to be parsed unambiguously. In the case of the Chinese lunar
calendar, while the year within the current 60-year cycle is specified,
the number of such cycles since the start date of the calendar (in the
ERA field of the Calendar object) is not normally part of the format,
and parsing may assume the wrong era. For cases such as this it is
recommended that clients parse using the method
parse(const UnicodeString&, Calendar& cal, ParsePosition&)
with the Calendar passed in set to the current date, or to a date
within the era/cycle that should be assumed if absent in the format.

@param text  The date/time string to be parsed into a UDate value.
@param pos   On input, the position at which to start parsing; on
             output, the position at which parsing terminated, or the
             start position if the parse failed.
@return      A valid UDate if the input could be parsed.
@stable ICU 2.0
```

<a id="sym-1824091"></a>

## DateFormat::parseObject

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/datefmt.h, строка 514 · prototype

```
void DateFormat::parseObject(const UnicodeString & source,Formattable & result,ParsePosition & parse_pos) const
```

Комментарий исходника

```
Parse a string to produce an object. This methods handles parsing of
date/time strings into Formattable objects with UDate types.
<P>
Before calling, set parse_pos.index to the offset you want to start
parsing at in the source. After calling, parse_pos.index is the end of
the text you parsed. If error occurs, index is unchanged.
<P>
When parsing, leading whitespace is discarded (with a successful parse),
while trailing whitespace is left as is.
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
@stable ICU 2.0
```

<a id="sym-1824092"></a>

## DateFormat::createInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/datefmt.h, строка 525 · prototype

```
DateFormat * U_EXPORT2 DateFormat::createInstance(void)
```

Комментарий исходника

```
Create a default date/time formatter that uses the SHORT style for both
the date and the time.

@return A date/time formatter which the caller owns.
@stable ICU 2.0
```

<a id="sym-1824093"></a>

## DateFormat::createTimeInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/datefmt.h, строка 538 · prototype

```
DateFormat * U_EXPORT2 DateFormat::createTimeInstance(EStyle style=kDefault,const Locale & aLocale=Locale::getDefault ())
```

Комментарий исходника

```
Creates a time formatter with the given formatting style for the given
locale.

@param style     The given formatting style. For example,
                 SHORT for "h:mm a" in the US locale. Relative
                 time styles are not currently supported.
@param aLocale   The given locale.
@return          A time formatter which the caller owns.
@stable ICU 2.0
```

<a id="sym-1824094"></a>

## DateFormat::createDateInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/datefmt.h, строка 556 · prototype

```
DateFormat * U_EXPORT2 DateFormat::createDateInstance(EStyle style=kDefault,const Locale & aLocale=Locale::getDefault ())
```

Комментарий исходника

```
Creates a date formatter with the given formatting style for the given
const locale.

@param style     The given formatting style. For example, SHORT for "M/d/yy" in the
                 US locale. As currently implemented, relative date formatting only
                 affects a limited range of calendar days before or after the
                 current date, based on the CLDR &lt;field type="day"&gt;/&lt;relative&gt; data:
                 For example, in English, "Yesterday", "Today", and "Tomorrow".
                 Outside of this range, dates are formatted using the corresponding
                 non-relative style.
@param aLocale   The given locale.
@return          A date formatter which the caller owns.
@stable ICU 2.0
```

<a id="sym-1824095"></a>

## DateFormat::createDateTimeInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/datefmt.h, строка 577 · prototype

```
DateFormat * U_EXPORT2 DateFormat::createDateTimeInstance(EStyle dateStyle=kDefault,EStyle timeStyle=kDefault,const Locale & aLocale=Locale::getDefault ())
```

Комментарий исходника

```
Creates a date/time formatter with the given formatting styles for the
given locale.

@param dateStyle The given formatting style for the date portion of the result.
                 For example, SHORT for "M/d/yy" in the US locale. As currently
                 implemented, relative date formatting only affects a limited range
                 of calendar days before or after the current date, based on the
                 CLDR &lt;field type="day"&gt;/&lt;relative&gt; data: For example, in English,
                 "Yesterday", "Today", and "Tomorrow". Outside of this range, dates
                 are formatted using the corresponding non-relative style.
@param timeStyle The given formatting style for the time portion of the result.
                 For example, SHORT for "h:mm a" in the US locale. Relative
                 time styles are not currently supported.
@param aLocale   The given locale.
@return          A date/time formatter which the caller owns.
@stable ICU 2.0
```

<a id="sym-1824096"></a>

## DateFormat::getBestPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/datefmt.h, строка 590 · prototype

```
UnicodeString DateFormat::getBestPattern(const Locale & locale,const UnicodeString & skeleton,UErrorCode & status)
```

Комментарий исходника

```
Returns the best pattern given a skeleton and locale.
@param locale the locale
@param skeleton the skeleton
@param status ICU error returned here
@return the best pattern.
@internal For ICU use only.
```

<a id="sym-1824097"></a>

## DateFormat::createInstanceForSkeleton

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/datefmt.h, строка 609 · prototype

```
DateFormat * U_EXPORT2 DateFormat::createInstanceForSkeleton(const UnicodeString & skeleton,UErrorCode & status)
```

Комментарий исходника

```
Creates a date/time formatter for the given skeleton and 
default locale.

@param skeleton The skeleton e.g "yMMMMd." Fields in the skeleton can
                be in any order, and this method uses the locale to
                map the skeleton to a pattern that includes locale
                specific separators with the fields in the appropriate
                order for that locale.
@param status   Any error returned here.
@return         A date/time formatter which the caller owns.
@stable ICU 55
```

<a id="sym-1824098"></a>

## DateFormat::createInstanceForSkeleton

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/datefmt.h, строка 626 · prototype

```
DateFormat * U_EXPORT2 DateFormat::createInstanceForSkeleton(const UnicodeString & skeleton,const Locale & locale,UErrorCode & status)
```

Комментарий исходника

```
Creates a date/time formatter for the given skeleton and locale.

@param skeleton The skeleton e.g "yMMMMd." Fields in the skeleton can
                be in any order, and this method uses the locale to
                map the skeleton to a pattern that includes locale
                specific separators with the fields in the appropriate
                order for that locale.
@param locale  The given locale.
@param status   Any error returned here.
@return         A date/time formatter which the caller owns.
@stable ICU 55
```

<a id="sym-1824099"></a>

## DateFormat::createInstanceForSkeleton

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/datefmt.h, строка 645 · prototype

```
DateFormat * U_EXPORT2 DateFormat::createInstanceForSkeleton(Calendar * calendarToAdopt,const UnicodeString & skeleton,const Locale & locale,UErrorCode & status)
```

Комментарий исходника

```
Creates a date/time formatter for the given skeleton and locale.

@param calendarToAdopt the calendar returned DateFormat is to use.
@param skeleton The skeleton e.g "yMMMMd." Fields in the skeleton can
                be in any order, and this method uses the locale to
                map the skeleton to a pattern that includes locale
                specific separators with the fields in the appropriate
                order for that locale.
@param locale  The given locale.
@param status   Any error returned here.
@return         A date/time formatter which the caller owns.
@stable ICU 55
```

<a id="sym-1824100"></a>

## DateFormat::getAvailableLocales

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/datefmt.h, строка 659 · prototype

```
const Locale * U_EXPORT2 DateFormat::getAvailableLocales(int32_t & count)
```

Комментарий исходника

```
Gets the set of locales for which DateFormats are installed.
@param count Filled in with the number of locales in the list that is returned.
@return the set of locales for which DateFormats are installed.  The caller
 does NOT own this list and must not delete it.
@stable ICU 2.0
```

<a id="sym-1824101"></a>

## DateFormat::isLenient

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/datefmt.h, строка 666 · prototype

```
UBool DateFormat::isLenient(void) const
```

Комментарий исходника

```
Returns whether both date/time parsing in the encapsulated Calendar object and DateFormat whitespace &
numeric processing is lenient.
@stable ICU 2.0
```

<a id="sym-1824102"></a>

## DateFormat::setLenient

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/datefmt.h, строка 688 · prototype

```
void DateFormat::setLenient(UBool lenient)
```

Комментарий исходника

```
Specifies whether date/time parsing is to be lenient.  With
lenient parsing, the parser may use heuristics to interpret inputs that
do not precisely match this object's format.  Without lenient parsing,
inputs must match this object's format more closely.

Note: ICU 53 introduced finer grained control of leniency (and added 
new control points) making the preferred method a combination of 
setCalendarLenient() & setBooleanAttribute() calls. 
This method supports prior functionality but may not support all 
future leniency control & behavior of DateFormat. For control of pre 53 leniency,  
Calendar and DateFormat whitespace & numeric tolerance, this method is safe to 
use. However, mixing leniency control via this method and modification of the 
newer attributes via setBooleanAttribute() may produce undesirable 
results.

@param lenient  True specifies date/time interpretation to be lenient.
@see Calendar::setLenient
@stable ICU 2.0
```

<a id="sym-1824103"></a>

## DateFormat::isCalendarLenient

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/datefmt.h, строка 695 · prototype

```
UBool DateFormat::isCalendarLenient(void) const
```

Комментарий исходника

```
Returns whether date/time parsing in the encapsulated Calendar object processing is lenient.
@stable ICU 53
```

<a id="sym-1824104"></a>

## DateFormat::setCalendarLenient

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/datefmt.h, строка 707 · prototype

```
void DateFormat::setCalendarLenient(UBool lenient)
```

Комментарий исходника

```
Specifies whether encapsulated Calendar date/time parsing is to be lenient.  With
lenient parsing, the parser may use heuristics to interpret inputs that
do not precisely match this object's format.  Without lenient parsing,
inputs must match this object's format more closely.
@param lenient when true, parsing is lenient
@see com.ibm.icu.util.Calendar#setLenient
@stable ICU 53
```

<a id="sym-1824105"></a>

## DateFormat::getCalendar

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/datefmt.h, строка 718 · prototype

```
const Calendar * DateFormat::getCalendar(void) const
```

Комментарий исходника

```
Gets the calendar associated with this date/time formatter.
The calendar is owned by the formatter and must not be modified.
Also, the calendar does not reflect the results of a parse operation.
To parse to a calendar, use {@link #parse(const UnicodeString&, Calendar& cal, ParsePosition&) const parse(const UnicodeString&, Calendar& cal, ParsePosition&)}
@return the calendar associated with this date/time formatter.
@stable ICU 2.0
```

<a id="sym-1824106"></a>

## DateFormat::adoptCalendar

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/datefmt.h, строка 729 · prototype

```
void DateFormat::adoptCalendar(Calendar * calendarToAdopt)
```

Комментарий исходника

```
Set the calendar to be used by this date format. Initially, the default
calendar for the specified or default locale is used.  The caller should
not delete the Calendar object after it is adopted by this call.
Adopting a new calendar will change to the default symbols.

@param calendarToAdopt    Calendar object to be adopted.
@stable ICU 2.0
```

<a id="sym-1824107"></a>

## DateFormat::setCalendar

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/datefmt.h, строка 738 · prototype

```
void DateFormat::setCalendar(const Calendar & newCalendar)
```

Комментарий исходника

```
Set the calendar to be used by this date format. Initially, the default
calendar for the specified or default locale is used.

@param newCalendar Calendar object to be set.
@stable ICU 2.0
```

<a id="sym-1824108"></a>

## DateFormat::getNumberFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/datefmt.h, строка 747 · prototype

```
const NumberFormat * DateFormat::getNumberFormat(void) const
```

Комментарий исходника

```
Gets the number formatter which this date/time formatter uses to format
and parse the numeric portions of the pattern.
@return the number formatter which this date/time formatter uses.
@stable ICU 2.0
```

<a id="sym-1824109"></a>

## DateFormat::adoptNumberFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/datefmt.h, строка 755 · prototype

```
void DateFormat::adoptNumberFormat(NumberFormat * formatToAdopt)
```

Комментарий исходника

```
Allows you to set the number formatter.  The caller should
not delete the NumberFormat object after it is adopted by this call.
@param formatToAdopt     NumberFormat object to be adopted.
@stable ICU 2.0
```

<a id="sym-1824110"></a>

## DateFormat::setNumberFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/datefmt.h, строка 762 · prototype

```
void DateFormat::setNumberFormat(const NumberFormat & newNumberFormat)
```

Комментарий исходника

```
Allows you to set the number formatter.
@param newNumberFormat  NumberFormat object to be set.
@stable ICU 2.0
```

<a id="sym-1824111"></a>

## DateFormat::getTimeZone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/datefmt.h, строка 769 · prototype

```
const TimeZone & DateFormat::getTimeZone(void) const
```

Комментарий исходника

```
Returns a reference to the TimeZone used by this DateFormat's calendar.
@return the time zone associated with the calendar of DateFormat.
@stable ICU 2.0
```

<a id="sym-1824112"></a>

## DateFormat::adoptTimeZone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/datefmt.h, строка 777 · prototype

```
void DateFormat::adoptTimeZone(TimeZone * zoneToAdopt)
```

Комментарий исходника

```
Sets the time zone for the calendar of this DateFormat object. The caller
no longer owns the TimeZone object and should not delete it after this call.
@param zoneToAdopt the TimeZone to be adopted.
@stable ICU 2.0
```

<a id="sym-1824113"></a>

## DateFormat::setTimeZone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/datefmt.h, строка 784 · prototype

```
void DateFormat::setTimeZone(const TimeZone & zone)
```

Комментарий исходника

```
Sets the time zone for the calendar of this DateFormat object.
@param zone the new time zone.
@stable ICU 2.0
```

<a id="sym-1824114"></a>

## DateFormat::setContext

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/datefmt.h, строка 795 · prototype

```
void DateFormat::setContext(UDisplayContext value,UErrorCode & status)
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

<a id="sym-1824115"></a>

## DateFormat::getContext

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/datefmt.h, строка 807 · prototype

```
UDisplayContext DateFormat::getContext(UDisplayContextType type,UErrorCode & status) const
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

<a id="sym-1824116"></a>

## DateFormat::setBooleanAttribute

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/datefmt.h, строка 820 · prototype

```
DateFormat & U_EXPORT2 DateFormat::setBooleanAttribute(UDateFormatBooleanAttribute attr,UBool newvalue,UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824117"></a>

## DateFormat::getBooleanAttribute

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/datefmt.h, строка 833 · prototype

```
UBool U_EXPORT2 DateFormat::getBooleanAttribute(UDateFormatBooleanAttribute attr,UErrorCode & status) const
```

Комментарий исходника

```
Returns a boolean from this DateFormat
May return U_UNSUPPORTED_ERROR if this instance does not support
the specified attribute.
@param attr the attribute to set
@param status the error type
@return the attribute value. Undefined if there is an error.
@stable ICU 53
```

<a id="sym-1824118"></a>

## DateFormat::DateFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/datefmt.h, строка 842 · prototype

```
DateFormat::DateFormat()
```

Комментарий исходника

```
Default constructor.  Creates a DateFormat with no Calendar or NumberFormat
associated with it.  This constructor depends on the subclasses to fill in
the calendar and numberFormat fields.
@stable ICU 2.0
```

<a id="sym-1824119"></a>

## DateFormat::DateFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/datefmt.h, строка 848 · prototype

```
DateFormat::DateFormat(const DateFormat &)
```

Комментарий исходника

```
Copy constructor.
@stable ICU 2.0
```

<a id="sym-1824120"></a>

## DateFormat::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/datefmt.h, строка 854 · prototype

```
DateFormat & DateFormat::operator =(const DateFormat &)
```

Комментарий исходника

```
Default assignment operator.
@stable ICU 2.0
```

<a id="sym-1824121"></a>

## DateFormat::create

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/datefmt.h, строка 883 · prototype

```
DateFormat * U_EXPORT2 DateFormat::create(EStyle timeStyle,EStyle dateStyle,const Locale & inLocale)
```

Комментарий исходника

```
Gets the date/time formatter with the given formatting styles for the
given locale.
@param dateStyle the given date formatting style.
@param timeStyle the given time formatting style.
@param inLocale the given locale.
@return a date/time formatter, or 0 on failure.
```

<a id="sym-1824122"></a>

## DecimalFormatSymbols::DecimalFormatSymbols

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dcfmtsym.h, строка 182 · prototype

```
DecimalFormatSymbols::DecimalFormatSymbols(const Locale & locale,UErrorCode & status)
```

Комментарий исходника

```
Create a DecimalFormatSymbols object for the given locale.

@param locale    The locale to get symbols for.
@param status    Input/output parameter, set to success or
                 failure code upon return.
@stable ICU 2.0
```

<a id="sym-1824123"></a>

## DecimalFormatSymbols::DecimalFormatSymbols

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dcfmtsym.h, строка 200 · prototype

```
DecimalFormatSymbols::DecimalFormatSymbols(const Locale & locale,const NumberingSystem & ns,UErrorCode & status)
```

Комментарий исходника

```
Creates a DecimalFormatSymbols instance for the given locale with digits and symbols
corresponding to the given NumberingSystem.

This constructor behaves equivalently to the normal constructor called with a locale having a
"numbers=xxxx" keyword specifying the numbering system by name.

In this constructor, the NumberingSystem argument will be used even if the locale has its own
"numbers=xxxx" keyword.

@param locale    The locale to get symbols for.
@param ns        The numbering system.
@param status    Input/output parameter, set to success or
                 failure code upon return.
@stable ICU 60
```

<a id="sym-1824124"></a>

## DecimalFormatSymbols::DecimalFormatSymbols

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dcfmtsym.h, строка 212 · prototype

```
DecimalFormatSymbols::DecimalFormatSymbols(UErrorCode & status)
```

Комментарий исходника

```
Create a DecimalFormatSymbols object for the default locale.
This constructor will not fail.  If the resource file data is
not available, it will use hard-coded last-resort data and
set status to U_USING_FALLBACK_ERROR.

@param status    Input/output parameter, set to success or
                 failure code upon return.
@stable ICU 2.0
```

<a id="sym-1824125"></a>

## DecimalFormatSymbols::createWithLastResortData

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dcfmtsym.h, строка 229 · prototype

```
DecimalFormatSymbols * DecimalFormatSymbols::createWithLastResortData(UErrorCode & status)
```

Комментарий исходника

```
Creates a DecimalFormatSymbols object with last-resort data.
Intended for callers who cache the symbols data and
set all symbols on the resulting object.

The last-resort symbols are similar to those for the root data,
except that the grouping separators are empty,
the NaN symbol is U+FFFD rather than "NaN",
and the CurrencySpacing patterns are empty.

@param status    Input/output parameter, set to success or
                 failure code upon return.
@return last-resort symbols
@stable ICU 52
```

<a id="sym-1824126"></a>

## DecimalFormatSymbols::DecimalFormatSymbols

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dcfmtsym.h, строка 235 · prototype

```
DecimalFormatSymbols::DecimalFormatSymbols(const DecimalFormatSymbols &)
```

Комментарий исходника

```
Copy constructor.
@stable ICU 2.0
```

<a id="sym-1824127"></a>

## DecimalFormatSymbols::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dcfmtsym.h, строка 241 · prototype

```
DecimalFormatSymbols & DecimalFormatSymbols::operator =(const DecimalFormatSymbols &)
```

Комментарий исходника

```
Assignment operator.
@stable ICU 2.0
```

<a id="sym-1824128"></a>

## DecimalFormatSymbols::~DecimalFormatSymbols

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dcfmtsym.h, строка 247 · prototype

```
DecimalFormatSymbols::~DecimalFormatSymbols()
```

Комментарий исходника

```
Destructor.
@stable ICU 2.0
```

<a id="sym-1824129"></a>

## DecimalFormatSymbols::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dcfmtsym.h, строка 256 · prototype

```
UBool DecimalFormatSymbols::operator ==(const DecimalFormatSymbols & other) const
```

Комментарий исходника

```
Return true if another object is semantically equal to this one.

@param other    the object to be compared with.
@return         true if another object is semantically equal to this one.
@stable ICU 2.0
```

<a id="sym-1824130"></a>

## DecimalFormatSymbols::operator !=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dcfmtsym.h, строка 265 · function

```
UBool DecimalFormatSymbols::operator !=(const DecimalFormatSymbols & other) const
```

AST · строки 265–265

```
265 Возвращает !operator==(other)
```

<a id="sym-1824131"></a>

## DecimalFormatSymbols::getSymbol

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dcfmtsym.h, строка 276 · prototype

```
UnicodeString DecimalFormatSymbols::getSymbol(ENumberFormatSymbol symbol) const
```

[Разбор связанной реализации](symbols-1825.md#sym-1824149)

Комментарий исходника

```
Get one of the format symbols by its enum constant.
Each symbol is stored as a string so that graphemes
(characters with modifier letters) can be used.

@param symbol    Constant to indicate a number format symbol.
@return    the format symbols by the param 'symbol'
@stable ICU 2.0
```

<a id="sym-1824132"></a>

## DecimalFormatSymbols::setSymbol

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dcfmtsym.h, строка 290 · prototype

```
void DecimalFormatSymbols::setSymbol(ENumberFormatSymbol symbol,const UnicodeString & value,const UBool propogateDigits)
```

[Разбор связанной реализации](symbols-1825.md#sym-1824152)

Комментарий исходника

```
Set one of the format symbols by its enum constant.
Each symbol is stored as a string so that graphemes
(characters with modifier letters) can be used.

@param symbol    Constant to indicate a number format symbol.
@param value     value of the format symbol
@param propogateDigits If false, setting the zero digit will not automatically set 1-9.
    The default behavior is to automatically set 1-9 if zero is being set and the value
    it is being set to corresponds to a known Unicode zero digit.
@stable ICU 2.0
```

<a id="sym-1824133"></a>

## DecimalFormatSymbols::getLocale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dcfmtsym.h, строка 296 · prototype

```
Locale DecimalFormatSymbols::getLocale() const
```

[Разбор связанной реализации](symbols-1825.md#sym-1824153)

Комментарий исходника

```
Returns the locale for which this object was constructed.
@stable ICU 2.6
```

<a id="sym-1824134"></a>

## DecimalFormatSymbols::getLocale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dcfmtsym.h, строка 303 · prototype

```
Locale DecimalFormatSymbols::getLocale(ULocDataLocaleType type,UErrorCode & status) const
```

Комментарий исходника

```
Returns the locale for this object. Two flavors are available:
valid and actual locale.
@stable ICU 2.8
```

<a id="sym-1824135"></a>

## DecimalFormatSymbols::getPatternForCurrencySpacing

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dcfmtsym.h, строка 321 · prototype

```
const UnicodeString & DecimalFormatSymbols::getPatternForCurrencySpacing(UCurrencySpacing type,UBool beforeCurrency,UErrorCode & status) const
```

Комментарий исходника

```
Get pattern string for 'CurrencySpacing' that can be applied to
currency format.
This API gets the CurrencySpacing data from ResourceBundle. The pattern can
be empty if there is no data from current locale and its parent locales.

@param type :  UNUM_CURRENCY_MATCH, UNUM_CURRENCY_SURROUNDING_MATCH or UNUM_CURRENCY_INSERT.
@param beforeCurrency : true if the pattern is for before currency symbol.
                        false if the pattern is for after currency symbol.
@param status: Input/output parameter, set to success or
                 failure code upon return.
@return pattern string for currencyMatch, surroundingMatch or spaceInsert.
    Return empty string if there is no data for this locale and its parent
    locales.
@stable ICU 4.8
```

<a id="sym-1824136"></a>

## DecimalFormatSymbols::setPatternForCurrencySpacing

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dcfmtsym.h, строка 334 · prototype

```
void DecimalFormatSymbols::setPatternForCurrencySpacing(UCurrencySpacing type,UBool beforeCurrency,const UnicodeString & pattern)
```

Комментарий исходника

```
Set pattern string for 'CurrencySpacing' that can be applied to
currency format.

@param type : UNUM_CURRENCY_MATCH, UNUM_CURRENCY_SURROUNDING_MATCH or UNUM_CURRENCY_INSERT.
@param beforeCurrency : true if the pattern is for before currency symbol.
                        false if the pattern is for after currency symbol.
@param pattern : pattern string to override current setting.
@stable ICU 4.8
```

<a id="sym-1824137"></a>

## DecimalFormatSymbols::getDynamicClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dcfmtsym.h, строка 343 · prototype

```
UClassID DecimalFormatSymbols::getDynamicClassID() const
```

Комментарий исходника

```
ICU "poor man's RTTI", returns a UClassID for the actual class.

@stable ICU 2.2
```

<a id="sym-1824138"></a>

## DecimalFormatSymbols::getStaticClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dcfmtsym.h, строка 350 · prototype

```
UClassID U_EXPORT2 DecimalFormatSymbols::getStaticClassID()
```

Комментарий исходника

```
ICU "poor man's RTTI", returns a UClassID for this class.

@stable ICU 2.2
```

<a id="sym-1824139"></a>

## DecimalFormatSymbols::DecimalFormatSymbols

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dcfmtsym.h, строка 353 · prototype

```
DecimalFormatSymbols::DecimalFormatSymbols()
```

Вхождение вызова · строки 353–353

```
353 В теле другой функции вызывается DecimalFormatSymbols(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1824140"></a>

## DecimalFormatSymbols::initialize

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dcfmtsym.h, строка 367 · prototype

```
void DecimalFormatSymbols::initialize(const Locale & locale,UErrorCode & success,UBool useLastResortData=FALSE,const NumberingSystem * ns=nullptr)
```

Комментарий исходника

```
Initializes the symbols from the LocaleElements resource bundle.
Note: The organization of LocaleElements badly needs to be
cleaned up.

@param locale               The locale to get symbols for.
@param success              Input/output parameter, set to success or
                            failure code upon return.
@param useLastResortData    determine if use last resort data
@param ns                   The NumberingSystem to use; otherwise, fall
                            back to the locale.
```

<a id="sym-1824141"></a>

## DecimalFormatSymbols::initialize

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dcfmtsym.h, строка 373 · prototype

```
void DecimalFormatSymbols::initialize()
```

Комментарий исходника

```
Initialize the symbols with default values.
```

<a id="sym-1824142"></a>

## DecimalFormatSymbols::setCurrencyForSymbols

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dcfmtsym.h, строка 375 · prototype

```
void DecimalFormatSymbols::setCurrencyForSymbols()
```

Реализация для этой записи пока не установлена.

<a id="sym-1824143"></a>

## DecimalFormatSymbols::isCustomCurrencySymbol

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dcfmtsym.h, строка 383 · function

```
UBool DecimalFormatSymbols::isCustomCurrencySymbol() const
```

AST · строки 383–385

```
384 Возвращает fIsCustomCurrencySymbol
```

<a id="sym-1824144"></a>

## DecimalFormatSymbols::isCustomIntlCurrencySymbol

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dcfmtsym.h, строка 390 · function

```
UBool DecimalFormatSymbols::isCustomIntlCurrencySymbol() const
```

AST · строки 390–392

```
391 Возвращает fIsCustomIntlCurrencySymbol
```

<a id="sym-1824145"></a>

## DecimalFormatSymbols::getCodePointZero

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dcfmtsym.h, строка 397 · function

```
UChar32 DecimalFormatSymbols::getCodePointZero() const
```

AST · строки 397–399

```
398 Возвращает fCodePointZero
```

<a id="sym-1824146"></a>

## DecimalFormatSymbols::getConstSymbol

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dcfmtsym.h, строка 417 · prototype

```
const UnicodeString & DecimalFormatSymbols::getConstSymbol(ENumberFormatSymbol symbol) const
```

[Разбор связанной реализации](symbols-1825.md#sym-1824150)

Комментарий исходника

```
_Internal_ function - more efficient version of getSymbol,
returning a const reference to one of the symbol strings.
The returned reference becomes invalid when the symbol is changed
or when the DecimalFormatSymbols are destroyed.
Note: moved \#ifndef U_HIDE_INTERNAL_API after this, since this is needed for inline in DecimalFormat

This is not currently stable API, but if you think it should be stable,
post a comment on the following ticket and the ICU team will take a look:
http://bugs.icu-project.org/trac/ticket/13580

@param symbol Constant to indicate a number format symbol.
@return the format symbol by the param 'symbol'
@internal
```

<a id="sym-1824147"></a>

## DecimalFormatSymbols::getConstDigitSymbol

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dcfmtsym.h, строка 435 · prototype

```
const UnicodeString & DecimalFormatSymbols::getConstDigitSymbol(int32_t digit) const
```

[Разбор связанной реализации](symbols-1825.md#sym-1824151)

Комментарий исходника

```
Returns the const UnicodeString reference, like getConstSymbol,
corresponding to the digit with the given value.  This is equivalent
to accessing the symbol from getConstSymbol with the corresponding
key, such as kZeroDigitSymbol or kOneDigitSymbol.

This is not currently stable API, but if you think it should be stable,
post a comment on the following ticket and the ICU team will take a look:
http://bugs.icu-project.org/trac/ticket/13580

@param digit The digit, an integer between 0 and 9 inclusive.
             If outside the range 0 to 9, the zero digit is returned.
@return the format symbol for the given digit.
@internal This API is currently for ICU use only.
```

<a id="sym-1824148"></a>

## DecimalFormatSymbols::getCurrencyPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dcfmtsym.h, строка 441 · prototype

```
const char16_t * DecimalFormatSymbols::getCurrencyPattern(void) const
```

Комментарий исходника

```
Returns that pattern stored in currecy info. Internal API for use by NumberFormat API.
@internal
```

<a id="sym-1824149"></a>

## DecimalFormatSymbols::getSymbol

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dcfmtsym.h, строка 499 · function

```
UnicodeString DecimalFormatSymbols::getSymbol(ENumberFormatSymbol symbol) const
```

AST · строки 499–507

```
500 Объявляет — const UnicodeString *strPtr;
501 Если (symbol < kFormatSymbolCount)
502   Записывает в strPtr значение &fSymbols[symbol]
503 Иначе
504   Записывает в strPtr значение &fNoSymbol
506 Возвращает *strPtr
```

<a id="sym-1824150"></a>

## DecimalFormatSymbols::getConstSymbol

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dcfmtsym.h, строка 511 · function

```
const UnicodeString & DecimalFormatSymbols::getConstSymbol(ENumberFormatSymbol symbol) const
```

AST · строки 511–519

```
512 Объявляет — const UnicodeString *strPtr;
513 Если (symbol < kFormatSymbolCount)
514   Записывает в strPtr значение &fSymbols[symbol]
515 Иначе
516   Записывает в strPtr значение &fNoSymbol
518 Возвращает *strPtr
```

<a id="sym-1824151"></a>

## DecimalFormatSymbols::getConstDigitSymbol

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dcfmtsym.h, строка 522 · function

```
const UnicodeString & DecimalFormatSymbols::getConstDigitSymbol(int32_t digit) const
```

Границы Ctags · строки 522–531

```
523 Если (digit < 0 || digit > 9)
524   Записывает в digit значение 0
526 Если (digit == 0)
527   Возвращает fSymbols[kZeroDigitSymbol]
529 Объявляет — ENumberFormatSymbol key = static_cast<ENumberFormatSymbol>(kOneDigitSymbol + digit - 1);
530 Возвращает fSymbols[key]
```

<a id="sym-1824152"></a>

## DecimalFormatSymbols::setSymbol

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dcfmtsym.h, строка 537 · function

```
void DecimalFormatSymbols::setSymbol(ENumberFormatSymbol symbol,const UnicodeString & value,const UBool propogateDigits=TRUE)
```

AST · строки 537–565

```
538 Если (symbol == kCurrencySymbol)
539   Записывает в fIsCustomCurrencySymbol значение TRUE
541 Иначе
541   Если (symbol == kIntlCurrencySymbol)
542     Записывает в fIsCustomIntlCurrencySymbol значение TRUE
544 Если (symbol<kFormatSymbolCount)
545   Записывает в fSymbols[symbol] значение value
551 Если (symbol == kZeroDigitSymbol)
552   Объявляет — UChar32 sym = value.char32At(0);
553   Если ( propogateDigits && u_charDigitValue(sym) == 0 && value.countChar32() == 1 )
554     Записывает в fCodePointZero значение sym
555     Цикл — for ( int8_t i = 1 ; i<= 9 ; i++ )
556       Операция — sym++
557       Записывает в fSymbols[(int)kOneDigitSymbol+i-1] значение UnicodeString(sym)
559   Иначе
560     Записывает в fCodePointZero значение -1
562 Иначе
562   Если (symbol >= kOneDigitSymbol && symbol <= kNineDigitSymbol)
563     Записывает в fCodePointZero значение -1
```

<a id="sym-1824153"></a>

## DecimalFormatSymbols::getLocale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dcfmtsym.h, строка 570 · function

```
Locale DecimalFormatSymbols::getLocale() const
```

AST · строки 570–572

```
571 Возвращает locale
```

<a id="sym-1824154"></a>

## DecimalFormatSymbols::getCurrencyPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dcfmtsym.h, строка 576 · function

```
const char16_t * DecimalFormatSymbols::getCurrencyPattern() const
```

AST · строки 576–578

```
577 Возвращает currPattern
```

<a id="sym-1824155"></a>

## DecimalFormat::DecimalFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 691 · prototype

```
DecimalFormat::DecimalFormat(UErrorCode & status)
```

Комментарий исходника

```
Create a DecimalFormat using the default pattern and symbols
for the default locale. This is a convenient way to obtain a
DecimalFormat when internationalization is not the main concern.
<P>
To obtain standard formats for a given locale, use the factory methods
on NumberFormat such as createInstance. These factories will
return the most appropriate sub-class of NumberFormat for a given
locale.
<p>
<strong>NOTE:</strong> New users are strongly encouraged to use
#icu::number::NumberFormatter instead of DecimalFormat.
@param status    Output param set to success/failure code. If the
                 pattern is invalid this will be set to a failure code.
@stable ICU 2.0
```

<a id="sym-1824156"></a>

## DecimalFormat::DecimalFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 710 · prototype

```
DecimalFormat::DecimalFormat(const UnicodeString & pattern,UErrorCode & status)
```

Комментарий исходника

```
Create a DecimalFormat from the given pattern and the symbols
for the default locale. This is a convenient way to obtain a
DecimalFormat when internationalization is not the main concern.
<P>
To obtain standard formats for a given locale, use the factory methods
on NumberFormat such as createInstance. These factories will
return the most appropriate sub-class of NumberFormat for a given
locale.
<p>
<strong>NOTE:</strong> New users are strongly encouraged to use
#icu::number::NumberFormatter instead of DecimalFormat.
@param pattern   A non-localized pattern string.
@param status    Output param set to success/failure code. If the
                 pattern is invalid this will be set to a failure code.
@stable ICU 2.0
```

<a id="sym-1824157"></a>

## DecimalFormat::DecimalFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 733 · prototype

```
DecimalFormat::DecimalFormat(const UnicodeString & pattern,DecimalFormatSymbols * symbolsToAdopt,UErrorCode & status)
```

Комментарий исходника

```
Create a DecimalFormat from the given pattern and symbols.
Use this constructor when you need to completely customize the
behavior of the format.
<P>
To obtain standard formats for a given
locale, use the factory methods on NumberFormat such as
createInstance or createCurrencyInstance. If you need only minor adjustments
to a standard format, you can modify the format returned by
a NumberFormat factory method.
<p>
<strong>NOTE:</strong> New users are strongly encouraged to use
#icu::number::NumberFormatter instead of DecimalFormat.

@param pattern           a non-localized pattern string
@param symbolsToAdopt    the set of symbols to be used.  The caller should not
                         delete this object after making this call.
@param status            Output param set to success/failure code. If the
                         pattern is invalid this will be set to a failure code.
@stable ICU 2.0
```

<a id="sym-1824158"></a>

## DecimalFormat::DecimalFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 749 · prototype

```
DecimalFormat::DecimalFormat(const UnicodeString & pattern,DecimalFormatSymbols * symbolsToAdopt,UNumberFormatStyle style,UErrorCode & status)
```

Комментарий исходника

```
This API is for ICU use only.
Create a DecimalFormat from the given pattern, symbols, and style.

@param pattern           a non-localized pattern string
@param symbolsToAdopt    the set of symbols to be used.  The caller should not
                         delete this object after making this call.
@param style             style of decimal format
@param status            Output param set to success/failure code. If the
                         pattern is invalid this will be set to a failure code.
@internal
```

<a id="sym-1824159"></a>

## DecimalFormat::setParseAllInput

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 757 · prototype

```
void DecimalFormat::setParseAllInput(UNumberFormatAttributeValue value)
```

Комментарий исходника

```
@internal
```

<a id="sym-1824160"></a>

## DecimalFormat::DecimalFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 769 · prototype

```
DecimalFormat::DecimalFormat(const DecimalFormatSymbols * symbolsToAdopt,UErrorCode & status)
```

Комментарий исходника

```
Internal constructor for DecimalFormat; sets up internal fields. All public constructors should
call this constructor.
```

<a id="sym-1824161"></a>

## DecimalFormat::setAttribute

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 783 · prototype

```
DecimalFormat & DecimalFormat::setAttribute(UNumberFormatAttribute attr,int32_t newValue,UErrorCode & status)
```

Комментарий исходника

```
Set an integer attribute on this DecimalFormat.
May return U_UNSUPPORTED_ERROR if this instance does not support
the specified attribute.
@param attr the attribute to set
@param newValue new value
@param status the error type
@return *this - for chaining (example: format.setAttribute(...).setAttribute(...) )
@stable ICU 51
```

<a id="sym-1824162"></a>

## DecimalFormat::getAttribute

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 794 · prototype

```
int32_t DecimalFormat::getAttribute(UNumberFormatAttribute attr,UErrorCode & status) const
```

Комментарий исходника

```
Get an integer
May return U_UNSUPPORTED_ERROR if this instance does not support
the specified attribute.
@param attr the attribute to set
@param status the error type
@return the attribute value. Undefined if there is an error.
@stable ICU 51
```

<a id="sym-1824163"></a>

## DecimalFormat::setGroupingUsed

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 803 · prototype

```
void DecimalFormat::setGroupingUsed(UBool newValue)
```

Комментарий исходника

```
Set whether or not grouping will be used in this format.
@param newValue    True, grouping will be used in this format.
@see getGroupingUsed
@stable ICU 53
```

<a id="sym-1824164"></a>

## DecimalFormat::setParseIntegerOnly

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 812 · prototype

```
void DecimalFormat::setParseIntegerOnly(UBool value)
```

Комментарий исходника

```
Sets whether or not numbers should be parsed as integers only.
@param value    set True, this format will parse numbers as integers
                only.
@see isParseIntegerOnly
@stable ICU 53
```

<a id="sym-1824165"></a>

## DecimalFormat::setLenient

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 821 · prototype

```
void DecimalFormat::setLenient(UBool enable)
```

Комментарий исходника

```
Sets whether lenient parsing should be enabled (it is off by default).

@param enable \c TRUE if lenient parsing should be used,
              \c FALSE otherwise.
@stable ICU 4.8
```

<a id="sym-1824166"></a>

## DecimalFormat::DecimalFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 845 · prototype

```
DecimalFormat::DecimalFormat(const UnicodeString & pattern,DecimalFormatSymbols * symbolsToAdopt,UParseError & parseError,UErrorCode & status)
```

Комментарий исходника

```
Create a DecimalFormat from the given pattern and symbols.
Use this constructor when you need to completely customize the
behavior of the format.
<P>
To obtain standard formats for a given
locale, use the factory methods on NumberFormat such as
createInstance or createCurrencyInstance. If you need only minor adjustments
to a standard format, you can modify the format returned by
a NumberFormat factory method.
<p>
<strong>NOTE:</strong> New users are strongly encouraged to use
#icu::number::NumberFormatter instead of DecimalFormat.

@param pattern           a non-localized pattern string
@param symbolsToAdopt    the set of symbols to be used.  The caller should not
                         delete this object after making this call.
@param parseError        Output param to receive errors occurred during parsing
@param status            Output param set to success/failure code. If the
                         pattern is invalid this will be set to a failure code.
@stable ICU 2.0
```

<a id="sym-1824167"></a>

## DecimalFormat::DecimalFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 868 · prototype

```
DecimalFormat::DecimalFormat(const UnicodeString & pattern,const DecimalFormatSymbols & symbols,UErrorCode & status)
```

Комментарий исходника

```
Create a DecimalFormat from the given pattern and symbols.
Use this constructor when you need to completely customize the
behavior of the format.
<P>
To obtain standard formats for a given
locale, use the factory methods on NumberFormat such as
createInstance or createCurrencyInstance. If you need only minor adjustments
to a standard format, you can modify the format returned by
a NumberFormat factory method.
<p>
<strong>NOTE:</strong> New users are strongly encouraged to use
#icu::number::NumberFormatter instead of DecimalFormat.

@param pattern           a non-localized pattern string
@param symbols   the set of symbols to be used
@param status            Output param set to success/failure code. If the
                         pattern is invalid this will be set to a failure code.
@stable ICU 2.0
```

<a id="sym-1824168"></a>

## DecimalFormat::DecimalFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 876 · prototype

```
DecimalFormat::DecimalFormat(const DecimalFormat & source)
```

Комментарий исходника

```
Copy constructor.

@param source    the DecimalFormat object to be copied from.
@stable ICU 2.0
```

<a id="sym-1824169"></a>

## DecimalFormat::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 884 · prototype

```
DecimalFormat & DecimalFormat::operator =(const DecimalFormat & rhs)
```

Комментарий исходника

```
Assignment operator.

@param rhs    the DecimalFormat object to be copied.
@stable ICU 2.0
```

<a id="sym-1824170"></a>

## DecimalFormat::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 899 · prototype

```
Format * DecimalFormat::clone(void) const
```

Комментарий исходника

```
Clone this Format object polymorphically. The caller owns the
result and should delete it when done.

@return    a polymorphic copy of this DecimalFormat.
@stable ICU 2.0
```

<a id="sym-1824171"></a>

## DecimalFormat::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 909 · prototype

```
UBool DecimalFormat::operator ==(const Format & other) const
```

Комментарий исходника

```
Return true if the given Format objects are semantically equal.
Objects of different subclasses are considered unequal.

@param other    the object to be compared with.
@return         true if the given Format objects are semantically equal.
@stable ICU 2.0
```

<a id="sym-1824172"></a>

## DecimalFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 925 · prototype

```
UnicodeString & DecimalFormat::format(double number,UnicodeString & appendTo,FieldPosition & pos) const
```

Комментарий исходника

```
Format a double or long number using base-10 representation.

@param number    The value to be formatted.
@param appendTo  Output parameter to receive result.
                 Result is appended to existing contents.
@param pos       On input: an alignment field, if desired.
                 On output: the offsets of the alignment field.
@return          Reference to 'appendTo' parameter.
@stable ICU 2.0
```

<a id="sym-1824173"></a>

## DecimalFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 940 · prototype

```
UnicodeString & DecimalFormat::format(double number,UnicodeString & appendTo,FieldPosition & pos,UErrorCode & status) const
```

Комментарий исходника

```
Format a double or long number using base-10 representation.

@param number    The value to be formatted.
@param appendTo  Output parameter to receive result.
                 Result is appended to existing contents.
@param pos       On input: an alignment field, if desired.
                 On output: the offsets of the alignment field.
@param status
@return          Reference to 'appendTo' parameter.
@internal
```

<a id="sym-1824174"></a>

## DecimalFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 957 · prototype

```
UnicodeString & DecimalFormat::format(double number,UnicodeString & appendTo,FieldPositionIterator * posIter,UErrorCode & status) const
```

Комментарий исходника

```
Format a double or long number using base-10 representation.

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

<a id="sym-1824175"></a>

## DecimalFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 971 · prototype

```
UnicodeString & DecimalFormat::format(int32_t number,UnicodeString & appendTo,FieldPosition & pos) const
```

Комментарий исходника

```
Format a long number using base-10 representation.

@param number    The value to be formatted.
@param appendTo  Output parameter to receive result.
                 Result is appended to existing contents.
@param pos       On input: an alignment field, if desired.
                 On output: the offsets of the alignment field.
@return          Reference to 'appendTo' parameter.
@stable ICU 2.0
```

<a id="sym-1824176"></a>

## DecimalFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 986 · prototype

```
UnicodeString & DecimalFormat::format(int32_t number,UnicodeString & appendTo,FieldPosition & pos,UErrorCode & status) const
```

Комментарий исходника

```
Format a long number using base-10 representation.

@param number    The value to be formatted.
@param appendTo  Output parameter to receive result.
                 Result is appended to existing contents.
@param pos       On input: an alignment field, if desired.
                 On output: the offsets of the alignment field.
@param status    Output param filled with success/failure status.
@return          Reference to 'appendTo' parameter.
@internal
```

<a id="sym-1824177"></a>

## DecimalFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1003 · prototype

```
UnicodeString & DecimalFormat::format(int32_t number,UnicodeString & appendTo,FieldPositionIterator * posIter,UErrorCode & status) const
```

Комментарий исходника

```
Format a long number using base-10 representation.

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

<a id="sym-1824178"></a>

## DecimalFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1017 · prototype

```
UnicodeString & DecimalFormat::format(int64_t number,UnicodeString & appendTo,FieldPosition & pos) const
```

Комментарий исходника

```
Format an int64 number using base-10 representation.

@param number    The value to be formatted.
@param appendTo  Output parameter to receive result.
                 Result is appended to existing contents.
@param pos       On input: an alignment field, if desired.
                 On output: the offsets of the alignment field.
@return          Reference to 'appendTo' parameter.
@stable ICU 2.8
```

<a id="sym-1824179"></a>

## DecimalFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1032 · prototype

```
UnicodeString & DecimalFormat::format(int64_t number,UnicodeString & appendTo,FieldPosition & pos,UErrorCode & status) const
```

Комментарий исходника

```
Format an int64 number using base-10 representation.

@param number    The value to be formatted.
@param appendTo  Output parameter to receive result.
                 Result is appended to existing contents.
@param pos       On input: an alignment field, if desired.
                 On output: the offsets of the alignment field.
@param status    Output param filled with success/failure status.
@return          Reference to 'appendTo' parameter.
@internal
```

<a id="sym-1824180"></a>

## DecimalFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1049 · prototype

```
UnicodeString & DecimalFormat::format(int64_t number,UnicodeString & appendTo,FieldPositionIterator * posIter,UErrorCode & status) const
```

Комментарий исходника

```
Format an int64 number using base-10 representation.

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

<a id="sym-1824181"></a>

## DecimalFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1068 · prototype

```
UnicodeString & DecimalFormat::format(StringPiece number,UnicodeString & appendTo,FieldPositionIterator * posIter,UErrorCode & status) const
```

Комментарий исходника

```
Format a decimal number.
The syntax of the unformatted number is a "numeric string"
as defined in the Decimal Arithmetic Specification, available at
http://speleotrove.com/decimal

@param number    The unformatted number, as a string.
@param appendTo  Output parameter to receive result.
                 Result is appended to existing contents.
@param posIter   On return, can be used to iterate over positions
                 of fields generated by this format call.
                 Can be NULL.
@param status    Output param filled with success/failure status.
@return          Reference to 'appendTo' parameter.
@stable ICU 4.4
```

<a id="sym-1824182"></a>

## DecimalFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1088 · prototype

```
UnicodeString & DecimalFormat::format(const number::impl::DecimalQuantity & number,UnicodeString & appendTo,FieldPositionIterator * posIter,UErrorCode & status) const
```

Комментарий исходника

```
Format a decimal number.
The number is a DecimalQuantity wrapper onto a floating point decimal number.
The default implementation in NumberFormat converts the decimal number
to a double and formats that.

@param number    The number, a DecimalQuantity format Decimal Floating Point.
@param appendTo  Output parameter to receive result.
                 Result is appended to existing contents.
@param posIter   On return, can be used to iterate over positions
                 of fields generated by this format call.
@param status    Output param filled with success/failure status.
@return          Reference to 'appendTo' parameter.
@internal
```

<a id="sym-1824183"></a>

## DecimalFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1106 · prototype

```
UnicodeString & DecimalFormat::format(const number::impl::DecimalQuantity & number,UnicodeString & appendTo,FieldPosition & pos,UErrorCode & status) const
```

Комментарий исходника

```
Format a decimal number.
The number is a DecimalQuantity wrapper onto a floating point decimal number.
The default implementation in NumberFormat converts the decimal number
to a double and formats that.

@param number    The number, a DecimalQuantity format Decimal Floating Point.
@param appendTo  Output parameter to receive result.
                 Result is appended to existing contents.
@param pos       On input: an alignment field, if desired.
                 On output: the offsets of the alignment field.
@param status    Output param filled with success/failure status.
@return          Reference to 'appendTo' parameter.
@internal
```

<a id="sym-1824184"></a>

## DecimalFormat::parse

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1132 · prototype

```
void DecimalFormat::parse(const UnicodeString & text,Formattable & result,ParsePosition & parsePosition) const
```

Комментарий исходника

```
Parse the given string using this object's choices. The method
does string comparisons to try to find an optimal match.
If no object can be parsed, index is unchanged, and NULL is
returned.  The result is returned as the most parsimonious
type of Formattable that will accommodate all of the
necessary precision.  For example, if the result is exactly 12,
it will be returned as a long.  However, if it is 1.5, it will
be returned as a double.

@param text           The text to be parsed.
@param result         Formattable to be set to the parse result.
                      If parse fails, return contents are undefined.
@param parsePosition  The position to start parsing at on input.
                      On output, moved to after the last successfully
                      parse character. On parse failure, does not change.
@see Formattable
@stable ICU 2.0
```

<a id="sym-1824185"></a>

## DecimalFormat::parseCurrency

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1154 · prototype

```
CurrencyAmount * DecimalFormat::parseCurrency(const UnicodeString & text,ParsePosition & pos) const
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

<a id="sym-1824186"></a>

## DecimalFormat::getDecimalFormatSymbols

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1163 · prototype

```
const DecimalFormatSymbols * DecimalFormat::getDecimalFormatSymbols(void) const
```

Комментарий исходника

```
Returns the decimal format symbols, which is generally not changed
by the programmer or user.
@return desired DecimalFormatSymbols
@see DecimalFormatSymbols
@stable ICU 2.0
```

<a id="sym-1824187"></a>

## DecimalFormat::adoptDecimalFormatSymbols

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1171 · prototype

```
void DecimalFormat::adoptDecimalFormatSymbols(DecimalFormatSymbols * symbolsToAdopt)
```

Комментарий исходника

```
Sets the decimal format symbols, which is generally not changed
by the programmer or user.
@param symbolsToAdopt DecimalFormatSymbols to be adopted.
@stable ICU 2.0
```

<a id="sym-1824188"></a>

## DecimalFormat::setDecimalFormatSymbols

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1179 · prototype

```
void DecimalFormat::setDecimalFormatSymbols(const DecimalFormatSymbols & symbols)
```

Комментарий исходника

```
Sets the decimal format symbols, which is generally not changed
by the programmer or user.
@param symbols DecimalFormatSymbols.
@stable ICU 2.0
```

<a id="sym-1824189"></a>

## DecimalFormat::getCurrencyPluralInfo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1188 · prototype

```
const CurrencyPluralInfo * DecimalFormat::getCurrencyPluralInfo(void) const
```

Комментарий исходника

```
Returns the currency plural format information,
which is generally not changed by the programmer or user.
@return desired CurrencyPluralInfo
@stable ICU 4.2
```

<a id="sym-1824190"></a>

## DecimalFormat::adoptCurrencyPluralInfo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1196 · prototype

```
void DecimalFormat::adoptCurrencyPluralInfo(CurrencyPluralInfo * toAdopt)
```

Комментарий исходника

```
Sets the currency plural format information,
which is generally not changed by the programmer or user.
@param toAdopt CurrencyPluralInfo to be adopted.
@stable ICU 4.2
```

<a id="sym-1824191"></a>

## DecimalFormat::setCurrencyPluralInfo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1204 · prototype

```
void DecimalFormat::setCurrencyPluralInfo(const CurrencyPluralInfo & info)
```

Комментарий исходника

```
Sets the currency plural format information,
which is generally not changed by the programmer or user.
@param info Currency Plural Info.
@stable ICU 4.2
```

<a id="sym-1824192"></a>

## DecimalFormat::getPositivePrefix

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1215 · prototype

```
UnicodeString & DecimalFormat::getPositivePrefix(UnicodeString & result) const
```

Комментарий исходника

```
Get the positive prefix.

@param result    Output param which will receive the positive prefix.
@return          A reference to 'result'.
Examples: +123, $123, sFr123
@stable ICU 2.0
```

<a id="sym-1824193"></a>

## DecimalFormat::setPositivePrefix

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1224 · prototype

```
void DecimalFormat::setPositivePrefix(const UnicodeString & newValue)
```

Комментарий исходника

```
Set the positive prefix.

@param newValue    the new value of the the positive prefix to be set.
Examples: +123, $123, sFr123
@stable ICU 2.0
```

<a id="sym-1824194"></a>

## DecimalFormat::getNegativePrefix

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1234 · prototype

```
UnicodeString & DecimalFormat::getNegativePrefix(UnicodeString & result) const
```

Комментарий исходника

```
Get the negative prefix.

@param result    Output param which will receive the negative prefix.
@return          A reference to 'result'.
Examples: -123, ($123) (with negative suffix), sFr-123
@stable ICU 2.0
```

<a id="sym-1824195"></a>

## DecimalFormat::setNegativePrefix

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1243 · prototype

```
void DecimalFormat::setNegativePrefix(const UnicodeString & newValue)
```

Комментарий исходника

```
Set the negative prefix.

@param newValue    the new value of the the negative prefix to be set.
Examples: -123, ($123) (with negative suffix), sFr-123
@stable ICU 2.0
```

<a id="sym-1824196"></a>

## DecimalFormat::getPositiveSuffix

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1253 · prototype

```
UnicodeString & DecimalFormat::getPositiveSuffix(UnicodeString & result) const
```

Комментарий исходника

```
Get the positive suffix.

@param result    Output param which will receive the positive suffix.
@return          A reference to 'result'.
Example: 123%
@stable ICU 2.0
```

<a id="sym-1824197"></a>

## DecimalFormat::setPositiveSuffix

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1262 · prototype

```
void DecimalFormat::setPositiveSuffix(const UnicodeString & newValue)
```

Комментарий исходника

```
Set the positive suffix.

@param newValue    the new value of the positive suffix to be set.
Example: 123%
@stable ICU 2.0
```

<a id="sym-1824198"></a>

## DecimalFormat::getNegativeSuffix

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1272 · prototype

```
UnicodeString & DecimalFormat::getNegativeSuffix(UnicodeString & result) const
```

Комментарий исходника

```
Get the negative suffix.

@param result    Output param which will receive the negative suffix.
@return          A reference to 'result'.
Examples: -123%, ($123) (with positive suffixes)
@stable ICU 2.0
```

<a id="sym-1824199"></a>

## DecimalFormat::setNegativeSuffix

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1281 · prototype

```
void DecimalFormat::setNegativeSuffix(const UnicodeString & newValue)
```

Комментарий исходника

```
Set the negative suffix.

@param newValue    the new value of the negative suffix to be set.
Examples: 123%
@stable ICU 2.0
```

<a id="sym-1824200"></a>

## DecimalFormat::isSignAlwaysShown

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1292 · prototype

```
UBool DecimalFormat::isSignAlwaysShown() const
```

Комментарий исходника

```
Whether to show the plus sign on positive (non-negative) numbers; for example, "+12"

For more control over sign display, use NumberFormatter.

@return Whether the sign is shown on positive numbers and zero.
@draft ICU 64
```

<a id="sym-1824201"></a>

## DecimalFormat::setSignAlwaysShown

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1302 · prototype

```
void DecimalFormat::setSignAlwaysShown(UBool value)
```

Комментарий исходника

```
Set whether to show the plus sign on positive (non-negative) numbers; for example, "+12".

For more control over sign display, use NumberFormatter.

@param value true to always show a sign; false to hide the sign on positive numbers and zero.
@draft ICU 64
```

<a id="sym-1824202"></a>

## DecimalFormat::getMultiplier

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1317 · prototype

```
int32_t DecimalFormat::getMultiplier(void) const
```

Комментарий исходника

```
Get the multiplier for use in percent, permill, etc.
For a percentage, set the suffixes to have "%" and the multiplier to be 100.
(For Arabic, use arabic percent symbol).
For a permill, set the suffixes to have "\\u2031" and the multiplier to be 1000.

The number may also be multiplied by a power of ten; see getMultiplierScale().

@return    the multiplier for use in percent, permill, etc.
Examples: with 100, 1.23 -> "123", and "123" -> 1.23
@stable ICU 2.0
```

<a id="sym-1824203"></a>

## DecimalFormat::setMultiplier

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1332 · prototype

```
void DecimalFormat::setMultiplier(int32_t newValue)
```

Комментарий исходника

```
Set the multiplier for use in percent, permill, etc.
For a percentage, set the suffixes to have "%" and the multiplier to be 100.
(For Arabic, use arabic percent symbol).
For a permill, set the suffixes to have "\\u2031" and the multiplier to be 1000.

This method only supports integer multipliers. To multiply by a non-integer, pair this
method with setMultiplierScale().

@param newValue    the new value of the multiplier for use in percent, permill, etc.
Examples: with 100, 1.23 -> "123", and "123" -> 1.23
@stable ICU 2.0
```

<a id="sym-1824204"></a>

## DecimalFormat::getMultiplierScale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1347 · prototype

```
int32_t DecimalFormat::getMultiplierScale(void) const
```

Комментарий исходника

```
Gets the power of ten by which number should be multiplied before formatting, which
can be combined with setMultiplier() to multiply by any arbitrary decimal value.

A multiplier scale of 2 corresponds to multiplication by 100, and a multiplier scale
of -2 corresponds to multiplication by 0.01.

This method is analogous to UNUM_SCALE in getAttribute.

@return    the current value of the power-of-ten multiplier.
@draft ICU 62
```

<a id="sym-1824205"></a>

## DecimalFormat::setMultiplierScale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1368 · prototype

```
void DecimalFormat::setMultiplierScale(int32_t newValue)
```

Комментарий исходника

```
Sets a power of ten by which number should be multiplied before formatting, which
can be combined with setMultiplier() to multiply by any arbitrary decimal value.

A multiplier scale of 2 corresponds to multiplication by 100, and a multiplier scale
of -2 corresponds to multiplication by 0.01.

For example, to multiply numbers by 0.5 before formatting, you can do:

<pre>
df.setMultiplier(5);
df.setMultiplierScale(-1);
</pre>

This method is analogous to UNUM_SCALE in setAttribute.

@param newValue    the new value of the power-of-ten multiplier.
@draft ICU 62
```

<a id="sym-1824206"></a>

## DecimalFormat::getRoundingIncrement

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1380 · prototype

```
double DecimalFormat::getRoundingIncrement(void) const
```

Комментарий исходника

```
Get the rounding increment.
@return A positive rounding increment, or 0.0 if a custom rounding
increment is not in effect.
@see #setRoundingIncrement
@see #getRoundingMode
@see #setRoundingMode
@stable ICU 2.0
```

<a id="sym-1824207"></a>

## DecimalFormat::setRoundingIncrement

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1393 · prototype

```
void DecimalFormat::setRoundingIncrement(double newValue)
```

Комментарий исходника

```
Set the rounding increment.  In the absence of a rounding increment,
   numbers will be rounded to the number of digits displayed.
@param newValue A positive rounding increment, or 0.0 to
use the default rounding increment.
Negative increments are equivalent to 0.0.
@see #getRoundingIncrement
@see #getRoundingMode
@see #setRoundingMode
@stable ICU 2.0
```

<a id="sym-1824208"></a>

## DecimalFormat::getRoundingMode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1403 · prototype

```
ERoundingMode DecimalFormat::getRoundingMode(void) const
```

Комментарий исходника

```
Get the rounding mode.
@return A rounding mode
@see #setRoundingIncrement
@see #getRoundingIncrement
@see #setRoundingMode
@stable ICU 2.0
```

<a id="sym-1824209"></a>

## DecimalFormat::setRoundingMode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1413 · prototype

```
void DecimalFormat::setRoundingMode(ERoundingMode roundingMode)
```

Комментарий исходника

```
Set the rounding mode.
@param roundingMode A rounding mode
@see #setRoundingIncrement
@see #getRoundingIncrement
@see #getRoundingMode
@stable ICU 2.0
```

<a id="sym-1824210"></a>

## DecimalFormat::getFormatWidth

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1426 · prototype

```
int32_t DecimalFormat::getFormatWidth(void) const
```

Комментарий исходника

```
Get the width to which the output of format() is padded.
The width is counted in 16-bit code units.
@return the format width, or zero if no padding is in effect
@see #setFormatWidth
@see #getPadCharacterString
@see #setPadCharacter
@see #getPadPosition
@see #setPadPosition
@stable ICU 2.0
```

<a id="sym-1824211"></a>

## DecimalFormat::setFormatWidth

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1442 · prototype

```
void DecimalFormat::setFormatWidth(int32_t width)
```

Комментарий исходника

```
Set the width to which the output of format() is padded.
The width is counted in 16-bit code units.
This method also controls whether padding is enabled.
@param width the width to which to pad the result of
format(), or zero to disable padding.  A negative
width is equivalent to 0.
@see #getFormatWidth
@see #getPadCharacterString
@see #setPadCharacter
@see #getPadPosition
@see #setPadPosition
@stable ICU 2.0
```

<a id="sym-1824212"></a>

## DecimalFormat::getPadCharacterString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1456 · prototype

```
UnicodeString DecimalFormat::getPadCharacterString() const
```

Комментарий исходника

```
Get the pad character used to pad to the format width.  The
default is ' '.
@return a string containing the pad character. This will always
have a length of one 32-bit code point.
@see #setFormatWidth
@see #getFormatWidth
@see #setPadCharacter
@see #getPadPosition
@see #setPadPosition
@stable ICU 2.0
```

<a id="sym-1824213"></a>

## DecimalFormat::setPadCharacter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1472 · prototype

```
void DecimalFormat::setPadCharacter(const UnicodeString & padChar)
```

Комментарий исходника

```
Set the character used to pad to the format width.  If padding
is not enabled, then this will take effect if padding is later
enabled.
@param padChar a string containing the pad character. If the string
has length 0, then the pad character is set to ' '.  Otherwise
padChar.char32At(0) will be used as the pad character.
@see #setFormatWidth
@see #getFormatWidth
@see #getPadCharacterString
@see #getPadPosition
@see #setPadPosition
@stable ICU 2.0
```

<a id="sym-1824214"></a>

## DecimalFormat::getPadPosition

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1489 · prototype

```
EPadPosition DecimalFormat::getPadPosition(void) const
```

Комментарий исходника

```
Get the position at which padding will take place.  This is the location
at which padding will be inserted if the result of format()
is shorter than the format width.
@return the pad position, one of kPadBeforePrefix,
kPadAfterPrefix, kPadBeforeSuffix, or
kPadAfterSuffix.
@see #setFormatWidth
@see #getFormatWidth
@see #setPadCharacter
@see #getPadCharacterString
@see #setPadPosition
@see #EPadPosition
@stable ICU 2.0
```

<a id="sym-1824215"></a>

## DecimalFormat::setPadPosition

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1507 · prototype

```
void DecimalFormat::setPadPosition(EPadPosition padPos)
```

Комментарий исходника

```
Set the position at which padding will take place.  This is the location
at which padding will be inserted if the result of format()
is shorter than the format width.  This has no effect unless padding is
enabled.
@param padPos the pad position, one of kPadBeforePrefix,
kPadAfterPrefix, kPadBeforeSuffix, or
kPadAfterSuffix.
@see #setFormatWidth
@see #getFormatWidth
@see #setPadCharacter
@see #getPadCharacterString
@see #getPadPosition
@see #EPadPosition
@stable ICU 2.0
```

<a id="sym-1824216"></a>

## DecimalFormat::isScientificNotation

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1519 · prototype

```
UBool DecimalFormat::isScientificNotation(void) const
```

Комментарий исходника

```
Return whether or not scientific notation is used.
@return TRUE if this object formats and parses scientific notation
@see #setScientificNotation
@see #getMinimumExponentDigits
@see #setMinimumExponentDigits
@see #isExponentSignAlwaysShown
@see #setExponentSignAlwaysShown
@stable ICU 2.0
```

<a id="sym-1824217"></a>

## DecimalFormat::setScientificNotation

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1536 · prototype

```
void DecimalFormat::setScientificNotation(UBool useScientific)
```

Комментарий исходника

```
Set whether or not scientific notation is used. When scientific notation
is used, the effective maximum number of integer digits is <= 8.  If the
maximum number of integer digits is set to more than 8, the effective
maximum will be 1.  This allows this call to generate a 'default' scientific
number format without additional changes.
@param useScientific TRUE if this object formats and parses scientific
notation
@see #isScientificNotation
@see #getMinimumExponentDigits
@see #setMinimumExponentDigits
@see #isExponentSignAlwaysShown
@see #setExponentSignAlwaysShown
@stable ICU 2.0
```

<a id="sym-1824218"></a>

## DecimalFormat::getMinimumExponentDigits

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1548 · prototype

```
int8_t DecimalFormat::getMinimumExponentDigits(void) const
```

Комментарий исходника

```
Return the minimum exponent digits that will be shown.
@return the minimum exponent digits that will be shown
@see #setScientificNotation
@see #isScientificNotation
@see #setMinimumExponentDigits
@see #isExponentSignAlwaysShown
@see #setExponentSignAlwaysShown
@stable ICU 2.0
```

<a id="sym-1824219"></a>

## DecimalFormat::setMinimumExponentDigits

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1562 · prototype

```
void DecimalFormat::setMinimumExponentDigits(int8_t minExpDig)
```

Комментарий исходника

```
Set the minimum exponent digits that will be shown.  This has no
effect unless scientific notation is in use.
@param minExpDig a value >= 1 indicating the fewest exponent digits
that will be shown.  Values less than 1 will be treated as 1.
@see #setScientificNotation
@see #isScientificNotation
@see #getMinimumExponentDigits
@see #isExponentSignAlwaysShown
@see #setExponentSignAlwaysShown
@stable ICU 2.0
```

<a id="sym-1824220"></a>

## DecimalFormat::isExponentSignAlwaysShown

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1576 · prototype

```
UBool DecimalFormat::isExponentSignAlwaysShown(void) const
```

Комментарий исходника

```
Return whether the exponent sign is always shown.
@return TRUE if the exponent is always prefixed with either the
localized minus sign or the localized plus sign, false if only negative
exponents are prefixed with the localized minus sign.
@see #setScientificNotation
@see #isScientificNotation
@see #setMinimumExponentDigits
@see #getMinimumExponentDigits
@see #setExponentSignAlwaysShown
@stable ICU 2.0
```

<a id="sym-1824221"></a>

## DecimalFormat::setExponentSignAlwaysShown

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1591 · prototype

```
void DecimalFormat::setExponentSignAlwaysShown(UBool expSignAlways)
```

Комментарий исходника

```
Set whether the exponent sign is always shown.  This has no effect
unless scientific notation is in use.
@param expSignAlways TRUE if the exponent is always prefixed with either
the localized minus sign or the localized plus sign, false if only
negative exponents are prefixed with the localized minus sign.
@see #setScientificNotation
@see #isScientificNotation
@see #setMinimumExponentDigits
@see #getMinimumExponentDigits
@see #isExponentSignAlwaysShown
@stable ICU 2.0
```

<a id="sym-1824222"></a>

## DecimalFormat::getGroupingSize

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1604 · prototype

```
int32_t DecimalFormat::getGroupingSize(void) const
```

Комментарий исходника

```
Return the grouping size. Grouping size is the number of digits between
grouping separators in the integer portion of a number.  For example,
in the number "123,456.78", the grouping size is 3.

@return    the grouping size.
@see setGroupingSize
@see NumberFormat::isGroupingUsed
@see DecimalFormatSymbols::getGroupingSeparator
@stable ICU 2.0
```

<a id="sym-1824223"></a>

## DecimalFormat::setGroupingSize

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1617 · prototype

```
void DecimalFormat::setGroupingSize(int32_t newValue)
```

Комментарий исходника

```
Set the grouping size. Grouping size is the number of digits between
grouping separators in the integer portion of a number.  For example,
in the number "123,456.78", the grouping size is 3.

@param newValue    the new value of the grouping size.
@see getGroupingSize
@see NumberFormat::setGroupingUsed
@see DecimalFormatSymbols::setGroupingSeparator
@stable ICU 2.0
```

<a id="sym-1824224"></a>

## DecimalFormat::getSecondaryGroupingSize

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1637 · prototype

```
int32_t DecimalFormat::getSecondaryGroupingSize(void) const
```

Комментарий исходника

```
Return the secondary grouping size. In some locales one
grouping interval is used for the least significant integer
digits (the primary grouping size), and another is used for all
others (the secondary grouping size).  A formatter supporting a
secondary grouping size will return a positive integer unequal
to the primary grouping size returned by
getGroupingSize().  For example, if the primary
grouping size is 4, and the secondary grouping size is 2, then
the number 123456789 formats as "1,23,45,6789", and the pattern
appears as "#,##,###0".
@return the secondary grouping size, or a value less than
one if there is none
@see setSecondaryGroupingSize
@see NumberFormat::isGroupingUsed
@see DecimalFormatSymbols::getGroupingSeparator
@stable ICU 2.4
```

<a id="sym-1824225"></a>

## DecimalFormat::setSecondaryGroupingSize

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1650 · prototype

```
void DecimalFormat::setSecondaryGroupingSize(int32_t newValue)
```

Комментарий исходника

```
Set the secondary grouping size. If set to a value less than 1,
then secondary grouping is turned off, and the primary grouping
size is used for all intervals, not just the least significant.

@param newValue    the new value of the secondary grouping size.
@see getSecondaryGroupingSize
@see NumberFormat#setGroupingUsed
@see DecimalFormatSymbols::setGroupingSeparator
@stable ICU 2.4
```

<a id="sym-1824226"></a>

## DecimalFormat::getMinimumGroupingDigits

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1676 · prototype

```
int32_t DecimalFormat::getMinimumGroupingDigits() const
```

Комментарий исходника

```
Returns the minimum number of grouping digits.
Grouping separators are output if there are at least this many
digits to the left of the first (rightmost) grouping separator,
that is, there are at least (minimum grouping + grouping size) integer digits.
(Subject to isGroupingUsed().)

For example, if this value is 2, and the grouping size is 3, then
9999 -> "9999" and 10000 -> "10,000"

The default value for this attribute is 0.
A value of 1, 0, or lower, means that the use of grouping separators
only depends on the grouping size (and on isGroupingUsed()).

NOTE: The CLDR data is used in NumberFormatter but not in DecimalFormat.
This is for backwards compatibility reasons.

For more control over grouping strategies, use NumberFormatter.

@see setMinimumGroupingDigits
@see getGroupingSize
@draft ICU 64
```

<a id="sym-1824227"></a>

## DecimalFormat::setMinimumGroupingDigits

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1688 · prototype

```
void DecimalFormat::setMinimumGroupingDigits(int32_t newValue)
```

Комментарий исходника

```
Sets the minimum grouping digits. Setting to a value less than or
equal to 1 turns off minimum grouping digits.

For more control over grouping strategies, use NumberFormatter.

@param newValue the new value of minimum grouping digits.
@see getMinimumGroupingDigits
@draft ICU 64
```

<a id="sym-1824228"></a>

## DecimalFormat::isDecimalSeparatorAlwaysShown

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1700 · prototype

```
UBool DecimalFormat::isDecimalSeparatorAlwaysShown(void) const
```

Комментарий исходника

```
Allows you to get the behavior of the decimal separator with integers.
(The decimal separator will always appear with decimals.)

@return    TRUE if the decimal separator always appear with decimals.
Example: Decimal ON: 12345 -> 12345.; OFF: 12345 -> 12345
@stable ICU 2.0
```

<a id="sym-1824229"></a>

## DecimalFormat::setDecimalSeparatorAlwaysShown

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1710 · prototype

```
void DecimalFormat::setDecimalSeparatorAlwaysShown(UBool newValue)
```

Комментарий исходника

```
Allows you to set the behavior of the decimal separator with integers.
(The decimal separator will always appear with decimals.)

@param newValue    set TRUE if the decimal separator will always appear with decimals.
Example: Decimal ON: 12345 -> 12345.; OFF: 12345 -> 12345
@stable ICU 2.0
```

<a id="sym-1824230"></a>

## DecimalFormat::isDecimalPatternMatchRequired

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1718 · prototype

```
UBool DecimalFormat::isDecimalPatternMatchRequired(void) const
```

Комментарий исходника

```
Allows you to get the parse behavior of the pattern decimal mark.

@return    TRUE if input must contain a match to decimal mark in pattern
@stable ICU 54
```

<a id="sym-1824231"></a>

## DecimalFormat::setDecimalPatternMatchRequired

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1729 · prototype

```
void DecimalFormat::setDecimalPatternMatchRequired(UBool newValue)
```

Комментарий исходника

```
Allows you to set the parse behavior of the pattern decimal mark.

if TRUE, the input must have a decimal mark if one was specified in the pattern. When
FALSE the decimal mark may be omitted from the input.

@param newValue    set TRUE if input must contain a match to decimal mark in pattern
@stable ICU 54
```

<a id="sym-1824232"></a>

## DecimalFormat::isParseNoExponent

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1739 · prototype

```
UBool DecimalFormat::isParseNoExponent() const
```

Комментарий исходника

```
Returns whether to ignore exponents when parsing.

@return Whether to ignore exponents when parsing.
@see #setParseNoExponent
@draft ICU 64
```

<a id="sym-1824233"></a>

## DecimalFormat::setParseNoExponent

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1749 · prototype

```
void DecimalFormat::setParseNoExponent(UBool value)
```

Комментарий исходника

```
Specifies whether to stop parsing when an exponent separator is encountered. For
example, parses "123E4" to 123 (with parse position 3) instead of 1230000 (with parse position
5).

@param value true to prevent exponents from being parsed; false to allow them to be parsed.
@draft ICU 64
```

<a id="sym-1824234"></a>

## DecimalFormat::isParseCaseSensitive

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1758 · prototype

```
UBool DecimalFormat::isParseCaseSensitive() const
```

Комментарий исходника

```
Returns whether parsing is sensitive to case (lowercase/uppercase).

@return Whether parsing is case-sensitive.
@see #setParseCaseSensitive
@draft ICU 64
```

<a id="sym-1824235"></a>

## DecimalFormat::setParseCaseSensitive

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1771 · prototype

```
void DecimalFormat::setParseCaseSensitive(UBool value)
```

Комментарий исходника

```
Whether to pay attention to case when parsing; default is to ignore case (perform
case-folding). For example, "A" == "a" in case-insensitive but not case-sensitive mode.

Currency symbols are never case-folded. For example, "us$1.00" will not parse in case-insensitive
mode, even though "US$1.00" parses.

@param value true to enable case-sensitive parsing (the default); false to force
             case-sensitive parsing behavior.
@draft ICU 64
```

<a id="sym-1824236"></a>

## DecimalFormat::isFormatFailIfMoreThanMaxDigits

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1781 · prototype

```
UBool DecimalFormat::isFormatFailIfMoreThanMaxDigits() const
```

Комментарий исходника

```
Returns whether truncation of high-order integer digits should result in an error.
By default, setMaximumIntegerDigits truncates high-order digits silently.

@return Whether an error code is set if high-order digits are truncated.
@see setFormatFailIfMoreThanMaxDigits
@draft ICU 64
```

<a id="sym-1824237"></a>

## DecimalFormat::setFormatFailIfMoreThanMaxDigits

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1790 · prototype

```
void DecimalFormat::setFormatFailIfMoreThanMaxDigits(UBool value)
```

Комментарий исходника

```
Sets whether truncation of high-order integer digits should result in an error.
By default, setMaximumIntegerDigits truncates high-order digits silently.

@param value Whether to set an error code if high-order digits are truncated.
@draft ICU 64
```

<a id="sym-1824238"></a>

## DecimalFormat::toPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1804 · prototype

```
UnicodeString & DecimalFormat::toPattern(UnicodeString & result) const
```

Комментарий исходника

```
Synthesizes a pattern string that represents the current state
of this Format object.

@param result    Output param which will receive the pattern.
                 Previous contents are deleted.
@return          A reference to 'result'.
@see applyPattern
@stable ICU 2.0
```

<a id="sym-1824239"></a>

## DecimalFormat::toLocalizedPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1816 · prototype

```
UnicodeString & DecimalFormat::toLocalizedPattern(UnicodeString & result) const
```

Комментарий исходника

```
Synthesizes a localized pattern string that represents the current
state of this Format object.

@param result    Output param which will receive the localized pattern.
                 Previous contents are deleted.
@return          A reference to 'result'.
@see applyPattern
@stable ICU 2.0
```

<a id="sym-1824240"></a>

## DecimalFormat::applyPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1847 · prototype

```
void DecimalFormat::applyPattern(const UnicodeString & pattern,UParseError & parseError,UErrorCode & status)
```

Комментарий исходника

```
Apply the given pattern to this Format object.  A pattern is a
short-hand specification for the various formatting properties.
These properties can also be changed individually through the
various setter methods.
<P>
There is no limit to integer digits are set
by this routine, since that is the typical end-user desire;
use setMaximumInteger if you want to set a real value.
For negative numbers, use a second pattern, separated by a semicolon
<pre>
.      Example "#,#00.0#" -> 1,234.56
</pre>
This means a minimum of 2 integer digits, 1 fraction digit, and
a maximum of 2 fraction digits.
<pre>
.      Example: "#,#00.0#;(#,#00.0#)" for negatives in parantheses.
</pre>
In negative patterns, the minimum and maximum counts are ignored;
these are presumed to be set in the positive pattern.

@param pattern    The pattern to be applied.
@param parseError Struct to recieve information on position
                  of error if an error is encountered
@param status     Output param set to success/failure code on
                  exit. If the pattern is invalid, this will be
                  set to a failure result.
@stable ICU 2.0
```

<a id="sym-1824241"></a>

## DecimalFormat::applyPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1857 · prototype

```
void DecimalFormat::applyPattern(const UnicodeString & pattern,UErrorCode & status)
```

Комментарий исходника

```
Sets the pattern.
@param pattern   The pattern to be applied.
@param status    Output param set to success/failure code on
                 exit. If the pattern is invalid, this will be
                 set to a failure result.
@stable ICU 2.0
```

<a id="sym-1824242"></a>

## DecimalFormat::applyLocalizedPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1889 · prototype

```
void DecimalFormat::applyLocalizedPattern(const UnicodeString & pattern,UParseError & parseError,UErrorCode & status)
```

Комментарий исходника

```
Apply the given pattern to this Format object.  The pattern
is assumed to be in a localized notation. A pattern is a
short-hand specification for the various formatting properties.
These properties can also be changed individually through the
various setter methods.
<P>
There is no limit to integer digits are set
by this routine, since that is the typical end-user desire;
use setMaximumInteger if you want to set a real value.
For negative numbers, use a second pattern, separated by a semicolon
<pre>
.      Example "#,#00.0#" -> 1,234.56
</pre>
This means a minimum of 2 integer digits, 1 fraction digit, and
a maximum of 2 fraction digits.

Example: "#,#00.0#;(#,#00.0#)" for negatives in parantheses.

In negative patterns, the minimum and maximum counts are ignored;
these are presumed to be set in the positive pattern.

@param pattern   The localized pattern to be applied.
@param parseError Struct to recieve information on position
                  of error if an error is encountered
@param status    Output param set to success/failure code on
                 exit. If the pattern is invalid, this will be
                 set to a failure result.
@stable ICU 2.0
```

<a id="sym-1824243"></a>

## DecimalFormat::applyLocalizedPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1901 · prototype

```
void DecimalFormat::applyLocalizedPattern(const UnicodeString & pattern,UErrorCode & status)
```

Комментарий исходника

```
Apply the given pattern to this Format object.

@param pattern   The localized pattern to be applied.
@param status    Output param set to success/failure code on
                 exit. If the pattern is invalid, this will be
                 set to a failure result.
@stable ICU 2.0
```

<a id="sym-1824244"></a>

## DecimalFormat::setMaximumIntegerDigits

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1913 · prototype

```
void DecimalFormat::setMaximumIntegerDigits(int32_t newValue)
```

Комментарий исходника

```
Sets the maximum number of digits allowed in the integer portion of a
number. This override limits the integer digit count to 309.

@param newValue    the new value of the maximum number of digits
                     allowed in the integer portion of a number.
@see NumberFormat#setMaximumIntegerDigits
@stable ICU 2.0
```

<a id="sym-1824245"></a>

## DecimalFormat::setMinimumIntegerDigits

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1924 · prototype

```
void DecimalFormat::setMinimumIntegerDigits(int32_t newValue)
```

Комментарий исходника

```
Sets the minimum number of digits allowed in the integer portion of a
number. This override limits the integer digit count to 309.

@param newValue    the new value of the minimum number of digits
                     allowed in the integer portion of a number.
@see NumberFormat#setMinimumIntegerDigits
@stable ICU 2.0
```

<a id="sym-1824246"></a>

## DecimalFormat::setMaximumFractionDigits

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1935 · prototype

```
void DecimalFormat::setMaximumFractionDigits(int32_t newValue)
```

Комментарий исходника

```
Sets the maximum number of digits allowed in the fraction portion of a
number. This override limits the fraction digit count to 340.

@param newValue    the new value of the maximum number of digits
                   allowed in the fraction portion of a number.
@see NumberFormat#setMaximumFractionDigits
@stable ICU 2.0
```

<a id="sym-1824247"></a>

## DecimalFormat::setMinimumFractionDigits

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1946 · prototype

```
void DecimalFormat::setMinimumFractionDigits(int32_t newValue)
```

Комментарий исходника

```
Sets the minimum number of digits allowed in the fraction portion of a
number. This override limits the fraction digit count to 340.

@param newValue    the new value of the minimum number of digits
                   allowed in the fraction portion of a number.
@see NumberFormat#setMinimumFractionDigits
@stable ICU 2.0
```

<a id="sym-1824248"></a>

## DecimalFormat::getMinimumSignificantDigits

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1955 · prototype

```
int32_t DecimalFormat::getMinimumSignificantDigits() const
```

Комментарий исходника

```
Returns the minimum number of significant digits that will be
displayed. This value has no effect unless areSignificantDigitsUsed()
returns true.
@return the fewest significant digits that will be shown
@stable ICU 3.0
```

<a id="sym-1824249"></a>

## DecimalFormat::getMaximumSignificantDigits

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1964 · prototype

```
int32_t DecimalFormat::getMaximumSignificantDigits() const
```

Комментарий исходника

```
Returns the maximum number of significant digits that will be
displayed. This value has no effect unless areSignificantDigitsUsed()
returns true.
@return the most significant digits that will be shown
@stable ICU 3.0
```

<a id="sym-1824250"></a>

## DecimalFormat::setMinimumSignificantDigits

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1977 · prototype

```
void DecimalFormat::setMinimumSignificantDigits(int32_t min)
```

Комментарий исходника

```
Sets the minimum number of significant digits that will be
displayed.  If <code>min</code> is less than one then it is set
to one.  If the maximum significant digits count is less than
<code>min</code>, then it is set to <code>min</code>.
This function also enables the use of significant digits
by this formatter - areSignificantDigitsUsed() will return TRUE.
@see #areSignificantDigitsUsed
@param min the fewest significant digits to be shown
@stable ICU 3.0
```

<a id="sym-1824251"></a>

## DecimalFormat::setMaximumSignificantDigits

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1990 · prototype

```
void DecimalFormat::setMaximumSignificantDigits(int32_t max)
```

Комментарий исходника

```
Sets the maximum number of significant digits that will be
displayed.  If <code>max</code> is less than one then it is set
to one.  If the minimum significant digits count is greater
than <code>max</code>, then it is set to <code>max</code>.
This function also enables the use of significant digits
by this formatter - areSignificantDigitsUsed() will return TRUE.
@see #areSignificantDigitsUsed
@param max the most significant digits to be shown
@stable ICU 3.0
```

<a id="sym-1824252"></a>

## DecimalFormat::areSignificantDigitsUsed

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 1998 · prototype

```
UBool DecimalFormat::areSignificantDigitsUsed() const
```

Комментарий исходника

```
Returns true if significant digits are in use, or false if
integer and fraction digit counts are in use.
@return true if significant digits are in use
@stable ICU 3.0
```

<a id="sym-1824253"></a>

## DecimalFormat::setSignificantDigitsUsed

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 2007 · prototype

```
void DecimalFormat::setSignificantDigitsUsed(UBool useSignificantDigits)
```

Комментарий исходника

```
Sets whether significant digits are in use, or integer and
fraction digit counts are in use.
@param useSignificantDigits true to use significant digits, or
false to use integer and fraction digit counts
@stable ICU 3.0
```

<a id="sym-1824254"></a>

## DecimalFormat::setCurrency

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 2021 · prototype

```
void DecimalFormat::setCurrency(const char16_t * theCurrency,UErrorCode & ec)
```

Комментарий исходника

```
Sets the currency used to display currency
amounts.  This takes effect immediately, if this format is a
currency format.  If this format is not a currency format, then
the currency is used if and when this object becomes a
currency format through the application of a new pattern.
@param theCurrency a 3-letter ISO code indicating new currency
to use.  It need not be null-terminated.  May be the empty
string or NULL to indicate no currency.
@param ec input-output error code
@stable ICU 3.0
```

<a id="sym-1824255"></a>

## DecimalFormat::setCurrency

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 2028 · prototype

```
void DecimalFormat::setCurrency(const char16_t * theCurrency)
```

Комментарий исходника

```
Sets the currency used to display currency amounts.  See
setCurrency(const char16_t*, UErrorCode&).
@deprecated ICU 3.0. Use setCurrency(const char16_t*, UErrorCode&).
```

<a id="sym-1824256"></a>

## DecimalFormat::setCurrencyUsage

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 2038 · prototype

```
void DecimalFormat::setCurrencyUsage(UCurrencyUsage newUsage,UErrorCode * ec)
```

Комментарий исходника

```
Sets the `Currency Usage` object used to display currency.
This takes effect immediately, if this format is a
currency format.
@param newUsage new currency usage object to use.
@param ec input-output error code
@stable ICU 54
```

<a id="sym-1824257"></a>

## DecimalFormat::getCurrencyUsage

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 2044 · prototype

```
UCurrencyUsage DecimalFormat::getCurrencyUsage() const
```

Комментарий исходника

```
Returns the `Currency Usage` object used to display currency
@stable ICU 54
```

<a id="sym-1824258"></a>

## DecimalFormat::formatToDecimalQuantity

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 2053 · prototype

```
void DecimalFormat::formatToDecimalQuantity(double number,number::impl::DecimalQuantity & output,UErrorCode & status) const
```

Комментарий исходника

```
Format a number and save it into the given DecimalQuantity.
 Internal, not intended for public use.
 @internal
```

<a id="sym-1824259"></a>

## DecimalFormat::formatToDecimalQuantity

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 2062 · prototype

```
void DecimalFormat::formatToDecimalQuantity(const Formattable & number,number::impl::DecimalQuantity & output,UErrorCode & status) const
```

Комментарий исходника

```
Get a DecimalQuantity corresponding to a formattable as it would be
 formatted by this DecimalFormat.
 Internal, not intended for public use.
 @internal
```

<a id="sym-1824260"></a>

## DecimalFormat::toNumberFormatter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 2113 · prototype

```
const number::LocalizedNumberFormatter * DecimalFormat::toNumberFormatter(UErrorCode & status) const
```

Комментарий исходника

```
Converts this DecimalFormat to a (Localized)NumberFormatter. Starting
in ICU 60, NumberFormatter is the recommended way to format numbers.
You can use the returned LocalizedNumberFormatter to format numbers and
get a FormattedNumber, which contains a string as well as additional
annotations about the formatted value.

If a memory allocation failure occurs, the return value of this method
might be null. If you are concerned about correct recovery from
out-of-memory situations, use this pattern:

<pre>
FormattedNumber result;
if (auto* ptr = df->toNumberFormatter(status)) {
    result = ptr->formatDouble(123, status);
}
</pre>

If you are not concerned about out-of-memory situations, or if your
environment throws exceptions when memory allocation failure occurs,
you can chain the methods, like this:

<pre>
FormattedNumber result = df
    ->toNumberFormatter(status)
    ->formatDouble(123, status);
</pre>

NOTE: The returned LocalizedNumberFormatter is owned by this DecimalFormat.
If a non-const method is called on the DecimalFormat, or if the DecimalFormat
is deleted, the object becomes invalid. If you plan to keep the return value
beyond the lifetime of the DecimalFormat, copy it to a local variable:

<pre>
LocalizedNumberFormatter lnf;
if (auto* ptr = df->toNumberFormatter(status)) {
    lnf = *ptr;
}
</pre>

@param status Set on failure, like U_MEMORY_ALLOCATION_ERROR.
@return A pointer to an internal object, or nullptr on failure.
        Do not delete the return value!
@draft ICU 64
```

<a id="sym-1824261"></a>

## DecimalFormat::toNumberFormatter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 2129 · prototype

```
const number::LocalizedNumberFormatter & DecimalFormat::toNumberFormatter() const
```

Комментарий исходника

```
Deprecated: Like {@link #toNumberFormatter(UErrorCode&) const},
but does not take an error code.

The new signature should be used in case an error occurs while returning the
LocalizedNumberFormatter.

This old signature will be removed in ICU 65.

@return A reference to an internal object.
@deprecated ICU 64
```

<a id="sym-1824262"></a>

## DecimalFormat::getStaticClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 2143 · prototype

```
UClassID U_EXPORT2 DecimalFormat::getStaticClassID(void)
```

Комментарий исходника

```
Return the class ID for this class.  This is useful only for
comparing to a return value from getDynamicClassID().  For example:
<pre>
.      Base* polymorphic_pointer = createPolymorphicObject();
.      if (polymorphic_pointer->getDynamicClassID() ==
.          Derived::getStaticClassID()) ...
</pre>
@return          The class ID for all objects of this class.
@stable ICU 2.0
```

<a id="sym-1824263"></a>

## DecimalFormat::getDynamicClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 2156 · prototype

```
UClassID DecimalFormat::getDynamicClassID(void) const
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

<a id="sym-1824264"></a>

## DecimalFormat::touch

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 2161 · prototype

```
void DecimalFormat::touch(UErrorCode & status)
```

Комментарий исходника

```
Rebuilds the formatter object from the property bag.
```

<a id="sym-1824265"></a>

## DecimalFormat::touchNoError

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 2164 · prototype

```
void DecimalFormat::touchNoError()
```

Комментарий исходника

```
Rebuilds the formatter object, ignoring any error code.
```

<a id="sym-1824266"></a>

## DecimalFormat::setPropertiesFromPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 2177 · prototype

```
void DecimalFormat::setPropertiesFromPattern(const UnicodeString & pattern,int32_t ignoreRounding,UErrorCode & status)
```

Комментарий исходника

```
Updates the property bag with settings from the given pattern.

@param pattern The pattern string to parse.
@param ignoreRounding Whether to leave out rounding information (minFrac, maxFrac, and rounding
    increment) when parsing the pattern. This may be desirable if a custom rounding mode, such
    as CurrencyUsage, is to be used instead. One of {@link
    PatternStringParser#IGNORE_ROUNDING_ALWAYS}, {@link PatternStringParser#IGNORE_ROUNDING_IF_CURRENCY},
    or {@link PatternStringParser#IGNORE_ROUNDING_NEVER}.
@see PatternAndPropertyUtils#parseToExistingProperties
```

<a id="sym-1824267"></a>

## DecimalFormat::getParser

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 2180 · prototype

```
const numparse::impl::NumberParserImpl * DecimalFormat::getParser(UErrorCode & status) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1824268"></a>

## DecimalFormat::getCurrencyParser

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 2182 · prototype

```
const numparse::impl::NumberParserImpl * DecimalFormat::getCurrencyParser(UErrorCode & status) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1824269"></a>

## DecimalFormat::fieldPositionHelper

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 2184 · prototype

```
void DecimalFormat::fieldPositionHelper(const number::FormattedNumber & formatted,FieldPosition & fieldPosition,int32_t offset,UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824270"></a>

## DecimalFormat::fieldPositionIteratorHelper

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 2187 · prototype

```
void DecimalFormat::fieldPositionIteratorHelper(const number::FormattedNumber & formatted,FieldPositionIterator * fpi,int32_t offset,UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824271"></a>

## DecimalFormat::setupFastFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 2190 · prototype

```
void DecimalFormat::setupFastFormat()
```

Реализация для этой записи пока не установлена.

<a id="sym-1824272"></a>

## DecimalFormat::fastFormatDouble

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 2192 · prototype

```
bool DecimalFormat::fastFormatDouble(double input,UnicodeString & output) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1824273"></a>

## DecimalFormat::fastFormatInt64

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 2194 · prototype

```
bool DecimalFormat::fastFormatInt64(int64_t input,UnicodeString & output) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1824274"></a>

## DecimalFormat::doFastFormatInt32

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/decimfmt.h, строка 2196 · prototype

```
void DecimalFormat::doFastFormatInt32(int32_t input,bool isNegative,UnicodeString & output) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1824275"></a>

## U_FINAL::DateFormatSymbols

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 97 · prototype

```
U_FINAL::DateFormatSymbols(UErrorCode & status)
```

Комментарий исходника

```
Construct a DateFormatSymbols object by loading format data from
resources for the default locale, in the default calendar (Gregorian).
<P>
NOTE: This constructor will never fail; if it cannot get resource
data for the default locale, it will return a last-resort object
based on hard-coded strings.

@param status    Status code.  Failure
                 results if the resources for the default cannot be
                 found or cannot be loaded
@stable ICU 2.0
```

<a id="sym-1824276"></a>

## U_FINAL::DateFormatSymbols

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 109 · prototype

```
U_FINAL::DateFormatSymbols(const Locale & locale,UErrorCode & status)
```

Комментарий исходника

```
Construct a DateFormatSymbols object by loading format data from
resources for the given locale, in the default calendar (Gregorian).

@param locale    Locale to load format data from.
@param status    Status code.  Failure
                 results if the resources for the locale cannot be
                 found or cannot be loaded
@stable ICU 2.0
```

<a id="sym-1824277"></a>

## U_FINAL::DateFormatSymbols

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 129 · prototype

```
U_FINAL::DateFormatSymbols(const char * type,UErrorCode & status)
```

Комментарий исходника

```
Construct a DateFormatSymbols object by loading format data from
resources for the default locale, in the default calendar (Gregorian).
<P>
NOTE: This constructor will never fail; if it cannot get resource
data for the default locale, it will return a last-resort object
based on hard-coded strings.

@param type      Type of calendar (as returned by Calendar::getType).
                 Will be used to access the correct set of strings.
                 (NULL or empty string defaults to "gregorian".)
@param status    Status code.  Failure
                 results if the resources for the default cannot be
                 found or cannot be loaded
@internal
```

<a id="sym-1824278"></a>

## U_FINAL::DateFormatSymbols

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 144 · prototype

```
U_FINAL::DateFormatSymbols(const Locale & locale,const char * type,UErrorCode & status)
```

Комментарий исходника

```
Construct a DateFormatSymbols object by loading format data from
resources for the given locale, in the default calendar (Gregorian).

@param locale    Locale to load format data from.
@param type      Type of calendar (as returned by Calendar::getType).
                 Will be used to access the correct set of strings.
                 (NULL or empty string defaults to "gregorian".)
@param status    Status code.  Failure
                 results if the resources for the locale cannot be
                 found or cannot be loaded
@internal
```

<a id="sym-1824279"></a>

## U_FINAL::DateFormatSymbols

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 153 · prototype

```
U_FINAL::DateFormatSymbols(const DateFormatSymbols &)
```

Комментарий исходника

```
Copy constructor.
@stable ICU 2.0
```

<a id="sym-1824280"></a>

## U_FINAL::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 159 · prototype

```
DateFormatSymbols & U_FINAL::operator =(const DateFormatSymbols &)
```

Комментарий исходника

```
Assignment operator.
@stable ICU 2.0
```

<a id="sym-1824281"></a>

## U_FINAL::~DateFormatSymbols

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 166 · prototype

```
U_FINAL::~DateFormatSymbols()
```

Комментарий исходника

```
Destructor. This is nonvirtual because this class is not designed to be
subclassed.
@stable ICU 2.0
```

<a id="sym-1824282"></a>

## U_FINAL::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 175 · prototype

```
UBool U_FINAL::operator ==(const DateFormatSymbols & other) const
```

Комментарий исходника

```
Return true if another object is semantically equal to this one.

@param other    the DateFormatSymbols object to be compared with.
@return         true if other is semantically equal to this.
@stable ICU 2.0
```

<a id="sym-1824283"></a>

## U_FINAL::operator !=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 184 · function

```
UBool U_FINAL::operator !=(const DateFormatSymbols & other) const
```

AST · строки 184–184

```
184 Возвращает !operator==(other)
```

<a id="sym-1824284"></a>

## U_FINAL::getEras

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 193 · prototype

```
const UnicodeString * U_FINAL::getEras(int32_t & count) const
```

Комментарий исходника

```
Gets abbreviated era strings. For example: "AD" and "BC".

@param count    Filled in with length of the array.
@return         the era strings.
@stable ICU 2.0
```

<a id="sym-1824285"></a>

## U_FINAL::setEras

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 201 · prototype

```
void U_FINAL::setEras(const UnicodeString * eras,int32_t count)
```

Комментарий исходника

```
Sets abbreviated era strings. For example: "AD" and "BC".
@param eras  Array of era strings (DateFormatSymbols retains ownership.)
@param count Filled in with length of the array.
@stable ICU 2.0
```

<a id="sym-1824286"></a>

## U_FINAL::getEraNames

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 210 · prototype

```
const UnicodeString * U_FINAL::getEraNames(int32_t & count) const
```

Комментарий исходника

```
Gets era name strings. For example: "Anno Domini" and "Before Christ".

@param count    Filled in with length of the array.
@return         the era name strings.
@stable ICU 3.4
```

<a id="sym-1824287"></a>

## U_FINAL::setEraNames

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 218 · prototype

```
void U_FINAL::setEraNames(const UnicodeString * eraNames,int32_t count)
```

Комментарий исходника

```
Sets era name strings. For example: "Anno Domini" and "Before Christ".
@param eraNames  Array of era name strings (DateFormatSymbols retains ownership.)
@param count Filled in with length of the array.
@stable ICU 3.6
```

<a id="sym-1824288"></a>

## U_FINAL::getNarrowEras

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 227 · prototype

```
const UnicodeString * U_FINAL::getNarrowEras(int32_t & count) const
```

Комментарий исходника

```
Gets narrow era strings. For example: "A" and "B".

@param count    Filled in with length of the array.
@return         the narrow era strings.
@stable ICU 4.2
```

<a id="sym-1824289"></a>

## U_FINAL::setNarrowEras

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 235 · prototype

```
void U_FINAL::setNarrowEras(const UnicodeString * narrowEras,int32_t count)
```

Комментарий исходника

```
Sets narrow era strings. For example: "A" and "B".
@param narrowEras  Array of narrow era strings (DateFormatSymbols retains ownership.)
@param count Filled in with length of the array.
@stable ICU 4.2
```

<a id="sym-1824290"></a>

## U_FINAL::getMonths

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 243 · prototype

```
const UnicodeString * U_FINAL::getMonths(int32_t & count) const
```

Комментарий исходника

```
Gets month strings. For example: "January", "February", etc.
@param count Filled in with length of the array.
@return the month strings. (DateFormatSymbols retains ownership.)
@stable ICU 2.0
```

<a id="sym-1824291"></a>

## U_FINAL::setMonths

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 252 · prototype

```
void U_FINAL::setMonths(const UnicodeString * months,int32_t count)
```

Комментарий исходника

```
Sets month strings. For example: "January", "February", etc.

@param months    the new month strings. (not adopted; caller retains ownership)
@param count     Filled in with length of the array.
@stable ICU 2.0
```

<a id="sym-1824292"></a>

## U_FINAL::getShortMonths

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 261 · prototype

```
const UnicodeString * U_FINAL::getShortMonths(int32_t & count) const
```

Комментарий исходника

```
Gets short month strings. For example: "Jan", "Feb", etc.

@param count Filled in with length of the array.
@return the short month strings. (DateFormatSymbols retains ownership.)
@stable ICU 2.0
```

<a id="sym-1824293"></a>

## U_FINAL::setShortMonths

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 269 · prototype

```
void U_FINAL::setShortMonths(const UnicodeString * shortMonths,int32_t count)
```

Комментарий исходника

```
Sets short month strings. For example: "Jan", "Feb", etc.
@param count        Filled in with length of the array.
@param shortMonths  the new short month strings. (not adopted; caller retains ownership)
@stable ICU 2.0
```

<a id="sym-1824294"></a>

## U_FINAL::getMonths

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 317 · prototype

```
const UnicodeString * U_FINAL::getMonths(int32_t & count,DtContextType context,DtWidthType width) const
```

Комментарий исходника

```
Gets month strings by width and context. For example: "January", "February", etc.
@param count Filled in with length of the array.
@param context The formatting context, either FORMAT or STANDALONE
@param width   The width of returned strings, either WIDE, ABBREVIATED, or NARROW.
@return the month strings. (DateFormatSymbols retains ownership.)
@stable ICU 3.4
```

<a id="sym-1824295"></a>

## U_FINAL::setMonths

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 328 · prototype

```
void U_FINAL::setMonths(const UnicodeString * months,int32_t count,DtContextType context,DtWidthType width)
```

Комментарий исходника

```
Sets month strings by width and context. For example: "January", "February", etc.

@param months  The new month strings. (not adopted; caller retains ownership)
@param count   Filled in with length of the array.
@param context The formatting context, either FORMAT or STANDALONE
@param width   The width of returned strings, either WIDE, ABBREVIATED, or NARROW.
@stable ICU 3.6
```

<a id="sym-1824296"></a>

## U_FINAL::getWeekdays

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 336 · prototype

```
const UnicodeString * U_FINAL::getWeekdays(int32_t & count) const
```

Комментарий исходника

```
Gets wide weekday strings. For example: "Sunday", "Monday", etc.
@param count        Filled in with length of the array.
@return the weekday strings. (DateFormatSymbols retains ownership.)
@stable ICU 2.0
```

<a id="sym-1824297"></a>

## U_FINAL::setWeekdays

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 345 · prototype

```
void U_FINAL::setWeekdays(const UnicodeString * weekdays,int32_t count)
```

Комментарий исходника

```
Sets wide weekday strings. For example: "Sunday", "Monday", etc.
@param weekdays     the new weekday strings. (not adopted; caller retains ownership)
@param count        Filled in with length of the array.
@stable ICU 2.0
```

<a id="sym-1824298"></a>

## U_FINAL::getShortWeekdays

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 354 · prototype

```
const UnicodeString * U_FINAL::getShortWeekdays(int32_t & count) const
```

Комментарий исходника

```
Gets abbreviated weekday strings. For example: "Sun", "Mon", etc. (Note: The method name is
misleading; it does not get the CLDR-style "short" weekday strings, e.g. "Su", "Mo", etc.)
@param count        Filled in with length of the array.
@return             the abbreviated weekday strings. (DateFormatSymbols retains ownership.)
@stable ICU 2.0
```

<a id="sym-1824299"></a>

## U_FINAL::setShortWeekdays

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 363 · prototype

```
void U_FINAL::setShortWeekdays(const UnicodeString * abbrevWeekdays,int32_t count)
```

Комментарий исходника

```
Sets abbreviated weekday strings. For example: "Sun", "Mon", etc. (Note: The method name is
misleading; it does not set the CLDR-style "short" weekday strings, e.g. "Su", "Mo", etc.)
@param abbrevWeekdays  the new abbreviated weekday strings. (not adopted; caller retains ownership)
@param count           Filled in with length of the array.
@stable ICU 2.0
```

<a id="sym-1824300"></a>

## U_FINAL::getWeekdays

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 373 · prototype

```
const UnicodeString * U_FINAL::getWeekdays(int32_t & count,DtContextType context,DtWidthType width) const
```

Комментарий исходника

```
Gets weekday strings by width and context. For example: "Sunday", "Monday", etc.
@param count   Filled in with length of the array.
@param context The formatting context, either FORMAT or STANDALONE
@param width   The width of returned strings, either WIDE, ABBREVIATED, SHORT, or NARROW
@return the month strings. (DateFormatSymbols retains ownership.)
@stable ICU 3.4
```

<a id="sym-1824301"></a>

## U_FINAL::setWeekdays

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 383 · prototype

```
void U_FINAL::setWeekdays(const UnicodeString * weekdays,int32_t count,DtContextType context,DtWidthType width)
```

Комментарий исходника

```
Sets weekday strings by width and context. For example: "Sunday", "Monday", etc.
@param weekdays  The new weekday strings. (not adopted; caller retains ownership)
@param count     Filled in with length of the array.
@param context   The formatting context, either FORMAT or STANDALONE
@param width     The width of returned strings, either WIDE, ABBREVIATED, SHORT, or NARROW
@stable ICU 3.6
```

<a id="sym-1824302"></a>

## U_FINAL::getQuarters

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 394 · prototype

```
const UnicodeString * U_FINAL::getQuarters(int32_t & count,DtContextType context,DtWidthType width) const
```

Комментарий исходника

```
Gets quarter strings by width and context. For example: "1st Quarter", "2nd Quarter", etc.
@param count Filled in with length of the array.
@param context The formatting context, either FORMAT or STANDALONE
@param width   The width of returned strings, either WIDE or ABBREVIATED. There
               are no NARROW quarters.
@return the quarter strings. (DateFormatSymbols retains ownership.)
@stable ICU 3.6
```

<a id="sym-1824303"></a>

## U_FINAL::setQuarters

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 406 · prototype

```
void U_FINAL::setQuarters(const UnicodeString * quarters,int32_t count,DtContextType context,DtWidthType width)
```

Комментарий исходника

```
Sets quarter strings by width and context. For example: "1st Quarter", "2nd Quarter", etc.

@param quarters  The new quarter strings. (not adopted; caller retains ownership)
@param count   Filled in with length of the array.
@param context The formatting context, either FORMAT or STANDALONE
@param width   The width of returned strings, either WIDE or ABBREVIATED. There
               are no NARROW quarters.
@stable ICU 3.6
```

<a id="sym-1824304"></a>

## U_FINAL::getAmPmStrings

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 414 · prototype

```
const UnicodeString * U_FINAL::getAmPmStrings(int32_t & count) const
```

Комментарий исходника

```
Gets AM/PM strings. For example: "AM" and "PM".
@param count        Filled in with length of the array.
@return             the weekday strings. (DateFormatSymbols retains ownership.)
@stable ICU 2.0
```

<a id="sym-1824305"></a>

## U_FINAL::setAmPmStrings

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 422 · prototype

```
void U_FINAL::setAmPmStrings(const UnicodeString * ampms,int32_t count)
```

Комментарий исходника

```
Sets ampm strings. For example: "AM" and "PM".
@param ampms        the new ampm strings. (not adopted; caller retains ownership)
@param count        Filled in with length of the array.
@stable ICU 2.0
```

<a id="sym-1824306"></a>

## U_FINAL::getTimeSeparatorString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 444 · prototype

```
UnicodeString & U_FINAL::getTimeSeparatorString(UnicodeString & result) const
```

Комментарий исходника

```
Gets the time separator string. For example: ":".
@param result Output param which will receive the time separator string.
@return       A reference to 'result'.
@internal
```

<a id="sym-1824307"></a>

## U_FINAL::setTimeSeparatorString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 451 · prototype

```
void U_FINAL::setTimeSeparatorString(const UnicodeString & newTimeSeparator)
```

Комментарий исходника

```
Sets the time separator string. For example: ":".
@param newTimeSeparator the new time separator string.
@internal
```

<a id="sym-1824308"></a>

## U_FINAL::getYearNames

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 464 · prototype

```
const UnicodeString * U_FINAL::getYearNames(int32_t & count,DtContextType context,DtWidthType width) const
```

Комментарий исходника

```
Gets cyclic year name strings if the calendar has them, by width and context.
For example: "jia-zi", "yi-chou", etc.
@param count     Filled in with length of the array.
@param context   The usage context: FORMAT, STANDALONE.
@param width     The requested name width: WIDE, ABBREVIATED, NARROW.
@return          The year name strings (DateFormatSymbols retains ownership),
                 or null if they are not available for this calendar.
@stable ICU 54
```

<a id="sym-1824309"></a>

## U_FINAL::setYearNames

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 476 · prototype

```
void U_FINAL::setYearNames(const UnicodeString * yearNames,int32_t count,DtContextType context,DtWidthType width)
```

Комментарий исходника

```
Sets cyclic year name strings by width and context. For example: "jia-zi", "yi-chou", etc.

@param yearNames The new cyclic year name strings (not adopted; caller retains ownership).
@param count     The length of the array.
@param context   The usage context: FORMAT, STANDALONE (currently only FORMAT is supported).
@param width     The name width: WIDE, ABBREVIATED, NARROW (currently only ABBREVIATED is supported).
@stable ICU 54
```

<a id="sym-1824310"></a>

## U_FINAL::getZodiacNames

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 489 · prototype

```
const UnicodeString * U_FINAL::getZodiacNames(int32_t & count,DtContextType context,DtWidthType width) const
```

Комментарий исходника

```
Gets calendar zodiac name strings if the calendar has them, by width and context.
For example: "Rat", "Ox", "Tiger", etc.
@param count     Filled in with length of the array.
@param context   The usage context: FORMAT, STANDALONE.
@param width     The requested name width: WIDE, ABBREVIATED, NARROW.
@return          The zodiac name strings (DateFormatSymbols retains ownership),
                 or null if they are not available for this calendar.
@stable ICU 54
```

<a id="sym-1824311"></a>

## U_FINAL::setZodiacNames

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 501 · prototype

```
void U_FINAL::setZodiacNames(const UnicodeString * zodiacNames,int32_t count,DtContextType context,DtWidthType width)
```

Комментарий исходника

```
Sets calendar zodiac name strings by width and context. For example: "Rat", "Ox", "Tiger", etc.

@param zodiacNames The new zodiac name strings (not adopted; caller retains ownership).
@param count     The length of the array.
@param context   The usage context: FORMAT, STANDALONE (currently only FORMAT is supported).
@param width     The name width: WIDE, ABBREVIATED, NARROW (currently only ABBREVIATED is supported).
@stable ICU 54
```

<a id="sym-1824312"></a>

## U_FINAL::getLeapMonthPatterns

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 537 · prototype

```
const UnicodeString * U_FINAL::getLeapMonthPatterns(int32_t & count) const
```

Комментарий исходника

```
Somewhat temporary function for getting complete set of leap month patterns for all
contexts & widths, indexed by EMonthPatternType values. Returns NULL if calendar
does not have leap month patterns. Note, there is currently no setter for this.
Eventually we will add full support for different month pattern types (needed for
other calendars such as Hindu) at which point this approach will be replaced by a
more complete approach.
@param count        Filled in with length of the array (may be 0).
@return             The leap month patterns (DateFormatSymbols retains ownership).
                    May be NULL if there are no leap month patterns for this calendar.
@internal
```

<a id="sym-1824313"></a>

## U_FINAL::getZoneStrings

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 549 · prototype

```
const UnicodeString ** U_FINAL::getZoneStrings(int32_t & rowCount,int32_t & columnCount) const
```

Комментарий исходника

```
Gets timezone strings. These strings are stored in a 2-dimensional array.
@param rowCount      Output param to receive number of rows.
@param columnCount   Output param to receive number of columns.
@return              The timezone strings as a 2-d array. (DateFormatSymbols retains ownership.)
@deprecated ICU 3.6
```

<a id="sym-1824314"></a>

## U_FINAL::setZoneStrings

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 563 · prototype

```
void U_FINAL::setZoneStrings(const UnicodeString * const * strings,int32_t rowCount,int32_t columnCount)
```

Комментарий исходника

```
Sets timezone strings. These strings are stored in a 2-dimensional array.
<p><b>Note:</b> SimpleDateFormat no longer use the zone strings stored in
a DateFormatSymbols. Therefore, the time zone strings set by this mthod
have no effects in an instance of SimpleDateFormat for formatting time
zones.
@param strings       The timezone strings as a 2-d array to be copied. (not adopted; caller retains ownership)
@param rowCount      The number of rows (count of first index).
@param columnCount   The number of columns (count of second index).
@stable ICU 2.0
```

<a id="sym-1824315"></a>

## U_FINAL::getPatternUChars

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 570 · prototype

```
const char16_t * U_EXPORT2 U_FINAL::getPatternUChars(void)
```

Комментарий исходника

```
Get the non-localized date-time pattern characters.
@return    the non-localized date-time pattern characters
@stable ICU 2.0
```

<a id="sym-1824316"></a>

## U_FINAL::getLocalPatternChars

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 582 · prototype

```
UnicodeString & U_FINAL::getLocalPatternChars(UnicodeString & result) const
```

Комментарий исходника

```
Gets localized date-time pattern characters. For example: 'u', 't', etc.
<p>
Note: ICU no longer provides localized date-time pattern characters for a locale
starting ICU 3.8.  This method returns the non-localized date-time pattern
characters unless user defined localized data is set by setLocalPatternChars.
@param result    Output param which will receive the localized date-time pattern characters.
@return          A reference to 'result'.
@stable ICU 2.0
```

<a id="sym-1824317"></a>

## U_FINAL::setLocalPatternChars

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 590 · prototype

```
void U_FINAL::setLocalPatternChars(const UnicodeString & newLocalPatternChars)
```

Комментарий исходника

```
Sets localized date-time pattern characters. For example: 'u', 't', etc.
@param newLocalPatternChars the new localized date-time
pattern characters.
@stable ICU 2.0
```

<a id="sym-1824318"></a>

## U_FINAL::getLocale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 597 · prototype

```
Locale U_FINAL::getLocale(ULocDataLocaleType type,UErrorCode & status) const
```

Комментарий исходника

```
Returns the locale for this object. Two flavors are available:
valid and actual locale.
@stable ICU 2.8
```

<a id="sym-1824319"></a>

## U_FINAL::getDynamicClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 631 · prototype

```
UClassID U_FINAL::getDynamicClassID() const
```

Комментарий исходника

```
ICU "poor man's RTTI", returns a UClassID for the actual class.

@stable ICU 2.2
```

<a id="sym-1824320"></a>

## U_FINAL::getStaticClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 638 · prototype

```
UClassID U_EXPORT2 U_FINAL::getStaticClassID()
```

Комментарий исходника

```
ICU "poor man's RTTI", returns a UClassID for this class.

@stable ICU 2.2
```

<a id="sym-1824321"></a>

## U_FINAL::DateFormatSymbols

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 909 · prototype

```
U_FINAL::DateFormatSymbols()
```

Вхождение вызова · строки 909–909

```
909 В теле другой функции вызывается DateFormatSymbols(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1824322"></a>

## U_FINAL::initializeData

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 920 · prototype

```
void U_FINAL::initializeData(const Locale & locale,const char * type,UErrorCode & status,UBool useLastResortData=FALSE)
```

Комментарий исходника

```
Called by the constructors to actually load data from the resources

@param locale               The locale to get symbols for.
@param type                 Calendar Type (as from Calendar::getType())
@param status               Input/output parameter, set to success or
                            failure code upon return.
@param useLastResortData    determine if use last resort data
```

<a id="sym-1824323"></a>

## U_FINAL::assignArray

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 930 · prototype

```
void U_FINAL::assignArray(UnicodeString * & dstArray,int32_t & dstCount,const UnicodeString * srcArray,int32_t srcCount)
```

Комментарий исходника

```
Copy or alias an array in another object, as appropriate.

@param dstArray    the copy destination array.
@param dstCount    fill in with the lenth of 'dstArray'.
@param srcArray    the source array to be copied.
@param srcCount    the length of items to be copied from the 'srcArray'.
```

<a id="sym-1824324"></a>

## U_FINAL::arrayCompare

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 945 · prototype

```
UBool U_FINAL::arrayCompare(const UnicodeString * array1,const UnicodeString * array2,int32_t count)
```

Комментарий исходника

```
Return true if the given arrays' contents are equal, or if the arrays are
identical (pointers are equal).

@param array1   one array to be compared with.
@param array2   another array to be compared with.
@param count    the length of items to be copied.
@return         true if the given arrays' contents are equal, or if the arrays are
                identical (pointers are equal).
```

<a id="sym-1824325"></a>

## U_FINAL::createZoneStrings

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 954 · prototype

```
void U_FINAL::createZoneStrings(const UnicodeString * const * otherStrings)
```

Комментарий исходника

```
Create a copy, in fZoneStrings, of the given zone strings array. The
member variables fZoneStringsRowCount and fZoneStringsColCount should be
set already by the caller.
```

<a id="sym-1824326"></a>

## U_FINAL::dispose

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 959 · prototype

```
void U_FINAL::dispose(void)
```

Комментарий исходника

```
Delete all the storage owned by this object.
```

<a id="sym-1824327"></a>

## U_FINAL::copyData

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 965 · prototype

```
void U_FINAL::copyData(const DateFormatSymbols & other)
```

Комментарий исходника

```
Copy all of the other's data to this.
@param other the object to be copied.
```

<a id="sym-1824328"></a>

## U_FINAL::initZoneStringsArray

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 970 · prototype

```
void U_FINAL::initZoneStringsArray(void)
```

Комментарий исходника

```
Create zone strings array by locale if not yet available
```

<a id="sym-1824329"></a>

## U_FINAL::disposeZoneStrings

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 975 · prototype

```
void U_FINAL::disposeZoneStrings(void)
```

Комментарий исходника

```
Delete just the zone strings.
```

<a id="sym-1824330"></a>

## U_FINAL::getPatternCharIndex

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 981 · prototype

```
UDateFormatField U_EXPORT2 U_FINAL::getPatternCharIndex(char16_t c)
```

Комментарий исходника

```
Returns the date format field index of the pattern character c,
or UDAT_FIELD_COUNT if c is not a pattern character.
```

<a id="sym-1824331"></a>

## U_FINAL::isNumericField

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 986 · prototype

```
UBool U_EXPORT2 U_FINAL::isNumericField(UDateFormatField f,int32_t count)
```

Комментарий исходника

```
Returns TRUE if f (with its pattern character repeated count times) is a numeric field.
```

<a id="sym-1824332"></a>

## U_FINAL::isNumericPatternChar

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 991 · prototype

```
UBool U_EXPORT2 U_FINAL::isNumericPatternChar(char16_t c,int32_t count)
```

Комментарий исходника

```
Returns TRUE if c (repeated count times) is the pattern character for a numeric field.
```

<a id="sym-1824333"></a>

## U_FINAL::createForLocale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtfmtsym.h, строка 1005 · prototype

```
DateFormatSymbols * U_EXPORT2 U_FINAL::createForLocale(const Locale & locale,UErrorCode & status)
```

Комментарий исходника

```
Gets a DateFormatSymbols by locale.
Unlike the constructors which always use gregorian calendar, this
method uses the calendar in the locale. If the locale contains no
explicit calendar, this method uses the default calendar for that
locale.
@param locale the locale.
@param status error returned here.
@return the new DateFormatSymbols which the caller owns.
@internal For ICU use only.
```

<a id="sym-1824334"></a>

## DateInterval::DateInterval

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtintrv.h, строка 43 · prototype

```
DateInterval::DateInterval(UDate fromDate,UDate toDate)
```

Комментарий исходника

```
Construct a DateInterval given a from date and a to date.
@param fromDate  The from date in date interval.
@param toDate    The to date in date interval.
@stable ICU 4.0
```

<a id="sym-1824335"></a>

## DateInterval::~DateInterval

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtintrv.h, строка 49 · prototype

```
DateInterval::~DateInterval()
```

Комментарий исходника

```
destructor
@stable ICU 4.0
```

<a id="sym-1824336"></a>

## DateInterval::getFromDate

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtintrv.h, строка 56 · prototype

```
UDate DateInterval::getFromDate() const
```

[Разбор связанной реализации](symbols-1825.md#sym-1824346)

Комментарий исходника

```
Get the from date.
@return  the from date in dateInterval.
@stable ICU 4.0
```

<a id="sym-1824337"></a>

## DateInterval::getToDate

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtintrv.h, строка 63 · prototype

```
UDate DateInterval::getToDate() const
```

[Разбор связанной реализации](symbols-1825.md#sym-1824347)

Комментарий исходника

```
Get the to date.
@return  the to date in dateInterval.
@stable ICU 4.0
```

<a id="sym-1824338"></a>

## DateInterval::getStaticClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtintrv.h, строка 77 · prototype

```
UClassID U_EXPORT2 DateInterval::getStaticClassID(void)
```

Комментарий исходника

```
Return the class ID for this class. This is useful only for comparing to
a return value from getDynamicClassID(). For example:
<pre>
.   Base* polymorphic_pointer = createPolymorphicObject();
.   if (polymorphic_pointer->getDynamicClassID() ==
.       derived::getStaticClassID()) ...
</pre>
@return          The class ID for all objects of this class.
@stable ICU 4.0
```

<a id="sym-1824339"></a>

## DateInterval::getDynamicClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtintrv.h, строка 90 · prototype

```
UClassID DateInterval::getDynamicClassID(void) const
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
@stable ICU 4.0
```

<a id="sym-1824340"></a>

## DateInterval::DateInterval

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtintrv.h, строка 97 · prototype

```
DateInterval::DateInterval(const DateInterval & other)
```

Комментарий исходника

```
Copy constructor.
@stable ICU 4.0
```

<a id="sym-1824341"></a>

## DateInterval::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtintrv.h, строка 103 · prototype

```
DateInterval & DateInterval::operator =(const DateInterval &)
```

Комментарий исходника

```
Default assignment operator
@stable ICU 4.0
```

<a id="sym-1824342"></a>

## DateInterval::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtintrv.h, строка 110 · prototype

```
UBool DateInterval::operator ==(const DateInterval & other) const
```

Комментарий исходника

```
Equality operator.
@return TRUE if the two DateIntervals are the same
@stable ICU 4.0
```

<a id="sym-1824343"></a>

## DateInterval::operator !=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtintrv.h, строка 117 · prototype

```
UBool DateInterval::operator !=(const DateInterval & other) const
```

[Разбор связанной реализации](symbols-1825.md#sym-1824348)

Комментарий исходника

```
Non-equality operator
@return TRUE if the two DateIntervals are not the same
@stable ICU 4.0
```

<a id="sym-1824344"></a>

## DateInterval::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtintrv.h, строка 126 · prototype

```
DateInterval * DateInterval::clone() const
```

Комментарий исходника

```
clone this object. 
The caller owns the result and should delete it when done.
@return a cloned DateInterval
@stable ICU 4.0
```

<a id="sym-1824345"></a>

## DateInterval::DateInterval

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtintrv.h, строка 132 · prototype

```
DateInterval::DateInterval()
```

Комментарий исходника

```
Default constructor, not implemented.
```

<a id="sym-1824346"></a>

## DateInterval::getFromDate

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtintrv.h, строка 141 · function

```
UDate DateInterval::getFromDate() const
```

AST · строки 141–143

```
142 Возвращает fromDate
```

<a id="sym-1824347"></a>

## DateInterval::getToDate

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtintrv.h, строка 147 · function

```
UDate DateInterval::getToDate() const
```

AST · строки 147–149

```
148 Возвращает toDate
```

<a id="sym-1824348"></a>

## DateInterval::operator !=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtintrv.h, строка 153 · function

```
UBool DateInterval::operator !=(const DateInterval & other) const
```

AST · строки 153–155

```
154 Возвращает ( !operator==(other) )
```

<a id="sym-1824349"></a>

## FormattedDateInterval::FormattedDateInterval

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvfmt.h, строка 63 · function

```
FormattedDateInterval::FormattedDateInterval()
```

AST · строки 63–63

```
63 Инициализирует — : fData(nullptr), fErrorCode(U_INVALID_STATE_ERROR)
63 Пустое тело функции.
```

<a id="sym-1824350"></a>

## FormattedDateInterval::FormattedDateInterval

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvfmt.h, строка 78 · prototype

```
FormattedDateInterval::FormattedDateInterval(const FormattedDateInterval &)
```

Явное объявление · строки 78–78

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1824351"></a>

## FormattedDateInterval::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvfmt.h, строка 81 · prototype

```
FormattedDateInterval & FormattedDateInterval::operator =(const FormattedDateInterval &)
```

Явное объявление · строки 81–81

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1824352"></a>

## FormattedDateInterval::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvfmt.h, строка 87 · prototype

```
FormattedDateInterval & FormattedDateInterval::operator =(FormattedDateInterval && src)
```

Комментарий исходника

```
Move assignment: Leaves the source FormattedDateInterval in an undefined state.
@draft ICU 64
```

<a id="sym-1824353"></a>

## FormattedDateInterval::toString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvfmt.h, строка 90 · prototype

```
UnicodeString FormattedDateInterval::toString(UErrorCode & status) const
```

Комментарий исходника

```
@copydoc FormattedValue::toString()
```

<a id="sym-1824354"></a>

## FormattedDateInterval::toTempString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvfmt.h, строка 93 · prototype

```
UnicodeString FormattedDateInterval::toTempString(UErrorCode & status) const
```

Комментарий исходника

```
@copydoc FormattedValue::toTempString()
```

<a id="sym-1824355"></a>

## FormattedDateInterval::appendTo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvfmt.h, строка 96 · prototype

```
Appendable & FormattedDateInterval::appendTo(Appendable & appendable,UErrorCode & status) const
```

Комментарий исходника

```
@copydoc FormattedValue::appendTo()
```

<a id="sym-1824356"></a>

## FormattedDateInterval::nextPosition

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvfmt.h, строка 99 · prototype

```
UBool FormattedDateInterval::nextPosition(ConstrainedFieldPosition & cfpos,UErrorCode & status) const
```

Комментарий исходника

```
@copydoc FormattedValue::nextPosition()
```

<a id="sym-1824357"></a>

## FormattedDateInterval::FormattedDateInterval

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvfmt.h, строка 104 · function

```
FormattedDateInterval::FormattedDateInterval(FormattedDateIntervalData * results)
```

AST · строки 104–105

```
105 Инициализирует — : fData(results), fErrorCode(U_ZERO_ERROR)
105 Пустое тело функции.
```

<a id="sym-1824358"></a>

## FormattedDateInterval::FormattedDateInterval

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvfmt.h, строка 106 · function

```
FormattedDateInterval::FormattedDateInterval(UErrorCode errorCode)
```

AST · строки 106–107

```
107 Инициализирует — : fData(nullptr), fErrorCode(errorCode)
107 Пустое тело функции.
```

<a id="sym-1824359"></a>

## DateIntervalFormat::createInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvfmt.h, строка 314 · prototype

```
DateIntervalFormat * U_EXPORT2 DateIntervalFormat::createInstance(const UnicodeString & skeleton,UErrorCode & status)
```

Комментарий исходника

```
Construct a DateIntervalFormat from skeleton and  the default locale.

This is a convenient override of
createInstance(const UnicodeString& skeleton, const Locale& locale,
               UErrorCode&)
with the value of locale as default locale.

@param skeleton  the skeleton on which interval format based.
@param status    output param set to success/failure code on exit
@return          a date time interval formatter which the caller owns.
@stable ICU 4.0
```

<a id="sym-1824360"></a>

## DateIntervalFormat::createInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvfmt.h, строка 352 · prototype

```
DateIntervalFormat * U_EXPORT2 DateIntervalFormat::createInstance(const UnicodeString & skeleton,const Locale & locale,UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824361"></a>

## DateIntervalFormat::createInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvfmt.h, строка 372 · prototype

```
DateIntervalFormat * U_EXPORT2 DateIntervalFormat::createInstance(const UnicodeString & skeleton,const DateIntervalInfo & dtitvinf,UErrorCode & status)
```

Комментарий исходника

```
Construct a DateIntervalFormat from skeleton
 DateIntervalInfo, and default locale.

This is a convenient override of
createInstance(const UnicodeString& skeleton, const Locale& locale,
               const DateIntervalInfo& dtitvinf, UErrorCode&)
with the locale value as default locale.

@param skeleton  the skeleton on which interval format based.
@param dtitvinf  the DateIntervalInfo object.
@param status    output param set to success/failure code on exit
@return          a date time interval formatter which the caller owns.
@stable ICU 4.0
```

<a id="sym-1824362"></a>

## DateIntervalFormat::createInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvfmt.h, строка 417 · prototype

```
DateIntervalFormat * U_EXPORT2 DateIntervalFormat::createInstance(const UnicodeString & skeleton,const Locale & locale,const DateIntervalInfo & dtitvinf,UErrorCode & status)
```

Комментарий исходника

```
Construct a DateIntervalFormat from skeleton
a DateIntervalInfo, and the given locale.

<P>
In this factory method, user provides its own date interval pattern
information, instead of using those pre-defined data in resource file.
This factory method is for powerful users who want to provide their own
interval patterns.
<P>
There are pre-defined skeletons (defined in udate.h) having predefined
interval patterns in resource files.
Users are encouraged to use those macros.
For example:
DateIntervalFormat::createInstance(UDAT_MONTH_DAY, status)

The DateIntervalInfo provides the interval patterns.
and the DateIntervalInfo ownership remains to the caller.

User are encouraged to set default interval pattern in DateIntervalInfo
as well, if they want to set other interval patterns ( instead of
reading the interval patterns from resource files).
When the corresponding interval pattern for a largest calendar different
field is not found ( if user not set it ), interval format fallback to
the default interval pattern.
If user does not provide default interval pattern, it fallback to
"{date0} - {date1}"

@param skeleton  the skeleton on which interval format based.
@param locale    the given locale
@param dtitvinf  the DateIntervalInfo object.
@param status    output param set to success/failure code on exit
@return          a date time interval formatter which the caller owns.
@stable ICU 4.0
<p>
<h4>Sample code</h4>
\snippet samples/dtitvfmtsample/dtitvfmtsample.cpp dtitvfmtPreDefined1
\snippet samples/dtitvfmtsample/dtitvfmtsample.cpp dtitvfmtCustomized
<p>
```

<a id="sym-1824363"></a>

## DateIntervalFormat::~DateIntervalFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvfmt.h, строка 427 · prototype

```
DateIntervalFormat::~DateIntervalFormat()
```

Комментарий исходника

```
Destructor.
@stable ICU 4.0
```

<a id="sym-1824364"></a>

## DateIntervalFormat::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvfmt.h, строка 435 · prototype

```
Format * DateIntervalFormat::clone(void) const
```

Комментарий исходника

```
Clone this Format object polymorphically. The caller owns the result and
should delete it when done.
@return    A copy of the object.
@stable ICU 4.0
```

<a id="sym-1824365"></a>

## DateIntervalFormat::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvfmt.h, строка 444 · prototype

```
UBool DateIntervalFormat::operator ==(const Format & other) const
```

Комментарий исходника

```
Return true if the given Format objects are semantically equal. Objects
of different subclasses are considered unequal.
@param other    the object to be compared with.
@return         true if the given Format objects are semantically equal.
@stable ICU 4.0
```

<a id="sym-1824366"></a>

## DateIntervalFormat::operator !=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvfmt.h, строка 453 · prototype

```
UBool DateIntervalFormat::operator !=(const Format & other) const
```

[Разбор связанной реализации](symbols-1825.md#sym-1824402)

Комментарий исходника

```
Return true if the given Format objects are not semantically equal.
Objects of different subclasses are considered unequal.
@param other the object to be compared with.
@return      true if the given Format objects are not semantically equal.
@stable ICU 4.0
```

<a id="sym-1824367"></a>

## DateIntervalFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvfmt.h, строка 477 · prototype

```
UnicodeString & DateIntervalFormat::format(const Formattable & obj,UnicodeString & appendTo,FieldPosition & fieldPosition,UErrorCode & status) const
```

Комментарий исходника

```
Format an object to produce a string. This method handles Formattable
objects with a DateInterval type.
If a the Formattable object type is not a DateInterval,
then it returns a failing UErrorCode.

@param obj               The object to format.
                         Must be a DateInterval.
@param appendTo          Output parameter to receive result.
                         Result is appended to existing contents.
@param fieldPosition     On input: an alignment field, if desired.
                         On output: the offsets of the alignment field.
                         There may be multiple instances of a given field type
                         in an interval format; in this case the fieldPosition
                         offsets refer to the first instance.
@param status            Output param filled with success/failure status.
@return                  Reference to 'appendTo' parameter.
@stable ICU 4.0
```

<a id="sym-1824368"></a>

## DateIntervalFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvfmt.h, строка 499 · prototype

```
UnicodeString & DateIntervalFormat::format(const DateInterval * dtInterval,UnicodeString & appendTo,FieldPosition & fieldPosition,UErrorCode & status) const
```

Комментарий исходника

```
Format a DateInterval to produce a string.

@param dtInterval        DateInterval to be formatted.
@param appendTo          Output parameter to receive result.
                         Result is appended to existing contents.
@param fieldPosition     On input: an alignment field, if desired.
                         On output: the offsets of the alignment field.
                         There may be multiple instances of a given field type
                         in an interval format; in this case the fieldPosition
                         offsets refer to the first instance.
@param status            Output param filled with success/failure status.
@return                  Reference to 'appendTo' parameter.
@stable ICU 4.0
```

<a id="sym-1824369"></a>

## DateIntervalFormat::formatToValue

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvfmt.h, строка 515 · prototype

```
FormattedDateInterval DateIntervalFormat::formatToValue(const DateInterval & dtInterval,UErrorCode & status) const
```

Комментарий исходника

```
Format a DateInterval to produce a FormattedDateInterval.

The FormattedDateInterval exposes field information about the formatted string.

@param dtInterval        DateInterval to be formatted.
@param status            Set if an error occurs.
@return                  A FormattedDateInterval containing the format result.
@draft ICU 64
```

<a id="sym-1824370"></a>

## DateIntervalFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvfmt.h, строка 543 · prototype

```
UnicodeString & DateIntervalFormat::format(Calendar & fromCalendar,Calendar & toCalendar,UnicodeString & appendTo,FieldPosition & fieldPosition,UErrorCode & status) const
```

Комментарий исходника

```
Format 2 Calendars to produce a string.

Note: "fromCalendar" and "toCalendar" are not const,
since calendar is not const in  SimpleDateFormat::format(Calendar&),

@param fromCalendar      calendar set to the from date in date interval
                         to be formatted into date interval string
@param toCalendar        calendar set to the to date in date interval
                         to be formatted into date interval string
@param appendTo          Output parameter to receive result.
                         Result is appended to existing contents.
@param fieldPosition     On input: an alignment field, if desired.
                         On output: the offsets of the alignment field.
                         There may be multiple instances of a given field type
                         in an interval format; in this case the fieldPosition
                         offsets refer to the first instance.
@param status            Output param filled with success/failure status.
                         Caller needs to make sure it is SUCCESS
                         at the function entrance
@return                  Reference to 'appendTo' parameter.
@stable ICU 4.0
```

<a id="sym-1824371"></a>

## DateIntervalFormat::formatToValue

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvfmt.h, строка 566 · prototype

```
FormattedDateInterval DateIntervalFormat::formatToValue(Calendar & fromCalendar,Calendar & toCalendar,UErrorCode & status) const
```

Комментарий исходника

```
Format 2 Calendars to produce a FormattedDateInterval.

The FormattedDateInterval exposes field information about the formatted string.

Note: "fromCalendar" and "toCalendar" are not const,
since calendar is not const in  SimpleDateFormat::format(Calendar&),

@param fromCalendar      calendar set to the from date in date interval
                         to be formatted into date interval string
@param toCalendar        calendar set to the to date in date interval
                         to be formatted into date interval string
@param status            Set if an error occurs.
@return                  A FormattedDateInterval containing the format result.
@draft ICU 64
```

<a id="sym-1824372"></a>

## DateIntervalFormat::parseObject

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvfmt.h, строка 598 · prototype

```
void DateIntervalFormat::parseObject(const UnicodeString & source,Formattable & result,ParsePosition & parse_pos) const
```

Комментарий исходника

```
Date interval parsing is not supported. Please do not use.
<P>
This method should handle parsing of
date time interval strings into Formattable objects with
DateInterval type, which is a pair of UDate.
<P>
Before calling, set parse_pos.index to the offset you want to start
parsing at in the source. After calling, parse_pos.index is the end of
the text you parsed. If error occurs, index is unchanged.
<P>
When parsing, leading whitespace is discarded (with a successful parse),
while trailing whitespace is left as is.
<P>
See Format::parseObject() for more.

@param source    The string to be parsed into an object.
@param result    Formattable to be set to the parse result.
                 If parse fails, return contents are undefined.
@param parse_pos The position to start parsing at. Since no parsing
                 is supported, upon return this param is unchanged.
@return          A newly created Formattable* object, or NULL
                 on failure.  The caller owns this and should
                 delete it when done.
@internal ICU 4.0
```

<a id="sym-1824373"></a>

## DateIntervalFormat::getDateIntervalInfo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvfmt.h, строка 609 · prototype

```
const DateIntervalInfo * DateIntervalFormat::getDateIntervalInfo(void) const
```

Комментарий исходника

```
Gets the date time interval patterns.
@return the date time interval patterns associated with
this date interval formatter.
@stable ICU 4.0
```

<a id="sym-1824374"></a>

## DateIntervalFormat::setDateIntervalInfo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvfmt.h, строка 618 · prototype

```
void DateIntervalFormat::setDateIntervalInfo(const DateIntervalInfo & newIntervalPatterns,UErrorCode & status)
```

Комментарий исходника

```
Set the date time interval patterns.
@param newIntervalPatterns   the given interval patterns to copy.
@param status          output param set to success/failure code on exit
@stable ICU 4.0
```

<a id="sym-1824375"></a>

## DateIntervalFormat::getDateFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvfmt.h, строка 633 · prototype

```
const DateFormat * DateIntervalFormat::getDateFormat(void) const
```

Комментарий исходника

```
Gets the date formatter. The DateIntervalFormat instance continues to own
the returned DateFormatter object, and will use and possibly modify it
during format operations. In a multi-threaded environment, the returned
DateFormat can only be used if it is certain that no other threads are
concurrently using this DateIntervalFormatter, even for nominally const
functions.

@return the date formatter associated with this date interval formatter.
@stable ICU 4.0
```

<a id="sym-1824376"></a>

## DateIntervalFormat::getTimeZone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvfmt.h, строка 640 · prototype

```
const TimeZone & DateIntervalFormat::getTimeZone(void) const
```

Комментарий исходника

```
Returns a reference to the TimeZone used by this DateIntervalFormat's calendar.
@return the time zone associated with the calendar of DateIntervalFormat.
@stable ICU 4.8
```

<a id="sym-1824377"></a>

## DateIntervalFormat::adoptTimeZone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvfmt.h, строка 648 · prototype

```
void DateIntervalFormat::adoptTimeZone(TimeZone * zoneToAdopt)
```

Комментарий исходника

```
Sets the time zone for the calendar used by this DateIntervalFormat object. The
caller no longer owns the TimeZone object and should not delete it after this call.
@param zoneToAdopt the TimeZone to be adopted.
@stable ICU 4.8
```

<a id="sym-1824378"></a>

## DateIntervalFormat::setTimeZone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvfmt.h, строка 655 · prototype

```
void DateIntervalFormat::setTimeZone(const TimeZone & zone)
```

Комментарий исходника

```
Sets the time zone for the calendar used by this DateIntervalFormat object.
@param zone the new time zone.
@stable ICU 4.8
```

<a id="sym-1824379"></a>

## DateIntervalFormat::getStaticClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvfmt.h, строка 668 · prototype

```
UClassID U_EXPORT2 DateIntervalFormat::getStaticClassID(void)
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
@stable ICU 4.0
```

<a id="sym-1824380"></a>

## DateIntervalFormat::getDynamicClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvfmt.h, строка 681 · prototype

```
UClassID DateIntervalFormat::getDynamicClassID(void) const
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
@stable ICU 4.0
```

<a id="sym-1824381"></a>

## DateIntervalFormat::DateIntervalFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvfmt.h, строка 689 · prototype

```
DateIntervalFormat::DateIntervalFormat(const DateIntervalFormat &)
```

Комментарий исходника

```
Copy constructor.
@stable ICU 4.0
```

<a id="sym-1824382"></a>

## DateIntervalFormat::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvfmt.h, строка 695 · prototype

```
DateIntervalFormat & DateIntervalFormat::operator =(const DateIntervalFormat &)
```

Комментарий исходника

```
Assignment operator.
@stable ICU 4.0
```

<a id="sym-1824383"></a>

## DateIntervalFormat::DateIntervalFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvfmt.h, строка 736 · prototype

```
DateIntervalFormat::DateIntervalFormat()
```

Комментарий исходника

```
default constructor
@internal (private)
```

<a id="sym-1824384"></a>

## DateIntervalFormat::DateIntervalFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvfmt.h, строка 756 · prototype

```
DateIntervalFormat::DateIntervalFormat(const Locale & locale,DateIntervalInfo * dtItvInfo,const UnicodeString * skeleton,UErrorCode & status)
```

Комментарий исходника

```
Construct a DateIntervalFormat from DateFormat,
a DateIntervalInfo, and skeleton.
DateFormat provides the timezone, calendar,
full pattern, and date format symbols information.
It should be a SimpleDateFormat object which
has a pattern in it.
the DateIntervalInfo provides the interval patterns.

Note: the DateIntervalFormat takes ownership of both
DateFormat and DateIntervalInfo objects.
Caller should not delete them.

@param locale    the locale of this date interval formatter.
@param dtItvInfo the DateIntervalInfo object to be adopted.
@param skeleton  the skeleton of the date formatter
@param status    output param set to success/failure code on exit
```

<a id="sym-1824385"></a>

## DateIntervalFormat::create

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvfmt.h, строка 772 · prototype

```
DateIntervalFormat * U_EXPORT2 DateIntervalFormat::create(const Locale & locale,DateIntervalInfo * dtitvinf,const UnicodeString * skeleton,UErrorCode & status)
```

Комментарий исходника

```
Construct a DateIntervalFormat from DateFormat
and a DateIntervalInfo.

It is a wrapper of the constructor.

@param locale    the locale of this date interval formatter.
@param dtitvinf  the DateIntervalInfo object to be adopted.
@param skeleton  the skeleton of this formatter.
@param status    Output param set to success/failure code.
@return          a date time interval formatter which the caller owns.
```

<a id="sym-1824386"></a>

## DateIntervalFormat::fallbackFormatRange

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvfmt.h, строка 782 · prototype

```
void DateIntervalFormat::fallbackFormatRange(Calendar & fromCalendar,Calendar & toCalendar,UnicodeString & appendTo,int8_t & firstIndex,FieldPositionHandler & fphandler,UErrorCode & status) const
```

Комментарий исходника

```
Like fallbackFormat, but only formats the range part of the fallback.
```

<a id="sym-1824387"></a>

## DateIntervalFormat::fallbackFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvfmt.h, строка 812 · prototype

```
UnicodeString & DateIntervalFormat::fallbackFormat(Calendar & fromCalendar,Calendar & toCalendar,UBool fromToOnSameDay,UnicodeString & appendTo,int8_t & firstIndex,FieldPositionHandler & fphandler,UErrorCode & status) const
```

Комментарий исходника

```
Format 2 Calendars using fall-back interval pattern

The full pattern used in this fall-back format is the
full pattern of the date formatter.

gFormatterMutex must already be locked when calling this function.

@param fromCalendar      calendar set to the from date in date interval
                         to be formatted into date interval string
@param toCalendar        calendar set to the to date in date interval
                         to be formatted into date interval string
@param fromToOnSameDay   TRUE iff from and to dates are on the same day
                         (any difference is in ampm/hours or below)
@param appendTo          Output parameter to receive result.
                         Result is appended to existing contents.
@param firstIndex        See formatImpl for more information.
@param fphandler         See formatImpl for more information.
@param status            output param set to success/failure code on exit
@return                  Reference to 'appendTo' parameter.
@internal (private)
```

<a id="sym-1824388"></a>

## DateIntervalFormat::initializePattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvfmt.h, строка 856 · prototype

```
void DateIntervalFormat::initializePattern(UErrorCode & status)
```

Комментарий исходника

```
Initialize interval patterns locale to this formatter

This code is a bit complicated since
1. the interval patterns saved in resource bundle files are interval
   patterns based on date or time only.
   It does not have interval patterns based on both date and time.
   Interval patterns on both date and time are algorithm generated.

   For example, it has interval patterns on skeleton "dMy" and "hm",
   but it does not have interval patterns on skeleton "dMyhm".

   The rule to generate interval patterns for both date and time skeleton are
   1) when the year, month, or day differs, concatenate the two original
   expressions with a separator between,
   For example, interval pattern from "Jan 10, 2007 10:10 am"
   to "Jan 11, 2007 10:10am" is
   "Jan 10, 2007 10:10 am - Jan 11, 2007 10:10am"

   2) otherwise, present the date followed by the range expression
   for the time.
   For example, interval pattern from "Jan 10, 2007 10:10 am"
   to "Jan 10, 2007 11:10am" is
   "Jan 10, 2007 10:10 am - 11:10am"

2. even a pattern does not request a certain calendar field,
   the interval pattern needs to include such field if such fields are
   different between 2 dates.
   For example, a pattern/skeleton is "hm", but the interval pattern
   includes year, month, and date when year, month, and date differs.


@param status    output param set to success/failure code on exit
```

<a id="sym-1824389"></a>

## DateIntervalFormat::setFallbackPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvfmt.h, строка 867 · prototype

```
void DateIntervalFormat::setFallbackPattern(UCalendarDateFields field,const UnicodeString & skeleton,UErrorCode & status)
```

Комментарий исходника

```
Set fall back interval pattern given a calendar field,
a skeleton, and a date time pattern generator.
@param field      the largest different calendar field
@param skeleton   a skeleton
@param status     output param set to success/failure code on exit
```

<a id="sym-1824390"></a>

## DateIntervalFormat::getDateTimeSkeleton

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvfmt.h, строка 897 · prototype

```
void U_EXPORT2 DateIntervalFormat::getDateTimeSkeleton(const UnicodeString & skeleton,UnicodeString & date,UnicodeString & normalizedDate,UnicodeString & time,UnicodeString & normalizedTime)
```

Комментарий исходника

```
get separated date and time skeleton from a combined skeleton.

The difference between date skeleton and normalizedDateSkeleton are:
1. both 'y' and 'd' are appeared only once in normalizeDateSkeleton
2. 'E' and 'EE' are normalized into 'EEE'
3. 'MM' is normalized into 'M'

* the difference between time skeleton and normalizedTimeSkeleton are:
1. both 'H' and 'h' are normalized as 'h' in normalized time skeleton,
2. 'a' is omitted in normalized time skeleton.
3. there is only one appearance for 'h', 'm','v', 'z' in normalized time
   skeleton


 @param skeleton               given combined skeleton.
 @param date                   Output parameter for date only skeleton.
 @param normalizedDate         Output parameter for normalized date only

 @param time                   Output parameter for time only skeleton.
 @param normalizedTime         Output parameter for normalized time only
                               skeleton.
```

<a id="sym-1824391"></a>

## DateIntervalFormat::setSeparateDateTimePtn

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvfmt.h, строка 928 · prototype

```
UBool DateIntervalFormat::setSeparateDateTimePtn(const UnicodeString & dateSkeleton,const UnicodeString & timeSkeleton)
```

Комментарий исходника

```
Generate date or time interval pattern from resource,
and set them into the interval pattern locale to this formatter.

It needs to handle the following:
1. need to adjust field width.
   For example, the interval patterns saved in DateIntervalInfo
   includes "dMMMy", but not "dMMMMy".
   Need to get interval patterns for dMMMMy from dMMMy.
   Another example, the interval patterns saved in DateIntervalInfo
   includes "hmv", but not "hmz".
   Need to get interval patterns for "hmz' from 'hmv'

2. there might be no pattern for 'y' differ for skeleton "Md",
   in order to get interval patterns for 'y' differ,
   need to look for it from skeleton 'yMd'

@param dateSkeleton   normalized date skeleton
@param timeSkeleton   normalized time skeleton
@return               whether the resource is found for the skeleton.
                      TRUE if interval pattern found for the skeleton,
                      FALSE otherwise.
```

<a id="sym-1824392"></a>

## DateIntervalFormat::setIntervalPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvfmt.h, строка 957 · prototype

```
UBool DateIntervalFormat::setIntervalPattern(UCalendarDateFields field,const UnicodeString * skeleton,const UnicodeString * bestSkeleton,int8_t differenceInfo,UnicodeString * extendedSkeleton=NULL,UnicodeString * extendedBestSkeleton=NULL)
```

Комментарий исходника

```
Generate interval pattern from existing resource

It not only save the interval patterns,
but also return the extended skeleton and its best match skeleton.

@param field           largest different calendar field
@param skeleton        skeleton
@param bestSkeleton    the best match skeleton which has interval pattern
                       defined in resource
@param differenceInfo  the difference between skeleton and best skeleton
        0 means the best matched skeleton is the same as input skeleton
        1 means the fields are the same, but field width are different
        2 means the only difference between fields are v/z,
       -1 means there are other fields difference

@param extendedSkeleton      extended skeleton
@param extendedBestSkeleton  extended best match skeleton
@return                      whether the interval pattern is found
                             through extending skeleton or not.
                             TRUE if interval pattern is found by
                             extending skeleton, FALSE otherwise.
```

<a id="sym-1824393"></a>

## DateIntervalFormat::adjustFieldWidth

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvfmt.h, строка 992 · prototype

```
void U_EXPORT2 DateIntervalFormat::adjustFieldWidth(const UnicodeString & inputSkeleton,const UnicodeString & bestMatchSkeleton,const UnicodeString & bestMatchIntervalPattern,int8_t differenceInfo,UnicodeString & adjustedIntervalPattern)
```

Комментарий исходника

```
Adjust field width in best match interval pattern to match
the field width in input skeleton.

TODO (xji) make a general solution
The adjusting rule can be:
1. always adjust
2. never adjust
3. default adjust, which means adjust according to the following rules
3.1 always adjust string, such as MMM and MMMM
3.2 never adjust between string and numeric, such as MM and MMM
3.3 always adjust year
3.4 do not adjust 'd', 'h', or 'm' if h presents
3.5 do not adjust 'M' if it is numeric(?)

Since date interval format is well-formed format,
date and time skeletons are normalized previously,
till this stage, the adjust here is only "adjust strings, such as MMM
and MMMM, EEE and EEEE.

@param inputSkeleton            the input skeleton
@param bestMatchSkeleton        the best match skeleton
@param bestMatchIntervalPattern the best match interval pattern
@param differenceInfo           the difference between 2 skeletons
                                1 means only field width differs
                                2 means v/z exchange
@param adjustedIntervalPattern  adjusted interval pattern
```

<a id="sym-1824394"></a>

## DateIntervalFormat::concatSingleDate2TimeInterval

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvfmt.h, строка 1010 · prototype

```
void DateIntervalFormat::concatSingleDate2TimeInterval(UnicodeString & format,const UnicodeString & datePattern,UCalendarDateFields field,UErrorCode & status)
```

Комментарий исходника

```
Concat a single date pattern with a time interval pattern,
set it into the intervalPatterns, while field is time field.
This is used to handle time interval patterns on skeleton with
both time and date. Present the date followed by
the range expression for the time.
@param format         date and time format
@param datePattern    date pattern
@param field          time calendar field: AM_PM, HOUR, MINUTE
@param status         output param set to success/failure code on exit
```

<a id="sym-1824395"></a>

## DateIntervalFormat::fieldExistsInSkeleton

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvfmt.h, строка 1021 · prototype

```
UBool U_EXPORT2 DateIntervalFormat::fieldExistsInSkeleton(UCalendarDateFields field,const UnicodeString & skeleton)
```

Комментарий исходника

```
check whether a calendar field present in a skeleton.
@param field      calendar field need to check
@param skeleton   given skeleton on which to check the calendar field
@return           true if field present in a skeleton.
```

<a id="sym-1824396"></a>

## DateIntervalFormat::splitPatternInto2Part

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvfmt.h, строка 1030 · prototype

```
int32_t U_EXPORT2 DateIntervalFormat::splitPatternInto2Part(const UnicodeString & intervalPattern)
```

Комментарий исходника

```
Split interval patterns into 2 part.
@param intervalPattern  interval pattern
@return the index in interval pattern which split the pattern into 2 part
```

<a id="sym-1824397"></a>

## DateIntervalFormat::setIntervalPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvfmt.h, строка 1038 · prototype

```
void DateIntervalFormat::setIntervalPattern(UCalendarDateFields field,const UnicodeString & intervalPattern)
```

Комментарий исходника

```
Break interval patterns as 2 part and save them into pattern info.
@param field            calendar field
@param intervalPattern  interval pattern
```

<a id="sym-1824398"></a>

## DateIntervalFormat::setIntervalPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvfmt.h, строка 1048 · prototype

```
void DateIntervalFormat::setIntervalPattern(UCalendarDateFields field,const UnicodeString & intervalPattern,UBool laterDateFirst)
```

Комментарий исходника

```
Break interval patterns as 2 part and save them into pattern info.
@param field            calendar field
@param intervalPattern  interval pattern
@param laterDateFirst   whether later date appear first in interval pattern
```

<a id="sym-1824399"></a>

## DateIntervalFormat::setPatternInfo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvfmt.h, строка 1062 · prototype

```
void DateIntervalFormat::setPatternInfo(UCalendarDateFields field,const UnicodeString * firstPart,const UnicodeString * secondPart,UBool laterDateFirst)
```

Комментарий исходника

```
Set pattern information.

@param field            calendar field
@param firstPart        the first part in interval pattern
@param secondPart       the second part in interval pattern
@param laterDateFirst   whether the first date in intervalPattern
                        is earlier date or later date
```

<a id="sym-1824400"></a>

## DateIntervalFormat::formatImpl

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvfmt.h, строка 1092 · prototype

```
UnicodeString & DateIntervalFormat::formatImpl(Calendar & fromCalendar,Calendar & toCalendar,UnicodeString & appendTo,int8_t & firstIndex,FieldPositionHandler & fphandler,UErrorCode & status) const
```

Комментарий исходника

```
Format 2 Calendars to produce a string.
Implementation of the similar public format function.
Must be called with gFormatterMutex already locked.

Note: "fromCalendar" and "toCalendar" are not const,
since calendar is not const in  SimpleDateFormat::format(Calendar&),

@param fromCalendar      calendar set to the from date in date interval
                         to be formatted into date interval string
@param toCalendar        calendar set to the to date in date interval
                         to be formatted into date interval string
@param appendTo          Output parameter to receive result.
                         Result is appended to existing contents.
@param firstIndex        0 if the first output date is fromCalendar;
                         1 if it corresponds to toCalendar;
                         -1 if there is only one date printed.
@param fphandler         Handler for field position information.
                         The fields will be from the UDateFormatField enum.
@param status            Output param filled with success/failure status.
                         Caller needs to make sure it is SUCCESS
                         at the function entrance
@return                  Reference to 'appendTo' parameter.
@internal (private)
```

<a id="sym-1824401"></a>

## DateIntervalFormat::formatIntervalImpl

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvfmt.h, строка 1100 · prototype

```
UnicodeString & DateIntervalFormat::formatIntervalImpl(const DateInterval & dtInterval,UnicodeString & appendTo,int8_t & firstIndex,FieldPositionHandler & fphandler,UErrorCode & status) const
```

Комментарий исходника

```
Version of formatImpl for DateInterval.
```

<a id="sym-1824402"></a>

## DateIntervalFormat::operator !=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvfmt.h, строка 1146 · function

```
UBool DateIntervalFormat::operator !=(const Format & other) const
```

AST · строки 1146–1148

```
1147 Возвращает !operator==(other)
```

<a id="sym-1824403"></a>

## U_FINAL::DateIntervalInfo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvinf.h, строка 167 · prototype

```
U_FINAL::DateIntervalInfo(UErrorCode & status)
```

Комментарий исходника

```
Default constructor.
It does not initialize any interval patterns except
that it initialize default fall-back pattern as "{0} - {1}",
which can be reset by setFallbackIntervalPattern().
It should be followed by setFallbackIntervalPattern() and
setIntervalPattern(),
and is recommended to be used only for power users who
wants to create their own interval patterns and use them to create
date interval formatter.
@param status   output param set to success/failure code on exit
@internal ICU 4.0
```

<a id="sym-1824404"></a>

## U_FINAL::DateIntervalInfo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvinf.h, строка 177 · prototype

```
U_FINAL::DateIntervalInfo(const Locale & locale,UErrorCode & status)
```

Комментарий исходника

```
Construct DateIntervalInfo for the given locale,
@param locale  the interval patterns are loaded from the appropriate calendar
               data (specified calendar or default calendar) in this locale.
@param status  output param set to success/failure code on exit
@stable ICU 4.0
```

<a id="sym-1824405"></a>

## U_FINAL::DateIntervalInfo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvinf.h, строка 184 · prototype

```
U_FINAL::DateIntervalInfo(const DateIntervalInfo &)
```

Комментарий исходника

```
Copy constructor.
@stable ICU 4.0
```

<a id="sym-1824406"></a>

## U_FINAL::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvinf.h, строка 190 · prototype

```
DateIntervalInfo & U_FINAL::operator =(const DateIntervalInfo &)
```

Комментарий исходника

```
Assignment operator
@stable ICU 4.0
```

<a id="sym-1824407"></a>

## U_FINAL::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvinf.h, строка 198 · prototype

```
DateIntervalInfo * U_FINAL::clone(void) const
```

Комментарий исходника

```
Clone this object polymorphically.
The caller owns the result and should delete it when done.
@return   a copy of the object
@stable ICU 4.0
```

<a id="sym-1824408"></a>

## U_FINAL::~DateIntervalInfo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvinf.h, строка 205 · prototype

```
U_FINAL::~DateIntervalInfo()
```

Комментарий исходника

```
Destructor.
It is virtual to be safe, but it is not designed to be subclassed.
@stable ICU 4.0
```

<a id="sym-1824409"></a>

## U_FINAL::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvinf.h, строка 215 · prototype

```
UBool U_FINAL::operator ==(const DateIntervalInfo & other) const
```

Комментарий исходника

```
Return true if another object is semantically equal to this one.

@param other    the DateIntervalInfo object to be compared with.
@return         true if other is semantically equal to this.
@stable ICU 4.0
```

<a id="sym-1824410"></a>

## U_FINAL::operator !=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvinf.h, строка 224 · prototype

```
UBool U_FINAL::operator !=(const DateIntervalInfo & other) const
```

Комментарий исходника

```
Return true if another object is semantically unequal to this one.

@param other    the DateIntervalInfo object to be compared with.
@return         true if other is semantically unequal to this.
@stable ICU 4.0
```

<a id="sym-1824411"></a>

## U_FINAL::setIntervalPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvinf.h, строка 260 · prototype

```
void U_FINAL::setIntervalPattern(const UnicodeString & skeleton,UCalendarDateFields lrgDiffCalUnit,const UnicodeString & intervalPattern,UErrorCode & status)
```

Комментарий исходника

```
Provides a way for client to build interval patterns.
User could construct DateIntervalInfo by providing a list of skeletons
and their patterns.
<P>
For example:
<pre>
UErrorCode status = U_ZERO_ERROR;
DateIntervalInfo dIntervalInfo = new DateIntervalInfo();
dIntervalInfo->setFallbackIntervalPattern("{0} ~ {1}");
dIntervalInfo->setIntervalPattern("yMd", UCAL_YEAR, "'from' yyyy-M-d 'to' yyyy-M-d", status);
dIntervalInfo->setIntervalPattern("yMMMd", UCAL_MONTH, "'from' yyyy MMM d 'to' MMM d", status);
dIntervalInfo->setIntervalPattern("yMMMd", UCAL_DAY, "yyyy MMM d-d", status, status);
</pre>

Restriction:
Currently, users can only set interval patterns when the following
calendar fields are different: ERA, YEAR, MONTH, DATE,  DAY_OF_MONTH,
DAY_OF_WEEK, AM_PM,  HOUR, HOUR_OF_DAY, and MINUTE.
Interval patterns when other calendar fields are different are
not supported.

@param skeleton         the skeleton on which interval pattern based
@param lrgDiffCalUnit   the largest different calendar unit.
@param intervalPattern  the interval pattern on the largest different
                        calendar unit.
                        For example, if lrgDiffCalUnit is
                        "year", the interval pattern for en_US when year
                        is different could be "'from' yyyy 'to' yyyy".
@param status           output param set to success/failure code on exit
@stable ICU 4.0
```

<a id="sym-1824412"></a>

## U_FINAL::getIntervalPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvinf.h, строка 275 · prototype

```
UnicodeString & U_FINAL::getIntervalPattern(const UnicodeString & skeleton,UCalendarDateFields field,UnicodeString & result,UErrorCode & status) const
```

Комментарий исходника

```
Get the interval pattern given skeleton and
the largest different calendar field.
@param skeleton   the skeleton
@param field      the largest different calendar field
@param result     output param to receive the pattern
@param status     output param set to success/failure code on exit
@return a reference to 'result'
@stable ICU 4.0
```

<a id="sym-1824413"></a>

## U_FINAL::getFallbackIntervalPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvinf.h, строка 286 · prototype

```
UnicodeString & U_FINAL::getFallbackIntervalPattern(UnicodeString & result) const
```

Комментарий исходника

```
Get the fallback interval pattern.
@param  result   output param to receive the pattern
@return a reference to 'result'
@stable ICU 4.0
```

<a id="sym-1824414"></a>

## U_FINAL::setFallbackIntervalPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvinf.h, строка 302 · prototype

```
void U_FINAL::setFallbackIntervalPattern(const UnicodeString & fallbackPattern,UErrorCode & status)
```

Комментарий исходника

```
Re-set the fallback interval pattern.

In construction, default fallback pattern is set as "{0} - {1}".
And constructor taking locale as parameter will set the
fallback pattern as what defined in the locale resource file.

This method provides a way for user to replace the fallback pattern.

@param fallbackPattern  fall-back interval pattern.
@param status           output param set to success/failure code on exit
@stable ICU 4.0
```

<a id="sym-1824415"></a>

## U_FINAL::getDefaultOrder

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvinf.h, строка 312 · prototype

```
UBool U_FINAL::getDefaultOrder() const
```

Комментарий исходника

```
Get default order -- whether the first date in pattern is later date
or not.
return default date ordering in interval pattern. TRUE if the first date
       in pattern is later date, FALSE otherwise.
@stable ICU 4.0
```

<a id="sym-1824416"></a>

## U_FINAL::getDynamicClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvinf.h, строка 320 · prototype

```
UClassID U_FINAL::getDynamicClassID() const
```

Комментарий исходника

```
ICU "poor man's RTTI", returns a UClassID for the actual class.

@stable ICU 4.0
```

<a id="sym-1824417"></a>

## U_FINAL::getStaticClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvinf.h, строка 327 · prototype

```
UClassID U_EXPORT2 U_FINAL::getStaticClassID()
```

Комментарий исходника

```
ICU "poor man's RTTI", returns a UClassID for this class.

@stable ICU 4.0
```

<a id="sym-1824418"></a>

## U_FINAL::initializeData

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvinf.h, строка 381 · prototype

```
void U_FINAL::initializeData(const Locale & locale,UErrorCode & status)
```

Комментарий исходника

```
Initialize the DateIntervalInfo from locale
@param locale   the given locale.
@param status   output param set to success/failure code on exit
```

<a id="sym-1824419"></a>

## U_FINAL::setIntervalPatternInternally

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvinf.h, строка 394 · prototype

```
void U_FINAL::setIntervalPatternInternally(const UnicodeString & skeleton,UCalendarDateFields lrgDiffCalUnit,const UnicodeString & intervalPattern,UErrorCode & status)
```

Комментарий исходника

```
Set Interval pattern.

It sets interval pattern into the hash map.

@param skeleton         skeleton on which the interval pattern based
@param lrgDiffCalUnit   the largest different calendar unit.
@param intervalPattern  the interval pattern on the largest different
                        calendar unit.
@param status           output param set to success/failure code on exit
```

<a id="sym-1824420"></a>

## U_FINAL::getBestSkeleton

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvinf.h, строка 418 · prototype

```
const UnicodeString * U_FINAL::getBestSkeleton(const UnicodeString & skeleton,int8_t & bestMatchDistanceInfo) const
```

Комментарий исходника

```
given an input skeleton, get the best match skeleton
which has pre-defined interval pattern in resource file.
Also return the difference between the input skeleton
and the best match skeleton.

TODO (xji): set field weight or
            isolate the funtionality in DateTimePatternGenerator
@param  skeleton               input skeleton
@param  bestMatchDistanceInfo  the difference between input skeleton
                               and best match skeleton.
        0, if there is exact match for input skeleton
        1, if there is only field width difference between
           the best match and the input skeleton
        2, the only field difference is 'v' and 'z'
       -1, if there is calendar field difference between
           the best match and the input skeleton
@return                        best match skeleton
```

<a id="sym-1824421"></a>

## U_FINAL::parseSkeleton

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvinf.h, строка 429 · prototype

```
void U_EXPORT2 U_FINAL::parseSkeleton(const UnicodeString & skeleton,int32_t * skeletonFieldWidth)
```

Комментарий исходника

```
Parse skeleton, save each field's width.
It is used for looking for best match skeleton,
and adjust pattern field width.
@param skeleton            skeleton to be parsed
@param skeletonFieldWidth  parsed skeleton field width
```

<a id="sym-1824422"></a>

## U_FINAL::stringNumeric

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvinf.h, строка 444 · prototype

```
UBool U_EXPORT2 U_FINAL::stringNumeric(int32_t fieldWidth,int32_t anotherFieldWidth,char patternLetter)
```

Комментарий исходника

```
Check whether one field width is numeric while the other is string.

TODO (xji): make it general

@param fieldWidth          one field width
@param anotherFieldWidth   another field width
@param patternLetter       pattern letter char
@return true if one field width is numeric and the other is string,
        false otherwise.
```

<a id="sym-1824423"></a>

## U_FINAL::calendarFieldToIntervalIndex

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvinf.h, строка 462 · prototype

```
IntervalPatternIndex U_EXPORT2 U_FINAL::calendarFieldToIntervalIndex(UCalendarDateFields field,UErrorCode & status)
```

Комментарий исходника

```
Convert calendar field to the interval pattern index in
hash table.

Since we only support the following calendar fields:
ERA, YEAR, MONTH, DATE,  DAY_OF_MONTH, DAY_OF_WEEK,
AM_PM,  HOUR, HOUR_OF_DAY, and MINUTE,
We reserve only 4 interval patterns for a skeleton.

@param field    calendar field
@param status   output param set to success/failure code on exit
@return  interval pattern index in hash table
```

<a id="sym-1824424"></a>

## U_FINAL::deleteHash

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvinf.h, строка 472 · prototype

```
void U_FINAL::deleteHash(Hashtable * hTable)
```

Комментарий исходника

```
delete hash table (of type fIntervalPatterns).

@param hTable  hash table to be deleted
```

<a id="sym-1824425"></a>

## U_FINAL::initHash

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvinf.h, строка 481 · prototype

```
Hashtable * U_FINAL::initHash(UErrorCode & status)
```

Комментарий исходника

```
initialize hash table (of type fIntervalPatterns).

@param status   output param set to success/failure code on exit
@return         hash table initialized
```

<a id="sym-1824426"></a>

## U_FINAL::copyHash

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvinf.h, строка 492 · prototype

```
void U_FINAL::copyHash(const Hashtable * source,Hashtable * target,UErrorCode & status)
```

Комментарий исходника

```
copy hash table (of type fIntervalPatterns).

@param source   the source to copy from
@param target   the target to copy to
@param status   output param set to success/failure code on exit
```

<a id="sym-1824427"></a>

## DateIntervalInfo::operator !=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtitvinf.h, строка 509 · function

```
UBool DateIntervalInfo::operator !=(const DateIntervalInfo & other) const
```

AST · строки 509–511

```
510 Возвращает !operator==(other)
```

<a id="sym-1824428"></a>

## DateTimePatternGenerator::createInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 62 · prototype

```
DateTimePatternGenerator * U_EXPORT2 DateTimePatternGenerator::createInstance(UErrorCode & status)
```

Комментарий исходника

```
Construct a flexible generator according to default locale.
@param status  Output param set to success/failure code on exit,
              which must not indicate a failure before the function call.
@stable ICU 3.8
```

<a id="sym-1824429"></a>

## DateTimePatternGenerator::createInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 71 · prototype

```
DateTimePatternGenerator * U_EXPORT2 DateTimePatternGenerator::createInstance(const Locale & uLocale,UErrorCode & status)
```

Комментарий исходника

```
Construct a flexible generator according to data for a given locale.
@param uLocale
@param status  Output param set to success/failure code on exit,
              which must not indicate a failure before the function call.
@stable ICU 3.8
```

<a id="sym-1824430"></a>

## DateTimePatternGenerator::internalMakeInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 80 · prototype

```
DateTimePatternGenerator * U_EXPORT2 DateTimePatternGenerator::internalMakeInstance(const Locale & uLocale,UErrorCode & status)
```

Комментарий исходника

```
For ICU use only

@internal
```

<a id="sym-1824431"></a>

## DateTimePatternGenerator::createEmptyInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 90 · prototype

```
DateTimePatternGenerator * U_EXPORT2 DateTimePatternGenerator::createEmptyInstance(UErrorCode & status)
```

Комментарий исходника

```
Create an empty generator, to be constructed with addPattern(...) etc.
@param status  Output param set to success/failure code on exit,
              which must not indicate a failure before the function call.
@stable ICU 3.8
```

<a id="sym-1824432"></a>

## DateTimePatternGenerator::~DateTimePatternGenerator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 96 · prototype

```
DateTimePatternGenerator::~DateTimePatternGenerator()
```

Комментарий исходника

```
Destructor.
@stable ICU 3.8
```

<a id="sym-1824433"></a>

## DateTimePatternGenerator::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 103 · prototype

```
DateTimePatternGenerator * DateTimePatternGenerator::clone() const
```

Комментарий исходника

```
Clone DateTimePatternGenerator object. Clients are responsible for
deleting the DateTimePatternGenerator object cloned.
@stable ICU 3.8
```

<a id="sym-1824434"></a>

## DateTimePatternGenerator::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 112 · prototype

```
UBool DateTimePatternGenerator::operator ==(const DateTimePatternGenerator & other) const
```

Комментарий исходника

```
Return true if another object is semantically equal to this one.

@param other    the DateTimePatternGenerator object to be compared with.
@return         true if other is semantically equal to this.
@stable ICU 3.8
```

<a id="sym-1824435"></a>

## DateTimePatternGenerator::operator !=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 121 · prototype

```
UBool DateTimePatternGenerator::operator !=(const DateTimePatternGenerator & other) const
```

Комментарий исходника

```
Return true if another object is semantically unequal to this one.

@param other    the DateTimePatternGenerator object to be compared with.
@return         true if other is semantically unequal to this.
@stable ICU 3.8
```

<a id="sym-1824436"></a>

## DateTimePatternGenerator::staticGetSkeleton

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 133 · prototype

```
UnicodeString DateTimePatternGenerator::staticGetSkeleton(const UnicodeString & pattern,UErrorCode & status)
```

Комментарий исходника

```
Utility to return a unique skeleton from a given pattern. For example,
both "MMM-dd" and "dd/MMM" produce the skeleton "MMMdd".

@param pattern   Input pattern, such as "dd/MMM"
@param status  Output param set to success/failure code on exit,
                 which must not indicate a failure before the function call.
@return skeleton such as "MMMdd"
@stable ICU 56
```

<a id="sym-1824437"></a>

## DateTimePatternGenerator::getSkeleton

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 147 · prototype

```
UnicodeString DateTimePatternGenerator::getSkeleton(const UnicodeString & pattern,UErrorCode & status)
```

Комментарий исходника

```
Utility to return a unique skeleton from a given pattern. For example,
both "MMM-dd" and "dd/MMM" produce the skeleton "MMMdd".
getSkeleton() works exactly like staticGetSkeleton().
Use staticGetSkeleton() instead of getSkeleton().

@param pattern   Input pattern, such as "dd/MMM"
@param status  Output param set to success/failure code on exit,
                 which must not indicate a failure before the function call.
@return skeleton such as "MMMdd"
@stable ICU 3.8
```

<a id="sym-1824438"></a>

## DateTimePatternGenerator::staticGetBaseSkeleton

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 167 · prototype

```
UnicodeString DateTimePatternGenerator::staticGetBaseSkeleton(const UnicodeString & pattern,UErrorCode & status)
```

Комментарий исходника

```
Utility to return a unique base skeleton from a given pattern. This is
the same as the skeleton, except that differences in length are minimized
so as to only preserve the difference between string and numeric form. So
for example, both "MMM-dd" and "d/MMM" produce the skeleton "MMMd"
(notice the single d).

@param pattern  Input pattern, such as "dd/MMM"
@param status  Output param set to success/failure code on exit,
              which must not indicate a failure before the function call.
@return base skeleton, such as "MMMd"
@stable ICU 56
```

<a id="sym-1824439"></a>

## DateTimePatternGenerator::getBaseSkeleton

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 184 · prototype

```
UnicodeString DateTimePatternGenerator::getBaseSkeleton(const UnicodeString & pattern,UErrorCode & status)
```

Комментарий исходника

```
Utility to return a unique base skeleton from a given pattern. This is
the same as the skeleton, except that differences in length are minimized
so as to only preserve the difference between string and numeric form. So
for example, both "MMM-dd" and "d/MMM" produce the skeleton "MMMd"
(notice the single d).
getBaseSkeleton() works exactly like staticGetBaseSkeleton().
Use staticGetBaseSkeleton() instead of getBaseSkeleton().

@param pattern  Input pattern, such as "dd/MMM"
@param status  Output param set to success/failure code on exit,
              which must not indicate a failure before the function call.
@return base skeleton, such as "MMMd"
@stable ICU 3.8
```

<a id="sym-1824440"></a>

## DateTimePatternGenerator::addPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 216 · prototype

```
UDateTimePatternConflict DateTimePatternGenerator::addPattern(const UnicodeString & pattern,UBool override,UnicodeString & conflictingPattern,UErrorCode & status)
```

Комментарий исходника

```
Adds a pattern to the generator. If the pattern has the same skeleton as
an existing pattern, and the override parameter is set, then the previous
value is overriden. Otherwise, the previous value is retained. In either
case, the conflicting status is set and previous vale is stored in
conflicting pattern.
<p>
Note that single-field patterns (like "MMM") are automatically added, and
don't need to be added explicitly!

@param pattern   Input pattern, such as "dd/MMM"
@param override  When existing values are to be overridden use true,
                  otherwise use false.
@param conflictingPattern  Previous pattern with the same skeleton.
@param status  Output param set to success/failure code on exit,
              which must not indicate a failure before the function call.
@return conflicting status.  The value could be UDATPG_NO_CONFLICT,
                            UDATPG_BASE_CONFLICT or UDATPG_CONFLICT.
@stable ICU 3.8
<p>
<h4>Sample code</h4>
\snippet samples/dtptngsample/dtptngsample.cpp getBestPatternExample1
\snippet samples/dtptngsample/dtptngsample.cpp addPatternExample
<p>
```

<a id="sym-1824441"></a>

## DateTimePatternGenerator::setAppendItemFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 239 · prototype

```
void DateTimePatternGenerator::setAppendItemFormat(UDateTimePatternField field,const UnicodeString & value)
```

Комментарий исходника

```
An AppendItem format is a pattern used to append a field if there is no
good match. For example, suppose that the input skeleton is "GyyyyMMMd",
and there is no matching pattern internally, but there is a pattern
matching "yyyyMMMd", say "d-MM-yyyy". Then that pattern is used, plus the
G. The way these two are conjoined is by using the AppendItemFormat for G
(era). So if that value is, say "{0}, {1}" then the final resulting
pattern is "d-MM-yyyy, G".
<p>
There are actually three available variables: {0} is the pattern so far,
{1} is the element we are adding, and {2} is the name of the element.
<p>
This reflects the way that the CLDR data is organized.

@param field  such as UDATPG_ERA_FIELD.
@param value  pattern, such as "{0}, {1}"
@stable ICU 3.8
```

<a id="sym-1824442"></a>

## DateTimePatternGenerator::getAppendItemFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 249 · prototype

```
const UnicodeString & DateTimePatternGenerator::getAppendItemFormat(UDateTimePatternField field) const
```

Комментарий исходника

```
Getter corresponding to setAppendItemFormat. Values below 0 or at or
above UDATPG_FIELD_COUNT are illegal arguments.

@param  field  such as UDATPG_ERA_FIELD.
@return append pattern for field
@stable ICU 3.8
```

<a id="sym-1824443"></a>

## DateTimePatternGenerator::setAppendItemName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 262 · prototype

```
void DateTimePatternGenerator::setAppendItemName(UDateTimePatternField field,const UnicodeString & value)
```

Комментарий исходника

```
Sets the names of field, eg "era" in English for ERA. These are only
used if the corresponding AppendItemFormat is used, and if it contains a
{2} variable.
<p>
This reflects the way that the CLDR data is organized.

@param field   such as UDATPG_ERA_FIELD.
@param value   name of the field
@stable ICU 3.8
```

<a id="sym-1824444"></a>

## DateTimePatternGenerator::getAppendItemName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 274 · prototype

```
const UnicodeString & DateTimePatternGenerator::getAppendItemName(UDateTimePatternField field) const
```

Комментарий исходника

```
Getter corresponding to setAppendItemNames. Values below 0 or at or above
UDATPG_FIELD_COUNT are illegal arguments. Note: The more general method
for getting date/time field display names is getFieldDisplayName.

@param field  such as UDATPG_ERA_FIELD.
@return name for field
@see getFieldDisplayName
@stable ICU 3.8
```

<a id="sym-1824445"></a>

## DateTimePatternGenerator::getFieldDisplayName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 285 · prototype

```
UnicodeString DateTimePatternGenerator::getFieldDisplayName(UDateTimePatternField field,UDateTimePGDisplayWidth width) const
```

Комментарий исходника

```
The general interface to get a display name for a particular date/time field,
in one of several possible display widths.

@param field  The desired UDateTimePatternField, such as UDATPG_ERA_FIELD.
@param width  The desired UDateTimePGDisplayWidth, such as UDATPG_ABBREVIATED.
@return.      The display name for field
@stable ICU 61
```

<a id="sym-1824446"></a>

## DateTimePatternGenerator::setDateTimeFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 308 · prototype

```
void DateTimePatternGenerator::setDateTimeFormat(const UnicodeString & dateTimeFormat)
```

Комментарий исходника

```
The DateTimeFormat is a message format pattern used to compose date and
time patterns. The default pattern in the root locale is "{1} {0}", where
{1} will be replaced by the date pattern and {0} will be replaced by the
time pattern; however, other locales may specify patterns such as
"{1}, {0}" or "{1} 'at' {0}", etc.
<p>
This is used when the input skeleton contains both date and time fields,
but there is not a close match among the added patterns. For example,
suppose that this object was created by adding "dd-MMM" and "hh:mm", and
its datetimeFormat is the default "{1} {0}". Then if the input skeleton
is "MMMdhmm", there is not an exact match, so the input skeleton is
broken up into two components "MMMd" and "hmm". There are close matches
for those two skeletons, so the result is put together with this pattern,
resulting in "d-MMM h:mm".

@param dateTimeFormat
           message format pattern, here {1} will be replaced by the date
           pattern and {0} will be replaced by the time pattern.
@stable ICU 3.8
```

<a id="sym-1824447"></a>

## DateTimePatternGenerator::getDateTimeFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 315 · prototype

```
const UnicodeString & DateTimePatternGenerator::getDateTimeFormat() const
```

Комментарий исходника

```
Getter corresponding to setDateTimeFormat.
@return DateTimeFormat.
@stable ICU 3.8
```

<a id="sym-1824448"></a>

## DateTimePatternGenerator::getBestPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 335 · prototype

```
UnicodeString DateTimePatternGenerator::getBestPattern(const UnicodeString & skeleton,UErrorCode & status)
```

Комментарий исходника

```
Return the best pattern matching the input skeleton. It is guaranteed to
have all of the fields in the skeleton.

@param skeleton
           The skeleton is a pattern containing only the variable fields.
           For example, "MMMdd" and "mmhh" are skeletons.
@param status  Output param set to success/failure code on exit,
              which must not indicate a failure before the function call.
@return bestPattern
           The best pattern found from the given skeleton.
@stable ICU 3.8
<p>
<h4>Sample code</h4>
\snippet samples/dtptngsample/dtptngsample.cpp getBestPatternExample1
\snippet samples/dtptngsample/dtptngsample.cpp getBestPatternExample
<p>
```

<a id="sym-1824449"></a>

## DateTimePatternGenerator::getBestPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 357 · prototype

```
UnicodeString DateTimePatternGenerator::getBestPattern(const UnicodeString & skeleton,UDateTimePatternMatchOptions options,UErrorCode & status)
```

Комментарий исходника

```
Return the best pattern matching the input skeleton. It is guaranteed to
have all of the fields in the skeleton.

@param skeleton
           The skeleton is a pattern containing only the variable fields.
           For example, "MMMdd" and "mmhh" are skeletons.
@param options
           Options for forcing the length of specified fields in the
           returned pattern to match those in the skeleton (when this
           would not happen otherwise). For default behavior, use
           UDATPG_MATCH_NO_OPTIONS.
@param status
           Output param set to success/failure code on exit,
           which must not indicate a failure before the function call.
@return bestPattern
           The best pattern found from the given skeleton.
@stable ICU 4.4
```

<a id="sym-1824450"></a>

## DateTimePatternGenerator::replaceFieldTypes

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 383 · prototype

```
UnicodeString DateTimePatternGenerator::replaceFieldTypes(const UnicodeString & pattern,const UnicodeString & skeleton,UErrorCode & status)
```

Комментарий исходника

```
Adjusts the field types (width and subtype) of a pattern to match what is
in a skeleton. That is, if you supply a pattern like "d-M H:m", and a
skeleton of "MMMMddhhmm", then the input pattern is adjusted to be
"dd-MMMM hh:mm". This is used internally to get the best match for the
input skeleton, but can also be used externally.

@param pattern Input pattern
@param skeleton
           The skeleton is a pattern containing only the variable fields.
           For example, "MMMdd" and "mmhh" are skeletons.
@param status  Output param set to success/failure code on exit,
              which must not indicate a failure before the function call.
@return pattern adjusted to match the skeleton fields widths and subtypes.
@stable ICU 3.8
<p>
<h4>Sample code</h4>
\snippet samples/dtptngsample/dtptngsample.cpp getBestPatternExample1
\snippet samples/dtptngsample/dtptngsample.cpp replaceFieldTypesExample
<p>
```

<a id="sym-1824451"></a>

## DateTimePatternGenerator::replaceFieldTypes

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 409 · prototype

```
UnicodeString DateTimePatternGenerator::replaceFieldTypes(const UnicodeString & pattern,const UnicodeString & skeleton,UDateTimePatternMatchOptions options,UErrorCode & status)
```

Комментарий исходника

```
Adjusts the field types (width and subtype) of a pattern to match what is
in a skeleton. That is, if you supply a pattern like "d-M H:m", and a
skeleton of "MMMMddhhmm", then the input pattern is adjusted to be
"dd-MMMM hh:mm". This is used internally to get the best match for the
input skeleton, but can also be used externally.

@param pattern Input pattern
@param skeleton
           The skeleton is a pattern containing only the variable fields.
           For example, "MMMdd" and "mmhh" are skeletons.
@param options
           Options controlling whether the length of specified fields in the
           pattern are adjusted to match those in the skeleton (when this
           would not happen otherwise). For default behavior, use
           UDATPG_MATCH_NO_OPTIONS.
@param status
           Output param set to success/failure code on exit,
           which must not indicate a failure before the function call.
@return pattern adjusted to match the skeleton fields widths and subtypes.
@stable ICU 4.4
```

<a id="sym-1824452"></a>

## DateTimePatternGenerator::getSkeletons

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 425 · prototype

```
StringEnumeration * DateTimePatternGenerator::getSkeletons(UErrorCode & status) const
```

Комментарий исходника

```
Return a list of all the skeletons (in canonical form) from this class.

Call getPatternForSkeleton() to get the corresponding pattern.

@param status  Output param set to success/failure code on exit,
              which must not indicate a failure before the function call.
@return StringEnumeration with the skeletons.
        The caller must delete the object.
@stable ICU 3.8
```

<a id="sym-1824453"></a>

## DateTimePatternGenerator::getPatternForSkeleton

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 433 · prototype

```
const UnicodeString & DateTimePatternGenerator::getPatternForSkeleton(const UnicodeString & skeleton) const
```

Комментарий исходника

```
Get the pattern corresponding to a given skeleton.
@param skeleton
@return pattern corresponding to a given skeleton.
@stable ICU 3.8
```

<a id="sym-1824454"></a>

## DateTimePatternGenerator::getBaseSkeletons

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 444 · prototype

```
StringEnumeration * DateTimePatternGenerator::getBaseSkeletons(UErrorCode & status) const
```

Комментарий исходника

```
Return a list of all the base skeletons (in canonical form) from this class.

@param status  Output param set to success/failure code on exit,
              which must not indicate a failure before the function call.
@return a StringEnumeration with the base skeletons.
        The caller must delete the object.
@stable ICU 3.8
```

<a id="sym-1824455"></a>

## DateTimePatternGenerator::getRedundants

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 459 · prototype

```
StringEnumeration * DateTimePatternGenerator::getRedundants(UErrorCode & status)
```

Комментарий исходника

```
Return a list of redundant patterns are those which if removed, make no
difference in the resulting getBestPattern values. This method returns a
list of them, to help check the consistency of the patterns used to build
this generator.

@param status  Output param set to success/failure code on exit,
              which must not indicate a failure before the function call.
@return a StringEnumeration with the redundant pattern.
        The caller must delete the object.
@internal ICU 3.8
```

<a id="sym-1824456"></a>

## DateTimePatternGenerator::setDecimal

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 473 · prototype

```
void DateTimePatternGenerator::setDecimal(const UnicodeString & decimal)
```

Комментарий исходника

```
The decimal value is used in formatting fractions of seconds. If the
skeleton contains fractional seconds, then this is used with the
fractional seconds. For example, suppose that the input pattern is
"hhmmssSSSS", and the best matching pattern internally is "H:mm:ss", and
the decimal string is ",". Then the resulting pattern is modified to be
"H:mm:ss,SSSS"

@param decimal
@stable ICU 3.8
```

<a id="sym-1824457"></a>

## DateTimePatternGenerator::getDecimal

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 480 · prototype

```
const UnicodeString & DateTimePatternGenerator::getDecimal() const
```

Комментарий исходника

```
Getter corresponding to setDecimal.
@return UnicodeString corresponding to the decimal point
@stable ICU 3.8
```

<a id="sym-1824458"></a>

## DateTimePatternGenerator::getDynamicClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 487 · prototype

```
UClassID DateTimePatternGenerator::getDynamicClassID() const
```

Комментарий исходника

```
ICU "poor man's RTTI", returns a UClassID for the actual class.

@stable ICU 3.8
```

<a id="sym-1824459"></a>

## DateTimePatternGenerator::getStaticClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 494 · prototype

```
UClassID U_EXPORT2 DateTimePatternGenerator::getStaticClassID(void)
```

Комментарий исходника

```
ICU "poor man's RTTI", returns a UClassID for this class.

@stable ICU 3.8
```

<a id="sym-1824460"></a>

## DateTimePatternGenerator::DateTimePatternGenerator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 500 · prototype

```
DateTimePatternGenerator::DateTimePatternGenerator(UErrorCode & status)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-1824461"></a>

## DateTimePatternGenerator::DateTimePatternGenerator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 505 · prototype

```
DateTimePatternGenerator::DateTimePatternGenerator(const Locale & locale,UErrorCode & status)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-1824462"></a>

## DateTimePatternGenerator::DateTimePatternGenerator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 511 · prototype

```
DateTimePatternGenerator::DateTimePatternGenerator(const DateTimePatternGenerator & other)
```

Комментарий исходника

```
Copy constructor.
@param other DateTimePatternGenerator to copy
```

<a id="sym-1824463"></a>

## DateTimePatternGenerator::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 517 · prototype

```
DateTimePatternGenerator & DateTimePatternGenerator::operator =(const DateTimePatternGenerator & other)
```

Комментарий исходника

```
Default assignment operator.
@param other DateTimePatternGenerator to copy
```

<a id="sym-1824464"></a>

## DateTimePatternGenerator::initData

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 552 · prototype

```
void DateTimePatternGenerator::initData(const Locale & locale,UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824465"></a>

## DateTimePatternGenerator::addCanonicalItems

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 553 · prototype

```
void DateTimePatternGenerator::addCanonicalItems(UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824466"></a>

## DateTimePatternGenerator::addICUPatterns

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 554 · prototype

```
void DateTimePatternGenerator::addICUPatterns(const Locale & locale,UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824467"></a>

## DateTimePatternGenerator::hackTimes

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 555 · prototype

```
void DateTimePatternGenerator::hackTimes(const UnicodeString & hackPattern,UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824468"></a>

## DateTimePatternGenerator::getCalendarTypeToUse

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 556 · prototype

```
void DateTimePatternGenerator::getCalendarTypeToUse(const Locale & locale,CharString & destination,UErrorCode & err)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824469"></a>

## DateTimePatternGenerator::consumeShortTimePattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 557 · prototype

```
void DateTimePatternGenerator::consumeShortTimePattern(const UnicodeString & shortTimePattern,UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824470"></a>

## DateTimePatternGenerator::addCLDRData

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 558 · prototype

```
void DateTimePatternGenerator::addCLDRData(const Locale & locale,UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824471"></a>

## DateTimePatternGenerator::addPatternWithSkeleton

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 559 · prototype

```
UDateTimePatternConflict DateTimePatternGenerator::addPatternWithSkeleton(const UnicodeString & pattern,const UnicodeString * skeletonToUse,UBool override,UnicodeString & conflictingPattern,UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824472"></a>

## DateTimePatternGenerator::initHashtable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 560 · prototype

```
void DateTimePatternGenerator::initHashtable(UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824473"></a>

## DateTimePatternGenerator::setDateTimeFromCalendar

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 561 · prototype

```
void DateTimePatternGenerator::setDateTimeFromCalendar(const Locale & locale,UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824474"></a>

## DateTimePatternGenerator::setDecimalSymbols

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 562 · prototype

```
void DateTimePatternGenerator::setDecimalSymbols(const Locale & locale,UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824475"></a>

## DateTimePatternGenerator::getAppendFormatNumber

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 563 · prototype

```
UDateTimePatternField DateTimePatternGenerator::getAppendFormatNumber(const char * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1824476"></a>

## DateTimePatternGenerator::getFieldAndWidthIndices

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 566 · prototype

```
UDateTimePatternField DateTimePatternGenerator::getFieldAndWidthIndices(const char * key,UDateTimePGDisplayWidth * widthP) const
```

Комментарий исходника

```
The following three have to be U_HIDE_DRAFT_API (though private) because UDateTimePGDisplayWidth is
```

<a id="sym-1824477"></a>

## DateTimePatternGenerator::setFieldDisplayName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 567 · prototype

```
void DateTimePatternGenerator::setFieldDisplayName(UDateTimePatternField field,UDateTimePGDisplayWidth width,const UnicodeString & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824478"></a>

## DateTimePatternGenerator::getMutableFieldDisplayName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 568 · prototype

```
UnicodeString & DateTimePatternGenerator::getMutableFieldDisplayName(UDateTimePatternField field,UDateTimePGDisplayWidth width)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824479"></a>

## DateTimePatternGenerator::getAppendName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 570 · prototype

```
void DateTimePatternGenerator::getAppendName(UDateTimePatternField field,UnicodeString & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824480"></a>

## DateTimePatternGenerator::mapSkeletonMetacharacters

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 571 · prototype

```
UnicodeString DateTimePatternGenerator::mapSkeletonMetacharacters(const UnicodeString & patternForm,int32_t * flags,UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824481"></a>

## DateTimePatternGenerator::getBestRaw

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 572 · prototype

```
const UnicodeString * DateTimePatternGenerator::getBestRaw(DateTimeMatcher & source,int32_t includeMask,DistanceInfo * missingFields,UErrorCode & status,const PtnSkeleton ** specifiedSkeletonPtr=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824482"></a>

## DateTimePatternGenerator::adjustFieldTypes

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 573 · prototype

```
UnicodeString DateTimePatternGenerator::adjustFieldTypes(const UnicodeString & pattern,const PtnSkeleton * specifiedSkeleton,int32_t flags,UDateTimePatternMatchOptions options=UDATPG_MATCH_NO_OPTIONS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824483"></a>

## DateTimePatternGenerator::getBestAppending

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 574 · prototype

```
UnicodeString DateTimePatternGenerator::getBestAppending(int32_t missingFields,int32_t flags,UErrorCode & status,UDateTimePatternMatchOptions options=UDATPG_MATCH_NO_OPTIONS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824484"></a>

## DateTimePatternGenerator::getTopBitNumber

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 575 · prototype

```
int32_t DateTimePatternGenerator::getTopBitNumber(int32_t foundMask) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1824485"></a>

## DateTimePatternGenerator::setAvailableFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 576 · prototype

```
void DateTimePatternGenerator::setAvailableFormat(const UnicodeString & key,UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824486"></a>

## DateTimePatternGenerator::isAvailableFormatSet

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 577 · prototype

```
UBool DateTimePatternGenerator::isAvailableFormatSet(const UnicodeString & key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1824487"></a>

## DateTimePatternGenerator::copyHashtable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 578 · prototype

```
void DateTimePatternGenerator::copyHashtable(Hashtable * other,UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824488"></a>

## DateTimePatternGenerator::isCanonicalItem

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 579 · prototype

```
UBool DateTimePatternGenerator::isCanonicalItem(const UnicodeString & item) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1824489"></a>

## DateTimePatternGenerator::loadAllowedHourFormatsData

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 580 · prototype

```
void U_CALLCONV DateTimePatternGenerator::loadAllowedHourFormatsData(UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824490"></a>

## DateTimePatternGenerator::getAllowedHourFormats

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtptngen.h, строка 581 · prototype

```
void DateTimePatternGenerator::getAllowedHourFormats(const Locale & locale,UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824491"></a>

## DateTimeRule::DateTimeRule

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtrule.h, строка 71 · prototype

```
DateTimeRule::DateTimeRule(int32_t month,int32_t dayOfMonth,int32_t millisInDay,TimeRuleType timeType)
```

Комментарий исходника

```
Constructs a <code>DateTimeRule</code> by the day of month and
the time rule.  The date rule type for an instance created by
this constructor is <code>DOM</code>.

@param month         The rule month, for example, <code>Calendar::JANUARY</code>
@param dayOfMonth    The day of month, 1-based.
@param millisInDay   The milliseconds in the rule date.
@param timeType      The time type, <code>WALL_TIME</code> or <code>STANDARD_TIME</code>
                     or <code>UTC_TIME</code>.
@stable ICU 3.8
```

<a id="sym-1824492"></a>

## DateTimeRule::DateTimeRule

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtrule.h, строка 89 · prototype

```
DateTimeRule::DateTimeRule(int32_t month,int32_t weekInMonth,int32_t dayOfWeek,int32_t millisInDay,TimeRuleType timeType)
```

Комментарий исходника

```
Constructs a <code>DateTimeRule</code> by the day of week and its oridinal
number and the time rule.  The date rule type for an instance created
by this constructor is <code>DOW</code>.

@param month         The rule month, for example, <code>Calendar::JANUARY</code>.
@param weekInMonth   The ordinal number of the day of week.  Negative number
                     may be used for specifying a rule date counted from the
                     end of the rule month.
@param dayOfWeek     The day of week, for example, <code>Calendar::SUNDAY</code>.
@param millisInDay   The milliseconds in the rule date.
@param timeType      The time type, <code>WALL_TIME</code> or <code>STANDARD_TIME</code>
                     or <code>UTC_TIME</code>.
@stable ICU 3.8
```

<a id="sym-1824493"></a>

## DateTimeRule::DateTimeRule

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtrule.h, строка 107 · prototype

```
DateTimeRule::DateTimeRule(int32_t month,int32_t dayOfMonth,int32_t dayOfWeek,UBool after,int32_t millisInDay,TimeRuleType timeType)
```

Комментарий исходника

```
Constructs a <code>DateTimeRule</code> by the first/last day of week
on or after/before the day of month and the time rule.  The date rule
type for an instance created by this constructor is either
<code>DOM_GEQ_DOM</code> or <code>DOM_LEQ_DOM</code>.

@param month         The rule month, for example, <code>Calendar::JANUARY</code>
@param dayOfMonth    The day of month, 1-based.
@param dayOfWeek     The day of week, for example, <code>Calendar::SUNDAY</code>.
@param after         true if the rule date is on or after the day of month.
@param millisInDay   The milliseconds in the rule date.
@param timeType      The time type, <code>WALL_TIME</code> or <code>STANDARD_TIME</code>
                     or <code>UTC_TIME</code>.
@stable ICU 3.8
```

<a id="sym-1824494"></a>

## DateTimeRule::DateTimeRule

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtrule.h, строка 115 · prototype

```
DateTimeRule::DateTimeRule(const DateTimeRule & source)
```

Комментарий исходника

```
Copy constructor.
@param source    The DateTimeRule object to be copied.
@stable ICU 3.8
```

<a id="sym-1824495"></a>

## DateTimeRule::~DateTimeRule

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtrule.h, строка 121 · prototype

```
DateTimeRule::~DateTimeRule()
```

Комментарий исходника

```
Destructor.
@stable ICU 3.8
```

<a id="sym-1824496"></a>

## DateTimeRule::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtrule.h, строка 129 · prototype

```
DateTimeRule * DateTimeRule::clone(void) const
```

Комментарий исходника

```
Clone this DateTimeRule object polymorphically. The caller owns the result and
should delete it when done.
@return    A copy of the object.
@stable ICU 3.8
```

<a id="sym-1824497"></a>

## DateTimeRule::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtrule.h, строка 136 · prototype

```
DateTimeRule & DateTimeRule::operator =(const DateTimeRule & right)
```

Комментарий исходника

```
Assignment operator.
@param right The object to be copied.
@stable ICU 3.8
```

<a id="sym-1824498"></a>

## DateTimeRule::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtrule.h, строка 145 · prototype

```
UBool DateTimeRule::operator ==(const DateTimeRule & that) const
```

Комментарий исходника

```
Return true if the given DateTimeRule objects are semantically equal. Objects
of different subclasses are considered unequal.
@param that  The object to be compared with.
@return  true if the given DateTimeRule objects are semantically equal.
@stable ICU 3.8
```

<a id="sym-1824499"></a>

## DateTimeRule::operator !=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtrule.h, строка 154 · prototype

```
UBool DateTimeRule::operator !=(const DateTimeRule & that) const
```

Комментарий исходника

```
Return true if the given DateTimeRule objects are semantically unequal. Objects
of different subclasses are considered unequal.
@param that  The object to be compared with.
@return  true if the given DateTimeRule objects are semantically unequal.
@stable ICU 3.8
```

<a id="sym-1824500"></a>

## DateTimeRule::getDateRuleType

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtrule.h, строка 161 · prototype

```
DateRuleType DateTimeRule::getDateRuleType(void) const
```

Комментарий исходника

```
Gets the date rule type, such as <code>DOM</code>
@return The date rule type.
@stable ICU 3.8
```

<a id="sym-1824501"></a>

## DateTimeRule::getTimeRuleType

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtrule.h, строка 169 · prototype

```
TimeRuleType DateTimeRule::getTimeRuleType(void) const
```

Комментарий исходника

```
Gets the time rule type
@return The time rule type, either <code>WALL_TIME</code> or <code>STANDARD_TIME</code>
        or <code>UTC_TIME</code>.
@stable ICU 3.8
```

<a id="sym-1824502"></a>

## DateTimeRule::getRuleMonth

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtrule.h, строка 176 · prototype

```
int32_t DateTimeRule::getRuleMonth(void) const
```

Комментарий исходника

```
Gets the rule month.
@return The rule month.
@stable ICU 3.8
```

<a id="sym-1824503"></a>

## DateTimeRule::getRuleDayOfMonth

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtrule.h, строка 184 · prototype

```
int32_t DateTimeRule::getRuleDayOfMonth(void) const
```

Комментарий исходника

```
Gets the rule day of month.  When the date rule type
is <code>DOW</code>, the value is always 0.
@return The rule day of month
@stable ICU 3.8
```

<a id="sym-1824504"></a>

## DateTimeRule::getRuleDayOfWeek

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtrule.h, строка 192 · prototype

```
int32_t DateTimeRule::getRuleDayOfWeek(void) const
```

Комментарий исходника

```
Gets the rule day of week.  When the date rule type
is <code>DOM</code>, the value is always 0.
@return The rule day of week.
@stable ICU 3.8
```

<a id="sym-1824505"></a>

## DateTimeRule::getRuleWeekInMonth

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtrule.h, строка 201 · prototype

```
int32_t DateTimeRule::getRuleWeekInMonth(void) const
```

Комментарий исходника

```
Gets the ordinal number of the occurence of the day of week
in the month.  When the date rule type is not <code>DOW</code>,
the value is always 0.
@return The rule day of week ordinal number in the month.
@stable ICU 3.8
```

<a id="sym-1824506"></a>

## DateTimeRule::getRuleMillisInDay

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtrule.h, строка 208 · prototype

```
int32_t DateTimeRule::getRuleMillisInDay(void) const
```

Комментарий исходника

```
Gets the rule time in the rule day.
@return The time in the rule day in milliseconds.
@stable ICU 3.8
```

<a id="sym-1824507"></a>

## DateTimeRule::getStaticClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtrule.h, строка 231 · prototype

```
UClassID U_EXPORT2 DateTimeRule::getStaticClassID(void)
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
@stable ICU 3.8
```

<a id="sym-1824508"></a>

## DateTimeRule::getDynamicClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/dtrule.h, строка 244 · prototype

```
UClassID DateTimeRule::getDynamicClassID(void) const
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
@stable ICU 3.8
```

<a id="sym-1824509"></a>

## U_FINAL::Edits

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/edits.h, строка 83 · function

```
U_FINAL::Edits()
```

AST · строки 83–85

```
83 Инициализирует — : array(stackArray), capacity(STACK_CAPACITY), length(0), delta(0), numChanges(0), errorCode_(U_ZERO_ERROR)
85 Пустое тело функции.
```

<a id="sym-1824510"></a>

## U_FINAL::Edits

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/edits.h, строка 91 · function

```
U_FINAL::Edits(const Edits & other)
```

AST · строки 91–96

```
91 Инициализирует — : array(stackArray), capacity(STACK_CAPACITY), length(other.length), delta(other.delta), numChanges(other.numChanges), errorCode_(other.errorCode_)
95 Вызывает copyArray(other)
```

<a id="sym-1824511"></a>

## U_FINAL::Edits

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/edits.h, строка 103 · function

```
U_FINAL::Edits(Edits && src)
```

AST · строки 103–108

```
103 Инициализирует — : array(stackArray), capacity(STACK_CAPACITY), length(src.length), delta(src.delta), numChanges(src.numChanges), errorCode_(src.errorCode_)
107 Вызывает moveArray(src)
```

<a id="sym-1824512"></a>

## U_FINAL::~Edits

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/edits.h, строка 114 · prototype

```
U_FINAL::~Edits()
```

Комментарий исходника

```
Destructor.
@stable ICU 59
```

<a id="sym-1824513"></a>

## U_FINAL::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/edits.h, строка 122 · prototype

```
Edits & U_FINAL::operator =(const Edits & other)
```

Комментарий исходника

```
Assignment operator.
@param other source edits
@return *this
@stable ICU 60
```

<a id="sym-1824514"></a>

## U_FINAL::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/edits.h, строка 132 · prototype

```
Edits & U_FINAL::operator =(Edits && src)
```

Комментарий исходника

```
Move assignment operator, might leave src empty.
This object will have the same contents that the source object had.
The behavior is undefined if *this and src are the same object.
@param src source edits
@return *this
@stable ICU 60
```

<a id="sym-1824515"></a>

## U_FINAL::reset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/edits.h, строка 138 · prototype

```
void U_FINAL::reset()
```

Комментарий исходника

```
Resets the data but may not release memory.
@stable ICU 59
```

<a id="sym-1824516"></a>

## U_FINAL::addUnchanged

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/edits.h, строка 145 · prototype

```
void U_FINAL::addUnchanged(int32_t unchangedLength)
```

Комментарий исходника

```
Adds a no-change edit: a record for an unchanged segment of text.
Normally called from inside ICU string transformation functions, not user code.
@stable ICU 59
```

<a id="sym-1824517"></a>

## U_FINAL::addReplace

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/edits.h, строка 151 · prototype

```
void U_FINAL::addReplace(int32_t oldLength,int32_t newLength)
```

Комментарий исходника

```
Adds a change edit: a record for a text replacement/insertion/deletion.
Normally called from inside ICU string transformation functions, not user code.
@stable ICU 59
```

<a id="sym-1824518"></a>

## U_FINAL::copyErrorTo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/edits.h, строка 162 · prototype

```
UBool U_FINAL::copyErrorTo(UErrorCode & outErrorCode)
```

Комментарий исходника

```
Sets the UErrorCode if an error occurred while recording edits.
Preserves older error codes in the outErrorCode.
Normally called from inside ICU string transformation functions, not user code.
@param outErrorCode Set to an error code if it does not contain one already
                 and an error occurred while recording edits.
                 Otherwise unchanged.
@return TRUE if U_FAILURE(outErrorCode)
@stable ICU 59
```

<a id="sym-1824519"></a>

## U_FINAL::lengthDelta

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/edits.h, строка 169 · function

```
int32_t U_FINAL::lengthDelta() const
```

AST · строки 169–169

```
169 Возвращает delta
```

<a id="sym-1824520"></a>

## U_FINAL::hasChanges

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/edits.h, строка 174 · function

```
UBool U_FINAL::hasChanges() const
```

Результат определяет оператор != для левого операнда numChanges и правого операнда 0.

AST · строки 174–174

```
174 Возвращает numChanges != 0
```

<a id="sym-1824521"></a>

## U_FINAL::numberOfChanges

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/edits.h, строка 180 · function

```
int32_t U_FINAL::numberOfChanges() const
```

AST · строки 180–180

```
180 Возвращает numChanges
```

<a id="sym-1824522"></a>

## U_FINAL::U_FINAL::Iterator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/edits.h, строка 205 · function

```
U_FINAL::U_FINAL::Iterator()
```

AST · строки 205–209

```
205 Инициализирует — : array(nullptr), index(0), length(0), remaining(0), onlyChanges_(FALSE), coarse(FALSE), dir(0), changed(FALSE), oldLength_(0), newLength_(0), srcIndex(0), replIndex(0), destIndex(0)
209 Пустое тело функции.
```

<a id="sym-1824523"></a>

## U_FINAL::U_FINAL::Iterator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/edits.h, строка 214 · prototype

```
U_FINAL::U_FINAL::Iterator(const Iterator & other)
```

Явное объявление · строки 214–214

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1824524"></a>

## U_FINAL::U_FINAL::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/edits.h, строка 219 · prototype

```
Iterator & U_FINAL::U_FINAL::operator =(const Iterator & other)
```

Явное объявление · строки 219–219

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1824525"></a>

## U_FINAL::U_FINAL::next

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/edits.h, строка 229 · function

```
UBool U_FINAL::U_FINAL::next(UErrorCode & errorCode)
```

Возвращает результат next с аргументами onlyChanges_, errorCode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–229

```
229 Возвращает next(onlyChanges_, errorCode)
```

<a id="sym-1824526"></a>

## U_FINAL::U_FINAL::findSourceIndex

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/edits.h, строка 250 · function

```
UBool U_FINAL::U_FINAL::findSourceIndex(int32_t i,UErrorCode & errorCode)
```

AST · строки 250–252

```
251 Возвращает findIndex(i, TRUE, errorCode) == 0
```

<a id="sym-1824527"></a>

## U_FINAL::U_FINAL::findDestinationIndex

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/edits.h, строка 273 · function

```
UBool U_FINAL::U_FINAL::findDestinationIndex(int32_t i,UErrorCode & errorCode)
```

AST · строки 273–275

```
274 Возвращает findIndex(i, FALSE, errorCode) == 0
```

<a id="sym-1824528"></a>

## U_FINAL::U_FINAL::destinationIndexFromSourceIndex

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/edits.h, строка 299 · prototype

```
int32_t U_FINAL::U_FINAL::destinationIndexFromSourceIndex(int32_t i,UErrorCode & errorCode)
```

Комментарий исходника

```
Computes the destination index corresponding to the given source index.
If the source index is inside a change edit (not at its start),
then the destination index at the end of that edit is returned,
since there is no information about index mapping inside a change edit.

(This means that indexes to the start and middle of an edit,
for example around a grapheme cluster, are mapped to indexes
encompassing the entire edit.
The alternative, mapping an interior index to the start,
would map such an interval to an empty one.)

This operation will usually but not always modify this object.
The iterator state after this search is undefined.

@param i source index
@param errorCode ICU error code. Its input value must pass the U_SUCCESS() test,
                 or else the function returns immediately. Check for U_FAILURE()
                 on output or use with function chaining. (See User Guide for details.)
@return destination index; undefined if i is not 0..string length
@stable ICU 60
```

<a id="sym-1824529"></a>

## U_FINAL::U_FINAL::sourceIndexFromDestinationIndex

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/edits.h, строка 323 · prototype

```
int32_t U_FINAL::U_FINAL::sourceIndexFromDestinationIndex(int32_t i,UErrorCode & errorCode)
```

Комментарий исходника

```
Computes the source index corresponding to the given destination index.
If the destination index is inside a change edit (not at its start),
then the source index at the end of that edit is returned,
since there is no information about index mapping inside a change edit.

(This means that indexes to the start and middle of an edit,
for example around a grapheme cluster, are mapped to indexes
encompassing the entire edit.
The alternative, mapping an interior index to the start,
would map such an interval to an empty one.)

This operation will usually but not always modify this object.
The iterator state after this search is undefined.

@param i destination index
@param errorCode ICU error code. Its input value must pass the U_SUCCESS() test,
                 or else the function returns immediately. Check for U_FAILURE()
                 on output or use with function chaining. (See User Guide for details.)
@return source index; undefined if i is not 0..string length
@stable ICU 60
```

<a id="sym-1824530"></a>

## U_FINAL::U_FINAL::hasChange

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/edits.h, строка 332 · function

```
UBool U_FINAL::U_FINAL::hasChange() const
```

AST · строки 332–332

```
332 Возвращает changed
```

<a id="sym-1824531"></a>

## U_FINAL::U_FINAL::oldLength

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/edits.h, строка 340 · function

```
int32_t U_FINAL::U_FINAL::oldLength() const
```

AST · строки 340–340

```
340 Возвращает oldLength_
```

<a id="sym-1824532"></a>

## U_FINAL::U_FINAL::newLength

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/edits.h, строка 351 · function

```
int32_t U_FINAL::U_FINAL::newLength() const
```

AST · строки 351–351

```
351 Возвращает newLength_
```

<a id="sym-1824533"></a>

## U_FINAL::U_FINAL::sourceIndex

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/edits.h, строка 360 · function

```
int32_t U_FINAL::U_FINAL::sourceIndex() const
```

AST · строки 360–360

```
360 Возвращает srcIndex
```

<a id="sym-1824534"></a>

## U_FINAL::U_FINAL::replacementIndex

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/edits.h, строка 377 · function

```
int32_t U_FINAL::U_FINAL::replacementIndex() const
```

AST · строки 377–380

```
379 Возвращает replIndex
```

<a id="sym-1824535"></a>

## U_FINAL::U_FINAL::destinationIndex

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/edits.h, строка 389 · function

```
int32_t U_FINAL::U_FINAL::destinationIndex() const
```

AST · строки 389–389

```
389 Возвращает destIndex
```

<a id="sym-1824536"></a>

## U_FINAL::U_FINAL::toString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/edits.h, строка 397 · prototype

```
UnicodeString & U_FINAL::U_FINAL::toString(UnicodeString & appendTo) const
```

Комментарий исходника

```
A string representation of the current edit represented by the iterator for debugging. You
should not depend on the contents of the return string.
@internal
```

<a id="sym-1824537"></a>

## U_FINAL::U_FINAL::Iterator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/edits.h, строка 403 · prototype

```
U_FINAL::U_FINAL::Iterator(const uint16_t * a,int32_t len,UBool oc,UBool crs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824538"></a>

## U_FINAL::U_FINAL::readLength

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/edits.h, строка 405 · prototype

```
int32_t U_FINAL::U_FINAL::readLength(int32_t head)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824539"></a>

## U_FINAL::U_FINAL::updateNextIndexes

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/edits.h, строка 406 · prototype

```
void U_FINAL::U_FINAL::updateNextIndexes()
```

Реализация для этой записи пока не установлена.

<a id="sym-1824540"></a>

## U_FINAL::U_FINAL::updatePreviousIndexes

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/edits.h, строка 407 · prototype

```
void U_FINAL::U_FINAL::updatePreviousIndexes()
```

Реализация для этой записи пока не установлена.

<a id="sym-1824541"></a>

## U_FINAL::U_FINAL::noNext

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/edits.h, строка 408 · prototype

```
UBool U_FINAL::U_FINAL::noNext()
```

Реализация для этой записи пока не установлена.

<a id="sym-1824542"></a>

## U_FINAL::U_FINAL::next

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/edits.h, строка 409 · prototype

```
UBool U_FINAL::U_FINAL::next(UBool onlyChanges,UErrorCode & errorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824543"></a>

## U_FINAL::U_FINAL::previous

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/edits.h, строка 410 · prototype

```
UBool U_FINAL::U_FINAL::previous(UErrorCode & errorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824544"></a>

## U_FINAL::U_FINAL::findIndex

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/edits.h, строка 412 · prototype

```
int32_t U_FINAL::U_FINAL::findIndex(int32_t i,UBool findSource,UErrorCode & errorCode)
```

Комментарий исходника

```
@return -1: error or i<0; 0: found; 1: i>=string length
```

<a id="sym-1824545"></a>

## U_FINAL::getCoarseChangesIterator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/edits.h, строка 435 · function

```
Iterator U_FINAL::getCoarseChangesIterator() const
```

Возвращает результат Iterator с аргументами array, length, TRUE, TRUE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 435–437

```
436 Возвращает Iterator(array, length, TRUE, TRUE)
```

<a id="sym-1824546"></a>

## U_FINAL::getCoarseIterator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/edits.h, строка 447 · function

```
Iterator U_FINAL::getCoarseIterator() const
```

Возвращает результат Iterator с аргументами array, length, FALSE, TRUE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 447–449

```
448 Возвращает Iterator(array, length, FALSE, TRUE)
```

<a id="sym-1824547"></a>

## U_FINAL::getFineChangesIterator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/edits.h, строка 459 · function

```
Iterator U_FINAL::getFineChangesIterator() const
```

Возвращает результат Iterator с аргументами array, length, TRUE, FALSE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 459–461

```
460 Возвращает Iterator(array, length, TRUE, FALSE)
```

<a id="sym-1824548"></a>

## U_FINAL::getFineIterator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/edits.h, строка 470 · function

```
Iterator U_FINAL::getFineIterator() const
```

Возвращает результат Iterator с аргументами array, length, FALSE, FALSE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 470–472

```
471 Возвращает Iterator(array, length, FALSE, FALSE)
```

<a id="sym-1824549"></a>

## U_FINAL::mergeAndAppend

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/edits.h, строка 501 · prototype

```
Edits & U_FINAL::mergeAndAppend(const Edits & ab,const Edits & bc,UErrorCode & errorCode)
```

Комментарий исходника

```
Merges the two input Edits and appends the result to this object.

Consider two string transformations (for example, normalization and case mapping)
where each records Edits in addition to writing an output string.<br>
Edits ab reflect how substrings of input string a
map to substrings of intermediate string b.<br>
Edits bc reflect how substrings of intermediate string b
map to substrings of output string c.<br>
This function merges ab and bc such that the additional edits
recorded in this object reflect how substrings of input string a
map to substrings of output string c.

If unrelated Edits are passed in where the output string of the first
has a different length than the input string of the second,
then a U_ILLEGAL_ARGUMENT_ERROR is reported.

@param ab reflects how substrings of input string a
    map to substrings of intermediate string b.
@param bc reflects how substrings of intermediate string b
    map to substrings of output string c.
@param errorCode ICU error code. Its input value must pass the U_SUCCESS() test,
                 or else the function returns immediately. Check for U_FAILURE()
                 on output or use with function chaining. (See User Guide for details.)
@return *this, with the merged edits appended
@stable ICU 60
```

<a id="sym-1824550"></a>

## U_FINAL::releaseArray

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/edits.h, строка 504 · prototype

```
void U_FINAL::releaseArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-1824551"></a>

## U_FINAL::copyArray

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/edits.h, строка 505 · prototype

```
Edits & U_FINAL::copyArray(const Edits & other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 95](symbols-1825.md#sym-1824510)

<a id="sym-1824552"></a>

## U_FINAL::moveArray

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/edits.h, строка 506 · prototype

```
Edits & U_FINAL::moveArray(Edits & src)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 107](symbols-1825.md#sym-1824511)

<a id="sym-1824553"></a>

## U_FINAL::setLastUnit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/edits.h, строка 508 · function

```
void U_FINAL::setLastUnit(int32_t last)
```

AST · строки 508–508

```
508 Записывает в array[length - 1] значение (uint16_t)last
```

<a id="sym-1824554"></a>

## U_FINAL::lastUnit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/edits.h, строка 509 · function

```
int32_t U_FINAL::lastUnit() const
```

AST · строки 509–509

```
509 Возвращает length > 0 ? array[length - 1] : 0xffff
```

<a id="sym-1824555"></a>

## U_FINAL::append

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/edits.h, строка 511 · prototype

```
void U_FINAL::append(int32_t r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824556"></a>

## U_FINAL::growArray

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/edits.h, строка 512 · prototype

```
UBool U_FINAL::growArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-1824557"></a>

## EnumSet::EnumSet

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/enumset.h, строка 36 · function

```
EnumSet::EnumSet()
```

AST · строки 36–36

```
36 Инициализирует — : fBools(0)
36 Пустое тело функции.
```

<a id="sym-1824558"></a>

## EnumSet::EnumSet

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/enumset.h, строка 37 · function

```
EnumSet::EnumSet(const EnumSet<T,minValue,limitValue> & other)
```

AST · строки 37–37

```
37 Инициализирует — : fBools(other.fBools)
37 Пустое тело функции.
```

<a id="sym-1824559"></a>

## EnumSet::~EnumSet

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/enumset.h, строка 38 · function

```
EnumSet::~EnumSet()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1824560"></a>

## EnumSet::clear

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/enumset.h, строка 40 · function

```
void EnumSet::clear()
```

Выполняет присваивание fBools из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–40

```
40 Записывает в fBools значение 0
```

<a id="sym-1824561"></a>

## EnumSet::add

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/enumset.h, строка 41 · function

```
void EnumSet::add(T toAdd)
```

Передаёт управление set с аргументами toAdd, 1. Сам вызов записан как отдельная инструкция.

AST · строки 41–41

```
41 Вызывает set(toAdd, 1)
```

<a id="sym-1824562"></a>

## EnumSet::remove

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/enumset.h, строка 42 · function

```
void EnumSet::remove(T toRemove)
```

Передаёт управление set с аргументами toRemove, 0. Сам вызов записан как отдельная инструкция.

AST · строки 42–42

```
42 Вызывает set(toRemove, 0)
```

<a id="sym-1824563"></a>

## EnumSet::contains

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/enumset.h, строка 43 · function

```
int32_t EnumSet::contains(T toCheck) const
```

Возвращает результат get с аргументами toCheck. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает get(toCheck)
```

<a id="sym-1824564"></a>

## EnumSet::set

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/enumset.h, строка 44 · function

```
void EnumSet::set(T toSet,int32_t v)
```

AST · строки 44–44

```
44 Записывает в fBools значение (fBools&(~flag(toSet)))|(v?(flag(toSet)):0)
```

<a id="sym-1824565"></a>

## EnumSet::get

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/enumset.h, строка 45 · function

```
int32_t EnumSet::get(T toCheck) const
```

AST · строки 45–45

```
45 Возвращает (fBools & flag(toCheck))?1:0
```

<a id="sym-1824566"></a>

## EnumSet::isValidEnum

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/enumset.h, строка 46 · function

```
UBool EnumSet::isValidEnum(T toCheck) const
```

AST · строки 46–46

```
46 Возвращает (toCheck>=minValue&&toCheck<limitValue)
```

<a id="sym-1824567"></a>

## EnumSet::isValidValue

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/enumset.h, строка 47 · function

```
UBool EnumSet::isValidValue(int32_t v) const
```

AST · строки 47–47

```
47 Возвращает (v==0||v==1)
```

<a id="sym-1824568"></a>

## EnumSet::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/enumset.h, строка 48 · function

```
const EnumSet<T,minValue,limitValue> & EnumSet::operator =(const EnumSet<T,minValue,limitValue> & other)
```

Границы Ctags · строки 48–51

```
49 Записывает в fBools значение other.fBools
50 Возвращает *this
```

<a id="sym-1824569"></a>

## EnumSet::getAll

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/enumset.h, строка 53 · function

```
uint32_t EnumSet::getAll() const
```

AST · строки 53–55

```
54 Возвращает fBools
```

<a id="sym-1824570"></a>

## EnumSet::flag

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/enumset.h, строка 59 · function

```
uint32_t EnumSet::flag(T toCheck) const
```

AST · строки 59–59

```
59 Возвращает (1<<(toCheck-minValue))
```

<a id="sym-1824571"></a>

## ErrorCode::ErrorCode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/errorcode.h, строка 87 · function

```
ErrorCode::ErrorCode()
```

AST · строки 87–87

```
87 Инициализирует — : errorCode(U_ZERO_ERROR)
87 Пустое тело функции.
```

<a id="sym-1824572"></a>

## ErrorCode::~ErrorCode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/errorcode.h, строка 89 · prototype

```
ErrorCode::~ErrorCode()
```

Комментарий исходника

```
Destructor, does nothing. See class documentation for details. @stable ICU 4.2
```

<a id="sym-1824573"></a>

## ErrorCode::operator UErrorCode&

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/errorcode.h, строка 91 · function

```
ErrorCode::operator UErrorCode&()
```

Границы Ctags · строки 91–91

```
91 Возвращает errorCode
```

<a id="sym-1824574"></a>

## ErrorCode::operator UErrorCode*

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/errorcode.h, строка 93 · function

```
ErrorCode::operator UErrorCode*()
```

Применяет унарный оператор & к errorCode и возвращает результат.

Границы Ctags · строки 93–93

```
93 Возвращает &errorCode
```

<a id="sym-1824575"></a>

## ErrorCode::isSuccess

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/errorcode.h, строка 95 · function

```
UBool ErrorCode::isSuccess() const
```

Возвращает результат U_SUCCESS с аргументами errorCode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает U_SUCCESS(errorCode)
```

<a id="sym-1824576"></a>

## ErrorCode::isFailure

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/errorcode.h, строка 97 · function

```
UBool ErrorCode::isFailure() const
```

Возвращает результат U_FAILURE с аргументами errorCode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–97

```
97 Возвращает U_FAILURE(errorCode)
```

<a id="sym-1824577"></a>

## ErrorCode::get

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/errorcode.h, строка 99 · function

```
UErrorCode ErrorCode::get() const
```

AST · строки 99–99

```
99 Возвращает errorCode
```

<a id="sym-1824578"></a>

## ErrorCode::set

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/errorcode.h, строка 101 · function

```
void ErrorCode::set(UErrorCode value)
```

Выполняет присваивание errorCode из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 101–101

```
101 Записывает в errorCode значение value
```

<a id="sym-1824579"></a>

## ErrorCode::reset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/errorcode.h, строка 103 · prototype

```
UErrorCode ErrorCode::reset()
```

Комментарий исходника

```
Returns the UErrorCode value and resets it to U_ZERO_ERROR. @stable ICU 4.2
```

<a id="sym-1824580"></a>

## ErrorCode::assertSuccess

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/errorcode.h, строка 113 · prototype

```
void ErrorCode::assertSuccess() const
```

Комментарий исходника

```
Asserts isSuccess().
In other words, this method checks for a failure code,
and the base class handles it like this:
\code
  if(isFailure()) { handleFailure(); }
\endcode
@stable ICU 4.4
```

<a id="sym-1824581"></a>

## ErrorCode::errorName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/errorcode.h, строка 120 · prototype

```
const char * ErrorCode::errorName() const
```

Комментарий исходника

```
Return a string for the UErrorCode value.
The string will be the same as the name of the error code constant
in the UErrorCode enum.
@stable ICU 4.4
```

<a id="sym-1824582"></a>

## ErrorCode::handleFailure

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/errorcode.h, строка 134 · function

```
void ErrorCode::handleFailure() const
```

AST · строки 134–134

```
134 Пустое тело функции.
```

<a id="sym-1824583"></a>

## FieldPosition::FieldPosition

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fieldpos.h, строка 121 · function

```
FieldPosition::FieldPosition()
```

AST · строки 121–122

```
122 Инициализирует — : UObject(), fField(DONT_CARE), fBeginIndex(0), fEndIndex(0)
122 Пустое тело функции.
```

<a id="sym-1824584"></a>

## FieldPosition::FieldPosition

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fieldpos.h, строка 135 · function

```
FieldPosition::FieldPosition(int32_t field)
```

AST · строки 135–136

```
136 Инициализирует — : UObject(), fField(field), fBeginIndex(0), fEndIndex(0)
136 Пустое тело функции.
```

<a id="sym-1824585"></a>

## FieldPosition::FieldPosition

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fieldpos.h, строка 143 · function

```
FieldPosition::FieldPosition(const FieldPosition & copy)
```

AST · строки 143–144

```
144 Инициализирует — : UObject(copy), fField(copy.fField), fBeginIndex(copy.fBeginIndex), fEndIndex(copy.fEndIndex)
144 Пустое тело функции.
```

<a id="sym-1824586"></a>

## FieldPosition::~FieldPosition

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fieldpos.h, строка 150 · prototype

```
FieldPosition::~FieldPosition()
```

Комментарий исходника

```
Destructor
@stable ICU 2.0
```

<a id="sym-1824587"></a>

## FieldPosition::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fieldpos.h, строка 157 · prototype

```
FieldPosition & FieldPosition::operator =(const FieldPosition & copy)
```

[Разбор связанной реализации](symbols-1825.md#sym-1824599)

Комментарий исходника

```
Assignment operator
@param copy the object to be copied from.
@stable ICU 2.0
```

<a id="sym-1824588"></a>

## FieldPosition::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fieldpos.h, строка 165 · prototype

```
UBool FieldPosition::operator ==(const FieldPosition & that) const
```

[Разбор связанной реализации](symbols-1825.md#sym-1824600)

Комментарий исходника

```
Equality operator.
@param that    the object to be compared with.
@return        TRUE if the two field positions are equal, FALSE otherwise.
@stable ICU 2.0
```

<a id="sym-1824589"></a>

## FieldPosition::operator !=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fieldpos.h, строка 173 · prototype

```
UBool FieldPosition::operator !=(const FieldPosition & that) const
```

[Разбор связанной реализации](symbols-1825.md#sym-1824601)

Комментарий исходника

```
Equality operator.
@param that    the object to be compared with.
@return        TRUE if the two field positions are not equal, FALSE otherwise.
@stable ICU 2.0
```

<a id="sym-1824590"></a>

## FieldPosition::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fieldpos.h, строка 186 · prototype

```
FieldPosition * FieldPosition::clone() const
```

Комментарий исходника

```
Clone this object.
Clones can be used concurrently in multiple threads.
If an error occurs, then NULL is returned.
The caller must delete the clone.

@return a clone of this object

@see getDynamicClassID
@stable ICU 2.8
```

<a id="sym-1824591"></a>

## FieldPosition::getField

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fieldpos.h, строка 193 · function

```
int32_t FieldPosition::getField(void) const
```

AST · строки 193–193

```
193 Возвращает fField
```

<a id="sym-1824592"></a>

## FieldPosition::getBeginIndex

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fieldpos.h, строка 200 · function

```
int32_t FieldPosition::getBeginIndex(void) const
```

AST · строки 200–200

```
200 Возвращает fBeginIndex
```

<a id="sym-1824593"></a>

## FieldPosition::getEndIndex

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fieldpos.h, строка 209 · function

```
int32_t FieldPosition::getEndIndex(void) const
```

AST · строки 209–209

```
209 Возвращает fEndIndex
```

<a id="sym-1824594"></a>

## FieldPosition::setField

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fieldpos.h, строка 216 · function

```
void FieldPosition::setField(int32_t f)
```

Выполняет присваивание fField из f. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 216–216

```
216 Записывает в fField значение f
```

<a id="sym-1824595"></a>

## FieldPosition::setBeginIndex

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fieldpos.h, строка 223 · function

```
void FieldPosition::setBeginIndex(int32_t bi)
```

Выполняет присваивание fBeginIndex из bi. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 223–223

```
223 Записывает в fBeginIndex значение bi
```

<a id="sym-1824596"></a>

## FieldPosition::setEndIndex

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fieldpos.h, строка 230 · function

```
void FieldPosition::setEndIndex(int32_t ei)
```

Выполняет присваивание fEndIndex из ei. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 230–230

```
230 Записывает в fEndIndex значение ei
```

<a id="sym-1824597"></a>

## FieldPosition::getDynamicClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fieldpos.h, строка 237 · prototype

```
UClassID FieldPosition::getDynamicClassID() const
```

Комментарий исходника

```
ICU "poor man's RTTI", returns a UClassID for the actual class.

@stable ICU 2.2
```

<a id="sym-1824598"></a>

## FieldPosition::getStaticClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fieldpos.h, строка 244 · prototype

```
UClassID U_EXPORT2 FieldPosition::getStaticClassID()
```

Комментарий исходника

```
ICU "poor man's RTTI", returns a UClassID for this class.

@stable ICU 2.2
```

<a id="sym-1824599"></a>

## FieldPosition::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fieldpos.h, строка 267 · function

```
FieldPosition & FieldPosition::operator =(const FieldPosition & copy)
```

AST · строки 267–273

```
269 Записывает в fField значение copy.fField
270 Записывает в fEndIndex значение copy.fEndIndex
271 Записывает в fBeginIndex значение copy.fBeginIndex
272 Возвращает *this
```

<a id="sym-1824600"></a>

## FieldPosition::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fieldpos.h, строка 276 · function

```
UBool FieldPosition::operator ==(const FieldPosition & copy) const
```

AST · строки 276–281

```
278 Возвращает (fField == copy.fField && fEndIndex == copy.fEndIndex && fBeginIndex == copy.fBeginIndex)
```

<a id="sym-1824601"></a>

## FieldPosition::operator !=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fieldpos.h, строка 284 · function

```
UBool FieldPosition::operator !=(const FieldPosition & copy) const
```

AST · строки 284–287

```
286 Возвращает !operator==(copy)
```

<a id="sym-1824602"></a>

## FilteredBreakIteratorBuilder::~FilteredBreakIteratorBuilder

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/filteredbrk.h, строка 42 · prototype

```
FilteredBreakIteratorBuilder::~FilteredBreakIteratorBuilder()
```

Комментарий исходника

```
destructor.
@stable ICU 56
```

<a id="sym-1824603"></a>

## FilteredBreakIteratorBuilder::createInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/filteredbrk.h, строка 56 · prototype

```
FilteredBreakIteratorBuilder * FilteredBreakIteratorBuilder::createInstance(const Locale & where,UErrorCode & status)
```

Комментарий исходника

```
Construct a FilteredBreakIteratorBuilder based on rules in a locale.
The rules are taken from CLDR exception data for the locale,
 see http://www.unicode.org/reports/tr35/tr35-general.html#Segmentation_Exceptions
 This is the equivalent of calling createInstance(UErrorCode&)
   and then repeatedly calling addNoBreakAfter(...) with the contents
   of the CLDR exception data.
@param where the locale.
@param status The error code.
@return the new builder
@stable ICU 56
```

<a id="sym-1824604"></a>

## FilteredBreakIteratorBuilder::createInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/filteredbrk.h, строка 67 · prototype

```
FilteredBreakIteratorBuilder * FilteredBreakIteratorBuilder::createInstance(UErrorCode & status)
```

Комментарий исходника

```
This function has been deprecated in favor of createEmptyInstance, which has
identical behavior.
@param status The error code.
@return the new builder
@deprecated ICU 60 use createEmptyInstance instead
@see createEmptyInstance()
```

<a id="sym-1824605"></a>

## FilteredBreakIteratorBuilder::createEmptyInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/filteredbrk.h, строка 77 · prototype

```
FilteredBreakIteratorBuilder * FilteredBreakIteratorBuilder::createEmptyInstance(UErrorCode & status)
```

Комментарий исходника

```
Construct an empty FilteredBreakIteratorBuilder.
In this state, it will not suppress any segment boundaries.
@param status The error code.
@return the new builder
@stable ICU 60
```

<a id="sym-1824606"></a>

## FilteredBreakIteratorBuilder::suppressBreakAfter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/filteredbrk.h, строка 89 · prototype

```
UBool FilteredBreakIteratorBuilder::suppressBreakAfter(const UnicodeString & string,UErrorCode & status)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1824607"></a>

## FilteredBreakIteratorBuilder::unsuppressBreakAfter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/filteredbrk.h, строка 102 · prototype

```
UBool FilteredBreakIteratorBuilder::unsuppressBreakAfter(const UnicodeString & string,UErrorCode & status)
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1824608"></a>

## FilteredBreakIteratorBuilder::build

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/filteredbrk.h, строка 113 · prototype

```
BreakIterator * FilteredBreakIteratorBuilder::build(BreakIterator * adoptBreakIterator,UErrorCode & status)
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1824609"></a>

## FilteredBreakIteratorBuilder::wrapIteratorWithFilter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/filteredbrk.h, строка 128 · function

```
BreakIterator * FilteredBreakIteratorBuilder::wrapIteratorWithFilter(BreakIterator * adoptBreakIterator,UErrorCode & status)
```

Возвращает результат build с аргументами adoptBreakIterator, status. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–130

```
129 Возвращает build(adoptBreakIterator, status)
```

<a id="sym-1824610"></a>

## FilteredBreakIteratorBuilder::FilteredBreakIteratorBuilder

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/filteredbrk.h, строка 137 · prototype

```
FilteredBreakIteratorBuilder::FilteredBreakIteratorBuilder()
```

Комментарий исходника

```
For subclass use
@stable ICU 56
```

<a id="sym-1824611"></a>

## Formattable::Formattable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 79 · prototype

```
Formattable::Formattable()
```

Комментарий исходника

```
Default constructor
@stable ICU 2.4
```

<a id="sym-1824612"></a>

## Formattable::Formattable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 87 · prototype

```
Formattable::Formattable(UDate d,ISDATE flag)
```

Комментарий исходника

```
Creates a Formattable object with a UDate instance.
@param d the UDate instance.
@param flag the flag to indicate this is a date. Always set it to kIsDate
@stable ICU 2.0
```

<a id="sym-1824613"></a>

## Formattable::Formattable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 94 · prototype

```
Formattable::Formattable(double d)
```

Комментарий исходника

```
Creates a Formattable object with a double number.
@param d the double number.
@stable ICU 2.0
```

<a id="sym-1824614"></a>

## Formattable::Formattable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 101 · prototype

```
Formattable::Formattable(int32_t l)
```

Комментарий исходника

```
Creates a Formattable object with a long number.
@param l the long number.
@stable ICU 2.0
```

<a id="sym-1824615"></a>

## Formattable::Formattable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 108 · prototype

```
Formattable::Formattable(int64_t ll)
```

Комментарий исходника

```
Creates a Formattable object with an int64_t number
@param ll the int64_t number.
@stable ICU 2.8
```

<a id="sym-1824616"></a>

## Formattable::Formattable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 117 · prototype

```
Formattable::Formattable(const char * strToCopy)
```

Комментарий исходника

```
Creates a Formattable object with a char string pointer.
Assumes that the char string is null terminated.
@param strToCopy the char string.
@stable ICU 2.0
```

<a id="sym-1824617"></a>

## Formattable::Formattable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 133 · prototype

```
Formattable::Formattable(StringPiece number,UErrorCode & status)
```

Комментарий исходника

```
Creates a Formattable object of an appropriate numeric type from a
a decimal number in string form.  The Formattable will retain the
full precision of the input in decimal format, even when it exceeds
what can be represented by a double or int64_t.

@param number  the unformatted (not localized) string representation
                    of the Decimal number.
@param status  the error code.  Possible errors include U_INVALID_FORMAT_ERROR
               if the format of the string does not conform to that of a
               decimal number.
@stable ICU 4.4
```

<a id="sym-1824618"></a>

## Formattable::Formattable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 140 · prototype

```
Formattable::Formattable(const UnicodeString & strToCopy)
```

Комментарий исходника

```
Creates a Formattable object with a UnicodeString object to copy from.
@param strToCopy the UnicodeString string.
@stable ICU 2.0
```

<a id="sym-1824619"></a>

## Formattable::Formattable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 147 · prototype

```
Formattable::Formattable(UnicodeString * strToAdopt)
```

Комментарий исходника

```
Creates a Formattable object with a UnicodeString object to adopt from.
@param strToAdopt the UnicodeString string.
@stable ICU 2.0
```

<a id="sym-1824620"></a>

## Formattable::Formattable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 155 · prototype

```
Formattable::Formattable(const Formattable * arrayToCopy,int32_t count)
```

Комментарий исходника

```
Creates a Formattable object with an array of Formattable objects.
@param arrayToCopy the Formattable object array.
@param count the array count.
@stable ICU 2.0
```

<a id="sym-1824621"></a>

## Formattable::Formattable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 162 · prototype

```
Formattable::Formattable(UObject * objectToAdopt)
```

Комментарий исходника

```
Creates a Formattable object that adopts the given UObject.
@param objectToAdopt the UObject to set this object to
@stable ICU 3.0
```

<a id="sym-1824622"></a>

## Formattable::Formattable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 168 · prototype

```
Formattable::Formattable(const Formattable &)
```

Комментарий исходника

```
Copy constructor.
@stable ICU 2.0
```

<a id="sym-1824623"></a>

## Formattable::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 175 · prototype

```
Formattable & Formattable::operator =(const Formattable & rhs)
```

Комментарий исходника

```
Assignment operator.
@param rhs   The Formattable object to copy into this object.
@stable ICU 2.0
```

<a id="sym-1824624"></a>

## Formattable::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 183 · prototype

```
UBool Formattable::operator ==(const Formattable & other) const
```

Комментарий исходника

```
Equality comparison.
@param other    the object to be compared with.
@return        TRUE if other are equal to this, FALSE otherwise.
@stable ICU 2.0
```

<a id="sym-1824625"></a>

## Formattable::operator !=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 191 · function

```
UBool Formattable::operator !=(const Formattable & other) const
```

AST · строки 191–192

```
192 Возвращает !operator==(other)
```

<a id="sym-1824626"></a>

## Formattable::~Formattable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 198 · prototype

```
Formattable::~Formattable()
```

Комментарий исходника

```
Destructor.
@stable ICU 2.0
```

<a id="sym-1824627"></a>

## Formattable::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 211 · prototype

```
Formattable * Formattable::clone() const
```

Комментарий исходника

```
Clone this object.
Clones can be used concurrently in multiple threads.
If an error occurs, then NULL is returned.
The caller must delete the clone.

@return a clone of this object

@see getDynamicClassID
@stable ICU 2.8
```

<a id="sym-1824628"></a>

## Formattable::getType

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 275 · prototype

```
Type Formattable::getType(void) const
```

Комментарий исходника

```
Gets the data type of this Formattable object.
@return    the data type of this Formattable object.
@stable ICU 2.0
```

<a id="sym-1824629"></a>

## Formattable::isNumeric

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 283 · prototype

```
UBool Formattable::isNumeric() const
```

Комментарий исходника

```
Returns TRUE if the data type of this Formattable object
is kDouble, kLong, or kInt64
@return TRUE if this is a pure numeric object
@stable ICU 3.0
```

<a id="sym-1824630"></a>

## Formattable::getDouble

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 291 · function

```
double Formattable::getDouble(void) const
```

AST · строки 291–291

```
291 Возвращает fValue.fDouble
```

<a id="sym-1824631"></a>

## Formattable::getDouble

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 305 · prototype

```
double Formattable::getDouble(UErrorCode & status) const
```

Комментарий исходника

```
Gets the double value of this object. If this object is of type
long, int64 or Decimal Number then a conversion is peformed, with
possible loss of precision.  If the type is kObject and the
object is a Measure, then the result of
getNumber().getDouble(status) is returned.  If this object is
neither a numeric type nor a Measure, then 0 is returned and
the status is set to U_INVALID_FORMAT_ERROR.
@param status the error code
@return the double value of this object.
@stable ICU 3.0
```

<a id="sym-1824632"></a>

## Formattable::getLong

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 313 · function

```
int32_t Formattable::getLong(void) const
```

AST · строки 313–313

```
313 Возвращает (int32_t)fValue.fInt64
```

<a id="sym-1824633"></a>

## Formattable::getLong

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 331 · prototype

```
int32_t Formattable::getLong(UErrorCode & status) const
```

Комментарий исходника

```
Gets the long value of this object. If the magnitude is too
large to fit in a long, then the maximum or minimum long value,
as appropriate, is returned and the status is set to
U_INVALID_FORMAT_ERROR.  If this object is of type kInt64 and
it fits within a long, then no precision is lost.  If it is of
type kDouble, then a conversion is peformed, with
truncation of any fractional part.  If the type is kObject and
the object is a Measure, then the result of
getNumber().getLong(status) is returned.  If this object is
neither a numeric type nor a Measure, then 0 is returned and
the status is set to U_INVALID_FORMAT_ERROR.
@param status the error code
@return    the long value of this object.
@stable ICU 3.0
```

<a id="sym-1824634"></a>

## Formattable::getInt64

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 339 · function

```
int64_t Formattable::getInt64(void) const
```

AST · строки 339–339

```
339 Возвращает fValue.fInt64
```

<a id="sym-1824635"></a>

## Formattable::getInt64

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 356 · prototype

```
int64_t Formattable::getInt64(UErrorCode & status) const
```

Комментарий исходника

```
Gets the int64 value of this object. If this object is of a numeric
type and the magnitude is too large to fit in an int64, then
the maximum or minimum int64 value, as appropriate, is returned
and the status is set to U_INVALID_FORMAT_ERROR.  If the
magnitude fits in an int64, then a casting conversion is
peformed, with truncation of any fractional part.  If the type
is kObject and the object is a Measure, then the result of
getNumber().getDouble(status) is returned.  If this object is
neither a numeric type nor a Measure, then 0 is returned and
the status is set to U_INVALID_FORMAT_ERROR.
@param status the error code
@return    the int64 value of this object.
@stable ICU 3.0
```

<a id="sym-1824636"></a>

## Formattable::getDate

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 364 · function

```
UDate Formattable::getDate() const
```

AST · строки 364–364

```
364 Возвращает fValue.fDate
```

<a id="sym-1824637"></a>

## Formattable::getDate

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 374 · prototype

```
UDate Formattable::getDate(UErrorCode & status) const
```

[Разбор связанной реализации](symbols-1825.md#sym-1824673)

Комментарий исходника

```
Gets the Date value of this object.  If the type is not a date,
status is set to U_INVALID_FORMAT_ERROR and the return value is
undefined.
@param status the error code.
@return    the Date value of this object.
@stable ICU 3.0
```

<a id="sym-1824638"></a>

## Formattable::getString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 383 · function

```
UnicodeString & Formattable::getString(UnicodeString & result) const
```

Границы Ctags · строки 383–384

```
384 Записывает в result значение *fValue.fString
384 Возвращает result
```

<a id="sym-1824639"></a>

## Formattable::getString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 395 · prototype

```
UnicodeString & Formattable::getString(UnicodeString & result,UErrorCode & status) const
```

Комментарий исходника

```
Gets the string value of this object. If the type is not a
string, status is set to U_INVALID_FORMAT_ERROR and a bogus
string is returned.
@param result    Output param to receive the Date value of this object.
@param status    the error code.
@return          A reference to 'result'.
@stable ICU 3.0
```

<a id="sym-1824640"></a>

## Formattable::getString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 404 · prototype

```
const UnicodeString & Formattable::getString(void) const
```

[Разбор связанной реализации](symbols-1825.md#sym-1824674)

Комментарий исходника

```
Gets a const reference to the string value of this object. If
this object is not of type kString then the result is
undefined.
@return   a const reference to the string value of this object.
@stable ICU 2.0
```

<a id="sym-1824641"></a>

## Formattable::getString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 414 · prototype

```
const UnicodeString & Formattable::getString(UErrorCode & status) const
```

Комментарий исходника

```
Gets a const reference to the string value of this object.  If
the type is not a string, status is set to
U_INVALID_FORMAT_ERROR and the result is a bogus string.
@param status    the error code.
@return   a const reference to the string value of this object.
@stable ICU 3.0
```

<a id="sym-1824642"></a>

## Formattable::getString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 422 · prototype

```
UnicodeString & Formattable::getString(void)
```

[Разбор связанной реализации](symbols-1825.md#sym-1824675)

Комментарий исходника

```
Gets a reference to the string value of this object. If this
object is not of type kString then the result is undefined.
@return   a reference to the string value of this object.
@stable ICU 2.0
```

<a id="sym-1824643"></a>

## Formattable::getString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 432 · prototype

```
UnicodeString & Formattable::getString(UErrorCode & status)
```

Комментарий исходника

```
Gets a reference to the string value of this object. If the
type is not a string, status is set to U_INVALID_FORMAT_ERROR
and the result is a bogus string.
@param status    the error code.
@return   a reference to the string value of this object.
@stable ICU 3.0
```

<a id="sym-1824644"></a>

## Formattable::getArray

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 441 · function

```
const Formattable * Formattable::getArray(int32_t & count) const
```

AST · строки 441–442

```
442 Записывает в count значение fValue.fArrayAndCount.fCount
442 Возвращает fValue.fArrayAndCount.fArray
```

<a id="sym-1824645"></a>

## Formattable::getArray

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 453 · prototype

```
const Formattable * Formattable::getArray(int32_t & count,UErrorCode & status) const
```

Комментарий исходника

```
Gets the array value and count of this object. If the type is
not an array, status is set to U_INVALID_FORMAT_ERROR, count is
set to 0, and the result is NULL.
@param count    fill-in with the count of this object.
@param status the error code.
@return         the array value of this object.
@stable ICU 3.0
```

<a id="sym-1824646"></a>

## Formattable::operator []

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 463 · function

```
Formattable & Formattable::operator [](int32_t index)
```

Возвращает результат индексирования fValue.fArrayAndCount.fArray значением index. Проверка допустимости индекса внутри оператора [] зависит от типа fValue.fArrayAndCount.fArray.

Границы Ctags · строки 463–463

```
463 Возвращает fValue.fArrayAndCount.fArray[index]
```

<a id="sym-1824647"></a>

## Formattable::getObject

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 471 · prototype

```
const UObject * Formattable::getObject() const
```

Комментарий исходника

```
Returns a pointer to the UObject contained within this
formattable, or NULL if this object does not contain a UObject.
@return a UObject pointer, or NULL
@stable ICU 3.0
```

<a id="sym-1824648"></a>

## Formattable::getDecimalNumber

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 491 · prototype

```
StringPiece Formattable::getDecimalNumber(UErrorCode & status)
```

Комментарий исходника

```
Returns a numeric string representation of the number contained within this
formattable, or NULL if this object does not contain numeric type.
For values obtained by parsing, the returned decimal number retains
the full precision and range of the original input, unconstrained by
the limits of a double floating point or a 64 bit int.

This function is not thread safe, and therfore is not declared const,
even though it is logically const.

Possible errors include U_MEMORY_ALLOCATION_ERROR, and
U_INVALID_STATE if the formattable object has not been set to
a numeric type.

@param status the error code.
@return the unformatted string representation of a number.
@stable ICU 4.4
```

<a id="sym-1824649"></a>

## Formattable::setDouble

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 499 · prototype

```
void Formattable::setDouble(double d)
```

Комментарий исходника

```
Sets the double value of this object and changes the type to
kDouble.
@param d    the new double value to be set.
@stable ICU 2.0
```

<a id="sym-1824650"></a>

## Formattable::setLong

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 507 · prototype

```
void Formattable::setLong(int32_t l)
```

Комментарий исходника

```
Sets the long value of this object and changes the type to
kLong.
@param l    the new long value to be set.
@stable ICU 2.0
```

<a id="sym-1824651"></a>

## Formattable::setInt64

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 515 · prototype

```
void Formattable::setInt64(int64_t ll)
```

Комментарий исходника

```
Sets the int64 value of this object and changes the type to
kInt64.
@param ll    the new int64 value to be set.
@stable ICU 2.8
```

<a id="sym-1824652"></a>

## Formattable::setDate

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 523 · prototype

```
void Formattable::setDate(UDate d)
```

Комментарий исходника

```
Sets the Date value of this object and changes the type to
kDate.
@param d    the new Date value to be set.
@stable ICU 2.0
```

<a id="sym-1824653"></a>

## Formattable::setString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 531 · prototype

```
void Formattable::setString(const UnicodeString & stringToCopy)
```

Комментарий исходника

```
Sets the string value of this object and changes the type to
kString.
@param stringToCopy    the new string value to be set.
@stable ICU 2.0
```

<a id="sym-1824654"></a>

## Formattable::setArray

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 540 · prototype

```
void Formattable::setArray(const Formattable * array,int32_t count)
```

Комментарий исходника

```
Sets the array value and count of this object and changes the
type to kArray.
@param array    the array value.
@param count    the number of array elements to be copied.
@stable ICU 2.0
```

<a id="sym-1824655"></a>

## Formattable::adoptString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 548 · prototype

```
void Formattable::adoptString(UnicodeString * stringToAdopt)
```

Комментарий исходника

```
Sets and adopts the string value and count of this object and
changes the type to kArray.
@param stringToAdopt    the new string value to be adopted.
@stable ICU 2.0
```

<a id="sym-1824656"></a>

## Formattable::adoptArray

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 555 · prototype

```
void Formattable::adoptArray(Formattable * array,int32_t count)
```

Комментарий исходника

```
Sets and adopts the array value and count of this object and
changes the type to kArray.
@stable ICU 2.0
```

<a id="sym-1824657"></a>

## Formattable::adoptObject

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 564 · prototype

```
void Formattable::adoptObject(UObject * objectToAdopt)
```

Комментарий исходника

```
Sets and adopts the UObject value of this object and changes
the type to kObject.  After this call, the caller must not
delete the given object.
@param objectToAdopt the UObject value to be adopted
@stable ICU 3.0
```

<a id="sym-1824658"></a>

## Formattable::setDecimalNumber

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 580 · prototype

```
void Formattable::setDecimalNumber(StringPiece numberString,UErrorCode & status)
```

Комментарий исходника

```
Sets the the numeric value from a decimal number string, and changes
the type to to a numeric type appropriate for the number.
The syntax of the number is a "numeric string"
as defined in the Decimal Arithmetic Specification, available at
http://speleotrove.com/decimal
The full precision and range of the input number will be retained,
even when it exceeds what can be represented by a double or an int64.

@param numberString  a string representation of the unformatted decimal number.
@param status        the error code.  Set to U_INVALID_FORMAT_ERROR if the
                     incoming string is not a valid decimal number.
@stable ICU 4.4
```

<a id="sym-1824659"></a>

## Formattable::getDynamicClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 588 · prototype

```
UClassID Formattable::getDynamicClassID() const
```

Комментарий исходника

```
ICU "poor man's RTTI", returns a UClassID for the actual class.

@stable ICU 2.2
```

<a id="sym-1824660"></a>

## Formattable::getStaticClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 595 · prototype

```
UClassID U_EXPORT2 Formattable::getStaticClassID()
```

Комментарий исходника

```
ICU "poor man's RTTI", returns a UClassID for this class.

@stable ICU 2.2
```

<a id="sym-1824661"></a>

## Formattable::fromUFormattable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 604 · prototype

```
Formattable * Formattable::fromUFormattable(UFormattable * fmt)
```

[Разбор связанной реализации](symbols-1825.md#sym-1824679)

Комментарий исходника

```
Convert the UFormattable to a Formattable.  Internally, this is a reinterpret_cast.
@param fmt a valid UFormattable
@return the UFormattable as a Formattable object pointer.  This is an alias to the original
UFormattable, and so is only valid while the original argument remains in scope.
@stable ICU 52
```

<a id="sym-1824662"></a>

## Formattable::fromUFormattable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 613 · prototype

```
const Formattable * Formattable::fromUFormattable(const UFormattable * fmt)
```

[Разбор связанной реализации](symbols-1825.md#sym-1824680)

Комментарий исходника

```
Convert the const UFormattable to a const Formattable.  Internally, this is a reinterpret_cast.
@param fmt a valid UFormattable
@return the UFormattable as a Formattable object pointer.  This is an alias to the original
UFormattable, and so is only valid while the original argument remains in scope.
@stable ICU 52
```

<a id="sym-1824663"></a>

## Formattable::toUFormattable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 621 · prototype

```
UFormattable * Formattable::toUFormattable()
```

[Разбор связанной реализации](symbols-1825.md#sym-1824677)

Комментарий исходника

```
Convert this object pointer to a UFormattable.
@return this object as a UFormattable pointer.   This is an alias to this object,
and so is only valid while this object remains in scope.
@stable ICU 52
```

<a id="sym-1824664"></a>

## Formattable::toUFormattable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 629 · prototype

```
const UFormattable * Formattable::toUFormattable() const
```

[Разбор связанной реализации](symbols-1825.md#sym-1824678)

Комментарий исходника

```
Convert this object pointer to a UFormattable.
@return this object as a UFormattable pointer.   This is an alias to this object,
and so is only valid while this object remains in scope.
@stable ICU 52
```

<a id="sym-1824665"></a>

## Formattable::getLong

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 638 · prototype

```
int32_t Formattable::getLong(UErrorCode * status) const
```

[Разбор связанной реализации](symbols-1825.md#sym-1824676)

Комментарий исходника

```
Deprecated variant of getLong(UErrorCode&).
@param status the error code
@return the long value of this object.
@deprecated ICU 3.0 use getLong(UErrorCode&) instead
```

<a id="sym-1824666"></a>

## Formattable::getDecimalQuantity

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 650 · function

```
number::impl::DecimalQuantity * Formattable::getDecimalQuantity() const
```

AST · строки 650–650

```
650 Возвращает fDecimalQuantity
```

<a id="sym-1824667"></a>

## Formattable::populateDecimalQuantity

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 656 · prototype

```
void Formattable::populateDecimalQuantity(number::impl::DecimalQuantity & output,UErrorCode & status) const
```

Комментарий исходника

```
Export the value of this Formattable to a DecimalQuantity.
@internal
```

<a id="sym-1824668"></a>

## Formattable::adoptDecimalQuantity

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 664 · prototype

```
void Formattable::adoptDecimalQuantity(number::impl::DecimalQuantity * dq)
```

Комментарий исходника

```
Adopt, and set value from, a DecimalQuantity
    Internal Function, do not use.
 @param dq the DecimalQuantity to be adopted
 @internal
```

<a id="sym-1824669"></a>

## Formattable::internalGetCharString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 672 · prototype

```
CharString * Formattable::internalGetCharString(UErrorCode & status)
```

Комментарий исходника

```
Internal function to return the CharString pointer.
@param status error code
@return pointer to the CharString - may become invalid if the object is modified
@internal
```

<a id="sym-1824670"></a>

## Formattable::dispose

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 681 · prototype

```
void Formattable::dispose(void)
```

Комментарий исходника

```
Cleans up the memory for unwanted values.  For example, the adopted
string or array objects.
```

<a id="sym-1824671"></a>

## Formattable::init

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 686 · prototype

```
void Formattable::init()
```

Комментарий исходника

```
Common initialization, for use by constructors.
```

<a id="sym-1824672"></a>

## Formattable::getBogus

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 688 · prototype

```
UnicodeString * Formattable::getBogus() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1824673"></a>

## Formattable::getDate

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 710 · function

```
UDate Formattable::getDate(UErrorCode & status) const
```

AST · строки 710–718

```
711 Если (fType != kDate)
712   Если (U_SUCCESS(status))
713     Записывает в status значение U_INVALID_FORMAT_ERROR
715   Возвращает 0
717 Возвращает fValue.fDate
```

<a id="sym-1824674"></a>

## Formattable::getString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 720 · function

```
const UnicodeString & Formattable::getString(void) const
```

Границы Ctags · строки 720–722

```
721 Возвращает *fValue.fString
```

<a id="sym-1824675"></a>

## Formattable::getString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 724 · function

```
UnicodeString & Formattable::getString(void)
```

Границы Ctags · строки 724–726

```
725 Возвращает *fValue.fString
```

<a id="sym-1824676"></a>

## Formattable::getLong

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 729 · function

```
int32_t Formattable::getLong(UErrorCode * status) const
```

Возвращает результат getLong с аргументами *status. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 729–731

```
730 Возвращает getLong(*status)
```

<a id="sym-1824677"></a>

## Formattable::toUFormattable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 734 · function

```
UFormattable * Formattable::toUFormattable()
```

AST · строки 734–736

```
735 Возвращает reinterpret_cast<UFormattable*>(this)
```

<a id="sym-1824678"></a>

## Formattable::toUFormattable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 738 · function

```
const UFormattable * Formattable::toUFormattable() const
```

AST · строки 738–740

```
739 Возвращает reinterpret_cast<const UFormattable*>(this)
```

<a id="sym-1824679"></a>

## Formattable::fromUFormattable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 742 · function

```
Formattable * Formattable::fromUFormattable(UFormattable * fmt)
```

AST · строки 742–744

```
743 Возвращает reinterpret_cast<Formattable *>(fmt)
```

<a id="sym-1824680"></a>

## Formattable::fromUFormattable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/fmtable.h, строка 746 · function

```
const Formattable * Formattable::fromUFormattable(const UFormattable * fmt)
```

AST · строки 746–748

```
747 Возвращает reinterpret_cast<const Formattable *>(fmt)
```

<a id="sym-1824681"></a>

## Format::~Format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/format.h, строка 102 · prototype

```
Format::~Format()
```

Комментарий исходника

```
Destructor
@stable ICU 2.4
```

<a id="sym-1824682"></a>

## Format::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/format.h, строка 112 · prototype

```
UBool Format::operator ==(const Format & other) const
```

Явное объявление · строки 112–112

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-1824683"></a>

## Format::operator !=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/format.h, строка 121 · function

```
UBool Format::operator !=(const Format & other) const
```

AST · строки 121–121

```
121 Возвращает !operator==(other)
```

<a id="sym-1824684"></a>

## Format::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/format.h, строка 129 · prototype

```
Format * Format::clone() const
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1824685"></a>

## Format::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/format.h, строка 141 · prototype

```
UnicodeString & Format::format(const Formattable & obj,UnicodeString & appendTo,UErrorCode & status) const
```

Комментарий исходника

```
Formats an object to produce a string.

@param obj       The object to format.
@param appendTo  Output parameter to receive result.
                 Result is appended to existing contents.
@param status    Output parameter filled in with success or failure status.
@return          Reference to 'appendTo' parameter.
@stable ICU 2.0
```

<a id="sym-1824686"></a>

## Format::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/format.h, строка 161 · prototype

```
UnicodeString & Format::format(const Formattable & obj,UnicodeString & appendTo,FieldPosition & pos,UErrorCode & status) const
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1824687"></a>

## Format::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/format.h, строка 181 · prototype

```
UnicodeString & Format::format(const Formattable & obj,UnicodeString & appendTo,FieldPositionIterator * posIter,UErrorCode & status) const
```

Комментарий исходника

```
Format an object to produce a string.  Subclasses should override this
method. This method allows polymorphic formatting of Formattable objects.
If a subclass of Format receives a Formattable object type it doesn't
handle (e.g., if a numeric Formattable is passed to a DateFormat object)
then it returns a failing UErrorCode.

@param obj       The object to format.
@param appendTo  Output parameter to receive result.
                 Result is appended to existing contents.
@param posIter   On return, can be used to iterate over positions
                 of fields generated by this format call.
@param status    Output param filled with success/failure status.
@return          Reference to 'appendTo' parameter.
@stable ICU 4.4
```

<a id="sym-1824688"></a>

## Format::parseObject

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/format.h, строка 225 · prototype

```
void Format::parseObject(const UnicodeString & source,Formattable & result,ParsePosition & parse_pos) const
```

Явное объявление · строки 225–225

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1824689"></a>

## Format::parseObject

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/format.h, строка 241 · prototype

```
void Format::parseObject(const UnicodeString & source,Formattable & result,UErrorCode & status) const
```

Комментарий исходника

```
Parses a string to produce an object. This is a convenience method
which calls the pure virtual parseObject() method, and returns a
failure UErrorCode if the ParsePosition indicates failure.

@param source    The string to be parsed into an object.
@param result    Formattable to be set to the parse result.
                 If parse fails, return contents are undefined.
@param status    Output param to be filled with success/failure
                 result code.
@stable ICU 2.0
```

<a id="sym-1824690"></a>

## Format::getLocale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/format.h, строка 251 · prototype

```
Locale Format::getLocale(ULocDataLocaleType type,UErrorCode & status) const
```

Комментарий исходника

```
Get the locale for this format object. You can choose between valid and actual locale.
 @param type type of the locale we're looking for (valid or actual) 
 @param status error code for the operation
 @return the locale
 @stable ICU 2.8
```

<a id="sym-1824691"></a>

## Format::getLocaleID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/format.h, строка 260 · prototype

```
const char * Format::getLocaleID(ULocDataLocaleType type,UErrorCode & status) const
```

Комментарий исходника

```
Get the locale for this format object. You can choose between valid and actual locale.
 @param type type of the locale we're looking for (valid or actual) 
 @param status error code for the operation
 @return the locale
 @internal
```

<a id="sym-1824692"></a>

## Format::setLocaleIDs

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/format.h, строка 265 · prototype

```
void Format::setLocaleIDs(const char * valid,const char * actual)
```

Комментарий исходника

```
@stable ICU 2.8
```

<a id="sym-1824693"></a>

## Format::Format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/format.h, строка 272 · prototype

```
Format::Format()
```

Комментарий исходника

```
Default constructor for subclass use only.  Does nothing.
@stable ICU 2.0
```

<a id="sym-1824694"></a>

## Format::Format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/format.h, строка 277 · prototype

```
Format::Format(const Format &)
```

Комментарий исходника

```
@stable ICU 2.0
```

<a id="sym-1824695"></a>

## Format::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/format.h, строка 282 · prototype

```
Format & Format::operator =(const Format &)
```

Комментарий исходника

```
@stable ICU 2.0
```

<a id="sym-1824696"></a>

## Format::syntaxError

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/format.h, строка 293 · prototype

```
void Format::syntaxError(const UnicodeString & pattern,int32_t pos,UParseError & parseError)
```

Комментарий исходника

```
Simple function for initializing a UParseError from a UnicodeString.

@param pattern The pattern to copy into the parseError
@param pos The position in pattern where the error occured
@param parseError The UParseError object to fill in
@stable ICU 2.4
```

<a id="sym-1824697"></a>

## ConstrainedFieldPosition::ConstrainedFieldPosition

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/formattedvalue.h, строка 50 · prototype

```
ConstrainedFieldPosition::ConstrainedFieldPosition()
```

Комментарий исходника

```
Initializes a ConstrainedFieldPosition.

By default, the ConstrainedFieldPosition has no iteration constraints.

@draft ICU 64
```

<a id="sym-1824698"></a>

## ConstrainedFieldPosition::~ConstrainedFieldPosition

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/formattedvalue.h, строка 53 · prototype

```
ConstrainedFieldPosition::~ConstrainedFieldPosition()
```

Комментарий исходника

```
@draft ICU 64
```

<a id="sym-1824699"></a>

## ConstrainedFieldPosition::reset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/formattedvalue.h, строка 63 · prototype

```
void ConstrainedFieldPosition::reset()
```

Комментарий исходника

```
Resets this ConstrainedFieldPosition to its initial state, as if it were newly created:

- Removes any constraints that may have been set on the instance.
- Resets the iteration position.

@draft ICU 64
```

<a id="sym-1824700"></a>

## ConstrainedFieldPosition::constrainCategory

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/formattedvalue.h, строка 87 · prototype

```
void ConstrainedFieldPosition::constrainCategory(int32_t category)
```

Комментарий исходника

```
Sets a constraint on the field category.

When this instance of ConstrainedFieldPosition is passed to FormattedValue#nextPosition,
positions are skipped unless they have the given category.

Any previously set constraints are cleared.

For example, to loop over only the number-related fields:

    ConstrainedFieldPosition cfpos;
    cfpos.constrainCategory(UFIELDCATEGORY_NUMBER_FORMAT);
    while (fmtval.nextPosition(cfpos, status)) {
        // handle the number-related field position
    }

Changing the constraint while in the middle of iterating over a FormattedValue
does not generally have well-defined behavior.

@param category The field category to fix when iterating.
@draft ICU 64
```

<a id="sym-1824701"></a>

## ConstrainedFieldPosition::constrainField

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/formattedvalue.h, строка 112 · prototype

```
void ConstrainedFieldPosition::constrainField(int32_t category,int32_t field)
```

Комментарий исходника

```
Sets a constraint on the category and field.

When this instance of ConstrainedFieldPosition is passed to FormattedValue#nextPosition,
positions are skipped unless they have the given category and field.

Any previously set constraints are cleared.

For example, to loop over all grouping separators:

    ConstrainedFieldPosition cfpos;
    cfpos.constrainField(UFIELDCATEGORY_NUMBER_FORMAT, UNUM_GROUPING_SEPARATOR_FIELD);
    while (fmtval.nextPosition(cfpos, status)) {
        // handle the grouping separator position
    }

Changing the constraint while in the middle of iterating over a FormattedValue
does not generally have well-defined behavior.

@param category The field category to fix when iterating.
@param field The field to fix when iterating.
@draft ICU 64
```

<a id="sym-1824702"></a>

## ConstrainedFieldPosition::getCategory

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/formattedvalue.h, строка 123 · function

```
int32_t ConstrainedFieldPosition::getCategory() const
```

AST · строки 123–125

```
124 Возвращает fCategory
```

<a id="sym-1824703"></a>

## ConstrainedFieldPosition::getField

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/formattedvalue.h, строка 136 · function

```
int32_t ConstrainedFieldPosition::getField() const
```

AST · строки 136–138

```
137 Возвращает fField
```

<a id="sym-1824704"></a>

## ConstrainedFieldPosition::getStart

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/formattedvalue.h, строка 148 · function

```
int32_t ConstrainedFieldPosition::getStart() const
```

AST · строки 148–150

```
149 Возвращает fStart
```

<a id="sym-1824705"></a>

## ConstrainedFieldPosition::getLimit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/formattedvalue.h, строка 160 · function

```
int32_t ConstrainedFieldPosition::getLimit() const
```

AST · строки 160–162

```
161 Возвращает fLimit
```

<a id="sym-1824706"></a>

## ConstrainedFieldPosition::getInt64IterationContext

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/formattedvalue.h, строка 179 · function

```
int64_t ConstrainedFieldPosition::getInt64IterationContext() const
```

AST · строки 179–181

```
180 Возвращает fContext
```

<a id="sym-1824707"></a>

## ConstrainedFieldPosition::setInt64IterationContext

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/formattedvalue.h, строка 191 · prototype

```
void ConstrainedFieldPosition::setInt64IterationContext(int64_t context)
```

Комментарий исходника

```
Sets an int64 that FormattedValue implementations may use for storage.

Intended to be used by FormattedValue implementations.

@param context The new iteration context.
@draft ICU 64
```

<a id="sym-1824708"></a>

## ConstrainedFieldPosition::matchesField

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/formattedvalue.h, строка 203 · prototype

```
UBool ConstrainedFieldPosition::matchesField(int32_t category,int32_t field) const
```

Комментарий исходника

```
Determines whether a given field should be included given the
constraints.

Intended to be used by FormattedValue implementations.

@param category The category to test.
@param field The field to test.
@draft ICU 64
```

<a id="sym-1824709"></a>

## ConstrainedFieldPosition::setState

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/formattedvalue.h, строка 219 · prototype

```
void ConstrainedFieldPosition::setState(int32_t category,int32_t field,int32_t start,int32_t limit)
```

Комментарий исходника

```
Sets new values for the primary public getters.

Intended to be used by FormattedValue implementations.

It is up to the implementation to ensure that the user-requested
constraints are satisfied. This method does not check!

@param category The new field category.
@param field The new field.
@param start The new inclusive start index.
@param limit The new exclusive end index.
@draft ICU 64
```

<a id="sym-1824710"></a>

## FormattedValue::~FormattedValue

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/formattedvalue.h, строка 244 · prototype

```
FormattedValue::~FormattedValue()
```

Комментарий исходника

```
@draft ICU 64
```

<a id="sym-1824711"></a>

## FormattedValue::toString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/formattedvalue.h, строка 256 · prototype

```
UnicodeString FormattedValue::toString(UErrorCode & status) const
```

Явное объявление · строки 256–256

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1824712"></a>

## FormattedValue::toTempString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/formattedvalue.h, строка 272 · prototype

```
UnicodeString FormattedValue::toTempString(UErrorCode & status) const
```

Явное объявление · строки 272–272

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1824713"></a>

## FormattedValue::appendTo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/formattedvalue.h, строка 285 · prototype

```
Appendable & FormattedValue::appendTo(Appendable & appendable,UErrorCode & status) const
```

Явное объявление · строки 285–285

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1824714"></a>

## FormattedValue::nextPosition

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/formattedvalue.h, строка 309 · prototype

```
UBool FormattedValue::nextPosition(ConstrainedFieldPosition & cfpos,UErrorCode & status) const
```

Явное объявление · строки 309–309

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1824715"></a>

## GenderInfo_initCache

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gender.h, строка 39 · prototype

```
U_NAMESPACE_BEGIN void U_CALLCONV GenderInfo_initCache(UErrorCode & status)
```

Комментарий исходника

```
\internal Forward Declaration
```

<a id="sym-1824716"></a>

## GenderInfo::getInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gender.h, строка 63 · prototype

```
const GenderInfo * U_EXPORT2 GenderInfo::getInstance(const Locale & locale,UErrorCode & status)
```

Комментарий исходника

```
Provides access to the predefined GenderInfo object for a given
locale.

@param locale  The locale for which a <code>GenderInfo</code> object is
               returned.
@param status  Output param set to success/failure code on exit, which
               must not indicate a failure before the function call.
@return        The predefined <code>GenderInfo</code> object pointer for
               this locale. The returned object is immutable, so it is
               declared as const. Caller does not own the returned
               pointer, so it must not attempt to free it.
@stable ICU 50
```

<a id="sym-1824717"></a>

## GenderInfo::getListGender

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gender.h, строка 76 · prototype

```
UGender GenderInfo::getListGender(const UGender * genders,int32_t length,UErrorCode & status) const
```

Комментарий исходника

```
Determines the gender of a list as a whole given the gender of each
of the elements.

@param genders the gender of each element in the list.
@param length the length of gender array.
@param status  Output param set to success/failure code on exit, which
               must not indicate a failure before the function call.
@return        the gender of the whole list.
@stable ICU 50
```

<a id="sym-1824718"></a>

## GenderInfo::~GenderInfo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gender.h, строка 83 · prototype

```
GenderInfo::~GenderInfo()
```

Комментарий исходника

```
Destructor.

@stable ICU 50
```

<a id="sym-1824719"></a>

## GenderInfo::GenderInfo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gender.h, строка 92 · prototype

```
GenderInfo::GenderInfo(const GenderInfo & other)
```

Комментарий исходника

```
Copy constructor. One object per locale invariant. Clients
must never copy GenderInfo objects.
```

<a id="sym-1824720"></a>

## GenderInfo::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gender.h, строка 97 · prototype

```
GenderInfo & GenderInfo::operator =(const GenderInfo &)
```

Комментарий исходника

```
Assignment operator. Not applicable to immutable objects.
```

<a id="sym-1824721"></a>

## GenderInfo::GenderInfo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gender.h, строка 99 · prototype

```
GenderInfo::GenderInfo()
```

Вхождение вызова · строки 99–99

```
99 В теле другой функции вызывается GenderInfo(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1824722"></a>

## GenderInfo::getNeutralInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gender.h, строка 101 · prototype

```
const GenderInfo * GenderInfo::getNeutralInstance()
```

Реализация для этой записи пока не установлена.

<a id="sym-1824723"></a>

## GenderInfo::getMixedNeutralInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gender.h, строка 103 · prototype

```
const GenderInfo * GenderInfo::getMixedNeutralInstance()
```

Реализация для этой записи пока не установлена.

<a id="sym-1824724"></a>

## GenderInfo::getMaleTaintsInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gender.h, строка 105 · prototype

```
const GenderInfo * GenderInfo::getMaleTaintsInstance()
```

Реализация для этой записи пока не установлена.

<a id="sym-1824725"></a>

## GenderInfo::loadInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gender.h, строка 107 · prototype

```
const GenderInfo * GenderInfo::loadInstance(const Locale & locale,UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824726"></a>

## GregorianCalendar::GregorianCalendar

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gregocal.h, строка 171 · prototype

```
GregorianCalendar::GregorianCalendar(UErrorCode & success)
```

Комментарий исходника

```
Constructs a default GregorianCalendar using the current time in the default time
zone with the default locale.

@param success  Indicates the status of GregorianCalendar object construction.
                Returns U_ZERO_ERROR if constructed successfully.
@stable ICU 2.0
```

<a id="sym-1824727"></a>

## GregorianCalendar::GregorianCalendar

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gregocal.h, строка 183 · prototype

```
GregorianCalendar::GregorianCalendar(TimeZone * zoneToAdopt,UErrorCode & success)
```

Комментарий исходника

```
Constructs a GregorianCalendar based on the current time in the given time zone
with the default locale. Clients are no longer responsible for deleting the given
time zone object after it's adopted.

@param zoneToAdopt     The given timezone.
@param success  Indicates the status of GregorianCalendar object construction.
                Returns U_ZERO_ERROR if constructed successfully.
@stable ICU 2.0
```

<a id="sym-1824728"></a>

## GregorianCalendar::GregorianCalendar

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gregocal.h, строка 194 · prototype

```
GregorianCalendar::GregorianCalendar(const TimeZone & zone,UErrorCode & success)
```

Комментарий исходника

```
Constructs a GregorianCalendar based on the current time in the given time zone
with the default locale.

@param zone     The given timezone.
@param success  Indicates the status of GregorianCalendar object construction.
                Returns U_ZERO_ERROR if constructed successfully.
@stable ICU 2.0
```

<a id="sym-1824729"></a>

## GregorianCalendar::GregorianCalendar

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gregocal.h, строка 205 · prototype

```
GregorianCalendar::GregorianCalendar(const Locale & aLocale,UErrorCode & success)
```

Комментарий исходника

```
Constructs a GregorianCalendar based on the current time in the default time zone
with the given locale.

@param aLocale  The given locale.
@param success  Indicates the status of GregorianCalendar object construction.
                Returns U_ZERO_ERROR if constructed successfully.
@stable ICU 2.0
```

<a id="sym-1824730"></a>

## GregorianCalendar::GregorianCalendar

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gregocal.h, строка 218 · prototype

```
GregorianCalendar::GregorianCalendar(TimeZone * zoneToAdopt,const Locale & aLocale,UErrorCode & success)
```

Комментарий исходника

```
Constructs a GregorianCalendar based on the current time in the given time zone
with the given locale. Clients are no longer responsible for deleting the given
time zone object after it's adopted.

@param zoneToAdopt     The given timezone.
@param aLocale  The given locale.
@param success  Indicates the status of GregorianCalendar object construction.
                Returns U_ZERO_ERROR if constructed successfully.
@stable ICU 2.0
```

<a id="sym-1824731"></a>

## GregorianCalendar::GregorianCalendar

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gregocal.h, строка 230 · prototype

```
GregorianCalendar::GregorianCalendar(const TimeZone & zone,const Locale & aLocale,UErrorCode & success)
```

Комментарий исходника

```
Constructs a GregorianCalendar based on the current time in the given time zone
with the given locale.

@param zone     The given timezone.
@param aLocale  The given locale.
@param success  Indicates the status of GregorianCalendar object construction.
                Returns U_ZERO_ERROR if constructed successfully.
@stable ICU 2.0
```

<a id="sym-1824732"></a>

## GregorianCalendar::GregorianCalendar

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gregocal.h, строка 244 · prototype

```
GregorianCalendar::GregorianCalendar(int32_t year,int32_t month,int32_t date,UErrorCode & success)
```

Комментарий исходника

```
Constructs a GregorianCalendar with the given AD date set in the default time
zone with the default locale.

@param year     The value used to set the YEAR time field in the calendar.
@param month    The value used to set the MONTH time field in the calendar. Month
                value is 0-based. e.g., 0 for January.
@param date     The value used to set the DATE time field in the calendar.
@param success  Indicates the status of GregorianCalendar object construction.
                Returns U_ZERO_ERROR if constructed successfully.
@stable ICU 2.0
```

<a id="sym-1824733"></a>

## GregorianCalendar::GregorianCalendar

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gregocal.h, строка 260 · prototype

```
GregorianCalendar::GregorianCalendar(int32_t year,int32_t month,int32_t date,int32_t hour,int32_t minute,UErrorCode & success)
```

Комментарий исходника

```
Constructs a GregorianCalendar with the given AD date and time set for the
default time zone with the default locale.

@param year     The value used to set the YEAR time field in the calendar.
@param month    The value used to set the MONTH time field in the calendar. Month
                value is 0-based. e.g., 0 for January.
@param date     The value used to set the DATE time field in the calendar.
@param hour     The value used to set the HOUR_OF_DAY time field in the calendar.
@param minute   The value used to set the MINUTE time field in the calendar.
@param success  Indicates the status of GregorianCalendar object construction.
                Returns U_ZERO_ERROR if constructed successfully.
@stable ICU 2.0
```

<a id="sym-1824734"></a>

## GregorianCalendar::GregorianCalendar

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gregocal.h, строка 277 · prototype

```
GregorianCalendar::GregorianCalendar(int32_t year,int32_t month,int32_t date,int32_t hour,int32_t minute,int32_t second,UErrorCode & success)
```

Комментарий исходника

```
Constructs a GregorianCalendar with the given AD date and time set for the
default time zone with the default locale.

@param year     The value used to set the YEAR time field in the calendar.
@param month    The value used to set the MONTH time field in the calendar. Month
                value is 0-based. e.g., 0 for January.
@param date     The value used to set the DATE time field in the calendar.
@param hour     The value used to set the HOUR_OF_DAY time field in the calendar.
@param minute   The value used to set the MINUTE time field in the calendar.
@param second   The value used to set the SECOND time field in the calendar.
@param success  Indicates the status of GregorianCalendar object construction.
                Returns U_ZERO_ERROR if constructed successfully.
@stable ICU 2.0
```

<a id="sym-1824735"></a>

## GregorianCalendar::~GregorianCalendar

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gregocal.h, строка 283 · prototype

```
GregorianCalendar::~GregorianCalendar()
```

Комментарий исходника

```
Destructor
@stable ICU 2.0
```

<a id="sym-1824736"></a>

## GregorianCalendar::GregorianCalendar

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gregocal.h, строка 290 · prototype

```
GregorianCalendar::GregorianCalendar(const GregorianCalendar & source)
```

Комментарий исходника

```
Copy constructor
@param source    the object to be copied.
@stable ICU 2.0
```

<a id="sym-1824737"></a>

## GregorianCalendar::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gregocal.h, строка 297 · prototype

```
GregorianCalendar & GregorianCalendar::operator =(const GregorianCalendar & right)
```

Комментарий исходника

```
Default assignment operator
@param right    the object to be copied.
@stable ICU 2.0
```

<a id="sym-1824738"></a>

## GregorianCalendar::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gregocal.h, строка 304 · prototype

```
Calendar * GregorianCalendar::clone(void) const
```

Комментарий исходника

```
Create and return a polymorphic copy of this calendar.
@return    return a polymorphic copy of this calendar.
@stable ICU 2.0
```

<a id="sym-1824739"></a>

## GregorianCalendar::setGregorianChange

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gregocal.h, строка 315 · prototype

```
void GregorianCalendar::setGregorianChange(UDate date,UErrorCode & success)
```

Комментарий исходника

```
Sets the GregorianCalendar change date. This is the point when the switch from
Julian dates to Gregorian dates occurred. Default is 00:00:00 local time, October
15, 1582. Previous to this time and date will be Julian dates.

@param date     The given Gregorian cutover date.
@param success  Output param set to success/failure code on exit.
@stable ICU 2.0
```

<a id="sym-1824740"></a>

## GregorianCalendar::getGregorianChange

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gregocal.h, строка 325 · prototype

```
UDate GregorianCalendar::getGregorianChange(void) const
```

Комментарий исходника

```
Gets the Gregorian Calendar change date. This is the point when the switch from
Julian dates to Gregorian dates occurred. Default is 00:00:00 local time, October
15, 1582. Previous to this time and date will be Julian dates.

@return   The Gregorian cutover time for this calendar.
@stable ICU 2.0
```

<a id="sym-1824741"></a>

## GregorianCalendar::isLeapYear

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gregocal.h, строка 342 · prototype

```
UBool GregorianCalendar::isLeapYear(int32_t year) const
```

Комментарий исходника

```
Return true if the given year is a leap year. Determination of whether a year is
a leap year is actually very complicated. We do something crude and mostly
correct here, but for a real determination you need a lot of contextual
information. For example, in Sweden, the change from Julian to Gregorian happened
in a complex way resulting in missed leap years and double leap years between
1700 and 1753. Another example is that after the start of the Julian calendar in
45 B.C., the leap years did not regularize until 8 A.D. This method ignores these
quirks, and pays attention only to the Julian onset date and the Gregorian
cutover (which can be changed).

@param year  The given year.
@return      True if the given year is a leap year; false otherwise.
@stable ICU 2.0
```

<a id="sym-1824742"></a>

## GregorianCalendar::isEquivalentTo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gregocal.h, строка 351 · prototype

```
UBool GregorianCalendar::isEquivalentTo(const Calendar & other) const
```

Комментарий исходника

```
Returns TRUE if the given Calendar object is equivalent to this
one.  Calendar override.

@param other the Calendar to be compared with this Calendar   
@stable ICU 2.4
```

<a id="sym-1824743"></a>

## GregorianCalendar::roll

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gregocal.h, строка 364 · prototype

```
void GregorianCalendar::roll(EDateFields field,int32_t amount,UErrorCode & status)
```

Комментарий исходника

```
(Overrides Calendar) Rolls up or down by the given amount in the specified field.
For more information, see the documentation for Calendar::roll().

@param field   The time field.
@param amount  Indicates amount to roll.
@param status  Output param set to success/failure code on exit. If any value
               previously set in the time field is invalid, this will be set to
               an error status.
@deprecated ICU 2.6. Use roll(UCalendarDateFields field, int32_t amount, UErrorCode& status) instead.
```

<a id="sym-1824744"></a>

## GregorianCalendar::roll

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gregocal.h, строка 377 · prototype

```
void GregorianCalendar::roll(UCalendarDateFields field,int32_t amount,UErrorCode & status)
```

Комментарий исходника

```
(Overrides Calendar) Rolls up or down by the given amount in the specified field.
For more information, see the documentation for Calendar::roll().

@param field   The time field.
@param amount  Indicates amount to roll.
@param status  Output param set to success/failure code on exit. If any value
               previously set in the time field is invalid, this will be set to
               an error status.
@stable ICU 2.6.
```

<a id="sym-1824745"></a>

## GregorianCalendar::getActualMinimum

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gregocal.h, строка 387 · prototype

```
int32_t GregorianCalendar::getActualMinimum(EDateFields field) const
```

Комментарий исходника

```
Return the minimum value that this field could have, given the current date.
For the Gregorian calendar, this is the same as getMinimum() and getGreatestMinimum().
@param field    the time field.
@return         the minimum value that this field could have, given the current date.
@deprecated ICU 2.6. Use getActualMinimum(UCalendarDateFields field) instead.
```

<a id="sym-1824746"></a>

## GregorianCalendar::getActualMinimum

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gregocal.h, строка 397 · prototype

```
int32_t GregorianCalendar::getActualMinimum(EDateFields field,UErrorCode & status) const
```

Комментарий исходника

```
Return the minimum value that this field could have, given the current date.
For the Gregorian calendar, this is the same as getMinimum() and getGreatestMinimum().
@param field    the time field.
@param status
@return         the minimum value that this field could have, given the current date.
@deprecated ICU 2.6. Use getActualMinimum(UCalendarDateFields field) instead. (Added to ICU 3.0 for signature consistency)
```

<a id="sym-1824747"></a>

## GregorianCalendar::getActualMinimum

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gregocal.h, строка 408 · prototype

```
int32_t GregorianCalendar::getActualMinimum(UCalendarDateFields field,UErrorCode & status) const
```

Комментарий исходника

```
Return the minimum value that this field could have, given the current date.
For the Gregorian calendar, this is the same as getMinimum() and getGreatestMinimum().
@param field    the time field.
@param status   error result.
@return         the minimum value that this field could have, given the current date.
@stable ICU 3.0
```

<a id="sym-1824748"></a>

## GregorianCalendar::getActualMaximum

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gregocal.h, строка 420 · prototype

```
int32_t GregorianCalendar::getActualMaximum(EDateFields field) const
```

Комментарий исходника

```
Return the maximum value that this field could have, given the current date.
For example, with the date "Feb 3, 1997" and the DAY_OF_MONTH field, the actual
maximum would be 28; for "Feb 3, 1996" it s 29.  Similarly for a Hebrew calendar,
for some years the actual maximum for MONTH is 12, and for others 13.
@param field    the time field.
@return         the maximum value that this field could have, given the current date.
@deprecated ICU 2.6. Use getActualMaximum(UCalendarDateFields field) instead.
```

<a id="sym-1824749"></a>

## GregorianCalendar::getActualMaximum

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gregocal.h, строка 433 · prototype

```
int32_t GregorianCalendar::getActualMaximum(UCalendarDateFields field,UErrorCode & status) const
```

Комментарий исходника

```
Return the maximum value that this field could have, given the current date.
For example, with the date "Feb 3, 1997" and the DAY_OF_MONTH field, the actual
maximum would be 28; for "Feb 3, 1996" it s 29.  Similarly for a Hebrew calendar,
for some years the actual maximum for MONTH is 12, and for others 13.
@param field    the time field.
@param status   returns any errors that may result from this function call.
@return         the maximum value that this field could have, given the current date.
@stable ICU 2.6
```

<a id="sym-1824750"></a>

## GregorianCalendar::inDaylightTime

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gregocal.h, строка 444 · prototype

```
UBool GregorianCalendar::inDaylightTime(UErrorCode & status) const
```

Комментарий исходника

```
(Overrides Calendar) Return true if the current date for this Calendar is in
Daylight Savings Time. Recognizes DST_OFFSET, if it is set.

@param status Fill-in parameter which receives the status of this operation.
@return   True if the current date for this Calendar is in Daylight Savings Time,
          false, otherwise.
@stable ICU 2.0
```

<a id="sym-1824751"></a>

## GregorianCalendar::getDynamicClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gregocal.h, строка 458 · prototype

```
UClassID GregorianCalendar::getDynamicClassID(void) const
```

Комментарий исходника

```
Override Calendar Returns a unique class ID POLYMORPHICALLY. Pure virtual
override. This method is to implement a simple version of RTTI, since not all C++
compilers support genuine RTTI. Polymorphic operator==() and clone() methods call
this method.

@return   The class ID for this object. All objects of a given class have the
          same class ID. Objects of other classes have different class IDs.
@stable ICU 2.0
```

<a id="sym-1824752"></a>

## GregorianCalendar::getStaticClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gregocal.h, строка 471 · prototype

```
UClassID U_EXPORT2 GregorianCalendar::getStaticClassID(void)
```

Комментарий исходника

```
Return the class ID for this class. This is useful only for comparing to a return
value from getDynamicClassID(). For example:

     Base* polymorphic_pointer = createPolymorphicObject();
     if (polymorphic_pointer->getDynamicClassID() ==
         Derived::getStaticClassID()) ...

@return   The class ID for all objects of this class.
@stable ICU 2.0
```

<a id="sym-1824753"></a>

## GregorianCalendar::getType

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gregocal.h, строка 483 · prototype

```
const char * GregorianCalendar::getType() const
```

Комментарий исходника

```
Returns the calendar type name string for this Calendar object.
The returned string is the legacy ICU calendar attribute value,
for example, "gregorian" or "japanese".

For more details see the Calendar::getType() documentation.

@return legacy calendar type name string
@stable ICU 49
```

<a id="sym-1824754"></a>

## GregorianCalendar::GregorianCalendar

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gregocal.h, строка 486 · prototype

```
GregorianCalendar::GregorianCalendar()
```

Вхождение вызова · строки 486–486

```
486 В теле другой функции вызывается GregorianCalendar(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1824755"></a>

## GregorianCalendar::internalGetEra

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gregocal.h, строка 495 · prototype

```
int32_t GregorianCalendar::internalGetEra() const
```

Комментарий исходника

```
Return the ERA.  We need a special method for this because the
default ERA is AD, but a zero (unset) ERA is BC.
@return    the ERA.
@internal
```

<a id="sym-1824756"></a>

## GregorianCalendar::handleComputeMonthStart

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gregocal.h, строка 510 · prototype

```
int32_t GregorianCalendar::handleComputeMonthStart(int32_t eyear,int32_t month,UBool useMonth) const
```

Комментарий исходника

```
Return the Julian day number of day before the first day of the
given month in the given extended year.  Subclasses should override
this method to implement their calendar system.
@param eyear the extended year
@param month the zero-based month, or 0 if useMonth is false
@param useMonth if false, compute the day before the first day of
the given year, otherwise, compute the day before the first day of
the given month
@return the Julian day number of the day before the first
day of the given month and year
@internal
```

<a id="sym-1824757"></a>

## GregorianCalendar::handleComputeJulianDay

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gregocal.h, строка 521 · prototype

```
int32_t GregorianCalendar::handleComputeJulianDay(UCalendarDateFields bestField)
```

Комментарий исходника

```
Subclasses may override this.  This method calls
handleGetMonthLength() to obtain the calendar-specific month
length.
@param bestField which field to use to calculate the date 
@return julian day specified by calendar fields.
@internal
```

<a id="sym-1824758"></a>

## GregorianCalendar::handleGetMonthLength

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gregocal.h, строка 530 · prototype

```
int32_t GregorianCalendar::handleGetMonthLength(int32_t extendedYear,int32_t month) const
```

Комментарий исходника

```
Return the number of days in the given month of the given extended
year of this calendar system.  Subclasses should override this
method if they can provide a more correct or more efficient
implementation than the default implementation in Calendar.
@internal
```

<a id="sym-1824759"></a>

## GregorianCalendar::handleGetYearLength

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gregocal.h, строка 539 · prototype

```
int32_t GregorianCalendar::handleGetYearLength(int32_t eyear) const
```

Комментарий исходника

```
Return the number of days in the given extended year of this
calendar system.  Subclasses should override this method if they can
provide a more correct or more efficient implementation than the
default implementation in Calendar.
@stable ICU 2.0
```

<a id="sym-1824760"></a>

## GregorianCalendar::monthLength

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gregocal.h, строка 547 · prototype

```
int32_t GregorianCalendar::monthLength(int32_t month) const
```

Комментарий исходника

```
return the length of the given month.
@param month    the given month.
@return    the length of the given month.
@internal
```

<a id="sym-1824761"></a>

## GregorianCalendar::monthLength

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gregocal.h, строка 556 · prototype

```
int32_t GregorianCalendar::monthLength(int32_t month,int32_t year) const
```

Комментарий исходника

```
return the length of the month according to the given year.
@param month    the given month.
@param year     the given year.
@return         the length of the month
@internal
```

<a id="sym-1824762"></a>

## GregorianCalendar::yearLength

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gregocal.h, строка 565 · prototype

```
int32_t GregorianCalendar::yearLength(int32_t year) const
```

Комментарий исходника

```
return the length of the given year.
@param year    the given year.
@return        the length of the given year.
@internal
```

<a id="sym-1824763"></a>

## GregorianCalendar::yearLength

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gregocal.h, строка 572 · prototype

```
int32_t GregorianCalendar::yearLength(void) const
```

Комментарий исходника

```
return the length of the year field.
@return    the length of the year field
@internal
```

<a id="sym-1824764"></a>

## GregorianCalendar::pinDayOfMonth

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gregocal.h, строка 581 · prototype

```
void GregorianCalendar::pinDayOfMonth(void)
```

Комментарий исходника

```
After adjustments such as add(MONTH), add(YEAR), we don't want the
month to jump around.  E.g., we don't want Jan 31 + 1 month to go to Mar
3, we want it to go to Feb 28.  Adjustments which might run into this
problem call this method to retain the proper month.
@internal
```

<a id="sym-1824765"></a>

## GregorianCalendar::getEpochDay

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gregocal.h, строка 591 · prototype

```
UDate GregorianCalendar::getEpochDay(UErrorCode & status)
```

Комментарий исходника

```
Return the day number with respect to the epoch.  January 1, 1970 (Gregorian)
is day zero.
@param status Fill-in parameter which receives the status of this operation.
@return       the day number with respect to the epoch.  
@internal
```

<a id="sym-1824766"></a>

## GregorianCalendar::handleGetLimit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gregocal.h, строка 614 · prototype

```
int32_t GregorianCalendar::handleGetLimit(UCalendarDateFields field,ELimitType limitType) const
```

Комментарий исходника

```
Subclass API for defining limits of different types.
Subclasses must implement this method to return limits for the
following fields:

<pre>UCAL_ERA
UCAL_YEAR
UCAL_MONTH
UCAL_WEEK_OF_YEAR
UCAL_WEEK_OF_MONTH
UCAL_DATE (DAY_OF_MONTH on Java)
UCAL_DAY_OF_YEAR
UCAL_DAY_OF_WEEK_IN_MONTH
UCAL_YEAR_WOY
UCAL_EXTENDED_YEAR</pre>

@param field one of the above field numbers
@param limitType one of <code>MINIMUM</code>, <code>GREATEST_MINIMUM</code>,
<code>LEAST_MAXIMUM</code>, or <code>MAXIMUM</code>
@internal
```

<a id="sym-1824767"></a>

## GregorianCalendar::handleGetExtendedYear

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gregocal.h, строка 624 · prototype

```
int32_t GregorianCalendar::handleGetExtendedYear()
```

Комментарий исходника

```
Return the extended year defined by the current fields.  This will
use the UCAL_EXTENDED_YEAR field or the UCAL_YEAR and supra-year fields (such
as UCAL_ERA) specific to the calendar system, depending on which set of
fields is newer.
@return the extended year
@internal
```

<a id="sym-1824768"></a>

## GregorianCalendar::handleGetExtendedYearFromWeekFields

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gregocal.h, строка 634 · prototype

```
int32_t GregorianCalendar::handleGetExtendedYearFromWeekFields(int32_t yearWoy,int32_t woy)
```

Комментарий исходника

```
Subclasses may override this to convert from week fields 
(YEAR_WOY and WEEK_OF_YEAR) to an extended year in the case
where YEAR, EXTENDED_YEAR are not set.
The Gregorian implementation assumes a yearWoy in gregorian format, according to the current era.
@return the extended year, UCAL_EXTENDED_YEAR
@internal
```

<a id="sym-1824769"></a>

## GregorianCalendar::handleComputeFields

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gregocal.h, строка 652 · prototype

```
void GregorianCalendar::handleComputeFields(int32_t julianDay,UErrorCode & status)
```

Комментарий исходника

```
Subclasses may override this method to compute several fields
specific to each calendar system.  These are:

<ul><li>ERA
<li>YEAR
<li>MONTH
<li>DAY_OF_MONTH
<li>DAY_OF_YEAR
<li>EXTENDED_YEAR</ul>

<p>The GregorianCalendar implementation implements
a calendar with the specified Julian/Gregorian cutover date.
@internal
```

<a id="sym-1824770"></a>

## GregorianCalendar::computeJulianDayOfYear

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gregocal.h, строка 662 · prototype

```
double GregorianCalendar::computeJulianDayOfYear(UBool isGregorian,int32_t year,UBool & isLeap)
```

Комментарий исходника

```
Compute the julian day number of the given year.
@param isGregorian    if true, using Gregorian calendar, otherwise using Julian calendar
@param year           the given year.
@param isLeap         true if the year is a leap year.       
@return
```

<a id="sym-1824771"></a>

## GregorianCalendar::validateFields

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gregocal.h, строка 669 · prototype

```
UBool GregorianCalendar::validateFields(void) const
```

Комментарий исходника

```
Validates the values of the set time fields.  True if they're all valid.
@return    True if the set time fields are all valid.
```

<a id="sym-1824772"></a>

## GregorianCalendar::boundsCheck

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gregocal.h, строка 674 · prototype

```
UBool GregorianCalendar::boundsCheck(int32_t value,UCalendarDateFields field) const
```

Комментарий исходника

```
Validates the value of the given time field.  True if it's valid.
```

<a id="sym-1824773"></a>

## GregorianCalendar::aggregateStamp

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gregocal.h, строка 685 · prototype

```
int32_t GregorianCalendar::aggregateStamp(int32_t stamp_a,int32_t stamp_b)
```

Комментарий исходника

```
Return the pseudo-time-stamp for two fields, given their
individual pseudo-time-stamps.  If either of the fields
is unset, then the aggregate is unset.  Otherwise, the
aggregate is the later of the two stamps.
@param stamp_a    One given field.
@param stamp_b    Another given field.
@return the pseudo-time-stamp for two fields
```

<a id="sym-1824774"></a>

## GregorianCalendar::millisToJulianDay

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gregocal.h, строка 727 · prototype

```
double GregorianCalendar::millisToJulianDay(UDate millis)
```

Комментарий исходника

```
Converts time as milliseconds to Julian date. The Julian date used here is not a
true Julian date, since it is measured from midnight, not noon.

@param millis  The given milliseconds.
@return        The Julian date number.
```

<a id="sym-1824775"></a>

## GregorianCalendar::julianDayToMillis

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gregocal.h, строка 736 · prototype

```
UDate GregorianCalendar::julianDayToMillis(double julian)
```

Комментарий исходника

```
Converts Julian date to time as milliseconds. The Julian date used here is not a
true Julian date, since it is measured from midnight, not noon.

@param julian  The given Julian date number.
@return        Time as milliseconds.
```

<a id="sym-1824776"></a>

## GregorianCalendar::haveDefaultCentury

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gregocal.h, строка 758 · prototype

```
UBool GregorianCalendar::haveDefaultCentury() const
```

Комментарий исходника

```
@return TRUE if this calendar has the notion of a default century
@internal
```

<a id="sym-1824777"></a>

## GregorianCalendar::defaultCenturyStart

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gregocal.h, строка 764 · prototype

```
UDate GregorianCalendar::defaultCenturyStart() const
```

Комментарий исходника

```
@return the start of the default century
@internal
```

<a id="sym-1824778"></a>

## GregorianCalendar::defaultCenturyStartYear

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/gregocal.h, строка 770 · prototype

```
int32_t GregorianCalendar::defaultCenturyStartYear() const
```

Комментарий исходника

```
@return the beginning year of the default century
@internal
```

<a id="sym-1824779"></a>

## u_getDataVersion

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/icudataver.h, строка 41 · prototype

```
U_STABLE void U_EXPORT2 u_getDataVersion(UVersionInfo dataVersionFillin,UErrorCode * status)
```

Комментарий исходника

```
Retrieves the data version from icuver and stores it in dataVersionFillin.

@param dataVersionFillin icuver data version information to be filled in if not-null
@param status stores the error code from the calls to resource bundle

@stable ICU 49
```

<a id="sym-1824780"></a>

## uplug_setPlugNoUnload

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/icuplug.h, строка 212 · prototype

```
U_INTERNAL void U_EXPORT2 uplug_setPlugNoUnload(UPlugData * plug,UBool dontUnload)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824781"></a>

## uplug_setPlugLevel

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/icuplug.h, строка 221 · prototype

```
U_INTERNAL void U_EXPORT2 uplug_setPlugLevel(UPlugData * plug,UPlugLevel level)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824782"></a>

## uplug_getPlugLevel

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/icuplug.h, строка 230 · prototype

```
U_INTERNAL UPlugLevel U_EXPORT2 uplug_getPlugLevel(UPlugData * plug)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824783"></a>

## uplug_getCurrentLevel

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/icuplug.h, строка 240 · prototype

```
U_INTERNAL UPlugLevel U_EXPORT2 uplug_getCurrentLevel(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824784"></a>

## uplug_getPlugLoadStatus

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/icuplug.h, строка 249 · prototype

```
U_INTERNAL UErrorCode U_EXPORT2 uplug_getPlugLoadStatus(UPlugData * plug)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824785"></a>

## uplug_setPlugName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/icuplug.h, строка 258 · prototype

```
U_INTERNAL void U_EXPORT2 uplug_setPlugName(UPlugData * plug,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824786"></a>

## uplug_getPlugName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/icuplug.h, строка 267 · prototype

```
U_INTERNAL const char * U_EXPORT2 uplug_getPlugName(UPlugData * plug)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824787"></a>

## uplug_getSymbolName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/icuplug.h, строка 276 · prototype

```
U_INTERNAL const char * U_EXPORT2 uplug_getSymbolName(UPlugData * plug)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824788"></a>

## uplug_getLibraryName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/icuplug.h, строка 286 · prototype

```
U_INTERNAL const char * U_EXPORT2 uplug_getLibraryName(UPlugData * plug,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824789"></a>

## uplug_getLibrary

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/icuplug.h, строка 296 · prototype

```
U_INTERNAL void * U_EXPORT2 uplug_getLibrary(UPlugData * plug)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824790"></a>

## uplug_getContext

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/icuplug.h, строка 305 · prototype

```
U_INTERNAL void * U_EXPORT2 uplug_getContext(UPlugData * plug)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824791"></a>

## uplug_setContext

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/icuplug.h, строка 314 · prototype

```
U_INTERNAL void U_EXPORT2 uplug_setContext(UPlugData * plug,void * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824792"></a>

## uplug_getConfiguration

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/icuplug.h, строка 325 · prototype

```
U_INTERNAL const char * U_EXPORT2 uplug_getConfiguration(UPlugData * plug)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824793"></a>

## uplug_nextPlug

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/icuplug.h, строка 343 · prototype

```
U_INTERNAL UPlugData * U_EXPORT2 uplug_nextPlug(UPlugData * prior)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824794"></a>

## uplug_loadPlugFromEntrypoint

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/icuplug.h, строка 358 · prototype

```
U_INTERNAL UPlugData * U_EXPORT2 uplug_loadPlugFromEntrypoint(UPlugEntrypoint * entrypoint,const char * config,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824795"></a>

## uplug_loadPlugFromLibrary

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/icuplug.h, строка 372 · prototype

```
U_INTERNAL UPlugData * U_EXPORT2 uplug_loadPlugFromLibrary(const char * libName,const char * sym,const char * config,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824796"></a>

## uplug_removePlug

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/icuplug.h, строка 382 · prototype

```
U_INTERNAL void U_EXPORT2 uplug_removePlug(UPlugData * plug,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824797"></a>

## IDNA::~IDNA

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/idna.h, строка 56 · prototype

```
IDNA::~IDNA()
```

Комментарий исходника

```
Destructor.
@stable ICU 4.6
```

<a id="sym-1824798"></a>

## IDNA::createUTS46Instance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/idna.h, строка 92 · prototype

```
IDNA * IDNA::createUTS46Instance(uint32_t options,UErrorCode & errorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824799"></a>

## IDNA::labelToASCII

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/idna.h, строка 115 · prototype

```
UnicodeString & IDNA::labelToASCII(const UnicodeString & label,UnicodeString & dest,IDNAInfo & info,UErrorCode & errorCode) const
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1824800"></a>

## IDNA::labelToUnicode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/idna.h, строка 137 · prototype

```
UnicodeString & IDNA::labelToUnicode(const UnicodeString & label,UnicodeString & dest,IDNAInfo & info,UErrorCode & errorCode) const
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1824801"></a>

## IDNA::nameToASCII

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/idna.h, строка 161 · prototype

```
UnicodeString & IDNA::nameToASCII(const UnicodeString & name,UnicodeString & dest,IDNAInfo & info,UErrorCode & errorCode) const
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1824802"></a>

## IDNA::nameToUnicode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/idna.h, строка 183 · prototype

```
UnicodeString & IDNA::nameToUnicode(const UnicodeString & name,UnicodeString & dest,IDNAInfo & info,UErrorCode & errorCode) const
```

Явное объявление · строки 183–183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1824803"></a>

## IDNA::labelToASCII_UTF8

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/idna.h, строка 203 · prototype

```
void IDNA::labelToASCII_UTF8(StringPiece label,ByteSink & dest,IDNAInfo & info,UErrorCode & errorCode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1824804"></a>

## IDNA::labelToUnicodeUTF8

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/idna.h, строка 221 · prototype

```
void IDNA::labelToUnicodeUTF8(StringPiece label,ByteSink & dest,IDNAInfo & info,UErrorCode & errorCode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1824805"></a>

## IDNA::nameToASCII_UTF8

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/idna.h, строка 239 · prototype

```
void IDNA::nameToASCII_UTF8(StringPiece name,ByteSink & dest,IDNAInfo & info,UErrorCode & errorCode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1824806"></a>

## IDNA::nameToUnicodeUTF8

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/idna.h, строка 257 · prototype

```
void IDNA::nameToUnicodeUTF8(StringPiece name,ByteSink & dest,IDNAInfo & info,UErrorCode & errorCode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1824807"></a>

## IDNAInfo::IDNAInfo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/idna.h, строка 274 · function

```
IDNAInfo::IDNAInfo()
```

AST · строки 274–274

```
274 Инициализирует — : errors(0), labelErrors(0), isTransDiff(FALSE), isBiDi(FALSE), isOkBiDi(TRUE)
274 Пустое тело функции.
```

<a id="sym-1824808"></a>

## IDNAInfo::hasErrors

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/idna.h, строка 280 · function

```
UBool IDNAInfo::hasErrors() const
```

Результат определяет оператор != для левого операнда errors и правого операнда 0.

AST · строки 280–280

```
280 Возвращает errors!=0
```

<a id="sym-1824809"></a>

## IDNAInfo::getErrors

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/idna.h, строка 287 · function

```
uint32_t IDNAInfo::getErrors() const
```

AST · строки 287–287

```
287 Возвращает errors
```

<a id="sym-1824810"></a>

## IDNAInfo::isTransitionalDifferent

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/idna.h, строка 301 · function

```
UBool IDNAInfo::isTransitionalDifferent() const
```

AST · строки 301–301

```
301 Возвращает isTransDiff
```

<a id="sym-1824811"></a>

## IDNAInfo::IDNAInfo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/idna.h, строка 306 · prototype

```
IDNAInfo::IDNAInfo(const IDNAInfo & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824812"></a>

## IDNAInfo::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/idna.h, строка 307 · prototype

```
IDNAInfo & IDNAInfo::operator =(const IDNAInfo & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824813"></a>

## IDNAInfo::reset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/idna.h, строка 309 · function

```
void IDNAInfo::reset()
```

AST · строки 309–314

```
310 Записывает в errors значение labelErrors=0
311 Записывает в isTransDiff значение FALSE
312 Записывает в isBiDi значение FALSE
313 Записывает в isOkBiDi значение TRUE
```

<a id="sym-1824814"></a>

## ListFormatData::ListFormatData

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/listformatter.h, строка 52 · function

```
ListFormatData::ListFormatData(const UnicodeString & two,const UnicodeString & start,const UnicodeString & middle,const UnicodeString & end)
```

AST · строки 52–53

```
52 Инициализирует — : twoPattern(two), startPattern(start), middlePattern(middle), endPattern(end)
53 Пустое тело функции.
```

<a id="sym-1824815"></a>

## FormattedList::FormattedList

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/listformatter.h, строка 88 · function

```
FormattedList::FormattedList()
```

AST · строки 88–88

```
88 Инициализирует — : fData(nullptr), fErrorCode(U_INVALID_STATE_ERROR)
88 Пустое тело функции.
```

<a id="sym-1824816"></a>

## FormattedList::FormattedList

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/listformatter.h, строка 103 · prototype

```
FormattedList::FormattedList(const FormattedList &)
```

Явное объявление · строки 103–103

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1824817"></a>

## FormattedList::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/listformatter.h, строка 106 · prototype

```
FormattedList & FormattedList::operator =(const FormattedList &)
```

Явное объявление · строки 106–106

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1824818"></a>

## FormattedList::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/listformatter.h, строка 112 · prototype

```
FormattedList & FormattedList::operator =(FormattedList && src)
```

Комментарий исходника

```
Move assignment: Leaves the source FormattedList in an undefined state.
@draft ICU 64
```

<a id="sym-1824819"></a>

## FormattedList::toString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/listformatter.h, строка 115 · prototype

```
UnicodeString FormattedList::toString(UErrorCode & status) const
```

Комментарий исходника

```
@copydoc FormattedValue::toString()
```

<a id="sym-1824820"></a>

## FormattedList::toTempString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/listformatter.h, строка 118 · prototype

```
UnicodeString FormattedList::toTempString(UErrorCode & status) const
```

Комментарий исходника

```
@copydoc FormattedValue::toTempString()
```

<a id="sym-1824821"></a>

## FormattedList::appendTo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/listformatter.h, строка 121 · prototype

```
Appendable & FormattedList::appendTo(Appendable & appendable,UErrorCode & status) const
```

Комментарий исходника

```
@copydoc FormattedValue::appendTo()
```

<a id="sym-1824822"></a>

## FormattedList::nextPosition

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/listformatter.h, строка 124 · prototype

```
UBool FormattedList::nextPosition(ConstrainedFieldPosition & cfpos,UErrorCode & status) const
```

Комментарий исходника

```
@copydoc FormattedValue::nextPosition()
```

<a id="sym-1824823"></a>

## FormattedList::FormattedList

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/listformatter.h, строка 129 · function

```
FormattedList::FormattedList(FormattedListData * results)
```

AST · строки 129–130

```
130 Инициализирует — : fData(results), fErrorCode(U_ZERO_ERROR)
130 Пустое тело функции.
```

<a id="sym-1824824"></a>

## FormattedList::FormattedList

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/listformatter.h, строка 131 · function

```
FormattedList::FormattedList(UErrorCode errorCode)
```

AST · строки 131–132

```
132 Инициализирует — : fData(nullptr), fErrorCode(errorCode)
132 Пустое тело функции.
```

<a id="sym-1824825"></a>

## ListFormatter::ListFormatter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/listformatter.h, строка 157 · prototype

```
ListFormatter::ListFormatter(const ListFormatter &)
```

Комментарий исходника

```
Copy constructor.
@stable ICU 52
```

<a id="sym-1824826"></a>

## ListFormatter::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/listformatter.h, строка 163 · prototype

```
ListFormatter & ListFormatter::operator =(const ListFormatter & other)
```

Комментарий исходника

```
Assignment operator.
@stable ICU 52
```

<a id="sym-1824827"></a>

## ListFormatter::createInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/listformatter.h, строка 173 · prototype

```
ListFormatter * ListFormatter::createInstance(UErrorCode & errorCode)
```

Комментарий исходника

```
Creates a ListFormatter appropriate for the default locale.

@param errorCode ICU error code, set if no data available for default locale.
@return Pointer to a ListFormatter object for the default locale,
    created from internal data derived from CLDR data.
@stable ICU 50
```

<a id="sym-1824828"></a>

## ListFormatter::createInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/listformatter.h, строка 184 · prototype

```
ListFormatter * ListFormatter::createInstance(const Locale & locale,UErrorCode & errorCode)
```

Комментарий исходника

```
Creates a ListFormatter appropriate for a locale.

@param locale The locale.
@param errorCode ICU error code, set if no data available for the given locale.
@return A ListFormatter object created from internal data derived from
    CLDR data.
@stable ICU 50
```

<a id="sym-1824829"></a>

## ListFormatter::createInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/listformatter.h, строка 197 · prototype

```
ListFormatter * ListFormatter::createInstance(const Locale & locale,const char * style,UErrorCode & errorCode)
```

Комментарий исходника

```
Creates a ListFormatter appropriate for a locale and style.

@param locale The locale.
@param style the style, either "standard", "or", "unit", "unit-narrow", or "unit-short"
@param errorCode ICU error code, set if no data available for the given locale.
@return A ListFormatter object created from internal data derived from
    CLDR data.
@internal
```

<a id="sym-1824830"></a>

## ListFormatter::~ListFormatter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/listformatter.h, строка 205 · prototype

```
ListFormatter::~ListFormatter()
```

Комментарий исходника

```
Destructor.

@stable ICU 50
```

<a id="sym-1824831"></a>

## ListFormatter::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/listformatter.h, строка 218 · prototype

```
UnicodeString & ListFormatter::format(const UnicodeString items[],int32_t n_items,UnicodeString & appendTo,UErrorCode & errorCode) const
```

Комментарий исходника

```
Formats a list of strings.

@param items An array of strings to be combined and formatted.
@param n_items Length of the array items.
@param appendTo The string to which the result should be appended to.
@param errorCode ICU error code, set if there is an error.
@return Formatted string combining the elements of items, appended to appendTo.
@stable ICU 50
```

<a id="sym-1824832"></a>

## ListFormatter::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/listformatter.h, строка 237 · prototype

```
UnicodeString & ListFormatter::format(const UnicodeString items[],int32_t n_items,UnicodeString & appendTo,FieldPositionIterator * posIter,UErrorCode & errorCode) const
```

Комментарий исходника

```
Format a list of strings.

@param items     An array of strings to be combined and formatted.
@param n_items   Length of the array items.
@param appendTo  The string to which the formatted result will be
                 appended.
@param posIter   On return, can be used to iterate over positions of
                 fields generated by this format call. Field values are
                 defined in UListFormatterField. Can be NULL.
@param errorCode ICU error code returned here.
@return          Formatted string combining the elements of items,
                 appended to appendTo.
@draft ICU 63
```

<a id="sym-1824833"></a>

## ListFormatter::formatStringsToValue

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/listformatter.h, строка 255 · prototype

```
FormattedList ListFormatter::formatStringsToValue(const UnicodeString items[],int32_t n_items,UErrorCode & errorCode) const
```

Комментарий исходника

```
Formats a list of strings to a FormattedList, which exposes field
position information. The FormattedList contains more information than
a FieldPositionIterator.

@param items     An array of strings to be combined and formatted.
@param n_items   Length of the array items.
@param errorCode ICU error code returned here.
@return          A FormattedList containing field information.
@draft ICU 64
```

<a id="sym-1824834"></a>

## ListFormatter::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/listformatter.h, строка 266 · prototype

```
UnicodeString & ListFormatter::format(const UnicodeString items[],int32_t n_items,UnicodeString & appendTo,int32_t index,int32_t & offset,UErrorCode & errorCode) const
```

Комментарий исходника

```
@internal for MeasureFormat
```

<a id="sym-1824835"></a>

## ListFormatter::ListFormatter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/listformatter.h, строка 276 · prototype

```
ListFormatter::ListFormatter(const ListFormatData & data,UErrorCode & errorCode)
```

Комментарий исходника

```
@internal constructor made public for testing.
```

<a id="sym-1824836"></a>

## ListFormatter::ListFormatter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/listformatter.h, строка 280 · prototype

```
ListFormatter::ListFormatter(const ListFormatInternal * listFormatterInternal)
```

Комментарий исходника

```
@internal constructor made public for testing.
```

<a id="sym-1824837"></a>

## ListFormatter::initializeHash

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/listformatter.h, строка 284 · prototype

```
void ListFormatter::initializeHash(UErrorCode & errorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824838"></a>

## ListFormatter::getListFormatInternal

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/listformatter.h, строка 285 · prototype

```
const ListFormatInternal * ListFormatter::getListFormatInternal(const Locale & locale,const char * style,UErrorCode & errorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824839"></a>

## ListFormatter::loadListFormatInternal

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/listformatter.h, строка 287 · prototype

```
ListFormatInternal * ListFormatter::loadListFormatInternal(const Locale & locale,const char * style,UErrorCode & errorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824840"></a>

## ListFormatter::format_

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/listformatter.h, строка 289 · prototype

```
UnicodeString & ListFormatter::format_(const UnicodeString items[],int32_t n_items,UnicodeString & appendTo,int32_t index,int32_t & offset,FieldPositionHandler * handler,UErrorCode & errorCode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1824841"></a>

## ListFormatter::ListFormatter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/listformatter.h, строка 293 · prototype

```
ListFormatter::ListFormatter()
```

Вхождение вызова · строки 293–293

```
293 В теле другой функции вызывается ListFormatter(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1824842"></a>

## LocaleBuilder::LocaleBuilder

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/localebuilder.h, строка 68 · prototype

```
LocaleBuilder::LocaleBuilder()
```

Комментарий исходника

```
Constructs an empty LocaleBuilder. The default value of all
fields, extensions, and private use information is the
empty string.

@draft ICU 64
```

<a id="sym-1824843"></a>

## LocaleBuilder::~LocaleBuilder

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/localebuilder.h, строка 74 · prototype

```
LocaleBuilder::~LocaleBuilder()
```

Комментарий исходника

```
Destructor
@draft ICU 64
```

<a id="sym-1824844"></a>

## LocaleBuilder::setLocale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/localebuilder.h, строка 88 · prototype

```
LocaleBuilder & LocaleBuilder::setLocale(const Locale & locale)
```

Комментарий исходника

```
Resets the <code>LocaleBuilder</code> to match the provided
<code>locale</code>.  Existing state is discarded.

<p>All fields of the locale must be well-formed.
<p>This method clears the internal UErrorCode.

@param locale the locale
@return This builder.

@draft ICU 64
```

<a id="sym-1824845"></a>

## LocaleBuilder::setLanguageTag

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/localebuilder.h, строка 106 · prototype

```
LocaleBuilder & LocaleBuilder::setLanguageTag(StringPiece tag)
```

Комментарий исходника

```
Resets the LocaleBuilder to match the provided
[Unicode Locale Identifier](http://www.unicode.org/reports/tr35/tr35.html#unicode_locale_id) .
Discards the existing state. the empty string cause the builder to be
reset, like {@link #clear}.  Grandfathered tags are converted to their
canonical form before being processed.  Otherwise, the <code>language
tag</code> must be well-formed, or else the build() method will later
report an U_ILLEGAL_ARGUMENT_ERROR.

<p>This method clears the internal UErrorCode.

@param tag the language tag, defined as
  [unicode_locale_id](http://www.unicode.org/reports/tr35/tr35.html#unicode_locale_id).
@return This builder.
@draft ICU 64
```

<a id="sym-1824846"></a>

## LocaleBuilder::setLanguage

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/localebuilder.h, строка 121 · prototype

```
LocaleBuilder & LocaleBuilder::setLanguage(StringPiece language)
```

Комментарий исходника

```
Sets the language.  If <code>language</code> is the empty string, the
language in this <code>LocaleBuilder</code> is removed. Otherwise, the
<code>language</code> must be well-formed, or else the build() method will
later report an U_ILLEGAL_ARGUMENT_ERROR.

<p>The syntax of language value is defined as
[unicode_language_subtag](http://www.unicode.org/reports/tr35/tr35.html#unicode_language_subtag).

@param language the language
@return This builder.
@draft ICU 64
```

<a id="sym-1824847"></a>

## LocaleBuilder::setScript

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/localebuilder.h, строка 137 · prototype

```
LocaleBuilder & LocaleBuilder::setScript(StringPiece script)
```

Комментарий исходника

```
Sets the script. If <code>script</code> is the empty string, the script in
this <code>LocaleBuilder</code> is removed.
Otherwise, the <code>script</code> must be well-formed, or else the build()
method will later report an U_ILLEGAL_ARGUMENT_ERROR.

<p>The script value is a four-letter script code as
[unicode_script_subtag](http://www.unicode.org/reports/tr35/tr35.html#unicode_script_subtag)
defined by ISO 15924

@param script the script
@return This builder.
@draft ICU 64
```

<a id="sym-1824848"></a>

## LocaleBuilder::setRegion

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/localebuilder.h, строка 156 · prototype

```
LocaleBuilder & LocaleBuilder::setRegion(StringPiece region)
```

Комментарий исходника

```
Sets the region.  If region is the empty string, the region in this
<code>LocaleBuilder</code> is removed. Otherwise, the <code>region</code>
must be well-formed, or else the build() method will later report an
U_ILLEGAL_ARGUMENT_ERROR.

<p>The region value is defined by
 [unicode_region_subtag](http://www.unicode.org/reports/tr35/tr35.html#unicode_region_subtag)
as a two-letter ISO 3166 code or a three-digit UN M.49 area code.

<p>The region value in the <code>Locale</code> created by the
<code>LocaleBuilder</code> is always normalized to upper case.

@param region the region
@return This builder.
@draft ICU 64
```

<a id="sym-1824849"></a>

## LocaleBuilder::setVariant

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/localebuilder.h, строка 177 · prototype

```
LocaleBuilder & LocaleBuilder::setVariant(StringPiece variant)
```

Комментарий исходника

```
Sets the variant.  If variant is the empty string, the variant in this
<code>LocaleBuilder</code> is removed.  Otherwise, the <code>variant</code>
must be well-formed, or else the build() method will later report an
U_ILLEGAL_ARGUMENT_ERROR.

<p><b>Note:</b> This method checks if <code>variant</code>
satisfies the
[unicode_variant_subtag](http://www.unicode.org/reports/tr35/tr35.html#unicode_variant_subtag)
syntax requirements, and normalizes the value to lowercase letters. However,
the <code>Locale</code> class does not impose any syntactic
restriction on variant. To set an ill-formed variant, use a Locale constructor.
If there are multiple unicode_variant_subtag, the caller must concatenate
them with '-' as separator (ex: "foobar-fibar").

@param variant the variant
@return This builder.
@draft ICU 64
```

<a id="sym-1824850"></a>

## LocaleBuilder::setExtension

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/localebuilder.h, строка 198 · prototype

```
LocaleBuilder & LocaleBuilder::setExtension(char key,StringPiece value)
```

Комментарий исходника

```
Sets the extension for the given key. If the value is the empty string,
the extension is removed.  Otherwise, the <code>key</code> and
<code>value</code> must be well-formed, or else the build() method will
later report an U_ILLEGAL_ARGUMENT_ERROR.

<p><b>Note:</b> The key ('u') is used for the Unicode locale extension.
Setting a value for this key replaces any existing Unicode locale key/type
pairs with those defined in the extension.

<p><b>Note:</b> The key ('x') is used for the private use code. To be
well-formed, the value for this key needs only to have subtags of one to
eight alphanumeric characters, not two to eight as in the general case.

@param key the extension key
@param value the extension value
@return This builder.
@draft ICU 64
```

<a id="sym-1824851"></a>

## LocaleBuilder::setUnicodeLocaleKeyword

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/localebuilder.h, строка 218 · prototype

```
LocaleBuilder & LocaleBuilder::setUnicodeLocaleKeyword(StringPiece key,StringPiece type)
```

Комментарий исходника

```
Sets the Unicode locale keyword type for the given key. If the type
StringPiece is constructed with a nullptr, the keyword is removed.
If the type is the empty string, the keyword is set without type subtags.
Otherwise, the key and type must be well-formed, or else the build()
method will later report an U_ILLEGAL_ARGUMENT_ERROR.

<p>Keys and types are converted to lower case.

<p><b>Note</b>:Setting the 'u' extension via {@link #setExtension}
replaces all Unicode locale keywords with those defined in the
extension.

@param key the Unicode locale key
@param type the Unicode locale type
@return This builder.
@draft ICU 64
```

<a id="sym-1824852"></a>

## LocaleBuilder::addUnicodeLocaleAttribute

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/localebuilder.h, строка 231 · prototype

```
LocaleBuilder & LocaleBuilder::addUnicodeLocaleAttribute(StringPiece attribute)
```

Комментарий исходника

```
Adds a unicode locale attribute, if not already present, otherwise
has no effect.  The attribute must not be empty string and must be
well-formed or U_ILLEGAL_ARGUMENT_ERROR will be set to status
during the build() call.

@param attribute the attribute
@return This builder.
@draft ICU 64
```

<a id="sym-1824853"></a>

## LocaleBuilder::removeUnicodeLocaleAttribute

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/localebuilder.h, строка 244 · prototype

```
LocaleBuilder & LocaleBuilder::removeUnicodeLocaleAttribute(StringPiece attribute)
```

Комментарий исходника

```
Removes a unicode locale attribute, if present, otherwise has no
effect.  The attribute must not be empty string and must be well-formed
or U_ILLEGAL_ARGUMENT_ERROR will be set to status during the build() call.

<p>Attribute comparison for removal is case-insensitive.

@param attribute the attribute
@return This builder.
@draft ICU 64
```

<a id="sym-1824854"></a>

## LocaleBuilder::clear

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/localebuilder.h, строка 253 · prototype

```
LocaleBuilder & LocaleBuilder::clear()
```

Комментарий исходника

```
Resets the builder to its initial, empty state.
<p>This method clears the internal UErrorCode.

@return this builder
@draft ICU 64
```

<a id="sym-1824855"></a>

## LocaleBuilder::clearExtensions

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/localebuilder.h, строка 262 · prototype

```
LocaleBuilder & LocaleBuilder::clearExtensions()
```

Комментарий исходника

```
Resets the extensions to their initial, empty state.
Language, script, region and variant are unchanged.

@return this builder
@draft ICU 64
```

<a id="sym-1824856"></a>

## LocaleBuilder::build

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/localebuilder.h, строка 277 · prototype

```
Locale LocaleBuilder::build(UErrorCode & status)
```

Комментарий исходника

```
Returns an instance of <code>Locale</code> created from the fields set
on this builder.
If any set methods or during the build() call require memory allocation
but fail U_MEMORY_ALLOCATION_ERROR will be set to status.
If any of the fields set by the setters are not well-formed, the status
will be set to U_ILLEGAL_ARGUMENT_ERROR. The state of the builder will
not change after the build() call and the caller is free to keep using
the same builder to build more locales.

@return a new Locale
@draft ICU 64
```

<a id="sym-1824857"></a>

## LocalPointerBase::operator new

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/localpointer.h, строка 71 · prototype

```
void * U_EXPORT2 LocalPointerBase::operator new(size_t)
```

Явное объявление · строки 71–71

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1824858"></a>

## LocalPointerBase::operator new[]

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/localpointer.h, строка 72 · prototype

```
void * U_EXPORT2 LocalPointerBase::operator new[](size_t)
```

Явное объявление · строки 72–72

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1824859"></a>

## LocalPointerBase::operator new

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/localpointer.h, строка 74 · prototype

```
void * U_EXPORT2 LocalPointerBase::operator new(size_t,void *)
```

Явное объявление · строки 74–74

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1824860"></a>

## LocalPointerBase::LocalPointerBase

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/localpointer.h, строка 82 · function

```
LocalPointerBase::LocalPointerBase(T * p=NULL)
```

AST · строки 82–82

```
82 Инициализирует — : ptr(p)
82 Пустое тело функции.
```

<a id="sym-1824861"></a>

## LocalPointerBase::~LocalPointerBase

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/localpointer.h, строка 88 · function

```
LocalPointerBase::~LocalPointerBase()
```

AST · строки 88–88

```
88 Пустое тело функции.
```

<a id="sym-1824862"></a>

## LocalPointerBase::isNull

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/localpointer.h, строка 94 · function

```
UBool LocalPointerBase::isNull() const
```

Результат определяет оператор == для левого операнда ptr и правого операнда NULL.

AST · строки 94–94

```
94 Возвращает ptr==NULL
```

<a id="sym-1824863"></a>

## LocalPointerBase::isValid

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/localpointer.h, строка 100 · function

```
UBool LocalPointerBase::isValid() const
```

Результат определяет оператор != для левого операнда ptr и правого операнда NULL.

AST · строки 100–100

```
100 Возвращает ptr!=NULL
```

<a id="sym-1824864"></a>

## LocalPointerBase::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/localpointer.h, строка 108 · function

```
bool LocalPointerBase::operator ==(const T * other) const
```

Результат определяет оператор == для левого операнда ptr и правого операнда other.

AST · строки 108–108

```
108 Возвращает ptr==other
```

<a id="sym-1824865"></a>

## LocalPointerBase::operator !=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/localpointer.h, строка 116 · function

```
bool LocalPointerBase::operator !=(const T * other) const
```

Результат определяет оператор != для левого операнда ptr и правого операнда other.

AST · строки 116–116

```
116 Возвращает ptr!=other
```

<a id="sym-1824866"></a>

## LocalPointerBase::getAlias

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/localpointer.h, строка 122 · function

```
T * LocalPointerBase::getAlias() const
```

AST · строки 122–122

```
122 Возвращает ptr
```

<a id="sym-1824867"></a>

## LocalPointerBase::operator *

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/localpointer.h, строка 128 · function

```
T & LocalPointerBase::operator *() const
```

Границы Ctags · строки 128–128

```
128 Возвращает *ptr
```

<a id="sym-1824868"></a>

## LocalPointerBase::operator ->

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/localpointer.h, строка 134 · function

```
T * LocalPointerBase::operator ->() const
```

AST · строки 134–134

```
134 Возвращает ptr
```

<a id="sym-1824869"></a>

## LocalPointerBase::orphan

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/localpointer.h, строка 141 · function

```
T * LocalPointerBase::orphan()
```

AST · строки 141–145

```
142 Объявляет — T *p=ptr;
143 Записывает в ptr значение NULL
144 Возвращает p
```

<a id="sym-1824870"></a>

## LocalPointerBase::adoptInstead

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/localpointer.h, строка 153 · function

```
void LocalPointerBase::adoptInstead(T * p)
```

Выполняет присваивание ptr из p. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 153–156

```
155 Записывает в ptr значение p
```

<a id="sym-1824871"></a>

## LocalPointerBase::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/localpointer.h, строка 165 · prototype

```
bool LocalPointerBase::operator ==(const LocalPointerBase<T> & other)
```

Комментарий исходника

```
No comparison operators with other LocalPointerBases.
```

<a id="sym-1824872"></a>

## LocalPointerBase::operator !=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/localpointer.h, строка 166 · prototype

```
bool LocalPointerBase::operator !=(const LocalPointerBase<T> & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824873"></a>

## LocalPointerBase::LocalPointerBase

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/localpointer.h, строка 168 · prototype

```
LocalPointerBase::LocalPointerBase(const LocalPointerBase<T> & other)
```

Комментарий исходника

```
No ownership sharing: No copy constructor, no assignment operator.
```

<a id="sym-1824874"></a>

## LocalPointerBase::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/localpointer.h, строка 169 · prototype

```
void LocalPointerBase::operator =(const LocalPointerBase<T> & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1824875"></a>

## LocalPointer::LocalPointer

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/localpointer.h, строка 200 · function

```
LocalPointer::LocalPointer(T * p=NULL)
```

AST · строки 200–200

```
200 Инициализирует — : LocalPointerBase<T>(p)
200 Пустое тело функции.
```

<a id="sym-1824876"></a>

## LocalPointer::LocalPointer

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/localpointer.h, строка 214 · function

```
LocalPointer::LocalPointer(T * p,UErrorCode & errorCode)
```

AST · строки 214–218

```
214 Инициализирует — : LocalPointerBase<T>(p)
215 Если (p==NULL && U_SUCCESS(errorCode))
216   Записывает в errorCode значение U_MEMORY_ALLOCATION_ERROR
```

<a id="sym-1824877"></a>

## LocalPointer::LocalPointer

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/localpointer.h, строка 224 · function

```
LocalPointer::LocalPointer(LocalPointer<T> && src)
```

AST · строки 224–226

```
224 Инициализирует — : LocalPointerBase<T>(src.ptr)
225 Записывает в src.ptr значение NULL
```

<a id="sym-1824878"></a>

## LocalPointer::LocalPointer

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/localpointer.h, строка 239 · function

```
LocalPointer::LocalPointer(std::unique_ptr<T> && p)
```

AST · строки 239–240

```
240 Инициализирует — : LocalPointerBase<T>(p.release())
240 Пустое тело функции.
```

<a id="sym-1824879"></a>

## LocalPointer::~LocalPointer

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/localpointer.h, строка 247 · function

```
LocalPointer::~LocalPointer()
```

AST · строки 247–249

```
248 Операция — delete LocalPointerBase<T>::ptr
```

<a id="sym-1824880"></a>

## LocalPointer::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/localpointer.h, строка 257 · function

```
LocalPointer<T> & LocalPointer::operator =(LocalPointer<T> && src)
```

Границы Ctags · строки 257–262

```
258 Операция — delete LocalPointerBase<T>::ptr
259 Записывает в LocalPointerBase<T>::ptr значение src.ptr
260 Записывает в src.ptr значение NULL
261 Возвращает *this
```

<a id="sym-1824881"></a>

## LocalPointer::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/localpointer.h, строка 273 · function

```
LocalPointer<T> & LocalPointer::operator =(std::unique_ptr<T> && p)
```

Границы Ctags · строки 273–276

```
274 Вызывает adoptInstead(p.release())
275 Возвращает *this
```

<a id="sym-1824882"></a>

## LocalPointer::swap

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/localpointer.h, строка 284 · function

```
void LocalPointer::swap(LocalPointer<T> & other)
```

AST · строки 284–288

```
285 Объявляет — T *temp=LocalPointerBase<T>::ptr;
286 Записывает в LocalPointerBase<T>::ptr значение other.ptr
287 Записывает в other.ptr значение temp
```

<a id="sym-1824883"></a>

## swap

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/localpointer.h, строка 295 · function

```
void swap(LocalPointer<T> & p1,LocalPointer<T> & p2)
```

Передаёт управление p1.swap с аргументами p2. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 295–297

```
296 Вызывает p1.swap(p2)
```

<a id="sym-1824884"></a>

## LocalPointer::adoptInstead

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/localpointer.h, строка 304 · function

```
void LocalPointer::adoptInstead(T * p)
```

AST · строки 304–307

```
305 Операция — delete LocalPointerBase<T>::ptr
306 Записывает в LocalPointerBase<T>::ptr значение p
```

<a id="sym-1824885"></a>

## LocalPointer::adoptInsteadAndCheckErrorCode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/localpointer.h, строка 323 · function

```
void LocalPointer::adoptInsteadAndCheckErrorCode(T * p,UErrorCode & errorCode)
```

AST · строки 323–333

```
324 Если (U_SUCCESS(errorCode))
325   Операция — delete LocalPointerBase<T>::ptr
326   Записывает в LocalPointerBase<T>::ptr значение p
327   Если (p==NULL)
328     Записывает в errorCode значение U_MEMORY_ALLOCATION_ERROR
330 Иначе
331   Операция — delete p
```

<a id="sym-1824886"></a>

## LocalPointer::operator std::unique_ptr<T>

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/localpointer.h, строка 347 · function

```
LocalPointer::operator std::unique_ptr<T>()
```

Границы Ctags · строки 347–349

```
348 Возвращает std::unique_ptr<T>(LocalPointerBase<T>::orphan())
```

<a id="sym-1824887"></a>

## LocalArray::LocalArray

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/localpointer.h, строка 381 · function

```
LocalArray::LocalArray(T * p=NULL)
```

AST · строки 381–381

```
381 Инициализирует — : LocalPointerBase<T>(p)
381 Пустое тело функции.
```

<a id="sym-1824888"></a>

## LocalArray::LocalArray

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/localpointer.h, строка 395 · function

```
LocalArray::LocalArray(T * p,UErrorCode & errorCode)
```

AST · строки 395–399

```
395 Инициализирует — : LocalPointerBase<T>(p)
396 Если (p==NULL && U_SUCCESS(errorCode))
397   Записывает в errorCode значение U_MEMORY_ALLOCATION_ERROR
```

<a id="sym-1824889"></a>

## LocalArray::LocalArray

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/localpointer.h, строка 405 · function

```
LocalArray::LocalArray(LocalArray<T> && src)
```

AST · строки 405–407

```
405 Инициализирует — : LocalPointerBase<T>(src.ptr)
406 Записывает в src.ptr значение NULL
```

<a id="sym-1824890"></a>

## LocalArray::LocalArray

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/localpointer.h, строка 420 · function

```
LocalArray::LocalArray(std::unique_ptr<T[]> && p)
```

AST · строки 420–421

```
421 Инициализирует — : LocalPointerBase<T>(p.release())
421 Пустое тело функции.
```

<a id="sym-1824891"></a>

## LocalArray::~LocalArray

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/localpointer.h, строка 428 · function

```
LocalArray::~LocalArray()
```

AST · строки 428–430

```
429 Операция — delete[] LocalPointerBase<T>::ptr
```

<a id="sym-1824892"></a>

## LocalArray::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/localpointer.h, строка 438 · function

```
LocalArray<T> & LocalArray::operator =(LocalArray<T> && src)
```

Границы Ctags · строки 438–443

```
439 Операция — delete[] LocalPointerBase<T>::ptr
440 Записывает в LocalPointerBase<T>::ptr значение src.ptr
441 Записывает в src.ptr значение NULL
442 Возвращает *this
```

<a id="sym-1824893"></a>

## LocalArray::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/localpointer.h, строка 454 · function

```
LocalArray<T> & LocalArray::operator =(std::unique_ptr<T[]> && p)
```

Границы Ctags · строки 454–457

```
455 Вызывает adoptInstead(p.release())
456 Возвращает *this
```

<a id="sym-1824894"></a>

## LocalArray::swap

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/localpointer.h, строка 465 · function

```
void LocalArray::swap(LocalArray<T> & other)
```

AST · строки 465–469

```
466 Объявляет — T *temp=LocalPointerBase<T>::ptr;
467 Записывает в LocalPointerBase<T>::ptr значение other.ptr
468 Записывает в other.ptr значение temp
```

<a id="sym-1824895"></a>

## swap

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/localpointer.h, строка 476 · function

```
void swap(LocalArray<T> & p1,LocalArray<T> & p2)
```

Передаёт управление p1.swap с аргументами p2. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 476–478

```
477 Вызывает p1.swap(p2)
```

<a id="sym-1824896"></a>

## LocalArray::adoptInstead

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/localpointer.h, строка 485 · function

```
void LocalArray::adoptInstead(T * p)
```

AST · строки 485–488

```
486 Операция — delete[] LocalPointerBase<T>::ptr
487 Записывает в LocalPointerBase<T>::ptr значение p
```

<a id="sym-1824897"></a>

## LocalArray::adoptInsteadAndCheckErrorCode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/localpointer.h, строка 504 · function

```
void LocalArray::adoptInsteadAndCheckErrorCode(T * p,UErrorCode & errorCode)
```

AST · строки 504–514

```
505 Если (U_SUCCESS(errorCode))
506   Операция — delete[] LocalPointerBase<T>::ptr
507   Записывает в LocalPointerBase<T>::ptr значение p
508   Если (p==NULL)
509     Записывает в errorCode значение U_MEMORY_ALLOCATION_ERROR
511 Иначе
512   Операция — delete[] p
```

<a id="sym-1824898"></a>

## LocalArray::operator []

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/localpointer.h, строка 522 · function

```
T & LocalArray::operator [](ptrdiff_t i) const
```

Границы Ctags · строки 522–522

```
522 Возвращает LocalPointerBase<T>::ptr[i]
```

<a id="sym-1824899"></a>

## LocalArray::operator std::unique_ptr<T[]>

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/localpointer.h, строка 536 · function

```
LocalArray::operator std::unique_ptr<T[]>()
```

Границы Ctags · строки 536–538

```
537 Возвращает std::unique_ptr<T[]>(LocalPointerBase<T>::orphan())
```

<a id="sym-1824900"></a>

## LocaleDisplayNames::~LocaleDisplayNames

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locdspnm.h, строка 42 · prototype

```
LocaleDisplayNames::~LocaleDisplayNames()
```

Комментарий исходника

```
Destructor.
@stable ICU 4.4
```

<a id="sym-1824901"></a>

## LocaleDisplayNames::createInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locdspnm.h, строка 52 · prototype

```
LocaleDisplayNames * U_EXPORT2 LocaleDisplayNames::createInstance(const Locale & locale)
```

Комментарий исходника

```
Convenience overload of
{@link #createInstance(const Locale& locale, UDialectHandling dialectHandling)}
that specifies STANDARD dialect handling.
@param locale the display locale
@return a LocaleDisplayNames instance
@stable ICU 4.4
```

<a id="sym-1824902"></a>

## LocaleDisplayNames::createInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locdspnm.h, строка 64 · prototype

```
LocaleDisplayNames * U_EXPORT2 LocaleDisplayNames::createInstance(const Locale & locale,UDialectHandling dialectHandling)
```

Комментарий исходника

```
Returns an instance of LocaleDisplayNames that returns names
formatted for the provided locale, using the provided
dialectHandling.

@param locale the display locale
@param dialectHandling how to select names for locales
@return a LocaleDisplayNames instance
@stable ICU 4.4
```

<a id="sym-1824903"></a>

## LocaleDisplayNames::createInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locdspnm.h, строка 78 · prototype

```
LocaleDisplayNames * U_EXPORT2 LocaleDisplayNames::createInstance(const Locale & locale,UDisplayContext * contexts,int32_t length)
```

Комментарий исходника

```
Returns an instance of LocaleDisplayNames that returns names formatted
for the provided locale, using the provided UDisplayContext settings.

@param locale the display locale
@param contexts List of one or more context settings (e.g. for dialect
              handling, capitalization, etc.
@param length Number of items in the contexts list
@return a LocaleDisplayNames instance
@stable ICU 51
```

<a id="sym-1824904"></a>

## LocaleDisplayNames::getLocale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locdspnm.h, строка 88 · prototype

```
const Locale & LocaleDisplayNames::getLocale() const
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1824905"></a>

## LocaleDisplayNames::getDialectHandling

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locdspnm.h, строка 95 · prototype

```
UDialectHandling LocaleDisplayNames::getDialectHandling() const
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1824906"></a>

## LocaleDisplayNames::getContext

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locdspnm.h, строка 103 · prototype

```
UDisplayContext LocaleDisplayNames::getContext(UDisplayContextType type) const
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1824907"></a>

## LocaleDisplayNames::localeDisplayName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locdspnm.h, строка 113 · prototype

```
UnicodeString & LocaleDisplayNames::localeDisplayName(const Locale & locale,UnicodeString & result) const
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1824908"></a>

## LocaleDisplayNames::localeDisplayName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locdspnm.h, строка 123 · prototype

```
UnicodeString & LocaleDisplayNames::localeDisplayName(const char * localeId,UnicodeString & result) const
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1824909"></a>

## LocaleDisplayNames::languageDisplayName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locdspnm.h, строка 134 · prototype

```
UnicodeString & LocaleDisplayNames::languageDisplayName(const char * lang,UnicodeString & result) const
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1824910"></a>

## LocaleDisplayNames::scriptDisplayName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locdspnm.h, строка 144 · prototype

```
UnicodeString & LocaleDisplayNames::scriptDisplayName(const char * script,UnicodeString & result) const
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1824911"></a>

## LocaleDisplayNames::scriptDisplayName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locdspnm.h, строка 154 · prototype

```
UnicodeString & LocaleDisplayNames::scriptDisplayName(UScriptCode scriptCode,UnicodeString & result) const
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1824912"></a>

## LocaleDisplayNames::regionDisplayName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locdspnm.h, строка 164 · prototype

```
UnicodeString & LocaleDisplayNames::regionDisplayName(const char * region,UnicodeString & result) const
```

Явное объявление · строки 164–164

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1824913"></a>

## LocaleDisplayNames::variantDisplayName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locdspnm.h, строка 174 · prototype

```
UnicodeString & LocaleDisplayNames::variantDisplayName(const char * variant,UnicodeString & result) const
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1824914"></a>

## LocaleDisplayNames::keyDisplayName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locdspnm.h, строка 184 · prototype

```
UnicodeString & LocaleDisplayNames::keyDisplayName(const char * key,UnicodeString & result) const
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1824915"></a>

## LocaleDisplayNames::keyValueDisplayName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locdspnm.h, строка 195 · prototype

```
UnicodeString & LocaleDisplayNames::keyValueDisplayName(const char * key,const char * value,UnicodeString & result) const
```

Явное объявление · строки 195–195

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1824916"></a>

## LocaleDisplayNames::createInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locdspnm.h, строка 199 · function

```
LocaleDisplayNames * LocaleDisplayNames::createInstance(const Locale & locale)
```

Возвращает результат LocaleDisplayNames::createInstance с аргументами locale, ULDN_STANDARD_NAMES. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–201

```
200 Возвращает LocaleDisplayNames::createInstance(locale, ULDN_STANDARD_NAMES)
```

<a id="sym-1824917"></a>

## locale_available_init

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 51 · prototype

```
U_NAMESPACE_BEGIN void U_CALLCONV locale_available_init()
```

Комментарий исходника

```
Forward Declarations
```

<a id="sym-1824918"></a>

## Locale::getRoot

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 195 · prototype

```
const Locale & U_EXPORT2 Locale::getRoot(void)
```

Комментарий исходника

```
Useful constant for the Root locale. @stable ICU 4.4
```

<a id="sym-1824919"></a>

## Locale::getEnglish

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 197 · prototype

```
const Locale & U_EXPORT2 Locale::getEnglish(void)
```

Комментарий исходника

```
Useful constant for this language. @stable ICU 2.0
```

<a id="sym-1824920"></a>

## Locale::getFrench

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 199 · prototype

```
const Locale & U_EXPORT2 Locale::getFrench(void)
```

Комментарий исходника

```
Useful constant for this language. @stable ICU 2.0
```

<a id="sym-1824921"></a>

## Locale::getGerman

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 201 · prototype

```
const Locale & U_EXPORT2 Locale::getGerman(void)
```

Комментарий исходника

```
Useful constant for this language. @stable ICU 2.0
```

<a id="sym-1824922"></a>

## Locale::getItalian

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 203 · prototype

```
const Locale & U_EXPORT2 Locale::getItalian(void)
```

Комментарий исходника

```
Useful constant for this language. @stable ICU 2.0
```

<a id="sym-1824923"></a>

## Locale::getJapanese

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 205 · prototype

```
const Locale & U_EXPORT2 Locale::getJapanese(void)
```

Комментарий исходника

```
Useful constant for this language. @stable ICU 2.0
```

<a id="sym-1824924"></a>

## Locale::getKorean

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 207 · prototype

```
const Locale & U_EXPORT2 Locale::getKorean(void)
```

Комментарий исходника

```
Useful constant for this language. @stable ICU 2.0
```

<a id="sym-1824925"></a>

## Locale::getChinese

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 209 · prototype

```
const Locale & U_EXPORT2 Locale::getChinese(void)
```

Комментарий исходника

```
Useful constant for this language. @stable ICU 2.0
```

<a id="sym-1824926"></a>

## Locale::getSimplifiedChinese

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 211 · prototype

```
const Locale & U_EXPORT2 Locale::getSimplifiedChinese(void)
```

Комментарий исходника

```
Useful constant for this language. @stable ICU 2.0
```

<a id="sym-1824927"></a>

## Locale::getTraditionalChinese

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 213 · prototype

```
const Locale & U_EXPORT2 Locale::getTraditionalChinese(void)
```

Комментарий исходника

```
Useful constant for this language. @stable ICU 2.0
```

<a id="sym-1824928"></a>

## Locale::getFrance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 216 · prototype

```
const Locale & U_EXPORT2 Locale::getFrance(void)
```

Комментарий исходника

```
Useful constant for this country/region. @stable ICU 2.0
```

<a id="sym-1824929"></a>

## Locale::getGermany

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 218 · prototype

```
const Locale & U_EXPORT2 Locale::getGermany(void)
```

Комментарий исходника

```
Useful constant for this country/region. @stable ICU 2.0
```

<a id="sym-1824930"></a>

## Locale::getItaly

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 220 · prototype

```
const Locale & U_EXPORT2 Locale::getItaly(void)
```

Комментарий исходника

```
Useful constant for this country/region. @stable ICU 2.0
```

<a id="sym-1824931"></a>

## Locale::getJapan

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 222 · prototype

```
const Locale & U_EXPORT2 Locale::getJapan(void)
```

Комментарий исходника

```
Useful constant for this country/region. @stable ICU 2.0
```

<a id="sym-1824932"></a>

## Locale::getKorea

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 224 · prototype

```
const Locale & U_EXPORT2 Locale::getKorea(void)
```

Комментарий исходника

```
Useful constant for this country/region. @stable ICU 2.0
```

<a id="sym-1824933"></a>

## Locale::getChina

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 226 · prototype

```
const Locale & U_EXPORT2 Locale::getChina(void)
```

Комментарий исходника

```
Useful constant for this country/region. @stable ICU 2.0
```

<a id="sym-1824934"></a>

## Locale::getPRC

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 228 · prototype

```
const Locale & U_EXPORT2 Locale::getPRC(void)
```

Комментарий исходника

```
Useful constant for this country/region. @stable ICU 2.0
```

<a id="sym-1824935"></a>

## Locale::getTaiwan

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 230 · prototype

```
const Locale & U_EXPORT2 Locale::getTaiwan(void)
```

Комментарий исходника

```
Useful constant for this country/region. @stable ICU 2.0
```

<a id="sym-1824936"></a>

## Locale::getUK

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 232 · prototype

```
const Locale & U_EXPORT2 Locale::getUK(void)
```

Комментарий исходника

```
Useful constant for this country/region. @stable ICU 2.0
```

<a id="sym-1824937"></a>

## Locale::getUS

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 234 · prototype

```
const Locale & U_EXPORT2 Locale::getUS(void)
```

Комментарий исходника

```
Useful constant for this country/region. @stable ICU 2.0
```

<a id="sym-1824938"></a>

## Locale::getCanada

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 236 · prototype

```
const Locale & U_EXPORT2 Locale::getCanada(void)
```

Комментарий исходника

```
Useful constant for this country/region. @stable ICU 2.0
```

<a id="sym-1824939"></a>

## Locale::getCanadaFrench

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 238 · prototype

```
const Locale & U_EXPORT2 Locale::getCanadaFrench(void)
```

Комментарий исходника

```
Useful constant for this country/region. @stable ICU 2.0
```

<a id="sym-1824940"></a>

## Locale::Locale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 248 · prototype

```
Locale::Locale()
```

Комментарий исходника

```
Construct a default locale object, a Locale for the default locale ID.

@see getDefault
@see uloc_getDefault
@stable ICU 2.0
```

<a id="sym-1824941"></a>

## Locale::Locale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 274 · prototype

```
Locale::Locale(const char * language,const char * country=0,const char * variant=0,const char * keywordsAndValues=0)
```

Комментарий исходника

```
Construct a locale from language, country, variant.
If an error occurs, then the constructed object will be "bogus"
(isBogus() will return TRUE).

@param language Lowercase two-letter or three-letter ISO-639 code.
 This parameter can instead be an ICU style C locale (e.g. "en_US"),
 but the other parameters must not be used.
 This parameter can be NULL; if so,
 the locale is initialized to match the current default locale.
 (This is the same as using the default constructor.)
 Please note: The Java Locale class does NOT accept the form
 'new Locale("en_US")' but only 'new Locale("en","US")'

@param country  Uppercase two-letter ISO-3166 code. (optional)
@param variant  Uppercase vendor and browser specific code. See class
                description. (optional)
@param keywordsAndValues A string consisting of keyword/values pairs, such as
                "collation=phonebook;currency=euro"

@see getDefault
@see uloc_getDefault
@stable ICU 2.0
```

<a id="sym-1824942"></a>

## Locale::Locale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 285 · prototype

```
Locale::Locale(const Locale & other)
```

Комментарий исходника

```
Initializes a Locale object from another Locale object.

@param other The Locale object being copied in.
@stable ICU 2.0
```

<a id="sym-1824943"></a>

## Locale::~Locale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 302 · prototype

```
Locale::~Locale()
```

Комментарий исходника

```
Destructor
@stable ICU 2.0
```

<a id="sym-1824944"></a>

## Locale::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 311 · prototype

```
Locale & Locale::operator =(const Locale & other)
```

Комментарий исходника

```
Replaces the entire contents of *this with the specified value.

@param other The Locale object being copied in.
@return      *this
@stable ICU 2.0
```

<a id="sym-1824945"></a>

## Locale::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 323 · prototype

```
Locale & Locale::operator =(Locale && other)
```

Комментарий исходника

```
Move assignment operator; might leave source in bogus state.
This locale will have the same contents that the source locale had.
The behavior is undefined if *this and the source are the same object.

@param other The Locale object being moved in.
@return      *this
@draft ICU 63
```

<a id="sym-1824946"></a>

## Locale::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 333 · prototype

```
UBool Locale::operator ==(const Locale & other) const
```

Комментарий исходника

```
Checks if two locale keys are the same.

@param other The locale key object to be compared with this.
@return      True if the two locale keys are the same, false otherwise.
@stable ICU 2.0
```

<a id="sym-1824947"></a>

## Locale::operator !=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 343 · prototype

```
UBool Locale::operator !=(const Locale & other) const
```

[Разбор связанной реализации](symbols-1826.md#sym-1825004)

Комментарий исходника

```
Checks if two locale keys are not the same.

@param other The locale key object to be compared with this.
@return      True if the two locale keys are not the same, false
             otherwise.
@stable ICU 2.0
```

<a id="sym-1824948"></a>

## Locale::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 356 · prototype

```
Locale * Locale::clone() const
```

Комментарий исходника

```
Clone this object.
Clones can be used concurrently in multiple threads.
If an error occurs, then NULL is returned.
The caller must delete the clone.

@return a clone of this object

@see getDynamicClassID
@stable ICU 2.8
```

<a id="sym-1824949"></a>

## Locale::getDefault

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 374 · prototype

```
const Locale & U_EXPORT2 Locale::getDefault(void)
```

Комментарий исходника

```
Common methods of getting the current default Locale. Used for the
presentation: menus, dialogs, etc. Generally set once when your applet or
application is initialized, then never reset. (If you do reset the
default locale, you probably want to reload your GUI, so that the change
is reflected in your interface.)

More advanced programs will allow users to use different locales for
different fields, e.g. in a spreadsheet.

Note that the initial setting will match the host system.
@return a reference to the Locale object for the default locale ID
@system
@stable ICU 2.0
```

<a id="sym-1824950"></a>

## Locale::setDefault

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 388 · prototype

```
void U_EXPORT2 Locale::setDefault(const Locale & newLocale,UErrorCode & success)
```

Комментарий исходника

```
Sets the default. Normally set once at the beginning of a process,
then never reset.
setDefault() only changes ICU's default locale ID, <strong>not</strong>
the default locale ID of the runtime environment.

@param newLocale Locale to set to.  If NULL, set to the value obtained
                 from the runtime environment.
@param success The error code.
@system
@stable ICU 2.0
```

<a id="sym-1824951"></a>

## Locale::forLanguageTag

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 410 · prototype

```
Locale U_EXPORT2 Locale::forLanguageTag(StringPiece tag,UErrorCode & status)
```

Комментарий исходника

```
Returns a Locale for the specified BCP47 language tag string.
If the specified language tag contains any ill-formed subtags,
the first such subtag and all following subtags are ignored.
<p>
This implements the 'Language-Tag' production of BCP47, and so
supports grandfathered (regular and irregular) as well as private
use language tags.  Private use tags are represented as 'x-whatever',
and grandfathered tags are converted to their canonical replacements
where they exist.  Note that a few grandfathered tags have no modern
replacement, these will be converted using the fallback described in
the first paragraph, so some information might be lost.
@param tag     the input BCP47 language tag.
@param status  error information if creating the Locale failed.
@return        the Locale for the specified BCP47 language tag.
@draft ICU 63
```

<a id="sym-1824952"></a>

## Locale::toLanguageTag

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 425 · prototype

```
void Locale::toLanguageTag(ByteSink & sink,UErrorCode & status) const
```

Комментарий исходника

```
Returns a well-formed language tag for this Locale.
<p>
<b>Note</b>: Any locale fields which do not satisfy the BCP47 syntax
requirement will be silently omitted from the result.

If this function fails, partial output may have been written to the sink.

@param sink    the output sink receiving the BCP47 language
               tag for this Locale.
@param status  error information if creating the language tag failed.
@draft ICU 63
```

<a id="sym-1824953"></a>

## Locale::toLanguageTag

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 438 · prototype

```
StringClass Locale::toLanguageTag(UErrorCode & status) const
```

[Разбор связанной реализации](symbols-1826.md#sym-1825005)

Комментарий исходника

```
Returns a well-formed language tag for this Locale.
<p>
<b>Note</b>: Any locale fields which do not satisfy the BCP47 syntax
requirement will be silently omitted from the result.

@param status  error information if creating the language tag failed.
@return        the BCP47 language tag for this Locale.
@draft ICU 63
```

<a id="sym-1824954"></a>

## Locale::createFromName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 450 · prototype

```
Locale U_EXPORT2 Locale::createFromName(const char * name)
```

Комментарий исходника

```
Creates a locale which has had minimal canonicalization
as per uloc_getName().
@param name The name to create from.  If name is null,
 the default Locale is used.
@return new locale object
@stable ICU 2.0
@see uloc_getName
```

<a id="sym-1824955"></a>

## Locale::createCanonical

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 460 · prototype

```
Locale U_EXPORT2 Locale::createCanonical(const char * name)
```

Комментарий исходника

```
Creates a locale from the given string after canonicalizing
the string by calling uloc_canonicalize().
@param name the locale ID to create from.  Must not be NULL.
@return a new locale object corresponding to the given name
@stable ICU 3.0
@see uloc_canonicalize
```

<a id="sym-1824956"></a>

## Locale::getLanguage

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 467 · prototype

```
const char * Locale::getLanguage() const
```

[Разбор связанной реализации](symbols-1826.md#sym-1825007)

Комментарий исходника

```
Returns the locale's ISO-639 language code.
@return      An alias to the code
@stable ICU 2.0
```

<a id="sym-1824957"></a>

## Locale::getScript

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 476 · prototype

```
const char * Locale::getScript() const
```

[Разбор связанной реализации](symbols-1826.md#sym-1825008)

Комментарий исходника

```
Returns the locale's ISO-15924 abbreviation script code.
@return      An alias to the code
@see uscript_getShortName
@see uscript_getCode
@stable ICU 2.8
```

<a id="sym-1824958"></a>

## Locale::getCountry

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 483 · prototype

```
const char * Locale::getCountry() const
```

[Разбор связанной реализации](symbols-1826.md#sym-1825006)

Комментарий исходника

```
Returns the locale's ISO-3166 country code.
@return      An alias to the code
@stable ICU 2.0
```

<a id="sym-1824959"></a>

## Locale::getVariant

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 490 · prototype

```
const char * Locale::getVariant() const
```

[Разбор связанной реализации](symbols-1826.md#sym-1825009)

Комментарий исходника

```
Returns the locale's variant code.
@return      An alias to the code
@stable ICU 2.0
```

<a id="sym-1824960"></a>

## Locale::getName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 500 · prototype

```
const char * Locale::getName() const
```

[Разбор связанной реализации](symbols-1826.md#sym-1825010)

Комментарий исходника

```
Returns the programmatic name of the entire locale, with the language,
country and variant separated by underbars. If a field is missing, up
to two leading underbars will occur. Example: "en", "de_DE", "en_US_WIN",
"de__POSIX", "fr__MAC", "__MAC", "_MT", "_FR_EURO"
@return      A pointer to "name".
@stable ICU 2.0
```

<a id="sym-1824961"></a>

## Locale::getBaseName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 509 · prototype

```
const char * Locale::getBaseName() const
```

Комментарий исходника

```
Returns the programmatic name of the entire locale as getName() would return,
but without keywords.
@return      A pointer to "name".
@see getName
@stable ICU 2.8
```

<a id="sym-1824962"></a>

## Locale::addLikelySubtags

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 541 · prototype

```
void Locale::addLikelySubtags(UErrorCode & status)
```

Комментарий исходника

```
Add the likely subtags for this Locale, per the algorithm described
in the following CLDR technical report:

  http://www.unicode.org/reports/tr35/#Likely_Subtags

If this Locale is already in the maximal form, or not valid, or there is
no data available for maximization, the Locale will be unchanged.

For example, "und-Zzzz" cannot be maximized, since there is no
reasonable maximization.

Examples:

"en" maximizes to "en_Latn_US"

"de" maximizes to "de_Latn_US"

"sr" maximizes to "sr_Cyrl_RS"

"sh" maximizes to "sr_Latn_RS" (Note this will not reverse.)

"zh_Hani" maximizes to "zh_Hans_CN" (Note this will not reverse.)

@param status  error information if maximizing this Locale failed.
               If this Locale is not well-formed, the error code is
               U_ILLEGAL_ARGUMENT_ERROR.
@draft ICU 63
```

<a id="sym-1824963"></a>

## Locale::minimizeSubtags

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 572 · prototype

```
void Locale::minimizeSubtags(UErrorCode & status)
```

Комментарий исходника

```
Minimize the subtags for this Locale, per the algorithm described
in the following CLDR technical report:

  http://www.unicode.org/reports/tr35/#Likely_Subtags

If this Locale is already in the minimal form, or not valid, or there is
no data available for minimization, the Locale will be unchanged.

Since the minimization algorithm relies on proper maximization, see the
comments for addLikelySubtags for reasons why there might not be any
data.

Examples:

"en_Latn_US" minimizes to "en"

"de_Latn_US" minimizes to "de"

"sr_Cyrl_RS" minimizes to "sr"

"zh_Hant_TW" minimizes to "zh_TW" (The region is preferred to the
script, and minimizing to "zh" would imply "zh_Hans_CN".)

@param status  error information if maximizing this Locale failed.
               If this Locale is not well-formed, the error code is
               U_ILLEGAL_ARGUMENT_ERROR.
@draft ICU 63
```

<a id="sym-1824964"></a>

## Locale::createKeywords

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 584 · prototype

```
StringEnumeration * Locale::createKeywords(UErrorCode & status) const
```

Комментарий исходника

```
Gets the list of keywords for the specified locale.

@param status the status code
@return pointer to StringEnumeration class, or NULL if there are no keywords. 
Client must dispose of it by calling delete.
@see getKeywords
@stable ICU 2.8
```

<a id="sym-1824965"></a>

## Locale::createUnicodeKeywords

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 597 · prototype

```
StringEnumeration * Locale::createUnicodeKeywords(UErrorCode & status) const
```

Комментарий исходника

```
Gets the list of Unicode keywords for the specified locale.

@param status the status code
@return pointer to StringEnumeration class, or NULL if there are no keywords.
Client must dispose of it by calling delete.
@see getUnicodeKeywords
@draft ICU 63
```

<a id="sym-1824966"></a>

## Locale::getKeywords

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 611 · prototype

```
void Locale::getKeywords(OutputIterator iterator,UErrorCode & status) const
```

[Разбор связанной реализации](symbols-1826.md#sym-1825011)

Комментарий исходника

```
Gets the set of keywords for this Locale.

A wrapper to call createKeywords() and write the resulting
keywords as standard strings (or compatible objects) into any kind of
container that can be written to by an STL style output iterator.

@param iterator  an STL style output iterator to write the keywords to.
@param status    error information if creating set of keywords failed.
@draft ICU 63
```

<a id="sym-1824967"></a>

## Locale::getUnicodeKeywords

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 625 · prototype

```
void Locale::getUnicodeKeywords(OutputIterator iterator,UErrorCode & status) const
```

[Разбор связанной реализации](symbols-1826.md#sym-1825012)

Комментарий исходника

```
Gets the set of Unicode keywords for this Locale.

A wrapper to call createUnicodeKeywords() and write the resulting
keywords as standard strings (or compatible objects) into any kind of
container that can be written to by an STL style output iterator.

@param iterator  an STL style output iterator to write the keywords to.
@param status    error information if creating set of keywords failed.
@draft ICU 63
```

<a id="sym-1824968"></a>

## Locale::getKeywordValue

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 645 · prototype

```
int32_t Locale::getKeywordValue(const char * keywordName,char * buffer,int32_t bufferCapacity,UErrorCode & status) const
```

Комментарий исходника

```
Gets the value for a keyword.

This uses legacy keyword=value pairs, like "collation=phonebook".

ICU4C doesn't do automatic conversion between legacy and Unicode
keywords and values in getters and setters (as opposed to ICU4J).

@param keywordName name of the keyword for which we want the value. Case insensitive.
@param buffer The buffer to receive the keyword value.
@param bufferCapacity The capacity of receiving buffer
@param status Returns any error information while performing this operation.
@return the length of the keyword value

@stable ICU 2.8
```

<a id="sym-1824969"></a>

## Locale::getKeywordValue

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 661 · prototype

```
void Locale::getKeywordValue(StringPiece keywordName,ByteSink & sink,UErrorCode & status) const
```

Комментарий исходника

```
Gets the value for a keyword.

This uses legacy keyword=value pairs, like "collation=phonebook".

ICU4C doesn't do automatic conversion between legacy and Unicode
keywords and values in getters and setters (as opposed to ICU4J).

@param keywordName  name of the keyword for which we want the value.
@param sink         the sink to receive the keyword value.
@param status       error information if getting the value failed.
@draft ICU 63
```

<a id="sym-1824970"></a>

## Locale::getKeywordValue

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 677 · prototype

```
StringClass Locale::getKeywordValue(StringPiece keywordName,UErrorCode & status) const
```

[Разбор связанной реализации](symbols-1826.md#sym-1825013)

Комментарий исходника

```
Gets the value for a keyword.

This uses legacy keyword=value pairs, like "collation=phonebook".

ICU4C doesn't do automatic conversion between legacy and Unicode
keywords and values in getters and setters (as opposed to ICU4J).

@param keywordName  name of the keyword for which we want the value.
@param status       error information if getting the value failed.
@return             the keyword value.
@draft ICU 63
```

<a id="sym-1824971"></a>

## Locale::getUnicodeKeywordValue

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 692 · prototype

```
void Locale::getUnicodeKeywordValue(StringPiece keywordName,ByteSink & sink,UErrorCode & status) const
```

Комментарий исходника

```
Gets the Unicode value for a Unicode keyword.

This uses Unicode key-value pairs, like "co-phonebk".

ICU4C doesn't do automatic conversion between legacy and Unicode
keywords and values in getters and setters (as opposed to ICU4J).

@param keywordName  name of the keyword for which we want the value.
@param sink         the sink to receive the keyword value.
@param status       error information if getting the value failed.
@draft ICU 63
```

<a id="sym-1824972"></a>

## Locale::getUnicodeKeywordValue

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 708 · prototype

```
StringClass Locale::getUnicodeKeywordValue(StringPiece keywordName,UErrorCode & status) const
```

[Разбор связанной реализации](symbols-1826.md#sym-1825014)

Комментарий исходника

```
Gets the Unicode value for a Unicode keyword.

This uses Unicode key-value pairs, like "co-phonebk".

ICU4C doesn't do automatic conversion between legacy and Unicode
keywords and values in getters and setters (as opposed to ICU4J).

@param keywordName  name of the keyword for which we want the value.
@param status       error information if getting the value failed.
@return             the keyword value.
@draft ICU 63
```

<a id="sym-1824973"></a>

## Locale::setKeywordValue

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 730 · prototype

```
void Locale::setKeywordValue(const char * keywordName,const char * keywordValue,UErrorCode & status)
```

Комментарий исходника

```
Sets or removes the value for a keyword.

For removing all keywords, use getBaseName(),
and construct a new Locale if it differs from getName().

This uses legacy keyword=value pairs, like "collation=phonebook".

ICU4C doesn't do automatic conversion between legacy and Unicode
keywords and values in getters and setters (as opposed to ICU4J).

@param keywordName name of the keyword to be set. Case insensitive.
@param keywordValue value of the keyword to be set. If 0-length or
 NULL, will result in the keyword being removed. No error is given if
 that keyword does not exist.
@param status Returns any error information while performing this operation.

@stable ICU 49
```

<a id="sym-1824974"></a>

## Locale::setKeywordValue

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 751 · prototype

```
void Locale::setKeywordValue(StringPiece keywordName,StringPiece keywordValue,UErrorCode & status)
```

Комментарий исходника

```
Sets or removes the value for a keyword.

For removing all keywords, use getBaseName(),
and construct a new Locale if it differs from getName().

This uses legacy keyword=value pairs, like "collation=phonebook".

ICU4C doesn't do automatic conversion between legacy and Unicode
keywords and values in getters and setters (as opposed to ICU4J).

@param keywordName name of the keyword to be set.
@param keywordValue value of the keyword to be set. If 0-length or
 NULL, will result in the keyword being removed. No error is given if
 that keyword does not exist.
@param status Returns any error information while performing this operation.
@draft ICU 63
```

<a id="sym-1824975"></a>

## Locale::setUnicodeKeywordValue

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 771 · prototype

```
void Locale::setUnicodeKeywordValue(StringPiece keywordName,StringPiece keywordValue,UErrorCode & status)
```

Комментарий исходника

```
Sets or removes the Unicode value for a Unicode keyword.

For removing all keywords, use getBaseName(),
and construct a new Locale if it differs from getName().

This uses Unicode key-value pairs, like "co-phonebk".

ICU4C doesn't do automatic conversion between legacy and Unicode
keywords and values in getters and setters (as opposed to ICU4J).

@param keywordName name of the keyword to be set.
@param keywordValue value of the keyword to be set. If 0-length or
 NULL, will result in the keyword being removed. No error is given if
 that keyword does not exist.
@param status Returns any error information while performing this operation.
@draft ICU 63
```

<a id="sym-1824976"></a>

## Locale::getISO3Language

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 780 · prototype

```
const char * Locale::getISO3Language() const
```

Комментарий исходника

```
returns the locale's three-letter language code, as specified
in ISO draft standard ISO-639-2.
@return      An alias to the code, or an empty string
@stable ICU 2.0
```

<a id="sym-1824977"></a>

## Locale::getISO3Country

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 787 · prototype

```
const char * Locale::getISO3Country() const
```

Комментарий исходника

```
Fills in "name" with the locale's three-letter ISO-3166 country code.
@return      An alias to the code, or an empty string
@stable ICU 2.0
```

<a id="sym-1824978"></a>

## Locale::getLCID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 796 · prototype

```
uint32_t Locale::getLCID(void) const
```

Комментарий исходника

```
Returns the Windows LCID value corresponding to this locale.
This value is stored in the resource data for the locale as a one-to-four-digit
hexadecimal number.  If the resource is missing, in the wrong format, or
there is no Windows LCID value that corresponds to this locale, returns 0.
@stable ICU 2.0
```

<a id="sym-1824979"></a>

## Locale::isRightToLeft

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 811 · prototype

```
UBool Locale::isRightToLeft() const
```

Комментарий исходника

```
Returns whether this locale's script is written right-to-left.
If there is no script subtag, then the likely script is used, see uloc_addLikelySubtags().
If no likely script is known, then FALSE is returned.

A script is right-to-left according to the CLDR script metadata
which corresponds to whether the script's letters have Bidi_Class=R or AL.

Returns TRUE for "ar" and "en-Hebr", FALSE for "zh" and "fa-Cyrl".

@return TRUE if the locale's script is written right-to-left
@stable ICU 54
```

<a id="sym-1824980"></a>

## Locale::getDisplayLanguage

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 822 · prototype

```
UnicodeString & Locale::getDisplayLanguage(UnicodeString & dispLang) const
```

Комментарий исходника

```
Fills in "dispLang" with the name of this locale's language in a format suitable for
user display in the default locale.  For example, if the locale's language code is
"fr" and the default locale's language code is "en", this function would set
dispLang to "French".
@param dispLang  Receives the language's display name.
@return          A reference to "dispLang".
@stable ICU 2.0
```

<a id="sym-1824981"></a>

## Locale::getDisplayLanguage

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 837 · prototype

```
UnicodeString & Locale::getDisplayLanguage(const Locale & displayLocale,UnicodeString & dispLang) const
```

Комментарий исходника

```
Fills in "dispLang" with the name of this locale's language in a format suitable for
user display in the locale specified by "displayLocale".  For example, if the locale's
language code is "en" and displayLocale's language code is "fr", this function would set
dispLang to "Anglais".
@param displayLocale  Specifies the locale to be used to display the name.  In other words,
                 if the locale's language code is "en", passing Locale::getFrench() for
                 displayLocale would result in "Anglais", while passing Locale::getGerman()
                 for displayLocale would result in "Englisch".
@param dispLang  Receives the language's display name.
@return          A reference to "dispLang".
@stable ICU 2.0
```

<a id="sym-1824982"></a>

## Locale::getDisplayScript

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 849 · prototype

```
UnicodeString & Locale::getDisplayScript(UnicodeString & dispScript) const
```

Комментарий исходника

```
Fills in "dispScript" with the name of this locale's script in a format suitable
for user display in the default locale.  For example, if the locale's script code
is "LATN" and the default locale's language code is "en", this function would set
dispScript to "Latin".
@param dispScript    Receives the scripts's display name.
@return              A reference to "dispScript".
@stable ICU 2.8
```

<a id="sym-1824983"></a>

## Locale::getDisplayScript

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 865 · prototype

```
UnicodeString & Locale::getDisplayScript(const Locale & displayLocale,UnicodeString & dispScript) const
```

Комментарий исходника

```
Fills in "dispScript" with the name of this locale's country in a format suitable
for user display in the locale specified by "displayLocale".  For example, if the locale's
script code is "LATN" and displayLocale's language code is "en", this function would set
dispScript to "Latin".
@param displayLocale      Specifies the locale to be used to display the name.  In other
                     words, if the locale's script code is "LATN", passing
                     Locale::getFrench() for displayLocale would result in "", while
                     passing Locale::getGerman() for displayLocale would result in
                     "".
@param dispScript    Receives the scripts's display name.
@return              A reference to "dispScript".
@stable ICU 2.8
```

<a id="sym-1824984"></a>

## Locale::getDisplayCountry

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 877 · prototype

```
UnicodeString & Locale::getDisplayCountry(UnicodeString & dispCountry) const
```

Комментарий исходника

```
Fills in "dispCountry" with the name of this locale's country in a format suitable
for user display in the default locale.  For example, if the locale's country code
is "FR" and the default locale's language code is "en", this function would set
dispCountry to "France".
@param dispCountry   Receives the country's display name.
@return              A reference to "dispCountry".
@stable ICU 2.0
```

<a id="sym-1824985"></a>

## Locale::getDisplayCountry

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 893 · prototype

```
UnicodeString & Locale::getDisplayCountry(const Locale & displayLocale,UnicodeString & dispCountry) const
```

Комментарий исходника

```
Fills in "dispCountry" with the name of this locale's country in a format suitable
for user display in the locale specified by "displayLocale".  For example, if the locale's
country code is "US" and displayLocale's language code is "fr", this function would set
dispCountry to "&Eacute;tats-Unis".
@param displayLocale      Specifies the locale to be used to display the name.  In other
                     words, if the locale's country code is "US", passing
                     Locale::getFrench() for displayLocale would result in "&Eacute;tats-Unis", while
                     passing Locale::getGerman() for displayLocale would result in
                     "Vereinigte Staaten".
@param dispCountry   Receives the country's display name.
@return              A reference to "dispCountry".
@stable ICU 2.0
```

<a id="sym-1824986"></a>

## Locale::getDisplayVariant

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 903 · prototype

```
UnicodeString & Locale::getDisplayVariant(UnicodeString & dispVar) const
```

Комментарий исходника

```
Fills in "dispVar" with the name of this locale's variant code in a format suitable
for user display in the default locale.
@param dispVar   Receives the variant's name.
@return          A reference to "dispVar".
@stable ICU 2.0
```

<a id="sym-1824987"></a>

## Locale::getDisplayVariant

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 913 · prototype

```
UnicodeString & Locale::getDisplayVariant(const Locale & displayLocale,UnicodeString & dispVar) const
```

Комментарий исходника

```
Fills in "dispVar" with the name of this locale's variant code in a format
suitable for user display in the locale specified by "displayLocale".
@param displayLocale  Specifies the locale to be used to display the name.
@param dispVar   Receives the variant's display name.
@return          A reference to "dispVar".
@stable ICU 2.0
```

<a id="sym-1824988"></a>

## Locale::getDisplayName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 927 · prototype

```
UnicodeString & Locale::getDisplayName(UnicodeString & name) const
```

Комментарий исходника

```
Fills in "name" with the name of this locale in a format suitable for user display
in the default locale.  This function uses getDisplayLanguage(), getDisplayCountry(),
and getDisplayVariant() to do its work, and outputs the display name in the format
"language (country[,variant])".  For example, if the default locale is en_US, then
fr_FR's display name would be "French (France)", and es_MX_Traditional's display name
would be "Spanish (Mexico,Traditional)".
@param name  Receives the locale's display name.
@return      A reference to "name".
@stable ICU 2.0
```

<a id="sym-1824989"></a>

## Locale::getDisplayName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 941 · prototype

```
UnicodeString & Locale::getDisplayName(const Locale & displayLocale,UnicodeString & name) const
```

Комментарий исходника

```
Fills in "name" with the name of this locale in a format suitable for user display
in the locale specified by "displayLocale".  This function uses getDisplayLanguage(),
getDisplayCountry(), and getDisplayVariant() to do its work, and outputs the display
name in the format "language (country[,variant])".  For example, if displayLocale is
fr_FR, then en_US's display name would be "Anglais (&Eacute;tats-Unis)", and no_NO_NY's
display name would be "norv&eacute;gien (Norv&egrave;ge,NY)".
@param displayLocale  Specifies the locale to be used to display the name.
@param name      Receives the locale's display name.
@return          A reference to "name".
@stable ICU 2.0
```

<a id="sym-1824990"></a>

## Locale::hashCode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 948 · prototype

```
int32_t Locale::hashCode(void) const
```

Комментарий исходника

```
Generates a hash code for the locale.
@stable ICU 2.0
```

<a id="sym-1824991"></a>

## Locale::setToBogus

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 958 · prototype

```
void Locale::setToBogus()
```

Комментарий исходника

```
Sets the locale to bogus
A bogus locale represents a non-existing locale associated
with services that can be instantiated from non-locale data
in addition to locale (for example, collation can be
instantiated from a locale and from a rule set).
@stable ICU 2.1
```

<a id="sym-1824992"></a>

## Locale::isBogus

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 965 · prototype

```
UBool Locale::isBogus(void) const
```

[Разбор связанной реализации](symbols-1826.md#sym-1825015)

Комментарий исходника

```
Gets the bogus state. Locale object can be bogus if it doesn't exist
@return FALSE if it is a real locale, TRUE if it is a bogus locale
@stable ICU 2.1
```

<a id="sym-1824993"></a>

## Locale::getAvailableLocales

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 975 · prototype

```
const Locale * U_EXPORT2 Locale::getAvailableLocales(int32_t & count)
```

Комментарий исходника

```
Returns a list of all installed locales.
@param count Receives the number of locales in the list.
@return      A pointer to an array of Locale objects.  This array is the list
             of all locales with installed resource files.  The called does NOT
             get ownership of this list, and must NOT delete it.
@stable ICU 2.0
```

<a id="sym-1824994"></a>

## Locale::getISOCountries

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 985 · prototype

```
const char * const * U_EXPORT2 Locale::getISOCountries()
```

Комментарий исходника

```
Gets a list of all available 2-letter country codes defined in ISO 3166.  This is a
pointer to an array of pointers to arrays of char.  All of these pointers are
owned by ICU-- do not delete them, and do not write through them.  The array is
terminated with a null pointer.
@return a list of all available country codes
@stable ICU 2.0
```

<a id="sym-1824995"></a>

## Locale::getISOLanguages

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 995 · prototype

```
const char * const * U_EXPORT2 Locale::getISOLanguages()
```

Комментарий исходника

```
Gets a list of all available language codes defined in ISO 639.  This is a pointer
to an array of pointers to arrays of char.  All of these pointers are owned
by ICU-- do not delete them, and do not write through them.  The array is
terminated with a null pointer.
@return a list of all available language codes
@stable ICU 2.0
```

<a id="sym-1824996"></a>

## Locale::getStaticClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 1002 · prototype

```
UClassID U_EXPORT2 Locale::getStaticClassID()
```

Комментарий исходника

```
ICU "poor man's RTTI", returns a UClassID for this class.

@stable ICU 2.2
```

<a id="sym-1824997"></a>

## Locale::getDynamicClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 1009 · prototype

```
UClassID Locale::getDynamicClassID() const
```

Комментарий исходника

```
ICU "poor man's RTTI", returns a UClassID for the actual class.

@stable ICU 2.2
```

<a id="sym-1824998"></a>

## Locale::setFromPOSIXID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 1017 · prototype

```
void Locale::setFromPOSIXID(const char * posixID)
```

Комментарий исходника

```
Set this from a single POSIX style locale string.
@internal
```

<a id="sym-1824999"></a>

## Locale::init

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 1028 · prototype

```
Locale & Locale::init(const char * cLocaleID,UBool canonicalize)
```

Комментарий исходника

```
Initialize the locale object with a new name.
Was deprecated - used in implementation - moved internal

@param cLocaleID The new locale name.
@param canonicalize whether to call uloc_canonicalize on cLocaleID
```

<a id="sym-1825000"></a>

## Locale::Locale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/locid.h, строка 1038 · prototype

```
Locale::Locale(ELocaleType)
```

Вхождение вызова · строки 1038–1038

```
1038 В теле другой функции вызывается Locale(ELocaleType). Эта запись индексатора указывает на место использования имени.
```

