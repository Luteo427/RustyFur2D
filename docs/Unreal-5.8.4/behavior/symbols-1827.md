# Записи 1826001–1827000

[По модулям](README.md) · [Предыдущий том](symbols-1826.md) · [Следующий том](symbols-1828.md)

<a id="sym-1826001"></a>

## ParsePosition::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/parsepos.h, строка 120 · prototype

```
ParsePosition * ParsePosition::clone() const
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

<a id="sym-1826002"></a>

## ParsePosition::getIndex

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/parsepos.h, строка 129 · prototype

```
int32_t ParsePosition::getIndex(void) const
```

Комментарий исходника

```
Retrieve the current parse position.  On input to a parse method, this
is the index of the character at which parsing will begin; on output, it
is the index of the character following the last character parsed.
@return the current index.
@stable ICU 2.0
```

<a id="sym-1826003"></a>

## ParsePosition::setIndex

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/parsepos.h, строка 136 · prototype

```
void ParsePosition::setIndex(int32_t index)
```

[Разбор связанной реализации](symbols-1827.md#sym-1826012)

Комментарий исходника

```
Set the current parse position.
@param index the new index.
@stable ICU 2.0
```

<a id="sym-1826004"></a>

## ParsePosition::setErrorIndex

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/parsepos.h, строка 145 · prototype

```
void ParsePosition::setErrorIndex(int32_t ei)
```

[Разбор связанной реализации](symbols-1827.md#sym-1826014)

Комментарий исходника

```
Set the index at which a parse error occurred.  Formatters
should set this before returning an error code from their
parseObject method.  The default value is -1 if this is not
set.
@stable ICU 2.0
```

<a id="sym-1826005"></a>

## ParsePosition::getErrorIndex

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/parsepos.h, строка 152 · prototype

```
int32_t ParsePosition::getErrorIndex(void) const
```

Комментарий исходника

```
Retrieve the index at which an error occurred, or -1 if the
error index has not been set.
@stable ICU 2.0
```

<a id="sym-1826006"></a>

## ParsePosition::getStaticClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/parsepos.h, строка 159 · prototype

```
UClassID U_EXPORT2 ParsePosition::getStaticClassID()
```

Комментарий исходника

```
ICU "poor man's RTTI", returns a UClassID for this class.

@stable ICU 2.2
```

<a id="sym-1826007"></a>

## ParsePosition::getDynamicClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/parsepos.h, строка 166 · prototype

```
UClassID ParsePosition::getDynamicClassID() const
```

Комментарий исходника

```
ICU "poor man's RTTI", returns a UClassID for the actual class.

@stable ICU 2.2
```

<a id="sym-1826008"></a>

## ParsePosition::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/parsepos.h, строка 185 · function

```
ParsePosition & ParsePosition::operator =(const ParsePosition & copy)
```

AST · строки 185–190

```
187 Записывает в index значение copy.index
188 Записывает в errorIndex значение copy.errorIndex
189 Возвращает *this
```

<a id="sym-1826009"></a>

## ParsePosition::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/parsepos.h, строка 193 · function

```
UBool ParsePosition::operator ==(const ParsePosition & copy) const
```

AST · строки 193–199

```
195 Если (index != copy.index || errorIndex != copy.errorIndex)
196   Возвращает FALSE
197 Иначе
198   Возвращает TRUE
```

<a id="sym-1826010"></a>

## ParsePosition::operator !=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/parsepos.h, строка 202 · function

```
UBool ParsePosition::operator !=(const ParsePosition & copy) const
```

AST · строки 202–205

```
204 Возвращает !operator==(copy)
```

<a id="sym-1826011"></a>

## ParsePosition::getIndex

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/parsepos.h, строка 208 · function

```
int32_t ParsePosition::getIndex() const
```

AST · строки 208–211

```
210 Возвращает index
```

<a id="sym-1826012"></a>

## ParsePosition::setIndex

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/parsepos.h, строка 214 · function

```
void ParsePosition::setIndex(int32_t offset)
```

Выполняет присваивание this->index из offset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 214–217

```
216 Записывает в this->index значение offset
```

<a id="sym-1826013"></a>

## ParsePosition::getErrorIndex

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/parsepos.h, строка 220 · function

```
int32_t ParsePosition::getErrorIndex() const
```

AST · строки 220–223

```
222 Возвращает errorIndex
```

<a id="sym-1826014"></a>

## ParsePosition::setErrorIndex

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/parsepos.h, строка 226 · function

```
void ParsePosition::setErrorIndex(int32_t ei)
```

Выполняет присваивание this->errorIndex из ei. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 226–229

```
228 Записывает в this->errorIndex значение ei
```

<a id="sym-1826015"></a>

## PluralFormat::PluralFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurfmt.h, строка 157 · prototype

```
PluralFormat::PluralFormat(UErrorCode & status)
```

Комментарий исходника

```
Creates a new cardinal-number <code>PluralFormat</code> for the default locale.
This locale will be used to get the set of plural rules and for standard
number formatting.
@param status  output param set to success/failure code on exit, which
               must not indicate a failure before the function call.
@stable ICU 4.0
```

<a id="sym-1826016"></a>

## PluralFormat::PluralFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurfmt.h, строка 168 · prototype

```
PluralFormat::PluralFormat(const Locale & locale,UErrorCode & status)
```

Комментарий исходника

```
Creates a new cardinal-number <code>PluralFormat</code> for a given locale.
@param locale the <code>PluralFormat</code> will be configured with
              rules for this locale. This locale will also be used for
              standard number formatting.
@param status output param set to success/failure code on exit, which
              must not indicate a failure before the function call.
@stable ICU 4.0
```

<a id="sym-1826017"></a>

## PluralFormat::PluralFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurfmt.h, строка 179 · prototype

```
PluralFormat::PluralFormat(const PluralRules & rules,UErrorCode & status)
```

Комментарий исходника

```
Creates a new <code>PluralFormat</code> for a given set of rules.
The standard number formatting will be done using the default locale.
@param rules   defines the behavior of the <code>PluralFormat</code>
               object.
@param status  output param set to success/failure code on exit, which
               must not indicate a failure before the function call.
@stable ICU 4.0
```

<a id="sym-1826018"></a>

## PluralFormat::PluralFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurfmt.h, строка 197 · prototype

```
PluralFormat::PluralFormat(const Locale & locale,const PluralRules & rules,UErrorCode & status)
```

Комментарий исходника

```
Creates a new <code>PluralFormat</code> for a given set of rules.
The standard number formatting will be done using the given locale.
@param locale  the default number formatting will be done using this
               locale.
@param rules   defines the behavior of the <code>PluralFormat</code>
               object.
@param status  output param set to success/failure code on exit, which
               must not indicate a failure before the function call.
@stable ICU 4.0
<p>
<h4>Sample code</h4>
\snippet samples/plurfmtsample/plurfmtsample.cpp PluralFormatExample1
\snippet samples/plurfmtsample/plurfmtsample.cpp PluralFormatExample
<p>
```

<a id="sym-1826019"></a>

## PluralFormat::PluralFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurfmt.h, строка 209 · prototype

```
PluralFormat::PluralFormat(const Locale & locale,UPluralType type,UErrorCode & status)
```

Комментарий исходника

```
Creates a new <code>PluralFormat</code> for the plural type.
The standard number formatting will be done using the given locale.
@param locale  the default number formatting will be done using this
               locale.
@param type    The plural type (e.g., cardinal or ordinal).
@param status  output param set to success/failure code on exit, which
               must not indicate a failure before the function call.
@stable ICU 50
```

<a id="sym-1826020"></a>

## PluralFormat::PluralFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurfmt.h, строка 221 · prototype

```
PluralFormat::PluralFormat(const UnicodeString & pattern,UErrorCode & status)
```

Комментарий исходника

```
Creates a new cardinal-number <code>PluralFormat</code> for a given pattern string.
The default locale will be used to get the set of plural rules and for
standard number formatting.
@param  pattern the pattern for this <code>PluralFormat</code>.
                errors are returned to status if the pattern is invalid.
@param status   output param set to success/failure code on exit, which
                must not indicate a failure before the function call.
@stable ICU 4.0
```

<a id="sym-1826021"></a>

## PluralFormat::PluralFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurfmt.h, строка 237 · prototype

```
PluralFormat::PluralFormat(const Locale & locale,const UnicodeString & pattern,UErrorCode & status)
```

Комментарий исходника

```
Creates a new cardinal-number <code>PluralFormat</code> for a given pattern string and
locale.
The locale will be used to get the set of plural rules and for
standard number formatting.
@param locale   the <code>PluralFormat</code> will be configured with
                rules for this locale. This locale will also be used for
                standard number formatting.
@param pattern  the pattern for this <code>PluralFormat</code>.
                errors are returned to status if the pattern is invalid.
@param status   output param set to success/failure code on exit, which
                must not indicate a failure before the function call.
@stable ICU 4.0
```

<a id="sym-1826022"></a>

## PluralFormat::PluralFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurfmt.h, строка 250 · prototype

```
PluralFormat::PluralFormat(const PluralRules & rules,const UnicodeString & pattern,UErrorCode & status)
```

Комментарий исходника

```
Creates a new <code>PluralFormat</code> for a given set of rules, a
pattern and a locale.
@param rules    defines the behavior of the <code>PluralFormat</code>
                object.
@param pattern  the pattern for this <code>PluralFormat</code>.
                errors are returned to status if the pattern is invalid.
@param status   output param set to success/failure code on exit, which
                must not indicate a failure before the function call.
@stable ICU 4.0
```

<a id="sym-1826023"></a>

## PluralFormat::PluralFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurfmt.h, строка 268 · prototype

```
PluralFormat::PluralFormat(const Locale & locale,const PluralRules & rules,const UnicodeString & pattern,UErrorCode & status)
```

Комментарий исходника

```
Creates a new <code>PluralFormat</code> for a given set of rules, a
pattern and a locale.
@param locale  the <code>PluralFormat</code> will be configured with
               rules for this locale. This locale will also be used for
               standard number formatting.
@param rules   defines the behavior of the <code>PluralFormat</code>
               object.
@param pattern the pattern for this <code>PluralFormat</code>.
               errors are returned to status if the pattern is invalid.
@param status  output param set to success/failure code on exit, which
               must not indicate a failure before the function call.
@stable ICU 4.0
```

<a id="sym-1826024"></a>

## PluralFormat::PluralFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurfmt.h, строка 286 · prototype

```
PluralFormat::PluralFormat(const Locale & locale,UPluralType type,const UnicodeString & pattern,UErrorCode & status)
```

Комментарий исходника

```
Creates a new <code>PluralFormat</code> for a plural type, a
pattern and a locale.
@param locale  the <code>PluralFormat</code> will be configured with
               rules for this locale. This locale will also be used for
               standard number formatting.
@param type    The plural type (e.g., cardinal or ordinal).
@param pattern the pattern for this <code>PluralFormat</code>.
               errors are returned to status if the pattern is invalid.
@param status  output param set to success/failure code on exit, which
               must not indicate a failure before the function call.
@stable ICU 50
```

<a id="sym-1826025"></a>

## PluralFormat::PluralFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurfmt.h, строка 295 · prototype

```
PluralFormat::PluralFormat(const PluralFormat & other)
```

Комментарий исходника

```
copy constructor.
@stable ICU 4.0
```

<a id="sym-1826026"></a>

## PluralFormat::~PluralFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurfmt.h, строка 301 · prototype

```
PluralFormat::~PluralFormat()
```

Комментарий исходника

```
Destructor.
@stable ICU 4.0
```

<a id="sym-1826027"></a>

## PluralFormat::applyPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurfmt.h, строка 315 · prototype

```
void PluralFormat::applyPattern(const UnicodeString & pattern,UErrorCode & status)
```

Комментарий исходника

```
Sets the pattern used by this plural format.
The method parses the pattern and creates a map of format strings
for the plural rules.
Patterns and their interpretation are specified in the class description.

@param pattern the pattern for this plural format
               errors are returned to status if the pattern is invalid.
@param status  output param set to success/failure code on exit, which
               must not indicate a failure before the function call.
@stable ICU 4.0
```

<a id="sym-1826028"></a>

## PluralFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurfmt.h, строка 332 · prototype

```
UnicodeString PluralFormat::format(int32_t number,UErrorCode & status) const
```

Комментарий исходника

```
Formats a plural message for a given number.

@param number  a number for which the plural message should be formatted
               for. If no pattern has been applied to this
               <code>PluralFormat</code> object yet, the formatted number
               will be returned.
@param status  output param set to success/failure code on exit, which
               must not indicate a failure before the function call.
@return        the string containing the formatted plural message.
@stable ICU 4.0
```

<a id="sym-1826029"></a>

## PluralFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurfmt.h, строка 346 · prototype

```
UnicodeString PluralFormat::format(double number,UErrorCode & status) const
```

Комментарий исходника

```
Formats a plural message for a given number.

@param number  a number for which the plural message should be formatted
               for. If no pattern has been applied to this
               PluralFormat object yet, the formatted number
               will be returned.
@param status  output param set to success or failure code on exit, which
               must not indicate a failure before the function call.
@return        the string containing the formatted plural message.
@stable ICU 4.0
```

<a id="sym-1826030"></a>

## PluralFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurfmt.h, строка 364 · prototype

```
UnicodeString & PluralFormat::format(int32_t number,UnicodeString & appendTo,FieldPosition & pos,UErrorCode & status) const
```

Комментарий исходника

```
Formats a plural message for a given number.

@param number   a number for which the plural message should be formatted
                for. If no pattern has been applied to this
                <code>PluralFormat</code> object yet, the formatted number
                will be returned.
@param appendTo output parameter to receive result.
                result is appended to existing contents.
@param pos      On input: an alignment field, if desired.
                On output: the offsets of the alignment field.
@param status   output param set to success/failure code on exit, which
                must not indicate a failure before the function call.
@return         the string containing the formatted plural message.
@stable ICU 4.0
```

<a id="sym-1826031"></a>

## PluralFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurfmt.h, строка 385 · prototype

```
UnicodeString & PluralFormat::format(double number,UnicodeString & appendTo,FieldPosition & pos,UErrorCode & status) const
```

Комментарий исходника

```
Formats a plural message for a given number.

@param number   a number for which the plural message should be formatted
                for. If no pattern has been applied to this
                PluralFormat object yet, the formatted number
                will be returned.
@param appendTo output parameter to receive result.
                result is appended to existing contents.
@param pos      On input: an alignment field, if desired.
                On output: the offsets of the alignment field.
@param status   output param set to success/failure code on exit, which
                must not indicate a failure before the function call.
@return         the string containing the formatted plural message.
@stable ICU 4.0
```

<a id="sym-1826032"></a>

## PluralFormat::setLocale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurfmt.h, строка 406 · prototype

```
void PluralFormat::setLocale(const Locale & locale,UErrorCode & status)
```

Комментарий исходника

```
Sets the locale used by this <code>PluraFormat</code> object.
Note: Calling this method resets this <code>PluraFormat</code> object,
    i.e., a pattern that was applied previously will be removed,
    and the NumberFormat is set to the default number format for
    the locale.  The resulting format behaves the same as one
    constructed from {@link #PluralFormat(const Locale& locale, UPluralType type, UErrorCode& status)}
    with UPLURAL_TYPE_CARDINAL.
@param locale  the <code>locale</code> to use to configure the formatter.
@param status  output param set to success/failure code on exit, which
               must not indicate a failure before the function call.
@deprecated ICU 50 This method clears the pattern and might create
            a different kind of PluralRules instance;
            use one of the constructors to create a new instance instead.
```

<a id="sym-1826033"></a>

## PluralFormat::setNumberFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurfmt.h, строка 418 · prototype

```
void PluralFormat::setNumberFormat(const NumberFormat * format,UErrorCode & status)
```

Комментарий исходника

```
Sets the number format used by this formatter.  You only need to
call this if you want a different number format than the default
formatter for the locale.
@param format  the number format to use.
@param status  output param set to success/failure code on exit, which
               must not indicate a failure before the function call.
@stable ICU 4.0
```

<a id="sym-1826034"></a>

## PluralFormat::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurfmt.h, строка 426 · prototype

```
PluralFormat & PluralFormat::operator =(const PluralFormat & other)
```

Комментарий исходника

```
Assignment operator

@param other    the PluralFormat object to copy from.
@stable ICU 4.0
```

<a id="sym-1826035"></a>

## PluralFormat::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurfmt.h, строка 435 · prototype

```
UBool PluralFormat::operator ==(const Format & other) const
```

Комментарий исходника

```
Return true if another object is semantically equal to this one.

@param other    the PluralFormat object to be compared with.
@return         true if other is semantically equal to this.
@stable ICU 4.0
```

<a id="sym-1826036"></a>

## PluralFormat::operator !=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurfmt.h, строка 444 · prototype

```
UBool PluralFormat::operator !=(const Format & other) const
```

Комментарий исходника

```
Return true if another object is semantically unequal to this one.

@param other    the PluralFormat object to be compared with.
@return         true if other is semantically unequal to this.
@stable ICU 4.0
```

<a id="sym-1826037"></a>

## PluralFormat::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurfmt.h, строка 451 · prototype

```
Format * PluralFormat::clone(void) const
```

Комментарий исходника

```
Clones this Format object polymorphically.  The caller owns the
result and should delete it when done.
@stable ICU 4.0
```

<a id="sym-1826038"></a>

## PluralFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurfmt.h, строка 467 · prototype

```
UnicodeString & PluralFormat::format(const Formattable & obj,UnicodeString & appendTo,FieldPosition & pos,UErrorCode & status) const
```

Комментарий исходника

```
Formats a plural message for a number taken from a Formattable object.

@param obj       The object containing a number for which the 
                 plural message should be formatted.
                 The object must be of a numeric type.
@param appendTo  output parameter to receive result.
                 Result is appended to existing contents.
@param pos       On input: an alignment field, if desired.
                 On output: the offsets of the alignment field.
@param status    output param filled with success/failure status.
@return          Reference to 'appendTo' parameter.
@stable ICU 4.0
```

<a id="sym-1826039"></a>

## PluralFormat::toPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurfmt.h, строка 480 · prototype

```
UnicodeString & PluralFormat::toPattern(UnicodeString & appendTo)
```

Комментарий исходника

```
Returns the pattern from applyPattern() or constructor().

@param  appendTo  output parameter to receive result.
                 Result is appended to existing contents.
@return the UnicodeString with inserted pattern.
@stable ICU 4.0
```

<a id="sym-1826040"></a>

## PluralFormat::parseObject

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurfmt.h, строка 504 · prototype

```
void PluralFormat::parseObject(const UnicodeString & source,Formattable & result,ParsePosition & parse_pos) const
```

Комментарий исходника

```
This method is not yet supported by <code>PluralFormat</code>.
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
@stable ICU 4.0
```

<a id="sym-1826041"></a>

## PluralFormat::getStaticClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurfmt.h, строка 514 · prototype

```
UClassID U_EXPORT2 PluralFormat::getStaticClassID(void)
```

Комментарий исходника

```
ICU "poor man's RTTI", returns a UClassID for this class.

@stable ICU 4.0
```

<a id="sym-1826042"></a>

## PluralFormat::getDynamicClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurfmt.h, строка 521 · prototype

```
UClassID PluralFormat::getDynamicClassID() const
```

Комментарий исходника

```
ICU "poor man's RTTI", returns a UClassID for the actual class.

@stable ICU 4.0
```

<a id="sym-1826043"></a>

## PluralFormat::PluralSelector::~PluralSelector

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurfmt.h, строка 529 · prototype

```
PluralFormat::PluralSelector::~PluralSelector()
```

Реализация для этой записи пока не установлена.

<a id="sym-1826044"></a>

## PluralFormat::PluralSelector::select

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurfmt.h, строка 539 · prototype

```
UnicodeString PluralFormat::PluralSelector::select(void * context,double number,UErrorCode & ec) const
```

Явное объявление · строки 539–539

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1826045"></a>

## PluralFormat::PluralSelectorAdapter::PluralSelectorAdapter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurfmt.h, строка 547 · function

```
PluralFormat::PluralSelectorAdapter::PluralSelectorAdapter()
```

AST · строки 547–548

```
547 Инициализирует — : pluralRules(NULL)
547 Пустое тело функции.
```

<a id="sym-1826046"></a>

## PluralFormat::PluralSelectorAdapter::~PluralSelectorAdapter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurfmt.h, строка 550 · prototype

```
PluralFormat::PluralSelectorAdapter::~PluralSelectorAdapter()
```

Реализация для этой записи пока не установлена.

<a id="sym-1826047"></a>

## PluralFormat::PluralSelectorAdapter::select

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurfmt.h, строка 552 · prototype

```
UnicodeString PluralFormat::PluralSelectorAdapter::select(void * context,double number,UErrorCode &) const
```

[Одноимённые определения макроса](macros.md#macro-2340)

<a id="sym-1826048"></a>

## PluralFormat::PluralSelectorAdapter::reset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurfmt.h, строка 554 · prototype

```
void PluralFormat::PluralSelectorAdapter::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1826049"></a>

## PluralFormat::PluralFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurfmt.h, строка 565 · prototype

```
PluralFormat::PluralFormat()
```

Реализация для этой записи пока не установлена.

<a id="sym-1826050"></a>

## PluralFormat::init

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurfmt.h, строка 566 · prototype

```
void PluralFormat::init(const PluralRules * rules,UPluralType type,UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826051"></a>

## PluralFormat::copyObjects

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurfmt.h, строка 571 · prototype

```
void PluralFormat::copyObjects(const PluralFormat & other)
```

Комментарий исходника

```
Copies dynamically allocated values (pointer fields).
Others are copied using their copy constructors and assignment operators.
```

<a id="sym-1826052"></a>

## PluralFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurfmt.h, строка 573 · prototype

```
UnicodeString & PluralFormat::format(const Formattable & numberObject,double number,UnicodeString & appendTo,FieldPosition & pos,UErrorCode & status) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826053"></a>

## PluralFormat::findSubMessage

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurfmt.h, строка 589 · prototype

```
int32_t PluralFormat::findSubMessage(const MessagePattern & pattern,int32_t partIndex,const PluralSelector & selector,void * context,double number,UErrorCode & ec)
```

Комментарий исходника

```
Finds the PluralFormat sub-message for the given number, or the "other" sub-message.
@param pattern A MessagePattern.
@param partIndex the index of the first PluralFormat argument style part.
@param selector the PluralSelector for mapping the number (minus offset) to a keyword.
@param context worker object for the selector.
@param number a number to be matched to one of the PluralFormat argument's explicit values,
       or mapped via the PluralSelector.
@param ec ICU error code.
@return the sub-message start part index.
```

<a id="sym-1826054"></a>

## PluralFormat::parseType

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurfmt.h, строка 593 · prototype

```
void PluralFormat::parseType(const UnicodeString & source,const NFRule * rbnfLenientScanner,Formattable & result,FieldPosition & pos) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826055"></a>

## PluralRules::PluralRules

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurrule.h, строка 208 · prototype

```
PluralRules::PluralRules(UErrorCode & status)
```

Комментарий исходника

```
Constructor.
@param status  Output param set to success/failure code on exit, which
               must not indicate a failure before the function call.

@stable ICU 4.0
```

<a id="sym-1826056"></a>

## PluralRules::PluralRules

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurrule.h, строка 214 · prototype

```
PluralRules::PluralRules(const PluralRules & other)
```

Комментарий исходника

```
Copy constructor.
@stable ICU 4.0
```

<a id="sym-1826057"></a>

## PluralRules::~PluralRules

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurrule.h, строка 220 · prototype

```
PluralRules::~PluralRules()
```

Комментарий исходника

```
Destructor.
@stable ICU 4.0
```

<a id="sym-1826058"></a>

## PluralRules::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurrule.h, строка 226 · prototype

```
PluralRules * PluralRules::clone() const
```

Комментарий исходника

```
Clone
@stable ICU 4.0
```

<a id="sym-1826059"></a>

## PluralRules::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurrule.h, строка 232 · prototype

```
PluralRules & PluralRules::operator =(const PluralRules &)
```

Комментарий исходника

```
Assignment operator.
@stable ICU 4.0
```

<a id="sym-1826060"></a>

## PluralRules::createRules

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurrule.h, строка 244 · prototype

```
PluralRules * U_EXPORT2 PluralRules::createRules(const UnicodeString & description,UErrorCode & status)
```

Комментарий исходника

```
Creates a PluralRules from a description if it is parsable, otherwise
returns NULL.

@param description rule description
@param status      Output param set to success/failure code on exit, which
                   must not indicate a failure before the function call.
@return            new PluralRules pointer. NULL if there is an error.
@stable ICU 4.0
```

<a id="sym-1826061"></a>

## PluralRules::createDefaultRules

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurrule.h, строка 255 · prototype

```
PluralRules * U_EXPORT2 PluralRules::createDefaultRules(UErrorCode & status)
```

Комментарий исходника

```
The default rules that accept any number.

@param status  Output param set to success/failure code on exit, which
               must not indicate a failure before the function call.
@return        new PluralRules pointer. NULL if there is an error.
@stable ICU 4.0
```

<a id="sym-1826062"></a>

## PluralRules::forLocale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurrule.h, строка 273 · prototype

```
PluralRules * U_EXPORT2 PluralRules::forLocale(const Locale & locale,UErrorCode & status)
```

Комментарий исходника

```
Provides access to the predefined cardinal-number <code>PluralRules</code> for a given
locale.
Same as forLocale(locale, UPLURAL_TYPE_CARDINAL, status).

@param locale  The locale for which a <code>PluralRules</code> object is
               returned.
@param status  Output param set to success/failure code on exit, which
               must not indicate a failure before the function call.
@return        The predefined <code>PluralRules</code> object pointer for
               this locale. If there's no predefined rules for this locale,
               the rules for the closest parent in the locale hierarchy
               that has one will  be returned.  The final fallback always
               returns the default 'other' rules.
@stable ICU 4.0
```

<a id="sym-1826063"></a>

## PluralRules::forLocale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurrule.h, строка 291 · prototype

```
PluralRules * U_EXPORT2 PluralRules::forLocale(const Locale & locale,UPluralType type,UErrorCode & status)
```

Комментарий исходника

```
Provides access to the predefined <code>PluralRules</code> for a given
locale and the plural type.

@param locale  The locale for which a <code>PluralRules</code> object is
               returned.
@param type    The plural type (e.g., cardinal or ordinal).
@param status  Output param set to success/failure code on exit, which
               must not indicate a failure before the function call.
@return        The predefined <code>PluralRules</code> object pointer for
               this locale. If there's no predefined rules for this locale,
               the rules for the closest parent in the locale hierarchy
               that has one will  be returned.  The final fallback always
               returns the default 'other' rules.
@stable ICU 50
```

<a id="sym-1826064"></a>

## PluralRules::getAvailableLocales

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurrule.h, строка 299 · prototype

```
StringEnumeration * U_EXPORT2 PluralRules::getAvailableLocales(UErrorCode & status)
```

Комментарий исходника

```
Return a StringEnumeration over the locales for which there is plurals data.
@return a StringEnumeration over the locales available.
@internal
```

<a id="sym-1826065"></a>

## PluralRules::hasOverride

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurrule.h, строка 307 · prototype

```
UBool PluralRules::hasOverride(const Locale & locale)
```

Комментарий исходника

```
Returns whether or not there are overrides.
@param locale       the locale to check.
@return
@internal
```

<a id="sym-1826066"></a>

## PluralRules::internalForLocale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurrule.h, строка 314 · prototype

```
PluralRules * U_EXPORT2 PluralRules::internalForLocale(const Locale & locale,UPluralType type,UErrorCode & status)
```

Комментарий исходника

```
For ICU use only.
creates a  SharedPluralRules object
@internal
```

<a id="sym-1826067"></a>

## PluralRules::createSharedInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurrule.h, строка 323 · prototype

```
const SharedPluralRules * U_EXPORT2 PluralRules::createSharedInstance(const Locale & locale,UPluralType type,UErrorCode & status)
```

Комментарий исходника

```
For ICU use only.
Returns handle to the shared, cached PluralRules instance.
Caller must call removeRef() on returned value once it is done with
the shared instance.
@internal
```

<a id="sym-1826068"></a>

## PluralRules::select

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurrule.h, строка 338 · prototype

```
UnicodeString PluralRules::select(int32_t number) const
```

[Одноимённые определения макроса](macros.md#macro-2340)

Комментарий исходника

```
Given an integer, returns the keyword of the first rule
that applies to  the number.  This function can be used with
isKeyword* functions to determine the keyword for default plural rules.

@param number  The number for which the rule has to be determined.
@return        The keyword of the selected rule.
@stable ICU 4.0
```

<a id="sym-1826069"></a>

## PluralRules::select

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurrule.h, строка 349 · prototype

```
UnicodeString PluralRules::select(double number) const
```

[Одноимённые определения макроса](macros.md#macro-2340)

Комментарий исходника

```
Given a floating-point number, returns the keyword of the first rule
that applies to  the number.  This function can be used with
isKeyword* functions to determine the keyword for default plural rules.

@param number  The number for which the rule has to be determined.
@return        The keyword of the selected rule.
@stable ICU 4.0
```

<a id="sym-1826070"></a>

## PluralRules::select

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurrule.h, строка 367 · prototype

```
UnicodeString PluralRules::select(const number::FormattedNumber & number,UErrorCode & status) const
```

[Одноимённые определения макроса](macros.md#macro-2340)

Комментарий исходника

```
Given a formatted number, returns the keyword of the first rule
that applies to  the number.  This function can be used with
isKeyword* functions to determine the keyword for default plural rules.

A FormattedNumber allows you to specify an exponent or trailing zeros,
which can affect the plural category. To get a FormattedNumber, see
NumberFormatter.

@param number  The number for which the rule has to be determined.
@param status  Set if an error occurs while selecting plural keyword.
               This could happen if the FormattedNumber is invalid.
@return        The keyword of the selected rule.
@draft ICU 64
```

<a id="sym-1826071"></a>

## PluralRules::select

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurrule.h, строка 374 · prototype

```
UnicodeString PluralRules::select(const IFixedDecimal & number) const
```

[Одноимённые определения макроса](macros.md#macro-2340)

Комментарий исходника

```
@internal
```

<a id="sym-1826072"></a>

## PluralRules::getKeywords

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurrule.h, строка 387 · prototype

```
StringEnumeration * PluralRules::getKeywords(UErrorCode & status) const
```

Комментарий исходника

```
Returns a list of all rule keywords used in this <code>PluralRules</code>
object.  The rule 'other' is always present by default.

@param status Output param set to success/failure code on exit, which
              must not indicate a failure before the function call.
@return       StringEnumeration with the keywords.
              The caller must delete the object.
@stable ICU 4.0
```

<a id="sym-1826073"></a>

## PluralRules::getUniqueKeywordValue

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurrule.h, строка 400 · prototype

```
double PluralRules::getUniqueKeywordValue(const UnicodeString & keyword)
```

Комментарий исходника

```
Deprecated Function, does not return useful results.

Originally intended to return a unique value for this keyword if it exists,
else the constant UPLRULES_NO_UNIQUE_VALUE.

@param keyword The keyword.
@return        Stub deprecated function returns UPLRULES_NO_UNIQUE_VALUE always.
@deprecated ICU 55
```

<a id="sym-1826074"></a>

## PluralRules::getAllKeywordValues

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurrule.h, строка 422 · prototype

```
int32_t PluralRules::getAllKeywordValues(const UnicodeString & keyword,double * dest,int32_t destCapacity,UErrorCode & status)
```

Комментарий исходника

```
Deprecated Function, does not produce useful results.

Originally intended to return all the values for which select() would return the keyword.
If the keyword is unknown, returns no values, but this is not an error.  If
the number of values is unlimited, returns no values and -1 as the
count.

The number of returned values is typically small.

@param keyword      The keyword.
@param dest         Array into which to put the returned values.  May
                    be NULL if destCapacity is 0.
@param destCapacity The capacity of the array, must be at least 0.
@param status       The error code. Deprecated function, always sets U_UNSUPPORTED_ERROR.
@return             The count of values available, or -1.  This count
                    can be larger than destCapacity, but no more than
                    destCapacity values will be written.
@deprecated ICU 55
```

<a id="sym-1826075"></a>

## PluralRules::getSamples

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurrule.h, строка 445 · prototype

```
int32_t PluralRules::getSamples(const UnicodeString & keyword,double * dest,int32_t destCapacity,UErrorCode & status)
```

Комментарий исходника

```
Returns sample values for which select() would return the keyword.  If
the keyword is unknown, returns no values, but this is not an error.

The number of returned values is typically small.

@param keyword      The keyword.
@param dest         Array into which to put the returned values.  May
                    be NULL if destCapacity is 0.
@param destCapacity The capacity of the array, must be at least 0.
@param status       The error code.
@return             The count of values written.
                    If more than destCapacity samples are available, then
                    only destCapacity are written, and destCapacity is returned as the count,
                    rather than setting a U_BUFFER_OVERFLOW_ERROR.
                    (The actual number of keyword values could be unlimited.)
@stable ICU 4.8
```

<a id="sym-1826076"></a>

## PluralRules::isKeyword

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurrule.h, строка 458 · prototype

```
UBool PluralRules::isKeyword(const UnicodeString & keyword) const
```

Комментарий исходника

```
Returns TRUE if the given keyword is defined in this
<code>PluralRules</code> object.

@param keyword  the input keyword.
@return         TRUE if the input keyword is defined.
                Otherwise, return FALSE.
@stable ICU 4.0
```

<a id="sym-1826077"></a>

## PluralRules::getKeywordOther

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurrule.h, строка 467 · prototype

```
UnicodeString PluralRules::getKeywordOther() const
```

Комментарий исходника

```
Returns keyword for default plural form.

@return         keyword for default plural form.
@stable ICU 4.0
```

<a id="sym-1826078"></a>

## PluralRules::getRules

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurrule.h, строка 474 · prototype

```
UnicodeString PluralRules::getRules() const
```

Комментарий исходника

```
@internal
```

<a id="sym-1826079"></a>

## PluralRules::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurrule.h, строка 485 · prototype

```
UBool PluralRules::operator ==(const PluralRules & other) const
```

Комментарий исходника

```
Compares the equality of two PluralRules objects.

@param other The other PluralRules object to be compared with.
@return      True if the given PluralRules is the same as this
             PluralRules; false otherwise.
@stable ICU 4.0
```

<a id="sym-1826080"></a>

## PluralRules::operator !=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurrule.h, строка 495 · function

```
UBool PluralRules::operator !=(const PluralRules & other) const
```

AST · строки 495–495

```
495 Возвращает !operator==(other)
```

<a id="sym-1826081"></a>

## PluralRules::getStaticClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurrule.h, строка 504 · prototype

```
UClassID U_EXPORT2 PluralRules::getStaticClassID(void)
```

Комментарий исходника

```
ICU "poor man's RTTI", returns a UClassID for this class.

@stable ICU 4.0
```

<a id="sym-1826082"></a>

## PluralRules::getDynamicClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurrule.h, строка 511 · prototype

```
UClassID PluralRules::getDynamicClassID() const
```

Комментарий исходника

```
ICU "poor man's RTTI", returns a UClassID for the actual class.

@stable ICU 4.0
```

<a id="sym-1826083"></a>

## PluralRules::PluralRules

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurrule.h, строка 517 · prototype

```
PluralRules::PluralRules()
```

Вхождение вызова · строки 517–517

```
517 В теле другой функции вызывается PluralRules(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1826084"></a>

## PluralRules::parseDescription

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurrule.h, строка 518 · prototype

```
void PluralRules::parseDescription(const UnicodeString & ruleData,UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826085"></a>

## PluralRules::getNumberValue

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurrule.h, строка 519 · prototype

```
int32_t PluralRules::getNumberValue(const UnicodeString & token) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826086"></a>

## PluralRules::getRuleFromResource

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurrule.h, строка 520 · prototype

```
UnicodeString PluralRules::getRuleFromResource(const Locale & locale,UPluralType type,UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826087"></a>

## PluralRules::rulesForKeyword

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/plurrule.h, строка 521 · prototype

```
RuleChain * PluralRules::rulesForKeyword(const UnicodeString & keyword) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826088"></a>

## u_getDataDirectory

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/putil.h, строка 69 · prototype

```
U_STABLE const char * U_EXPORT2 u_getDataDirectory(void)
```

Комментарий исходника

```
Return the ICU data directory. 
The data directory is where common format ICU data files (.dat files)
  are loaded from.  Note that normal use of the built-in ICU
  facilities does not require loading of an external data file;
  unless you are adding custom data to ICU, the data directory
  does not need to be set.

The data directory is determined as follows:
   If u_setDataDirectory() has been called, that is it, otherwise
   if the ICU_DATA environment variable is set, use that, otherwise
   If a data directory was specified at ICU build time
     <code>
\code
       #define ICU_DATA_DIR "path" 
\endcode
</code> use that,
   otherwise no data directory is available.

@return the data directory, or an empty string ("") if no data directory has
        been specified.
  
@stable ICU 2.0
```

<a id="sym-1826089"></a>

## u_setDataDirectory

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/putil.h, строка 91 · prototype

```
U_STABLE void U_EXPORT2 u_setDataDirectory(const char * directory)
```

Комментарий исходника

```
Set the ICU data directory. 
The data directory is where common format ICU data files (.dat files)
  are loaded from.  Note that normal use of the built-in ICU
  facilities does not require loading of an external data file;
  unless you are adding custom data to ICU, the data directory
  does not need to be set.

This function should be called at most once in a process, before the
first ICU operation (e.g., u_init()) that will require the loading of an
ICU data file.
This function is not thread-safe. Use it before calling ICU APIs from
multiple threads.

@param directory The directory to be set.

@see u_init
@stable ICU 2.0
```

<a id="sym-1826090"></a>

## u_getTimeZoneFilesDirectory

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/putil.h, строка 102 · prototype

```
U_INTERNAL const char * U_EXPORT2 u_getTimeZoneFilesDirectory(UErrorCode * status)
```

Комментарий исходника

```
Return the time zone files override directory, or an empty string if
no directory was specified. Certain time zone resources will be preferentially
loaded from individual files in this directory.

@return the time zone data override directory.
@internal
```

<a id="sym-1826091"></a>

## u_setTimeZoneFilesDirectory

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/putil.h, строка 112 · prototype

```
U_INTERNAL void U_EXPORT2 u_setTimeZoneFilesDirectory(const char * path,UErrorCode * status)
```

Комментарий исходника

```
Set the time zone files override directory.
This function is not thread safe; it must not be called concurrently with
  u_getTimeZoneFilesDirectory() or any other use of ICU time zone functions.
This function should only be called before using any ICU service that
  will access the time zone data.
@internal
```

<a id="sym-1826092"></a>

## u_charsToUChars

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/putil.h, строка 159 · prototype

```
U_STABLE void U_EXPORT2 u_charsToUChars(const char * cs,UChar * us,int32_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826093"></a>

## u_UCharsToChars

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/putil.h, строка 181 · prototype

```
U_STABLE void U_EXPORT2 u_UCharsToChars(const UChar * us,char * cs,int32_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826094"></a>

## RuleBasedBreakIterator::RuleBasedBreakIterator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbbi.h, строка 155 · prototype

```
RuleBasedBreakIterator::RuleBasedBreakIterator(RBBIDataHeader * data,UErrorCode & status)
```

Комментарий исходника

```
Constructor from a flattened set of RBBI data in malloced memory.
            RulesBasedBreakIterators built from a custom set of rules
            are created via this constructor; the rules are compiled
            into memory, then the break iterator is constructed here.

            The break iterator adopts the memory, and will
            free it when done.
@internal (private)
```

<a id="sym-1826095"></a>

## RuleBasedBreakIterator::RuleBasedBreakIterator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbbi.h, строка 168 · prototype

```
RuleBasedBreakIterator::RuleBasedBreakIterator()
```

Комментарий исходника

```
Default constructor.  Creates an empty shell of an iterator, with no
 rules or text to iterate over.   Object can subsequently be assigned to.
 @stable ICU 2.2
```

<a id="sym-1826096"></a>

## RuleBasedBreakIterator::RuleBasedBreakIterator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbbi.h, строка 176 · prototype

```
RuleBasedBreakIterator::RuleBasedBreakIterator(const RuleBasedBreakIterator & that)
```

Комментарий исходника

```
Copy constructor.  Will produce a break iterator with the same behavior,
and which iterates over the same text, as the one passed in.
@param that The RuleBasedBreakIterator passed to be copied
@stable ICU 2.0
```

<a id="sym-1826097"></a>

## RuleBasedBreakIterator::RuleBasedBreakIterator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbbi.h, строка 186 · prototype

```
RuleBasedBreakIterator::RuleBasedBreakIterator(const UnicodeString & rules,UParseError & parseError,UErrorCode & status)
```

Комментарий исходника

```
Construct a RuleBasedBreakIterator from a set of rules supplied as a string.
@param rules The break rules to be used.
@param parseError  In the event of a syntax error in the rules, provides the location
                   within the rules of the problem.
@param status Information on any errors encountered.
@stable ICU 2.2
```

<a id="sym-1826098"></a>

## RuleBasedBreakIterator::RuleBasedBreakIterator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbbi.h, строка 213 · prototype

```
RuleBasedBreakIterator::RuleBasedBreakIterator(const uint8_t * compiledRules,uint32_t ruleLength,UErrorCode & status)
```

Комментарий исходника

```
Construct a RuleBasedBreakIterator from a set of precompiled binary rules.
Binary rules are obtained from RulesBasedBreakIterator::getBinaryRules().
Construction of a break iterator in this way is substantially faster than
construction from source rules.

Ownership of the storage containing the compiled rules remains with the
caller of this function.  The compiled rules must not be  modified or
deleted during the life of the break iterator.

The compiled rules are not compatible across different major versions of ICU.
The compiled rules are compatible only between machines with the same
byte ordering (little or big endian) and the same base character set family
(ASCII or EBCDIC).

@see #getBinaryRules
@param compiledRules A pointer to the compiled break rules to be used.
@param ruleLength The length of the compiled break rules, in bytes.  This
  corresponds to the length value produced by getBinaryRules().
@param status Information on any errors encountered, including invalid
  binary rules.
@stable ICU 4.8
```

<a id="sym-1826099"></a>

## RuleBasedBreakIterator::RuleBasedBreakIterator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbbi.h, строка 229 · prototype

```
RuleBasedBreakIterator::RuleBasedBreakIterator(UDataMemory * image,UErrorCode & status)
```

Комментарий исходника

```
This constructor uses the udata interface to create a BreakIterator
whose internal tables live in a memory-mapped file.  "image" is an
ICU UDataMemory handle for the pre-compiled break iterator tables.
@param image handle to the memory image for the break iterator data.
       Ownership of the UDataMemory handle passes to the Break Iterator,
       which will be responsible for closing it when it is no longer needed.
@param status Information on any errors encountered.
@see udata_open
@see #getBinaryRules
@stable ICU 2.8
```

<a id="sym-1826100"></a>

## RuleBasedBreakIterator::~RuleBasedBreakIterator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbbi.h, строка 235 · prototype

```
RuleBasedBreakIterator::~RuleBasedBreakIterator()
```

Комментарий исходника

```
Destructor
 @stable ICU 2.0
```

<a id="sym-1826101"></a>

## RuleBasedBreakIterator::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbbi.h, строка 244 · prototype

```
RuleBasedBreakIterator & RuleBasedBreakIterator::operator =(const RuleBasedBreakIterator & that)
```

Комментарий исходника

```
Assignment operator.  Sets this iterator to have the same behavior,
and iterate over the same text, as the one passed in.
@param that The RuleBasedBreakItertor passed in
@return the newly created RuleBasedBreakIterator
 @stable ICU 2.0
```

<a id="sym-1826102"></a>

## RuleBasedBreakIterator::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbbi.h, строка 254 · prototype

```
UBool RuleBasedBreakIterator::operator ==(const BreakIterator & that) const
```

Комментарий исходника

```
Equality operator.  Returns TRUE if both BreakIterators are of the
same class, have the same behavior, and iterate over the same text.
@param that The BreakIterator to be compared for equality
@return TRUE if both BreakIterators are of the
same class, have the same behavior, and iterate over the same text.
 @stable ICU 2.0
```

<a id="sym-1826103"></a>

## RuleBasedBreakIterator::operator !=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbbi.h, строка 263 · prototype

```
UBool RuleBasedBreakIterator::operator !=(const BreakIterator & that) const
```

[Разбор связанной реализации](symbols-1827.md#sym-1826135)

Комментарий исходника

```
Not-equal operator.  If operator== returns TRUE, this returns FALSE,
and vice versa.
@param that The BreakIterator to be compared for inequality
@return TRUE if both BreakIterators are not same.
 @stable ICU 2.0
```

<a id="sym-1826104"></a>

## RuleBasedBreakIterator::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbbi.h, строка 275 · prototype

```
BreakIterator * RuleBasedBreakIterator::clone() const
```

Комментарий исходника

```
Returns a newly-constructed RuleBasedBreakIterator with the same
behavior, and iterating over the same text, as this one.
Differs from the copy constructor in that it is polymorphic, and
will correctly clone (copy) a derived class.
clone() is thread safe.  Multiple threads may simultaneously
clone the same source break iterator.
@return a newly-constructed RuleBasedBreakIterator
@stable ICU 2.0
```

<a id="sym-1826105"></a>

## RuleBasedBreakIterator::hashCode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbbi.h, строка 282 · prototype

```
int32_t RuleBasedBreakIterator::hashCode(void) const
```

Комментарий исходника

```
Compute a hash code for this BreakIterator
@return A hash code
 @stable ICU 2.0
```

<a id="sym-1826106"></a>

## RuleBasedBreakIterator::getRules

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbbi.h, строка 289 · prototype

```
const UnicodeString & RuleBasedBreakIterator::getRules(void) const
```

Комментарий исходника

```
Returns the description used to create this iterator
@return the description used to create this iterator
 @stable ICU 2.0
```

<a id="sym-1826107"></a>

## RuleBasedBreakIterator::getText

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbbi.h, строка 320 · prototype

```
CharacterIterator & RuleBasedBreakIterator::getText(void) const
```

Комментарий исходника

```
<p>
Return a CharacterIterator over the text being analyzed.
The returned character iterator is owned by the break iterator, and must
not be deleted by the caller.  Repeated calls to this function may
return the same CharacterIterator.
</p>
<p>
The returned character iterator must not be used concurrently with
the break iterator.  If concurrent operation is needed, clone the
returned character iterator first and operate on the clone.
</p>
<p>
When the break iterator is operating on text supplied via a UText,
this function will fail.  Lacking any way to signal failures, it
returns an CharacterIterator containing no text.
The function getUText() provides similar functionality,
is reliable, and is more efficient.
</p>

TODO:  deprecate this function?

@return An iterator over the text being analyzed.
@stable ICU 2.0
```

<a id="sym-1826108"></a>

## RuleBasedBreakIterator::getUText

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbbi.h, строка 337 · prototype

```
UText * RuleBasedBreakIterator::getUText(UText * fillIn,UErrorCode & status) const
```

Комментарий исходника

```
Get a UText for the text being analyzed.
 The returned UText is a shallow clone of the UText used internally
 by the break iterator implementation.  It can safely be used to
 access the text without impacting any break iterator operations,
 but the underlying text itself must not be altered.

@param fillIn A UText to be filled in.  If NULL, a new UText will be
          allocated to hold the result.
@param status receives any error codes.
@return   The current UText for this break iterator.  If an input
          UText was provided, it will always be returned.
@stable ICU 3.4
```

<a id="sym-1826109"></a>

## RuleBasedBreakIterator::adoptText

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbbi.h, строка 346 · prototype

```
void RuleBasedBreakIterator::adoptText(CharacterIterator * newText)
```

Комментарий исходника

```
Set the iterator to analyze a new piece of text.  This function resets
the current iteration position to the beginning of the text.
@param newText An iterator over the text to analyze.  The BreakIterator
takes ownership of the character iterator.  The caller MUST NOT delete it!
 @stable ICU 2.0
```

<a id="sym-1826110"></a>

## RuleBasedBreakIterator::setText

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbbi.h, строка 359 · prototype

```
void RuleBasedBreakIterator::setText(const UnicodeString & newText)
```

Комментарий исходника

```
Set the iterator to analyze a new piece of text.  This function resets
the current iteration position to the beginning of the text.

The BreakIterator will retain a reference to the supplied string.
The caller must not modify or delete the text while the BreakIterator
retains the reference.

@param newText The text to analyze.
 @stable ICU 2.0
```

<a id="sym-1826111"></a>

## RuleBasedBreakIterator::setText

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbbi.h, строка 374 · prototype

```
void RuleBasedBreakIterator::setText(UText * text,UErrorCode & status)
```

Комментарий исходника

```
Reset the break iterator to operate over the text represented by
the UText.  The iterator position is reset to the start.

This function makes a shallow clone of the supplied UText.  This means
that the caller is free to immediately close or otherwise reuse the
Utext that was passed as a parameter, but that the underlying text itself
must not be altered while being referenced by the break iterator.

@param text    The UText used to change the text.
@param status  Receives any error codes.
@stable ICU 3.4
```

<a id="sym-1826112"></a>

## RuleBasedBreakIterator::first

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbbi.h, строка 381 · prototype

```
int32_t RuleBasedBreakIterator::first(void)
```

Комментарий исходника

```
Sets the current iteration position to the beginning of the text, position zero.
@return The offset of the beginning of the text, zero.
 @stable ICU 2.0
```

<a id="sym-1826113"></a>

## RuleBasedBreakIterator::last

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbbi.h, строка 388 · prototype

```
int32_t RuleBasedBreakIterator::last(void)
```

Комментарий исходника

```
Sets the current iteration position to the end of the text.
@return The text's past-the-end offset.
 @stable ICU 2.0
```

<a id="sym-1826114"></a>

## RuleBasedBreakIterator::next

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbbi.h, строка 400 · prototype

```
int32_t RuleBasedBreakIterator::next(int32_t n)
```

Комментарий исходника

```
Advances the iterator either forward or backward the specified number of steps.
Negative values move backward, and positive values move forward.  This is
equivalent to repeatedly calling next() or previous().
@param n The number of steps to move.  The sign indicates the direction
(negative is backwards, and positive is forwards).
@return The character offset of the boundary position n boundaries away from
the current one.
 @stable ICU 2.0
```

<a id="sym-1826115"></a>

## RuleBasedBreakIterator::next

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbbi.h, строка 407 · prototype

```
int32_t RuleBasedBreakIterator::next(void)
```

Комментарий исходника

```
Advances the iterator to the next boundary position.
@return The position of the first boundary after this one.
 @stable ICU 2.0
```

<a id="sym-1826116"></a>

## RuleBasedBreakIterator::previous

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbbi.h, строка 414 · prototype

```
int32_t RuleBasedBreakIterator::previous(void)
```

Комментарий исходника

```
Moves the iterator backwards, to the last boundary preceding this one.
@return The position of the last boundary position preceding this one.
 @stable ICU 2.0
```

<a id="sym-1826117"></a>

## RuleBasedBreakIterator::following

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbbi.h, строка 423 · prototype

```
int32_t RuleBasedBreakIterator::following(int32_t offset)
```

Комментарий исходника

```
Sets the iterator to refer to the first boundary position following
the specified position.
@param offset The position from which to begin searching for a break position.
@return The position of the first break after the current position.
 @stable ICU 2.0
```

<a id="sym-1826118"></a>

## RuleBasedBreakIterator::preceding

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbbi.h, строка 432 · prototype

```
int32_t RuleBasedBreakIterator::preceding(int32_t offset)
```

Комментарий исходника

```
Sets the iterator to refer to the last boundary position before the
specified position.
@param offset The position to begin searching for a break from.
@return The position of the last boundary before the starting position.
 @stable ICU 2.0
```

<a id="sym-1826119"></a>

## RuleBasedBreakIterator::isBoundary

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbbi.h, строка 442 · prototype

```
UBool RuleBasedBreakIterator::isBoundary(int32_t offset)
```

Комментарий исходника

```
Returns true if the specified position is a boundary position.  As a side
effect, leaves the iterator pointing to the first boundary position at
or after "offset".
@param offset the offset to check.
@return True if "offset" is a boundary position.
 @stable ICU 2.0
```

<a id="sym-1826120"></a>

## RuleBasedBreakIterator::current

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbbi.h, строка 452 · prototype

```
int32_t RuleBasedBreakIterator::current(void) const
```

Комментарий исходника

```
Returns the current iteration position. Note that UBRK_DONE is never
returned from this function; if iteration has run to the end of a
string, current() will return the length of the string while
next() will return UBRK_DONE).
@return The current iteration position.
@stable ICU 2.0
```

<a id="sym-1826121"></a>

## RuleBasedBreakIterator::getRuleStatus

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbbi.h, строка 486 · prototype

```
int32_t RuleBasedBreakIterator::getRuleStatus() const
```

Комментарий исходника

```
Return the status tag from the break rule that determined the boundary at
the current iteration position.  For break rules that do not specify a
status, a default value of 0 is returned.  If more than one break rule
would cause a boundary to be located at some position in the text,
the numerically largest of the applicable status values is returned.
<p>
Of the standard types of ICU break iterators, only word break and
line break provide status values.  The values are defined in
the header file ubrk.h.  For Word breaks, the status allows distinguishing between words
that contain alphabetic letters, "words" that appear to be numbers,
punctuation and spaces, words containing ideographic characters, and
more.  For Line Break, the status distinguishes between hard (mandatory) breaks
and soft (potential) break positions.
<p>
<code>getRuleStatus()</code> can be called after obtaining a boundary
position from <code>next()</code>, <code>previous()</code>, or
any other break iterator functions that returns a boundary position.
<p>
Note that <code>getRuleStatus()</code> returns the value corresponding to
<code>current()</code> index even after <code>next()</code> has returned DONE.
<p>
When creating custom break rules, one is free to define whatever
status values may be convenient for the application.
<p>
@return the status from the break rule that determined the boundary
at the current iteration position.

@see UWordBreak
@stable ICU 2.2
```

<a id="sym-1826122"></a>

## RuleBasedBreakIterator::getRuleStatusVec

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbbi.h, строка 511 · prototype

```
int32_t RuleBasedBreakIterator::getRuleStatusVec(int32_t * fillInVec,int32_t capacity,UErrorCode & status)
```

Комментарий исходника

```
Get the status (tag) values from the break rule(s) that determined the boundary
at the current iteration position.
<p>
The returned status value(s) are stored into an array provided by the caller.
The values are stored in sorted (ascending) order.
If the capacity of the output array is insufficient to hold the data,
 the output will be truncated to the available length, and a
 U_BUFFER_OVERFLOW_ERROR will be signaled.

@param fillInVec an array to be filled in with the status values.
@param capacity  the length of the supplied vector.  A length of zero causes
                 the function to return the number of status values, in the
                 normal way, without attempting to store any values.
@param status    receives error codes.
@return          The number of rule status values from the rules that determined
                 the boundary at the current iteration position.
                 In the event of a U_BUFFER_OVERFLOW_ERROR, the return value
                 is the total number of status values that were available,
                 not the reduced number that were actually returned.
@see getRuleStatus
@stable ICU 3.0
```

<a id="sym-1826123"></a>

## RuleBasedBreakIterator::getDynamicClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbbi.h, строка 524 · prototype

```
UClassID RuleBasedBreakIterator::getDynamicClassID(void) const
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

<a id="sym-1826124"></a>

## RuleBasedBreakIterator::getStaticClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbbi.h, строка 537 · prototype

```
UClassID U_EXPORT2 RuleBasedBreakIterator::getStaticClassID(void)
```

Комментарий исходника

```
Returns the class ID for this class.  This is useful only for
comparing to a return value from getDynamicClassID().  For example:

     Base* polymorphic_pointer = createPolymorphicObject();
     if (polymorphic_pointer->getDynamicClassID() ==
         Derived::getStaticClassID()) ...

@return          The class ID for all objects of this class.
@stable ICU 2.0
```

<a id="sym-1826125"></a>

## RuleBasedBreakIterator::createBufferClone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbbi.h, строка 565 · prototype

```
BreakIterator * RuleBasedBreakIterator::createBufferClone(void * stackBuffer,int32_t & BufferSize,UErrorCode & status)
```

Комментарий исходника

```
Deprecated functionality. Use clone() instead.

Create a clone (copy) of this break iterator in memory provided
 by the caller.  The idea is to increase performance by avoiding
 a storage allocation.  Use of this function is NOT RECOMMENDED.
 Performance gains are minimal, and correct buffer management is
 tricky.  Use clone() instead.

@param stackBuffer  The pointer to the memory into which the cloned object
                    should be placed.  If NULL,  allocate heap memory
                    for the cloned object.
@param BufferSize   The size of the buffer.  If zero, return the required
                    buffer size, but do not clone the object.  If the
                    size was too small (but not zero), allocate heap
                    storage for the cloned object.

@param status       Error status.  U_SAFECLONE_ALLOCATED_WARNING will be
                    returned if the provided buffer was too small, and
                    the clone was therefore put on the heap.

@return  Pointer to the clone object.  This may differ from the stackBuffer
         address if the byte alignment of the stack buffer was not suitable
         or if the stackBuffer was too small to hold the clone.
@deprecated ICU 52. Use clone() instead.
```

<a id="sym-1826126"></a>

## RuleBasedBreakIterator::getBinaryRules

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbbi.h, строка 587 · prototype

```
const uint8_t * RuleBasedBreakIterator::getBinaryRules(uint32_t & length)
```

Комментарий исходника

```
Return the binary form of compiled break rules,
which can then be used to create a new break iterator at some
time in the future.  Creating a break iterator from pre-compiled rules
is much faster than building one from the source form of the
break rules.

The binary data can only be used with the same version of ICU
 and on the same platform type (processor endian-ness)

@param length Returns the length of the binary data.  (Out parameter.)

@return   A pointer to the binary (compiled) rule data.  The storage
          belongs to the RulesBasedBreakIterator object, not the
          caller, and must not be modified or deleted.
@stable ICU 4.8
```

<a id="sym-1826127"></a>

## RuleBasedBreakIterator::refreshInputText

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbbi.h, строка 614 · prototype

```
RuleBasedBreakIterator & RuleBasedBreakIterator::refreshInputText(UText * input,UErrorCode & status)
```

Комментарий исходника

```
Set the subject text string upon which the break iterator is operating
 without changing any other aspect of the matching state.
 The new and previous text strings must have the same content.

 This function is intended for use in environments where ICU is operating on
 strings that may move around in memory.  It provides a mechanism for notifying
 ICU that the string has been relocated, and providing a new UText to access the
 string in its new position.

 Note that the break iterator implementation never copies the underlying text
 of a string being processed, but always operates directly on the original text
 provided by the user. Refreshing simply drops the references to the old text
 and replaces them with references to the new.

 Caution:  this function is normally used only by very specialized,
 system-level code.  One example use case is with garbage collection that moves
 the text in memory.

@param input      The new (moved) text string.
@param status     Receives errors detected by this function.
@return           *this

@stable ICU 49
```

<a id="sym-1826128"></a>

## RuleBasedBreakIterator::reset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbbi.h, строка 626 · prototype

```
void RuleBasedBreakIterator::reset(void)
```

Комментарий исходника

```
Dumps caches and performs other actions associated with a complete change
in text or iteration position.
@internal (private)
```

<a id="sym-1826129"></a>

## RuleBasedBreakIterator::init

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbbi.h, строка 632 · prototype

```
void RuleBasedBreakIterator::init(UErrorCode & status)
```

Комментарий исходника

```
Common initialization function, used by constructors and bufferClone.
@internal (private)
```

<a id="sym-1826130"></a>

## RuleBasedBreakIterator::handleSafePrevious

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbbi.h, строка 643 · prototype

```
int32_t RuleBasedBreakIterator::handleSafePrevious(int32_t fromPosition)
```

Комментарий исходника

```
Iterate backwards from an arbitrary position in the input text using the
synthesized Safe Reverse rules.
This locates a "Safe Position" from which the forward break rules
will operate correctly. A Safe Position is not necessarily a boundary itself.

@param fromPosition the position in the input text to begin the iteration.
@internal (private)
```

<a id="sym-1826131"></a>

## RuleBasedBreakIterator::handleNext

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbbi.h, строка 657 · prototype

```
int32_t RuleBasedBreakIterator::handleNext()
```

Комментарий исходника

```
Find a rule-based boundary by running the state machine.
Input
   fPosition, the position in the text to begin from.
Output
   fPosition:           the boundary following the starting position.
   fDictionaryCharCount the number of dictionary characters encountered.
                        If > 0, the segment will be further subdivided
   fRuleStatusIndex     Info from the state table indicating which rules caused the boundary.

@internal (private)
```

<a id="sym-1826132"></a>

## RuleBasedBreakIterator::getLanguageBreakEngine

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbbi.h, строка 666 · prototype

```
const LanguageBreakEngine * RuleBasedBreakIterator::getLanguageBreakEngine(UChar32 c)
```

Комментарий исходника

```
This function returns the appropriate LanguageBreakEngine for a
given character c.
@param c         A character in the dictionary set
@internal (private)
```

<a id="sym-1826133"></a>

## RuleBasedBreakIterator::dumpCache

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbbi.h, строка 674 · prototype

```
void RuleBasedBreakIterator::dumpCache()
```

Комментарий исходника

```
Debugging function only.
  @internal
```

<a id="sym-1826134"></a>

## RuleBasedBreakIterator::dumpTables

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbbi.h, строка 680 · prototype

```
void RuleBasedBreakIterator::dumpTables()
```

Комментарий исходника

```
Debugging function only.
@internal
```

<a id="sym-1826135"></a>

## RuleBasedBreakIterator::operator !=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbbi.h, строка 691 · function

```
UBool RuleBasedBreakIterator::operator !=(const BreakIterator & that) const
```

AST · строки 691–693

```
692 Возвращает !operator==(that)
```

<a id="sym-1826136"></a>

## RuleBasedNumberFormat::RuleBasedNumberFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 577 · prototype

```
RuleBasedNumberFormat::RuleBasedNumberFormat(const UnicodeString & rules,UParseError & perror,UErrorCode & status)
```

Комментарий исходника

```
Creates a RuleBasedNumberFormat that behaves according to the description
passed in.  The formatter uses the default locale.
@param rules A description of the formatter's desired behavior.
See the class documentation for a complete explanation of the description
syntax.
@param perror The parse error if an error was encountered.
@param status The status indicating whether the constructor succeeded.
@stable ICU 3.2
```

<a id="sym-1826137"></a>

## RuleBasedNumberFormat::RuleBasedNumberFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 602 · prototype

```
RuleBasedNumberFormat::RuleBasedNumberFormat(const UnicodeString & rules,const UnicodeString & localizations,UParseError & perror,UErrorCode & status)
```

Комментарий исходника

```
Creates a RuleBasedNumberFormat that behaves according to the description
passed in.  The formatter uses the default locale.
<p>
The localizations data provides information about the public
rule sets and their localized display names for different
locales. The first element in the list is an array of the names
of the public rule sets.  The first element in this array is
the initial default ruleset.  The remaining elements in the
list are arrays of localizations of the names of the public
rule sets.  Each of these is one longer than the initial array,
with the first String being the ULocale ID, and the remaining
Strings being the localizations of the rule set names, in the
same order as the initial array.  Arrays are NULL-terminated.
@param rules A description of the formatter's desired behavior.
See the class documentation for a complete explanation of the description
syntax.
@param localizations the localization information.
names in the description.  These will be copied by the constructor.
@param perror The parse error if an error was encountered.
@param status The status indicating whether the constructor succeeded.
@stable ICU 3.2
```

<a id="sym-1826138"></a>

## RuleBasedNumberFormat::RuleBasedNumberFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 620 · prototype

```
RuleBasedNumberFormat::RuleBasedNumberFormat(const UnicodeString & rules,const Locale & locale,UParseError & perror,UErrorCode & status)
```

Комментарий исходника

```
Creates a RuleBasedNumberFormat that behaves according to the rules
passed in.  The formatter uses the specified locale to determine the
characters to use when formatting numerals, and to define equivalences
for lenient parsing.
@param rules The formatter rules.
See the class documentation for a complete explanation of the rule
syntax.
@param locale A locale that governs which characters are used for
formatting values in numerals and which characters are equivalent in
lenient parsing.
@param perror The parse error if an error was encountered.
@param status The status indicating whether the constructor succeeded.
@stable ICU 2.0
```

<a id="sym-1826139"></a>

## RuleBasedNumberFormat::RuleBasedNumberFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 649 · prototype

```
RuleBasedNumberFormat::RuleBasedNumberFormat(const UnicodeString & rules,const UnicodeString & localizations,const Locale & locale,UParseError & perror,UErrorCode & status)
```

Комментарий исходника

```
Creates a RuleBasedNumberFormat that behaves according to the description
passed in.  The formatter uses the default locale.
<p>
The localizations data provides information about the public
rule sets and their localized display names for different
locales. The first element in the list is an array of the names
of the public rule sets.  The first element in this array is
the initial default ruleset.  The remaining elements in the
list are arrays of localizations of the names of the public
rule sets.  Each of these is one longer than the initial array,
with the first String being the ULocale ID, and the remaining
Strings being the localizations of the rule set names, in the
same order as the initial array.  Arrays are NULL-terminated.
@param rules A description of the formatter's desired behavior.
See the class documentation for a complete explanation of the description
syntax.
@param localizations a list of localizations for the rule set
names in the description.  These will be copied by the constructor.
@param locale A locale that governs which characters are used for
formatting values in numerals and which characters are equivalent in
lenient parsing.
@param perror The parse error if an error was encountered.
@param status The status indicating whether the constructor succeeded.
@stable ICU 3.2
```

<a id="sym-1826140"></a>

## RuleBasedNumberFormat::RuleBasedNumberFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 667 · prototype

```
RuleBasedNumberFormat::RuleBasedNumberFormat(URBNFRuleSetTag tag,const Locale & locale,UErrorCode & status)
```

Комментарий исходника

```
Creates a RuleBasedNumberFormat from a predefined ruleset.  The selector
code choosed among three possible predefined formats: spellout, ordinal,
and duration.
@param tag A selector code specifying which kind of formatter to create for that
locale.  There are four legal values: URBNF_SPELLOUT, which creates a formatter that
spells out a value in words in the desired language, URBNF_ORDINAL, which attaches
an ordinal suffix from the desired language to the end of a number (e.g. "123rd"),
URBNF_DURATION, which formats a duration in seconds as hours, minutes, and seconds always rounding down,
and URBNF_NUMBERING_SYSTEM, which is used to invoke rules for alternate numbering
systems such as the Hebrew numbering system, or for Roman Numerals, etc.
@param locale The locale for the formatter.
@param status The status indicating whether the constructor succeeded.
@stable ICU 2.0
```

<a id="sym-1826141"></a>

## RuleBasedNumberFormat::RuleBasedNumberFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 678 · prototype

```
RuleBasedNumberFormat::RuleBasedNumberFormat(const RuleBasedNumberFormat & rhs)
```

Комментарий исходника

```
Copy constructor
@param rhs    the object to be copied from.
@stable ICU 2.6
```

<a id="sym-1826142"></a>

## RuleBasedNumberFormat::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 685 · prototype

```
RuleBasedNumberFormat & RuleBasedNumberFormat::operator =(const RuleBasedNumberFormat & rhs)
```

Комментарий исходника

```
Assignment operator
@param rhs    the object to be copied from.
@stable ICU 2.6
```

<a id="sym-1826143"></a>

## RuleBasedNumberFormat::~RuleBasedNumberFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 691 · prototype

```
RuleBasedNumberFormat::~RuleBasedNumberFormat()
```

Комментарий исходника

```
Release memory allocated for a RuleBasedNumberFormat when you are finished with it.
@stable ICU 2.6
```

<a id="sym-1826144"></a>

## RuleBasedNumberFormat::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 699 · prototype

```
Format * RuleBasedNumberFormat::clone(void) const
```

Комментарий исходника

```
Clone this object polymorphically.  The caller is responsible
for deleting the result when done.
@return  A copy of the object.
@stable ICU 2.6
```

<a id="sym-1826145"></a>

## RuleBasedNumberFormat::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 708 · prototype

```
UBool RuleBasedNumberFormat::operator ==(const Format & other) const
```

Комментарий исходника

```
Return true if the given Format objects are semantically equal.
Objects of different subclasses are considered unequal.
@param other    the object to be compared with.
@return        true if the given Format objects are semantically equal.
@stable ICU 2.6
```

<a id="sym-1826146"></a>

## RuleBasedNumberFormat::getRules

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 719 · prototype

```
UnicodeString RuleBasedNumberFormat::getRules() const
```

Комментарий исходника

```
return the rules that were provided to the RuleBasedNumberFormat.
@return the result String that was passed in
@stable ICU 2.0
```

<a id="sym-1826147"></a>

## RuleBasedNumberFormat::getNumberOfRuleSetNames

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 726 · prototype

```
int32_t RuleBasedNumberFormat::getNumberOfRuleSetNames() const
```

Комментарий исходника

```
Return the number of public rule set names.
@return the number of public rule set names.
@stable ICU 2.0
```

<a id="sym-1826148"></a>

## RuleBasedNumberFormat::getRuleSetName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 735 · prototype

```
UnicodeString RuleBasedNumberFormat::getRuleSetName(int32_t index) const
```

Комментарий исходника

```
Return the name of the index'th public ruleSet.  If index is not valid,
the function returns null.
@param index the index of the ruleset
@return the name of the index'th public ruleSet.
@stable ICU 2.0
```

<a id="sym-1826149"></a>

## RuleBasedNumberFormat::getNumberOfRuleSetDisplayNameLocales

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 742 · prototype

```
int32_t RuleBasedNumberFormat::getNumberOfRuleSetDisplayNameLocales(void) const
```

Комментарий исходника

```
Return the number of locales for which we have localized rule set display names.
@return the number of locales for which we have localized rule set display names.
@stable ICU 3.2
```

<a id="sym-1826150"></a>

## RuleBasedNumberFormat::getRuleSetDisplayNameLocale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 752 · prototype

```
Locale RuleBasedNumberFormat::getRuleSetDisplayNameLocale(int32_t index,UErrorCode & status) const
```

Комментарий исходника

```
Return the index'th display name locale.
@param index the index of the locale
@param status set to a failure code when this function fails
@return the locale
@see #getNumberOfRuleSetDisplayNameLocales
@stable ICU 3.2
```

<a id="sym-1826151"></a>

## RuleBasedNumberFormat::getRuleSetDisplayName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 767 · prototype

```
UnicodeString RuleBasedNumberFormat::getRuleSetDisplayName(int32_t index,const Locale & locale=Locale::getDefault ())
```

Комментарий исходника

```
Return the rule set display names for the provided locale.  These are in the same order
as those returned by getRuleSetName.  The locale is matched against the locales for
which there is display name data, using normal fallback rules.  If no locale matches,
the default display names are returned.  (These are the internal rule set names minus
the leading '%'.)
@param index the index of the rule set
@param locale the locale (returned by getRuleSetDisplayNameLocales) for which the localized
display name is desired
@return the display name for the given index, which might be bogus if there is an error
@see #getRuleSetName
@stable ICU 3.2
```

<a id="sym-1826152"></a>

## RuleBasedNumberFormat::getRuleSetDisplayName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 778 · prototype

```
UnicodeString RuleBasedNumberFormat::getRuleSetDisplayName(const UnicodeString & ruleSetName,const Locale & locale=Locale::getDefault ())
```

Комментарий исходника

```
Return the rule set display name for the provided rule set and locale.
The locale is matched against the locales for which there is display name data, using
normal fallback rules.  If no locale matches, the default display name is returned.
@return the display name for the rule set
@stable ICU 3.2
@see #getRuleSetDisplayName
```

<a id="sym-1826153"></a>

## RuleBasedNumberFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 792 · prototype

```
UnicodeString & RuleBasedNumberFormat::format(int32_t number,UnicodeString & toAppendTo,FieldPosition & pos) const
```

Комментарий исходника

```
Formats the specified 32-bit number using the default ruleset.
@param number The number to format.
@param toAppendTo the string that will hold the (appended) result
@param pos the fieldposition
@return A textual representation of the number.
@stable ICU 2.0
```

<a id="sym-1826154"></a>

## RuleBasedNumberFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 804 · prototype

```
UnicodeString & RuleBasedNumberFormat::format(int64_t number,UnicodeString & toAppendTo,FieldPosition & pos) const
```

Комментарий исходника

```
Formats the specified 64-bit number using the default ruleset.
@param number The number to format.
@param toAppendTo the string that will hold the (appended) result
@param pos the fieldposition
@return A textual representation of the number.
@stable ICU 2.1
```

<a id="sym-1826155"></a>

## RuleBasedNumberFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 815 · prototype

```
UnicodeString & RuleBasedNumberFormat::format(double number,UnicodeString & toAppendTo,FieldPosition & pos) const
```

Комментарий исходника

```
Formats the specified number using the default ruleset.
@param number The number to format.
@param toAppendTo the string that will hold the (appended) result
@param pos the fieldposition
@return A textual representation of the number.
@stable ICU 2.0
```

<a id="sym-1826156"></a>

## RuleBasedNumberFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 830 · prototype

```
UnicodeString & RuleBasedNumberFormat::format(int32_t number,const UnicodeString & ruleSetName,UnicodeString & toAppendTo,FieldPosition & pos,UErrorCode & status) const
```

Комментарий исходника

```
Formats the specified number using the named ruleset.
@param number The number to format.
@param ruleSetName The name of the rule set to format the number with.
This must be the name of a valid public rule set for this formatter.
@param toAppendTo the string that will hold the (appended) result
@param pos the fieldposition
@param status the status
@return A textual representation of the number.
@stable ICU 2.0
```

<a id="sym-1826157"></a>

## RuleBasedNumberFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 846 · prototype

```
UnicodeString & RuleBasedNumberFormat::format(int64_t number,const UnicodeString & ruleSetName,UnicodeString & toAppendTo,FieldPosition & pos,UErrorCode & status) const
```

Комментарий исходника

```
Formats the specified 64-bit number using the named ruleset.
@param number The number to format.
@param ruleSetName The name of the rule set to format the number with.
This must be the name of a valid public rule set for this formatter.
@param toAppendTo the string that will hold the (appended) result
@param pos the fieldposition
@param status the status
@return A textual representation of the number.
@stable ICU 2.1
```

<a id="sym-1826158"></a>

## RuleBasedNumberFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 862 · prototype

```
UnicodeString & RuleBasedNumberFormat::format(double number,const UnicodeString & ruleSetName,UnicodeString & toAppendTo,FieldPosition & pos,UErrorCode & status) const
```

Комментарий исходника

```
Formats the specified number using the named ruleset.
@param number The number to format.
@param ruleSetName The name of the rule set to format the number with.
This must be the name of a valid public rule set for this formatter.
@param toAppendTo the string that will hold the (appended) result
@param pos the fieldposition
@param status the status
@return A textual representation of the number.
@stable ICU 2.0
```

<a id="sym-1826159"></a>

## RuleBasedNumberFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 886 · prototype

```
UnicodeString & RuleBasedNumberFormat::format(const number::impl::DecimalQuantity & number,UnicodeString & appendTo,FieldPositionIterator * posIter,UErrorCode & status) const
```

Комментарий исходника

```
Format a decimal number.
The number is a DigitList wrapper onto a floating point decimal number.
The default implementation in NumberFormat converts the decimal number
to a double and formats that.  Subclasses of NumberFormat that want
to specifically handle big decimal numbers must override this method.
class DecimalFormat does so.

@param number    The number, a DigitList format Decimal Floating Point.
@param appendTo  Output parameter to receive result.
                 Result is appended to existing contents.
@param posIter   On return, can be used to iterate over positions
                 of fields generated by this format call.
@param status    Output param filled with success/failure status.
@return          Reference to 'appendTo' parameter.
@internal
```

<a id="sym-1826160"></a>

## RuleBasedNumberFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 908 · prototype

```
UnicodeString & RuleBasedNumberFormat::format(const number::impl::DecimalQuantity & number,UnicodeString & appendTo,FieldPosition & pos,UErrorCode & status) const
```

Комментарий исходника

```
Format a decimal number.
The number is a DigitList wrapper onto a floating point decimal number.
The default implementation in NumberFormat converts the decimal number
to a double and formats that.  Subclasses of NumberFormat that want
to specifically handle big decimal numbers must override this method.
class DecimalFormat does so.

@param number    The number, a DigitList format Decimal Floating Point.
@param appendTo  Output parameter to receive result.
                 Result is appended to existing contents.
@param pos       On input: an alignment field, if desired.
                 On output: the offsets of the alignment field.
@param status    Output param filled with success/failure status.
@return          Reference to 'appendTo' parameter.
@internal
```

<a id="sym-1826161"></a>

## RuleBasedNumberFormat::parse

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 930 · prototype

```
void RuleBasedNumberFormat::parse(const UnicodeString & text,Formattable & result,ParsePosition & parsePosition) const
```

Комментарий исходника

```
Parses the specfied string, beginning at the specified position, according
to this formatter's rules.  This will match the string against all of the
formatter's public rule sets and return the value corresponding to the longest
parseable substring.  This function's behavior is affected by the lenient
parse mode.
@param text The string to parse
@param result the result of the parse, either a double or a long.
@param parsePosition On entry, contains the position of the first character
in "text" to examine.  On exit, has been updated to contain the position
of the first character in "text" that wasn't consumed by the parse.
@see #setLenient
@stable ICU 2.0
```

<a id="sym-1826162"></a>

## RuleBasedNumberFormat::setLenient

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 969 · prototype

```
void RuleBasedNumberFormat::setLenient(UBool enabled)
```

Комментарий исходника

```
Turns lenient parse mode on and off.

When in lenient parse mode, the formatter uses a Collator for parsing the text.
Only primary differences are treated as significant.  This means that case
differences, accent differences, alternate spellings of the same letter
(e.g., ae and a-umlaut in German), ignorable characters, etc. are ignored in
matching the text.  In many cases, numerals will be accepted in place of words
or phrases as well.

For example, all of the following will correctly parse as 255 in English in
lenient-parse mode:
<br>"two hundred fifty-five"
<br>"two hundred fifty five"
<br>"TWO HUNDRED FIFTY-FIVE"
<br>"twohundredfiftyfive"
<br>"2 hundred fifty-5"

The Collator used is determined by the locale that was
passed to this object on construction.  The description passed to this object
on construction may supply additional collation rules that are appended to the
end of the default collator for the locale, enabling additional equivalences
(such as adding more ignorable characters or permitting spelled-out version of
symbols; see the demo program for examples).

It's important to emphasize that even strict parsing is relatively lenient: it
will accept some text that it won't produce as output.  In English, for example,
it will correctly parse "two hundred zero" and "fifteen hundred".

@param enabled If true, turns lenient-parse mode on; if false, turns it off.
@see RuleBasedCollator
@stable ICU 2.0
```

<a id="sym-1826163"></a>

## RuleBasedNumberFormat::isLenient

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 978 · prototype

```
UBool RuleBasedNumberFormat::isLenient(void) const
```

[Разбор связанной реализации](symbols-1827.md#sym-1826193)

Комментарий исходника

```
Returns true if lenient-parse mode is turned on.  Lenient parsing is off
by default.
@return true if lenient-parse mode is turned on.
@see #setLenient
@stable ICU 2.0
```

<a id="sym-1826164"></a>

## RuleBasedNumberFormat::setDefaultRuleSet

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 990 · prototype

```
void RuleBasedNumberFormat::setDefaultRuleSet(const UnicodeString & ruleSetName,UErrorCode & status)
```

Комментарий исходника

```
Override the default rule set to use.  If ruleSetName is null, reset
to the initial default rule set.  If the rule set is not a public rule set name,
U_ILLEGAL_ARGUMENT_ERROR is returned in status.
@param ruleSetName the name of the rule set, or null to reset the initial default.
@param status set to failure code when a problem occurs.
@stable ICU 2.6
```

<a id="sym-1826165"></a>

## RuleBasedNumberFormat::getDefaultRuleSetName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 998 · prototype

```
UnicodeString RuleBasedNumberFormat::getDefaultRuleSetName() const
```

Комментарий исходника

```
Return the name of the current default rule set.  If the current rule set is
not public, returns a bogus (and empty) UnicodeString.
@return the name of the current default rule set
@stable ICU 3.0
```

<a id="sym-1826166"></a>

## RuleBasedNumberFormat::setContext

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 1010 · prototype

```
void RuleBasedNumberFormat::setContext(UDisplayContext value,UErrorCode & status)
```

Комментарий исходника

```
Set a particular UDisplayContext value in the formatter, such as
UDISPCTX_CAPITALIZATION_FOR_STANDALONE. Note: For getContext, see
NumberFormat.
@param value The UDisplayContext value to set.
@param status Input/output status. If at entry this indicates a failure
              status, the function will do nothing; otherwise this will be
              updated with any new status from the function. 
@stable ICU 53
```

<a id="sym-1826167"></a>

## RuleBasedNumberFormat::getRoundingMode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 1017 · prototype

```
ERoundingMode RuleBasedNumberFormat::getRoundingMode(void) const
```

Комментарий исходника

```
Get the rounding mode.
@return A rounding mode
@stable ICU 60
```

<a id="sym-1826168"></a>

## RuleBasedNumberFormat::setRoundingMode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 1024 · prototype

```
void RuleBasedNumberFormat::setRoundingMode(ERoundingMode roundingMode)
```

Комментарий исходника

```
Set the rounding mode.
@param roundingMode A rounding mode
@stable ICU 60
```

<a id="sym-1826169"></a>

## RuleBasedNumberFormat::getStaticClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 1032 · prototype

```
UClassID U_EXPORT2 RuleBasedNumberFormat::getStaticClassID(void)
```

Комментарий исходника

```
ICU "poor man's RTTI", returns a UClassID for this class.

@stable ICU 2.8
```

<a id="sym-1826170"></a>

## RuleBasedNumberFormat::getDynamicClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 1039 · prototype

```
UClassID RuleBasedNumberFormat::getDynamicClassID(void) const
```

Комментарий исходника

```
ICU "poor man's RTTI", returns a UClassID for the actual class.

@stable ICU 2.8
```

<a id="sym-1826171"></a>

## RuleBasedNumberFormat::adoptDecimalFormatSymbols

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 1049 · prototype

```
void RuleBasedNumberFormat::adoptDecimalFormatSymbols(DecimalFormatSymbols * symbolsToAdopt)
```

Комментарий исходника

```
Sets the decimal format symbols, which is generally not changed
by the programmer or user. The formatter takes ownership of
symbolsToAdopt; the client must not delete it.

@param symbolsToAdopt DecimalFormatSymbols to be adopted.
@stable ICU 49
```

<a id="sym-1826172"></a>

## RuleBasedNumberFormat::setDecimalFormatSymbols

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 1060 · prototype

```
void RuleBasedNumberFormat::setDecimalFormatSymbols(const DecimalFormatSymbols & symbols)
```

Комментарий исходника

```
Sets the decimal format symbols, which is generally not changed
by the programmer or user. A clone of the symbols is created and
the symbols is _not_ adopted; the client is still responsible for
deleting it.

@param symbols DecimalFormatSymbols.
@stable ICU 49
```

<a id="sym-1826173"></a>

## RuleBasedNumberFormat::RuleBasedNumberFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 1063 · prototype

```
RuleBasedNumberFormat::RuleBasedNumberFormat()
```

Вхождение вызова · строки 1063–1063

```
1063 В теле другой функции вызывается RuleBasedNumberFormat(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1826174"></a>

## RuleBasedNumberFormat::RuleBasedNumberFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 1067 · prototype

```
RuleBasedNumberFormat::RuleBasedNumberFormat(const UnicodeString & description,LocalizationInfo * localizations,const Locale & locale,UParseError & perror,UErrorCode & status)
```

Комментарий исходника

```
this will ref the localizations if they are not NULL
caller must deref to get adoption
```

<a id="sym-1826175"></a>

## RuleBasedNumberFormat::init

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 1070 · prototype

```
void RuleBasedNumberFormat::init(const UnicodeString & rules,LocalizationInfo * localizations,UParseError & perror,UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826176"></a>

## RuleBasedNumberFormat::initCapitalizationContextInfo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 1071 · prototype

```
void RuleBasedNumberFormat::initCapitalizationContextInfo(const Locale & thelocale)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826177"></a>

## RuleBasedNumberFormat::dispose

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 1072 · prototype

```
void RuleBasedNumberFormat::dispose()
```

Реализация для этой записи пока не установлена.

<a id="sym-1826178"></a>

## RuleBasedNumberFormat::stripWhitespace

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 1073 · prototype

```
void RuleBasedNumberFormat::stripWhitespace(UnicodeString & src)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826179"></a>

## RuleBasedNumberFormat::initDefaultRuleSet

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 1074 · prototype

```
void RuleBasedNumberFormat::initDefaultRuleSet()
```

Реализация для этой записи пока не установлена.

<a id="sym-1826180"></a>

## RuleBasedNumberFormat::findRuleSet

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 1075 · prototype

```
NFRuleSet * RuleBasedNumberFormat::findRuleSet(const UnicodeString & name,UErrorCode & status) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826181"></a>

## RuleBasedNumberFormat::getDefaultRuleSet

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 1083 · prototype

```
NFRuleSet * RuleBasedNumberFormat::getDefaultRuleSet() const
```

[Разбор связанной реализации](symbols-1827.md#sym-1826194)

<a id="sym-1826182"></a>

## RuleBasedNumberFormat::getCollator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 1084 · prototype

```
const RuleBasedCollator * RuleBasedNumberFormat::getCollator() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826183"></a>

## RuleBasedNumberFormat::initializeDecimalFormatSymbols

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 1085 · prototype

```
DecimalFormatSymbols * RuleBasedNumberFormat::initializeDecimalFormatSymbols(UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826184"></a>

## RuleBasedNumberFormat::getDecimalFormatSymbols

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 1086 · prototype

```
const DecimalFormatSymbols * RuleBasedNumberFormat::getDecimalFormatSymbols() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826185"></a>

## RuleBasedNumberFormat::initializeDefaultInfinityRule

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 1087 · prototype

```
NFRule * RuleBasedNumberFormat::initializeDefaultInfinityRule(UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826186"></a>

## RuleBasedNumberFormat::getDefaultInfinityRule

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 1088 · prototype

```
const NFRule * RuleBasedNumberFormat::getDefaultInfinityRule() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826187"></a>

## RuleBasedNumberFormat::initializeDefaultNaNRule

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 1089 · prototype

```
NFRule * RuleBasedNumberFormat::initializeDefaultNaNRule(UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826188"></a>

## RuleBasedNumberFormat::getDefaultNaNRule

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 1090 · prototype

```
const NFRule * RuleBasedNumberFormat::getDefaultNaNRule() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826189"></a>

## RuleBasedNumberFormat::createPluralFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 1091 · prototype

```
PluralFormat * RuleBasedNumberFormat::createPluralFormat(UPluralType pluralType,const UnicodeString & pattern,UErrorCode & status) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826190"></a>

## RuleBasedNumberFormat::adjustForCapitalizationContext

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 1092 · prototype

```
UnicodeString & RuleBasedNumberFormat::adjustForCapitalizationContext(int32_t startPos,UnicodeString & currentResult,UErrorCode & status) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826191"></a>

## RuleBasedNumberFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 1093 · prototype

```
UnicodeString & RuleBasedNumberFormat::format(int64_t number,NFRuleSet * ruleSet,UnicodeString & toAppendTo,UErrorCode & status) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826192"></a>

## RuleBasedNumberFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 1094 · prototype

```
void RuleBasedNumberFormat::format(double number,NFRuleSet & rs,UnicodeString & toAppendTo,UErrorCode & status) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826193"></a>

## RuleBasedNumberFormat::isLenient

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 1122 · function

```
UBool RuleBasedNumberFormat::isLenient(void) const
```

AST · строки 1122–1124

```
1123 Возвращает lenient
```

<a id="sym-1826194"></a>

## RuleBasedNumberFormat::getDefaultRuleSet

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbnf.h, строка 1129 · function

```
NFRuleSet * RuleBasedNumberFormat::getDefaultRuleSet() const
```

AST · строки 1129–1131

```
1130 Возвращает defaultRuleSet
```

<a id="sym-1826195"></a>

## RuleBasedTimeZone::RuleBasedTimeZone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbtz.h, строка 47 · prototype

```
RuleBasedTimeZone::RuleBasedTimeZone(const UnicodeString & id,InitialTimeZoneRule * initialRule)
```

Комментарий исходника

```
Constructs a <code>RuleBasedTimeZone</code> object with the ID and the
<code>InitialTimeZoneRule</code>.  The input <code>InitialTimeZoneRule</code>
is adopted by this <code>RuleBasedTimeZone</code>, thus the caller must not
delete it.
@param id                The time zone ID.
@param initialRule       The initial time zone rule.
@stable ICU 3.8
```

<a id="sym-1826196"></a>

## RuleBasedTimeZone::RuleBasedTimeZone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbtz.h, строка 54 · prototype

```
RuleBasedTimeZone::RuleBasedTimeZone(const RuleBasedTimeZone & source)
```

Комментарий исходника

```
Copy constructor.
@param source    The RuleBasedTimeZone object to be copied.
@stable ICU 3.8
```

<a id="sym-1826197"></a>

## RuleBasedTimeZone::~RuleBasedTimeZone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbtz.h, строка 60 · prototype

```
RuleBasedTimeZone::~RuleBasedTimeZone()
```

Комментарий исходника

```
Destructor.
@stable ICU 3.8
```

<a id="sym-1826198"></a>

## RuleBasedTimeZone::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbtz.h, строка 67 · prototype

```
RuleBasedTimeZone & RuleBasedTimeZone::operator =(const RuleBasedTimeZone & right)
```

Комментарий исходника

```
Assignment operator.
@param right The object to be copied.
@stable ICU 3.8
```

<a id="sym-1826199"></a>

## RuleBasedTimeZone::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbtz.h, строка 77 · prototype

```
UBool RuleBasedTimeZone::operator ==(const TimeZone & that) const
```

Комментарий исходника

```
Return true if the given <code>TimeZone</code> objects are
semantically equal. Objects of different subclasses are considered unequal.
@param that  The object to be compared with.
@return  true if the given <code>TimeZone</code> objects are
semantically equal.
@stable ICU 3.8
```

<a id="sym-1826200"></a>

## RuleBasedTimeZone::operator !=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbtz.h, строка 87 · prototype

```
UBool RuleBasedTimeZone::operator !=(const TimeZone & that) const
```

Комментарий исходника

```
Return true if the given <code>TimeZone</code> objects are
semantically unequal. Objects of different subclasses are considered unequal.
@param that  The object to be compared with.
@return  true if the given <code>TimeZone</code> objects are
semantically unequal.
@stable ICU 3.8
```

<a id="sym-1826201"></a>

## RuleBasedTimeZone::addTransitionRule

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbtz.h, строка 104 · prototype

```
void RuleBasedTimeZone::addTransitionRule(TimeZoneRule * rule,UErrorCode & status)
```

Комментарий исходника

```
Adds the <code>TimeZoneRule</code> which represents time transitions.
The <code>TimeZoneRule</code> must have start times, that is, the result
of isTransitionRule() must be true. Otherwise, U_ILLEGAL_ARGUMENT_ERROR
is set to the error code.
The input <code>TimeZoneRule</code> is adopted by this
<code>RuleBasedTimeZone</code> on successful completion of this method,
thus, the caller must not delete it when no error is returned.
After all rules are added, the caller must call complete() method to
make this <code>RuleBasedTimeZone</code> ready to handle common time
zone functions.
@param rule The <code>TimeZoneRule</code>.
@param status Output param to filled in with a success or an error.
@stable ICU 3.8
```

<a id="sym-1826202"></a>

## RuleBasedTimeZone::complete

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbtz.h, строка 115 · prototype

```
void RuleBasedTimeZone::complete(UErrorCode & status)
```

Комментарий исходника

```
Makes the <code>TimeZoneRule</code> ready to handle actual timezone
calcuation APIs.  This method collects time zone rules specified
by the caller via the constructor and addTransitionRule() and
builds internal structure for making the object ready to support
time zone APIs such as getOffset(), getNextTransition() and others.
@param status Output param to filled in with a success or an error.
@stable ICU 3.8
```

<a id="sym-1826203"></a>

## RuleBasedTimeZone::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbtz.h, строка 124 · prototype

```
TimeZone * RuleBasedTimeZone::clone(void) const
```

Комментарий исходника

```
Clones TimeZone objects polymorphically. Clients are responsible for deleting
the TimeZone object cloned.

@return   A new copy of this TimeZone object.
@stable ICU 3.8
```

<a id="sym-1826204"></a>

## RuleBasedTimeZone::getOffset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbtz.h, строка 150 · prototype

```
int32_t RuleBasedTimeZone::getOffset(uint8_t era,int32_t year,int32_t month,int32_t day,uint8_t dayOfWeek,int32_t millis,UErrorCode & status) const
```

Комментарий исходника

```
Returns the TimeZone's adjusted GMT offset (i.e., the number of milliseconds to add
to GMT to get local time in this time zone, taking daylight savings time into
account) as of a particular reference date.  The reference date is used to determine
whether daylight savings time is in effect and needs to be figured into the offset
that is returned (in other words, what is the adjusted GMT offset in this time zone
at this particular date and time?).  For the time zones produced by createTimeZone(),
the reference data is specified according to the Gregorian calendar, and the date
and time fields are local standard time.

<p>Note: Don't call this method. Instead, call the getOffset(UDate...) overload,
which returns both the raw and the DST offset for a given time. This method
is retained only for backward compatibility.

@param era        The reference date's era
@param year       The reference date's year
@param month      The reference date's month (0-based; 0 is January)
@param day        The reference date's day-in-month (1-based)
@param dayOfWeek  The reference date's day-of-week (1-based; 1 is Sunday)
@param millis     The reference date's milliseconds in day, local standard time
@param status     Output param to filled in with a success or an error.
@return           The offset in milliseconds to add to GMT to get local time.
@stable ICU 3.8
```

<a id="sym-1826205"></a>

## RuleBasedTimeZone::getOffset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbtz.h, строка 172 · prototype

```
int32_t RuleBasedTimeZone::getOffset(uint8_t era,int32_t year,int32_t month,int32_t day,uint8_t dayOfWeek,int32_t millis,int32_t monthLength,UErrorCode & status) const
```

Комментарий исходника

```
Gets the time zone offset, for current date, modified in case of
daylight savings. This is the offset to add *to* UTC to get local time.

<p>Note: Don't call this method. Instead, call the getOffset(UDate...) overload,
which returns both the raw and the DST offset for a given time. This method
is retained only for backward compatibility.

@param era        The reference date's era
@param year       The reference date's year
@param month      The reference date's month (0-based; 0 is January)
@param day        The reference date's day-in-month (1-based)
@param dayOfWeek  The reference date's day-of-week (1-based; 1 is Sunday)
@param millis     The reference date's milliseconds in day, local standard time
@param monthLength The length of the given month in days.
@param status     Output param to filled in with a success or an error.
@return           The offset in milliseconds to add to GMT to get local time.
@stable ICU 3.8
```

<a id="sym-1826206"></a>

## RuleBasedTimeZone::getOffset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbtz.h, строка 198 · prototype

```
void RuleBasedTimeZone::getOffset(UDate date,UBool local,int32_t & rawOffset,int32_t & dstOffset,UErrorCode & ec) const
```

Комментарий исходника

```
Returns the time zone raw and GMT offset for the given moment
in time.  Upon return, local-millis = GMT-millis + rawOffset +
dstOffset.  All computations are performed in the proleptic
Gregorian calendar.  The default implementation in the TimeZone
class delegates to the 8-argument getOffset().

@param date moment in time for which to return offsets, in
units of milliseconds from January 1, 1970 0:00 GMT, either GMT
time or local wall time, depending on `local'.
@param local if true, `date' is local wall time; otherwise it
is in GMT time.
@param rawOffset output parameter to receive the raw offset, that
is, the offset not including DST adjustments
@param dstOffset output parameter to receive the DST offset,
that is, the offset to be added to `rawOffset' to obtain the
total offset between local and GMT time. If DST is not in
effect, this value is zero; otherwise it is a positive value,
typically one hour.
@param ec input-output error code
@stable ICU 3.8
```

<a id="sym-1826207"></a>

## RuleBasedTimeZone::setRawOffset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbtz.h, строка 208 · prototype

```
void RuleBasedTimeZone::setRawOffset(int32_t offsetMillis)
```

Комментарий исходника

```
Sets the TimeZone's raw GMT offset (i.e., the number of milliseconds to add
to GMT to get local time, before taking daylight savings time into account).

@param offsetMillis  The new raw GMT offset for this time zone.
@stable ICU 3.8
```

<a id="sym-1826208"></a>

## RuleBasedTimeZone::getRawOffset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbtz.h, строка 217 · prototype

```
int32_t RuleBasedTimeZone::getRawOffset(void) const
```

Комментарий исходника

```
Returns the TimeZone's raw GMT offset (i.e., the number of milliseconds to add
to GMT to get local time, before taking daylight savings time into account).

@return   The TimeZone's raw GMT offset.
@stable ICU 3.8
```

<a id="sym-1826209"></a>

## RuleBasedTimeZone::useDaylightTime

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbtz.h, строка 225 · prototype

```
UBool RuleBasedTimeZone::useDaylightTime(void) const
```

Комментарий исходника

```
Queries if this time zone uses daylight savings time.
@return true if this time zone uses daylight savings time,
false, otherwise.
@stable ICU 3.8
```

<a id="sym-1826210"></a>

## RuleBasedTimeZone::inDaylightTime

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbtz.h, строка 240 · prototype

```
UBool RuleBasedTimeZone::inDaylightTime(UDate date,UErrorCode & status) const
```

Комментарий исходника

```
Queries if the given date is in daylight savings time in
this time zone.
This method is wasteful since it creates a new GregorianCalendar and
deletes it each time it is called. This is a deprecated method
and provided only for Java compatibility.

@param date the given UDate.
@param status Output param filled in with success/error code.
@return true if the given date is in daylight savings time,
false, otherwise.
@deprecated ICU 2.4. Use Calendar::inDaylightTime() instead.
```

<a id="sym-1826211"></a>

## RuleBasedTimeZone::hasSameRules

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbtz.h, строка 250 · prototype

```
UBool RuleBasedTimeZone::hasSameRules(const TimeZone & other) const
```

Комментарий исходника

```
Returns true if this zone has the same rule and offset as another zone.
That is, if this zone differs only in ID, if at all.
@param other the <code>TimeZone</code> object to be compared with
@return true if the given zone is the same as this one,
with the possible exception of the ID
@stable ICU 3.8
```

<a id="sym-1826212"></a>

## RuleBasedTimeZone::getNextTransition

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbtz.h, строка 260 · prototype

```
UBool RuleBasedTimeZone::getNextTransition(UDate base,UBool inclusive,TimeZoneTransition & result) const
```

Комментарий исходника

```
Gets the first time zone transition after the base time.
@param base      The base time.
@param inclusive Whether the base time is inclusive or not.
@param result    Receives the first transition after the base time.
@return  TRUE if the transition is found.
@stable ICU 3.8
```

<a id="sym-1826213"></a>

## RuleBasedTimeZone::getPreviousTransition

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbtz.h, строка 270 · prototype

```
UBool RuleBasedTimeZone::getPreviousTransition(UDate base,UBool inclusive,TimeZoneTransition & result) const
```

Комментарий исходника

```
Gets the most recent time zone transition before the base time.
@param base      The base time.
@param inclusive Whether the base time is inclusive or not.
@param result    Receives the most recent transition before the base time.
@return  TRUE if the transition is found.
@stable ICU 3.8
```

<a id="sym-1826214"></a>

## RuleBasedTimeZone::countTransitionRules

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbtz.h, строка 280 · prototype

```
int32_t RuleBasedTimeZone::countTransitionRules(UErrorCode & status) const
```

Комментарий исходника

```
Returns the number of <code>TimeZoneRule</code>s which represents time transitions,
for this time zone, that is, all <code>TimeZoneRule</code>s for this time zone except
<code>InitialTimeZoneRule</code>.  The return value range is 0 or any positive value.
@param status    Receives error status code.
@return The number of <code>TimeZoneRule</code>s representing time transitions.
@stable ICU 3.8
```

<a id="sym-1826215"></a>

## RuleBasedTimeZone::getTimeZoneRules

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbtz.h, строка 298 · prototype

```
void RuleBasedTimeZone::getTimeZoneRules(const InitialTimeZoneRule * & initial,const TimeZoneRule * trsrules[],int32_t & trscount,UErrorCode & status) const
```

Комментарий исходника

```
Gets the <code>InitialTimeZoneRule</code> and the set of <code>TimeZoneRule</code>
which represent time transitions for this time zone.  On successful return,
the argument initial points to non-NULL <code>InitialTimeZoneRule</code> and
the array trsrules is filled with 0 or multiple <code>TimeZoneRule</code>
instances up to the size specified by trscount.  The results are referencing the
rule instance held by this time zone instance.  Therefore, after this time zone
is destructed, they are no longer available.
@param initial       Receives the initial timezone rule
@param trsrules      Receives the timezone transition rules
@param trscount      On input, specify the size of the array 'transitions' receiving
                     the timezone transition rules.  On output, actual number of
                     rules filled in the array will be set.
@param status        Receives error status code.
@stable ICU 3.8
```

<a id="sym-1826216"></a>

## RuleBasedTimeZone::getOffsetFromLocal

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbtz.h, строка 305 · prototype

```
void RuleBasedTimeZone::getOffsetFromLocal(UDate date,int32_t nonExistingTimeOpt,int32_t duplicatedTimeOpt,int32_t & rawOffset,int32_t & dstOffset,UErrorCode & status) const
```

Комментарий исходника

```
Get time zone offsets from local wall time.
@internal
```

<a id="sym-1826217"></a>

## RuleBasedTimeZone::deleteRules

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbtz.h, строка 309 · prototype

```
void RuleBasedTimeZone::deleteRules(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826218"></a>

## RuleBasedTimeZone::deleteTransitions

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbtz.h, строка 310 · prototype

```
void RuleBasedTimeZone::deleteTransitions(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826219"></a>

## RuleBasedTimeZone::copyRules

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbtz.h, строка 311 · prototype

```
UVector * RuleBasedTimeZone::copyRules(UVector * source)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826220"></a>

## RuleBasedTimeZone::findRuleInFinal

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbtz.h, строка 312 · prototype

```
TimeZoneRule * RuleBasedTimeZone::findRuleInFinal(UDate date,UBool local,int32_t NonExistingTimeOpt,int32_t DuplicatedTimeOpt) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826221"></a>

## RuleBasedTimeZone::findNext

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbtz.h, строка 314 · prototype

```
UBool RuleBasedTimeZone::findNext(UDate base,UBool inclusive,UDate & time,TimeZoneRule * & from,TimeZoneRule * & to) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826222"></a>

## RuleBasedTimeZone::findPrev

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbtz.h, строка 315 · prototype

```
UBool RuleBasedTimeZone::findPrev(UDate base,UBool inclusive,UDate & time,TimeZoneRule * & from,TimeZoneRule * & to) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826223"></a>

## RuleBasedTimeZone::getLocalDelta

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbtz.h, строка 316 · prototype

```
int32_t RuleBasedTimeZone::getLocalDelta(int32_t rawBefore,int32_t dstBefore,int32_t rawAfter,int32_t dstAfter,int32_t NonExistingTimeOpt,int32_t DuplicatedTimeOpt) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826224"></a>

## RuleBasedTimeZone::getTransitionTime

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbtz.h, строка 318 · prototype

```
UDate RuleBasedTimeZone::getTransitionTime(Transition * transition,UBool local,int32_t NonExistingTimeOpt,int32_t DuplicatedTimeOpt) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826225"></a>

## RuleBasedTimeZone::getOffsetInternal

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbtz.h, строка 320 · prototype

```
void RuleBasedTimeZone::getOffsetInternal(UDate date,UBool local,int32_t NonExistingTimeOpt,int32_t DuplicatedTimeOpt,int32_t & rawOffset,int32_t & dstOffset,UErrorCode & ec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826226"></a>

## RuleBasedTimeZone::completeConst

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbtz.h, строка 322 · prototype

```
void RuleBasedTimeZone::completeConst(UErrorCode & status) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826227"></a>

## RuleBasedTimeZone::getStaticClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbtz.h, строка 342 · prototype

```
UClassID U_EXPORT2 RuleBasedTimeZone::getStaticClassID(void)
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

<a id="sym-1826228"></a>

## RuleBasedTimeZone::getDynamicClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rbtz.h, строка 355 · prototype

```
UClassID RuleBasedTimeZone::getDynamicClassID(void) const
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

<a id="sym-1826229"></a>

## U_FINAL::RegexPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 95 · prototype

```
U_FINAL::RegexPattern()
```

Комментарий исходника

```
default constructor.  Create a RegexPattern object that refers to no actual
  pattern.  Not normally needed; RegexPattern objects are usually
  created using the factory method `compile()`.

@stable ICU 2.4
```

<a id="sym-1826230"></a>

## U_FINAL::RegexPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 103 · prototype

```
U_FINAL::RegexPattern(const RegexPattern & source)
```

Комментарий исходника

```
Copy Constructor.  Create a new RegexPattern object that is equivalent
                   to the source object.
@param source the pattern object to be copied.
@stable ICU 2.4
```

<a id="sym-1826231"></a>

## U_FINAL::~RegexPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 110 · prototype

```
U_FINAL::~RegexPattern()
```

Комментарий исходника

```
Destructor.  Note that a RegexPattern object must persist so long as any
 RegexMatcher objects that were created from the RegexPattern are active.
@stable ICU 2.4
```

<a id="sym-1826232"></a>

## U_FINAL::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 120 · prototype

```
UBool U_FINAL::operator ==(const RegexPattern & that) const
```

Комментарий исходника

```
Comparison operator.  Two RegexPattern objects are considered equal if they
were constructed from identical source patterns using the same #URegexpFlag
settings.
@param that a RegexPattern object to compare with "this".
@return TRUE if the objects are equivalent.
@stable ICU 2.4
```

<a id="sym-1826233"></a>

## U_FINAL::operator !=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 130 · function

```
UBool U_FINAL::operator !=(const RegexPattern & that) const
```

AST · строки 130–130

```
130 Возвращает ! operator ==(that)
```

<a id="sym-1826234"></a>

## U_FINAL::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 137 · prototype

```
RegexPattern & U_FINAL::operator =(const RegexPattern & source)
```

Комментарий исходника

```
Assignment operator.  After assignment, this RegexPattern will behave identically
    to the source object.
@stable ICU 2.4
```

<a id="sym-1826235"></a>

## U_FINAL::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 146 · prototype

```
RegexPattern * U_FINAL::clone() const
```

Комментарий исходника

```
Create an exact copy of this RegexPattern object.  Since RegexPattern is not
intended to be subclassed, <code>clone()</code> and the copy construction are
equivalent operations.
@return the copy of this RegexPattern
@stable ICU 2.4
```

<a id="sym-1826236"></a>

## U_FINAL::compile

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 173 · prototype

```
RegexPattern * U_EXPORT2 U_FINAL::compile(const UnicodeString & regex,UParseError & pe,UErrorCode & status)
```

Комментарий исходника

```
Compiles the regular expression in string form into a RegexPattern
object.  These compile methods, rather than the constructors, are the usual
way that RegexPattern objects are created.

Note that RegexPattern objects must not be deleted while RegexMatcher
objects created from the pattern are active.  RegexMatchers keep a pointer
back to their pattern, so premature deletion of the pattern is a
catastrophic error.

All #URegexpFlag pattern match mode flags are set to their default values.

Note that it is often more convenient to construct a RegexMatcher directly
   from a pattern string rather than separately compiling the pattern and
   then creating a RegexMatcher object from the pattern.

@param regex The regular expression to be compiled.
@param pe    Receives the position (line and column nubers) of any error
             within the regular expression.)
@param status A reference to a UErrorCode to receive any errors.
@return      A regexPattern object for the compiled pattern.

@stable ICU 2.4
```

<a id="sym-1826237"></a>

## U_FINAL::compile

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 203 · prototype

```
RegexPattern * U_EXPORT2 U_FINAL::compile(UText * regex,UParseError & pe,UErrorCode & status)
```

Комментарий исходника

```
Compiles the regular expression in string form into a RegexPattern
object.  These compile methods, rather than the constructors, are the usual
way that RegexPattern objects are created.

Note that RegexPattern objects must not be deleted while RegexMatcher
objects created from the pattern are active.  RegexMatchers keep a pointer
back to their pattern, so premature deletion of the pattern is a
catastrophic error.

All #URegexpFlag pattern match mode flags are set to their default values.

Note that it is often more convenient to construct a RegexMatcher directly
   from a pattern string rather than separately compiling the pattern and
   then creating a RegexMatcher object from the pattern.

@param regex The regular expression to be compiled. Note, the text referred
             to by this UText must not be deleted during the lifetime of the
             RegexPattern object or any RegexMatcher object created from it.
@param pe    Receives the position (line and column nubers) of any error
             within the regular expression.)
@param status A reference to a UErrorCode to receive any errors.
@return      A regexPattern object for the compiled pattern.

@stable ICU 4.6
```

<a id="sym-1826238"></a>

## U_FINAL::compile

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 231 · prototype

```
RegexPattern * U_EXPORT2 U_FINAL::compile(const UnicodeString & regex,uint32_t flags,UParseError & pe,UErrorCode & status)
```

Комментарий исходника

```
Compiles the regular expression in string form into a RegexPattern
object using the specified #URegexpFlag match mode flags.  These compile methods,
rather than the constructors, are the usual way that RegexPattern objects
are created.

Note that RegexPattern objects must not be deleted while RegexMatcher
objects created from the pattern are active.  RegexMatchers keep a pointer
back to their pattern, so premature deletion of the pattern is a
catastrophic error.

Note that it is often more convenient to construct a RegexMatcher directly
   from a pattern string instead of than separately compiling the pattern and
   then creating a RegexMatcher object from the pattern.

@param regex The regular expression to be compiled.
@param flags The #URegexpFlag match mode flags to be used, e.g. #UREGEX_CASE_INSENSITIVE.
@param pe    Receives the position (line and column numbers) of any error
             within the regular expression.)
@param status   A reference to a UErrorCode to receive any errors.
@return      A regexPattern object for the compiled pattern.

@stable ICU 2.4
```

<a id="sym-1826239"></a>

## U_FINAL::compile

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 262 · prototype

```
RegexPattern * U_EXPORT2 U_FINAL::compile(UText * regex,uint32_t flags,UParseError & pe,UErrorCode & status)
```

Комментарий исходника

```
Compiles the regular expression in string form into a RegexPattern
object using the specified #URegexpFlag match mode flags.  These compile methods,
rather than the constructors, are the usual way that RegexPattern objects
are created.

Note that RegexPattern objects must not be deleted while RegexMatcher
objects created from the pattern are active.  RegexMatchers keep a pointer
back to their pattern, so premature deletion of the pattern is a
catastrophic error.

Note that it is often more convenient to construct a RegexMatcher directly
   from a pattern string instead of than separately compiling the pattern and
   then creating a RegexMatcher object from the pattern.

@param regex The regular expression to be compiled. Note, the text referred
             to by this UText must not be deleted during the lifetime of the
             RegexPattern object or any RegexMatcher object created from it.
@param flags The #URegexpFlag match mode flags to be used, e.g. #UREGEX_CASE_INSENSITIVE.
@param pe    Receives the position (line and column numbers) of any error
             within the regular expression.)
@param status   A reference to a UErrorCode to receive any errors.
@return      A regexPattern object for the compiled pattern.

@stable ICU 4.6
```

<a id="sym-1826240"></a>

## U_FINAL::compile

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 289 · prototype

```
RegexPattern * U_EXPORT2 U_FINAL::compile(const UnicodeString & regex,uint32_t flags,UErrorCode & status)
```

Комментарий исходника

```
Compiles the regular expression in string form into a RegexPattern
object using the specified #URegexpFlag match mode flags.  These compile methods,
rather than the constructors, are the usual way that RegexPattern objects
are created.

Note that RegexPattern objects must not be deleted while RegexMatcher
objects created from the pattern are active.  RegexMatchers keep a pointer
back to their pattern, so premature deletion of the pattern is a
catastrophic error.

Note that it is often more convenient to construct a RegexMatcher directly
   from a pattern string instead of than separately compiling the pattern and
   then creating a RegexMatcher object from the pattern.

@param regex The regular expression to be compiled.
@param flags The #URegexpFlag match mode flags to be used, e.g. #UREGEX_CASE_INSENSITIVE.
@param status   A reference to a UErrorCode to receive any errors.
@return      A regexPattern object for the compiled pattern.

@stable ICU 2.6
```

<a id="sym-1826241"></a>

## U_FINAL::compile

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 317 · prototype

```
RegexPattern * U_EXPORT2 U_FINAL::compile(UText * regex,uint32_t flags,UErrorCode & status)
```

Комментарий исходника

```
Compiles the regular expression in string form into a RegexPattern
object using the specified #URegexpFlag match mode flags.  These compile methods,
rather than the constructors, are the usual way that RegexPattern objects
are created.

Note that RegexPattern objects must not be deleted while RegexMatcher
objects created from the pattern are active.  RegexMatchers keep a pointer
back to their pattern, so premature deletion of the pattern is a
catastrophic error.

Note that it is often more convenient to construct a RegexMatcher directly
   from a pattern string instead of than separately compiling the pattern and
   then creating a RegexMatcher object from the pattern.

@param regex The regular expression to be compiled. Note, the text referred
             to by this UText must not be deleted during the lifetime of the
             RegexPattern object or any RegexMatcher object created from it.
@param flags The #URegexpFlag match mode flags to be used, e.g. #UREGEX_CASE_INSENSITIVE.
@param status   A reference to a UErrorCode to receive any errors.
@return      A regexPattern object for the compiled pattern.

@stable ICU 4.6
```

<a id="sym-1826242"></a>

## U_FINAL::flags

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 326 · prototype

```
uint32_t U_FINAL::flags() const
```

Комментарий исходника

```
Get the #URegexpFlag match mode flags that were used when compiling this pattern.
@return  the #URegexpFlag match mode flags
@stable ICU 2.4
```

<a id="sym-1826243"></a>

## U_FINAL::matcher

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 345 · prototype

```
RegexMatcher * U_FINAL::matcher(const UnicodeString & input,UErrorCode & status) const
```

Комментарий исходника

```
Creates a RegexMatcher that will match the given input against this pattern.  The
RegexMatcher can then be used to perform match, find or replace operations
on the input.  Note that a RegexPattern object must not be deleted while
RegexMatchers created from it still exist and might possibly be used again.

The matcher will retain a reference to the supplied input string, and all regexp
pattern matching operations happen directly on this original string.  It is
critical that the string not be altered or deleted before use by the regular
expression operations is complete.

@param input    The input string to which the regular expression will be applied.
@param status   A reference to a UErrorCode to receive any errors.
@return         A RegexMatcher object for this pattern and input.

@stable ICU 2.4
```

<a id="sym-1826244"></a>

## U_FINAL::matcher

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 361 · prototype

```
RegexMatcher * U_FINAL::matcher(const char16_t * input,UErrorCode & status) const
```

Комментарий исходника

```
Cause a compilation error if an application accidentally attempts to
  create a matcher with a (char16_t *) string as input rather than
  a UnicodeString.  Avoids a dangling reference to a temporary string.

To efficiently work with char16_t *strings, wrap the data in a UnicodeString
using one of the aliasing constructors, such as
`UnicodeString(UBool isTerminated, const char16_t *text, int32_t textLength);`
or in a UText, using
`utext_openUChars(UText *ut, const char16_t *text, int64_t textLength, UErrorCode *status);`
```

<a id="sym-1826245"></a>

## U_FINAL::matcher

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 377 · prototype

```
RegexMatcher * U_FINAL::matcher(UErrorCode & status) const
```

Комментарий исходника

```
Creates a RegexMatcher that will match against this pattern.  The
RegexMatcher can be used to perform match, find or replace operations.
Note that a RegexPattern object must not be deleted while
RegexMatchers created from it still exist and might possibly be used again.

@param status   A reference to a UErrorCode to receive any errors.
@return      A RegexMatcher object for this pattern and input.

@stable ICU 2.6
```

<a id="sym-1826246"></a>

## U_FINAL::matches

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 394 · prototype

```
UBool U_EXPORT2 U_FINAL::matches(const UnicodeString & regex,const UnicodeString & input,UParseError & pe,UErrorCode & status)
```

Комментарий исходника

```
Test whether a string matches a regular expression.  This convenience function
both compiles the regular expression and applies it in a single operation.
Note that if the same pattern needs to be applied repeatedly, this method will be
less efficient than creating and reusing a RegexMatcher object.

@param regex The regular expression
@param input The string data to be matched
@param pe Receives the position of any syntax errors within the regular expression
@param status A reference to a UErrorCode to receive any errors.
@return True if the regular expression exactly matches the full input string.

@stable ICU 2.4
```

<a id="sym-1826247"></a>

## U_FINAL::matches

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 413 · prototype

```
UBool U_EXPORT2 U_FINAL::matches(UText * regex,UText * input,UParseError & pe,UErrorCode & status)
```

Комментарий исходника

```
Test whether a string matches a regular expression.  This convenience function
both compiles the regular expression and applies it in a single operation.
Note that if the same pattern needs to be applied repeatedly, this method will be
less efficient than creating and reusing a RegexMatcher object.

@param regex The regular expression
@param input The string data to be matched
@param pe Receives the position of any syntax errors within the regular expression
@param status A reference to a UErrorCode to receive any errors.
@return True if the regular expression exactly matches the full input string.

@stable ICU 4.6
```

<a id="sym-1826248"></a>

## U_FINAL::pattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 426 · prototype

```
UnicodeString U_FINAL::pattern() const
```

Комментарий исходника

```
Returns the regular expression from which this pattern was compiled. This method will work
even if the pattern was compiled from a UText.

Note: If the pattern was originally compiled from a UText, and that UText was modified,
the returned string may no longer reflect the RegexPattern object.
@stable ICU 2.4
```

<a id="sym-1826249"></a>

## U_FINAL::patternText

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 439 · prototype

```
UText * U_FINAL::patternText(UErrorCode & status) const
```

Комментарий исходника

```
Returns the regular expression from which this pattern was compiled. This method will work
even if the pattern was compiled from a UnicodeString.

Note: This is the original input, not a clone. If the pattern was originally compiled from a
UText, and that UText was modified, the returned UText may no longer reflect the RegexPattern
object.

@stable ICU 4.6
```

<a id="sym-1826250"></a>

## U_FINAL::groupNumberFromName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 455 · prototype

```
int32_t U_FINAL::groupNumberFromName(const UnicodeString & groupName,UErrorCode & status) const
```

Комментарий исходника

```
Get the group number corresponding to a named capture group.
The returned number can be used with any function that access
capture groups by number.

The function returns an error status if the specified name does not
appear in the pattern.

@param  groupName   The capture group name.
@param  status      A UErrorCode to receive any errors.

@stable ICU 55
```

<a id="sym-1826251"></a>

## U_FINAL::groupNumberFromName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 474 · prototype

```
int32_t U_FINAL::groupNumberFromName(const char * groupName,int32_t nameLength,UErrorCode & status) const
```

Комментарий исходника

```
Get the group number corresponding to a named capture group.
The returned number can be used with any function that access
capture groups by number.

The function returns an error status if the specified name does not
appear in the pattern.

@param  groupName   The capture group name,
                    platform invariant characters only.
@param  nameLength  The length of the name, or -1 if the name is
                    nul-terminated.
@param  status      A UErrorCode to receive any errors.

@stable ICU 55
```

<a id="sym-1826252"></a>

## U_FINAL::split

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 515 · prototype

```
int32_t U_FINAL::split(const UnicodeString & input,UnicodeString dest[],int32_t destCapacity,UErrorCode & status) const
```

Комментарий исходника

```
Split a string into fields.  Somewhat like split() from Perl or Java.
Pattern matches identify delimiters that separate the input
into fields.  The input data between the delimiters becomes the
fields themselves.

If the delimiter pattern includes capture groups, the captured text will
also appear in the destination array of output strings, interspersed
with the fields.  This is similar to Perl, but differs from Java, 
which ignores the presence of capture groups in the pattern.

Trailing empty fields will always be returned, assuming sufficient
destination capacity.  This differs from the default behavior for Java
and Perl where trailing empty fields are not returned.

The number of strings produced by the split operation is returned.
This count includes the strings from capture groups in the delimiter pattern.
This behavior differs from Java, which ignores capture groups.

For the best performance on split() operations,
<code>RegexMatcher::split</code> is preferable to this function

@param input   The string to be split into fields.  The field delimiters
               match the pattern (in the "this" object)
@param dest    An array of UnicodeStrings to receive the results of the split.
               This is an array of actual UnicodeString objects, not an
               array of pointers to strings.  Local (stack based) arrays can
               work well here.
@param destCapacity  The number of elements in the destination array.
               If the number of fields found is less than destCapacity, the
               extra strings in the destination array are not altered.
               If the number of destination strings is less than the number
               of fields, the trailing part of the input string, including any
               field delimiters, is placed in the last destination string.
@param status  A reference to a UErrorCode to receive any errors.
@return        The number of fields into which the input string was split.
@stable ICU 2.4
```

<a id="sym-1826253"></a>

## U_FINAL::split

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 559 · prototype

```
int32_t U_FINAL::split(UText * input,UText * dest[],int32_t destCapacity,UErrorCode & status) const
```

Комментарий исходника

```
Split a string into fields.  Somewhat like %split() from Perl or Java.
Pattern matches identify delimiters that separate the input
into fields.  The input data between the delimiters becomes the
fields themselves.

If the delimiter pattern includes capture groups, the captured text will
also appear in the destination array of output strings, interspersed
with the fields.  This is similar to Perl, but differs from Java, 
which ignores the presence of capture groups in the pattern.

Trailing empty fields will always be returned, assuming sufficient
destination capacity.  This differs from the default behavior for Java
and Perl where trailing empty fields are not returned.

The number of strings produced by the split operation is returned.
This count includes the strings from capture groups in the delimiter pattern.
This behavior differs from Java, which ignores capture groups.

 For the best performance on split() operations,
 `RegexMatcher::split()` is preferable to this function

@param input   The string to be split into fields.  The field delimiters
               match the pattern (in the "this" object)
@param dest    An array of mutable UText structs to receive the results of the split.
               If a field is NULL, a new UText is allocated to contain the results for
               that field. This new UText is not guaranteed to be mutable.
@param destCapacity  The number of elements in the destination array.
               If the number of fields found is less than destCapacity, the
               extra strings in the destination array are not altered.
               If the number of destination strings is less than the number
               of fields, the trailing part of the input string, including any
               field delimiters, is placed in the last destination string.
@param status  A reference to a UErrorCode to receive any errors.
@return        The number of destination strings used.  

@stable ICU 4.6
```

<a id="sym-1826254"></a>

## U_FINAL::getDynamicClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 570 · prototype

```
UClassID U_FINAL::getDynamicClassID() const
```

Комментарий исходника

```
ICU "poor man's RTTI", returns a UClassID for the actual class.

@stable ICU 2.4
```

<a id="sym-1826255"></a>

## U_FINAL::getStaticClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 577 · prototype

```
UClassID U_EXPORT2 U_FINAL::getStaticClassID()
```

Комментарий исходника

```
ICU "poor man's RTTI", returns a UClassID for this class.

@stable ICU 2.4
```

<a id="sym-1826256"></a>

## U_FINAL::init

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 636 · prototype

```
void U_FINAL::init()
```

Комментарий исходника

```

Implementation Methods
```

<a id="sym-1826257"></a>

## U_FINAL::zap

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 637 · prototype

```
void U_FINAL::zap()
```

Реализация для этой записи пока не установлена.

<a id="sym-1826258"></a>

## U_FINAL::dumpOp

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 639 · prototype

```
void U_FINAL::dumpOp(int32_t index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826259"></a>

## U_FINAL::dumpPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 647 · prototype

```
void U_FINAL::dumpPattern() const
```

Комментарий исходника

```
Dump a compiled pattern. Internal debug function.
@internal
```

<a id="sym-1826260"></a>

## U_FINAL::RegexMatcher

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 678 · prototype

```
U_FINAL::RegexMatcher(const UnicodeString & regexp,uint32_t flags,UErrorCode & status)
```

Комментарий исходника

```
Construct a RegexMatcher for a regular expression.
This is a convenience method that avoids the need to explicitly create
a RegexPattern object.  Note that if several RegexMatchers need to be
created for the same expression, it will be more efficient to
separately create and cache a RegexPattern object, and use
its matcher() method to create the RegexMatcher objects.

 @param regexp The Regular Expression to be compiled.
 @param flags  #URegexpFlag options, such as #UREGEX_CASE_INSENSITIVE.
 @param status Any errors are reported by setting this UErrorCode variable.
 @stable ICU 2.6
```

<a id="sym-1826261"></a>

## U_FINAL::RegexMatcher

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 694 · prototype

```
U_FINAL::RegexMatcher(UText * regexp,uint32_t flags,UErrorCode & status)
```

Комментарий исходника

```
Construct a RegexMatcher for a regular expression.
This is a convenience method that avoids the need to explicitly create
a RegexPattern object.  Note that if several RegexMatchers need to be
created for the same expression, it will be more efficient to
separately create and cache a RegexPattern object, and use
its matcher() method to create the RegexMatcher objects.

 @param regexp The regular expression to be compiled.
 @param flags  #URegexpFlag options, such as #UREGEX_CASE_INSENSITIVE.
 @param status Any errors are reported by setting this UErrorCode variable.

 @stable ICU 4.6
```

<a id="sym-1826262"></a>

## U_FINAL::RegexMatcher

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 716 · prototype

```
U_FINAL::RegexMatcher(const UnicodeString & regexp,const UnicodeString & input,uint32_t flags,UErrorCode & status)
```

Комментарий исходника

```
Construct a RegexMatcher for a regular expression.
This is a convenience method that avoids the need to explicitly create
a RegexPattern object.  Note that if several RegexMatchers need to be
created for the same expression, it will be more efficient to
separately create and cache a RegexPattern object, and use
its matcher() method to create the RegexMatcher objects.

The matcher will retain a reference to the supplied input string, and all regexp
pattern matching operations happen directly on the original string.  It is
critical that the string not be altered or deleted before use by the regular
expression operations is complete.

 @param regexp The Regular Expression to be compiled.
 @param input  The string to match.  The matcher retains a reference to the
               caller's string; mo copy is made.
 @param flags  #URegexpFlag options, such as #UREGEX_CASE_INSENSITIVE.
 @param status Any errors are reported by setting this UErrorCode variable.
 @stable ICU 2.6
```

<a id="sym-1826263"></a>

## U_FINAL::RegexMatcher

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 739 · prototype

```
U_FINAL::RegexMatcher(UText * regexp,UText * input,uint32_t flags,UErrorCode & status)
```

Комментарий исходника

```
Construct a RegexMatcher for a regular expression.
This is a convenience method that avoids the need to explicitly create
a RegexPattern object.  Note that if several RegexMatchers need to be
created for the same expression, it will be more efficient to
separately create and cache a RegexPattern object, and use
its matcher() method to create the RegexMatcher objects.

The matcher will make a shallow clone of the supplied input text, and all regexp
pattern matching operations happen on this clone.  While read-only operations on
the supplied text are permitted, it is critical that the underlying string not be
altered or deleted before use by the regular expression operations is complete.

 @param regexp The Regular Expression to be compiled.
 @param input  The string to match.  The matcher retains a shallow clone of the text.
 @param flags  #URegexpFlag options, such as #UREGEX_CASE_INSENSITIVE.
 @param status Any errors are reported by setting this UErrorCode variable.

 @stable ICU 4.6
```

<a id="sym-1826264"></a>

## U_FINAL::RegexMatcher

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 754 · prototype

```
U_FINAL::RegexMatcher(const UnicodeString & regexp,const char16_t * input,uint32_t flags,UErrorCode & status)
```

Комментарий исходника

```
Cause a compilation error if an application accidentally attempts to
  create a matcher with a (char16_t *) string as input rather than
  a UnicodeString.    Avoids a dangling reference to a temporary string.

To efficiently work with char16_t *strings, wrap the data in a UnicodeString
using one of the aliasing constructors, such as
`UnicodeString(UBool isTerminated, const char16_t *text, int32_t textLength);`
or in a UText, using
`utext_openUChars(UText *ut, const char16_t *text, int64_t textLength, UErrorCode *status);`
```

<a id="sym-1826265"></a>

## U_FINAL::~RegexMatcher

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 764 · prototype

```
U_FINAL::~RegexMatcher()
```

Комментарий исходника

```
Destructor.

 @stable ICU 2.4
```

<a id="sym-1826266"></a>

## U_FINAL::matches

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 773 · prototype

```
UBool U_FINAL::matches(UErrorCode & status)
```

Комментарий исходника

```
Attempts to match the entire input region against the pattern.
   @param   status     A reference to a UErrorCode to receive any errors.
   @return TRUE if there is a match
   @stable ICU 2.4
```

<a id="sym-1826267"></a>

## U_FINAL::matches

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 786 · prototype

```
UBool U_FINAL::matches(int64_t startIndex,UErrorCode & status)
```

Комментарий исходника

```
Resets the matcher, then attempts to match the input beginning 
  at the specified startIndex, and extending to the end of the input.
  The input region is reset to include the entire input string.
  A successful match must extend to the end of the input.
   @param   startIndex The input string (native) index at which to begin matching.
   @param   status     A reference to a UErrorCode to receive any errors.
   @return TRUE if there is a match
   @stable ICU 2.8
```

<a id="sym-1826268"></a>

## U_FINAL::lookingAt

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 802 · prototype

```
UBool U_FINAL::lookingAt(UErrorCode & status)
```

Комментарий исходника

```
Attempts to match the input string, starting from the beginning of the region,
  against the pattern.  Like the matches() method, this function 
  always starts at the beginning of the input region;
  unlike that function, it does not require that the entire region be matched.

  If the match succeeds then more information can be obtained via the start(),
  end(), and group() functions.

   @param   status     A reference to a UErrorCode to receive any errors.
   @return  TRUE if there is a match at the start of the input string.
   @stable ICU 2.4
```

<a id="sym-1826269"></a>

## U_FINAL::lookingAt

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 818 · prototype

```
UBool U_FINAL::lookingAt(int64_t startIndex,UErrorCode & status)
```

Комментарий исходника

```
Attempts to match the input string, starting from the specified index, against the pattern.
  The match may be of any length, and is not required to extend to the end
  of the input string.  Contrast with match().

  If the match succeeds then more information can be obtained via the start(),
  end(), and group() functions.

   @param   startIndex The input string (native) index at which to begin matching.
   @param   status     A reference to a UErrorCode to receive any errors.
   @return  TRUE if there is a match.
   @stable ICU 2.8
```

<a id="sym-1826270"></a>

## U_FINAL::find

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 833 · prototype

```
UBool U_FINAL::find()
```

Комментарий исходника

```
Find the next pattern match in the input string.
 The find begins searching the input at the location following the end of
 the previous match, or at the start of the string if there is no previous match.
 If a match is found, `start()`, `end()` and `group()`
 will provide more information regarding the match.
 Note that if the input string is changed by the application,
    use find(startPos, status) instead of find(), because the saved starting
    position may not be valid with the altered input string.
 @return  TRUE if a match is found.
 @stable ICU 2.4
```

<a id="sym-1826271"></a>

## U_FINAL::find

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 850 · prototype

```
UBool U_FINAL::find(UErrorCode & status)
```

Комментарий исходника

```
Find the next pattern match in the input string.
 The find begins searching the input at the location following the end of
 the previous match, or at the start of the string if there is no previous match.
 If a match is found, `start()`, `end()` and `group()`
 will provide more information regarding the match.

 Note that if the input string is changed by the application,
 use find(startPos, status) instead of find(), because the saved starting
 position may not be valid with the altered input string.
 @param   status  A reference to a UErrorCode to receive any errors.
 @return  TRUE if a match is found.
@stable ICU 55
```

<a id="sym-1826272"></a>

## U_FINAL::find

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 861 · prototype

```
UBool U_FINAL::find(int64_t start,UErrorCode & status)
```

Комментарий исходника

```
Resets this RegexMatcher and then attempts to find the next substring of the
  input string that matches the pattern, starting at the specified index.

  @param   start     The (native) index in the input string to begin the search.
  @param   status    A reference to a UErrorCode to receive any errors.
  @return  TRUE if a match is found.
  @stable ICU 2.4
```

<a id="sym-1826273"></a>

## U_FINAL::group

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 873 · prototype

```
UnicodeString U_FINAL::group(UErrorCode & status) const
```

Комментарий исходника

```
Returns a string containing the text matched by the previous match.
  If the pattern can match an empty string, an empty string may be returned.
  @param   status      A reference to a UErrorCode to receive any errors.
                       Possible errors are  U_REGEX_INVALID_STATE if no match
                       has been attempted or the last match failed.
  @return  a string containing the matched input text.
  @stable ICU 2.4
```

<a id="sym-1826274"></a>

## U_FINAL::group

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 893 · prototype

```
UnicodeString U_FINAL::group(int32_t groupNum,UErrorCode & status) const
```

Комментарий исходника

```
Returns a string containing the text captured by the given group
   during the previous match operation.  Group(0) is the entire match.

   A zero length string is returned both for capture groups that did not
   participate in the match and for actual zero length matches.
   To distinguish between these two cases use the function start(),
   which returns -1 for non-participating groups.

   @param groupNum the capture group number
   @param   status     A reference to a UErrorCode to receive any errors.
                       Possible errors are  U_REGEX_INVALID_STATE if no match
                       has been attempted or the last match failed and
                       U_INDEX_OUTOFBOUNDS_ERROR for a bad capture group number.
   @return the captured text
   @stable ICU 2.4
```

<a id="sym-1826275"></a>

## U_FINAL::groupCount

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 900 · prototype

```
int32_t U_FINAL::groupCount() const
```

Комментарий исходника

```
Returns the number of capturing groups in this matcher's pattern.
  @return the number of capture groups
  @stable ICU 2.4
```

<a id="sym-1826276"></a>

## U_FINAL::group

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 917 · prototype

```
UText * U_FINAL::group(UText * dest,int64_t & group_len,UErrorCode & status) const
```

Комментарий исходника

```
Returns a shallow clone of the entire live input string with the UText current native index
  set to the beginning of the requested group.

  @param   dest        The UText into which the input should be cloned, or NULL to create a new UText
  @param   group_len   A reference to receive the length of the desired capture group
  @param   status      A reference to a UErrorCode to receive any errors.
                       Possible errors are  U_REGEX_INVALID_STATE if no match
                       has been attempted or the last match failed and
                       U_INDEX_OUTOFBOUNDS_ERROR for a bad capture group number.
  @return dest if non-NULL, a shallow copy of the input text otherwise

  @stable ICU 4.6
```

<a id="sym-1826277"></a>

## U_FINAL::group

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 939 · prototype

```
UText * U_FINAL::group(int32_t groupNum,UText * dest,int64_t & group_len,UErrorCode & status) const
```

Комментарий исходника

```
Returns a shallow clone of the entire live input string with the UText current native index
  set to the beginning of the requested group.

  A group length of zero is returned both for capture groups that did not
  participate in the match and for actual zero length matches.
  To distinguish between these two cases use the function start(),
  which returns -1 for non-participating groups.

  @param   groupNum   The capture group number.
  @param   dest        The UText into which the input should be cloned, or NULL to create a new UText.
  @param   group_len   A reference to receive the length of the desired capture group
  @param   status      A reference to a UErrorCode to receive any errors.
                       Possible errors are  U_REGEX_INVALID_STATE if no match
                       has been attempted or the last match failed and
                       U_INDEX_OUTOFBOUNDS_ERROR for a bad capture group number.
  @return dest if non-NULL, a shallow copy of the input text otherwise

  @stable ICU 4.6
```

<a id="sym-1826278"></a>

## U_FINAL::start

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 948 · prototype

```
int32_t U_FINAL::start(UErrorCode & status) const
```

Комментарий исходника

```
Returns the index in the input string of the start of the text matched
  during the previous match operation.
   @param   status      a reference to a UErrorCode to receive any errors.
   @return              The (native) position in the input string of the start of the last match.
   @stable ICU 2.4
```

<a id="sym-1826279"></a>

## U_FINAL::start64

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 957 · prototype

```
int64_t U_FINAL::start64(UErrorCode & status) const
```

Комментарий исходника

```
Returns the index in the input string of the start of the text matched
  during the previous match operation.
   @param   status      a reference to a UErrorCode to receive any errors.
   @return              The (native) position in the input string of the start of the last match.
  @stable ICU 4.6
```

<a id="sym-1826280"></a>

## U_FINAL::start

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 973 · prototype

```
int32_t U_FINAL::start(int32_t group,UErrorCode & status) const
```

Комментарий исходника

```
Returns the index in the input string of the start of the text matched by the
   specified capture group during the previous match operation.  Return -1 if
   the capture group exists in the pattern, but was not part of the last match.

   @param  group       the capture group number
   @param  status      A reference to a UErrorCode to receive any errors.  Possible
                       errors are  U_REGEX_INVALID_STATE if no match has been
                       attempted or the last match failed, and
                       U_INDEX_OUTOFBOUNDS_ERROR for a bad capture group number
   @return the (native) start position of substring matched by the specified group.
   @stable ICU 2.4
```

<a id="sym-1826281"></a>

## U_FINAL::start64

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 988 · prototype

```
int64_t U_FINAL::start64(int32_t group,UErrorCode & status) const
```

Комментарий исходника

```
Returns the index in the input string of the start of the text matched by the
   specified capture group during the previous match operation.  Return -1 if
   the capture group exists in the pattern, but was not part of the last match.

   @param  group       the capture group number.
   @param  status      A reference to a UErrorCode to receive any errors.  Possible
                       errors are  U_REGEX_INVALID_STATE if no match has been
                       attempted or the last match failed, and
                       U_INDEX_OUTOFBOUNDS_ERROR for a bad capture group number.
   @return the (native) start position of substring matched by the specified group.
   @stable ICU 4.6
```

<a id="sym-1826282"></a>

## U_FINAL::end

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1003 · prototype

```
int32_t U_FINAL::end(UErrorCode & status) const
```

Комментарий исходника

```
Returns the index in the input string of the first character following the
   text matched during the previous match operation.

  @param   status      A reference to a UErrorCode to receive any errors.  Possible
                       errors are  U_REGEX_INVALID_STATE if no match has been
                       attempted or the last match failed.
   @return the index of the last character matched, plus one.
                       The index value returned is a native index, corresponding to
                       code units for the underlying encoding type, for example,
                       a byte index for UTF-8.
  @stable ICU 2.4
```

<a id="sym-1826283"></a>

## U_FINAL::end64

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1018 · prototype

```
int64_t U_FINAL::end64(UErrorCode & status) const
```

Комментарий исходника

```
Returns the index in the input string of the first character following the
   text matched during the previous match operation.

  @param   status      A reference to a UErrorCode to receive any errors.  Possible
                       errors are  U_REGEX_INVALID_STATE if no match has been
                       attempted or the last match failed.
   @return the index of the last character matched, plus one.
                       The index value returned is a native index, corresponding to
                       code units for the underlying encoding type, for example,
                       a byte index for UTF-8.
  @stable ICU 4.6
```

<a id="sym-1826284"></a>

## U_FINAL::end

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1038 · prototype

```
int32_t U_FINAL::end(int32_t group,UErrorCode & status) const
```

Комментарий исходника

```
Returns the index in the input string of the character following the
   text matched by the specified capture group during the previous match operation.

   @param group  the capture group number
   @param   status      A reference to a UErrorCode to receive any errors.  Possible
                       errors are  U_REGEX_INVALID_STATE if no match has been
                       attempted or the last match failed and
                       U_INDEX_OUTOFBOUNDS_ERROR for a bad capture group number
   @return  the index of the first character following the text
             captured by the specified group during the previous match operation.
             Return -1 if the capture group exists in the pattern but was not part of the match.
             The index value returned is a native index, corresponding to
             code units for the underlying encoding type, for example,
             a byte index for UTF8.
   @stable ICU 2.4
```

<a id="sym-1826285"></a>

## U_FINAL::end64

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1057 · prototype

```
int64_t U_FINAL::end64(int32_t group,UErrorCode & status) const
```

Комментарий исходника

```
Returns the index in the input string of the character following the
   text matched by the specified capture group during the previous match operation.

   @param group  the capture group number
   @param   status      A reference to a UErrorCode to receive any errors.  Possible
                       errors are  U_REGEX_INVALID_STATE if no match has been
                       attempted or the last match failed and
                       U_INDEX_OUTOFBOUNDS_ERROR for a bad capture group number
   @return  the index of the first character following the text
             captured by the specified group during the previous match operation.
             Return -1 if the capture group exists in the pattern but was not part of the match.
             The index value returned is a native index, corresponding to
             code units for the underlying encoding type, for example,
             a byte index for UTF8.
  @stable ICU 4.6
```

<a id="sym-1826286"></a>

## U_FINAL::reset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1067 · prototype

```
RegexMatcher & U_FINAL::reset()
```

Комментарий исходника

```
Resets this matcher.  The effect is to remove any memory of previous matches,
      and to cause subsequent find() operations to begin at the beginning of
      the input string.

  @return this RegexMatcher.
  @stable ICU 2.4
```

<a id="sym-1826287"></a>

## U_FINAL::reset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1085 · prototype

```
RegexMatcher & U_FINAL::reset(int64_t index,UErrorCode & status)
```

Комментарий исходника

```
Resets this matcher, and set the current input position.
  The effect is to remove any memory of previous matches,
      and to cause subsequent find() operations to begin at
      the specified (native) position in the input string.

  The matcher's region is reset to its default, which is the entire
  input string.

  An alternative to this function is to set a match region
  beginning at the desired index.

  @return this RegexMatcher.
  @stable ICU 2.8
```

<a id="sym-1826288"></a>

## U_FINAL::reset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1105 · prototype

```
RegexMatcher & U_FINAL::reset(const UnicodeString & input)
```

Комментарий исходника

```
Resets this matcher with a new input string.  This allows instances of RegexMatcher
    to be reused, which is more efficient than creating a new RegexMatcher for
    each input string to be processed.
  @param input The new string on which subsequent pattern matches will operate.
               The matcher retains a reference to the callers string, and operates
               directly on that.  Ownership of the string remains with the caller.
               Because no copy of the string is made, it is essential that the
               caller not delete the string until after regexp operations on it
               are done.
               Note that while a reset on the matcher with an input string that is then
               modified across/during matcher operations may be supported currently for UnicodeString,
               this was not originally intended behavior, and support for this is not guaranteed
               in upcoming versions of ICU.
  @return this RegexMatcher.
  @stable ICU 2.4
```

<a id="sym-1826289"></a>

## U_FINAL::reset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1121 · prototype

```
RegexMatcher & U_FINAL::reset(UText * input)
```

Комментарий исходника

```
Resets this matcher with a new input string.  This allows instances of RegexMatcher
    to be reused, which is more efficient than creating a new RegexMatcher for
    each input string to be processed.
  @param input The new string on which subsequent pattern matches will operate.
               The matcher makes a shallow clone of the given text; ownership of the
               original string remains with the caller. Because no deep copy of the
               text is made, it is essential that the caller not modify the string
               until after regexp operations on it are done.
  @return this RegexMatcher.

  @stable ICU 4.6
```

<a id="sym-1826290"></a>

## U_FINAL::refreshInputText

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1148 · prototype

```
RegexMatcher & U_FINAL::refreshInputText(UText * input,UErrorCode & status)
```

Комментарий исходника

```
Set the subject text string upon which the regular expression is looking for matches
 without changing any other aspect of the matching state.
 The new and previous text strings must have the same content.

 This function is intended for use in environments where ICU is operating on 
 strings that may move around in memory.  It provides a mechanism for notifying
 ICU that the string has been relocated, and providing a new UText to access the
 string in its new position.

 Note that the regular expression implementation never copies the underlying text
 of a string being matched, but always operates directly on the original text 
 provided by the user. Refreshing simply drops the references to the old text 
 and replaces them with references to the new.

 Caution:  this function is normally used only by very specialized,
 system-level code.  One example use case is with garbage collection that moves
 the text in memory.

@param input      The new (moved) text string.
@param status     Receives errors detected by this function.

@stable ICU 4.8
```

<a id="sym-1826291"></a>

## U_FINAL::reset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1163 · prototype

```
RegexMatcher & U_FINAL::reset(const char16_t * input)
```

Комментарий исходника

```
Cause a compilation error if an application accidentally attempts to
  reset a matcher with a (char16_t *) string as input rather than
  a UnicodeString.    Avoids a dangling reference to a temporary string.

To efficiently work with char16_t *strings, wrap the data in a UnicodeString
using one of the aliasing constructors, such as
`UnicodeString(UBool isTerminated, const char16_t *text, int32_t textLength);`
or in a UText, using
`utext_openUChars(UText *ut, const char16_t *text, int64_t textLength, UErrorCode *status);`
```

<a id="sym-1826292"></a>

## U_FINAL::input

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1173 · prototype

```
const UnicodeString & U_FINAL::input() const
```

Комментарий исходника

```
Returns the input string being matched.  Ownership of the string belongs to
  the matcher; it should not be altered or deleted. This method will work even if the input
  was originally supplied as a UText.
  @return the input string
  @stable ICU 2.4
```

<a id="sym-1826293"></a>

## U_FINAL::inputText

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1183 · prototype

```
UText * U_FINAL::inputText() const
```

Комментарий исходника

```
Returns the input string being matched.  This is the live input text; it should not be
  altered or deleted. This method will work even if the input was originally supplied as
  a UnicodeString.
  @return the input text

  @stable ICU 4.6
```

<a id="sym-1826294"></a>

## U_FINAL::getInput

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1195 · prototype

```
UText * U_FINAL::getInput(UText * dest,UErrorCode & status) const
```

Комментарий исходника

```
Returns the input string being matched, either by copying it into the provided
  UText parameter or by returning a shallow clone of the live input. Note that copying
  the entire input may cause significant performance and memory issues.
  @param dest The UText into which the input should be copied, or NULL to create a new UText
  @param status error code
  @return dest if non-NULL, a shallow copy of the input text otherwise

  @stable ICU 4.6
```

<a id="sym-1826295"></a>

## U_FINAL::region

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1216 · prototype

```
RegexMatcher & U_FINAL::region(int64_t start,int64_t limit,UErrorCode & status)
```

Комментарий исходника

```
Sets the limits of this matcher's region.
The region is the part of the input string that will be searched to find a match.
Invoking this method resets the matcher, and then sets the region to start
at the index specified by the start parameter and end at the index specified
by the end parameter.

Depending on the transparency and anchoring being used (see useTransparentBounds
and useAnchoringBounds), certain constructs such as anchors may behave differently
at or around the boundaries of the region

The function will fail if start is greater than limit, or if either index
 is less than zero or greater than the length of the string being matched.

@param start  The (native) index to begin searches at.
@param limit  The index to end searches at (exclusive).
@param status A reference to a UErrorCode to receive any errors.
@stable ICU 4.0
```

<a id="sym-1826296"></a>

## U_FINAL::region

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1229 · prototype

```
RegexMatcher & U_FINAL::region(int64_t regionStart,int64_t regionLimit,int64_t startIndex,UErrorCode & status)
```

Комментарий исходника

```
Identical to region(start, limit, status) but also allows a start position without
 resetting the region state.
@param regionStart The region start
@param regionLimit the limit of the region
@param startIndex  The (native) index within the region bounds at which to begin searches.
@param status A reference to a UErrorCode to receive any errors.
               If startIndex is not within the specified region bounds, 
               U_INDEX_OUTOFBOUNDS_ERROR is returned.
@stable ICU 4.6
```

<a id="sym-1826297"></a>

## U_FINAL::regionStart

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1239 · prototype

```
int32_t U_FINAL::regionStart() const
```

Комментарий исходника

```
Reports the start index of this matcher's region. The searches this matcher
conducts are limited to finding matches within regionStart (inclusive) and
regionEnd (exclusive).

@return The starting (native) index of this matcher's region.
@stable ICU 4.0
```

<a id="sym-1826298"></a>

## U_FINAL::regionStart64

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1249 · prototype

```
int64_t U_FINAL::regionStart64() const
```

Комментарий исходника

```
Reports the start index of this matcher's region. The searches this matcher
conducts are limited to finding matches within regionStart (inclusive) and
regionEnd (exclusive).

@return The starting (native) index of this matcher's region.
@stable ICU 4.6
```

<a id="sym-1826299"></a>

## U_FINAL::regionEnd

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1260 · prototype

```
int32_t U_FINAL::regionEnd() const
```

Комментарий исходника

```
Reports the end (limit) index (exclusive) of this matcher's region. The searches
this matcher conducts are limited to finding matches within regionStart
(inclusive) and regionEnd (exclusive).

@return The ending point (native) of this matcher's region.
@stable ICU 4.0
```

<a id="sym-1826300"></a>

## U_FINAL::regionEnd64

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1270 · prototype

```
int64_t U_FINAL::regionEnd64() const
```

Комментарий исходника

```
Reports the end (limit) index (exclusive) of this matcher's region. The searches
this matcher conducts are limited to finding matches within regionStart
(inclusive) and regionEnd (exclusive).

@return The ending point (native) of this matcher's region.
@stable ICU 4.6
```

<a id="sym-1826301"></a>

## U_FINAL::hasTransparentBounds

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1280 · prototype

```
UBool U_FINAL::hasTransparentBounds() const
```

Комментарий исходника

```
Queries the transparency of region bounds for this matcher.
See useTransparentBounds for a description of transparent and opaque bounds.
By default, a matcher uses opaque region boundaries.

@return TRUE if this matcher is using opaque bounds, false if it is not.
@stable ICU 4.0
```

<a id="sym-1826302"></a>

## U_FINAL::useTransparentBounds

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1300 · prototype

```
RegexMatcher & U_FINAL::useTransparentBounds(UBool b)
```

Комментарий исходника

```
Sets the transparency of region bounds for this matcher.
Invoking this function with an argument of true will set this matcher to use transparent bounds.
If the boolean argument is false, then opaque bounds will be used.

Using transparent bounds, the boundaries of this matcher's region are transparent
to lookahead, lookbehind, and boundary matching constructs. Those constructs can
see text beyond the boundaries of the region while checking for a match.

With opaque bounds, no text outside of the matcher's region is visible to lookahead,
lookbehind, and boundary matching constructs.

By default, a matcher uses opaque bounds.

@param   b TRUE for transparent bounds; FALSE for opaque bounds
@return  This Matcher;
@stable ICU 4.0
```

<a id="sym-1826303"></a>

## U_FINAL::hasAnchoringBounds

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1310 · prototype

```
UBool U_FINAL::hasAnchoringBounds() const
```

Комментарий исходника

```
Return true if this matcher is using anchoring bounds.
By default, matchers use anchoring region bounds.

@return TRUE if this matcher is using anchoring bounds.
@stable ICU 4.0
```

<a id="sym-1826304"></a>

## U_FINAL::useAnchoringBounds

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1325 · prototype

```
RegexMatcher & U_FINAL::useAnchoringBounds(UBool b)
```

Комментарий исходника

```
Set whether this matcher is using Anchoring Bounds for its region.
With anchoring bounds, pattern anchors such as ^ and $ will match at the start
and end of the region.  Without Anchoring Bounds, anchors will only match at
the positions they would in the complete text.

Anchoring Bounds are the default for regions.

@param b TRUE if to enable anchoring bounds; FALSE to disable them.
@return  This Matcher
@stable ICU 4.0
```

<a id="sym-1826305"></a>

## U_FINAL::hitEnd

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1340 · prototype

```
UBool U_FINAL::hitEnd() const
```

Комментарий исходника

```
Return TRUE if the most recent matching operation attempted to access
 additional input beyond the available input text.
 In this case, additional input text could change the results of the match.

 hitEnd() is defined for both successful and unsuccessful matches.
 In either case hitEnd() will return TRUE if if the end of the text was
 reached at any point during the matching process.

 @return  TRUE if the most recent match hit the end of input
 @stable ICU 4.0
```

<a id="sym-1826306"></a>

## U_FINAL::requireEnd

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1351 · prototype

```
UBool U_FINAL::requireEnd() const
```

Комментарий исходника

```
Return TRUE the most recent match succeeded and additional input could cause
it to fail. If this method returns false and a match was found, then more input
might change the match but the match won't be lost. If a match was not found,
then requireEnd has no meaning.

@return TRUE if more input could cause the most recent match to no longer match.
@stable ICU 4.0
```

<a id="sym-1826307"></a>

## U_FINAL::pattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1359 · prototype

```
const RegexPattern & U_FINAL::pattern() const
```

Комментарий исходника

```
Returns the pattern that is interpreted by this matcher.
   @return  the RegexPattern for this RegexMatcher
   @stable ICU 2.4
```

<a id="sym-1826308"></a>

## U_FINAL::replaceAll

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1378 · prototype

```
UnicodeString U_FINAL::replaceAll(const UnicodeString & replacement,UErrorCode & status)
```

Комментарий исходника

```
Replaces every substring of the input that matches the pattern
   with the given replacement string.  This is a convenience function that
   provides a complete find-and-replace-all operation.

   This method first resets this matcher. It then scans the input string
   looking for matches of the pattern. Input that is not part of any
   match is left unchanged; each match is replaced in the result by the
   replacement string. The replacement string may contain references to
   capture groups.

   @param   replacement a string containing the replacement text.
   @param   status      a reference to a UErrorCode to receive any errors.
   @return              a string containing the results of the find and replace.
   @stable ICU 2.4
```

<a id="sym-1826309"></a>

## U_FINAL::replaceAll

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1401 · prototype

```
UText * U_FINAL::replaceAll(UText * replacement,UText * dest,UErrorCode & status)
```

Комментарий исходника

```
Replaces every substring of the input that matches the pattern
   with the given replacement string.  This is a convenience function that
   provides a complete find-and-replace-all operation.

   This method first resets this matcher. It then scans the input string
   looking for matches of the pattern. Input that is not part of any
   match is left unchanged; each match is replaced in the result by the
   replacement string. The replacement string may contain references to
   capture groups.

   @param   replacement a string containing the replacement text.
   @param   dest        a mutable UText in which the results are placed.
                         If NULL, a new UText will be created (which may not be mutable).
   @param   status      a reference to a UErrorCode to receive any errors.
   @return              a string containing the results of the find and replace.
                         If a pre-allocated UText was provided, it will always be used and returned.

   @stable ICU 4.6
```

<a id="sym-1826310"></a>

## U_FINAL::replaceFirst

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1424 · prototype

```
UnicodeString U_FINAL::replaceFirst(const UnicodeString & replacement,UErrorCode & status)
```

Комментарий исходника

```
Replaces the first substring of the input that matches
the pattern with the replacement string.   This is a convenience
function that provides a complete find-and-replace operation.

This function first resets this RegexMatcher. It then scans the input string
looking for a match of the pattern. Input that is not part
of the match is appended directly to the result string; the match is replaced
in the result by the replacement string. The replacement string may contain
references to captured groups.

The state of the matcher (the position at which a subsequent find()
   would begin) after completing a replaceFirst() is not specified.  The
   RegexMatcher should be reset before doing additional find() operations.

   @param   replacement a string containing the replacement text.
   @param   status      a reference to a UErrorCode to receive any errors.
   @return              a string containing the results of the find and replace.
   @stable ICU 2.4
```

<a id="sym-1826311"></a>

## U_FINAL::replaceFirst

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1451 · prototype

```
UText * U_FINAL::replaceFirst(UText * replacement,UText * dest,UErrorCode & status)
```

Комментарий исходника

```
Replaces the first substring of the input that matches
the pattern with the replacement string.   This is a convenience
function that provides a complete find-and-replace operation.

This function first resets this RegexMatcher. It then scans the input string
looking for a match of the pattern. Input that is not part
of the match is appended directly to the result string; the match is replaced
in the result by the replacement string. The replacement string may contain
references to captured groups.

The state of the matcher (the position at which a subsequent find()
   would begin) after completing a replaceFirst() is not specified.  The
   RegexMatcher should be reset before doing additional find() operations.

   @param   replacement a string containing the replacement text.
   @param   dest        a mutable UText in which the results are placed.
                         If NULL, a new UText will be created (which may not be mutable).
   @param   status      a reference to a UErrorCode to receive any errors.
   @return              a string containing the results of the find and replace.
                         If a pre-allocated UText was provided, it will always be used and returned.

   @stable ICU 4.6
```

<a id="sym-1826312"></a>

## U_FINAL::appendReplacement

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1481 · prototype

```
RegexMatcher & U_FINAL::appendReplacement(UnicodeString & dest,const UnicodeString & replacement,UErrorCode & status)
```

Комментарий исходника

```
Implements a replace operation intended to be used as part of an
  incremental find-and-replace.

  The input string, starting from the end of the previous replacement and ending at
  the start of the current match, is appended to the destination string.  Then the
  replacement string is appended to the output string,
  including handling any substitutions of captured text.

  For simple, prepackaged, non-incremental find-and-replace
  operations, see replaceFirst() or replaceAll().

  @param   dest        A UnicodeString to which the results of the find-and-replace are appended.
  @param   replacement A UnicodeString that provides the text to be substituted for
                       the input text that matched the regexp pattern.  The replacement
                       text may contain references to captured text from the
                       input.
  @param   status      A reference to a UErrorCode to receive any errors.  Possible
                       errors are  U_REGEX_INVALID_STATE if no match has been
                       attempted or the last match failed, and U_INDEX_OUTOFBOUNDS_ERROR
                       if the replacement text specifies a capture group that
                       does not exist in the pattern.

  @return  this  RegexMatcher
  @stable ICU 2.4
```

<a id="sym-1826313"></a>

## U_FINAL::appendReplacement

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1512 · prototype

```
RegexMatcher & U_FINAL::appendReplacement(UText * dest,UText * replacement,UErrorCode & status)
```

Комментарий исходника

```
Implements a replace operation intended to be used as part of an
  incremental find-and-replace.

  The input string, starting from the end of the previous replacement and ending at
  the start of the current match, is appended to the destination string.  Then the
  replacement string is appended to the output string,
  including handling any substitutions of captured text.

  For simple, prepackaged, non-incremental find-and-replace
  operations, see replaceFirst() or replaceAll().

  @param   dest        A mutable UText to which the results of the find-and-replace are appended.
                        Must not be NULL.
  @param   replacement A UText that provides the text to be substituted for
                       the input text that matched the regexp pattern.  The replacement
                       text may contain references to captured text from the input.
  @param   status      A reference to a UErrorCode to receive any errors.  Possible
                       errors are  U_REGEX_INVALID_STATE if no match has been
                       attempted or the last match failed, and U_INDEX_OUTOFBOUNDS_ERROR
                       if the replacement text specifies a capture group that
                       does not exist in the pattern.

  @return  this  RegexMatcher

  @stable ICU 4.6
```

<a id="sym-1826314"></a>

## U_FINAL::appendTail

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1526 · prototype

```
UnicodeString & U_FINAL::appendTail(UnicodeString & dest)
```

Комментарий исходника

```
As the final step in a find-and-replace operation, append the remainder
of the input string, starting at the position following the last appendReplacement(),
to the destination string. `appendTail()` is intended to be invoked after one
or more invocations of the `RegexMatcher::appendReplacement()`.

 @param dest A UnicodeString to which the results of the find-and-replace are appended.
 @return  the destination string.
 @stable ICU 2.4
```

<a id="sym-1826315"></a>

## U_FINAL::appendTail

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1542 · prototype

```
UText * U_FINAL::appendTail(UText * dest,UErrorCode & status)
```

Комментарий исходника

```
As the final step in a find-and-replace operation, append the remainder
of the input string, starting at the position following the last appendReplacement(),
to the destination string. `appendTail()` is intended to be invoked after one
or more invocations of the `RegexMatcher::appendReplacement()`.

 @param dest A mutable UText to which the results of the find-and-replace are appended.
              Must not be NULL.
 @param status error cod
 @return  the destination string.

 @stable ICU 4.6
```

<a id="sym-1826316"></a>

## U_FINAL::split

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1568 · prototype

```
int32_t U_FINAL::split(const UnicodeString & input,UnicodeString dest[],int32_t destCapacity,UErrorCode & status)
```

Комментарий исходника

```
Split a string into fields.  Somewhat like %split() from Perl.
The pattern matches identify delimiters that separate the input
 into fields.  The input data between the matches becomes the
 fields themselves.

@param input   The string to be split into fields.  The field delimiters
               match the pattern (in the "this" object).  This matcher
               will be reset to this input string.
@param dest    An array of UnicodeStrings to receive the results of the split.
               This is an array of actual UnicodeString objects, not an
               array of pointers to strings.  Local (stack based) arrays can
               work well here.
@param destCapacity  The number of elements in the destination array.
               If the number of fields found is less than destCapacity, the
               extra strings in the destination array are not altered.
               If the number of destination strings is less than the number
               of fields, the trailing part of the input string, including any
               field delimiters, is placed in the last destination string.
@param status  A reference to a UErrorCode to receive any errors.
@return        The number of fields into which the input string was split.
@stable ICU 2.6
```

<a id="sym-1826317"></a>

## U_FINAL::split

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1597 · prototype

```
int32_t U_FINAL::split(UText * input,UText * dest[],int32_t destCapacity,UErrorCode & status)
```

Комментарий исходника

```
Split a string into fields.  Somewhat like %split() from Perl.
The pattern matches identify delimiters that separate the input
 into fields.  The input data between the matches becomes the
 fields themselves.

@param input   The string to be split into fields.  The field delimiters
               match the pattern (in the "this" object).  This matcher
               will be reset to this input string.
@param dest    An array of mutable UText structs to receive the results of the split.
               If a field is NULL, a new UText is allocated to contain the results for
               that field. This new UText is not guaranteed to be mutable.
@param destCapacity  The number of elements in the destination array.
               If the number of fields found is less than destCapacity, the
               extra strings in the destination array are not altered.
               If the number of destination strings is less than the number
               of fields, the trailing part of the input string, including any
               field delimiters, is placed in the last destination string.
@param status  A reference to a UErrorCode to receive any errors.
@return        The number of fields into which the input string was split.

@stable ICU 4.6
```

<a id="sym-1826318"></a>

## U_FINAL::setTimeLimit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1623 · prototype

```
void U_FINAL::setTimeLimit(int32_t limit,UErrorCode & status)
```

Комментарий исходника

```
Set a processing time limit for match operations with this Matcher.
 
  Some patterns, when matching certain strings, can run in exponential time.
  For practical purposes, the match operation may appear to be in an
  infinite loop.
  When a limit is set a match operation will fail with an error if the
  limit is exceeded.

  The units of the limit are steps of the match engine.
  Correspondence with actual processor time will depend on the speed
  of the processor and the details of the specific pattern, but will
  typically be on the order of milliseconds.

  By default, the matching time is not limited.


  @param   limit       The limit value, or 0 for no limit.
  @param   status      A reference to a UErrorCode to receive any errors.
  @stable ICU 4.0
```

<a id="sym-1826319"></a>

## U_FINAL::getTimeLimit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1631 · prototype

```
int32_t U_FINAL::getTimeLimit() const
```

Комментарий исходника

```
Get the time limit, if any, for match operations made with this Matcher.

  @return the maximum allowed time for a match, in units of processing steps.
  @stable ICU 4.0
```

<a id="sym-1826320"></a>

## U_FINAL::setStackLimit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1654 · prototype

```
void U_FINAL::setStackLimit(int32_t limit,UErrorCode & status)
```

Комментарий исходника

```
Set the amount of heap storage available for use by the match backtracking stack.
 The matcher is also reset, discarding any results from previous matches.

 ICU uses a backtracking regular expression engine, with the backtrack stack
 maintained on the heap.  This function sets the limit to the amount of memory
 that can be used for this purpose.  A backtracking stack overflow will
 result in an error from the match operation that caused it.

 A limit is desirable because a malicious or poorly designed pattern can use
 excessive memory, potentially crashing the process.  A limit is enabled
 by default.

 @param limit  The maximum size, in bytes, of the matching backtrack stack.
               A value of zero means no limit.
               The limit must be greater or equal to zero.

 @param status   A reference to a UErrorCode to receive any errors.

 @stable ICU 4.0
```

<a id="sym-1826321"></a>

## U_FINAL::getStackLimit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1663 · prototype

```
int32_t U_FINAL::getStackLimit() const
```

Комментарий исходника

```
Get the size of the heap storage available for use by the back tracking stack.

 @return  the maximum backtracking stack size, in bytes, or zero if the
          stack size is unlimited.
 @stable ICU 4.0
```

<a id="sym-1826322"></a>

## U_FINAL::setMatchCallback

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1679 · prototype

```
void U_FINAL::setMatchCallback(URegexMatchCallback * callback,const void * context,UErrorCode & status)
```

Комментарий исходника

```
Set a callback function for use with this Matcher.
During matching operations the function will be called periodically,
giving the application the opportunity to terminate a long-running
match.

   @param   callback    A pointer to the user-supplied callback function.
   @param   context     User context pointer.  The value supplied at the
                        time the callback function is set will be saved
                        and passed to the callback each time that it is called.
   @param   status      A reference to a UErrorCode to receive any errors.
 @stable ICU 4.0
```

<a id="sym-1826323"></a>

## U_FINAL::getMatchCallback

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1694 · prototype

```
void U_FINAL::getMatchCallback(URegexMatchCallback * & callback,const void * & context,UErrorCode & status)
```

Комментарий исходника

```
Get the callback function for this URegularExpression.

   @param   callback    Out parameter, receives a pointer to the user-supplied 
                        callback function.
   @param   context     Out parameter, receives the user context pointer that
                        was set when uregex_setMatchCallback() was called.
   @param   status      A reference to a UErrorCode to receive any errors.
   @stable ICU 4.0
```

<a id="sym-1826324"></a>

## U_FINAL::setFindProgressCallback

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1712 · prototype

```
void U_FINAL::setFindProgressCallback(URegexFindProgressCallback * callback,const void * context,UErrorCode & status)
```

Комментарий исходника

```
Set a progress callback function for use with find operations on this Matcher.
During find operations, the callback will be invoked after each return from a
match attempt, giving the application the opportunity to terminate a long-running
find operation.

   @param   callback    A pointer to the user-supplied callback function.
   @param   context     User context pointer.  The value supplied at the
                        time the callback function is set will be saved
                        and passed to the callback each time that it is called.
   @param   status      A reference to a UErrorCode to receive any errors.
   @stable ICU 4.6
```

<a id="sym-1826325"></a>

## U_FINAL::getFindProgressCallback

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1727 · prototype

```
void U_FINAL::getFindProgressCallback(URegexFindProgressCallback * & callback,const void * & context,UErrorCode & status)
```

Комментарий исходника

```
Get the find progress callback function for this URegularExpression.

   @param   callback    Out parameter, receives a pointer to the user-supplied 
                        callback function.
   @param   context     Out parameter, receives the user context pointer that
                        was set when uregex_setFindProgressCallback() was called.
   @param   status      A reference to a UErrorCode to receive any errors.
   @stable ICU 4.6
```

<a id="sym-1826326"></a>

## U_FINAL::setTrace

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1737 · prototype

```
void U_FINAL::setTrace(UBool state)
```

Комментарий исходника

```
setTrace   Debug function, enable/disable tracing of the matching engine.
             For internal ICU development use only.  DO NO USE!!!!
  @internal
```

<a id="sym-1826327"></a>

## U_FINAL::getStaticClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1745 · prototype

```
UClassID U_EXPORT2 U_FINAL::getStaticClassID()
```

Комментарий исходника

```
ICU "poor man's RTTI", returns a UClassID for this class.

@stable ICU 2.2
```

<a id="sym-1826328"></a>

## U_FINAL::getDynamicClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1752 · prototype

```
UClassID U_FINAL::getDynamicClassID() const
```

Комментарий исходника

```
ICU "poor man's RTTI", returns a UClassID for the actual class.

@stable ICU 2.2
```

<a id="sym-1826329"></a>

## U_FINAL::RegexMatcher

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1757 · prototype

```
U_FINAL::RegexMatcher()
```

Комментарий исходника

```
Constructors and other object boilerplate are private.
Instances of RegexMatcher can not be assigned, copied, cloned, etc.
```

<a id="sym-1826330"></a>

## U_FINAL::RegexMatcher

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1758 · prototype

```
U_FINAL::RegexMatcher(const RegexPattern * pat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826331"></a>

## U_FINAL::RegexMatcher

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1759 · prototype

```
U_FINAL::RegexMatcher(const RegexMatcher & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826332"></a>

## U_FINAL::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1760 · prototype

```
RegexMatcher & U_FINAL::operator =(const RegexMatcher & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826333"></a>

## U_FINAL::init

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1761 · prototype

```
void U_FINAL::init(UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826334"></a>

## U_FINAL::init2

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1762 · prototype

```
void U_FINAL::init2(UText * t,UErrorCode & e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826335"></a>

## U_FINAL::resetPreserveRegion

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1769 · prototype

```
void U_FINAL::resetPreserveRegion()
```

Комментарий исходника

```
@internal
```

<a id="sym-1826336"></a>

## U_FINAL::MatchAt

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1777 · prototype

```
void U_FINAL::MatchAt(int64_t startIdx,UBool toEnd,UErrorCode & status)
```

Комментарий исходника

```

MatchAt   This is the internal interface to the match engine itself.
Match status comes back in matcher member variables.
```

<a id="sym-1826337"></a>

## U_FINAL::backTrack

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1778 · prototype

```
void U_FINAL::backTrack(int64_t & inputIdx,int32_t & patIdx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826338"></a>

## U_FINAL::isWordBoundary

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1779 · prototype

```
UBool U_FINAL::isWordBoundary(int64_t pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826339"></a>

## U_FINAL::isUWordBoundary

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1780 · prototype

```
UBool U_FINAL::isUWordBoundary(int64_t pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826340"></a>

## U_FINAL::resetStack

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1781 · prototype

```
REStackFrame * U_FINAL::resetStack()
```

Реализация для этой записи пока не установлена.

<a id="sym-1826341"></a>

## U_FINAL::StateSave

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1782 · prototype

```
REStackFrame * U_FINAL::StateSave(REStackFrame * fp,int64_t savePatIdx,UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826342"></a>

## U_FINAL::IncrementTime

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1783 · prototype

```
void U_FINAL::IncrementTime(UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826343"></a>

## U_FINAL::findProgressInterrupt

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1786 · prototype

```
UBool U_FINAL::findProgressInterrupt(int64_t matchIndex,UErrorCode & status)
```

Комментарий исходника

```
Call user find callback function, if set. Return TRUE if operation should be interrupted.
```

<a id="sym-1826344"></a>

## U_FINAL::appendGroup

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1788 · prototype

```
int64_t U_FINAL::appendGroup(int32_t groupNum,UText * dest,UErrorCode & status) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826345"></a>

## U_FINAL::findUsingChunk

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1790 · prototype

```
UBool U_FINAL::findUsingChunk(UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826346"></a>

## U_FINAL::MatchChunkAt

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1791 · prototype

```
void U_FINAL::MatchChunkAt(int32_t startIdx,UBool toEnd,UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826347"></a>

## U_FINAL::isChunkWordBoundary

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/regex.h, строка 1792 · prototype

```
UBool U_FINAL::isChunkWordBoundary(int32_t pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826348"></a>

## Region::~Region

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/region.h, строка 76 · prototype

```
Region::~Region()
```

Комментарий исходника

```
Destructor.
@stable ICU 51
```

<a id="sym-1826349"></a>

## Region::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/region.h, строка 82 · prototype

```
UBool Region::operator ==(const Region & that) const
```

Комментарий исходника

```
Returns true if the two regions are equal.
@stable ICU 51
```

<a id="sym-1826350"></a>

## Region::operator !=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/region.h, строка 88 · prototype

```
UBool Region::operator !=(const Region & that) const
```

Комментарий исходника

```
Returns true if the two regions are NOT equal; that is, if operator ==() returns false.
@stable ICU 51
```

<a id="sym-1826351"></a>

## Region::getInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/region.h, строка 97 · prototype

```
const Region * U_EXPORT2 Region::getInstance(const char * region_code,UErrorCode & status)
```

Комментарий исходника

```
Returns a pointer to a Region using the given region code.  The region code can be either 2-letter ISO code,
3-letter ISO code,  UNM.49 numeric code, or other valid Unicode Region Code as defined by the LDML specification.
The identifier will be canonicalized internally using the supplemental metadata as defined in the CLDR.
If the region code is NULL or not recognized, the appropriate error code will be set ( U_ILLEGAL_ARGUMENT_ERROR )
@stable ICU 51
```

<a id="sym-1826352"></a>

## Region::getInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/region.h, строка 104 · prototype

```
const Region * U_EXPORT2 Region::getInstance(int32_t code,UErrorCode & status)
```

Комментарий исходника

```
Returns a pointer to a Region using the given numeric region code. If the numeric region code is not recognized,
the appropriate error code will be set ( U_ILLEGAL_ARGUMENT_ERROR ).
@stable ICU 51
```

<a id="sym-1826353"></a>

## Region::getAvailable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/region.h, строка 110 · prototype

```
StringEnumeration * U_EXPORT2 Region::getAvailable(URegionType type,UErrorCode & status)
```

Комментарий исходника

```
Returns an enumeration over the IDs of all known regions that match the given type.
@stable ICU 55
```

<a id="sym-1826354"></a>

## Region::getContainingRegion

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/region.h, строка 118 · prototype

```
const Region * Region::getContainingRegion() const
```

Комментарий исходника

```
Returns a pointer to the region that contains this region.  Returns NULL if this region is code "001" (World)
or "ZZ" (Unknown region). For example, calling this method with region "IT" (Italy) returns the
region "039" (Southern Europe).
@stable ICU 51
```

<a id="sym-1826355"></a>

## Region::getContainingRegion

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/region.h, строка 128 · prototype

```
const Region * Region::getContainingRegion(URegionType type) const
```

Комментарий исходника

```
Return a pointer to the region that geographically contains this region and matches the given type,
moving multiple steps up the containment chain if necessary.  Returns NULL if no containing region can be found
that matches the given type. Note: The URegionTypes = "URGN_GROUPING", "URGN_DEPRECATED", or "URGN_UNKNOWN"
are not appropriate for use in this API. NULL will be returned in this case. For example, calling this method
with region "IT" (Italy) for type "URGN_CONTINENT" returns the region "150" ( Europe ).
@stable ICU 51
```

<a id="sym-1826356"></a>

## Region::getContainedRegions

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/region.h, строка 139 · prototype

```
StringEnumeration * Region::getContainedRegions(UErrorCode & status) const
```

Комментарий исходника

```
Return an enumeration over the IDs of all the regions that are immediate children of this region in the
region hierarchy. These returned regions could be either macro regions, territories, or a mixture of the two,
depending on the containment data as defined in CLDR.  This API may return NULL if this region doesn't have
any sub-regions. For example, calling this method with region "150" (Europe) returns an enumeration containing
the various sub regions of Europe - "039" (Southern Europe) - "151" (Eastern Europe) - "154" (Northern Europe)
and "155" (Western Europe).
@stable ICU 55
```

<a id="sym-1826357"></a>

## Region::getContainedRegions

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/region.h, строка 148 · prototype

```
StringEnumeration * Region::getContainedRegions(URegionType type,UErrorCode & status) const
```

Комментарий исходника

```
Returns an enumeration over the IDs of all the regions that are children of this region anywhere in the region
hierarchy and match the given type.  This API may return an empty enumeration if this region doesn't have any
sub-regions that match the given type. For example, calling this method with region "150" (Europe) and type
"URGN_TERRITORY" returns a set containing all the territories in Europe ( "FR" (France) - "IT" (Italy) - "DE" (Germany) etc. )
@stable ICU 55
```

<a id="sym-1826358"></a>

## Region::contains

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/region.h, строка 154 · prototype

```
UBool Region::contains(const Region & other) const
```

Комментарий исходника

```
Returns true if this region contains the supplied other region anywhere in the region hierarchy.
@stable ICU 51
```

<a id="sym-1826359"></a>

## Region::getPreferredValues

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/region.h, строка 162 · prototype

```
StringEnumeration * Region::getPreferredValues(UErrorCode & status) const
```

Комментарий исходника

```
For deprecated regions, return an enumeration over the IDs of the regions that are the preferred replacement
regions for this region.  Returns null for a non-deprecated region.  For example, calling this method with region
"SU" (Soviet Union) would return a list of the regions containing "RU" (Russia), "AM" (Armenia), "AZ" (Azerbaijan), etc...
@stable ICU 55
```

<a id="sym-1826360"></a>

## Region::getRegionCode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/region.h, строка 168 · prototype

```
const char * Region::getRegionCode() const
```

Комментарий исходника

```
Return this region's canonical region code.
@stable ICU 51
```

<a id="sym-1826361"></a>

## Region::getNumericCode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/region.h, строка 175 · prototype

```
int32_t Region::getNumericCode() const
```

Комментарий исходника

```
Return this region's numeric code.
Returns a negative value if the given region does not have a numeric code assigned to it.
@stable ICU 51
```

<a id="sym-1826362"></a>

## Region::getType

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/region.h, строка 181 · prototype

```
URegionType Region::getType() const
```

Комментарий исходника

```
Returns the region type of this region.
@stable ICU 51
```

<a id="sym-1826363"></a>

## Region::cleanupRegionData

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/region.h, строка 188 · prototype

```
void Region::cleanupRegionData()
```

Комментарий исходника

```
Cleans up statically allocated memory.
@internal
```

<a id="sym-1826364"></a>

## Region::Region

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/region.h, строка 203 · prototype

```
Region::Region()
```

Комментарий исходника

```
Default Constructor. Internal - use factory methods only.
```

<a id="sym-1826365"></a>

## Region::loadRegionData

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/region.h, строка 215 · prototype

```
void U_CALLCONV Region::loadRegionData(UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826366"></a>

## FormattedRelativeDateTime::FormattedRelativeDateTime

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/reldatefmt.h, строка 267 · function

```
FormattedRelativeDateTime::FormattedRelativeDateTime()
```

AST · строки 267–267

```
267 Инициализирует — : fData(nullptr), fErrorCode(U_INVALID_STATE_ERROR)
267 Пустое тело функции.
```

<a id="sym-1826367"></a>

## FormattedRelativeDateTime::FormattedRelativeDateTime

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/reldatefmt.h, строка 282 · prototype

```
FormattedRelativeDateTime::FormattedRelativeDateTime(const FormattedRelativeDateTime &)
```

Явное объявление · строки 282–282

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1826368"></a>

## FormattedRelativeDateTime::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/reldatefmt.h, строка 285 · prototype

```
FormattedRelativeDateTime & FormattedRelativeDateTime::operator =(const FormattedRelativeDateTime &)
```

Явное объявление · строки 285–285

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1826369"></a>

## FormattedRelativeDateTime::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/reldatefmt.h, строка 291 · prototype

```
FormattedRelativeDateTime & FormattedRelativeDateTime::operator =(FormattedRelativeDateTime && src)
```

Комментарий исходника

```
Move assignment: Leaves the source FormattedRelativeDateTime in an undefined state.
@draft ICU 64
```

<a id="sym-1826370"></a>

## FormattedRelativeDateTime::toString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/reldatefmt.h, строка 294 · prototype

```
UnicodeString FormattedRelativeDateTime::toString(UErrorCode & status) const
```

Комментарий исходника

```
@copydoc FormattedValue::toString()
```

<a id="sym-1826371"></a>

## FormattedRelativeDateTime::toTempString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/reldatefmt.h, строка 297 · prototype

```
UnicodeString FormattedRelativeDateTime::toTempString(UErrorCode & status) const
```

Комментарий исходника

```
@copydoc FormattedValue::toTempString()
```

<a id="sym-1826372"></a>

## FormattedRelativeDateTime::appendTo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/reldatefmt.h, строка 300 · prototype

```
Appendable & FormattedRelativeDateTime::appendTo(Appendable & appendable,UErrorCode & status) const
```

Комментарий исходника

```
@copydoc FormattedValue::appendTo()
```

<a id="sym-1826373"></a>

## FormattedRelativeDateTime::nextPosition

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/reldatefmt.h, строка 303 · prototype

```
UBool FormattedRelativeDateTime::nextPosition(ConstrainedFieldPosition & cfpos,UErrorCode & status) const
```

Комментарий исходника

```
@copydoc FormattedValue::nextPosition()
```

<a id="sym-1826374"></a>

## FormattedRelativeDateTime::FormattedRelativeDateTime

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/reldatefmt.h, строка 308 · function

```
FormattedRelativeDateTime::FormattedRelativeDateTime(FormattedRelativeDateTimeData * results)
```

AST · строки 308–309

```
309 Инициализирует — : fData(results), fErrorCode(U_ZERO_ERROR)
309 Пустое тело функции.
```

<a id="sym-1826375"></a>

## FormattedRelativeDateTime::FormattedRelativeDateTime

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/reldatefmt.h, строка 310 · function

```
FormattedRelativeDateTime::FormattedRelativeDateTime(UErrorCode errorCode)
```

AST · строки 310–311

```
311 Инициализирует — : fData(nullptr), fErrorCode(errorCode)
311 Пустое тело функции.
```

<a id="sym-1826376"></a>

## RelativeDateTimeFormatter::RelativeDateTimeFormatter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/reldatefmt.h, строка 391 · prototype

```
RelativeDateTimeFormatter::RelativeDateTimeFormatter(UErrorCode & status)
```

Комментарий исходника

```
Create RelativeDateTimeFormatter with default locale.
@stable ICU 53
```

<a id="sym-1826377"></a>

## RelativeDateTimeFormatter::RelativeDateTimeFormatter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/reldatefmt.h, строка 397 · prototype

```
RelativeDateTimeFormatter::RelativeDateTimeFormatter(const Locale & locale,UErrorCode & status)
```

Комментарий исходника

```
Create RelativeDateTimeFormatter with given locale.
@stable ICU 53
```

<a id="sym-1826378"></a>

## RelativeDateTimeFormatter::RelativeDateTimeFormatter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/reldatefmt.h, строка 409 · prototype

```
RelativeDateTimeFormatter::RelativeDateTimeFormatter(const Locale & locale,NumberFormat * nfToAdopt,UErrorCode & status)
```

Комментарий исходника

```
Create RelativeDateTimeFormatter with given locale and NumberFormat.

@param locale the locale
@param nfToAdopt Constructed object takes ownership of this pointer.
  It is an error for caller to delete this pointer or change its
  contents after calling this constructor.
@param status Any error is returned here.
@stable ICU 53
```

<a id="sym-1826379"></a>

## RelativeDateTimeFormatter::RelativeDateTimeFormatter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/reldatefmt.h, строка 427 · prototype

```
RelativeDateTimeFormatter::RelativeDateTimeFormatter(const Locale & locale,NumberFormat * nfToAdopt,UDateRelativeDateTimeFormatterStyle style,UDisplayContext capitalizationContext,UErrorCode & status)
```

Комментарий исходника

```
Create RelativeDateTimeFormatter with given locale, NumberFormat,
and capitalization context.

@param locale the locale
@param nfToAdopt Constructed object takes ownership of this pointer.
  It is an error for caller to delete this pointer or change its
  contents after calling this constructor. Caller may pass NULL for
  this argument if they want default number format behavior.
@param style the format style. The UDAT_RELATIVE bit field has no effect.
@param capitalizationContext A value from UDisplayContext that pertains to
capitalization.
@param status Any error is returned here.
@stable ICU 54
```

<a id="sym-1826380"></a>

## RelativeDateTimeFormatter::RelativeDateTimeFormatter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/reldatefmt.h, строка 438 · prototype

```
RelativeDateTimeFormatter::RelativeDateTimeFormatter(const RelativeDateTimeFormatter & other)
```

Комментарий исходника

```
Copy constructor.
@stable ICU 53
```

<a id="sym-1826381"></a>

## RelativeDateTimeFormatter::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/reldatefmt.h, строка 444 · prototype

```
RelativeDateTimeFormatter & RelativeDateTimeFormatter::operator =(const RelativeDateTimeFormatter & other)
```

Комментарий исходника

```
Assignment operator.
@stable ICU 53
```

<a id="sym-1826382"></a>

## RelativeDateTimeFormatter::~RelativeDateTimeFormatter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/reldatefmt.h, строка 451 · prototype

```
RelativeDateTimeFormatter::~RelativeDateTimeFormatter()
```

Комментарий исходника

```
Destructor.
@stable ICU 53
```

<a id="sym-1826383"></a>

## RelativeDateTimeFormatter::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/reldatefmt.h, строка 472 · prototype

```
UnicodeString & RelativeDateTimeFormatter::format(double quantity,UDateDirection direction,UDateRelativeUnit unit,UnicodeString & appendTo,UErrorCode & status) const
```

Комментарий исходника

```
Formats a relative date with a quantity such as "in 5 days" or
"3 months ago"

This method returns a String. To get more information about the
formatting result, use formatToValue().

@param quantity The numerical amount e.g 5. This value is formatted
according to this object's NumberFormat object.
@param direction NEXT means a future relative date; LAST means a past
relative date. If direction is anything else, this method sets
status to U_ILLEGAL_ARGUMENT_ERROR.
@param unit the unit e.g day? month? year?
@param appendTo The string to which the formatted result will be
 appended
@param status ICU error code returned here.
@return appendTo
@stable ICU 53
```

<a id="sym-1826384"></a>

## RelativeDateTimeFormatter::formatToValue

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/reldatefmt.h, строка 497 · prototype

```
FormattedRelativeDateTime RelativeDateTimeFormatter::formatToValue(double quantity,UDateDirection direction,UDateRelativeUnit unit,UErrorCode & status) const
```

Комментарий исходника

```
Formats a relative date with a quantity such as "in 5 days" or
"3 months ago"

This method returns a FormattedRelativeDateTime, which exposes more
information than the String returned by format().

@param quantity The numerical amount e.g 5. This value is formatted
according to this object's NumberFormat object.
@param direction NEXT means a future relative date; LAST means a past
relative date. If direction is anything else, this method sets
status to U_ILLEGAL_ARGUMENT_ERROR.
@param unit the unit e.g day? month? year?
@param status ICU error code returned here.
@return The formatted relative datetime
@draft ICU 64
```

<a id="sym-1826385"></a>

## RelativeDateTimeFormatter::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/reldatefmt.h, строка 520 · prototype

```
UnicodeString & RelativeDateTimeFormatter::format(UDateDirection direction,UDateAbsoluteUnit unit,UnicodeString & appendTo,UErrorCode & status) const
```

Комментарий исходника

```
Formats a relative date without a quantity.

This method returns a String. To get more information about the
formatting result, use formatToValue().

@param direction NEXT, LAST, THIS, etc.
@param unit e.g SATURDAY, DAY, MONTH
@param appendTo The string to which the formatted result will be
 appended. If the value of direction is documented as not being fully
 supported in all locales then this method leaves appendTo unchanged if
 no format string is available.
@param status ICU error code returned here.
@return appendTo
@stable ICU 53
```

<a id="sym-1826386"></a>

## RelativeDateTimeFormatter::formatToValue

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/reldatefmt.h, строка 542 · prototype

```
FormattedRelativeDateTime RelativeDateTimeFormatter::formatToValue(UDateDirection direction,UDateAbsoluteUnit unit,UErrorCode & status) const
```

Комментарий исходника

```
Formats a relative date without a quantity.

This method returns a FormattedRelativeDateTime, which exposes more
information than the String returned by format().

If the string is not available in the requested locale, the return
value will be empty (calling toString will give an empty string).

@param direction NEXT, LAST, THIS, etc.
@param unit e.g SATURDAY, DAY, MONTH
@param status ICU error code returned here.
@return The formatted relative datetime
@draft ICU 64
```

<a id="sym-1826387"></a>

## RelativeDateTimeFormatter::formatNumeric

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/reldatefmt.h, строка 568 · prototype

```
UnicodeString & RelativeDateTimeFormatter::formatNumeric(double offset,URelativeDateTimeUnit unit,UnicodeString & appendTo,UErrorCode & status) const
```

Комментарий исходника

```
Format a combination of URelativeDateTimeUnit and numeric offset
using a numeric style, e.g. "1 week ago", "in 1 week",
"5 weeks ago", "in 5 weeks".

This method returns a String. To get more information about the
formatting result, use formatNumericToValue().

@param offset    The signed offset for the specified unit. This
                 will be formatted according to this object's
                 NumberFormat object.
@param unit      The unit to use when formatting the relative
                 date, e.g. UDAT_REL_UNIT_WEEK,
                 UDAT_REL_UNIT_FRIDAY.
@param appendTo  The string to which the formatted result will be
                 appended.
@param status    ICU error code returned here.
@return          appendTo
@stable ICU 57
```

<a id="sym-1826388"></a>

## RelativeDateTimeFormatter::formatNumericToValue

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/reldatefmt.h, строка 593 · prototype

```
FormattedRelativeDateTime RelativeDateTimeFormatter::formatNumericToValue(double offset,URelativeDateTimeUnit unit,UErrorCode & status) const
```

Комментарий исходника

```
Format a combination of URelativeDateTimeUnit and numeric offset
using a numeric style, e.g. "1 week ago", "in 1 week",
"5 weeks ago", "in 5 weeks".

This method returns a FormattedRelativeDateTime, which exposes more
information than the String returned by formatNumeric().

@param offset    The signed offset for the specified unit. This
                 will be formatted according to this object's
                 NumberFormat object.
@param unit      The unit to use when formatting the relative
                 date, e.g. UDAT_REL_UNIT_WEEK,
                 UDAT_REL_UNIT_FRIDAY.
@param status    ICU error code returned here.
@return          The formatted relative datetime
@draft ICU 64
```

<a id="sym-1826389"></a>

## RelativeDateTimeFormatter::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/reldatefmt.h, строка 619 · prototype

```
UnicodeString & RelativeDateTimeFormatter::format(double offset,URelativeDateTimeUnit unit,UnicodeString & appendTo,UErrorCode & status) const
```

Комментарий исходника

```
Format a combination of URelativeDateTimeUnit and numeric offset
using a text style if possible, e.g. "last week", "this week",
"next week", "yesterday", "tomorrow". Falls back to numeric
style if no appropriate text term is available for the specified
offset in the object's locale.

This method returns a String. To get more information about the
formatting result, use formatToValue().

@param offset    The signed offset for the specified unit.
@param unit      The unit to use when formatting the relative
                 date, e.g. UDAT_REL_UNIT_WEEK,
                 UDAT_REL_UNIT_FRIDAY.
@param appendTo  The string to which the formatted result will be
                 appended.
@param status    ICU error code returned here.
@return          appendTo
@stable ICU 57
```

<a id="sym-1826390"></a>

## RelativeDateTimeFormatter::formatToValue

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/reldatefmt.h, строка 644 · prototype

```
FormattedRelativeDateTime RelativeDateTimeFormatter::formatToValue(double offset,URelativeDateTimeUnit unit,UErrorCode & status) const
```

Комментарий исходника

```
Format a combination of URelativeDateTimeUnit and numeric offset
using a text style if possible, e.g. "last week", "this week",
"next week", "yesterday", "tomorrow". Falls back to numeric
style if no appropriate text term is available for the specified
offset in the object's locale.

This method returns a FormattedRelativeDateTime, which exposes more
information than the String returned by format().

@param offset    The signed offset for the specified unit.
@param unit      The unit to use when formatting the relative
                 date, e.g. UDAT_REL_UNIT_WEEK,
                 UDAT_REL_UNIT_FRIDAY.
@param status    ICU error code returned here.
@return          The formatted relative datetime
@draft ICU 64
```

<a id="sym-1826391"></a>

## RelativeDateTimeFormatter::combineDateAndTime

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/reldatefmt.h, строка 662 · prototype

```
UnicodeString & RelativeDateTimeFormatter::combineDateAndTime(const UnicodeString & relativeDateString,const UnicodeString & timeString,UnicodeString & appendTo,UErrorCode & status) const
```

Комментарий исходника

```
Combines a relative date string and a time string in this object's
locale. This is done with the same date-time separator used for the
default calendar in this locale.

@param relativeDateString the relative date, e.g 'yesterday'
@param timeString the time e.g '3:45'
@param appendTo concatenated date and time appended here
@param status ICU error code returned here.
@return appendTo
@stable ICU 53
```

<a id="sym-1826392"></a>

## RelativeDateTimeFormatter::getNumberFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/reldatefmt.h, строка 673 · prototype

```
const NumberFormat & RelativeDateTimeFormatter::getNumberFormat() const
```

Комментарий исходника

```
Returns the NumberFormat this object is using.

@stable ICU 53
```

<a id="sym-1826393"></a>

## RelativeDateTimeFormatter::getCapitalizationContext

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/reldatefmt.h, строка 680 · prototype

```
UDisplayContext RelativeDateTimeFormatter::getCapitalizationContext() const
```

Комментарий исходника

```
Returns the capitalization context.

@stable ICU 54
```

<a id="sym-1826394"></a>

## RelativeDateTimeFormatter::getFormatStyle

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/reldatefmt.h, строка 687 · prototype

```
UDateRelativeDateTimeFormatterStyle RelativeDateTimeFormatter::getFormatStyle() const
```

Комментарий исходника

```
Returns the format style.

@stable ICU 54
```

<a id="sym-1826395"></a>

## RelativeDateTimeFormatter::init

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/reldatefmt.h, строка 697 · prototype

```
void RelativeDateTimeFormatter::init(NumberFormat * nfToAdopt,BreakIterator * brkIter,UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826396"></a>

## RelativeDateTimeFormatter::adjustForContext

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/reldatefmt.h, строка 701 · prototype

```
UnicodeString & RelativeDateTimeFormatter::adjustForContext(UnicodeString &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826397"></a>

## RelativeDateTimeFormatter::checkNoAdjustForContext

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/reldatefmt.h, строка 702 · prototype

```
UBool RelativeDateTimeFormatter::checkNoAdjustForContext(UErrorCode & status) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826398"></a>

## RelativeDateTimeFormatter::doFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/reldatefmt.h, строка 705 · prototype

```
UnicodeString & RelativeDateTimeFormatter::doFormat(F callback,UnicodeString & appendTo,UErrorCode & status,Args...args) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826399"></a>

## RelativeDateTimeFormatter::doFormatToValue

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/reldatefmt.h, строка 713 · prototype

```
FormattedRelativeDateTime RelativeDateTimeFormatter::doFormatToValue(F callback,UErrorCode & status,Args...args) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826400"></a>

## RelativeDateTimeFormatter::formatImpl

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/reldatefmt.h, строка 719 · prototype

```
void RelativeDateTimeFormatter::formatImpl(double quantity,UDateDirection direction,UDateRelativeUnit unit,FormattedRelativeDateTimeData & output,UErrorCode & status) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826401"></a>

## RelativeDateTimeFormatter::formatAbsoluteImpl

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/reldatefmt.h, строка 725 · prototype

```
void RelativeDateTimeFormatter::formatAbsoluteImpl(UDateDirection direction,UDateAbsoluteUnit unit,FormattedRelativeDateTimeData & output,UErrorCode & status) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826402"></a>

## RelativeDateTimeFormatter::formatNumericImpl

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/reldatefmt.h, строка 730 · prototype

```
void RelativeDateTimeFormatter::formatNumericImpl(double offset,URelativeDateTimeUnit unit,FormattedRelativeDateTimeData & output,UErrorCode & status) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826403"></a>

## RelativeDateTimeFormatter::formatRelativeImpl

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/reldatefmt.h, строка 735 · prototype

```
void RelativeDateTimeFormatter::formatRelativeImpl(double offset,URelativeDateTimeUnit unit,FormattedRelativeDateTimeData & output,UErrorCode & status) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826404"></a>

## Replaceable::~Replaceable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rep.h, строка 80 · prototype

```
Replaceable::~Replaceable()
```

Комментарий исходника

```
Destructor.
@stable ICU 2.0
```

<a id="sym-1826405"></a>

## Replaceable::length

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rep.h, строка 87 · prototype

```
int32_t Replaceable::length() const
```

[Разбор связанной реализации](symbols-1827.md#sym-1826418)

Комментарий исходника

```
Returns the number of 16-bit code units in the text.
@return number of 16-bit code units in text
@stable ICU 1.8
```

<a id="sym-1826406"></a>

## Replaceable::charAt

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rep.h, строка 96 · prototype

```
char16_t Replaceable::charAt(int32_t offset) const
```

[Разбор связанной реализации](symbols-1827.md#sym-1826419)

Комментарий исходника

```
Returns the 16-bit code unit at the given offset into the text.
@param offset an integer between 0 and <code>length()</code>-1
inclusive
@return 16-bit code unit of text at given offset
@stable ICU 1.8
```

<a id="sym-1826407"></a>

## Replaceable::char32At

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rep.h, строка 110 · prototype

```
UChar32 Replaceable::char32At(int32_t offset) const
```

[Разбор связанной реализации](symbols-1827.md#sym-1826420)

Комментарий исходника

```
Returns the 32-bit code point at the given 16-bit offset into
the text.  This assumes the text is stored as 16-bit code units
with surrogate pairs intermixed.  If the offset of a leading or
trailing code unit of a surrogate pair is given, return the
code point of the surrogate pair.

@param offset an integer between 0 and <code>length()</code>-1
inclusive
@return 32-bit code point of text at given offset
@stable ICU 1.8
```

<a id="sym-1826408"></a>

## Replaceable::extractBetween

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rep.h, строка 122 · prototype

```
void Replaceable::extractBetween(int32_t start,int32_t limit,UnicodeString & target) const
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1826409"></a>

## Replaceable::handleReplaceBetween

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rep.h, строка 146 · prototype

```
void Replaceable::handleReplaceBetween(int32_t start,int32_t limit,const UnicodeString & text)
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1826410"></a>

## Replaceable::copy

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rep.h, строка 174 · prototype

```
void Replaceable::copy(int32_t start,int32_t limit,int32_t dest)
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1826411"></a>

## Replaceable::hasMetaData

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rep.h, строка 185 · prototype

```
UBool Replaceable::hasMetaData() const
```

Комментарий исходника

```
Returns true if this object contains metadata.  If a
Replaceable object has metadata, calls to the Replaceable API
must be made so as to preserve metadata.  If it does not, calls
to the Replaceable API may be optimized to improve performance.
The default implementation returns true.
@return true if this object contains metadata
@stable ICU 2.2
```

<a id="sym-1826412"></a>

## Replaceable::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rep.h, строка 202 · prototype

```
Replaceable * Replaceable::clone() const
```

Комментарий исходника

```
Clone this object, an instance of a subclass of Replaceable.
Clones can be used concurrently in multiple threads.
If a subclass does not implement clone(), or if an error occurs,
then NULL is returned.
The clone functions in all subclasses return a pointer to a Replaceable
because some compilers do not support covariant (same-as-this)
return types; cast to the appropriate subclass if necessary.
The caller must delete the clone.

@return a clone of this object

@see getDynamicClassID
@stable ICU 2.6
```

<a id="sym-1826413"></a>

## Replaceable::Replaceable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rep.h, строка 210 · prototype

```
Replaceable::Replaceable()
```

[Разбор связанной реализации](symbols-1827.md#sym-1826417)

Комментарий исходника

```
Default constructor.
@stable ICU 2.4
```

<a id="sym-1826414"></a>

## Replaceable::getLength

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rep.h, строка 227 · prototype

```
int32_t Replaceable::getLength() const
```

Явное объявление · строки 227–227

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1826415"></a>

## Replaceable::getCharAt

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rep.h, строка 233 · prototype

```
char16_t Replaceable::getCharAt(int32_t offset) const
```

Явное объявление · строки 233–233

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1826416"></a>

## Replaceable::getChar32At

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rep.h, строка 239 · prototype

```
UChar32 Replaceable::getChar32At(int32_t offset) const
```

Явное объявление · строки 239–239

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1826417"></a>

## Replaceable::Replaceable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rep.h, строка 242 · function

```
Replaceable::Replaceable()
```

AST · строки 242–242

```
242 Пустое тело функции.
```

<a id="sym-1826418"></a>

## Replaceable::length

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rep.h, строка 245 · function

```
int32_t Replaceable::length() const
```

Возвращает результат getLength без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–247

```
246 Возвращает getLength()
```

<a id="sym-1826419"></a>

## Replaceable::charAt

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rep.h, строка 250 · function

```
char16_t Replaceable::charAt(int32_t offset) const
```

Возвращает результат getCharAt с аргументами offset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–252

```
251 Возвращает getCharAt(offset)
```

<a id="sym-1826420"></a>

## Replaceable::char32At

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/rep.h, строка 255 · function

```
UChar32 Replaceable::char32At(int32_t offset) const
```

Возвращает результат getChar32At с аргументами offset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 255–257

```
256 Возвращает getChar32At(offset)
```

<a id="sym-1826421"></a>

## ResourceBundle::ResourceBundle

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/resbund.h, строка 108 · prototype

```
ResourceBundle::ResourceBundle(const UnicodeString & packageName,const Locale & locale,UErrorCode & err)
```

Комментарий исходника

```
Constructor

@param packageName   The packageName and locale together point to an ICU udata object, 
                     as defined by <code> udata_open( packageName, "res", locale, err) </code> 
                     or equivalent.  Typically, packageName will refer to a (.dat) file, or to
                     a package registered with udata_setAppData(). Using a full file or directory
                     pathname for packageName is deprecated.
@param locale  This is the locale this resource bundle is for. To get resources
               for the French locale, for example, you would create a
               ResourceBundle passing Locale::FRENCH for the "locale" parameter,
               and all subsequent calls to that resource bundle will return
               resources that pertain to the French locale. If the caller doesn't
               pass a locale parameter, the default locale for the system (as
               returned by Locale::getDefault()) will be used.
@param err     The Error Code.
The UErrorCode& err parameter is used to return status information to the user. To
check whether the construction succeeded or not, you should check the value of
U_SUCCESS(err). If you wish more detailed information, you can check for
informational error results which still indicate success. U_USING_FALLBACK_WARNING
indicates that a fall back locale was used. For example, 'de_CH' was requested,
but nothing was found there, so 'de' was used. U_USING_DEFAULT_WARNING indicates that
the default locale data was used; neither the requested locale nor any of its
fall back locales could be found.
@stable ICU 2.0
```

<a id="sym-1826422"></a>

## ResourceBundle::ResourceBundle

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/resbund.h, строка 123 · prototype

```
ResourceBundle::ResourceBundle(const UnicodeString & packageName,UErrorCode & err)
```

Комментарий исходника

```
Construct a resource bundle for the default bundle in the specified package.

@param packageName   The packageName and locale together point to an ICU udata object, 
                     as defined by <code> udata_open( packageName, "res", locale, err) </code> 
                     or equivalent.  Typically, packageName will refer to a (.dat) file, or to
                     a package registered with udata_setAppData(). Using a full file or directory
                     pathname for packageName is deprecated.
@param err A UErrorCode value
@stable ICU 2.0
```

<a id="sym-1826423"></a>

## ResourceBundle::ResourceBundle

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/resbund.h, строка 132 · prototype

```
ResourceBundle::ResourceBundle(UErrorCode & err)
```

Комментарий исходника

```
Construct a resource bundle for the ICU default bundle.

@param err A UErrorCode value
@stable ICU 2.0
```

<a id="sym-1826424"></a>

## ResourceBundle::ResourceBundle

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/resbund.h, строка 148 · prototype

```
ResourceBundle::ResourceBundle(const char * packageName,const Locale & locale,UErrorCode & err)
```

Комментарий исходника

```
Standard constructor, constructs a resource bundle for the locale-specific
bundle in the specified package.

@param packageName   The packageName and locale together point to an ICU udata object, 
                     as defined by <code> udata_open( packageName, "res", locale, err) </code> 
                     or equivalent.  Typically, packageName will refer to a (.dat) file, or to
                     a package registered with udata_setAppData(). Using a full file or directory
                     pathname for packageName is deprecated.
                     NULL is used to refer to ICU data.
@param locale The locale for which to open a resource bundle.
@param err A UErrorCode value
@stable ICU 2.0
```

<a id="sym-1826425"></a>

## ResourceBundle::ResourceBundle

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/resbund.h, строка 158 · prototype

```
ResourceBundle::ResourceBundle(const ResourceBundle & original)
```

Комментарий исходника

```
Copy constructor.

@param original The resource bundle to copy.
@stable ICU 2.0
```

<a id="sym-1826426"></a>

## ResourceBundle::ResourceBundle

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/resbund.h, строка 169 · prototype

```
ResourceBundle::ResourceBundle(UResourceBundle * res,UErrorCode & status)
```

Комментарий исходника

```
Constructor from a C UResourceBundle. The resource bundle is
copied and not adopted. ures_close will still need to be used on the
original resource bundle.

@param res A pointer to the C resource bundle.
@param status A UErrorCode value.
@stable ICU 2.0
```

<a id="sym-1826427"></a>

## ResourceBundle::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/resbund.h, строка 179 · prototype

```
ResourceBundle & ResourceBundle::operator =(const ResourceBundle & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826428"></a>

## ResourceBundle::~ResourceBundle

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/resbund.h, строка 184 · prototype

```
ResourceBundle::~ResourceBundle()
```

Комментарий исходника

```
Destructor.
@stable ICU 2.0
```

<a id="sym-1826429"></a>

## ResourceBundle::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/resbund.h, строка 197 · prototype

```
ResourceBundle * ResourceBundle::clone() const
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

<a id="sym-1826430"></a>

## ResourceBundle::getSize

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/resbund.h, строка 210 · prototype

```
int32_t ResourceBundle::getSize(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826431"></a>

## ResourceBundle::getString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/resbund.h, строка 223 · prototype

```
UnicodeString ResourceBundle::getString(UErrorCode & status) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826432"></a>

## ResourceBundle::getBinary

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/resbund.h, строка 238 · prototype

```
const uint8_t * ResourceBundle::getBinary(int32_t & len,UErrorCode & status) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826433"></a>

## ResourceBundle::getIntVector

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/resbund.h, строка 253 · prototype

```
const int32_t * ResourceBundle::getIntVector(int32_t & len,UErrorCode & status) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826434"></a>

## ResourceBundle::getUInt

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/resbund.h, строка 267 · prototype

```
uint32_t ResourceBundle::getUInt(UErrorCode & status) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826435"></a>

## ResourceBundle::getInt

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/resbund.h, строка 281 · prototype

```
int32_t ResourceBundle::getInt(UErrorCode & status) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826436"></a>

## ResourceBundle::hasNext

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/resbund.h, строка 290 · prototype

```
UBool ResourceBundle::hasNext(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826437"></a>

## ResourceBundle::resetIterator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/resbund.h, строка 298 · prototype

```
void ResourceBundle::resetIterator(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826438"></a>

## ResourceBundle::getKey

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/resbund.h, строка 308 · prototype

```
const char * ResourceBundle::getKey(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826439"></a>

## ResourceBundle::getName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/resbund.h, строка 318 · prototype

```
const char * ResourceBundle::getName(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826440"></a>

## ResourceBundle::getType

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/resbund.h, строка 328 · prototype

```
UResType ResourceBundle::getType(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826441"></a>

## ResourceBundle::getNext

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/resbund.h, строка 338 · prototype

```
ResourceBundle ResourceBundle::getNext(UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826442"></a>

## ResourceBundle::getNextString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/resbund.h, строка 349 · prototype

```
UnicodeString ResourceBundle::getNextString(UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826443"></a>

## ResourceBundle::getNextString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/resbund.h, строка 361 · prototype

```
UnicodeString ResourceBundle::getNextString(const char ** key,UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826444"></a>

## ResourceBundle::get

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/resbund.h, строка 373 · prototype

```
ResourceBundle ResourceBundle::get(int32_t index,UErrorCode & status) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826445"></a>

## ResourceBundle::getStringEx

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/resbund.h, строка 385 · prototype

```
UnicodeString ResourceBundle::getStringEx(int32_t index,UErrorCode & status) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826446"></a>

## ResourceBundle::get

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/resbund.h, строка 398 · prototype

```
ResourceBundle ResourceBundle::get(const char * key,UErrorCode & status) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826447"></a>

## ResourceBundle::getStringEx

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/resbund.h, строка 411 · prototype

```
UnicodeString ResourceBundle::getStringEx(const char * key,UErrorCode & status) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826448"></a>

## ResourceBundle::getVersionNumber

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/resbund.h, строка 425 · prototype

```
const char * ResourceBundle::getVersionNumber(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826449"></a>

## ResourceBundle::getVersion

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/resbund.h, строка 436 · prototype

```
void ResourceBundle::getVersion(UVersionInfo versionInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826450"></a>

## ResourceBundle::getLocale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/resbund.h, строка 446 · prototype

```
const Locale & ResourceBundle::getLocale(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826451"></a>

## ResourceBundle::getLocale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/resbund.h, строка 460 · prototype

```
const Locale ResourceBundle::getLocale(ULocDataLocaleType type,UErrorCode & status) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826452"></a>

## ResourceBundle::getWithFallback

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/resbund.h, строка 467 · prototype

```
ResourceBundle ResourceBundle::getWithFallback(const char * key,UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826453"></a>

## ResourceBundle::getDynamicClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/resbund.h, строка 474 · prototype

```
UClassID ResourceBundle::getDynamicClassID() const
```

Комментарий исходника

```
ICU "poor man's RTTI", returns a UClassID for the actual class.

@stable ICU 2.2
```

<a id="sym-1826454"></a>

## ResourceBundle::getStaticClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/resbund.h, строка 481 · prototype

```
UClassID U_EXPORT2 ResourceBundle::getStaticClassID()
```

Комментарий исходника

```
ICU "poor man's RTTI", returns a UClassID for this class.

@stable ICU 2.2
```

<a id="sym-1826455"></a>

## ResourceBundle::ResourceBundle

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/resbund.h, строка 484 · prototype

```
ResourceBundle::ResourceBundle()
```

Вхождение вызова · строки 484–484

```
484 В теле другой функции вызывается ResourceBundle(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1826456"></a>

## ResourceBundle::constructForLocale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/resbund.h, строка 487 · prototype

```
void ResourceBundle::constructForLocale(const UnicodeString & path,const Locale & locale,UErrorCode & error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826457"></a>

## StringCharacterIterator::StringCharacterIterator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/schriter.h, строка 54 · prototype

```
StringCharacterIterator::StringCharacterIterator(const UnicodeString & textStr)
```

Комментарий исходника

```
Create an iterator over the UnicodeString referred to by "textStr".
The UnicodeString object is copied.
The iteration range is the whole string, and the starting position is 0.
@param textStr The unicode string used to create an iterator
@stable ICU 2.0
```

<a id="sym-1826458"></a>

## StringCharacterIterator::StringCharacterIterator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/schriter.h, строка 65 · prototype

```
StringCharacterIterator::StringCharacterIterator(const UnicodeString & textStr,int32_t textPos)
```

Комментарий исходника

```
Create an iterator over the UnicodeString referred to by "textStr".
The iteration range is the whole string, and the starting
position is specified by "textPos".  If "textPos" is outside the valid
iteration range, the behavior of this object is undefined.
@param textStr The unicode string used to create an iterator
@param textPos The starting position of the iteration
@stable ICU 2.0
```

<a id="sym-1826459"></a>

## StringCharacterIterator::StringCharacterIterator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/schriter.h, строка 84 · prototype

```
StringCharacterIterator::StringCharacterIterator(const UnicodeString & textStr,int32_t textBegin,int32_t textEnd,int32_t textPos)
```

Комментарий исходника

```
Create an iterator over the UnicodeString referred to by "textStr".
The UnicodeString object is copied.
The iteration range begins with the code unit specified by
"textBegin" and ends with the code unit BEFORE the code unit specified
by "textEnd".  The starting position is specified by "textPos".  If
"textBegin" and "textEnd" don't form a valid range on "text" (i.e.,
textBegin >= textEnd or either is negative or greater than text.size()),
or "textPos" is outside the range defined by "textBegin" and "textEnd",
the behavior of this iterator is undefined.
@param textStr    The unicode string used to create the StringCharacterIterator
@param textBegin  The begin position of the iteration range
@param textEnd    The end position of the iteration range
@param textPos    The starting position of the iteration
@stable ICU 2.0
```

<a id="sym-1826460"></a>

## StringCharacterIterator::StringCharacterIterator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/schriter.h, строка 97 · prototype

```
StringCharacterIterator::StringCharacterIterator(const StringCharacterIterator & that)
```

Комментарий исходника

```
Copy constructor.  The new iterator iterates over the same range
of the same string as "that", and its initial position is the
same as "that"'s current position.
The UnicodeString object in "that" is copied.
@param that The StringCharacterIterator to be copied
@stable ICU 2.0
```

<a id="sym-1826461"></a>

## StringCharacterIterator::~StringCharacterIterator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/schriter.h, строка 103 · prototype

```
StringCharacterIterator::~StringCharacterIterator()
```

Комментарий исходника

```
Destructor.
@stable ICU 2.0
```

<a id="sym-1826462"></a>

## StringCharacterIterator::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/schriter.h, строка 114 · prototype

```
StringCharacterIterator & StringCharacterIterator::operator =(const StringCharacterIterator & that)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826463"></a>

## StringCharacterIterator::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/schriter.h, строка 124 · prototype

```
UBool StringCharacterIterator::operator ==(const ForwardCharacterIterator & that) const
```

Комментарий исходника

```
Returns true if the iterators iterate over the same range of the
same string and are pointing at the same character.
@param that The ForwardCharacterIterator to be compared for equality
@return true if the iterators iterate over the same range of the
same string and are pointing at the same character.
@stable ICU 2.0
```

<a id="sym-1826464"></a>

## StringCharacterIterator::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/schriter.h, строка 133 · prototype

```
CharacterIterator * StringCharacterIterator::clone(void) const
```

Комментарий исходника

```
Returns a new StringCharacterIterator referring to the same
character in the same range of the same string as this one.  The
caller must delete the new iterator.
@return the newly cloned object.
@stable ICU 2.0
```

<a id="sym-1826465"></a>

## StringCharacterIterator::setText

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/schriter.h, строка 140 · prototype

```
void StringCharacterIterator::setText(const UnicodeString & newText)
```

Комментарий исходника

```
Sets the iterator to iterate over the provided string.
@param newText The string to be iterated over
@stable ICU 2.0
```

<a id="sym-1826466"></a>

## StringCharacterIterator::getText

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/schriter.h, строка 149 · prototype

```
void StringCharacterIterator::getText(UnicodeString & result)
```

Комментарий исходника

```
Copies the UnicodeString under iteration into the UnicodeString
referred to by "result".  Even if this iterator iterates across
only a part of this string, the whole string is copied.
@param result Receives a copy of the text under iteration.
@stable ICU 2.0
```

<a id="sym-1826467"></a>

## StringCharacterIterator::getDynamicClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/schriter.h, строка 156 · prototype

```
UClassID StringCharacterIterator::getDynamicClassID(void) const
```

Комментарий исходника

```
Return a class ID for this object (not really public)
@return a class ID for this object.
@stable ICU 2.0
```

<a id="sym-1826468"></a>

## StringCharacterIterator::getStaticClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/schriter.h, строка 163 · prototype

```
UClassID U_EXPORT2 StringCharacterIterator::getStaticClassID(void)
```

Комментарий исходника

```
Return a class ID for this class (not really public)
@return a class ID for this class
@stable ICU 2.0
```

<a id="sym-1826469"></a>

## StringCharacterIterator::StringCharacterIterator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/schriter.h, строка 170 · prototype

```
StringCharacterIterator::StringCharacterIterator()
```

Комментарий исходника

```
Default constructor, iteration over empty string.
@stable ICU 2.0
```

<a id="sym-1826470"></a>

## StringCharacterIterator::setText

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/schriter.h, строка 178 · prototype

```
void StringCharacterIterator::setText(const char16_t * newText,int32_t newTextLength)
```

Комментарий исходника

```
Sets the iterator to iterate over the provided string.
@param newText The string to be iterated over
@param newTextLength The length of the String
@stable ICU 2.0
```

<a id="sym-1826471"></a>

## ScientificNumberFormatter::createSuperscriptInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/scientificnumberformatter.h, строка 63 · prototype

```
ScientificNumberFormatter * ScientificNumberFormatter::createSuperscriptInstance(DecimalFormat * fmtToAdopt,UErrorCode & status)
```

Комментарий исходника

```
Creates a ScientificNumberFormatter instance that uses
superscript characters for exponents.
@param fmtToAdopt The DecimalFormat which must be configured for
  scientific notation.
@param status error returned here.
@return The new ScientificNumberFormatter instance.

@stable ICU 55
```

<a id="sym-1826472"></a>

## ScientificNumberFormatter::createSuperscriptInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/scientificnumberformatter.h, строка 75 · prototype

```
ScientificNumberFormatter * ScientificNumberFormatter::createSuperscriptInstance(const Locale & locale,UErrorCode & status)
```

Комментарий исходника

```
Creates a ScientificNumberFormatter instance that uses
superscript characters for exponents for this locale.
@param locale The locale
@param status error returned here.
@return The ScientificNumberFormatter instance.

@stable ICU 55
```

<a id="sym-1826473"></a>

## ScientificNumberFormatter::createMarkupInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/scientificnumberformatter.h, строка 91 · prototype

```
ScientificNumberFormatter * ScientificNumberFormatter::createMarkupInstance(DecimalFormat * fmtToAdopt,const UnicodeString & beginMarkup,const UnicodeString & endMarkup,UErrorCode & status)
```

Комментарий исходника

```
Creates a ScientificNumberFormatter instance that uses
markup for exponents.
@param fmtToAdopt The DecimalFormat which must be configured for
  scientific notation.
@param beginMarkup the markup to start superscript.
@param endMarkup the markup to end superscript.
@param status error returned here.
@return The new ScientificNumberFormatter instance.

@stable ICU 55
```

<a id="sym-1826474"></a>

## ScientificNumberFormatter::createMarkupInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/scientificnumberformatter.h, строка 108 · prototype

```
ScientificNumberFormatter * ScientificNumberFormatter::createMarkupInstance(const Locale & locale,const UnicodeString & beginMarkup,const UnicodeString & endMarkup,UErrorCode & status)
```

Комментарий исходника

```
Creates a ScientificNumberFormatter instance that uses
markup for exponents for this locale.
@param locale The locale
@param beginMarkup the markup to start superscript.
@param endMarkup the markup to end superscript.
@param status error returned here.
@return The ScientificNumberFormatter instance.

@stable ICU 55
```

<a id="sym-1826475"></a>

## ScientificNumberFormatter::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/scientificnumberformatter.h, строка 119 · function

```
ScientificNumberFormatter * ScientificNumberFormatter::clone() const
```

AST · строки 119–121

```
120 Возвращает new ScientificNumberFormatter(*this)
```

<a id="sym-1826476"></a>

## ScientificNumberFormatter::~ScientificNumberFormatter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/scientificnumberformatter.h, строка 127 · prototype

```
ScientificNumberFormatter::~ScientificNumberFormatter()
```

Комментарий исходника

```
Destructor.
@stable ICU 55
```

<a id="sym-1826477"></a>

## ScientificNumberFormatter::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/scientificnumberformatter.h, строка 139 · prototype

```
UnicodeString & ScientificNumberFormatter::format(const Formattable & number,UnicodeString & appendTo,UErrorCode & status) const
```

Комментарий исходника

```
Formats a number into user friendly scientific notation.

@param number the number to format.
@param appendTo formatted string appended here.
@param status any error returned here.
@return appendTo

@stable ICU 55
```

<a id="sym-1826478"></a>

## ScientificNumberFormatter::Style::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/scientificnumberformatter.h, строка 146 · prototype

```
Style * ScientificNumberFormatter::Style::clone() const
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1826479"></a>

## ScientificNumberFormatter::Style::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/scientificnumberformatter.h, строка 148 · prototype

```
UnicodeString & ScientificNumberFormatter::Style::format(const UnicodeString & original,FieldPositionIterator & fpi,const UnicodeString & preExponent,UnicodeString & appendTo,UErrorCode & status) const
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1826480"></a>

## ScientificNumberFormatter::SuperscriptStyle::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/scientificnumberformatter.h, строка 160 · prototype

```
Style * ScientificNumberFormatter::SuperscriptStyle::clone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826481"></a>

## ScientificNumberFormatter::SuperscriptStyle::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/scientificnumberformatter.h, строка 162 · prototype

```
UnicodeString & ScientificNumberFormatter::SuperscriptStyle::format(const UnicodeString & original,FieldPositionIterator & fpi,const UnicodeString & preExponent,UnicodeString & appendTo,UErrorCode & status) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826482"></a>

## ScientificNumberFormatter::MarkupStyle::MarkupStyle

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/scientificnumberformatter.h, строка 172 · function

```
ScientificNumberFormatter::MarkupStyle::MarkupStyle(const UnicodeString & beginMarkup,const UnicodeString & endMarkup)
```

AST · строки 172–177

```
175 Инициализирует — : Style(), fBeginMarkup(beginMarkup), fEndMarkup(endMarkup)
177 Пустое тело функции.
```

<a id="sym-1826483"></a>

## ScientificNumberFormatter::MarkupStyle::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/scientificnumberformatter.h, строка 178 · prototype

```
Style * ScientificNumberFormatter::MarkupStyle::clone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826484"></a>

## ScientificNumberFormatter::MarkupStyle::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/scientificnumberformatter.h, строка 180 · prototype

```
UnicodeString & ScientificNumberFormatter::MarkupStyle::format(const UnicodeString & original,FieldPositionIterator & fpi,const UnicodeString & preExponent,UnicodeString & appendTo,UErrorCode & status) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826485"></a>

## ScientificNumberFormatter::ScientificNumberFormatter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/scientificnumberformatter.h, строка 191 · prototype

```
ScientificNumberFormatter::ScientificNumberFormatter(DecimalFormat * fmtToAdopt,Style * styleToAdopt,UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826486"></a>

## ScientificNumberFormatter::ScientificNumberFormatter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/scientificnumberformatter.h, строка 196 · prototype

```
ScientificNumberFormatter::ScientificNumberFormatter(const ScientificNumberFormatter & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826487"></a>

## ScientificNumberFormatter::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/scientificnumberformatter.h, строка 197 · prototype

```
ScientificNumberFormatter & ScientificNumberFormatter::operator =(const ScientificNumberFormatter &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826488"></a>

## ScientificNumberFormatter::getPreExponent

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/scientificnumberformatter.h, строка 199 · prototype

```
void ScientificNumberFormatter::getPreExponent(const DecimalFormatSymbols & dfs,UnicodeString & preExponent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826489"></a>

## ScientificNumberFormatter::createInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/scientificnumberformatter.h, строка 202 · prototype

```
ScientificNumberFormatter * ScientificNumberFormatter::createInstance(DecimalFormat * fmtToAdopt,Style * styleToAdopt,UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826490"></a>

## SearchIterator::SearchIterator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/search.h, строка 93 · prototype

```
SearchIterator::SearchIterator(const SearchIterator & other)
```

Комментарий исходника

```
Copy constructor that creates a SearchIterator instance with the same 
behavior, and iterating over the same text. 
@param other the SearchIterator instance to be copied.
@stable ICU 2.0
```

<a id="sym-1826491"></a>

## SearchIterator::~SearchIterator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/search.h, строка 99 · prototype

```
SearchIterator::~SearchIterator()
```

Комментарий исходника

```
Destructor. Cleans up the search iterator data struct.
@stable ICU 2.0
```

<a id="sym-1826492"></a>

## SearchIterator::setOffset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/search.h, строка 116 · prototype

```
void SearchIterator::setOffset(int32_t position,UErrorCode & status)
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1826493"></a>

## SearchIterator::getOffset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/search.h, строка 126 · prototype

```
int32_t SearchIterator::getOffset(void) const
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1826494"></a>

## SearchIterator::setAttribute

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/search.h, строка 137 · prototype

```
void SearchIterator::setAttribute(USearchAttribute attribute,USearchAttributeValue value,UErrorCode & status)
```

Комментарий исходника

```
Sets the text searching attributes located in the enum 
USearchAttribute with values from the enum USearchAttributeValue.
USEARCH_DEFAULT can be used for all attributes for resetting.
@param attribute text attribute (enum USearchAttribute) to be set
@param value text attribute value
@param status for errors if it occurs
@stable ICU 2.0
```

<a id="sym-1826495"></a>

## SearchIterator::getAttribute

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/search.h, строка 147 · prototype

```
USearchAttributeValue SearchIterator::getAttribute(USearchAttribute attribute) const
```

Комментарий исходника

```
Gets the text searching attributes
@param attribute text attribute (enum USearchAttribute) to be retrieve
@return text attribute value
@stable ICU 2.0
```

<a id="sym-1826496"></a>

## SearchIterator::getMatchedStart

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/search.h, строка 165 · prototype

```
int32_t SearchIterator::getMatchedStart(void) const
```

Комментарий исходника

```
Returns the index to the match in the text string that was searched.
This call returns a valid result only after a successful call to 
<tt>first</tt>, <tt>next</tt>, <tt>previous</tt>, or <tt>last</tt>.
Just after construction, or after a searching method returns 
<tt>USEARCH_DONE</tt>, this method will return <tt>USEARCH_DONE</tt>.
<p>
Use getMatchedLength to get the matched string length.
@return index of a substring within the text string that is being 
        searched.
@see #first
@see #next
@see #previous
@see #last
@stable ICU 2.0
```

<a id="sym-1826497"></a>

## SearchIterator::getMatchedLength

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/search.h, строка 181 · prototype

```
int32_t SearchIterator::getMatchedLength(void) const
```

Комментарий исходника

```
Returns the length of text in the string which matches the search 
pattern. This call returns a valid result only after a successful call 
to <tt>first</tt>, <tt>next</tt>, <tt>previous</tt>, or <tt>last</tt>.
Just after construction, or after a searching method returns 
<tt>USEARCH_DONE</tt>, this method will return 0.
@return The length of the match in the target text, or 0 if there
        is no match currently.
@see #first
@see #next
@see #previous
@see #last
@stable ICU 2.0
```

<a id="sym-1826498"></a>

## SearchIterator::getMatchedText

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/search.h, строка 197 · prototype

```
void SearchIterator::getMatchedText(UnicodeString & result) const
```

Комментарий исходника

```
Returns the text that was matched by the most recent call to 
<tt>first</tt>, <tt>next</tt>, <tt>previous</tt>, or <tt>last</tt>.
If the iterator is not pointing at a valid match (e.g. just after 
construction or after <tt>USEARCH_DONE</tt> has been returned, 
returns an empty string. 
@param result stores the matched string or an empty string if a match
       is not found.
@see #first
@see #next
@see #previous
@see #last
@stable ICU 2.0
```

<a id="sym-1826499"></a>

## SearchIterator::setBreakIterator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/search.h, строка 214 · prototype

```
void SearchIterator::setBreakIterator(BreakIterator * breakiter,UErrorCode & status)
```

Комментарий исходника

```
Set the BreakIterator that will be used to restrict the points
at which matches are detected. The user is responsible for deleting 
the breakiterator.
@param breakiter A BreakIterator that will be used to restrict the 
               points at which matches are detected. If a match is 
               found, but the match's start or end index is not a 
               boundary as determined by the <tt>BreakIterator</tt>, 
               the match will be rejected and another will be searched 
               for. If this parameter is <tt>NULL</tt>, no break
               detection is attempted.
@param status for errors if it occurs
@see BreakIterator
@stable ICU 2.0
```

<a id="sym-1826500"></a>

## SearchIterator::getBreakIterator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/search.h, строка 226 · prototype

```
const BreakIterator * SearchIterator::getBreakIterator(void) const
```

Комментарий исходника

```
Returns the BreakIterator that is used to restrict the points at 
which matches are detected.  This will be the same object that was 
passed to the constructor or to <tt>setBreakIterator</tt>.
Note that <tt>NULL</tt> is a legal value; it means that break
detection should not be attempted.
@return BreakIterator used to restrict matchings.
@see #setBreakIterator
@stable ICU 2.0
```

<a id="sym-1826501"></a>

## SearchIterator::setText

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/search.h, строка 238 · prototype

```
void SearchIterator::setText(const UnicodeString & text,UErrorCode & status)
```

Комментарий исходника

```
Set the string text to be searched. Text iteration will hence begin at 
the start of the text string. This method is useful if you want to 
re-use an iterator to search for the same pattern within a different 
body of text. The user is responsible for deleting the text.
@param text string to be searched.
@param status for errors. If the text length is 0, 
       an U_ILLEGAL_ARGUMENT_ERROR is returned.
@stable ICU 2.0
```

<a id="sym-1826502"></a>

## SearchIterator::setText

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/search.h, строка 255 · prototype

```
void SearchIterator::setText(CharacterIterator & text,UErrorCode & status)
```

Комментарий исходника

```
Set the string text to be searched. Text iteration will hence begin at 
the start of the text string. This method is useful if you want to 
re-use an iterator to search for the same pattern within a different 
body of text.
<p>
Note: No parsing of the text within the <tt>CharacterIterator</tt> 
will be done during searching for this version. The block of text 
in <tt>CharacterIterator</tt> will be used as it is.
The user is responsible for deleting the text.
@param text string iterator to be searched.
@param status for errors if any. If the text length is 0 then an 
       U_ILLEGAL_ARGUMENT_ERROR is returned.
@stable ICU 2.0
```

<a id="sym-1826503"></a>

## SearchIterator::getText

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/search.h, строка 262 · prototype

```
const UnicodeString & SearchIterator::getText(void) const
```

Комментарий исходника

```
Return the string text to be searched.
@return text string to be searched.
@stable ICU 2.0
```

<a id="sym-1826504"></a>

## SearchIterator::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/search.h, строка 274 · prototype

```
UBool SearchIterator::operator ==(const SearchIterator & that) const
```

Комментарий исходника

```
Equality operator. 
@param that SearchIterator instance to be compared.
@return TRUE if both BreakIterators are of the same class, have the 
        same behavior, terates over the same text and have the same
        attributes. FALSE otherwise.
@stable ICU 2.0
```

<a id="sym-1826505"></a>

## SearchIterator::operator !=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/search.h, строка 282 · prototype

```
UBool SearchIterator::operator !=(const SearchIterator & that) const
```

[Разбор связанной реализации](symbols-1827.md#sym-1826523)

Комментарий исходника

```
Not-equal operator. 
@param that SearchIterator instance to be compared.
@return FALSE if operator== returns TRUE, and vice versa.
@stable ICU 2.0
```

<a id="sym-1826506"></a>

## SearchIterator::safeClone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/search.h, строка 293 · prototype

```
SearchIterator * SearchIterator::safeClone(void) const
```

Явное объявление · строки 293–293

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1826507"></a>

## SearchIterator::first

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/search.h, строка 308 · prototype

```
int32_t SearchIterator::first(UErrorCode & status)
```

Комментарий исходника

```
Returns the first index at which the string text matches the search 
pattern. The iterator is adjusted so that its current index (as 
returned by <tt>getOffset</tt>) is the match position if one 
was found.
If a match is not found, <tt>USEARCH_DONE</tt> will be returned and
the iterator will be adjusted to the index USEARCH_DONE
@param  status for errors if it occurs
@return The character index of the first match, or 
        <tt>USEARCH_DONE</tt> if there are no matches.
@see #getOffset
@stable ICU 2.0
```

<a id="sym-1826508"></a>

## SearchIterator::following

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/search.h, строка 327 · prototype

```
int32_t SearchIterator::following(int32_t position,UErrorCode & status)
```

Комментарий исходника

```
Returns the first index equal or greater than <tt>position</tt> at which the 
string text matches the search pattern. The iterator is adjusted so 
that its current index (as returned by <tt>getOffset</tt>) is the 
match position if one was found.
If a match is not found, <tt>USEARCH_DONE</tt> will be returned and the
iterator will be adjusted to the index <tt>USEARCH_DONE</tt>.
@param  position where search if to start from. If position is less
            than or greater than the text range for searching, 
         an U_INDEX_OUTOFBOUNDS_ERROR will be returned
@param  status for errors if it occurs
@return The character index of the first match following 
        <tt>position</tt>, or <tt>USEARCH_DONE</tt> if there are no 
        matches.
@see #getOffset
@stable ICU 2.0
```

<a id="sym-1826509"></a>

## SearchIterator::last

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/search.h, строка 342 · prototype

```
int32_t SearchIterator::last(UErrorCode & status)
```

Комментарий исходника

```
Returns the last index in the target text at which it matches the 
search pattern. The iterator is adjusted so that its current index 
(as returned by <tt>getOffset</tt>) is the match position if one was 
found.
If a match is not found, <tt>USEARCH_DONE</tt> will be returned and
the iterator will be adjusted to the index USEARCH_DONE.
@param  status for errors if it occurs
@return The index of the first match, or <tt>USEARCH_DONE</tt> if 
        there are no matches.
@see #getOffset
@stable ICU 2.0
```

<a id="sym-1826510"></a>

## SearchIterator::preceding

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/search.h, строка 367 · prototype

```
int32_t SearchIterator::preceding(int32_t position,UErrorCode & status)
```

Комментарий исходника

```
Returns the first index less than <tt>position</tt> at which the string 
text matches the search pattern. The iterator is adjusted so that its 
current index (as returned by <tt>getOffset</tt>) is the match 
position if one was found. If a match is not found, 
<tt>USEARCH_DONE</tt> will be returned and the iterator will be 
adjusted to the index USEARCH_DONE
<p>
When <tt>USEARCH_OVERLAP</tt> option is off, the last index of the
result match is always less than <tt>position</tt>.
When <tt>USERARCH_OVERLAP</tt> is on, the result match may span across
<tt>position</tt>.

@param  position where search is to start from. If position is less
            than or greater than the text range for searching, 
         an U_INDEX_OUTOFBOUNDS_ERROR will be returned
@param  status for errors if it occurs
@return The character index of the first match preceding 
        <tt>position</tt>, or <tt>USEARCH_DONE</tt> if there are 
        no matches.
@see #getOffset
@stable ICU 2.0
```

<a id="sym-1826511"></a>

## SearchIterator::next

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/search.h, строка 383 · prototype

```
int32_t SearchIterator::next(UErrorCode & status)
```

Комментарий исходника

```
Returns the index of the next point at which the text matches the
search pattern, starting from the current position
The iterator is adjusted so that its current index (as returned by 
<tt>getOffset</tt>) is the match position if one was found.
If a match is not found, <tt>USEARCH_DONE</tt> will be returned and
the iterator will be adjusted to a position after the end of the text 
string.
@param  status for errors if it occurs
@return The index of the next match after the current position,
         or <tt>USEARCH_DONE</tt> if there are no more matches.
@see #getOffset
@stable ICU 2.0
```

<a id="sym-1826512"></a>

## SearchIterator::previous

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/search.h, строка 398 · prototype

```
int32_t SearchIterator::previous(UErrorCode & status)
```

Комментарий исходника

```
Returns the index of the previous point at which the string text 
matches the search pattern, starting at the current position.
The iterator is adjusted so that its current index (as returned by 
<tt>getOffset</tt>) is the match position if one was found.
If a match is not found, <tt>USEARCH_DONE</tt> will be returned and
the iterator will be adjusted to the index USEARCH_DONE
@param  status for errors if it occurs
@return The index of the previous match before the current position,
         or <tt>USEARCH_DONE</tt> if there are no more matches.
@see #getOffset
@stable ICU 2.0
```

<a id="sym-1826513"></a>

## SearchIterator::reset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/search.h, строка 408 · prototype

```
void SearchIterator::reset()
```

Комментарий исходника

```
Resets the iteration.
Search will begin at the start of the text string if a forward 
iteration is initiated before a backwards iteration. Otherwise if a 
backwards iteration is initiated before a forwards iteration, the 
search will begin at the end of the text string.    
@stable ICU 2.0
```

<a id="sym-1826514"></a>

## SearchIterator::SearchIterator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/search.h, строка 442 · prototype

```
SearchIterator::SearchIterator()
```

Комментарий исходника

```
Default constructor.
Initializes data to the default values.
@stable ICU 2.0
```

<a id="sym-1826515"></a>

## SearchIterator::SearchIterator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/search.h, строка 459 · prototype

```
SearchIterator::SearchIterator(const UnicodeString & text,BreakIterator * breakiter=NULL)
```

Комментарий исходника

```
Constructor for use by subclasses.
@param text The target text to be searched.
@param breakiter A {@link BreakIterator} that is used to restrict the 
               points at which matches are detected. If 
               <tt>handleNext</tt> or <tt>handlePrev</tt> finds a 
               match, but the match's start or end index is not a 
               boundary as determined by the <tt>BreakIterator</tt>, 
               the match is rejected and <tt>handleNext</tt> or 
               <tt>handlePrev</tt> is called again. If this parameter 
               is <tt>NULL</tt>, no break detection is attempted.  
@see #handleNext
@see #handlePrev
@stable ICU 2.0
```

<a id="sym-1826516"></a>

## SearchIterator::SearchIterator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/search.h, строка 481 · prototype

```
SearchIterator::SearchIterator(CharacterIterator & text,BreakIterator * breakiter=NULL)
```

Комментарий исходника

```
Constructor for use by subclasses.
<p>
Note: No parsing of the text within the <tt>CharacterIterator</tt> 
will be done during searching for this version. The block of text 
in <tt>CharacterIterator</tt> will be used as it is.
@param text The target text to be searched.
@param breakiter A {@link BreakIterator} that is used to restrict the 
               points at which matches are detected. If 
               <tt>handleNext</tt> or <tt>handlePrev</tt> finds a 
               match, but the match's start or end index is not a 
               boundary as determined by the <tt>BreakIterator</tt>, 
               the match is rejected and <tt>handleNext</tt> or 
               <tt>handlePrev</tt> is called again. If this parameter 
               is <tt>NULL</tt>, no break detection is attempted.
@see #handleNext
@see #handlePrev
@stable ICU 2.0
```

<a id="sym-1826517"></a>

## SearchIterator::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/search.h, строка 491 · prototype

```
SearchIterator & SearchIterator::operator =(const SearchIterator & that)
```

Комментарий исходника

```
Assignment operator. Sets this iterator to have the same behavior,
and iterate over the same text, as the one passed in.
@param that instance to be copied.
@stable ICU 2.0
```

<a id="sym-1826518"></a>

## SearchIterator::handleNext

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/search.h, строка 512 · prototype

```
int32_t SearchIterator::handleNext(int32_t position,UErrorCode & status)
```

Явное объявление · строки 512–512

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1826519"></a>

## SearchIterator::handlePrev

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/search.h, строка 534 · prototype

```
int32_t SearchIterator::handlePrev(int32_t position,UErrorCode & status)
```

Явное объявление · строки 534–534

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1826520"></a>

## SearchIterator::setMatchLength

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/search.h, строка 547 · prototype

```
void SearchIterator::setMatchLength(int32_t length)
```

Комментарий исходника

```
Sets the length of the currently matched string in the text string to
be searched.
Subclasses' <tt>handleNext</tt> and <tt>handlePrev</tt>
methods should call this when they find a match in the target text.
@param length length of the matched text.
@see #handleNext
@see #handlePrev
@stable ICU 2.0
```

<a id="sym-1826521"></a>

## SearchIterator::setMatchStart

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/search.h, строка 559 · prototype

```
void SearchIterator::setMatchStart(int32_t position)
```

Комментарий исходника

```
Sets the offset of the currently matched string in the text string to
be searched.
Subclasses' <tt>handleNext</tt> and <tt>handlePrev</tt>
methods should call this when they find a match in the target text.
@param position start offset of the matched text.
@see #handleNext
@see #handlePrev
@stable ICU 2.0
```

<a id="sym-1826522"></a>

## SearchIterator::setMatchNotFound

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/search.h, строка 565 · prototype

```
void SearchIterator::setMatchNotFound()
```

Комментарий исходника

```
sets match not found 
@stable ICU 2.0
```

<a id="sym-1826523"></a>

## SearchIterator::operator !=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/search.h, строка 568 · function

```
UBool SearchIterator::operator !=(const SearchIterator & that) const
```

AST · строки 568–571

```
570 Возвращает !operator==(that)
```

<a id="sym-1826524"></a>

## SelectFormat::SelectFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/selfmt.h, строка 196 · prototype

```
SelectFormat::SelectFormat(const UnicodeString & pattern,UErrorCode & status)
```

Комментарий исходника

```
Creates a new <code>SelectFormat</code> for a given pattern string.
@param  pattern the pattern for this <code>SelectFormat</code>.
                errors are returned to status if the pattern is invalid.
@param status   output param set to success/failure code on exit, which
                must not indicate a failure before the function call.
@stable ICU 4.4
```

<a id="sym-1826525"></a>

## SelectFormat::SelectFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/selfmt.h, строка 202 · prototype

```
SelectFormat::SelectFormat(const SelectFormat & other)
```

Комментарий исходника

```
copy constructor.
@stable ICU 4.4
```

<a id="sym-1826526"></a>

## SelectFormat::~SelectFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/selfmt.h, строка 208 · prototype

```
SelectFormat::~SelectFormat()
```

Комментарий исходника

```
Destructor.
@stable ICU 4.4
```

<a id="sym-1826527"></a>

## SelectFormat::applyPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/selfmt.h, строка 221 · prototype

```
void SelectFormat::applyPattern(const UnicodeString & pattern,UErrorCode & status)
```

Комментарий исходника

```
Sets the pattern used by this select format.
for the keyword rules.
Patterns and their interpretation are specified in the class description.

@param pattern the pattern for this select format
               errors are returned to status if the pattern is invalid.
@param status  output param set to success/failure code on exit, which
               must not indicate a failure before the function call.
@stable ICU 4.4
```

<a id="sym-1826528"></a>

## SelectFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/selfmt.h, строка 239 · prototype

```
UnicodeString & SelectFormat::format(const UnicodeString & keyword,UnicodeString & appendTo,FieldPosition & pos,UErrorCode & status) const
```

Комментарий исходника

```
Selects the phrase for  the given keyword

@param keyword  The keyword that is used to select an alternative.
@param appendTo output parameter to receive result.
                result is appended to existing contents.
@param pos      On input: an alignment field, if desired.
                On output: the offsets of the alignment field.
@param status  output param set to success/failure code on exit, which
                must not indicate a failure before the function call.
@return         Reference to 'appendTo' parameter.
@stable ICU 4.4
```

<a id="sym-1826529"></a>

## SelectFormat::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/selfmt.h, строка 250 · prototype

```
SelectFormat & SelectFormat::operator =(const SelectFormat & other)
```

Комментарий исходника

```
Assignment operator

@param other    the SelectFormat object to copy from.
@stable ICU 4.4
```

<a id="sym-1826530"></a>

## SelectFormat::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/selfmt.h, строка 259 · prototype

```
UBool SelectFormat::operator ==(const Format & other) const
```

Комментарий исходника

```
Return true if another object is semantically equal to this one.

@param other    the SelectFormat object to be compared with.
@return         true if other is semantically equal to this.
@stable ICU 4.4
```

<a id="sym-1826531"></a>

## SelectFormat::operator !=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/selfmt.h, строка 268 · prototype

```
UBool SelectFormat::operator !=(const Format & other) const
```

Комментарий исходника

```
Return true if another object is semantically unequal to this one.

@param other    the SelectFormat object to be compared with.
@return         true if other is semantically unequal to this.
@stable ICU 4.4
```

<a id="sym-1826532"></a>

## SelectFormat::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/selfmt.h, строка 275 · prototype

```
Format * SelectFormat::clone(void) const
```

Комментарий исходника

```
Clones this Format object polymorphically.  The caller owns the
result and should delete it when done.
@stable ICU 4.4
```

<a id="sym-1826533"></a>

## SelectFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/selfmt.h, строка 292 · prototype

```
UnicodeString & SelectFormat::format(const Formattable & obj,UnicodeString & appendTo,FieldPosition & pos,UErrorCode & status) const
```

Комментарий исходника

```
Format an object to produce a string.
This method handles keyword strings.
If the Formattable object is not a <code>UnicodeString</code>,
then it returns a failing UErrorCode.

@param obj       A keyword string that is used to select an alternative.
@param appendTo  output parameter to receive result.
                 Result is appended to existing contents.
@param pos       On input: an alignment field, if desired.
                 On output: the offsets of the alignment field.
@param status    output param filled with success/failure status.
@return          Reference to 'appendTo' parameter.
@stable ICU 4.4
```

<a id="sym-1826534"></a>

## SelectFormat::toPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/selfmt.h, строка 305 · prototype

```
UnicodeString & SelectFormat::toPattern(UnicodeString & appendTo)
```

Комментарий исходника

```
Returns the pattern from applyPattern() or constructor.

@param  appendTo  output parameter to receive result.
                 Result is appended to existing contents.
@return the UnicodeString with inserted pattern.
@stable ICU 4.4
```

<a id="sym-1826535"></a>

## SelectFormat::parseObject

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/selfmt.h, строка 329 · prototype

```
void SelectFormat::parseObject(const UnicodeString & source,Formattable & result,ParsePosition & parse_pos) const
```

Комментарий исходника

```
This method is not yet supported by <code>SelectFormat</code>.
<P>
Before calling, set parse_pos.index to the offset you want to start
parsing at in the source. After calling, parse_pos.index is the end of
the text you parsed. If error occurs, index is unchanged.
<P>
When parsing, leading whitespace is discarded (with a successful parse),
while trailing whitespace is left as is.
<P>
See Format::parseObject() for more.

@param source     The string to be parsed into an object.
@param result     Formattable to be set to the parse result.
    If parse fails, return contents are undefined.
@param parse_pos The position to start parsing at. Upon return
    this param is set to the position after the
    last character successfully parsed. If the
    source is not parsed successfully, this param
    will remain unchanged.
@stable ICU 4.4
```

<a id="sym-1826536"></a>

## SelectFormat::getStaticClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/selfmt.h, строка 337 · prototype

```
UClassID U_EXPORT2 SelectFormat::getStaticClassID(void)
```

Комментарий исходника

```
ICU "poor man's RTTI", returns a UClassID for this class.
@stable ICU 4.4
```

<a id="sym-1826537"></a>

## SelectFormat::getDynamicClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/selfmt.h, строка 343 · prototype

```
UClassID SelectFormat::getDynamicClassID() const
```

Комментарий исходника

```
ICU "poor man's RTTI", returns a UClassID for the actual class.
@stable ICU 4.4
```

<a id="sym-1826538"></a>

## SelectFormat::SelectFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/selfmt.h, строка 348 · prototype

```
SelectFormat::SelectFormat()
```

Вхождение вызова · строки 348–348

```
348 В теле другой функции вызывается SelectFormat(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1826539"></a>

## SelectFormat::findSubMessage

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/selfmt.h, строка 358 · prototype

```
int32_t SelectFormat::findSubMessage(const MessagePattern & pattern,int32_t partIndex,const UnicodeString & keyword,UErrorCode & ec)
```

Комментарий исходника

```
Finds the SelectFormat sub-message for the given keyword, or the "other" sub-message.
@param pattern A MessagePattern.
@param partIndex the index of the first SelectFormat argument style part.
@param keyword a keyword to be matched to one of the SelectFormat argument's keywords.
@param ec Error code.
@return the sub-message start part index.
```

<a id="sym-1826540"></a>

## U_FINAL::SimpleFormatter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpleformatter.h, строка 65 · function

```
U_FINAL::SimpleFormatter()
```

AST · строки 65–65

```
65 Инициализирует — : compiledPattern((char16_t)0)
65 Пустое тело функции.
```

<a id="sym-1826541"></a>

## U_FINAL::SimpleFormatter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpleformatter.h, строка 76 · function

```
U_FINAL::SimpleFormatter(const UnicodeString & pattern,UErrorCode & errorCode)
```

Передаёт управление applyPattern с аргументами pattern, errorCode. Сам вызов записан как отдельная инструкция.

AST · строки 76–78

```
77 Вызывает applyPattern(pattern, errorCode)
```

<a id="sym-1826542"></a>

## U_FINAL::SimpleFormatter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpleformatter.h, строка 94 · function

```
U_FINAL::SimpleFormatter(const UnicodeString & pattern,int32_t min,int32_t max,UErrorCode & errorCode)
```

Передаёт управление applyPatternMinMaxArguments с аргументами pattern, min, max, errorCode. Сам вызов записан как отдельная инструкция.

AST · строки 94–97

```
96 Вызывает applyPatternMinMaxArguments(pattern, min, max, errorCode)
```

<a id="sym-1826543"></a>

## U_FINAL::SimpleFormatter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpleformatter.h, строка 103 · function

```
U_FINAL::SimpleFormatter(const SimpleFormatter & other)
```

AST · строки 103–104

```
104 Инициализирует — : compiledPattern(other.compiledPattern)
104 Пустое тело функции.
```

<a id="sym-1826544"></a>

## U_FINAL::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpleformatter.h, строка 110 · prototype

```
SimpleFormatter & U_FINAL::operator =(const SimpleFormatter & other)
```

Комментарий исходника

```
Assignment operator.
@stable ICU 57
```

<a id="sym-1826545"></a>

## U_FINAL::~SimpleFormatter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpleformatter.h, строка 116 · prototype

```
U_FINAL::~SimpleFormatter()
```

Комментарий исходника

```
Destructor.
@stable ICU 57
```

<a id="sym-1826546"></a>

## U_FINAL::applyPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpleformatter.h, строка 128 · function

```
UBool U_FINAL::applyPattern(const UnicodeString & pattern,UErrorCode & errorCode)
```

Возвращает результат applyPatternMinMaxArguments с аргументами pattern, 0, INT32_MAX, errorCode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–130

```
129 Возвращает applyPatternMinMaxArguments(pattern, 0, INT32_MAX, errorCode)
```

<a id="sym-1826547"></a>

## U_FINAL::applyPatternMinMaxArguments

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpleformatter.h, строка 147 · prototype

```
UBool U_FINAL::applyPatternMinMaxArguments(const UnicodeString & pattern,int32_t min,int32_t max,UErrorCode & errorCode)
```

Комментарий исходника

```
Changes this object according to the new pattern.
The number of arguments checked against the given limits is the
highest argument number plus one, not the number of occurrences of arguments.

@param pattern The pattern string.
@param min The pattern must have at least this many arguments.
@param max The pattern must have at most this many arguments.
@param errorCode ICU error code in/out parameter.
                 Must fulfill U_SUCCESS before the function call.
                 Set to U_ILLEGAL_ARGUMENT_ERROR for bad argument syntax and
                 too few or too many arguments.
@return TRUE if U_SUCCESS(errorCode).
@stable ICU 57
```

<a id="sym-1826548"></a>

## U_FINAL::getArgumentLimit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpleformatter.h, строка 154 · function

```
int32_t U_FINAL::getArgumentLimit() const
```

AST · строки 154–156

```
155 Возвращает getArgumentLimit(compiledPattern.getBuffer(), compiledPattern.length())
```

<a id="sym-1826549"></a>

## U_FINAL::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpleformatter.h, строка 170 · prototype

```
UnicodeString & U_FINAL::format(const UnicodeString & value0,UnicodeString & appendTo,UErrorCode & errorCode) const
```

Комментарий исходника

```
Formats the given value, appending to the appendTo builder.
The argument value must not be the same object as appendTo.
getArgumentLimit() must be at most 1.

@param value0 Value for argument {0}.
@param appendTo Gets the formatted pattern and value appended.
@param errorCode ICU error code in/out parameter.
                 Must fulfill U_SUCCESS before the function call.
@return appendTo
@stable ICU 57
```

<a id="sym-1826550"></a>

## U_FINAL::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpleformatter.h, строка 187 · prototype

```
UnicodeString & U_FINAL::format(const UnicodeString & value0,const UnicodeString & value1,UnicodeString & appendTo,UErrorCode & errorCode) const
```

Комментарий исходника

```
Formats the given values, appending to the appendTo builder.
An argument value must not be the same object as appendTo.
getArgumentLimit() must be at most 2.

@param value0 Value for argument {0}.
@param value1 Value for argument {1}.
@param appendTo Gets the formatted pattern and values appended.
@param errorCode ICU error code in/out parameter.
                 Must fulfill U_SUCCESS before the function call.
@return appendTo
@stable ICU 57
```

<a id="sym-1826551"></a>

## U_FINAL::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpleformatter.h, строка 206 · prototype

```
UnicodeString & U_FINAL::format(const UnicodeString & value0,const UnicodeString & value1,const UnicodeString & value2,UnicodeString & appendTo,UErrorCode & errorCode) const
```

Комментарий исходника

```
Formats the given values, appending to the appendTo builder.
An argument value must not be the same object as appendTo.
getArgumentLimit() must be at most 3.

@param value0 Value for argument {0}.
@param value1 Value for argument {1}.
@param value2 Value for argument {2}.
@param appendTo Gets the formatted pattern and values appended.
@param errorCode ICU error code in/out parameter.
                 Must fulfill U_SUCCESS before the function call.
@return appendTo
@stable ICU 57
```

<a id="sym-1826552"></a>

## U_FINAL::formatAndAppend

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpleformatter.h, строка 231 · prototype

```
UnicodeString & U_FINAL::formatAndAppend(const UnicodeString * const * values,int32_t valuesLength,UnicodeString & appendTo,int32_t * offsets,int32_t offsetsLength,UErrorCode & errorCode) const
```

Комментарий исходника

```
Formats the given values, appending to the appendTo string.

@param values The argument values.
              An argument value must not be the same object as appendTo.
              Can be NULL if valuesLength==getArgumentLimit()==0.
@param valuesLength The length of the values array.
                    Must be at least getArgumentLimit().
@param appendTo Gets the formatted pattern and values appended.
@param offsets offsets[i] receives the offset of where
               values[i] replaced pattern argument {i}.
               Can be shorter or longer than values. Can be NULL if offsetsLength==0.
               If there is no {i} in the pattern, then offsets[i] is set to -1.
@param offsetsLength The length of the offsets array.
@param errorCode ICU error code in/out parameter.
                 Must fulfill U_SUCCESS before the function call.
@return appendTo
@stable ICU 57
```

<a id="sym-1826553"></a>

## U_FINAL::formatAndReplace

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpleformatter.h, строка 257 · prototype

```
UnicodeString & U_FINAL::formatAndReplace(const UnicodeString * const * values,int32_t valuesLength,UnicodeString & result,int32_t * offsets,int32_t offsetsLength,UErrorCode & errorCode) const
```

Комментарий исходника

```
Formats the given values, replacing the contents of the result string.
May optimize by actually appending to the result if it is the same object
as the value corresponding to the initial argument in the pattern.

@param values The argument values.
              An argument value may be the same object as result.
              Can be NULL if valuesLength==getArgumentLimit()==0.
@param valuesLength The length of the values array.
                    Must be at least getArgumentLimit().
@param result Gets its contents replaced by the formatted pattern and values.
@param offsets offsets[i] receives the offset of where
               values[i] replaced pattern argument {i}.
               Can be shorter or longer than values. Can be NULL if offsetsLength==0.
               If there is no {i} in the pattern, then offsets[i] is set to -1.
@param offsetsLength The length of the offsets array.
@param errorCode ICU error code in/out parameter.
                 Must fulfill U_SUCCESS before the function call.
@return result
@stable ICU 57
```

<a id="sym-1826554"></a>

## U_FINAL::getTextWithNoArguments

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpleformatter.h, строка 267 · function

```
UnicodeString U_FINAL::getTextWithNoArguments() const
```

AST · строки 267–273

```
268 Возвращает getTextWithNoArguments( compiledPattern.getBuffer(), compiledPattern.length(), nullptr, 0)
```

<a id="sym-1826555"></a>

## U_FINAL::getTextWithNoArguments

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpleformatter.h, строка 291 · function

```
UnicodeString U_FINAL::getTextWithNoArguments(int32_t * offsets,int32_t offsetsLength) const
```

AST · строки 291–297

```
292 Возвращает getTextWithNoArguments( compiledPattern.getBuffer(), compiledPattern.length(), offsets, offsetsLength)
```

<a id="sym-1826556"></a>

## U_FINAL::getArgumentLimit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpleformatter.h, строка 312 · function

```
int32_t U_FINAL::getArgumentLimit(const char16_t * compiledPattern,int32_t compiledPatternLength)
```

AST · строки 312–315

```
314 Возвращает compiledPatternLength == 0 ? 0 : compiledPattern[0]
```

<a id="sym-1826557"></a>

## U_FINAL::getTextWithNoArguments

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpleformatter.h, строка 317 · prototype

```
UnicodeString U_FINAL::getTextWithNoArguments(const char16_t * compiledPattern,int32_t compiledPatternLength,int32_t * offsets,int32_t offsetsLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826558"></a>

## U_FINAL::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpleformatter.h, строка 323 · prototype

```
UnicodeString & U_FINAL::format(const char16_t * compiledPattern,int32_t compiledPatternLength,const UnicodeString * const * values,UnicodeString & result,const UnicodeString * resultCopy,UBool forbidResultAsValue,int32_t * offsets,int32_t offsetsLength,UErrorCode & errorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826559"></a>

## SimpleTimeZone::SimpleTimeZone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpletz.h, строка 88 · prototype

```
SimpleTimeZone::SimpleTimeZone(const SimpleTimeZone & source)
```

Комментарий исходника

```
Copy constructor
@param source the object to be copied.
@stable ICU 2.0
```

<a id="sym-1826560"></a>

## SimpleTimeZone::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpletz.h, строка 95 · prototype

```
SimpleTimeZone & SimpleTimeZone::operator =(const SimpleTimeZone & right)
```

Комментарий исходника

```
Default assignment operator
@param right    the object to be copied.
@stable ICU 2.0
```

<a id="sym-1826561"></a>

## SimpleTimeZone::~SimpleTimeZone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpletz.h, строка 101 · prototype

```
SimpleTimeZone::~SimpleTimeZone()
```

Комментарий исходника

```
Destructor
@stable ICU 2.0
```

<a id="sym-1826562"></a>

## SimpleTimeZone::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpletz.h, строка 112 · prototype

```
UBool SimpleTimeZone::operator ==(const TimeZone & that) const
```

Комментарий исходника

```
Returns true if the two TimeZone objects are equal; that is, they have
the same ID, raw GMT offset, and DST rules.

@param that  The SimpleTimeZone object to be compared with.
@return      True if the given time zone is equal to this time zone; false
             otherwise.
@stable ICU 2.0
```

<a id="sym-1826563"></a>

## SimpleTimeZone::SimpleTimeZone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpletz.h, строка 125 · prototype

```
SimpleTimeZone::SimpleTimeZone(int32_t rawOffsetGMT,const UnicodeString & ID)
```

Комментарий исходника

```
Constructs a SimpleTimeZone with the given raw GMT offset and time zone ID,
and which doesn't observe daylight savings time.  Normally you should use
TimeZone::createInstance() to create a TimeZone instead of creating a
SimpleTimeZone directly with this constructor.

@param rawOffsetGMT  The given base time zone offset to GMT.
@param ID         The timezone ID which is obtained from
                  TimeZone.getAvailableIDs.
@stable ICU 2.0
```

<a id="sym-1826564"></a>

## SimpleTimeZone::SimpleTimeZone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpletz.h, строка 162 · prototype

```
SimpleTimeZone::SimpleTimeZone(int32_t rawOffsetGMT,const UnicodeString & ID,int8_t savingsStartMonth,int8_t savingsStartDayOfWeekInMonth,int8_t savingsStartDayOfWeek,int32_t savingsStartTime,int8_t savingsEndMonth,int8_t savingsEndDayOfWeekInMonth,int8_t savingsEndDayOfWeek,int32_t savingsEndTime,UErrorCode & status)
```

Комментарий исходника

```
Construct a SimpleTimeZone with the given raw GMT offset, time zone ID,
and times to start and end daylight savings time. To create a TimeZone that
doesn't observe daylight savings time, don't use this constructor; use
SimpleTimeZone(rawOffset, ID) instead. Normally, you should use
TimeZone.createInstance() to create a TimeZone instead of creating a
SimpleTimeZone directly with this constructor.
<P>
Various types of daylight-savings time rules can be specfied by using different
values for startDay and startDayOfWeek and endDay and endDayOfWeek.  For a
complete explanation of how these parameters work, see the documentation for
setStartRule().

@param rawOffsetGMT      The new SimpleTimeZone's raw GMT offset
@param ID                The new SimpleTimeZone's time zone ID.
@param savingsStartMonth The daylight savings starting month. Month is
                         0-based. eg, 0 for January.
@param savingsStartDayOfWeekInMonth   The daylight savings starting
                         day-of-week-in-month. See setStartRule() for a
                         complete explanation.
@param savingsStartDayOfWeek The daylight savings starting day-of-week.
                         See setStartRule() for a complete explanation.
@param savingsStartTime  The daylight savings starting time, expressed as the
                         number of milliseconds after midnight.
@param savingsEndMonth   The daylight savings ending month. Month is
                         0-based. eg, 0 for January.
@param savingsEndDayOfWeekInMonth     The daylight savings ending day-of-week-in-month.
                         See setStartRule() for a complete explanation.
@param savingsEndDayOfWeek The daylight savings ending day-of-week.
                         See setStartRule() for a complete explanation.
@param savingsEndTime    The daylight savings ending time, expressed as the
                         number of milliseconds after midnight.
@param status            An UErrorCode to receive the status.
@stable ICU 2.0
```

<a id="sym-1826565"></a>

## SimpleTimeZone::SimpleTimeZone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpletz.h, строка 205 · prototype

```
SimpleTimeZone::SimpleTimeZone(int32_t rawOffsetGMT,const UnicodeString & ID,int8_t savingsStartMonth,int8_t savingsStartDayOfWeekInMonth,int8_t savingsStartDayOfWeek,int32_t savingsStartTime,int8_t savingsEndMonth,int8_t savingsEndDayOfWeekInMonth,int8_t savingsEndDayOfWeek,int32_t savingsEndTime,int32_t savingsDST,UErrorCode & status)
```

Комментарий исходника

```
Construct a SimpleTimeZone with the given raw GMT offset, time zone ID,
and times to start and end daylight savings time. To create a TimeZone that
doesn't observe daylight savings time, don't use this constructor; use
SimpleTimeZone(rawOffset, ID) instead. Normally, you should use
TimeZone.createInstance() to create a TimeZone instead of creating a
SimpleTimeZone directly with this constructor.
<P>
Various types of daylight-savings time rules can be specfied by using different
values for startDay and startDayOfWeek and endDay and endDayOfWeek.  For a
complete explanation of how these parameters work, see the documentation for
setStartRule().

@param rawOffsetGMT      The new SimpleTimeZone's raw GMT offset
@param ID                The new SimpleTimeZone's time zone ID.
@param savingsStartMonth The daylight savings starting month. Month is
                         0-based. eg, 0 for January.
@param savingsStartDayOfWeekInMonth   The daylight savings starting
                         day-of-week-in-month. See setStartRule() for a
                         complete explanation.
@param savingsStartDayOfWeek The daylight savings starting day-of-week.
                         See setStartRule() for a complete explanation.
@param savingsStartTime  The daylight savings starting time, expressed as the
                         number of milliseconds after midnight.
@param savingsEndMonth   The daylight savings ending month. Month is
                         0-based. eg, 0 for January.
@param savingsEndDayOfWeekInMonth     The daylight savings ending day-of-week-in-month.
                         See setStartRule() for a complete explanation.
@param savingsEndDayOfWeek The daylight savings ending day-of-week.
                         See setStartRule() for a complete explanation.
@param savingsEndTime    The daylight savings ending time, expressed as the
                         number of milliseconds after midnight.
@param savingsDST        The number of milliseconds added to standard time
                         to get DST time. Default is one hour.
@param status            An UErrorCode to receive the status.
@stable ICU 2.0
```

<a id="sym-1826566"></a>

## SimpleTimeZone::SimpleTimeZone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpletz.h, строка 253 · prototype

```
SimpleTimeZone::SimpleTimeZone(int32_t rawOffsetGMT,const UnicodeString & ID,int8_t savingsStartMonth,int8_t savingsStartDayOfWeekInMonth,int8_t savingsStartDayOfWeek,int32_t savingsStartTime,TimeMode savingsStartTimeMode,int8_t savingsEndMonth,int8_t savingsEndDayOfWeekInMonth,int8_t savingsEndDayOfWeek,int32_t savingsEndTime,TimeMode savingsEndTimeMode,int32_t savingsDST,UErrorCode & status)
```

Комментарий исходника

```
Construct a SimpleTimeZone with the given raw GMT offset, time zone ID,
and times to start and end daylight savings time. To create a TimeZone that
doesn't observe daylight savings time, don't use this constructor; use
SimpleTimeZone(rawOffset, ID) instead. Normally, you should use
TimeZone.createInstance() to create a TimeZone instead of creating a
SimpleTimeZone directly with this constructor.
<P>
Various types of daylight-savings time rules can be specfied by using different
values for startDay and startDayOfWeek and endDay and endDayOfWeek.  For a
complete explanation of how these parameters work, see the documentation for
setStartRule().

@param rawOffsetGMT      The new SimpleTimeZone's raw GMT offset
@param ID                The new SimpleTimeZone's time zone ID.
@param savingsStartMonth The daylight savings starting month. Month is
                         0-based. eg, 0 for January.
@param savingsStartDayOfWeekInMonth   The daylight savings starting
                         day-of-week-in-month. See setStartRule() for a
                         complete explanation.
@param savingsStartDayOfWeek The daylight savings starting day-of-week.
                         See setStartRule() for a complete explanation.
@param savingsStartTime  The daylight savings starting time, expressed as the
                         number of milliseconds after midnight.
@param savingsStartTimeMode Whether the start time is local wall time, local
                         standard time, or UTC time. Default is local wall time.
@param savingsEndMonth   The daylight savings ending month. Month is
                         0-based. eg, 0 for January.
@param savingsEndDayOfWeekInMonth     The daylight savings ending day-of-week-in-month.
                         See setStartRule() for a complete explanation.
@param savingsEndDayOfWeek The daylight savings ending day-of-week.
                         See setStartRule() for a complete explanation.
@param savingsEndTime    The daylight savings ending time, expressed as the
                         number of milliseconds after midnight.
@param savingsEndTimeMode Whether the end time is local wall time, local
                         standard time, or UTC time. Default is local wall time.
@param savingsDST        The number of milliseconds added to standard time
                         to get DST time. Default is one hour.
@param status            An UErrorCode to receive the status.
@stable ICU 2.0
```

<a id="sym-1826567"></a>

## SimpleTimeZone::setStartYear

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpletz.h, строка 269 · prototype

```
void SimpleTimeZone::setStartYear(int32_t year)
```

Комментарий исходника

```
Sets the daylight savings starting year, that is, the year this time zone began
observing its specified daylight savings time rules.  The time zone is considered
not to observe daylight savings time prior to that year; SimpleTimeZone doesn't
support historical daylight-savings-time rules.
@param year the daylight savings starting year.
@stable ICU 2.0
```

<a id="sym-1826568"></a>

## SimpleTimeZone::setStartRule

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpletz.h, строка 313 · prototype

```
void SimpleTimeZone::setStartRule(int32_t month,int32_t dayOfWeekInMonth,int32_t dayOfWeek,int32_t time,UErrorCode & status)
```

[Разбор связанной реализации](symbols-1827.md#sym-1826609)

Комментарий исходника

```
Sets the daylight savings starting rule. For example, in the U.S., Daylight Savings
Time starts at the second Sunday in March, at 2 AM in standard time.
Therefore, you can set the start rule by calling:
setStartRule(UCAL_MARCH, 2, UCAL_SUNDAY, 2*60*60*1000);
The dayOfWeekInMonth and dayOfWeek parameters together specify how to calculate
the exact starting date.  Their exact meaning depend on their respective signs,
allowing various types of rules to be constructed, as follows:
<ul>
  <li>If both dayOfWeekInMonth and dayOfWeek are positive, they specify the
      day of week in the month (e.g., (2, WEDNESDAY) is the second Wednesday
      of the month).</li>
  <li>If dayOfWeek is positive and dayOfWeekInMonth is negative, they specify
      the day of week in the month counting backward from the end of the month.
      (e.g., (-1, MONDAY) is the last Monday in the month)</li>
  <li>If dayOfWeek is zero and dayOfWeekInMonth is positive, dayOfWeekInMonth
      specifies the day of the month, regardless of what day of the week it is.
      (e.g., (10, 0) is the tenth day of the month)</li>
  <li>If dayOfWeek is zero and dayOfWeekInMonth is negative, dayOfWeekInMonth
      specifies the day of the month counting backward from the end of the
      month, regardless of what day of the week it is (e.g., (-2, 0) is the
      next-to-last day of the month).</li>
  <li>If dayOfWeek is negative and dayOfWeekInMonth is positive, they specify the
      first specified day of the week on or after the specfied day of the month.
      (e.g., (15, -SUNDAY) is the first Sunday after the 15th of the month
      [or the 15th itself if the 15th is a Sunday].)</li>
  <li>If dayOfWeek and DayOfWeekInMonth are both negative, they specify the
      last specified day of the week on or before the specified day of the month.
      (e.g., (-20, -TUESDAY) is the last Tuesday before the 20th of the month
      [or the 20th itself if the 20th is a Tuesday].)</li>
</ul>
@param month the daylight savings starting month. Month is 0-based.
eg, 0 for January.
@param dayOfWeekInMonth the daylight savings starting
day-of-week-in-month. Please see the member description for an example.
@param dayOfWeek the daylight savings starting day-of-week. Please see
the member description for an example.
@param time the daylight savings starting time. Please see the member
description for an example.
@param status An UErrorCode
@stable ICU 2.0
```

<a id="sym-1826569"></a>

## SimpleTimeZone::setStartRule

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpletz.h, строка 359 · prototype

```
void SimpleTimeZone::setStartRule(int32_t month,int32_t dayOfWeekInMonth,int32_t dayOfWeek,int32_t time,TimeMode mode,UErrorCode & status)
```

Комментарий исходника

```
Sets the daylight savings starting rule. For example, in the U.S., Daylight Savings
Time starts at the second Sunday in March, at 2 AM in standard time.
Therefore, you can set the start rule by calling:
setStartRule(UCAL_MARCH, 2, UCAL_SUNDAY, 2*60*60*1000);
The dayOfWeekInMonth and dayOfWeek parameters together specify how to calculate
the exact starting date.  Their exact meaning depend on their respective signs,
allowing various types of rules to be constructed, as follows:
<ul>
  <li>If both dayOfWeekInMonth and dayOfWeek are positive, they specify the
      day of week in the month (e.g., (2, WEDNESDAY) is the second Wednesday
      of the month).</li>
  <li>If dayOfWeek is positive and dayOfWeekInMonth is negative, they specify
      the day of week in the month counting backward from the end of the month.
      (e.g., (-1, MONDAY) is the last Monday in the month)</li>
  <li>If dayOfWeek is zero and dayOfWeekInMonth is positive, dayOfWeekInMonth
      specifies the day of the month, regardless of what day of the week it is.
      (e.g., (10, 0) is the tenth day of the month)</li>
  <li>If dayOfWeek is zero and dayOfWeekInMonth is negative, dayOfWeekInMonth
      specifies the day of the month counting backward from the end of the
      month, regardless of what day of the week it is (e.g., (-2, 0) is the
      next-to-last day of the month).</li>
  <li>If dayOfWeek is negative and dayOfWeekInMonth is positive, they specify the
      first specified day of the week on or after the specfied day of the month.
      (e.g., (15, -SUNDAY) is the first Sunday after the 15th of the month
      [or the 15th itself if the 15th is a Sunday].)</li>
  <li>If dayOfWeek and DayOfWeekInMonth are both negative, they specify the
      last specified day of the week on or before the specified day of the month.
      (e.g., (-20, -TUESDAY) is the last Tuesday before the 20th of the month
      [or the 20th itself if the 20th is a Tuesday].)</li>
</ul>
@param month the daylight savings starting month. Month is 0-based.
eg, 0 for January.
@param dayOfWeekInMonth the daylight savings starting
day-of-week-in-month. Please see the member description for an example.
@param dayOfWeek the daylight savings starting day-of-week. Please see
the member description for an example.
@param time the daylight savings starting time. Please see the member
description for an example.
@param mode whether the time is local wall time, local standard time,
or UTC time. Default is local wall time.
@param status An UErrorCode
@stable ICU 2.0
```

<a id="sym-1826570"></a>

## SimpleTimeZone::setStartRule

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpletz.h, строка 373 · prototype

```
void SimpleTimeZone::setStartRule(int32_t month,int32_t dayOfMonth,int32_t time,UErrorCode & status)
```

[Разбор связанной реализации](symbols-1827.md#sym-1826610)

Комментарий исходника

```
Sets the DST start rule to a fixed date within a month.

@param month         The month in which this rule occurs (0-based).
@param dayOfMonth    The date in that month (1-based).
@param time          The time of that day (number of millis after midnight)
                     when DST takes effect in local wall time, which is
                     standard time in this case.
@param status An UErrorCode
@stable ICU 2.0
```

<a id="sym-1826571"></a>

## SimpleTimeZone::setStartRule

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpletz.h, строка 388 · prototype

```
void SimpleTimeZone::setStartRule(int32_t month,int32_t dayOfMonth,int32_t time,TimeMode mode,UErrorCode & status)
```

Комментарий исходника

```
Sets the DST start rule to a fixed date within a month.

@param month         The month in which this rule occurs (0-based).
@param dayOfMonth    The date in that month (1-based).
@param time          The time of that day (number of millis after midnight)
                     when DST takes effect in local wall time, which is
                     standard time in this case.
@param mode whether the time is local wall time, local standard time,
or UTC time. Default is local wall time.
@param status An UErrorCode
@stable ICU 2.0
```

<a id="sym-1826572"></a>

## SimpleTimeZone::setStartRule

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpletz.h, строка 407 · prototype

```
void SimpleTimeZone::setStartRule(int32_t month,int32_t dayOfMonth,int32_t dayOfWeek,int32_t time,UBool after,UErrorCode & status)
```

[Разбор связанной реализации](symbols-1827.md#sym-1826611)

Комментарий исходника

```
Sets the DST start rule to a weekday before or after a give date within
a month, e.g., the first Monday on or after the 8th.

@param month         The month in which this rule occurs (0-based).
@param dayOfMonth    A date within that month (1-based).
@param dayOfWeek     The day of the week on which this rule occurs.
@param time          The time of that day (number of millis after midnight)
                     when DST takes effect in local wall time, which is
                     standard time in this case.
@param after         If true, this rule selects the first dayOfWeek on
                     or after dayOfMonth.  If false, this rule selects
                     the last dayOfWeek on or before dayOfMonth.
@param status An UErrorCode
@stable ICU 2.0
```

<a id="sym-1826573"></a>

## SimpleTimeZone::setStartRule

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpletz.h, строка 427 · prototype

```
void SimpleTimeZone::setStartRule(int32_t month,int32_t dayOfMonth,int32_t dayOfWeek,int32_t time,TimeMode mode,UBool after,UErrorCode & status)
```

Комментарий исходника

```
Sets the DST start rule to a weekday before or after a give date within
a month, e.g., the first Monday on or after the 8th.

@param month         The month in which this rule occurs (0-based).
@param dayOfMonth    A date within that month (1-based).
@param dayOfWeek     The day of the week on which this rule occurs.
@param time          The time of that day (number of millis after midnight)
                     when DST takes effect in local wall time, which is
                     standard time in this case.
@param mode whether the time is local wall time, local standard time,
or UTC time. Default is local wall time.
@param after         If true, this rule selects the first dayOfWeek on
                     or after dayOfMonth.  If false, this rule selects
                     the last dayOfWeek on or before dayOfMonth.
@param status An UErrorCode
@stable ICU 2.0
```

<a id="sym-1826574"></a>

## SimpleTimeZone::setEndRule

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpletz.h, строка 452 · prototype

```
void SimpleTimeZone::setEndRule(int32_t month,int32_t dayOfWeekInMonth,int32_t dayOfWeek,int32_t time,UErrorCode & status)
```

[Разбор связанной реализации](symbols-1827.md#sym-1826612)

Комментарий исходника

```
Sets the daylight savings ending rule. For example, if Daylight
Savings Time ends at the last (-1) Sunday in October, at 2 AM in standard time.
Therefore, you can set the end rule by calling:
<pre>
   setEndRule(UCAL_OCTOBER, -1, UCAL_SUNDAY, 2*60*60*1000);
</pre>
Various other types of rules can be specified by manipulating the dayOfWeek
and dayOfWeekInMonth parameters.  For complete details, see the documentation
for setStartRule().

@param month the daylight savings ending month. Month is 0-based.
eg, 0 for January.
@param dayOfWeekInMonth the daylight savings ending
day-of-week-in-month. See setStartRule() for a complete explanation.
@param dayOfWeek the daylight savings ending day-of-week. See setStartRule()
for a complete explanation.
@param time the daylight savings ending time. Please see the member
description for an example.
@param status An UErrorCode
@stable ICU 2.0
```

<a id="sym-1826575"></a>

## SimpleTimeZone::setEndRule

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpletz.h, строка 479 · prototype

```
void SimpleTimeZone::setEndRule(int32_t month,int32_t dayOfWeekInMonth,int32_t dayOfWeek,int32_t time,TimeMode mode,UErrorCode & status)
```

Комментарий исходника

```
Sets the daylight savings ending rule. For example, if Daylight
Savings Time ends at the last (-1) Sunday in October, at 2 AM in standard time.
Therefore, you can set the end rule by calling:
<pre>
   setEndRule(UCAL_OCTOBER, -1, UCAL_SUNDAY, 2*60*60*1000);
</pre>
Various other types of rules can be specified by manipulating the dayOfWeek
and dayOfWeekInMonth parameters.  For complete details, see the documentation
for setStartRule().

@param month the daylight savings ending month. Month is 0-based.
eg, 0 for January.
@param dayOfWeekInMonth the daylight savings ending
day-of-week-in-month. See setStartRule() for a complete explanation.
@param dayOfWeek the daylight savings ending day-of-week. See setStartRule()
for a complete explanation.
@param time the daylight savings ending time. Please see the member
description for an example.
@param mode whether the time is local wall time, local standard time,
or UTC time. Default is local wall time.
@param status An UErrorCode
@stable ICU 2.0
```

<a id="sym-1826576"></a>

## SimpleTimeZone::setEndRule

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpletz.h, строка 493 · prototype

```
void SimpleTimeZone::setEndRule(int32_t month,int32_t dayOfMonth,int32_t time,UErrorCode & status)
```

[Разбор связанной реализации](symbols-1827.md#sym-1826613)

Комментарий исходника

```
Sets the DST end rule to a fixed date within a month.

@param month         The month in which this rule occurs (0-based).
@param dayOfMonth    The date in that month (1-based).
@param time          The time of that day (number of millis after midnight)
                     when DST ends in local wall time, which is daylight
                     time in this case.
@param status An UErrorCode
@stable ICU 2.0
```

<a id="sym-1826577"></a>

## SimpleTimeZone::setEndRule

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpletz.h, строка 508 · prototype

```
void SimpleTimeZone::setEndRule(int32_t month,int32_t dayOfMonth,int32_t time,TimeMode mode,UErrorCode & status)
```

Комментарий исходника

```
Sets the DST end rule to a fixed date within a month.

@param month         The month in which this rule occurs (0-based).
@param dayOfMonth    The date in that month (1-based).
@param time          The time of that day (number of millis after midnight)
                     when DST ends in local wall time, which is daylight
                     time in this case.
@param mode whether the time is local wall time, local standard time,
or UTC time. Default is local wall time.
@param status An UErrorCode
@stable ICU 2.0
```

<a id="sym-1826578"></a>

## SimpleTimeZone::setEndRule

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpletz.h, строка 527 · prototype

```
void SimpleTimeZone::setEndRule(int32_t month,int32_t dayOfMonth,int32_t dayOfWeek,int32_t time,UBool after,UErrorCode & status)
```

[Разбор связанной реализации](symbols-1827.md#sym-1826614)

Комментарий исходника

```
Sets the DST end rule to a weekday before or after a give date within
a month, e.g., the first Monday on or after the 8th.

@param month         The month in which this rule occurs (0-based).
@param dayOfMonth    A date within that month (1-based).
@param dayOfWeek     The day of the week on which this rule occurs.
@param time          The time of that day (number of millis after midnight)
                     when DST ends in local wall time, which is daylight
                     time in this case.
@param after         If true, this rule selects the first dayOfWeek on
                     or after dayOfMonth.  If false, this rule selects
                     the last dayOfWeek on or before dayOfMonth.
@param status An UErrorCode
@stable ICU 2.0
```

<a id="sym-1826579"></a>

## SimpleTimeZone::setEndRule

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpletz.h, строка 548 · prototype

```
void SimpleTimeZone::setEndRule(int32_t month,int32_t dayOfMonth,int32_t dayOfWeek,int32_t time,TimeMode mode,UBool after,UErrorCode & status)
```

Комментарий исходника

```
Sets the DST end rule to a weekday before or after a give date within
a month, e.g., the first Monday on or after the 8th.

@param month         The month in which this rule occurs (0-based).
@param dayOfMonth    A date within that month (1-based).
@param dayOfWeek     The day of the week on which this rule occurs.
@param time          The time of that day (number of millis after midnight)
                     when DST ends in local wall time, which is daylight
                     time in this case.
@param mode whether the time is local wall time, local standard time,
or UTC time. Default is local wall time.
@param after         If true, this rule selects the first dayOfWeek on
                     or after dayOfMonth.  If false, this rule selects
                     the last dayOfWeek on or before dayOfMonth.
@param status An UErrorCode
@stable ICU 2.0
```

<a id="sym-1826580"></a>

## SimpleTimeZone::getOffset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpletz.h, строка 571 · prototype

```
int32_t SimpleTimeZone::getOffset(uint8_t era,int32_t year,int32_t month,int32_t day,uint8_t dayOfWeek,int32_t millis,UErrorCode & status) const
```

Комментарий исходника

```
Returns the TimeZone's adjusted GMT offset (i.e., the number of milliseconds to add
to GMT to get local time in this time zone, taking daylight savings time into
account) as of a particular reference date.  The reference date is used to determine
whether daylight savings time is in effect and needs to be figured into the offset
that is returned (in other words, what is the adjusted GMT offset in this time zone
at this particular date and time?).  For the time zones produced by createTimeZone(),
the reference data is specified according to the Gregorian calendar, and the date
and time fields are in GMT, NOT local time.

@param era        The reference date's era
@param year       The reference date's year
@param month      The reference date's month (0-based; 0 is January)
@param day        The reference date's day-in-month (1-based)
@param dayOfWeek  The reference date's day-of-week (1-based; 1 is Sunday)
@param millis     The reference date's milliseconds in day, UTT (NOT local time).
@param status     An UErrorCode to receive the status.
@return           The offset in milliseconds to add to GMT to get local time.
@stable ICU 2.0
```

<a id="sym-1826581"></a>

## SimpleTimeZone::getOffset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpletz.h, строка 589 · prototype

```
int32_t SimpleTimeZone::getOffset(uint8_t era,int32_t year,int32_t month,int32_t day,uint8_t dayOfWeek,int32_t milliseconds,int32_t monthLength,UErrorCode & status) const
```

Комментарий исходника

```
Gets the time zone offset, for current date, modified in case of
daylight savings. This is the offset to add *to* UTC to get local time.
@param era the era of the given date.
@param year the year in the given date.
@param month the month in the given date.
Month is 0-based. e.g., 0 for January.
@param day the day-in-month of the given date.
@param dayOfWeek the day-of-week of the given date.
@param milliseconds the millis in day in <em>standard</em> local time.
@param monthLength the length of the given month in days.
@param status     An UErrorCode to receive the status.
@return the offset to add *to* GMT to get local time.
@stable ICU 2.0
```

<a id="sym-1826582"></a>

## SimpleTimeZone::getOffset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpletz.h, строка 608 · prototype

```
int32_t SimpleTimeZone::getOffset(uint8_t era,int32_t year,int32_t month,int32_t day,uint8_t dayOfWeek,int32_t milliseconds,int32_t monthLength,int32_t prevMonthLength,UErrorCode & status) const
```

Комментарий исходника

```
Gets the time zone offset, for current date, modified in case of
daylight savings. This is the offset to add *to* UTC to get local time.
@param era the era of the given date.
@param year the year in the given date.
@param month the month in the given date.
Month is 0-based. e.g., 0 for January.
@param day the day-in-month of the given date.
@param dayOfWeek the day-of-week of the given date.
@param milliseconds the millis in day in <em>standard</em> local time.
@param monthLength the length of the given month in days.
@param prevMonthLength length of the previous month in days.
@param status     An UErrorCode to receive the status.
@return the offset to add *to* GMT to get local time.
@stable ICU 2.0
```

<a id="sym-1826583"></a>

## SimpleTimeZone::getOffset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpletz.h, строка 618 · prototype

```
void SimpleTimeZone::getOffset(UDate date,UBool local,int32_t & rawOffset,int32_t & dstOffset,UErrorCode & ec) const
```

[Разбор связанной реализации](symbols-1827.md#sym-1826615)

Комментарий исходника

```
Redeclared TimeZone method.  This implementation simply calls
the base class method, which otherwise would be hidden.
@stable ICU 2.8
```

<a id="sym-1826584"></a>

## SimpleTimeZone::getOffsetFromLocal

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpletz.h, строка 625 · prototype

```
void SimpleTimeZone::getOffsetFromLocal(UDate date,int32_t nonExistingTimeOpt,int32_t duplicatedTimeOpt,int32_t & rawOffset,int32_t & dstOffset,UErrorCode & status) const
```

Комментарий исходника

```
Get time zone offsets from local wall time.
@internal
```

<a id="sym-1826585"></a>

## SimpleTimeZone::getRawOffset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpletz.h, строка 635 · prototype

```
int32_t SimpleTimeZone::getRawOffset(void) const
```

Комментарий исходника

```
Returns the TimeZone's raw GMT offset (i.e., the number of milliseconds to add
to GMT to get local time, before taking daylight savings time into account).

@return   The TimeZone's raw GMT offset.
@stable ICU 2.0
```

<a id="sym-1826586"></a>

## SimpleTimeZone::setRawOffset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpletz.h, строка 644 · prototype

```
void SimpleTimeZone::setRawOffset(int32_t offsetMillis)
```

Комментарий исходника

```
Sets the TimeZone's raw GMT offset (i.e., the number of milliseconds to add
to GMT to get local time, before taking daylight savings time into account).

@param offsetMillis  The new raw GMT offset for this time zone.
@stable ICU 2.0
```

<a id="sym-1826587"></a>

## SimpleTimeZone::setDSTSavings

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpletz.h, строка 655 · prototype

```
void SimpleTimeZone::setDSTSavings(int32_t millisSavedDuringDST,UErrorCode & status)
```

Комментарий исходника

```
Sets the amount of time in ms that the clock is advanced during DST.
@param millisSavedDuringDST the number of milliseconds the time is
advanced with respect to standard time when the daylight savings rules
are in effect. Typically one hour (+3600000). The amount could be negative,
but not 0.
@param status  An UErrorCode to receive the status.
@stable ICU 2.0
```

<a id="sym-1826588"></a>

## SimpleTimeZone::getDSTSavings

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpletz.h, строка 665 · prototype

```
int32_t SimpleTimeZone::getDSTSavings(void) const
```

Комментарий исходника

```
Returns the amount of time in ms that the clock is advanced during DST.
@return the number of milliseconds the time is
advanced with respect to standard time when the daylight savings rules
are in effect. Typically one hour (+3600000). The amount could be negative,
but not 0.
@stable ICU 2.0
```

<a id="sym-1826589"></a>

## SimpleTimeZone::useDaylightTime

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpletz.h, строка 673 · prototype

```
UBool SimpleTimeZone::useDaylightTime(void) const
```

Комментарий исходника

```
Queries if this TimeZone uses Daylight Savings Time.

@return   True if this TimeZone uses Daylight Savings Time; false otherwise.
@stable ICU 2.0
```

<a id="sym-1826590"></a>

## SimpleTimeZone::inDaylightTime

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpletz.h, строка 689 · prototype

```
UBool SimpleTimeZone::inDaylightTime(UDate date,UErrorCode & status) const
```

Комментарий исходника

```
Returns true if the given date is within the period when daylight savings time
is in effect; false otherwise.  If the TimeZone doesn't observe daylight savings
time, this functions always returns false.
This method is wasteful since it creates a new GregorianCalendar and
deletes it each time it is called. This is a deprecated method
and provided only for Java compatibility.

@param date The date to test.
@param status  An UErrorCode to receive the status.
@return true if the given date is in Daylight Savings Time;
false otherwise.
@deprecated ICU 2.4. Use Calendar::inDaylightTime() instead.
```

<a id="sym-1826591"></a>

## SimpleTimeZone::hasSameRules

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpletz.h, строка 697 · prototype

```
UBool SimpleTimeZone::hasSameRules(const TimeZone & other) const
```

Комментарий исходника

```
Return true if this zone has the same rules and offset as another zone.
@param other the TimeZone object to be compared with
@return true if the given zone has the same rules and offset as this one
@stable ICU 2.0
```

<a id="sym-1826592"></a>

## SimpleTimeZone::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpletz.h, строка 706 · prototype

```
TimeZone * SimpleTimeZone::clone(void) const
```

Комментарий исходника

```
Clones TimeZone objects polymorphically. Clients are responsible for deleting
the TimeZone object cloned.

@return   A new copy of this TimeZone object.
@stable ICU 2.0
```

<a id="sym-1826593"></a>

## SimpleTimeZone::getNextTransition

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpletz.h, строка 716 · prototype

```
UBool SimpleTimeZone::getNextTransition(UDate base,UBool inclusive,TimeZoneTransition & result) const
```

Комментарий исходника

```
Gets the first time zone transition after the base time.
@param base      The base time.
@param inclusive Whether the base time is inclusive or not.
@param result    Receives the first transition after the base time.
@return  TRUE if the transition is found.
@stable ICU 3.8
```

<a id="sym-1826594"></a>

## SimpleTimeZone::getPreviousTransition

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpletz.h, строка 726 · prototype

```
UBool SimpleTimeZone::getPreviousTransition(UDate base,UBool inclusive,TimeZoneTransition & result) const
```

Комментарий исходника

```
Gets the most recent time zone transition before the base time.
@param base      The base time.
@param inclusive Whether the base time is inclusive or not.
@param result    Receives the most recent transition before the base time.
@return  TRUE if the transition is found.
@stable ICU 3.8
```

<a id="sym-1826595"></a>

## SimpleTimeZone::countTransitionRules

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpletz.h, строка 736 · prototype

```
int32_t SimpleTimeZone::countTransitionRules(UErrorCode & status) const
```

Комментарий исходника

```
Returns the number of <code>TimeZoneRule</code>s which represents time transitions,
for this time zone, that is, all <code>TimeZoneRule</code>s for this time zone except
<code>InitialTimeZoneRule</code>.  The return value range is 0 or any positive value.
@param status    Receives error status code.
@return The number of <code>TimeZoneRule</code>s representing time transitions.
@stable ICU 3.8
```

<a id="sym-1826596"></a>

## SimpleTimeZone::getTimeZoneRules

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpletz.h, строка 754 · prototype

```
void SimpleTimeZone::getTimeZoneRules(const InitialTimeZoneRule * & initial,const TimeZoneRule * trsrules[],int32_t & trscount,UErrorCode & status) const
```

Комментарий исходника

```
Gets the <code>InitialTimeZoneRule</code> and the set of <code>TimeZoneRule</code>
which represent time transitions for this time zone.  On successful return,
the argument initial points to non-NULL <code>InitialTimeZoneRule</code> and
the array trsrules is filled with 0 or multiple <code>TimeZoneRule</code>
instances up to the size specified by trscount.  The results are referencing the
rule instance held by this time zone instance.  Therefore, after this time zone
is destructed, they are no longer available.
@param initial       Receives the initial timezone rule
@param trsrules      Receives the timezone transition rules
@param trscount      On input, specify the size of the array 'transitions' receiving
                     the timezone transition rules.  On output, actual number of
                     rules filled in the array will be set.
@param status        Receives error status code.
@stable ICU 3.8
```

<a id="sym-1826597"></a>

## SimpleTimeZone::getDynamicClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpletz.h, строка 770 · prototype

```
UClassID SimpleTimeZone::getDynamicClassID(void) const
```

Комментарий исходника

```
Override TimeZone Returns a unique class ID POLYMORPHICALLY. Pure virtual
override. This method is to implement a simple version of RTTI, since not all C++
compilers support genuine RTTI. Polymorphic operator==() and clone() methods call
this method.

@return   The class ID for this object. All objects of a given class have the
          same class ID. Objects of other classes have different class IDs.
@stable ICU 2.0
```

<a id="sym-1826598"></a>

## SimpleTimeZone::getStaticClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpletz.h, строка 783 · prototype

```
UClassID U_EXPORT2 SimpleTimeZone::getStaticClassID(void)
```

Комментарий исходника

```
Return the class ID for this class. This is useful only for comparing to a return
value from getDynamicClassID(). For example:
<pre>
.   Base* polymorphic_pointer = createPolymorphicObject();
.   if (polymorphic_pointer->getDynamicClassID() ==
.       Derived::getStaticClassID()) ...
</pre>
@return   The class ID for all objects of this class.
@stable ICU 2.0
```

<a id="sym-1826599"></a>

## SimpleTimeZone::SimpleTimeZone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpletz.h, строка 797 · prototype

```
SimpleTimeZone::SimpleTimeZone()
```

Реализация для этой записи пока не установлена.

<a id="sym-1826600"></a>

## SimpleTimeZone::construct

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpletz.h, строка 818 · prototype

```
void SimpleTimeZone::construct(int32_t rawOffsetGMT,int8_t startMonth,int8_t startDay,int8_t startDayOfWeek,int32_t startTime,TimeMode startTimeMode,int8_t endMonth,int8_t endDay,int8_t endDayOfWeek,int32_t endTime,TimeMode endTimeMode,int32_t dstSavings,UErrorCode & status)
```

Комментарий исходника

```
Internal construction method.
@param rawOffsetGMT    The new SimpleTimeZone's raw GMT offset
@param startMonth      the month DST starts
@param startDay        the day DST starts
@param startDayOfWeek  the DOW DST starts
@param startTime       the time DST starts
@param startTimeMode   Whether the start time is local wall time, local
                       standard time, or UTC time. Default is local wall time.
@param endMonth        the month DST ends
@param endDay          the day DST ends
@param endDayOfWeek    the DOW DST ends
@param endTime         the time DST ends
@param endTimeMode     Whether the end time is local wall time, local
                       standard time, or UTC time. Default is local wall time.
@param dstSavings      The number of milliseconds added to standard time
                       to get DST time. Default is one hour.
@param status          An UErrorCode to receive the status.
```

<a id="sym-1826601"></a>

## SimpleTimeZone::compareToRule

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpletz.h, строка 834 · prototype

```
int32_t SimpleTimeZone::compareToRule(int8_t month,int8_t monthLen,int8_t prevMonthLen,int8_t dayOfMonth,int8_t dayOfWeek,int32_t millis,int32_t millisDelta,EMode ruleMode,int8_t ruleMonth,int8_t ruleDayOfWeek,int8_t ruleDay,int32_t ruleMillis)
```

Комментарий исходника

```
Compare a given date in the year to a rule. Return 1, 0, or -1, depending
on whether the date is after, equal to, or before the rule date. The
millis are compared directly against the ruleMillis, so any
standard-daylight adjustments must be handled by the caller.

@return  1 if the date is after the rule date, -1 if the date is before
         the rule date, or 0 if the date is equal to the rule date.
```

<a id="sym-1826602"></a>

## SimpleTimeZone::decodeRules

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpletz.h, строка 855 · prototype

```
void SimpleTimeZone::decodeRules(UErrorCode & status)
```

Комментарий исходника

```
Given a set of encoded rules in startDay and startDayOfMonth, decode
them and set the startMode appropriately.  Do the same for endDay and
endDayOfMonth.
<P>
Upon entry, the day of week variables may be zero or
negative, in order to indicate special modes.  The day of month
variables may also be negative.
<P>
Upon exit, the mode variables will be
set, and the day of week and day of month variables will be positive.
<P>
This method also recognizes a startDay or endDay of zero as indicating
no DST.
```

<a id="sym-1826603"></a>

## SimpleTimeZone::decodeStartRule

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpletz.h, строка 856 · prototype

```
void SimpleTimeZone::decodeStartRule(UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826604"></a>

## SimpleTimeZone::decodeEndRule

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpletz.h, строка 857 · prototype

```
void SimpleTimeZone::decodeEndRule(UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826605"></a>

## SimpleTimeZone::checkTransitionRules

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpletz.h, строка 877 · prototype

```
void SimpleTimeZone::checkTransitionRules(UErrorCode & status) const
```

Комментарий исходника

```
Private for BasicTimeZone implementation
```

<a id="sym-1826606"></a>

## SimpleTimeZone::initTransitionRules

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpletz.h, строка 878 · prototype

```
void SimpleTimeZone::initTransitionRules(UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826607"></a>

## SimpleTimeZone::clearTransitionRules

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpletz.h, строка 879 · prototype

```
void SimpleTimeZone::clearTransitionRules(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826608"></a>

## SimpleTimeZone::deleteTransitionRules

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpletz.h, строка 880 · prototype

```
void SimpleTimeZone::deleteTransitionRules(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826609"></a>

## SimpleTimeZone::setStartRule

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpletz.h, строка 888 · function

```
void SimpleTimeZone::setStartRule(int32_t month,int32_t dayOfWeekInMonth,int32_t dayOfWeek,int32_t time,UErrorCode & status)
```

Передаёт управление setStartRule с аргументами month, dayOfWeekInMonth, dayOfWeek, time, WALL_TIME, status. Сам вызов записан как отдельная инструкция.

AST · строки 888–892

```
891 Вызывает setStartRule(month, dayOfWeekInMonth, dayOfWeek, time, WALL_TIME, status)
```

<a id="sym-1826610"></a>

## SimpleTimeZone::setStartRule

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpletz.h, строка 894 · function

```
void SimpleTimeZone::setStartRule(int32_t month,int32_t dayOfMonth,int32_t time,UErrorCode & status)
```

Передаёт управление setStartRule с аргументами month, dayOfMonth, time, WALL_TIME, status. Сам вызов записан как отдельная инструкция.

AST · строки 894–898

```
897 Вызывает setStartRule(month, dayOfMonth, time, WALL_TIME, status)
```

<a id="sym-1826611"></a>

## SimpleTimeZone::setStartRule

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpletz.h, строка 900 · function

```
void SimpleTimeZone::setStartRule(int32_t month,int32_t dayOfMonth,int32_t dayOfWeek,int32_t time,UBool after,UErrorCode & status)
```

Передаёт управление setStartRule с аргументами month, dayOfMonth, dayOfWeek, time, WALL_TIME, after, status. Сам вызов записан как отдельная инструкция.

AST · строки 900–904

```
903 Вызывает setStartRule(month, dayOfMonth, dayOfWeek, time, WALL_TIME, after, status)
```

<a id="sym-1826612"></a>

## SimpleTimeZone::setEndRule

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpletz.h, строка 906 · function

```
void SimpleTimeZone::setEndRule(int32_t month,int32_t dayOfWeekInMonth,int32_t dayOfWeek,int32_t time,UErrorCode & status)
```

Передаёт управление setEndRule с аргументами month, dayOfWeekInMonth, dayOfWeek, time, WALL_TIME, status. Сам вызов записан как отдельная инструкция.

AST · строки 906–910

```
909 Вызывает setEndRule(month, dayOfWeekInMonth, dayOfWeek, time, WALL_TIME, status)
```

<a id="sym-1826613"></a>

## SimpleTimeZone::setEndRule

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpletz.h, строка 912 · function

```
void SimpleTimeZone::setEndRule(int32_t month,int32_t dayOfMonth,int32_t time,UErrorCode & status)
```

Передаёт управление setEndRule с аргументами month, dayOfMonth, time, WALL_TIME, status. Сам вызов записан как отдельная инструкция.

AST · строки 912–915

```
914 Вызывает setEndRule(month, dayOfMonth, time, WALL_TIME, status)
```

<a id="sym-1826614"></a>

## SimpleTimeZone::setEndRule

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpletz.h, строка 917 · function

```
void SimpleTimeZone::setEndRule(int32_t month,int32_t dayOfMonth,int32_t dayOfWeek,int32_t time,UBool after,UErrorCode & status)
```

Передаёт управление setEndRule с аргументами month, dayOfMonth, dayOfWeek, time, WALL_TIME, after, status. Сам вызов записан как отдельная инструкция.

AST · строки 917–920

```
919 Вызывает setEndRule(month, dayOfMonth, dayOfWeek, time, WALL_TIME, after, status)
```

<a id="sym-1826615"></a>

## SimpleTimeZone::getOffset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/simpletz.h, строка 923 · function

```
void SimpleTimeZone::getOffset(UDate date,UBool local,int32_t & rawOffsetRef,int32_t & dstOffsetRef,UErrorCode & ec) const
```

Передаёт управление TimeZone::getOffset с аргументами date, local, rawOffsetRef, dstOffsetRef, ec. Сам вызов записан как отдельная инструкция.

AST · строки 923–926

```
925 Вызывает TimeZone::getOffset(date, local, rawOffsetRef, dstOffsetRef, ec)
```

<a id="sym-1826616"></a>

## SimpleDateFormat::SimpleDateFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 735 · prototype

```
SimpleDateFormat::SimpleDateFormat(UErrorCode & status)
```

Комментарий исходника

```
Construct a SimpleDateFormat using the default pattern for the default
locale.
<P>
[Note:] Not all locales support SimpleDateFormat; for full generality,
use the factory methods in the DateFormat class.
@param status    Output param set to success/failure code.
@stable ICU 2.0
```

<a id="sym-1826617"></a>

## SimpleDateFormat::SimpleDateFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 748 · prototype

```
SimpleDateFormat::SimpleDateFormat(const UnicodeString & pattern,UErrorCode & status)
```

Комментарий исходника

```
Construct a SimpleDateFormat using the given pattern and the default locale.
The locale is used to obtain the symbols used in formatting (e.g., the
names of the months), but not to provide the pattern.
<P>
[Note:] Not all locales support SimpleDateFormat; for full generality,
use the factory methods in the DateFormat class.
@param pattern    the pattern for the format.
@param status     Output param set to success/failure code.
@stable ICU 2.0
```

<a id="sym-1826618"></a>

## SimpleDateFormat::SimpleDateFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 772 · prototype

```
SimpleDateFormat::SimpleDateFormat(const UnicodeString & pattern,const UnicodeString & override,UErrorCode & status)
```

Комментарий исходника

```
Construct a SimpleDateFormat using the given pattern, numbering system override, and the default locale.
The locale is used to obtain the symbols used in formatting (e.g., the
names of the months), but not to provide the pattern.
<P>
A numbering system override is a string containing either the name of a known numbering system,
or a set of field and numbering system pairs that specify which fields are to be formattied with
the alternate numbering system.  For example, to specify that all numeric fields in the specified
date or time pattern are to be rendered using Thai digits, simply specify the numbering system override
as "thai".  To specify that just the year portion of the date be formatted using Hebrew numbering,
use the override string "y=hebrew".  Numbering system overrides can be combined using a semi-colon
character in the override string, such as "d=decimal;M=arabic;y=hebrew", etc.

<P>
[Note:] Not all locales support SimpleDateFormat; for full generality,
use the factory methods in the DateFormat class.
@param pattern    the pattern for the format.
@param override   the override string.
@param status     Output param set to success/failure code.
@stable ICU 4.2
```

<a id="sym-1826619"></a>

## SimpleDateFormat::SimpleDateFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 788 · prototype

```
SimpleDateFormat::SimpleDateFormat(const UnicodeString & pattern,const Locale & locale,UErrorCode & status)
```

Комментарий исходника

```
Construct a SimpleDateFormat using the given pattern and locale.
The locale is used to obtain the symbols used in formatting (e.g., the
names of the months), but not to provide the pattern.
<P>
[Note:] Not all locales support SimpleDateFormat; for full generality,
use the factory methods in the DateFormat class.
@param pattern    the pattern for the format.
@param locale     the given locale.
@param status     Output param set to success/failure code.
@stable ICU 2.0
```

<a id="sym-1826620"></a>

## SimpleDateFormat::SimpleDateFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 813 · prototype

```
SimpleDateFormat::SimpleDateFormat(const UnicodeString & pattern,const UnicodeString & override,const Locale & locale,UErrorCode & status)
```

Комментарий исходника

```
Construct a SimpleDateFormat using the given pattern, numbering system override, and locale.
The locale is used to obtain the symbols used in formatting (e.g., the
names of the months), but not to provide the pattern.
<P>
A numbering system override is a string containing either the name of a known numbering system,
or a set of field and numbering system pairs that specify which fields are to be formattied with
the alternate numbering system.  For example, to specify that all numeric fields in the specified
date or time pattern are to be rendered using Thai digits, simply specify the numbering system override
as "thai".  To specify that just the year portion of the date be formatted using Hebrew numbering,
use the override string "y=hebrew".  Numbering system overrides can be combined using a semi-colon
character in the override string, such as "d=decimal;M=arabic;y=hebrew", etc.
<P>
[Note:] Not all locales support SimpleDateFormat; for full generality,
use the factory methods in the DateFormat class.
@param pattern    the pattern for the format.
@param override   the numbering system override.
@param locale     the given locale.
@param status     Output param set to success/failure code.
@stable ICU 4.2
```

<a id="sym-1826621"></a>

## SimpleDateFormat::SimpleDateFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 827 · prototype

```
SimpleDateFormat::SimpleDateFormat(const UnicodeString & pattern,DateFormatSymbols * formatDataToAdopt,UErrorCode & status)
```

Комментарий исходника

```
Construct a SimpleDateFormat using the given pattern and locale-specific
symbol data.  The formatter takes ownership of the DateFormatSymbols object;
the caller is no longer responsible for deleting it.
@param pattern           the given pattern for the format.
@param formatDataToAdopt the symbols to be adopted.
@param status            Output param set to success/faulure code.
@stable ICU 2.0
```

<a id="sym-1826622"></a>

## SimpleDateFormat::SimpleDateFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 840 · prototype

```
SimpleDateFormat::SimpleDateFormat(const UnicodeString & pattern,const DateFormatSymbols & formatData,UErrorCode & status)
```

Комментарий исходника

```
Construct a SimpleDateFormat using the given pattern and locale-specific
symbol data.  The DateFormatSymbols object is NOT adopted; the caller
remains responsible for deleting it.
@param pattern           the given pattern for the format.
@param formatData        the formatting symbols to be use.
@param status            Output param set to success/faulure code.
@stable ICU 2.0
```

<a id="sym-1826623"></a>

## SimpleDateFormat::SimpleDateFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 848 · prototype

```
SimpleDateFormat::SimpleDateFormat(const SimpleDateFormat &)
```

Комментарий исходника

```
Copy constructor.
@stable ICU 2.0
```

<a id="sym-1826624"></a>

## SimpleDateFormat::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 854 · prototype

```
SimpleDateFormat & SimpleDateFormat::operator =(const SimpleDateFormat &)
```

Комментарий исходника

```
Assignment operator.
@stable ICU 2.0
```

<a id="sym-1826625"></a>

## SimpleDateFormat::~SimpleDateFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 860 · prototype

```
SimpleDateFormat::~SimpleDateFormat()
```

Комментарий исходника

```
Destructor.
@stable ICU 2.0
```

<a id="sym-1826626"></a>

## SimpleDateFormat::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 868 · prototype

```
Format * SimpleDateFormat::clone(void) const
```

Комментарий исходника

```
Clone this Format object polymorphically. The caller owns the result and
should delete it when done.
@return    A copy of the object.
@stable ICU 2.0
```

<a id="sym-1826627"></a>

## SimpleDateFormat::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 877 · prototype

```
UBool SimpleDateFormat::operator ==(const Format & other) const
```

Комментарий исходника

```
Return true if the given Format objects are semantically equal. Objects
of different subclasses are considered unequal.
@param other    the object to be compared with.
@return         true if the given Format objects are semantically equal.
@stable ICU 2.0
```

<a id="sym-1826628"></a>

## SimpleDateFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 898 · prototype

```
UnicodeString & SimpleDateFormat::format(Calendar & cal,UnicodeString & appendTo,FieldPosition & pos) const
```

Комментарий исходника

```
Format a date or time, which is the standard millis since 24:00 GMT, Jan
1, 1970. Overrides DateFormat pure virtual method.
<P>
Example: using the US locale: "yyyy.MM.dd e 'at' HH:mm:ss zzz" ->>
1996.07.10 AD at 15:08:56 PDT

@param cal       Calendar set to the date and time to be formatted
                 into a date/time string.
@param appendTo  Output parameter to receive result.
                 Result is appended to existing contents.
@param pos       The formatting position. On input: an alignment field,
                 if desired. On output: the offsets of the alignment field.
@return          Reference to 'appendTo' parameter.
@stable ICU 2.1
```

<a id="sym-1826629"></a>

## SimpleDateFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 920 · prototype

```
UnicodeString & SimpleDateFormat::format(Calendar & cal,UnicodeString & appendTo,FieldPositionIterator * posIter,UErrorCode & status) const
```

Комментарий исходника

```
Format a date or time, which is the standard millis since 24:00 GMT, Jan
1, 1970. Overrides DateFormat pure virtual method.
<P>
Example: using the US locale: "yyyy.MM.dd e 'at' HH:mm:ss zzz" ->>
1996.07.10 AD at 15:08:56 PDT

@param cal       Calendar set to the date and time to be formatted
                 into a date/time string.
@param appendTo  Output parameter to receive result.
                 Result is appended to existing contents.
@param posIter   On return, can be used to iterate over positions
                 of fields generated by this format call.  Field values
                 are defined in UDateFormatField.
@param status    Input/output param set to success/failure code.
@return          Reference to 'appendTo' parameter.
@stable ICU 4.4
```

<a id="sym-1826630"></a>

## SimpleDateFormat::parse

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 953 · prototype

```
void SimpleDateFormat::parse(const UnicodeString & text,Calendar & cal,ParsePosition & pos) const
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

@param text  The date/time string to be parsed
@param cal   A Calendar set on input to the date and time to be used for
             missing values in the date/time string being parsed, and set
             on output to the parsed date/time. When the calendar type is
             different from the internal calendar held by this SimpleDateFormat
             instance, the internal calendar will be cloned to a work
             calendar set to the same milliseconds and time zone as the
             cal parameter, field values will be parsed based on the work
             calendar, then the result (milliseconds and time zone) will
             be set in this calendar.
@param pos   On input, the position at which to start parsing; on
             output, the position at which parsing terminated, or the
             start position if the parse failed.
@stable ICU 2.1
```

<a id="sym-1826631"></a>

## SimpleDateFormat::set2DigitYearStart

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 974 · prototype

```
void SimpleDateFormat::set2DigitYearStart(UDate d,UErrorCode & status)
```

Комментарий исходника

```
Set the start UDate used to interpret two-digit year strings.
When dates are parsed having 2-digit year strings, they are placed within
a assumed range of 100 years starting on the two digit start date.  For
example, the string "24-Jan-17" may be in the year 1817, 1917, 2017, or
some other year.  SimpleDateFormat chooses a year so that the resultant
date is on or after the two digit start date and within 100 years of the
two digit start date.
<P>
By default, the two digit start date is set to 80 years before the current
time at which a SimpleDateFormat object is created.
@param d      start UDate used to interpret two-digit year strings.
@param status Filled in with U_ZERO_ERROR if the parse was successful, and with
              an error value if there was a parse error.
@stable ICU 2.0
```

<a id="sym-1826632"></a>

## SimpleDateFormat::get2DigitYearStart

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 991 · prototype

```
UDate SimpleDateFormat::get2DigitYearStart(UErrorCode & status) const
```

[Разбор связанной реализации](symbols-1827.md#sym-1826693)

Комментарий исходника

```
Get the start UDate used to interpret two-digit year strings.
When dates are parsed having 2-digit year strings, they are placed within
a assumed range of 100 years starting on the two digit start date.  For
example, the string "24-Jan-17" may be in the year 1817, 1917, 2017, or
some other year.  SimpleDateFormat chooses a year so that the resultant
date is on or after the two digit start date and within 100 years of the
two digit start date.
<P>
By default, the two digit start date is set to 80 years before the current
time at which a SimpleDateFormat object is created.
@param status Filled in with U_ZERO_ERROR if the parse was successful, and with
              an error value if there was a parse error.
@stable ICU 2.0
```

<a id="sym-1826633"></a>

## SimpleDateFormat::toPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 999 · prototype

```
UnicodeString & SimpleDateFormat::toPattern(UnicodeString & result) const
```

Комментарий исходника

```
Return a pattern string describing this date format.
@param result Output param to receive the pattern.
@return       A reference to 'result'.
@stable ICU 2.0
```

<a id="sym-1826634"></a>

## SimpleDateFormat::toLocalizedPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1023 · prototype

```
UnicodeString & SimpleDateFormat::toLocalizedPattern(UnicodeString & result,UErrorCode & status) const
```

Комментарий исходника

```
Return a localized pattern string describing this date format.
In most cases, this will return the same thing as toPattern(),
but a locale can specify characters to use in pattern descriptions
in place of the ones described in this class's class documentation.
(Presumably, letters that would be more mnemonic in that locale's
language.)  This function would produce a pattern using those
letters.
<p>
<b>Note:</b> This implementation depends on DateFormatSymbols::getLocalPatternChars()
to get localized format pattern characters. ICU does not include
localized pattern character data, therefore, unless user sets localized
pattern characters manually, this method returns the same result as
toPattern().

@param result    Receives the localized pattern.
@param status    Output param set to success/failure code on
                 exit. If the pattern is invalid, this will be
                 set to a failure result.
@return          A reference to 'result'.
@stable ICU 2.0
```

<a id="sym-1826635"></a>

## SimpleDateFormat::applyPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1034 · prototype

```
void SimpleDateFormat::applyPattern(const UnicodeString & pattern)
```

Комментарий исходника

```
Apply the given unlocalized pattern string to this date format.
(i.e., after this call, this formatter will format dates according to
the new pattern)

@param pattern   The pattern to be applied.
@stable ICU 2.0
```

<a id="sym-1826636"></a>

## SimpleDateFormat::applyLocalizedPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1046 · prototype

```
void SimpleDateFormat::applyLocalizedPattern(const UnicodeString & pattern,UErrorCode & status)
```

Комментарий исходника

```
Apply the given localized pattern string to this date format.
(see toLocalizedPattern() for more information on localized patterns.)

@param pattern   The localized pattern to be applied.
@param status    Output param set to success/failure code on
                 exit. If the pattern is invalid, this will be
                 set to a failure result.
@stable ICU 2.0
```

<a id="sym-1826637"></a>

## SimpleDateFormat::getDateFormatSymbols

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1057 · prototype

```
const DateFormatSymbols * SimpleDateFormat::getDateFormatSymbols(void) const
```

Комментарий исходника

```
Gets the date/time formatting symbols (this is an object carrying
the various strings and other symbols used in formatting: e.g., month
names and abbreviations, time zone names, AM/PM strings, etc.)
@return a copy of the date-time formatting data associated
with this date-time formatter.
@stable ICU 2.0
```

<a id="sym-1826638"></a>

## SimpleDateFormat::adoptDateFormatSymbols

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1065 · prototype

```
void SimpleDateFormat::adoptDateFormatSymbols(DateFormatSymbols * newFormatSymbols)
```

Комментарий исходника

```
Set the date/time formatting symbols.  The caller no longer owns the
DateFormatSymbols object and should not delete it after making this call.
@param newFormatSymbols the given date-time formatting symbols to copy.
@stable ICU 2.0
```

<a id="sym-1826639"></a>

## SimpleDateFormat::setDateFormatSymbols

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1072 · prototype

```
void SimpleDateFormat::setDateFormatSymbols(const DateFormatSymbols & newFormatSymbols)
```

Комментарий исходника

```
Set the date/time formatting data.
@param newFormatSymbols the given date-time formatting symbols to copy.
@stable ICU 2.0
```

<a id="sym-1826640"></a>

## SimpleDateFormat::getStaticClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1085 · prototype

```
UClassID U_EXPORT2 SimpleDateFormat::getStaticClassID(void)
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
@stable ICU 2.0
```

<a id="sym-1826641"></a>

## SimpleDateFormat::getDynamicClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1098 · prototype

```
UClassID SimpleDateFormat::getDynamicClassID(void) const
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
@stable ICU 2.0
```

<a id="sym-1826642"></a>

## SimpleDateFormat::adoptCalendar

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1109 · prototype

```
void SimpleDateFormat::adoptCalendar(Calendar * calendarToAdopt)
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

<a id="sym-1826643"></a>

## SimpleDateFormat::adoptTimeZoneFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1119 · prototype

```
void SimpleDateFormat::adoptTimeZoneFormat(TimeZoneFormat * timeZoneFormatToAdopt)
```

Комментарий исходника

```
Sets the TimeZoneFormat to be used by this date/time formatter.
The caller should not delete the TimeZoneFormat object after
it is adopted by this call.
@param timeZoneFormatToAdopt The TimeZoneFormat object to be adopted.
@internal ICU 49 technology preview
```

<a id="sym-1826644"></a>

## SimpleDateFormat::setTimeZoneFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1126 · prototype

```
void SimpleDateFormat::setTimeZoneFormat(const TimeZoneFormat & newTimeZoneFormat)
```

Комментарий исходника

```
Sets the TimeZoneFormat to be used by this date/time formatter.
@param newTimeZoneFormat The TimeZoneFormat object to copy.
@internal ICU 49 technology preview
```

<a id="sym-1826645"></a>

## SimpleDateFormat::getTimeZoneFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1133 · prototype

```
const TimeZoneFormat * SimpleDateFormat::getTimeZoneFormat(void) const
```

Комментарий исходника

```
Gets the time zone format object associated with this date/time formatter.
@return the time zone format associated with this date/time formatter.
@internal ICU 49 technology preview
```

<a id="sym-1826646"></a>

## SimpleDateFormat::setContext

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1145 · prototype

```
void SimpleDateFormat::setContext(UDisplayContext value,UErrorCode & status)
```

Комментарий исходника

```
Set a particular UDisplayContext value in the formatter, such as
UDISPCTX_CAPITALIZATION_FOR_STANDALONE. Note: For getContext, see
DateFormat.
@param value The UDisplayContext value to set.
@param status Input/output status. If at entry this indicates a failure
              status, the function will do nothing; otherwise this will be
              updated with any new status from the function.
@stable ICU 53
```

<a id="sym-1826647"></a>

## SimpleDateFormat::adoptNumberFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1154 · prototype

```
void SimpleDateFormat::adoptNumberFormat(NumberFormat * formatToAdopt)
```

Комментарий исходника

```
Overrides base class method and
This method clears per field NumberFormat instances
previously set by {@see adoptNumberFormat(const UnicodeString&, NumberFormat*, UErrorCode)}
@param formatToAdopt the NumbeferFormat used
@stable ICU 54
```

<a id="sym-1826648"></a>

## SimpleDateFormat::adoptNumberFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1171 · prototype

```
void SimpleDateFormat::adoptNumberFormat(const UnicodeString & fields,NumberFormat * formatToAdopt,UErrorCode & status)
```

Комментарий исходника

```
Allow the user to set the NumberFormat for several fields
It can be a single field like: "y"(year) or "M"(month)
It can be several field combined together: "yM"(year and month)
Note:
1 symbol field is enough for multiple symbol field (so "y" will override "yy", "yyy")
If the field is not numeric, then override has no effect (like "MMM" will use abbreviation, not numerical field)
Per field NumberFormat can also be cleared in {@see DateFormat::setNumberFormat(const NumberFormat& newNumberFormat)}

@param fields  the fields to override(like y)
@param formatToAdopt the NumbeferFormat used
@param status  Receives a status code, which will be U_ZERO_ERROR
               if the operation succeeds.
@stable ICU 54
```

<a id="sym-1826649"></a>

## SimpleDateFormat::getNumberFormatForField

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1178 · prototype

```
const NumberFormat * SimpleDateFormat::getNumberFormatForField(char16_t field) const
```

Комментарий исходника

```
Get the numbering system to be used for a particular field.
@param field The UDateFormatField to get
@stable ICU 54
```

<a id="sym-1826650"></a>

## SimpleDateFormat::isFieldUnitIgnored

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1191 · prototype

```
UBool SimpleDateFormat::isFieldUnitIgnored(UCalendarDateFields field) const
```

Комментарий исходника

```
This is for ICU internal use only. Please do not use.
Check whether the 'field' is smaller than all the fields covered in
pattern, return TRUE if it is. The sequence of calendar field,
from large to small is: ERA, YEAR, MONTH, DATE, AM_PM, HOUR, MINUTE,...
@param field    the calendar field need to check against
@return         TRUE if the 'field' is smaller than all the fields
                covered in pattern. FALSE otherwise.
@internal ICU 4.0
```

<a id="sym-1826651"></a>

## SimpleDateFormat::isFieldUnitIgnored

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1205 · prototype

```
UBool SimpleDateFormat::isFieldUnitIgnored(const UnicodeString & pattern,UCalendarDateFields field)
```

Комментарий исходника

```
This is for ICU internal use only. Please do not use.
Check whether the 'field' is smaller than all the fields covered in
pattern, return TRUE if it is. The sequence of calendar field,
from large to small is: ERA, YEAR, MONTH, DATE, AM_PM, HOUR, MINUTE,...
@param pattern  the pattern to check against
@param field    the calendar field need to check against
@return         TRUE if the 'field' is smaller than all the fields
                covered in pattern. FALSE otherwise.
@internal ICU 4.0
```

<a id="sym-1826652"></a>

## SimpleDateFormat::getSmpFmtLocale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1216 · prototype

```
const Locale & SimpleDateFormat::getSmpFmtLocale(void) const
```

Комментарий исходника

```
This is for ICU internal use only. Please do not use.
Get the locale of this simple date formatter.
It is used in DateIntervalFormat.

@return   locale in this simple date formatter
@internal ICU 4.0
```

<a id="sym-1826653"></a>

## SimpleDateFormat::initializeDefaultCentury

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1223 · prototype

```
void SimpleDateFormat::initializeDefaultCentury(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826654"></a>

## SimpleDateFormat::initializeBooleanAttributes

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1225 · prototype

```
void SimpleDateFormat::initializeBooleanAttributes(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826655"></a>

## SimpleDateFormat::SimpleDateFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1227 · prototype

```
SimpleDateFormat::SimpleDateFormat()
```

Вхождение вызова · строки 1227–1227

```
1227 В теле другой функции вызывается SimpleDateFormat(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1826656"></a>

## SimpleDateFormat::SimpleDateFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1237 · prototype

```
SimpleDateFormat::SimpleDateFormat(EStyle timeStyle,EStyle dateStyle,const Locale & locale,UErrorCode & status)
```

Комментарий исходника

```
Used by the DateFormat factory methods to construct a SimpleDateFormat.
@param timeStyle the time style.
@param dateStyle the date style.
@param locale    the given locale.
@param status    Output param set to success/failure code on
                 exit.
```

<a id="sym-1826657"></a>

## SimpleDateFormat::SimpleDateFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1247 · prototype

```
SimpleDateFormat::SimpleDateFormat(const Locale & locale,UErrorCode & status)
```

Комментарий исходника

```
Construct a SimpleDateFormat for the given locale.  If no resource data
is available, create an object of last resort, using hard-coded strings.
This is an internal method, called by DateFormat.  It should never fail.
@param locale    the given locale.
@param status    Output param set to success/failure code on
                 exit.
```

<a id="sym-1826658"></a>

## SimpleDateFormat::_format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1252 · prototype

```
UnicodeString & SimpleDateFormat::_format(Calendar & cal,UnicodeString & appendTo,FieldPositionHandler & handler,UErrorCode & status) const
```

Комментарий исходника

```
Hook called by format(... FieldPosition& ...) and format(...FieldPositionIterator&...)
```

<a id="sym-1826659"></a>

## SimpleDateFormat::subFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1270 · prototype

```
void SimpleDateFormat::subFormat(UnicodeString & appendTo,char16_t ch,int32_t count,UDisplayContext capitalizationContext,int32_t fieldNum,FieldPositionHandler & handler,Calendar & cal,UErrorCode & status) const
```

Комментарий исходника

```
Called by format() to format a single field.

@param appendTo  Output parameter to receive result.
                 Result is appended to existing contents.
@param ch        The format character we encountered in the pattern.
@param count     Number of characters in the current pattern symbol (e.g.,
                 "yyyy" in the pattern would result in a call to this function
                 with ch equal to 'y' and count equal to 4)
@param capitalizationContext Capitalization context for this date format.
@param fieldNum  Zero-based numbering of current field within the overall format.
@param handler   Records information about field positions.
@param cal       Calendar to use
@param status    Receives a status code, which will be U_ZERO_ERROR if the operation
                 succeeds.
```

<a id="sym-1826660"></a>

## SimpleDateFormat::zeroPaddingNumber

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1292 · prototype

```
void SimpleDateFormat::zeroPaddingNumber(const NumberFormat * currentNumberFormat,UnicodeString & appendTo,int32_t value,int32_t minDigits,int32_t maxDigits) const
```

Комментарий исходника

```
Used by subFormat() to format a numeric value.
Appends to toAppendTo a string representation of "value"
having a number of digits between "minDigits" and
"maxDigits".  Uses the DateFormat's NumberFormat.

@param currentNumberFormat
@param appendTo  Output parameter to receive result.
                 Formatted number is appended to existing contents.
@param value     Value to format.
@param minDigits Minimum number of digits the result should have
@param maxDigits Maximum number of digits the result should have
```

<a id="sym-1826661"></a>

## SimpleDateFormat::isNumeric

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1302 · prototype

```
UBool SimpleDateFormat::isNumeric(char16_t formatChar,int32_t count)
```

Комментарий исходника

```
Return true if the given format character, occuring count
times, represents a numeric field.
```

<a id="sym-1826662"></a>

## SimpleDateFormat::isAtNumericField

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1307 · prototype

```
UBool SimpleDateFormat::isAtNumericField(const UnicodeString & pattern,int32_t patternOffset)
```

Комментарий исходника

```
Returns TRUE if the patternOffset is at the start of a numeric field.
```

<a id="sym-1826663"></a>

## SimpleDateFormat::isAfterNonNumericField

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1312 · prototype

```
UBool SimpleDateFormat::isAfterNonNumericField(const UnicodeString & pattern,int32_t patternOffset)
```

Комментарий исходника

```
Returns TRUE if the patternOffset is right after a non-numeric field.
```

<a id="sym-1826664"></a>

## SimpleDateFormat::initializeCalendar

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1321 · prototype

```
Calendar * SimpleDateFormat::initializeCalendar(TimeZone * adoptZone,const Locale & locale,UErrorCode & status)
```

Комментарий исходника

```
initializes fCalendar from parameters.  Returns fCalendar as a convenience.
@param adoptZone  Zone to be adopted, or NULL for TimeZone::createDefault().
@param locale Locale of the calendar
@param status Error code
@return the newly constructed fCalendar
```

<a id="sym-1826665"></a>

## SimpleDateFormat::construct

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1332 · prototype

```
void SimpleDateFormat::construct(EStyle timeStyle,EStyle dateStyle,const Locale & locale,UErrorCode & status)
```

Комментарий исходника

```
Called by several of the constructors to load pattern data and formatting symbols
out of a resource bundle and initialize the locale based on it.
@param timeStyle     The time style, as passed to DateFormat::createDateInstance().
@param dateStyle     The date style, as passed to DateFormat::createTimeInstance().
@param locale        The locale to load the patterns from.
@param status        Filled in with an error code if loading the data from the
                     resources fails.
```

<a id="sym-1826666"></a>

## SimpleDateFormat::initialize

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1340 · prototype

```
void SimpleDateFormat::initialize(const Locale & locale,UErrorCode & status)
```

Комментарий исходника

```
Called by construct() and the various constructors to set up the SimpleDateFormat's
Calendar and NumberFormat objects.
@param locale    The locale for which we want a Calendar and a NumberFormat.
@param status    Filled in with an error code if creating either subobject fails.
```

<a id="sym-1826667"></a>

## SimpleDateFormat::matchString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1355 · prototype

```
int32_t SimpleDateFormat::matchString(const UnicodeString & text,int32_t start,UCalendarDateFields field,const UnicodeString * stringArray,int32_t stringArrayCount,const UnicodeString * monthPattern,Calendar & cal) const
```

Комментарий исходника

```
Private code-size reduction function used by subParse.
@param text the time text being parsed.
@param start where to start parsing.
@param field the date field being parsed.
@param stringArray the string array to parsed.
@param stringArrayCount the size of the array.
@param monthPattern pointer to leap month pattern, or NULL if none.
@param cal a Calendar set to the date and time to be formatted
           into a date/time string.
@return the new start position if matching succeeded; a negative number
indicating matching failure, otherwise.
```

<a id="sym-1826668"></a>

## SimpleDateFormat::matchQuarterString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1371 · prototype

```
int32_t SimpleDateFormat::matchQuarterString(const UnicodeString & text,int32_t start,UCalendarDateFields field,const UnicodeString * stringArray,int32_t stringArrayCount,Calendar & cal) const
```

Комментарий исходника

```
Private code-size reduction function used by subParse.
@param text the time text being parsed.
@param start where to start parsing.
@param field the date field being parsed.
@param stringArray the string array to parsed.
@param stringArrayCount the size of the array.
@param cal a Calendar set to the date and time to be formatted
           into a date/time string.
@return the new start position if matching succeeded; a negative number
indicating matching failure, otherwise.
```

<a id="sym-1826669"></a>

## SimpleDateFormat::matchDayPeriodStrings

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1377 · prototype

```
int32_t SimpleDateFormat::matchDayPeriodStrings(const UnicodeString & text,int32_t start,const UnicodeString * stringArray,int32_t stringArrayCount,int32_t & dayPeriod) const
```

Комментарий исходника

```
Used by subParse() to match localized day period strings.
```

<a id="sym-1826670"></a>

## SimpleDateFormat::matchLiterals

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1396 · prototype

```
UBool SimpleDateFormat::matchLiterals(const UnicodeString & pattern,int32_t & patternOffset,const UnicodeString & text,int32_t & textOffset,UBool whitespaceLenient,UBool partialMatchLenient,UBool oldLeniency)
```

Комментарий исходника

```
Private function used by subParse to match literal pattern text.

@param pattern the pattern string
@param patternOffset the starting offset into the pattern text. On
       outupt will be set the offset of the first non-literal character in the pattern
@param text the text being parsed
@param textOffset the starting offset into the text. On output
                  will be set to the offset of the character after the match
@param whitespaceLenient <code>TRUE</code> if whitespace parse is lenient, <code>FALSE</code> otherwise.
@param partialMatchLenient <code>TRUE</code> if partial match parse is lenient, <code>FALSE</code> otherwise.
@param oldLeniency <code>TRUE</code> if old leniency control is lenient, <code>FALSE</code> otherwise.

@return <code>TRUE</code> if the literal text could be matched, <code>FALSE</code> otherwise.
```

<a id="sym-1826671"></a>

## SimpleDateFormat::subParse

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1420 · prototype

```
int32_t SimpleDateFormat::subParse(const UnicodeString & text,int32_t & start,char16_t ch,int32_t count,UBool obeyCount,UBool allowNegative,UBool ambiguousYear[],int32_t & saveHebrewMonth,Calendar & cal,int32_t patLoc,MessageFormat * numericLeapMonthFormatter,UTimeZoneFormatTimeType * tzTimeType,int32_t * dayPeriod=NULL) const
```

Комментарий исходника

```
Private member function that converts the parsed date strings into
timeFields. Returns -start (for ParsePosition) if failed.
@param text the time text to be parsed.
@param start where to start parsing.
@param ch the pattern character for the date field text to be parsed.
@param count the count of a pattern character.
@param obeyCount if true then the count is strictly obeyed.
@param allowNegative
@param ambiguousYear If true then the two-digit year == the default start year.
@param saveHebrewMonth Used to hang onto month until year is known.
@param cal a Calendar set to the date and time to be formatted
           into a date/time string.
@param patLoc
@param numericLeapMonthFormatter If non-null, used to parse numeric leap months.
@param tzTimeType the type of parsed time zone - standard, daylight or unknown (output).
     This parameter can be NULL if caller does not need the information.
@return the new start position if matching succeeded; a negative number
indicating matching failure, otherwise.
```

<a id="sym-1826672"></a>

## SimpleDateFormat::parseInt

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1425 · prototype

```
void SimpleDateFormat::parseInt(const UnicodeString & text,Formattable & number,ParsePosition & pos,UBool allowNegative,const NumberFormat * fmt) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826673"></a>

## SimpleDateFormat::parseInt

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1431 · prototype

```
void SimpleDateFormat::parseInt(const UnicodeString & text,Formattable & number,int32_t maxDigits,ParsePosition & pos,UBool allowNegative,const NumberFormat * fmt) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826674"></a>

## SimpleDateFormat::checkIntSuffix

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1438 · prototype

```
int32_t SimpleDateFormat::checkIntSuffix(const UnicodeString & text,int32_t start,int32_t patLoc,UBool isNegative) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826675"></a>

## SimpleDateFormat::countDigits

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1449 · prototype

```
int32_t SimpleDateFormat::countDigits(const UnicodeString & text,int32_t start,int32_t end) const
```

Комментарий исходника

```
Counts number of digit code points in the specified text.

@param text  input text
@param start start index, inclusive
@param end   end index, exclusive
@return  number of digits found in the text in the specified range.
```

<a id="sym-1826676"></a>

## SimpleDateFormat::translatePattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1463 · prototype

```
void SimpleDateFormat::translatePattern(const UnicodeString & originalPattern,UnicodeString & translatedPattern,const UnicodeString & from,const UnicodeString & to,UErrorCode & status)
```

Комментарий исходника

```
Translate a pattern, mapping each character in the from string to the
corresponding character in the to string. Return an error if the original
pattern contains an unmapped character, or if a quote is unmatched.
Quoted (single quotes only) material is not translated.
@param originalPattern   the original pattern.
@param translatedPattern Output param to receive the translited pattern.
@param from              the characters to be translited from.
@param to                the characters to be translited to.
@param status            Receives a status code, which will be U_ZERO_ERROR
                         if the operation succeeds.
```

<a id="sym-1826677"></a>

## SimpleDateFormat::parseAmbiguousDatesAsAfter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1476 · prototype

```
void SimpleDateFormat::parseAmbiguousDatesAsAfter(UDate startDate,UErrorCode & status)
```

Комментарий исходника

```
Sets the starting date of the 100-year window that dates with 2-digit years
are considered to fall within.
@param startDate the start date
@param status    Receives a status code, which will be U_ZERO_ERROR
                 if the operation succeeds.
```

<a id="sym-1826678"></a>

## SimpleDateFormat::compareSimpleAffix

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1487 · prototype

```
int32_t SimpleDateFormat::compareSimpleAffix(const UnicodeString & affix,const UnicodeString & input,int32_t pos) const
```

Комментарий исходника

```
Return the length matched by the given affix, or -1 if none.
Runs of white space in the affix, match runs of white space in
the input.
@param affix pattern string, taken as a literal
@param input input text
@param pos offset into input at which to begin matching
@return length of input that matches, or -1 if match failure
```

<a id="sym-1826679"></a>

## SimpleDateFormat::skipPatternWhiteSpace

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1495 · prototype

```
int32_t SimpleDateFormat::skipPatternWhiteSpace(const UnicodeString & text,int32_t pos) const
```

Комментарий исходника

```
Skip over a run of zero or more Pattern_White_Space characters at
pos in text.
```

<a id="sym-1826680"></a>

## SimpleDateFormat::skipUWhiteSpace

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1501 · prototype

```
int32_t SimpleDateFormat::skipUWhiteSpace(const UnicodeString & text,int32_t pos) const
```

Комментарий исходника

```
Skip over a run of zero or more isUWhiteSpace() characters at pos
in text.
```

<a id="sym-1826681"></a>

## SimpleDateFormat::initFastNumberFormatters

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1506 · prototype

```
void SimpleDateFormat::initFastNumberFormatters(UErrorCode & status)
```

Комментарий исходника

```
Initialize LocalizedNumberFormatter instances used for speedup.
```

<a id="sym-1826682"></a>

## SimpleDateFormat::freeFastNumberFormatters

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1511 · prototype

```
void SimpleDateFormat::freeFastNumberFormatters()
```

Комментарий исходника

```
Delete the LocalizedNumberFormatter instances used for speedup.
```

<a id="sym-1826683"></a>

## SimpleDateFormat::initNumberFormatters

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1516 · prototype

```
void SimpleDateFormat::initNumberFormatters(const Locale & locale,UErrorCode & status)
```

Комментарий исходника

```
Initialize NumberFormat instances used for numbering system overrides.
```

<a id="sym-1826684"></a>

## SimpleDateFormat::processOverrideString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1521 · prototype

```
void SimpleDateFormat::processOverrideString(const Locale & locale,const UnicodeString & str,int8_t type,UErrorCode & status)
```

Комментарий исходника

```
Parse the given override string and set up structures for number formats
```

<a id="sym-1826685"></a>

## SimpleDateFormat::tzFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1536 · prototype

```
TimeZoneFormat * SimpleDateFormat::tzFormat(UErrorCode & status) const
```

Комментарий исходника

```
Lazy TimeZoneFormat instantiation, semantically const
```

<a id="sym-1826686"></a>

## SimpleDateFormat::getNumberFormatByIndex

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1538 · prototype

```
const NumberFormat * SimpleDateFormat::getNumberFormatByIndex(UDateFormatField index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826687"></a>

## SimpleDateFormat::getLevelFromChar

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1551 · prototype

```
int32_t SimpleDateFormat::getLevelFromChar(char16_t ch)
```

Комментарий исходника

```
Map calendar field letter into calendar field level.
```

<a id="sym-1826688"></a>

## SimpleDateFormat::isSyntaxChar

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1556 · prototype

```
UBool SimpleDateFormat::isSyntaxChar(char16_t ch)
```

Комментарий исходника

```
Tell if a character can be used to define a field in a format string.
```

<a id="sym-1826689"></a>

## SimpleDateFormat::parsePattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1607 · prototype

```
void SimpleDateFormat::parsePattern()
```

Комментарий исходника

```
Sets fHasMinutes and fHasSeconds.
```

<a id="sym-1826690"></a>

## SimpleDateFormat::NSOverride::free

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1618 · prototype

```
void SimpleDateFormat::NSOverride::free()
```

Реализация для этой записи пока не установлена.

<a id="sym-1826691"></a>

## SimpleDateFormat::NSOverride::NSOverride

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1619 · function

```
SimpleDateFormat::NSOverride::NSOverride()
```

AST · строки 1619–1620

```
1619 Инициализирует — : snf(NULL), hash(0), next(NULL)
1619 Пустое тело функции.
```

<a id="sym-1826692"></a>

## SimpleDateFormat::NSOverride::~NSOverride

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1621 · prototype

```
SimpleDateFormat::NSOverride::~NSOverride()
```

Реализация для этой записи пока не установлена.

<a id="sym-1826693"></a>

## SimpleDateFormat::get2DigitYearStart

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/smpdtfmt.h, строка 1650 · function

```
UDate SimpleDateFormat::get2DigitYearStart(UErrorCode &) const
```

AST · строки 1650–1653

```
1652 Возвращает fDefaultCenturyStart
```

<a id="sym-1826694"></a>

## CollationKey::CollationKey

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/sortkey.h, строка 108 · prototype

```
CollationKey::CollationKey()
```

Комментарий исходника

```
This creates an empty collation key based on the null string.  An empty
collation key contains no sorting information.  When comparing two empty
collation keys, the result is Collator::EQUAL.  Comparing empty collation key
with non-empty collation key is always Collator::LESS.
@stable ICU 2.0
```

<a id="sym-1826695"></a>

## CollationKey::CollationKey

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/sortkey.h, строка 117 · prototype

```
CollationKey::CollationKey(const uint8_t * values,int32_t count)
```

Комментарий исходника

```
Creates a collation key based on the collation key values.
@param values the collation key values
@param count number of collation key values, including trailing nulls.
@stable ICU 2.0
```

<a id="sym-1826696"></a>

## CollationKey::CollationKey

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/sortkey.h, строка 125 · prototype

```
CollationKey::CollationKey(const CollationKey & other)
```

Комментарий исходника

```
Copy constructor.
@param other    the object to be copied.
@stable ICU 2.0
```

<a id="sym-1826697"></a>

## CollationKey::~CollationKey

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/sortkey.h, строка 131 · prototype

```
CollationKey::~CollationKey()
```

Комментарий исходника

```
Sort key destructor.
@stable ICU 2.0
```

<a id="sym-1826698"></a>

## CollationKey::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/sortkey.h, строка 138 · prototype

```
const CollationKey & CollationKey::operator =(const CollationKey & other)
```

Комментарий исходника

```
Assignment operator
@param other    the object to be copied.
@stable ICU 2.0
```

<a id="sym-1826699"></a>

## CollationKey::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/sortkey.h, строка 146 · prototype

```
UBool CollationKey::operator ==(const CollationKey & source) const
```

Комментарий исходника

```
Compare if two collation keys are the same.
@param source the collation key to compare to.
@return Returns true if two collation keys are equal, false otherwise.
@stable ICU 2.0
```

<a id="sym-1826700"></a>

## CollationKey::operator !=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/sortkey.h, строка 154 · prototype

```
UBool CollationKey::operator !=(const CollationKey & source) const
```

[Разбор связанной реализации](symbols-1827.md#sym-1826717)

Комментарий исходника

```
Compare if two collation keys are not the same.
@param source the collation key to compare to.
@return Returns TRUE if two collation keys are different, FALSE otherwise.
@stable ICU 2.0
```

<a id="sym-1826701"></a>

## CollationKey::isBogus

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/sortkey.h, строка 163 · prototype

```
UBool CollationKey::isBogus(void) const
```

Комментарий исходника

```
Test to see if the key is in an invalid state. The key will be in an
invalid state if it couldn't allocate memory for some operation.
@return Returns TRUE if the key is in an invalid, FALSE otherwise.
@stable ICU 2.0
```

<a id="sym-1826702"></a>

## CollationKey::getByteArray

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/sortkey.h, строка 174 · prototype

```
const uint8_t * CollationKey::getByteArray(int32_t & count) const
```

[Разбор связанной реализации](symbols-1827.md#sym-1826719)

Комментарий исходника

```
Returns a pointer to the collation key values. The storage is owned
by the collation key and the pointer will become invalid if the key
is deleted.
@param count the output parameter of number of collation key values,
including any trailing nulls.
@return a pointer to the collation key values.
@stable ICU 2.0
```

<a id="sym-1826703"></a>

## CollationKey::toByteArray

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/sortkey.h, строка 184 · prototype

```
uint8_t * CollationKey::toByteArray(int32_t & count) const
```

Комментарий исходника

```
Extracts the collation key values into a new array. The caller owns
this storage and should free it.
@param count the output parameter of number of collation key values,
including any trailing nulls.
@obsolete ICU 2.6. Use getByteArray instead since this API will be removed in that release.
```

<a id="sym-1826704"></a>

## CollationKey::compareTo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/sortkey.h, строка 197 · prototype

```
Collator::EComparisonResult CollationKey::compareTo(const CollationKey & target) const
```

Комментарий исходника

```
Convenience method which does a string(bit-wise) comparison of the
two collation keys.
@param target target collation key to be compared with
@return Returns Collator::LESS if sourceKey &lt; targetKey,
Collator::GREATER if sourceKey > targetKey and Collator::EQUAL
otherwise.
@deprecated ICU 2.6 use the overload with error code
```

<a id="sym-1826705"></a>

## CollationKey::compareTo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/sortkey.h, строка 210 · prototype

```
UCollationResult CollationKey::compareTo(const CollationKey & target,UErrorCode & status) const
```

Комментарий исходника

```
Convenience method which does a string(bit-wise) comparison of the
two collation keys.
@param target target collation key to be compared with
@param status error code
@return Returns UCOL_LESS if sourceKey &lt; targetKey,
UCOL_GREATER if sourceKey > targetKey and UCOL_EQUAL
otherwise.
@stable ICU 2.6
```

<a id="sym-1826706"></a>

## CollationKey::hashCode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/sortkey.h, строка 232 · prototype

```
int32_t CollationKey::hashCode(void) const
```

Комментарий исходника

```
Creates an integer that is unique to the collation key.  NOTE: this
is not the same as String.hashCode.
<p>Example of use:
<pre>
.    UErrorCode status = U_ZERO_ERROR;
.    Collator *myCollation = Collator::createInstance(Locale::US, status);
.    if (U_FAILURE(status)) return;
.    CollationKey key1, key2;
.    UErrorCode status1 = U_ZERO_ERROR, status2 = U_ZERO_ERROR;
.    myCollation->getCollationKey("abc", key1, status1);
.    if (U_FAILURE(status1)) { delete myCollation; return; }
.    myCollation->getCollationKey("ABC", key2, status2);
.    if (U_FAILURE(status2)) { delete myCollation; return; }
.    // key1.hashCode() != key2.hashCode()
</pre>
@return the hash value based on the string's collation order.
@see UnicodeString#hashCode
@stable ICU 2.0
```

<a id="sym-1826707"></a>

## CollationKey::getDynamicClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/sortkey.h, строка 238 · prototype

```
UClassID CollationKey::getDynamicClassID() const
```

Комментарий исходника

```
ICU "poor man's RTTI", returns a UClassID for the actual class.
@stable ICU 2.2
```

<a id="sym-1826708"></a>

## CollationKey::getStaticClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/sortkey.h, строка 244 · prototype

```
UClassID U_EXPORT2 CollationKey::getStaticClassID()
```

Комментарий исходника

```
ICU "poor man's RTTI", returns a UClassID for this class.
@stable ICU 2.2
```

<a id="sym-1826709"></a>

## CollationKey::reallocate

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/sortkey.h, строка 252 · prototype

```
uint8_t * CollationKey::reallocate(int32_t newCapacity,int32_t length)
```

Комментарий исходника

```
Replaces the current bytes buffer with a new one of newCapacity
and copies length bytes from the old buffer to the new one.
@return the new buffer, or NULL if the allocation failed
```

<a id="sym-1826710"></a>

## CollationKey::setLength

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/sortkey.h, строка 256 · prototype

```
void CollationKey::setLength(int32_t newLength)
```

Комментарий исходника

```
Set a new length for a new sort key in the existing fBytes.
```

<a id="sym-1826711"></a>

## CollationKey::getBytes

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/sortkey.h, строка 258 · function

```
uint8_t * CollationKey::getBytes()
```

AST · строки 258–260

```
259 Возвращает (fFlagAndLength >= 0) ? fUnion.fStackBuffer : fUnion.fFields.fBytes
```

<a id="sym-1826712"></a>

## CollationKey::getBytes

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/sortkey.h, строка 261 · function

```
const uint8_t * CollationKey::getBytes() const
```

AST · строки 261–263

```
262 Возвращает (fFlagAndLength >= 0) ? fUnion.fStackBuffer : fUnion.fFields.fBytes
```

<a id="sym-1826713"></a>

## CollationKey::getCapacity

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/sortkey.h, строка 264 · function

```
int32_t CollationKey::getCapacity() const
```

AST · строки 264–266

```
265 Возвращает (fFlagAndLength >= 0) ? (int32_t)sizeof(fUnion) : fUnion.fFields.fCapacity
```

<a id="sym-1826714"></a>

## CollationKey::getLength

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/sortkey.h, строка 267 · function

```
int32_t CollationKey::getLength() const
```

AST · строки 267–267

```
267 Возвращает fFlagAndLength & 0x7fffffff
```

<a id="sym-1826715"></a>

## CollationKey::setToBogus

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/sortkey.h, строка 273 · prototype

```
CollationKey & CollationKey::setToBogus(void)
```

Комментарий исходника

```
Set the CollationKey to a "bogus" or invalid state
@return this CollationKey
```

<a id="sym-1826716"></a>

## CollationKey::reset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/sortkey.h, строка 278 · prototype

```
CollationKey & CollationKey::reset(void)
```

Комментарий исходника

```
Resets this CollationKey to an empty state
@return this CollationKey
```

<a id="sym-1826717"></a>

## CollationKey::operator !=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/sortkey.h, строка 318 · function

```
UBool CollationKey::operator !=(const CollationKey & other) const
```

AST · строки 318–321

```
320 Возвращает !(*this == other)
```

<a id="sym-1826718"></a>

## CollationKey::isBogus

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/sortkey.h, строка 324 · function

```
UBool CollationKey::isBogus() const
```

Результат определяет оператор == для левого операнда fHashCode и правого операнда 2.

AST · строки 324–327

```
326 Возвращает fHashCode == 2
```

<a id="sym-1826719"></a>

## CollationKey::getByteArray

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/sortkey.h, строка 330 · function

```
const uint8_t * CollationKey::getByteArray(int32_t & count) const
```

AST · строки 330–334

```
332 Записывает в count значение getLength()
333 Возвращает getBytes()
```

<a id="sym-1826720"></a>

## StringEnumeration::~StringEnumeration

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/strenum.h, строка 63 · prototype

```
StringEnumeration::~StringEnumeration()
```

Комментарий исходника

```
Destructor.
@stable ICU 2.4
```

<a id="sym-1826721"></a>

## StringEnumeration::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/strenum.h, строка 80 · prototype

```
StringEnumeration * StringEnumeration::clone() const
```

Комментарий исходника

```
Clone this object, an instance of a subclass of StringEnumeration.
Clones can be used concurrently in multiple threads.
If a subclass does not implement clone(), or if an error occurs,
then NULL is returned.
The clone functions in all subclasses return a base class pointer
because some compilers do not support covariant (same-as-this)
return types; cast to the appropriate subclass if necessary.
The caller must delete the clone.

@return a clone of this object

@see getDynamicClassID
@stable ICU 2.8
```

<a id="sym-1826722"></a>

## StringEnumeration::count

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/strenum.h, строка 99 · prototype

```
int32_t StringEnumeration::count(UErrorCode & status) const
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1826723"></a>

## StringEnumeration::next

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/strenum.h, строка 131 · prototype

```
const char * StringEnumeration::next(int32_t * resultLength,UErrorCode & status)
```

Комментарий исходника

```
<p>Returns the next element as a NUL-terminated char*.  If there
are no more elements, returns NULL.  If the resultLength pointer
is not NULL, the length of the string (not counting the
terminating NUL) is returned at that address.  If an error
status is returned, the value at resultLength is undefined.</p>

<p>The returned pointer is owned by this iterator and must not be
deleted by the caller.  The pointer is valid until the next call
to next, unext, snext, reset, or the enumerator's destructor.</p>

<p>If the iterator is out of sync with its service, status is set
to U_ENUM_OUT_OF_SYNC_ERROR and NULL is returned.</p>

<p>If the native service string is a char16_t* string, it is
converted to char* with the invariant converter.  If the
conversion fails (because a character cannot be converted) then
status is set to U_INVARIANT_CONVERSION_ERROR and the return
value is undefined (though not NULL).</p>

Starting with ICU 2.8, the default implementation calls snext()
and handles the conversion.
Either next() or snext() must be implemented differently by a subclass.

@param status the error code.
@param resultLength a pointer to receive the length, can be NULL.
@return a pointer to the string, or NULL.

@stable ICU 2.4
```

<a id="sym-1826724"></a>

## StringEnumeration::unext

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/strenum.h, строка 156 · prototype

```
const char16_t * StringEnumeration::unext(int32_t * resultLength,UErrorCode & status)
```

Комментарий исходника

```
<p>Returns the next element as a NUL-terminated char16_t*.  If there
are no more elements, returns NULL.  If the resultLength pointer
is not NULL, the length of the string (not counting the
terminating NUL) is returned at that address.  If an error
status is returned, the value at resultLength is undefined.</p>

<p>The returned pointer is owned by this iterator and must not be
deleted by the caller.  The pointer is valid until the next call
to next, unext, snext, reset, or the enumerator's destructor.</p>

<p>If the iterator is out of sync with its service, status is set
to U_ENUM_OUT_OF_SYNC_ERROR and NULL is returned.</p>

Starting with ICU 2.8, the default implementation calls snext()
and handles the conversion.

@param status the error code.
@param resultLength a ponter to receive the length, can be NULL.
@return a pointer to the string, or NULL.

@stable ICU 2.4
```

<a id="sym-1826725"></a>

## StringEnumeration::snext

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/strenum.h, строка 178 · prototype

```
const UnicodeString * StringEnumeration::snext(UErrorCode & status)
```

Комментарий исходника

```
<p>Returns the next element a UnicodeString*.  If there are no
more elements, returns NULL.</p>

<p>The returned pointer is owned by this iterator and must not be
deleted by the caller.  The pointer is valid until the next call
to next, unext, snext, reset, or the enumerator's destructor.</p>

<p>If the iterator is out of sync with its service, status is set
to U_ENUM_OUT_OF_SYNC_ERROR and NULL is returned.</p>

Starting with ICU 2.8, the default implementation calls next()
and handles the conversion.
Either next() or snext() must be implemented differently by a subclass.

@param status the error code.
@return a pointer to the string, or NULL.

@stable ICU 2.4
```

<a id="sym-1826726"></a>

## StringEnumeration::reset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/strenum.h, строка 192 · prototype

```
void StringEnumeration::reset(UErrorCode & status)
```

Явное объявление · строки 192–192

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1826727"></a>

## StringEnumeration::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/strenum.h, строка 201 · prototype

```
UBool StringEnumeration::operator ==(const StringEnumeration & that) const
```

Комментарий исходника

```
Compares this enumeration to other to check if both are equal

@param that The other string enumeration to compare this object to
@return TRUE if the enumerations are equal. FALSE if not.
@stable ICU 3.6
```

<a id="sym-1826728"></a>

## StringEnumeration::operator !=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/strenum.h, строка 209 · prototype

```
UBool StringEnumeration::operator !=(const StringEnumeration & that) const
```

Комментарий исходника

```
Compares this enumeration to other to check if both are not equal

@param that The other string enumeration to compare this object to
@return TRUE if the enumerations are equal. FALSE if not.
@stable ICU 3.6
```

<a id="sym-1826729"></a>

## StringEnumeration::StringEnumeration

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/strenum.h, строка 238 · prototype

```
StringEnumeration::StringEnumeration()
```

Комментарий исходника

```
Default constructor for use with default implementations and subclasses.
@stable ICU 2.8
```

<a id="sym-1826730"></a>

## StringEnumeration::ensureCharsCapacity

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/strenum.h, строка 248 · prototype

```
void StringEnumeration::ensureCharsCapacity(int32_t capacity,UErrorCode & status)
```

Комментарий исходника

```
Ensures that chars is at least as large as the requested capacity.
For use with default implementations and subclasses.

@param capacity Requested capacity.
@param status ICU in/out error code.
@stable ICU 2.8
```

<a id="sym-1826731"></a>

## StringEnumeration::setChars

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/strenum.h, строка 272 · prototype

```
UnicodeString * StringEnumeration::setChars(const char * s,int32_t length,UErrorCode & status)
```

Комментарий исходника

```
Converts s to Unicode and sets unistr to the result.
For use with default implementations and subclasses,
especially for implementations of snext() in terms of next().
This is provided with a helper function instead of a default implementation
of snext() to avoid potential infinite loops between next() and snext().

For example:
\code
const UnicodeString* snext(UErrorCode& status) {
  int32_t resultLength=0;
  const char *s=next(&resultLength, status);
  return setChars(s, resultLength, status);
}
\endcode

@param s String to be converted to Unicode.
@param length Length of the string.
@param status ICU in/out error code.
@return A pointer to unistr.
@stable ICU 2.8
```

<a id="sym-1826732"></a>

## StringPiece::StringPiece

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringpiece.h, строка 64 · function

```
StringPiece::StringPiece()
```

AST · строки 64–64

```
64 Инициализирует — : ptr_(NULL), length_(0)
64 Пустое тело функции.
```

<a id="sym-1826733"></a>

## StringPiece::StringPiece

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringpiece.h, строка 70 · prototype

```
StringPiece::StringPiece(const char * str)
```

Комментарий исходника

```
Constructs from a NUL-terminated const char * pointer.
@param str a NUL-terminated const char * pointer
@stable ICU 4.2
```

<a id="sym-1826734"></a>

## StringPiece::StringPiece

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringpiece.h, строка 75 · function

```
StringPiece::StringPiece(const std::string & str)
```

AST · строки 75–76

```
76 Инициализирует — : ptr_(str.data()), length_(static_cast<int32_t>(str.size()))
76 Пустое тело функции.
```

<a id="sym-1826735"></a>

## StringPiece::StringPiece

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringpiece.h, строка 83 · function

```
StringPiece::StringPiece(const char * offset,int32_t len)
```

AST · строки 83–83

```
83 Инициализирует — : ptr_(offset), length_(len)
83 Пустое тело функции.
```

<a id="sym-1826736"></a>

## StringPiece::StringPiece

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringpiece.h, строка 90 · prototype

```
StringPiece::StringPiece(const StringPiece & x,int32_t pos)
```

Комментарий исходника

```
Substring of another StringPiece.
@param x the other StringPiece
@param pos start position in x; must be non-negative and <= x.length().
@stable ICU 4.2
```

<a id="sym-1826737"></a>

## StringPiece::StringPiece

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringpiece.h, строка 99 · prototype

```
StringPiece::StringPiece(const StringPiece & x,int32_t pos,int32_t len)
```

Комментарий исходника

```
Substring of another StringPiece.
@param x the other StringPiece
@param pos start position in x; must be non-negative and <= x.length().
@param len length of the substring;
           must be non-negative and will be pinned to at most x.length() - pos.
@stable ICU 4.2
```

<a id="sym-1826738"></a>

## StringPiece::data

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringpiece.h, строка 111 · function

```
const char * StringPiece::data() const
```

AST · строки 111–111

```
111 Возвращает ptr_
```

<a id="sym-1826739"></a>

## StringPiece::size

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringpiece.h, строка 117 · function

```
int32_t StringPiece::size() const
```

AST · строки 117–117

```
117 Возвращает length_
```

<a id="sym-1826740"></a>

## StringPiece::length

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringpiece.h, строка 123 · function

```
int32_t StringPiece::length() const
```

AST · строки 123–123

```
123 Возвращает length_
```

<a id="sym-1826741"></a>

## StringPiece::empty

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringpiece.h, строка 129 · function

```
UBool StringPiece::empty() const
```

Результат определяет оператор == для левого операнда length_ и правого операнда 0.

AST · строки 129–129

```
129 Возвращает length_ == 0
```

<a id="sym-1826742"></a>

## StringPiece::clear

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringpiece.h, строка 135 · function

```
void StringPiece::clear()
```

AST · строки 135–135

```
135 Записывает в ptr_ значение NULL
135 Записывает в length_ значение 0
```

<a id="sym-1826743"></a>

## StringPiece::set

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringpiece.h, строка 143 · function

```
void StringPiece::set(const char * xdata,int32_t len)
```

AST · строки 143–143

```
143 Записывает в ptr_ значение xdata
143 Записывает в length_ значение len
```

<a id="sym-1826744"></a>

## StringPiece::set

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringpiece.h, строка 150 · prototype

```
void StringPiece::set(const char * str)
```

Комментарий исходника

```
Reset the stringpiece to refer to new data.
@param str a pointer to a NUL-terminated string. 
@stable ICU 4.8
```

<a id="sym-1826745"></a>

## StringPiece::remove_prefix

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringpiece.h, строка 157 · function

```
void StringPiece::remove_prefix(int32_t n)
```

AST · строки 157–165

```
158 Если (n >= 0)
159   Если (n > length_)
160     Записывает в n значение length_
162   Обновляет ptr_ операцией += с n
163   Обновляет length_ операцией -= с n
```

<a id="sym-1826746"></a>

## StringPiece::remove_suffix

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringpiece.h, строка 172 · function

```
void StringPiece::remove_suffix(int32_t n)
```

AST · строки 172–180

```
173 Если (n >= 0)
174   Если (n <= length_)
175     Обновляет length_ операцией -= с n
176   Иначе
177     Записывает в length_ значение 0
```

<a id="sym-1826747"></a>

## StringPiece::substr

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringpiece.h, строка 196 · function

```
StringPiece StringPiece::substr(int32_t pos,int32_t len=npos) const
```

Возвращает результат StringPiece с аргументами *this, pos, len. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–198

```
197 Возвращает StringPiece(*this, pos, len)
```

<a id="sym-1826748"></a>

## operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringpiece.h, строка 209 · prototype

```
U_EXPORT UBool U_EXPORT2 operator ==(const StringPiece & x,const StringPiece & y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826749"></a>

## operator !=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringpiece.h, строка 218 · function

```
UBool operator !=(const StringPiece & x,const StringPiece & y)
```

AST · строки 218–220

```
219 Возвращает !(x == y)
```

<a id="sym-1826750"></a>

## StringTrieBuilder::hashNode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 69 · prototype

```
int32_t StringTrieBuilder::hashNode(const void * node)
```

Комментарий исходника

```
@internal
```

<a id="sym-1826751"></a>

## StringTrieBuilder::equalNodes

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 71 · prototype

```
UBool StringTrieBuilder::equalNodes(const void * left,const void * right)
```

Комментарий исходника

```
@internal
```

<a id="sym-1826752"></a>

## StringTrieBuilder::StringTrieBuilder

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 78 · prototype

```
StringTrieBuilder::StringTrieBuilder()
```

Комментарий исходника

```
@internal
```

<a id="sym-1826753"></a>

## StringTrieBuilder::~StringTrieBuilder

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 80 · prototype

```
StringTrieBuilder::~StringTrieBuilder()
```

Комментарий исходника

```
@internal
```

<a id="sym-1826754"></a>

## StringTrieBuilder::createCompactBuilder

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 84 · prototype

```
void StringTrieBuilder::createCompactBuilder(int32_t sizeGuess,UErrorCode & errorCode)
```

Комментарий исходника

```
@internal
```

<a id="sym-1826755"></a>

## StringTrieBuilder::deleteCompactBuilder

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 86 · prototype

```
void StringTrieBuilder::deleteCompactBuilder()
```

Комментарий исходника

```
@internal
```

<a id="sym-1826756"></a>

## StringTrieBuilder::build

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 89 · prototype

```
void StringTrieBuilder::build(UStringTrieBuildOption buildOption,int32_t elementsLength,UErrorCode & errorCode)
```

Комментарий исходника

```
@internal
```

<a id="sym-1826757"></a>

## StringTrieBuilder::writeNode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 92 · prototype

```
int32_t StringTrieBuilder::writeNode(int32_t start,int32_t limit,int32_t unitIndex)
```

Комментарий исходника

```
@internal
```

<a id="sym-1826758"></a>

## StringTrieBuilder::writeBranchSubNode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 94 · prototype

```
int32_t StringTrieBuilder::writeBranchSubNode(int32_t start,int32_t limit,int32_t unitIndex,int32_t length)
```

Комментарий исходника

```
@internal
```

<a id="sym-1826759"></a>

## StringTrieBuilder::makeNode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 101 · prototype

```
Node * StringTrieBuilder::makeNode(int32_t start,int32_t limit,int32_t unitIndex,UErrorCode & errorCode)
```

Комментарий исходника

```
@internal
```

<a id="sym-1826760"></a>

## StringTrieBuilder::makeBranchSubNode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 103 · prototype

```
Node * StringTrieBuilder::makeBranchSubNode(int32_t start,int32_t limit,int32_t unitIndex,int32_t length,UErrorCode & errorCode)
```

Комментарий исходника

```
@internal
```

<a id="sym-1826761"></a>

## StringTrieBuilder::getElementStringLength

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 108 · prototype

```
int32_t StringTrieBuilder::getElementStringLength(int32_t i) const
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1826762"></a>

## StringTrieBuilder::getElementUnit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 110 · prototype

```
char16_t StringTrieBuilder::getElementUnit(int32_t i,int32_t unitIndex) const
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1826763"></a>

## StringTrieBuilder::getElementValue

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 112 · prototype

```
int32_t StringTrieBuilder::getElementValue(int32_t i) const
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1826764"></a>

## StringTrieBuilder::getLimitOfLinearMatch

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 117 · prototype

```
int32_t StringTrieBuilder::getLimitOfLinearMatch(int32_t first,int32_t last,int32_t unitIndex) const
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1826765"></a>

## StringTrieBuilder::countElementUnits

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 121 · prototype

```
int32_t StringTrieBuilder::countElementUnits(int32_t start,int32_t limit,int32_t unitIndex) const
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1826766"></a>

## StringTrieBuilder::skipElementsBySomeUnits

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 123 · prototype

```
int32_t StringTrieBuilder::skipElementsBySomeUnits(int32_t i,int32_t unitIndex,int32_t count) const
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1826767"></a>

## StringTrieBuilder::indexOfElementWithNextUnit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 125 · prototype

```
int32_t StringTrieBuilder::indexOfElementWithNextUnit(int32_t i,int32_t unitIndex,char16_t unit) const
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1826768"></a>

## StringTrieBuilder::matchNodesCanHaveValues

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 128 · prototype

```
UBool StringTrieBuilder::matchNodesCanHaveValues() const
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1826769"></a>

## StringTrieBuilder::getMaxBranchLinearSubNodeLength

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 131 · prototype

```
int32_t StringTrieBuilder::getMaxBranchLinearSubNodeLength() const
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1826770"></a>

## StringTrieBuilder::getMinLinearMatch

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 133 · prototype

```
int32_t StringTrieBuilder::getMinLinearMatch() const
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1826771"></a>

## StringTrieBuilder::getMaxLinearMatchLength

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 135 · prototype

```
int32_t StringTrieBuilder::getMaxLinearMatchLength() const
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1826772"></a>

## StringTrieBuilder::registerNode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 157 · prototype

```
Node * StringTrieBuilder::registerNode(Node * newNode,UErrorCode & errorCode)
```

Комментарий исходника

```
Makes sure that there is only one unique node registered that is
equivalent to newNode.
@param newNode Input node. The builder takes ownership.
@param errorCode ICU in/out UErrorCode.
Set to U_MEMORY_ALLOCATION_ERROR if it was success but newNode==NULL.
@return newNode if it is the first of its kind, or
        an equivalent node if newNode is a duplicate.
@internal
```

<a id="sym-1826773"></a>

## StringTrieBuilder::registerFinalValue

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 168 · prototype

```
Node * StringTrieBuilder::registerFinalValue(int32_t value,UErrorCode & errorCode)
```

Комментарий исходника

```
Makes sure that there is only one unique FinalValueNode registered
with this value.
Avoids creating a node if the value is a duplicate.
@param value A final value.
@param errorCode ICU in/out UErrorCode.
Set to U_MEMORY_ALLOCATION_ERROR if it was success but newNode==NULL.
@return A FinalValueNode with the given value.
@internal
```

<a id="sym-1826774"></a>

## StringTrieBuilder::Node::Node

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 199 · function

```
StringTrieBuilder::Node::Node(int32_t initialHash)
```

AST · строки 199–199

```
199 Инициализирует — : hash(initialHash), offset(0)
199 Пустое тело функции.
```

<a id="sym-1826775"></a>

## StringTrieBuilder::Node::hashCode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 200 · function

```
int32_t StringTrieBuilder::Node::hashCode() const
```

AST · строки 200–200

```
200 Возвращает hash
```

<a id="sym-1826776"></a>

## StringTrieBuilder::Node::hashCode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 202 · function

```
int32_t StringTrieBuilder::Node::hashCode(const Node * node)
```

AST · строки 202–202

```
202 Возвращает node==NULL ? 0 : node->hashCode()
```

<a id="sym-1826777"></a>

## StringTrieBuilder::Node::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 204 · prototype

```
UBool StringTrieBuilder::Node::operator ==(const Node & other) const
```

Комментарий исходника

```
Base class operator==() compares the actual class types.
```

<a id="sym-1826778"></a>

## StringTrieBuilder::Node::operator !=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 205 · function

```
UBool StringTrieBuilder::Node::operator !=(const Node & other) const
```

AST · строки 205–205

```
205 Возвращает !operator==(other)
```

<a id="sym-1826779"></a>

## StringTrieBuilder::Node::markRightEdgesFirst

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 233 · prototype

```
int32_t StringTrieBuilder::Node::markRightEdgesFirst(int32_t edgeNumber)
```

Комментарий исходника

```
Traverses the Node graph and numbers branch edges, with rightmost edges first.
This is to avoid writing a duplicate node twice.

Branch nodes in this trie data structure are not symmetric.
Most branch edges "jump" to other nodes but the rightmost branch edges
just continue without a jump.
Therefore, write() must write the rightmost branch edge last
(trie units are written backwards), and must write it at that point even if
it is a duplicate of a node previously written elsewhere.

This function visits and marks right branch edges first.
Edges are numbered with increasingly negative values because we share the
offset field which gets positive values when nodes are written.
A branch edge also remembers the first number for any of its edges.

When a further-left branch edge has a number in the range of the rightmost
edge's numbers, then it will be written as part of the required right edge
and we can avoid writing it first.

After root.markRightEdgesFirst(-1) the offsets of all nodes are negative
edge numbers.

@param edgeNumber The first edge number for this node and its sub-nodes.
@return An edge number that is at least the maximum-negative
        of the input edge number and the numbers of this node and all of its sub-nodes.
```

<a id="sym-1826780"></a>

## StringTrieBuilder::Node::write

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 235 · prototype

```
void StringTrieBuilder::Node::write(StringTrieBuilder & builder)
```

Явное объявление · строки 235–235

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1826781"></a>

## StringTrieBuilder::Node::writeUnlessInsideRightEdge

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 237 · function

```
void StringTrieBuilder::Node::writeUnlessInsideRightEdge(int32_t firstRight,int32_t lastRight,StringTrieBuilder & builder)
```

AST · строки 237–247

```
244 Если (offset<0 && (offset<lastRight || firstRight<offset))
245   Вызывает write(builder)
```

<a id="sym-1826782"></a>

## StringTrieBuilder::Node::getOffset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 248 · function

```
int32_t StringTrieBuilder::Node::getOffset() const
```

AST · строки 248–248

```
248 Возвращает offset
```

<a id="sym-1826783"></a>

## StringTrieBuilder::FinalValueNode::FinalValueNode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 264 · function

```
StringTrieBuilder::FinalValueNode::FinalValueNode(int32_t v)
```

AST · строки 264–264

```
264 Инициализирует — : Node(0x111111u*37u+v), value(v)
264 Пустое тело функции.
```

<a id="sym-1826784"></a>

## StringTrieBuilder::FinalValueNode::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 265 · prototype

```
UBool StringTrieBuilder::FinalValueNode::operator ==(const Node & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826785"></a>

## StringTrieBuilder::FinalValueNode::write

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 266 · prototype

```
void StringTrieBuilder::FinalValueNode::write(StringTrieBuilder & builder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826786"></a>

## StringTrieBuilder::ValueNode::ValueNode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 279 · function

```
StringTrieBuilder::ValueNode::ValueNode(int32_t initialHash)
```

AST · строки 279–279

```
279 Инициализирует — : Node(initialHash), hasValue(FALSE), value(0)
279 Пустое тело функции.
```

<a id="sym-1826787"></a>

## StringTrieBuilder::ValueNode::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 280 · prototype

```
UBool StringTrieBuilder::ValueNode::operator ==(const Node & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826788"></a>

## StringTrieBuilder::ValueNode::setValue

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 281 · function

```
void StringTrieBuilder::ValueNode::setValue(int32_t v)
```

AST · строки 281–285

```
282 Записывает в hasValue значение TRUE
283 Записывает в value значение v
284 Записывает в hash значение hash*37u+v
```

<a id="sym-1826789"></a>

## StringTrieBuilder::IntermediateValueNode::IntermediateValueNode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 297 · function

```
StringTrieBuilder::IntermediateValueNode::IntermediateValueNode(int32_t v,Node * nextNode)
```

AST · строки 297–298

```
298 Инициализирует — : ValueNode(0x222222u*37u+hashCode(nextNode)), next(nextNode)
298 Вызывает setValue(v)
```

<a id="sym-1826790"></a>

## StringTrieBuilder::IntermediateValueNode::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 299 · prototype

```
UBool StringTrieBuilder::IntermediateValueNode::operator ==(const Node & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826791"></a>

## StringTrieBuilder::IntermediateValueNode::markRightEdgesFirst

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 300 · prototype

```
int32_t StringTrieBuilder::IntermediateValueNode::markRightEdgesFirst(int32_t edgeNumber)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826792"></a>

## StringTrieBuilder::IntermediateValueNode::write

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 301 · prototype

```
void StringTrieBuilder::IntermediateValueNode::write(StringTrieBuilder & builder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826793"></a>

## StringTrieBuilder::LinearMatchNode::LinearMatchNode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 314 · function

```
StringTrieBuilder::LinearMatchNode::LinearMatchNode(int32_t len,Node * nextNode)
```

AST · строки 314–316

```
315 Инициализирует — : ValueNode((0x333333u*37u+len)*37u+hashCode(nextNode)), length(len), next(nextNode)
316 Пустое тело функции.
```

<a id="sym-1826794"></a>

## StringTrieBuilder::LinearMatchNode::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 317 · prototype

```
UBool StringTrieBuilder::LinearMatchNode::operator ==(const Node & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826795"></a>

## StringTrieBuilder::LinearMatchNode::markRightEdgesFirst

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 318 · prototype

```
int32_t StringTrieBuilder::LinearMatchNode::markRightEdgesFirst(int32_t edgeNumber)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826796"></a>

## StringTrieBuilder::BranchNode::BranchNode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 330 · function

```
StringTrieBuilder::BranchNode::BranchNode(int32_t initialHash)
```

AST · строки 330–330

```
330 Инициализирует — : Node(initialHash)
330 Пустое тело функции.
```

<a id="sym-1826797"></a>

## StringTrieBuilder::ListBranchNode::ListBranchNode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 340 · function

```
StringTrieBuilder::ListBranchNode::ListBranchNode()
```

AST · строки 340–340

```
340 Инициализирует — : BranchNode(0x444444), length(0)
340 Пустое тело функции.
```

<a id="sym-1826798"></a>

## StringTrieBuilder::ListBranchNode::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 341 · prototype

```
UBool StringTrieBuilder::ListBranchNode::operator ==(const Node & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826799"></a>

## StringTrieBuilder::ListBranchNode::markRightEdgesFirst

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 342 · prototype

```
int32_t StringTrieBuilder::ListBranchNode::markRightEdgesFirst(int32_t edgeNumber)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826800"></a>

## StringTrieBuilder::ListBranchNode::write

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 343 · prototype

```
void StringTrieBuilder::ListBranchNode::write(StringTrieBuilder & builder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826801"></a>

## StringTrieBuilder::ListBranchNode::add

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 345 · function

```
void StringTrieBuilder::ListBranchNode::add(int32_t c,int32_t value)
```

AST · строки 345–351

```
346 Записывает в units[length] значение (char16_t)c
347 Записывает в equal[length] значение NULL
348 Записывает в values[length] значение value
349 Операция — ++length
350 Записывает в hash значение (hash*37u+c)*37u+value
```

<a id="sym-1826802"></a>

## StringTrieBuilder::ListBranchNode::add

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 353 · function

```
void StringTrieBuilder::ListBranchNode::add(int32_t c,Node * node)
```

AST · строки 353–359

```
354 Записывает в units[length] значение (char16_t)c
355 Записывает в equal[length] значение node
356 Записывает в values[length] значение 0
357 Операция — ++length
358 Записывает в hash значение (hash*37u+c)*37u+hashCode(node)
```

<a id="sym-1826803"></a>

## StringTrieBuilder::SplitBranchNode::SplitBranchNode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 372 · function

```
StringTrieBuilder::SplitBranchNode::SplitBranchNode(char16_t middleUnit,Node * lessThanNode,Node * greaterOrEqualNode)
```

AST · строки 372–375

```
373 Инициализирует — : BranchNode(((0x555555u*37u+middleUnit)*37u+ hashCode(lessThanNode))*37u+hashCode(greaterOrEqualNode)), unit(middleUnit), lessThan(lessThanNode), greaterOrEqual(greaterOrEqualNode)
375 Пустое тело функции.
```

<a id="sym-1826804"></a>

## StringTrieBuilder::SplitBranchNode::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 376 · prototype

```
UBool StringTrieBuilder::SplitBranchNode::operator ==(const Node & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826805"></a>

## StringTrieBuilder::SplitBranchNode::markRightEdgesFirst

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 377 · prototype

```
int32_t StringTrieBuilder::SplitBranchNode::markRightEdgesFirst(int32_t edgeNumber)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826806"></a>

## StringTrieBuilder::SplitBranchNode::write

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 378 · prototype

```
void StringTrieBuilder::SplitBranchNode::write(StringTrieBuilder & builder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826807"></a>

## StringTrieBuilder::BranchHeadNode::BranchHeadNode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 389 · function

```
StringTrieBuilder::BranchHeadNode::BranchHeadNode(int32_t len,Node * subNode)
```

AST · строки 389–391

```
390 Инициализирует — : ValueNode((0x666666u*37u+len)*37u+hashCode(subNode)), length(len), next(subNode)
391 Пустое тело функции.
```

<a id="sym-1826808"></a>

## StringTrieBuilder::BranchHeadNode::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 392 · prototype

```
UBool StringTrieBuilder::BranchHeadNode::operator ==(const Node & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826809"></a>

## StringTrieBuilder::BranchHeadNode::markRightEdgesFirst

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 393 · prototype

```
int32_t StringTrieBuilder::BranchHeadNode::markRightEdgesFirst(int32_t edgeNumber)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826810"></a>

## StringTrieBuilder::BranchHeadNode::write

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 394 · prototype

```
void StringTrieBuilder::BranchHeadNode::write(StringTrieBuilder & builder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826811"></a>

## StringTrieBuilder::createLinearMatchNode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 404 · prototype

```
Node * StringTrieBuilder::createLinearMatchNode(int32_t i,int32_t unitIndex,int32_t length,Node * nextNode) const
```

Явное объявление · строки 404–404

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1826812"></a>

## StringTrieBuilder::write

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 408 · prototype

```
int32_t StringTrieBuilder::write(int32_t unit)
```

Явное объявление · строки 408–408

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1826813"></a>

## StringTrieBuilder::writeElementUnits

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 410 · prototype

```
int32_t StringTrieBuilder::writeElementUnits(int32_t i,int32_t unitIndex,int32_t length)
```

Явное объявление · строки 410–410

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1826814"></a>

## StringTrieBuilder::writeValueAndFinal

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 412 · prototype

```
int32_t StringTrieBuilder::writeValueAndFinal(int32_t i,UBool isFinal)
```

Явное объявление · строки 412–412

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1826815"></a>

## StringTrieBuilder::writeValueAndType

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 414 · prototype

```
int32_t StringTrieBuilder::writeValueAndType(UBool hasValue,int32_t value,int32_t node)
```

Явное объявление · строки 414–414

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1826816"></a>

## StringTrieBuilder::writeDeltaTo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stringtriebuilder.h, строка 416 · prototype

```
int32_t StringTrieBuilder::writeDeltaTo(int32_t jumpTarget)
```

Явное объявление · строки 416–416

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1826817"></a>

## U_FINAL::StringSearch

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stsearch.h, строка 161 · prototype

```
U_FINAL::StringSearch(const UnicodeString & pattern,const UnicodeString & text,const Locale & locale,BreakIterator * breakiter,UErrorCode & status)
```

Комментарий исходника

```
Creating a <tt>StringSearch</tt> instance using the argument locale 
language rule set. A collator will be created in the process, which 
will be owned by this instance and will be deleted during 
destruction
@param pattern The text for which this object will search.
@param text    The text in which to search for the pattern.
@param locale  A locale which defines the language-sensitive 
               comparison rules used to determine whether text in the 
               pattern and target matches. 
@param breakiter A <tt>BreakIterator</tt> object used to constrain 
               the matches that are found. Matches whose start and end 
               indices in the target text are not boundaries as 
               determined by the <tt>BreakIterator</tt> are 
               ignored. If this behavior is not desired, 
               <tt>NULL</tt> can be passed in instead.
@param status  for errors if any. If pattern or text is NULL, or if
              either the length of pattern or text is 0 then an 
              U_ILLEGAL_ARGUMENT_ERROR is returned.
@stable ICU 2.0
```

<a id="sym-1826818"></a>

## U_FINAL::StringSearch

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stsearch.h, строка 187 · prototype

```
U_FINAL::StringSearch(const UnicodeString & pattern,const UnicodeString & text,RuleBasedCollator * coll,BreakIterator * breakiter,UErrorCode & status)
```

Комментарий исходника

```
Creating a <tt>StringSearch</tt> instance using the argument collator 
language rule set. Note, user retains the ownership of this collator, 
it does not get destroyed during this instance's destruction.
@param pattern The text for which this object will search.
@param text    The text in which to search for the pattern.
@param coll    A <tt>RuleBasedCollator</tt> object which defines 
               the language-sensitive comparison rules used to 
               determine whether text in the pattern and target 
               matches. User is responsible for the clearing of this
               object.
@param breakiter A <tt>BreakIterator</tt> object used to constrain 
               the matches that are found. Matches whose start and end 
               indices in the target text are not boundaries as 
               determined by the <tt>BreakIterator</tt> are 
               ignored. If this behavior is not desired, 
               <tt>NULL</tt> can be passed in instead.
@param status for errors if any. If either the length of pattern or 
              text is 0 then an U_ILLEGAL_ARGUMENT_ERROR is returned.
@stable ICU 2.0
```

<a id="sym-1826819"></a>

## U_FINAL::StringSearch

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stsearch.h, строка 218 · prototype

```
U_FINAL::StringSearch(const UnicodeString & pattern,CharacterIterator & text,const Locale & locale,BreakIterator * breakiter,UErrorCode & status)
```

Комментарий исходника

```
Creating a <tt>StringSearch</tt> instance using the argument locale 
language rule set. A collator will be created in the process, which 
will be owned by this instance and will be deleted during 
destruction
<p>
Note: No parsing of the text within the <tt>CharacterIterator</tt> 
will be done during searching for this version. The block of text 
in <tt>CharacterIterator</tt> will be used as it is.
@param pattern The text for which this object will search.
@param text    The text iterator in which to search for the pattern.
@param locale  A locale which defines the language-sensitive 
               comparison rules used to determine whether text in the 
               pattern and target matches. User is responsible for 
               the clearing of this object.
@param breakiter A <tt>BreakIterator</tt> object used to constrain 
               the matches that are found. Matches whose start and end 
               indices in the target text are not boundaries as 
               determined by the <tt>BreakIterator</tt> are 
               ignored. If this behavior is not desired, 
               <tt>NULL</tt> can be passed in instead.
@param status for errors if any. If either the length of pattern or 
              text is 0 then an U_ILLEGAL_ARGUMENT_ERROR is returned.
@stable ICU 2.0
```

<a id="sym-1826820"></a>

## U_FINAL::StringSearch

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stsearch.h, строка 248 · prototype

```
U_FINAL::StringSearch(const UnicodeString & pattern,CharacterIterator & text,RuleBasedCollator * coll,BreakIterator * breakiter,UErrorCode & status)
```

Комментарий исходника

```
Creating a <tt>StringSearch</tt> instance using the argument collator 
language rule set. Note, user retains the ownership of this collator, 
it does not get destroyed during this instance's destruction.
<p>
Note: No parsing of the text within the <tt>CharacterIterator</tt> 
will be done during searching for this version. The block of text 
in <tt>CharacterIterator</tt> will be used as it is.
@param pattern The text for which this object will search.
@param text    The text in which to search for the pattern.
@param coll    A <tt>RuleBasedCollator</tt> object which defines 
               the language-sensitive comparison rules used to 
               determine whether text in the pattern and target 
               matches. User is responsible for the clearing of this
               object.
@param breakiter A <tt>BreakIterator</tt> object used to constrain 
               the matches that are found. Matches whose start and end 
               indices in the target text are not boundaries as 
               determined by the <tt>BreakIterator</tt> are 
               ignored. If this behavior is not desired, 
               <tt>NULL</tt> can be passed in instead.
@param status for errors if any. If either the length of pattern or 
              text is 0 then an U_ILLEGAL_ARGUMENT_ERROR is returned.
@stable ICU 2.0
```

<a id="sym-1826821"></a>

## U_FINAL::StringSearch

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stsearch.h, строка 259 · prototype

```
U_FINAL::StringSearch(const StringSearch & that)
```

Комментарий исходника

```
Copy constructor that creates a StringSearch instance with the same 
behavior, and iterating over the same text.
@param that StringSearch instance to be copied.
@stable ICU 2.0
```

<a id="sym-1826822"></a>

## U_FINAL::~StringSearch

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stsearch.h, строка 266 · prototype

```
U_FINAL::~StringSearch(void)
```

Комментарий исходника

```
Destructor. Cleans up the search iterator data struct.
If a collator is created in the constructor, it will be destroyed here.
@stable ICU 2.0
```

<a id="sym-1826823"></a>

## U_FINAL::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stsearch.h, строка 279 · prototype

```
StringSearch * U_FINAL::clone() const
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

<a id="sym-1826824"></a>

## U_FINAL::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stsearch.h, строка 289 · prototype

```
StringSearch & U_FINAL::operator =(const StringSearch & that)
```

Комментарий исходника

```
Assignment operator. Sets this iterator to have the same behavior,
and iterate over the same text, as the one passed in.
@param that instance to be copied.
@stable ICU 2.0
```

<a id="sym-1826825"></a>

## U_FINAL::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stsearch.h, строка 299 · prototype

```
UBool U_FINAL::operator ==(const SearchIterator & that) const
```

Комментарий исходника

```
Equality operator. 
@param that instance to be compared.
@return TRUE if both instances have the same attributes, 
        breakiterators, collators and iterate over the same text 
        while looking for the same pattern.
@stable ICU 2.0
```

<a id="sym-1826826"></a>

## U_FINAL::setOffset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stsearch.h, строка 316 · prototype

```
void U_FINAL::setOffset(int32_t position,UErrorCode & status)
```

Комментарий исходника

```
Sets the index to point to the given position, and clears any state 
that's affected.
<p>
This method takes the argument index and sets the position in the text 
string accordingly without checking if the index is pointing to a 
valid starting point to begin searching. 
@param position within the text to be set. If position is less
         than or greater than the text range for searching, 
         an U_INDEX_OUTOFBOUNDS_ERROR will be returned
@param status for errors if it occurs
@stable ICU 2.0
```

<a id="sym-1826827"></a>

## U_FINAL::getOffset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stsearch.h, строка 326 · prototype

```
int32_t U_FINAL::getOffset(void) const
```

Комментарий исходника

```
Return the current index in the text being searched.
If the iteration has gone past the end of the text
(or past the beginning for a backwards search), USEARCH_DONE
is returned.
@return current index in the text being searched.
@stable ICU 2.0
```

<a id="sym-1826828"></a>

## U_FINAL::setText

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stsearch.h, строка 339 · prototype

```
void U_FINAL::setText(const UnicodeString & text,UErrorCode & status)
```

Комментарий исходника

```
Set the target text to be searched.
Text iteration will hence begin at the start of the text string. 
This method is 
useful if you want to re-use an iterator to search for the same 
pattern within a different body of text.
@param text text string to be searched
@param status for errors if any. If the text length is 0 then an 
       U_ILLEGAL_ARGUMENT_ERROR is returned.
@stable ICU 2.0
```

<a id="sym-1826829"></a>

## U_FINAL::setText

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stsearch.h, строка 355 · prototype

```
void U_FINAL::setText(CharacterIterator & text,UErrorCode & status)
```

Комментарий исходника

```
Set the target text to be searched.
Text iteration will hence begin at the start of the text string. 
This method is 
useful if you want to re-use an iterator to search for the same 
pattern within a different body of text.
Note: No parsing of the text within the <tt>CharacterIterator</tt> 
will be done during searching for this version. The block of text 
in <tt>CharacterIterator</tt> will be used as it is.
@param text text string to be searched
@param status for errors if any. If the text length is 0 then an 
       U_ILLEGAL_ARGUMENT_ERROR is returned.
@stable ICU 2.0
```

<a id="sym-1826830"></a>

## U_FINAL::getCollator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stsearch.h, строка 366 · prototype

```
RuleBasedCollator * U_FINAL::getCollator() const
```

Комментарий исходника

```
Gets the collator used for the language rules.
<p>
Caller may modify but <b>must not</b> delete the <tt>RuleBasedCollator</tt>!
Modifications to this collator will affect the original collator passed in to 
the <tt>StringSearch></tt> constructor or to setCollator, if any.
@return collator used for string search
@stable ICU 2.0
```

<a id="sym-1826831"></a>

## U_FINAL::setCollator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stsearch.h, строка 376 · prototype

```
void U_FINAL::setCollator(RuleBasedCollator * coll,UErrorCode & status)
```

Комментарий исходника

```
Sets the collator used for the language rules. User retains the 
ownership of this collator, thus the responsibility of deletion lies 
with the user. The iterator's position will not be changed by this method.
@param coll    collator 
@param status  for errors if any
@stable ICU 2.0
```

<a id="sym-1826832"></a>

## U_FINAL::setPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stsearch.h, строка 386 · prototype

```
void U_FINAL::setPattern(const UnicodeString & pattern,UErrorCode & status)
```

Комментарий исходника

```
Sets the pattern used for matching.
The iterator's position will not be changed by this method.
@param pattern search pattern to be found
@param status for errors if any. If the pattern length is 0 then an 
              U_ILLEGAL_ARGUMENT_ERROR is returned.
@stable ICU 2.0
```

<a id="sym-1826833"></a>

## U_FINAL::getPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stsearch.h, строка 393 · prototype

```
const UnicodeString & U_FINAL::getPattern() const
```

Комментарий исходника

```
Gets the search pattern.
@return pattern used for matching
@stable ICU 2.0
```

<a id="sym-1826834"></a>

## U_FINAL::reset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stsearch.h, строка 405 · prototype

```
void U_FINAL::reset()
```

Комментарий исходника

```
Reset the iteration.
Search will begin at the start of the text string if a forward 
iteration is initiated before a backwards iteration. Otherwise if 
a backwards iteration is initiated before a forwards iteration, the 
search will begin at the end of the text string.
@stable ICU 2.0
```

<a id="sym-1826835"></a>

## U_FINAL::safeClone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stsearch.h, строка 415 · prototype

```
SearchIterator * U_FINAL::safeClone(void) const
```

Комментарий исходника

```
Returns a copy of StringSearch with the same behavior, and 
iterating over the same text, as this one. Note that all data will be
replicated, except for the user-specified collator and the
breakiterator.
@return cloned object
@stable ICU 2.0
```

<a id="sym-1826836"></a>

## U_FINAL::getDynamicClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stsearch.h, строка 422 · prototype

```
UClassID U_FINAL::getDynamicClassID() const
```

Комментарий исходника

```
ICU "poor man's RTTI", returns a UClassID for the actual class.

@stable ICU 2.2
```

<a id="sym-1826837"></a>

## U_FINAL::getStaticClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stsearch.h, строка 429 · prototype

```
UClassID U_EXPORT2 U_FINAL::getStaticClassID()
```

Комментарий исходника

```
ICU "poor man's RTTI", returns a UClassID for this class.

@stable ICU 2.2
```

<a id="sym-1826838"></a>

## U_FINAL::handleNext

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stsearch.h, строка 457 · prototype

```
int32_t U_FINAL::handleNext(int32_t position,UErrorCode & status)
```

Комментарий исходника

```
Search forward for matching text, starting at a given location.
Clients should not call this method directly; instead they should 
call {@link SearchIterator#next }.
<p>
If a match is found, this method returns the index at which the match
starts and calls {@link SearchIterator#setMatchLength } with the number 
of characters in the target text that make up the match. If no match 
is found, the method returns <tt>USEARCH_DONE</tt>.
<p>
The <tt>StringSearch</tt> is adjusted so that its current index 
(as returned by {@link #getOffset }) is the match position if one was 
found.
If a match is not found, <tt>USEARCH_DONE</tt> will be returned and
the <tt>StringSearch</tt> will be adjusted to the index USEARCH_DONE.
@param position The index in the target text at which the search 
                starts
@param status for errors if any occurs
@return The index at which the matched text in the target starts, or 
        USEARCH_DONE if no match was found.
@stable ICU 2.0
```

<a id="sym-1826839"></a>

## U_FINAL::handlePrev

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stsearch.h, строка 481 · prototype

```
int32_t U_FINAL::handlePrev(int32_t position,UErrorCode & status)
```

Комментарий исходника

```
Search backward for matching text, starting at a given location.
Clients should not call this method directly; instead they should call
<tt>SearchIterator.previous()</tt>, which this method overrides.
<p>
If a match is found, this method returns the index at which the match
starts and calls {@link SearchIterator#setMatchLength } with the number 
of characters in the target text that make up the match. If no match 
is found, the method returns <tt>USEARCH_DONE</tt>.
<p>
The <tt>StringSearch</tt> is adjusted so that its current index 
(as returned by {@link #getOffset }) is the match position if one was 
found.
If a match is not found, <tt>USEARCH_DONE</tt> will be returned and
the <tt>StringSearch</tt> will be adjusted to the index USEARCH_DONE.
@param position The index in the target text at which the search 
                starts.
@param status for errors if any occurs
@return The index at which the matched text in the target starts, or 
        USEARCH_DONE if no match was found.
@stable ICU 2.0
```

<a id="sym-1826840"></a>

## U_FINAL::StringSearch

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/stsearch.h, строка 484 · prototype

```
U_FINAL::StringSearch()
```

Вхождение вызова · строки 484–484

```
484 В теле другой функции вызывается StringSearch(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1826841"></a>

## SymbolTable::~SymbolTable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/symtable.h, строка 69 · prototype

```
SymbolTable::~SymbolTable()
```

Комментарий исходника

```
Destructor.
@stable ICU 2.8
```

<a id="sym-1826842"></a>

## SymbolTable::lookup

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/symtable.h, строка 80 · prototype

```
const UnicodeString * SymbolTable::lookup(const UnicodeString & s) const
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1826843"></a>

## SymbolTable::lookupMatcher

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/symtable.h, строка 90 · prototype

```
const UnicodeFunctor * SymbolTable::lookupMatcher(UChar32 ch) const
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1826844"></a>

## SymbolTable::parseReference

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/symtable.h, строка 109 · prototype

```
UnicodeString SymbolTable::parseReference(const UnicodeString & text,ParsePosition & pos,int32_t limit) const
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1826845"></a>

## RuleBasedCollator::RuleBasedCollator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 123 · prototype

```
RuleBasedCollator::RuleBasedCollator(const UnicodeString & rules,UErrorCode & status)
```

Комментарий исходника

```
RuleBasedCollator constructor. This takes the table rules and builds a
collation table out of them. Please see RuleBasedCollator class
description for more details on the collation rule syntax.
@param rules the collation rules to build the collation table from.
@param status reporting a success or an error.
@stable ICU 2.0
```

<a id="sym-1826846"></a>

## RuleBasedCollator::RuleBasedCollator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 134 · prototype

```
RuleBasedCollator::RuleBasedCollator(const UnicodeString & rules,ECollationStrength collationStrength,UErrorCode & status)
```

Комментарий исходника

```
RuleBasedCollator constructor. This takes the table rules and builds a
collation table out of them. Please see RuleBasedCollator class
description for more details on the collation rule syntax.
@param rules the collation rules to build the collation table from.
@param collationStrength strength for comparison
@param status reporting a success or an error.
@stable ICU 2.0
```

<a id="sym-1826847"></a>

## RuleBasedCollator::RuleBasedCollator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 147 · prototype

```
RuleBasedCollator::RuleBasedCollator(const UnicodeString & rules,UColAttributeValue decompositionMode,UErrorCode & status)
```

Комментарий исходника

```
RuleBasedCollator constructor. This takes the table rules and builds a
collation table out of them. Please see RuleBasedCollator class
description for more details on the collation rule syntax.
@param rules the collation rules to build the collation table from.
@param decompositionMode the normalisation mode
@param status reporting a success or an error.
@stable ICU 2.0
```

<a id="sym-1826848"></a>

## RuleBasedCollator::RuleBasedCollator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 161 · prototype

```
RuleBasedCollator::RuleBasedCollator(const UnicodeString & rules,ECollationStrength collationStrength,UColAttributeValue decompositionMode,UErrorCode & status)
```

Комментарий исходника

```
RuleBasedCollator constructor. This takes the table rules and builds a
collation table out of them. Please see RuleBasedCollator class
description for more details on the collation rule syntax.
@param rules the collation rules to build the collation table from.
@param collationStrength strength for comparison
@param decompositionMode the normalisation mode
@param status reporting a success or an error.
@stable ICU 2.0
```

<a id="sym-1826849"></a>

## RuleBasedCollator::RuleBasedCollator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 171 · prototype

```
RuleBasedCollator::RuleBasedCollator(const UnicodeString & rules,UParseError & parseError,UnicodeString & reason,UErrorCode & errorCode)
```

Комментарий исходника

```
TODO: document & propose as public API
@internal
```

<a id="sym-1826850"></a>

## RuleBasedCollator::RuleBasedCollator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 181 · prototype

```
RuleBasedCollator::RuleBasedCollator(const RuleBasedCollator & other)
```

Комментарий исходника

```
Copy constructor.
@param other the RuleBasedCollator object to be copied
@stable ICU 2.0
```

<a id="sym-1826851"></a>

## RuleBasedCollator::RuleBasedCollator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 201 · prototype

```
RuleBasedCollator::RuleBasedCollator(const uint8_t * bin,int32_t length,const RuleBasedCollator * base,UErrorCode & status)
```

Комментарий исходника

```
Opens a collator from a collator binary image created using
 cloneBinary. Binary image used in instantiation of the
 collator remains owned by the user and should stay around for
 the lifetime of the collator. The API also takes a base collator
 which must be the root collator.
 @param bin binary image owned by the user and required through the
            lifetime of the collator
 @param length size of the image. If negative, the API will try to
               figure out the length of the image
 @param base Base collator, for lookup of untailored characters.
             Must be the root collator, must not be NULL.
             The base is required to be present through the lifetime of the collator.
 @param status for catching errors
 @return newly created collator
 @see cloneBinary
 @stable ICU 3.4
```

<a id="sym-1826852"></a>

## RuleBasedCollator::~RuleBasedCollator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 209 · prototype

```
RuleBasedCollator::~RuleBasedCollator()
```

Комментарий исходника

```
Destructor.
@stable ICU 2.0
```

<a id="sym-1826853"></a>

## RuleBasedCollator::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 216 · prototype

```
RuleBasedCollator & RuleBasedCollator::operator =(const RuleBasedCollator & other)
```

Комментарий исходника

```
Assignment operator.
@param other other RuleBasedCollator object to copy from.
@stable ICU 2.0
```

<a id="sym-1826854"></a>

## RuleBasedCollator::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 224 · prototype

```
UBool RuleBasedCollator::operator ==(const Collator & other) const
```

Комментарий исходника

```
Returns true if argument is the same as this object.
@param other Collator object to be compared.
@return true if arguments is the same as this object.
@stable ICU 2.0
```

<a id="sym-1826855"></a>

## RuleBasedCollator::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 231 · prototype

```
Collator * RuleBasedCollator::clone(void) const
```

Комментарий исходника

```
Makes a copy of this object.
@return a copy of this object, owned by the caller
@stable ICU 2.0
```

<a id="sym-1826856"></a>

## RuleBasedCollator::createCollationElementIterator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 243 · prototype

```
CollationElementIterator * RuleBasedCollator::createCollationElementIterator(const UnicodeString & source) const
```

Комментарий исходника

```
Creates a collation element iterator for the source string. The caller of
this method is responsible for the memory management of the return
pointer.
@param source the string over which the CollationElementIterator will
       iterate.
@return the collation element iterator of the source string using this as
        the based Collator.
@stable ICU 2.2
```

<a id="sym-1826857"></a>

## RuleBasedCollator::createCollationElementIterator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 255 · prototype

```
CollationElementIterator * RuleBasedCollator::createCollationElementIterator(const CharacterIterator & source) const
```

Комментарий исходника

```
Creates a collation element iterator for the source. The caller of this
method is responsible for the memory management of the returned pointer.
@param source the CharacterIterator which produces the characters over
       which the CollationElementItgerator will iterate.
@return the collation element iterator of the source using this as the
        based Collator.
@stable ICU 2.2
```

<a id="sym-1826858"></a>

## RuleBasedCollator::compare

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 273 · prototype

```
UCollationResult RuleBasedCollator::compare(const UnicodeString & source,const UnicodeString & target,UErrorCode & status) const
```

Комментарий исходника

```
The comparison function compares the character data stored in two
different strings. Returns information about whether a string is less
than, greater than or equal to another string.
@param source the source string to be compared with.
@param target the string that is to be compared with the source string.
@param status possible error code
@return Returns an enum value. UCOL_GREATER if source is greater
than target; UCOL_EQUAL if source is equal to target; UCOL_LESS if source is less
than target
@stable ICU 2.6
```

<a id="sym-1826859"></a>

## RuleBasedCollator::compare

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 290 · prototype

```
UCollationResult RuleBasedCollator::compare(const UnicodeString & source,const UnicodeString & target,int32_t length,UErrorCode & status) const
```

Комментарий исходника

```
Does the same thing as compare but limits the comparison to a specified
length
@param source the source string to be compared with.
@param target the string that is to be compared with the source string.
@param length the length the comparison is limited to
@param status possible error code
@return Returns an enum value. UCOL_GREATER if source (up to the specified
        length) is greater than target; UCOL_EQUAL if source (up to specified
        length) is equal to target; UCOL_LESS if source (up to the specified
        length) is less  than target.
@stable ICU 2.6
```

<a id="sym-1826860"></a>

## RuleBasedCollator::compare

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 311 · prototype

```
UCollationResult RuleBasedCollator::compare(const char16_t * source,int32_t sourceLength,const char16_t * target,int32_t targetLength,UErrorCode & status) const
```

Комментарий исходника

```
The comparison function compares the character data stored in two
different string arrays. Returns information about whether a string array
is less than, greater than or equal to another string array.
@param source the source string array to be compared with.
@param sourceLength the length of the source string array.  If this value
       is equal to -1, the string array is null-terminated.
@param target the string that is to be compared with the source string.
@param targetLength the length of the target string array.  If this value
       is equal to -1, the string array is null-terminated.
@param status possible error code
@return Returns an enum value. UCOL_GREATER if source is greater
than target; UCOL_EQUAL if source is equal to target; UCOL_LESS if source is less
than target
@stable ICU 2.6
```

<a id="sym-1826861"></a>

## RuleBasedCollator::compare

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 326 · prototype

```
UCollationResult RuleBasedCollator::compare(UCharIterator & sIter,UCharIterator & tIter,UErrorCode & status) const
```

Комментарий исходника

```
Compares two strings using the Collator.
Returns whether the first one compares less than/equal to/greater than
the second one.
This version takes UCharIterator input.
@param sIter the first ("source") string iterator
@param tIter the second ("target") string iterator
@param status ICU status
@return UCOL_LESS, UCOL_EQUAL or UCOL_GREATER
@stable ICU 4.2
```

<a id="sym-1826862"></a>

## RuleBasedCollator::compareUTF8

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 343 · prototype

```
UCollationResult RuleBasedCollator::compareUTF8(const StringPiece & source,const StringPiece & target,UErrorCode & status) const
```

Комментарий исходника

```
Compares two UTF-8 strings using the Collator.
Returns whether the first one compares less than/equal to/greater than
the second one.
This version takes UTF-8 input.
Note that a StringPiece can be implicitly constructed
from a std::string or a NUL-terminated const char * string.
@param source the first UTF-8 string
@param target the second UTF-8 string
@param status ICU status
@return UCOL_LESS, UCOL_EQUAL or UCOL_GREATER
@stable ICU 51
```

<a id="sym-1826863"></a>

## RuleBasedCollator::getCollationKey

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 361 · prototype

```
CollationKey & RuleBasedCollator::getCollationKey(const UnicodeString & source,CollationKey & key,UErrorCode & status) const
```

Комментарий исходника

```
Transforms the string into a series of characters
that can be compared with CollationKey.compare().

Note that sort keys are often less efficient than simply doing comparison.
For more details, see the ICU User Guide.

@param source the source string.
@param key the transformed key of the source string.
@param status the error code status.
@return the transformed key.
@see CollationKey
@stable ICU 2.0
```

<a id="sym-1826864"></a>

## RuleBasedCollator::getCollationKey

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 380 · prototype

```
CollationKey & RuleBasedCollator::getCollationKey(const char16_t * source,int32_t sourceLength,CollationKey & key,UErrorCode & status) const
```

Комментарий исходника

```
Transforms a specified region of the string into a series of characters
that can be compared with CollationKey.compare.

Note that sort keys are often less efficient than simply doing comparison.
For more details, see the ICU User Guide.

@param source the source string.
@param sourceLength the length of the source string.
@param key the transformed key of the source string.
@param status the error code status.
@return the transformed key.
@see CollationKey
@stable ICU 2.0
```

<a id="sym-1826865"></a>

## RuleBasedCollator::hashCode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 390 · prototype

```
int32_t RuleBasedCollator::hashCode() const
```

Комментарий исходника

```
Generates the hash code for the rule-based collation object.
@return the hash code.
@stable ICU 2.0
```

<a id="sym-1826866"></a>

## RuleBasedCollator::getLocale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 402 · prototype

```
Locale RuleBasedCollator::getLocale(ULocDataLocaleType type,UErrorCode & status) const
```

Комментарий исходника

```
Gets the locale of the Collator
@param type can be either requested, valid or actual locale. For more
            information see the definition of ULocDataLocaleType in
            uloc.h
@param status the error code status.
@return locale where the collation data lives. If the collator
        was instantiated from rules, locale is empty.
@deprecated ICU 2.8 likely to change in ICU 3.0, based on feedback
```

<a id="sym-1826867"></a>

## RuleBasedCollator::getRules

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 409 · prototype

```
const UnicodeString & RuleBasedCollator::getRules() const
```

Комментарий исходника

```
Gets the tailoring rules for this collator.
@return the collation tailoring from which this collator was created
@stable ICU 2.0
```

<a id="sym-1826868"></a>

## RuleBasedCollator::getVersion

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 416 · prototype

```
void RuleBasedCollator::getVersion(UVersionInfo info) const
```

Комментарий исходника

```
Gets the version information for a Collator.
@param info the version # information, the result will be filled in
@stable ICU 2.0
```

<a id="sym-1826869"></a>

## RuleBasedCollator::getMaxExpansion

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 435 · prototype

```
int32_t RuleBasedCollator::getMaxExpansion(int32_t order) const
```

Комментарий исходника

```
Returns the maximum length of any expansion sequences that end with the
specified comparison order.

This is specific to the kind of collation element values and sequences
returned by the CollationElementIterator.
Call CollationElementIterator::getMaxExpansion() instead.

@param order a collation order returned by CollationElementIterator::previous
             or CollationElementIterator::next.
@return maximum size of the expansion sequences ending with the collation
        element, or 1 if the collation element does not occur at the end of
        any expansion sequence
@see CollationElementIterator#getMaxExpansion
@deprecated ICU 51 Use CollationElementIterator::getMaxExpansion() instead.
```

<a id="sym-1826870"></a>

## RuleBasedCollator::getDynamicClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 448 · prototype

```
UClassID RuleBasedCollator::getDynamicClassID(void) const
```

Комментарий исходника

```
Returns a unique class ID POLYMORPHICALLY. Pure virtual override. This
method is to implement a simple version of RTTI, since not all C++
compilers support genuine RTTI. Polymorphic operator==() and clone()
methods call this method.
@return The class ID for this object. All objects of a given class have
        the same class ID. Objects of other classes have different class
        IDs.
@stable ICU 2.0
```

<a id="sym-1826871"></a>

## RuleBasedCollator::getStaticClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 461 · prototype

```
UClassID U_EXPORT2 RuleBasedCollator::getStaticClassID(void)
```

Комментарий исходника

```
Returns the class ID for this class. This is useful only for comparing to
a return value from getDynamicClassID(). For example:
<pre>
Base* polymorphic_pointer = createPolymorphicObject();
if (polymorphic_pointer->getDynamicClassID() ==
                                         Derived::getStaticClassID()) ...
</pre>
@return The class ID for all objects of this class.
@stable ICU 2.0
```

<a id="sym-1826872"></a>

## RuleBasedCollator::cloneRuleData

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 474 · prototype

```
uint8_t * RuleBasedCollator::cloneRuleData(int32_t & length,UErrorCode & status) const
```

Комментарий исходника

```
Do not use this method: The caller and the ICU library might use different heaps.
Use cloneBinary() instead which writes to caller-provided memory.

Returns a binary format of this collator.
@param length Returns the length of the data, in bytes
@param status the error code status.
@return memory, owned by the caller, of size 'length' bytes.
@deprecated ICU 52. Use cloneBinary() instead.
```

<a id="sym-1826873"></a>

## RuleBasedCollator::cloneBinary

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 487 · prototype

```
int32_t RuleBasedCollator::cloneBinary(uint8_t * buffer,int32_t capacity,UErrorCode & status) const
```

Комментарий исходника

```
Creates a binary image of a collator. This binary image can be stored and
 later used to instantiate a collator using ucol_openBinary.
 This API supports preflighting.
 @param buffer a fill-in buffer to receive the binary image
 @param capacity capacity of the destination buffer
 @param status for catching errors
 @return size of the image
 @see ucol_openBinary
 @stable ICU 3.4
```

<a id="sym-1826874"></a>

## RuleBasedCollator::getRules

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 500 · prototype

```
void RuleBasedCollator::getRules(UColRuleOption delta,UnicodeString & buffer) const
```

Комментарий исходника

```
Returns current rules. Delta defines whether full rules are returned or
just the tailoring.

getRules(void) should normally be used instead.
See http://userguide.icu-project.org/collation/customization#TOC-Building-on-Existing-Locales
@param delta one of UCOL_TAILORING_ONLY, UCOL_FULL_RULES.
@param buffer UnicodeString to store the result rules
@stable ICU 2.2
@see UCOL_FULL_RULES
```

<a id="sym-1826875"></a>

## RuleBasedCollator::setAttribute

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 509 · prototype

```
void RuleBasedCollator::setAttribute(UColAttribute attr,UColAttributeValue value,UErrorCode & status)
```

Комментарий исходника

```
Universal attribute setter
@param attr attribute type
@param value attribute value
@param status to indicate whether the operation went on smoothly or there were errors
@stable ICU 2.2
```

<a id="sym-1826876"></a>

## RuleBasedCollator::getAttribute

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 519 · prototype

```
UColAttributeValue RuleBasedCollator::getAttribute(UColAttribute attr,UErrorCode & status) const
```

Комментарий исходника

```
Universal attribute getter.
@param attr attribute type
@param status to indicate whether the operation went on smoothly or there were errors
@return attribute value
@stable ICU 2.2
```

<a id="sym-1826877"></a>

## RuleBasedCollator::setMaxVariable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 538 · prototype

```
Collator & RuleBasedCollator::setMaxVariable(UColReorderCode group,UErrorCode & errorCode)
```

Комментарий исходника

```
Sets the variable top to the top of the specified reordering group.
The variable top determines the highest-sorting character
which is affected by UCOL_ALTERNATE_HANDLING.
If that attribute is set to UCOL_NON_IGNORABLE, then the variable top has no effect.
@param group one of UCOL_REORDER_CODE_SPACE, UCOL_REORDER_CODE_PUNCTUATION,
             UCOL_REORDER_CODE_SYMBOL, UCOL_REORDER_CODE_CURRENCY;
             or UCOL_REORDER_CODE_DEFAULT to restore the default max variable group
@param errorCode Standard ICU error code. Its input value must
                 pass the U_SUCCESS() test, or else the function returns
                 immediately. Check for U_FAILURE() on output or use with
                 function chaining. (See User Guide for details.)
@return *this
@see getMaxVariable
@stable ICU 53
```

<a id="sym-1826878"></a>

## RuleBasedCollator::getMaxVariable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 546 · prototype

```
UColReorderCode RuleBasedCollator::getMaxVariable() const
```

Комментарий исходника

```
Returns the maximum reordering group whose characters are affected by UCOL_ALTERNATE_HANDLING.
@return the maximum variable reordering group.
@see setMaxVariable
@stable ICU 53
```

<a id="sym-1826879"></a>

## RuleBasedCollator::setVariableTop

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 564 · prototype

```
uint32_t RuleBasedCollator::setVariableTop(const char16_t * varTop,int32_t len,UErrorCode & status)
```

Комментарий исходника

```
Sets the variable top to the primary weight of the specified string.

Beginning with ICU 53, the variable top is pinned to
the top of one of the supported reordering groups,
and it must not be beyond the last of those groups.
See setMaxVariable().
@param varTop one or more (if contraction) char16_ts to which the variable top should be set
@param len length of variable top string. If -1 it is considered to be zero terminated.
@param status error code. If error code is set, the return value is undefined. Errors set by this function are: <br>
   U_CE_NOT_FOUND_ERROR if more than one character was passed and there is no such contraction<br>
   U_ILLEGAL_ARGUMENT_ERROR if the variable top is beyond
   the last reordering group supported by setMaxVariable()
@return variable top primary weight
@deprecated ICU 53 Call setMaxVariable() instead.
```

<a id="sym-1826880"></a>

## RuleBasedCollator::setVariableTop

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 581 · prototype

```
uint32_t RuleBasedCollator::setVariableTop(const UnicodeString & varTop,UErrorCode & status)
```

Комментарий исходника

```
Sets the variable top to the primary weight of the specified string.

Beginning with ICU 53, the variable top is pinned to
the top of one of the supported reordering groups,
and it must not be beyond the last of those groups.
See setMaxVariable().
@param varTop a UnicodeString size 1 or more (if contraction) of char16_ts to which the variable top should be set
@param status error code. If error code is set, the return value is undefined. Errors set by this function are: <br>
   U_CE_NOT_FOUND_ERROR if more than one character was passed and there is no such contraction<br>
   U_ILLEGAL_ARGUMENT_ERROR if the variable top is beyond
   the last reordering group supported by setMaxVariable()
@return variable top primary weight
@deprecated ICU 53 Call setMaxVariable() instead.
```

<a id="sym-1826881"></a>

## RuleBasedCollator::setVariableTop

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 594 · prototype

```
void RuleBasedCollator::setVariableTop(uint32_t varTop,UErrorCode & status)
```

Комментарий исходника

```
Sets the variable top to the specified primary weight.

Beginning with ICU 53, the variable top is pinned to
the top of one of the supported reordering groups,
and it must not be beyond the last of those groups.
See setMaxVariable().
@param varTop primary weight, as returned by setVariableTop or ucol_getVariableTop
@param status error code
@deprecated ICU 53 Call setMaxVariable() instead.
```

<a id="sym-1826882"></a>

## RuleBasedCollator::getVariableTop

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 603 · prototype

```
uint32_t RuleBasedCollator::getVariableTop(UErrorCode & status) const
```

Комментарий исходника

```
Gets the variable top value of a Collator.
@param status error code (not changed by function). If error code is set, the return value is undefined.
@return the variable top primary weight
@see getMaxVariable
@stable ICU 2.0
```

<a id="sym-1826883"></a>

## RuleBasedCollator::getTailoredSet

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 614 · prototype

```
UnicodeSet * RuleBasedCollator::getTailoredSet(UErrorCode & status) const
```

Комментарий исходника

```
Get a UnicodeSet that contains all the characters and sequences tailored in
this collator.
@param status      error code of the operation
@return a pointer to a UnicodeSet object containing all the
        code points and sequences that may sort differently than
        in the root collator. The object must be disposed of by using delete
@stable ICU 2.4
```

<a id="sym-1826884"></a>

## RuleBasedCollator::getSortKey

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 630 · prototype

```
int32_t RuleBasedCollator::getSortKey(const UnicodeString & source,uint8_t * result,int32_t resultLength) const
```

Комментарий исходника

```
Get the sort key as an array of bytes from a UnicodeString.

Note that sort keys are often less efficient than simply doing comparison.
For more details, see the ICU User Guide.

@param source string to be processed.
@param result buffer to store result in. If NULL, number of bytes needed
       will be returned.
@param resultLength length of the result buffer. If if not enough the
       buffer will be filled to capacity.
@return Number of bytes needed for storing the sort key
@stable ICU 2.0
```

<a id="sym-1826885"></a>

## RuleBasedCollator::getSortKey

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 649 · prototype

```
int32_t RuleBasedCollator::getSortKey(const char16_t * source,int32_t sourceLength,uint8_t * result,int32_t resultLength) const
```

Комментарий исходника

```
Get the sort key as an array of bytes from a char16_t buffer.

Note that sort keys are often less efficient than simply doing comparison.
For more details, see the ICU User Guide.

@param source string to be processed.
@param sourceLength length of string to be processed. If -1, the string
       is 0 terminated and length will be decided by the function.
@param result buffer to store result in. If NULL, number of bytes needed
       will be returned.
@param resultLength length of the result buffer. If if not enough the
       buffer will be filled to capacity.
@return Number of bytes needed for storing the sort key
@stable ICU 2.2
```

<a id="sym-1826886"></a>

## RuleBasedCollator::getReorderCodes

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 665 · prototype

```
int32_t RuleBasedCollator::getReorderCodes(int32_t * dest,int32_t destCapacity,UErrorCode & status) const
```

Комментарий исходника

```
Retrieves the reordering codes for this collator.
@param dest The array to fill with the script ordering.
@param destCapacity The length of dest. If it is 0, then dest may be NULL and the function
 will only return the length of the result without writing any codes (pre-flighting).
@param status A reference to an error code value, which must not indicate
a failure before the function call.
@return The length of the script ordering array.
@see ucol_setReorderCodes
@see Collator#getEquivalentReorderCodes
@see Collator#setReorderCodes
@stable ICU 4.8
```

<a id="sym-1826887"></a>

## RuleBasedCollator::setReorderCodes

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 680 · prototype

```
void RuleBasedCollator::setReorderCodes(const int32_t * reorderCodes,int32_t reorderCodesLength,UErrorCode & status)
```

Комментарий исходника

```
Sets the ordering of scripts for this collator.
@param reorderCodes An array of script codes in the new order. This can be NULL if the
length is also set to 0. An empty array will clear any reordering codes on the collator.
@param reorderCodesLength The length of reorderCodes.
@param status error code
@see ucol_setReorderCodes
@see Collator#getReorderCodes
@see Collator#getEquivalentReorderCodes
@stable ICU 4.8
```

<a id="sym-1826888"></a>

## RuleBasedCollator::internalCompareUTF8

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 688 · prototype

```
UCollationResult RuleBasedCollator::internalCompareUTF8(const char * left,int32_t leftLength,const char * right,int32_t rightLength,UErrorCode & errorCode) const
```

Комментарий исходника

```
Implements ucol_strcollUTF8().
@internal
```

<a id="sym-1826889"></a>

## RuleBasedCollator::internalGetShortDefinitionString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 716 · prototype

```
int32_t RuleBasedCollator::internalGetShortDefinitionString(const char * locale,char * buffer,int32_t capacity,UErrorCode & status) const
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

<a id="sym-1826890"></a>

## RuleBasedCollator::internalNextSortKeyPart

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 725 · prototype

```
int32_t RuleBasedCollator::internalNextSortKeyPart(UCharIterator * iter,uint32_t state[2],uint8_t * dest,int32_t count,UErrorCode & errorCode) const
```

Комментарий исходника

```
Implements ucol_nextSortKeyPart().
@internal
```

<a id="sym-1826891"></a>

## RuleBasedCollator::RuleBasedCollator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 734 · prototype

```
RuleBasedCollator::RuleBasedCollator()
```

Комментарий исходника

```
Only for use in ucol_openRules().
@internal
```

<a id="sym-1826892"></a>

## RuleBasedCollator::internalGetLocaleID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 743 · prototype

```
const char * RuleBasedCollator::internalGetLocaleID(ULocDataLocaleType type,UErrorCode & errorCode) const
```

Комментарий исходника

```
Implements ucol_getLocaleByType().
Needed because the lifetime of the locale ID string must match that of the collator.
getLocale() returns a copy of a Locale, with minimal lifetime in a C wrapper.
@internal
```

<a id="sym-1826893"></a>

## RuleBasedCollator::internalGetContractionsAndExpansions

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 757 · prototype

```
void RuleBasedCollator::internalGetContractionsAndExpansions(UnicodeSet * contractions,UnicodeSet * expansions,UBool addPrefixes,UErrorCode & errorCode) const
```

Комментарий исходника

```
Implements ucol_getContractionsAndExpansions().
Gets this collator's sets of contraction strings and/or
characters and strings that map to multiple collation elements (expansions).
If addPrefixes is TRUE, then contractions that are expressed as
prefix/pre-context rules are included.
@param contractions if not NULL, the set to hold the contractions
@param expansions if not NULL, the set to hold the expansions
@param addPrefixes include prefix contextual mappings
@param errorCode in/out ICU error code
@internal
```

<a id="sym-1826894"></a>

## RuleBasedCollator::internalAddContractions

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 766 · prototype

```
void RuleBasedCollator::internalAddContractions(UChar32 c,UnicodeSet & set,UErrorCode & errorCode) const
```

Комментарий исходника

```
Adds the contractions that start with character c to the set.
Ignores prefixes. Used by AlphabeticIndex.
@internal
```

<a id="sym-1826895"></a>

## RuleBasedCollator::internalBuildTailoring

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 772 · prototype

```
void RuleBasedCollator::internalBuildTailoring(const UnicodeString & rules,int32_t strength,UColAttributeValue decompositionMode,UParseError * outParseError,UnicodeString * outReason,UErrorCode & errorCode)
```

Комментарий исходника

```
Implements from-rule constructors, and ucol_openRules().
@internal
```

<a id="sym-1826896"></a>

## RuleBasedCollator::rbcFromUCollator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 780 · function

```
RuleBasedCollator * RuleBasedCollator::rbcFromUCollator(UCollator * uc)
```

AST · строки 780–782

```
781 Возвращает dynamic_cast<RuleBasedCollator *>(fromUCollator(uc))
```

<a id="sym-1826897"></a>

## RuleBasedCollator::rbcFromUCollator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 784 · function

```
const RuleBasedCollator * RuleBasedCollator::rbcFromUCollator(const UCollator * uc)
```

AST · строки 784–786

```
785 Возвращает dynamic_cast<const RuleBasedCollator *>(fromUCollator(uc))
```

<a id="sym-1826898"></a>

## RuleBasedCollator::internalGetCEs

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 792 · prototype

```
void RuleBasedCollator::internalGetCEs(const UnicodeString & str,UVector64 & ces,UErrorCode & errorCode) const
```

Комментарий исходника

```
Appends the CEs for the string to the vector.
@internal for tests & tools
```

<a id="sym-1826899"></a>

## RuleBasedCollator::setLocales

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 803 · prototype

```
void RuleBasedCollator::setLocales(const Locale & requestedLocale,const Locale & validLocale,const Locale & actualLocale)
```

Комментарий исходника

```
Used internally by registration to define the requested and valid locales.
@param requestedLocale the requested locale
@param validLocale the valid locale
@param actualLocale the actual locale
@internal
```

<a id="sym-1826900"></a>

## RuleBasedCollator::RuleBasedCollator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 809 · prototype

```
RuleBasedCollator::RuleBasedCollator(const CollationCacheEntry * entry)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826901"></a>

## RuleBasedCollator::adoptTailoring

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 821 · prototype

```
void RuleBasedCollator::adoptTailoring(CollationTailoring * t,UErrorCode & errorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826902"></a>

## RuleBasedCollator::doCompare

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 824 · prototype

```
UCollationResult RuleBasedCollator::doCompare(const char16_t * left,int32_t leftLength,const char16_t * right,int32_t rightLength,UErrorCode & errorCode) const
```

Комментарий исходника

```
Both lengths must be <0 or else both must be >=0.
```

<a id="sym-1826903"></a>

## RuleBasedCollator::doCompare

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 827 · prototype

```
UCollationResult RuleBasedCollator::doCompare(const uint8_t * left,int32_t leftLength,const uint8_t * right,int32_t rightLength,UErrorCode & errorCode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826904"></a>

## RuleBasedCollator::writeSortKey

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 831 · prototype

```
void RuleBasedCollator::writeSortKey(const char16_t * s,int32_t length,SortKeyByteSink & sink,UErrorCode & errorCode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826905"></a>

## RuleBasedCollator::writeIdenticalLevel

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 834 · prototype

```
void RuleBasedCollator::writeIdenticalLevel(const char16_t * s,const char16_t * limit,SortKeyByteSink & sink,UErrorCode & errorCode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826906"></a>

## RuleBasedCollator::getDefaultSettings

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 837 · prototype

```
const CollationSettings & RuleBasedCollator::getDefaultSettings() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826907"></a>

## RuleBasedCollator::setAttributeDefault

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 839 · function

```
void RuleBasedCollator::setAttributeDefault(int32_t attribute)
```

AST · строки 839–841

```
840 Обновляет explicitlySetAttributes операцией &= с ~((uint32_t)1 << attribute)
```

<a id="sym-1826908"></a>

## RuleBasedCollator::setAttributeExplicitly

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 842 · function

```
void RuleBasedCollator::setAttributeExplicitly(int32_t attribute)
```

AST · строки 842–844

```
843 Обновляет explicitlySetAttributes операцией |= с (uint32_t)1 << attribute
```

<a id="sym-1826909"></a>

## RuleBasedCollator::attributeHasBeenSetExplicitly

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 845 · function

```
UBool RuleBasedCollator::attributeHasBeenSetExplicitly(int32_t attribute) const
```

AST · строки 845–848

```
847 Возвращает (UBool)((explicitlySetAttributes & ((uint32_t)1 << attribute)) != 0)
```

<a id="sym-1826910"></a>

## RuleBasedCollator::isUnsafe

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 857 · prototype

```
UBool RuleBasedCollator::isUnsafe(UChar32 c) const
```

Комментарий исходника

```
Tests whether a character is "unsafe" for use as a collation starting point.

@param c code point or code unit
@return TRUE if c is unsafe
@see CollationElementIterator#setOffset(int)
```

<a id="sym-1826911"></a>

## RuleBasedCollator::computeMaxExpansions

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 859 · prototype

```
void U_CALLCONV RuleBasedCollator::computeMaxExpansions(const CollationTailoring * t,UErrorCode & errorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826912"></a>

## RuleBasedCollator::initMaxExpansions

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 860 · prototype

```
UBool RuleBasedCollator::initMaxExpansions(UErrorCode & errorCode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826913"></a>

## RuleBasedCollator::setFastLatinOptions

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tblcoll.h, строка 862 · prototype

```
void RuleBasedCollator::setFastLatinOptions(CollationSettings & ownedSettings) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1826914"></a>

## TimeZone::~TimeZone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/timezone.h, строка 136 · prototype

```
TimeZone::~TimeZone()
```

Комментарий исходника

```
@stable ICU 2.0
```

<a id="sym-1826915"></a>

## TimeZone::getUnknown

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/timezone.h, строка 150 · prototype

```
const TimeZone & U_EXPORT2 TimeZone::getUnknown()
```

Комментарий исходника

```
Returns the "unknown" time zone.
It behaves like the GMT/UTC time zone but has the
<code>UCAL_UNKNOWN_ZONE_ID</code> = "Etc/Unknown".
createTimeZone() returns a mutable clone of this time zone if the input ID is not recognized.

@return the "unknown" time zone.
@see UCAL_UNKNOWN_ZONE_ID
@see createTimeZone
@see getGMT
@stable ICU 49
```

<a id="sym-1826916"></a>

## TimeZone::getGMT

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/timezone.h, строка 164 · prototype

```
const TimeZone * U_EXPORT2 TimeZone::getGMT(void)
```

Комментарий исходника

```
The GMT (=UTC) time zone has a raw offset of zero and does not use daylight
savings time. This is a commonly used time zone.

<p>Note: For backward compatibility reason, the ID used by the time
zone returned by this method is "GMT", although the ICU's canonical
ID for the GMT time zone is "Etc/GMT".

@return the GMT/UTC time zone.
@see getUnknown
@stable ICU 2.0
```

<a id="sym-1826917"></a>

## TimeZone::createTimeZone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/timezone.h, строка 177 · prototype

```
TimeZone * U_EXPORT2 TimeZone::createTimeZone(const UnicodeString & ID)
```

Комментарий исходника

```
Creates a <code>TimeZone</code> for the given ID.
@param ID the ID for a <code>TimeZone</code>, such as "America/Los_Angeles",
or a custom ID such as "GMT-8:00".
@return the specified <code>TimeZone</code>, or a mutable clone of getUnknown()
if the given ID cannot be understood or if the given ID is "Etc/Unknown".
The return result is guaranteed to be non-NULL.
If you require that the specific zone asked for be returned,
compare the result with getUnknown() or check the ID of the return result.
@stable ICU 2.0
```

<a id="sym-1826918"></a>

## TimeZone::createTimeZoneIDEnumeration

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/timezone.h, строка 194 · prototype

```
StringEnumeration * U_EXPORT2 TimeZone::createTimeZoneIDEnumeration(USystemTimeZoneType zoneType,const char * region,const int32_t * rawOffset,UErrorCode & ec)
```

Комментарий исходника

```
Returns an enumeration over system time zone IDs with the given
filter conditions.
@param zoneType      The system time zone type.
@param region        The ISO 3166 two-letter country code or UN M.49
                     three-digit area code. When NULL, no filtering
                     done by region. 
@param rawOffset     An offset from GMT in milliseconds, ignoring
                     the effect of daylight savings time, if any.
                     When NULL, no filtering done by zone offset. 
@param ec            Output param to filled in with a success or
                     an error.
@return an enumeration object, owned by the caller.
@stable ICU 4.8
```

<a id="sym-1826919"></a>

## TimeZone::createEnumeration

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/timezone.h, строка 207 · prototype

```
StringEnumeration * U_EXPORT2 TimeZone::createEnumeration()
```

Комментарий исходника

```
Returns an enumeration over all recognized time zone IDs. (i.e.,
all strings that createTimeZone() accepts)

@return an enumeration object, owned by the caller.
@stable ICU 2.4
```

<a id="sym-1826920"></a>

## TimeZone::createEnumeration

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/timezone.h, строка 226 · prototype

```
StringEnumeration * U_EXPORT2 TimeZone::createEnumeration(int32_t rawOffset)
```

Комментарий исходника

```
Returns an enumeration over time zone IDs with a given raw
offset from GMT.  There may be several times zones with the
same GMT offset that differ in the way they handle daylight
savings time.  For example, the state of Arizona doesn't
observe daylight savings time.  If you ask for the time zone
IDs corresponding to GMT-7:00, you'll get back an enumeration
over two time zone IDs: "America/Denver," which corresponds to
Mountain Standard Time in the winter and Mountain Daylight Time
in the summer, and "America/Phoenix", which corresponds to
Mountain Standard Time year-round, even in the summer.

@param rawOffset an offset from GMT in milliseconds, ignoring
the effect of daylight savings time, if any
@return an enumeration object, owned by the caller
@stable ICU 2.4
```

<a id="sym-1826921"></a>

## TimeZone::createEnumeration

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/timezone.h, строка 238 · prototype

```
StringEnumeration * U_EXPORT2 TimeZone::createEnumeration(const char * country)
```

Комментарий исходника

```
Returns an enumeration over time zone IDs associated with the
given country.  Some zones are affiliated with no country
(e.g., "UTC"); these may also be retrieved, as a group.

@param country The ISO 3166 two-letter country code, or NULL to
retrieve zones not affiliated with any country.
@return an enumeration object, owned by the caller
@stable ICU 2.4
```

<a id="sym-1826922"></a>

## TimeZone::countEquivalentIDs

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/timezone.h, строка 254 · prototype

```
int32_t U_EXPORT2 TimeZone::countEquivalentIDs(const UnicodeString & id)
```

Комментарий исходника

```
Returns the number of IDs in the equivalency group that
includes the given ID.  An equivalency group contains zones
that have the same GMT offset and rules.

<p>The returned count includes the given ID; it is always >= 1.
The given ID must be a system time zone.  If it is not, returns
zero.
@param id a system time zone ID
@return the number of zones in the equivalency group containing
'id', or zero if 'id' is not a valid system ID
@see #getEquivalentID
@stable ICU 2.0
```

<a id="sym-1826923"></a>

## TimeZone::getEquivalentID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/timezone.h, строка 275 · prototype

```
const UnicodeString U_EXPORT2 TimeZone::getEquivalentID(const UnicodeString & id,int32_t index)
```

Комментарий исходника

```
Returns an ID in the equivalency group that
includes the given ID.  An equivalency group contains zones
that have the same GMT offset and rules.

<p>The given index must be in the range 0..n-1, where n is the
value returned by <code>countEquivalentIDs(id)</code>.  For
some value of 'index', the returned value will be equal to the
given id.  If the given id is not a valid system time zone, or
if 'index' is out of range, then returns an empty string.
@param id a system time zone ID
@param index a value from 0 to n-1, where n is the value
returned by <code>countEquivalentIDs(id)</code>
@return the ID of the index-th zone in the equivalency group
containing 'id', or an empty string if 'id' is not a valid
system ID or 'index' is out of range
@see #countEquivalentIDs
@stable ICU 2.0
```

<a id="sym-1826924"></a>

## TimeZone::detectHostTimeZone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/timezone.h, строка 301 · prototype

```
TimeZone * U_EXPORT2 TimeZone::detectHostTimeZone()
```

Комментарий исходника

```
Creates an instance of TimeZone detected from the current host
system configuration. If the host system detection routines fail,
or if they specify a TimeZone or TimeZone offset which is not
recognized, then the special TimeZone "Etc/Unknown" is returned.

Note that ICU4C does not change the default time zone unless
`TimeZone::adoptDefault(TimeZone*)` or 
`TimeZone::setDefault(const TimeZone&)` is explicitly called by a
user. This method does not update the current ICU's default,
and may return a different TimeZone from the one returned by
`TimeZone::createDefault()`.

<p>This function is not thread safe.</p>

@return  A new instance of TimeZone detected from the current host system
         configuration.
@see adoptDefault
@see setDefault
@see createDefault
@see getUnknown
@stable ICU 55
```

<a id="sym-1826925"></a>

## TimeZone::createDefault

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/timezone.h, строка 316 · prototype

```
TimeZone * U_EXPORT2 TimeZone::createDefault(void)
```

Комментарий исходника

```
Creates a new copy of the default TimeZone for this host. Unless the default time
zone has already been set using adoptDefault() or setDefault(), the default is
determined by querying the host system configuration. If the host system detection
routines fail, or if they specify a TimeZone or TimeZone offset which is not
recognized, then the special TimeZone "Etc/Unknown" is instantiated and made the
default.

@return   A default TimeZone. Clients are responsible for deleting the time zone
          object returned.
@see getUnknown
@stable ICU 2.0
```

<a id="sym-1826926"></a>

## TimeZone::adoptDefault

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/timezone.h, строка 331 · prototype

```
void U_EXPORT2 TimeZone::adoptDefault(TimeZone * zone)
```

Комментарий исходника

```
Sets the default time zone (i.e., what's returned by createDefault()) to be the
specified time zone.  If NULL is specified for the time zone, the default time
zone is set to the default host time zone.  This call adopts the TimeZone object
passed in; the client is no longer responsible for deleting it.

<p>This function is not thread safe. It is an error for multiple threads
to concurrently attempt to set the default time zone, or for any thread
to attempt to reference the default zone while another thread is setting it.

@param zone  A pointer to the new TimeZone object to use as the default.
@stable ICU 2.0
```

<a id="sym-1826927"></a>

## TimeZone::setDefault

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/timezone.h, строка 344 · prototype

```
void U_EXPORT2 TimeZone::setDefault(const TimeZone & zone)
```

Комментарий исходника

```
Same as adoptDefault(), except that the TimeZone object passed in is NOT adopted;
the caller remains responsible for deleting it.

<p>See the thread safety note under adoptDefault().

@param zone  The given timezone.
@system
@stable ICU 2.0
```

<a id="sym-1826928"></a>

## TimeZone::getTZDataVersion

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/timezone.h, строка 353 · prototype

```
const char * U_EXPORT2 TimeZone::getTZDataVersion(UErrorCode & status)
```

Комментарий исходника

```
Returns the timezone data version currently used by ICU.
@param status Output param to filled in with a success or an error.
@return the version string, such as "2007f"
@stable ICU 3.8
```

<a id="sym-1826929"></a>

## TimeZone::getCanonicalID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/timezone.h, строка 368 · prototype

```
UnicodeString & U_EXPORT2 TimeZone::getCanonicalID(const UnicodeString & id,UnicodeString & canonicalID,UErrorCode & status)
```

Комментарий исходника

```
Returns the canonical system timezone ID or the normalized
custom time zone ID for the given time zone ID.
@param id            The input time zone ID to be canonicalized.
@param canonicalID   Receives the canonical system time zone ID
                     or the custom time zone ID in normalized format.
@param status        Receives the status.  When the given time zone ID
                     is neither a known system time zone ID nor a
                     valid custom time zone ID, U_ILLEGAL_ARGUMENT_ERROR
                     is set.
@return A reference to the result.
@stable ICU 4.0
```

<a id="sym-1826930"></a>

## TimeZone::getCanonicalID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/timezone.h, строка 386 · prototype

```
UnicodeString & U_EXPORT2 TimeZone::getCanonicalID(const UnicodeString & id,UnicodeString & canonicalID,UBool & isSystemID,UErrorCode & status)
```

Комментарий исходника

```
Returns the canonical system time zone ID or the normalized
custom time zone ID for the given time zone ID.
@param id            The input time zone ID to be canonicalized.
@param canonicalID   Receives the canonical system time zone ID
                     or the custom time zone ID in normalized format.
@param isSystemID    Receives if the given ID is a known system
                     time zone ID.
@param status        Receives the status.  When the given time zone ID
                     is neither a known system time zone ID nor a
                     valid custom time zone ID, U_ILLEGAL_ARGUMENT_ERROR
                     is set.
@return A reference to the result.
@stable ICU 4.0
```

<a id="sym-1826931"></a>

## TimeZone::getWindowsID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/timezone.h, строка 411 · prototype

```
UnicodeString & U_EXPORT2 TimeZone::getWindowsID(const UnicodeString & id,UnicodeString & winid,UErrorCode & status)
```

Комментарий исходника

```
Converts a system time zone ID to an equivalent Windows time zone ID. For example,
Windows time zone ID "Pacific Standard Time" is returned for input "America/Los_Angeles".

<p>There are system time zones that cannot be mapped to Windows zones. When the input
system time zone ID is unknown or unmappable to a Windows time zone, then the result will be
empty, but the operation itself remains successful (no error status set on return).

<p>This implementation utilizes <a href="http://unicode.org/cldr/charts/supplemental/zone_tzid.html">
Zone-Tzid mapping data</a>. The mapping data is updated time to time. To get the latest changes,
please read the ICU user guide section <a href="http://userguide.icu-project.org/datetime/timezone#TOC-Updating-the-Time-Zone-Data">
Updating the Time Zone Data</a>.

@param id        A system time zone ID.
@param winid     Receives a Windows time zone ID. When the input system time zone ID is unknown
                 or unmappable to a Windows time zone ID, then an empty string is set on return.
@param status    Receives the status.
@return          A reference to the result (<code>winid</code>).
@see getIDForWindowsID

@stable ICU 52
```

<a id="sym-1826932"></a>

## TimeZone::getIDForWindowsID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/timezone.h, строка 440 · prototype

```
UnicodeString & U_EXPORT2 TimeZone::getIDForWindowsID(const UnicodeString & winid,const char * region,UnicodeString & id,UErrorCode & status)
```

Комментарий исходника

```
Converts a Windows time zone ID to an equivalent system time zone ID
for a region. For example, system time zone ID "America/Los_Angeles" is returned
for input Windows ID "Pacific Standard Time" and region "US" (or <code>null</code>),
"America/Vancouver" is returned for the same Windows ID "Pacific Standard Time" and
region "CA".

<p>Not all Windows time zones can be mapped to system time zones. When the input
Windows time zone ID is unknown or unmappable to a system time zone, then the result
will be empty, but the operation itself remains successful (no error status set on return).

<p>This implementation utilizes <a href="http://unicode.org/cldr/charts/supplemental/zone_tzid.html">
Zone-Tzid mapping data</a>. The mapping data is updated time to time. To get the latest changes,
please read the ICU user guide section <a href="http://userguide.icu-project.org/datetime/timezone#TOC-Updating-the-Time-Zone-Data">
Updating the Time Zone Data</a>.

@param winid     A Windows time zone ID.
@param region    A null-terminated region code, or <code>NULL</code> if no regional preference.
@param id        Receives a system time zone ID. When the input Windows time zone ID is unknown
                 or unmappable to a system time zone ID, then an empty string is set on return.
@param status    Receives the status.
@return          A reference to the result (<code>id</code>).
@see getWindowsID

@stable ICU 52
```

<a id="sym-1826933"></a>

## TimeZone::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/timezone.h, строка 452 · prototype

```
UBool TimeZone::operator ==(const TimeZone & that) const
```

Комментарий исходника

```
Returns true if the two TimeZones are equal.  (The TimeZone version only compares
IDs, but subclasses are expected to also compare the fields they add.)

@param that  The TimeZone object to be compared with.
@return      True if the given TimeZone is equal to this TimeZone; false
             otherwise.
@stable ICU 2.0
```

<a id="sym-1826934"></a>

## TimeZone::operator !=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/timezone.h, строка 463 · function

```
UBool TimeZone::operator !=(const TimeZone & that) const
```

AST · строки 463–463

```
463 Возвращает !operator==(that)
```

<a id="sym-1826935"></a>

## TimeZone::getOffset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/timezone.h, строка 489 · prototype

```
int32_t TimeZone::getOffset(uint8_t era,int32_t year,int32_t month,int32_t day,uint8_t dayOfWeek,int32_t millis,UErrorCode & status) const
```

Явное объявление · строки 489–489

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1826936"></a>

## TimeZone::getOffset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/timezone.h, строка 512 · prototype

```
int32_t TimeZone::getOffset(uint8_t era,int32_t year,int32_t month,int32_t day,uint8_t dayOfWeek,int32_t milliseconds,int32_t monthLength,UErrorCode & status) const
```

Явное объявление · строки 512–512

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1826937"></a>

## TimeZone::getOffset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/timezone.h, строка 539 · prototype

```
void TimeZone::getOffset(UDate date,UBool local,int32_t & rawOffset,int32_t & dstOffset,UErrorCode & ec) const
```

Комментарий исходника

```
Returns the time zone raw and GMT offset for the given moment
in time.  Upon return, local-millis = GMT-millis + rawOffset +
dstOffset.  All computations are performed in the proleptic
Gregorian calendar.  The default implementation in the TimeZone
class delegates to the 8-argument getOffset().

@param date moment in time for which to return offsets, in
units of milliseconds from January 1, 1970 0:00 GMT, either GMT
time or local wall time, depending on `local'.
@param local if true, `date' is local wall time; otherwise it
is in GMT time.
@param rawOffset output parameter to receive the raw offset, that
is, the offset not including DST adjustments
@param dstOffset output parameter to receive the DST offset,
that is, the offset to be added to `rawOffset' to obtain the
total offset between local and GMT time. If DST is not in
effect, this value is zero; otherwise it is a positive value,
typically one hour.
@param ec input-output error code

@stable ICU 2.8
```

<a id="sym-1826938"></a>

## TimeZone::setRawOffset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/timezone.h, строка 549 · prototype

```
void TimeZone::setRawOffset(int32_t offsetMillis)
```

Явное объявление · строки 549–549

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1826939"></a>

## TimeZone::getRawOffset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/timezone.h, строка 558 · prototype

```
int32_t TimeZone::getRawOffset(void) const
```

Явное объявление · строки 558–558

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1826940"></a>

## TimeZone::getID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/timezone.h, строка 567 · prototype

```
UnicodeString & TimeZone::getID(UnicodeString & ID) const
```

[Разбор связанной реализации](symbols-1827.md#sym-1826967)

Комментарий исходника

```
Fills in "ID" with the TimeZone's ID.

@param ID  Receives this TimeZone's ID.
@return    A reference to 'ID'
@stable ICU 2.0
```

<a id="sym-1826941"></a>

## TimeZone::setID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/timezone.h, строка 582 · prototype

```
void TimeZone::setID(const UnicodeString & ID)
```

[Разбор связанной реализации](symbols-1827.md#sym-1826968)

Комментарий исходника

```
Sets the TimeZone's ID to the specified value.  This doesn't affect any other
fields (for example, if you say<
blockquote><pre>
.     TimeZone* foo = TimeZone::createTimeZone("America/New_York");
.     foo.setID("America/Los_Angeles");
</pre>\htmlonly</blockquote>\endhtmlonly
the time zone's GMT offset and daylight-savings rules don't change to those for
Los Angeles.  They're still those for New York.  Only the ID has changed.)

@param ID  The new time zone ID.
@stable ICU 2.0
```

<a id="sym-1826942"></a>

## TimeZone::getDisplayName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/timezone.h, строка 646 · prototype

```
UnicodeString & TimeZone::getDisplayName(UnicodeString & result) const
```

Комментарий исходника

```
Returns a name of this time zone suitable for presentation to the user
in the default locale.
This method returns the long name, not including daylight savings.
If the display name is not available for the locale,
then this method returns a string in the localized GMT offset format
such as <code>GMT[+-]HH:mm</code>.
@param result the human-readable name of this time zone in the default locale.
@return       A reference to 'result'.
@stable ICU 2.0
```

<a id="sym-1826943"></a>

## TimeZone::getDisplayName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/timezone.h, строка 661 · prototype

```
UnicodeString & TimeZone::getDisplayName(const Locale & locale,UnicodeString & result) const
```

Комментарий исходника

```
Returns a name of this time zone suitable for presentation to the user
in the specified locale.
This method returns the long name, not including daylight savings.
If the display name is not available for the locale,
then this method returns a string in the localized GMT offset format
such as <code>GMT[+-]HH:mm</code>.
@param locale the locale in which to supply the display name.
@param result the human-readable name of this time zone in the given locale
              or in the default locale if the given locale is not recognized.
@return       A reference to 'result'.
@stable ICU 2.0
```

<a id="sym-1826944"></a>

## TimeZone::getDisplayName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/timezone.h, строка 675 · prototype

```
UnicodeString & TimeZone::getDisplayName(UBool inDaylight,EDisplayType style,UnicodeString & result) const
```

Комментарий исходника

```
Returns a name of this time zone suitable for presentation to the user
in the default locale.
If the display name is not available for the locale,
then this method returns a string in the localized GMT offset format
such as <code>GMT[+-]HH:mm</code>.
@param inDaylight if true, return the daylight savings name.
@param style
@param result the human-readable name of this time zone in the default locale.
@return       A reference to 'result'.
@stable ICU 2.0
```

<a id="sym-1826945"></a>

## TimeZone::getDisplayName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/timezone.h, строка 691 · prototype

```
UnicodeString & TimeZone::getDisplayName(UBool inDaylight,EDisplayType style,const Locale & locale,UnicodeString & result) const
```

Комментарий исходника

```
Returns a name of this time zone suitable for presentation to the user
in the specified locale.
If the display name is not available for the locale,
then this method returns a string in the localized GMT offset format
such as <code>GMT[+-]HH:mm</code>.
@param inDaylight if true, return the daylight savings name.
@param style
@param locale the locale in which to supply the display name.
@param result the human-readable name of this time zone in the given locale
              or in the default locale if the given locale is not recognized.
@return       A reference to 'result'.
@stable ICU 2.0
```

<a id="sym-1826946"></a>

## TimeZone::useDaylightTime

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/timezone.h, строка 727 · prototype

```
UBool TimeZone::useDaylightTime(void) const
```

Явное объявление · строки 727–727

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1826947"></a>

## TimeZone::inDaylightTime

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/timezone.h, строка 742 · prototype

```
UBool TimeZone::inDaylightTime(UDate date,UErrorCode & status) const
```

Явное объявление · строки 742–742

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1826948"></a>

## TimeZone::hasSameRules

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/timezone.h, строка 752 · prototype

```
UBool TimeZone::hasSameRules(const TimeZone & other) const
```

Комментарий исходника

```
Returns true if this zone has the same rule and offset as another zone.
That is, if this zone differs only in ID, if at all.
@param other the <code>TimeZone</code> object to be compared with
@return true if the given zone is the same as this one,
with the possible exception of the ID
@stable ICU 2.0
```

<a id="sym-1826949"></a>

## TimeZone::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/timezone.h, строка 761 · prototype

```
TimeZone * TimeZone::clone(void) const
```

Явное объявление · строки 761–761

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1826950"></a>

## TimeZone::getStaticClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/timezone.h, строка 769 · prototype

```
UClassID U_EXPORT2 TimeZone::getStaticClassID(void)
```

Комментарий исходника

```
Return the class ID for this class.  This is useful only for
comparing to a return value from getDynamicClassID().
@return The class ID for all objects of this class.
@stable ICU 2.0
```

<a id="sym-1826951"></a>

## TimeZone::getDynamicClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/timezone.h, строка 782 · prototype

```
UClassID TimeZone::getDynamicClassID(void) const
```

Явное объявление · строки 782–782

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1826952"></a>

## TimeZone::getDSTSavings

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/timezone.h, строка 799 · prototype

```
int32_t TimeZone::getDSTSavings() const
```

Комментарий исходника

```
Returns the amount of time to be added to local standard time
to get local wall clock time.
<p>
The default implementation always returns 3600000 milliseconds
(i.e., one hour) if this time zone observes Daylight Saving
Time. Otherwise, 0 (zero) is returned.
<p>
If an underlying TimeZone implementation subclass supports
historical Daylight Saving Time changes, this method returns
the known latest daylight saving value.

@return the amount of saving time in milliseconds
@stable ICU 3.6
```

<a id="sym-1826953"></a>

## TimeZone::getRegion

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/timezone.h, строка 818 · prototype

```
int32_t U_EXPORT2 TimeZone::getRegion(const UnicodeString & id,char * region,int32_t capacity,UErrorCode & status)
```

Комментарий исходника

```
Gets the region code associated with the given
system time zone ID. The region code is either ISO 3166
2-letter country code or UN M.49 3-digit area code.
When the time zone is not associated with a specific location,
for example - "Etc/UTC", "EST5EDT", then this method returns
"001" (UN M.49 area code for World).

@param id            The system time zone ID.
@param region        Output buffer for receiving the region code.
@param capacity      The size of the output buffer.
@param status        Receives the status.  When the given time zone ID
                     is not a known system time zone ID,
                     U_ILLEGAL_ARGUMENT_ERROR is set.
@return The length of the output region code.
@stable ICU 4.8
```

<a id="sym-1826954"></a>

## TimeZone::TimeZone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/timezone.h, строка 827 · prototype

```
TimeZone::TimeZone()
```

Комментарий исходника

```
Default constructor.  ID is initialized to the empty string.
@stable ICU 2.0
```

<a id="sym-1826955"></a>

## TimeZone::TimeZone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/timezone.h, строка 834 · prototype

```
TimeZone::TimeZone(const UnicodeString & id)
```

Комментарий исходника

```
Construct a TimeZone with a given ID.
@param id a system time zone ID
@stable ICU 2.0
```

<a id="sym-1826956"></a>

## TimeZone::TimeZone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/timezone.h, строка 841 · prototype

```
TimeZone::TimeZone(const TimeZone & source)
```

Комментарий исходника

```
Copy constructor.
@param source the object to be copied.
@stable ICU 2.0
```

<a id="sym-1826957"></a>

## TimeZone::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/timezone.h, строка 848 · prototype

```
TimeZone & TimeZone::operator =(const TimeZone & right)
```

Комментарий исходника

```
Default assignment operator.
@param right the object to be copied.
@stable ICU 2.0
```

<a id="sym-1826958"></a>

## TimeZone::loadRule

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/timezone.h, строка 860 · prototype

```
UResourceBundle * TimeZone::loadRule(const UResourceBundle * top,const UnicodeString & ruleid,UResourceBundle * oldbundle,UErrorCode & status)
```

Комментарий исходника

```
Utility function. For internally loading rule data.
@param top Top resource bundle for tz data
@param ruleid ID of rule to load
@param oldbundle Old bundle to reuse or NULL
@param status Status parameter
@return either a new bundle or *oldbundle
@internal
```

<a id="sym-1826959"></a>

## TimeZone::createCustomTimeZone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/timezone.h, строка 867 · prototype

```
TimeZone * TimeZone::createCustomTimeZone(const UnicodeString &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1826960"></a>

## TimeZone::findID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/timezone.h, строка 877 · prototype

```
const char16_t * TimeZone::findID(const UnicodeString & id)
```

Комментарий исходника

```
Finds the given ID in the Olson tzdata. If the given ID is found in the tzdata,
returns the pointer to the ID resource. This method is exposed through ZoneMeta class
for ICU internal implementation and useful for building hashtable using a time zone
ID as a key.
@param id zone id string
@return the pointer of the ID resource, or NULL.
```

<a id="sym-1826961"></a>

## TimeZone::dereferOlsonLink

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/timezone.h, строка 887 · prototype

```
const char16_t * TimeZone::dereferOlsonLink(const UnicodeString & id)
```

Комментарий исходника

```
Resolve a link in Olson tzdata.  When the given id is known and it's not a link,
the id itself is returned.  When the given id is known and it is a link, then
dereferenced zone id is returned.  When the given id is unknown, then it returns
NULL.
@param id zone id string
@return the dereferenced zone or NULL
```

<a id="sym-1826962"></a>

## TimeZone::getRegion

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/timezone.h, строка 895 · prototype

```
const char16_t * TimeZone::getRegion(const UnicodeString & id)
```

Комментарий исходника

```
Returns the region code associated with the given zone,
or NULL if the zone is not known.
@param id zone id string
@return the region associated with the given zone
```

<a id="sym-1826963"></a>

## TimeZone::getRegion

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/timezone.h, строка 907 · prototype

```
const char16_t * TimeZone::getRegion(const UnicodeString & id,UErrorCode & status)
```

Комментарий исходника

```
Returns the region code associated with the given zone,
or NULL if the zone is not known.
@param id zone id string
@param status Status parameter
@return the region associated with the given zone
@internal
```

<a id="sym-1826964"></a>

## TimeZone::parseCustomID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/timezone.h, строка 921 · prototype

```
UBool TimeZone::parseCustomID(const UnicodeString & id,int32_t & sign,int32_t & hour,int32_t & minute,int32_t & second)
```

Комментарий исходника

```
Parses the given custom time zone identifier
@param id id A string of the form GMT[+-]hh:mm, GMT[+-]hhmm, or
GMT[+-]hh.
@param sign Receves parsed sign, 1 for positive, -1 for negative.
@param hour Receives parsed hour field
@param minute Receives parsed minute field
@param second Receives parsed second field
@return Returns TRUE when the given custom id is valid.
```

<a id="sym-1826965"></a>

## TimeZone::getCustomID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/timezone.h, строка 934 · prototype

```
UnicodeString & TimeZone::getCustomID(const UnicodeString & id,UnicodeString & normalized,UErrorCode & status)
```

Комментарий исходника

```
Parse a custom time zone identifier and return the normalized
custom time zone identifier for the given custom id string.
@param id a string of the form GMT[+-]hh:mm, GMT[+-]hhmm, or
GMT[+-]hh.
@param normalized Receives the normalized custom ID
@param status Receives the status.  When the input ID string is invalid,
U_ILLEGAL_ARGUMENT_ERROR is set.
@return The normalized custom id string.
```

<a id="sym-1826966"></a>

## TimeZone::formatCustomID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/timezone.h, строка 946 · prototype

```
UnicodeString & TimeZone::formatCustomID(int32_t hour,int32_t min,int32_t sec,UBool negative,UnicodeString & id)
```

Комментарий исходника

```
Returns the normalized custom time zone ID for the given offset fields.
@param hour offset hours
@param min offset minutes
@param sec offset seconds
@param negative sign of the offset, TRUE for negative offset.
@param id Receves the format result (normalized custom ID)
@return The reference to id
```

<a id="sym-1826967"></a>

## TimeZone::getID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/timezone.h, строка 958 · function

```
UnicodeString & TimeZone::getID(UnicodeString & ID) const
```

AST · строки 958–962

```
960 Записывает в ID значение fID
961 Возвращает ID
```

<a id="sym-1826968"></a>

## TimeZone::setID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/timezone.h, строка 967 · function

```
void TimeZone::setID(const UnicodeString & ID)
```

Выполняет присваивание fID из ID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 967–970

```
969 Записывает в fID значение ID
```

<a id="sym-1826969"></a>

## TimeUnit::createInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tmunit.h, строка 65 · prototype

```
TimeUnit * U_EXPORT2 TimeUnit::createInstance(UTimeUnitFields timeUnitField,UErrorCode & status)
```

Комментарий исходника

```
Create Instance.
@param timeUnitField  time unit field based on which the instance
                      is created.
@param status         input-output error code.
                      If the timeUnitField is invalid,
                      then this will be set to U_ILLEGAL_ARGUMENT_ERROR.
@return               a TimeUnit instance
@stable ICU 4.2
```

<a id="sym-1826970"></a>

## TimeUnit::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tmunit.h, строка 73 · prototype

```
UObject * TimeUnit::clone() const
```

Комментарий исходника

```
Override clone.
@stable ICU 4.2
```

<a id="sym-1826971"></a>

## TimeUnit::TimeUnit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tmunit.h, строка 79 · prototype

```
TimeUnit::TimeUnit(const TimeUnit & other)
```

Комментарий исходника

```
Copy operator.
@stable ICU 4.2
```

<a id="sym-1826972"></a>

## TimeUnit::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tmunit.h, строка 85 · prototype

```
TimeUnit & TimeUnit::operator =(const TimeUnit & other)
```

Комментарий исходника

```
Assignment operator.
@stable ICU 4.2
```

<a id="sym-1826973"></a>

## TimeUnit::getDynamicClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tmunit.h, строка 95 · prototype

```
UClassID TimeUnit::getDynamicClassID() const
```

Комментарий исходника

```
Returns a unique class ID for this object POLYMORPHICALLY.
This method implements a simple form of RTTI used by ICU.
@return The class ID for this object. All objects of a given
class have the same class ID.  Objects of other classes have
different class IDs.
@stable ICU 4.2
```

<a id="sym-1826974"></a>

## TimeUnit::getStaticClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tmunit.h, строка 103 · prototype

```
UClassID U_EXPORT2 TimeUnit::getStaticClassID()
```

Комментарий исходника

```
Returns the class ID for this class. This is used to compare to
the return value of getDynamicClassID().
@return The class ID for all objects of this class.
@stable ICU 4.2
```

<a id="sym-1826975"></a>

## TimeUnit::getTimeUnitField

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tmunit.h, строка 111 · prototype

```
UTimeUnitFields TimeUnit::getTimeUnitField() const
```

Комментарий исходника

```
Get time unit field.
@return time unit field.
@stable ICU 4.2
```

<a id="sym-1826976"></a>

## TimeUnit::~TimeUnit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tmunit.h, строка 117 · prototype

```
TimeUnit::~TimeUnit()
```

Комментарий исходника

```
Destructor.
@stable ICU 4.2
```

<a id="sym-1826977"></a>

## TimeUnit::TimeUnit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tmunit.h, строка 126 · prototype

```
TimeUnit::TimeUnit(UTimeUnitFields timeUnitField)
```

Комментарий исходника

```
Constructor
@internal (private)
```

<a id="sym-1826978"></a>

## TimeUnitAmount::TimeUnitAmount

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tmutamt.h, строка 47 · prototype

```
TimeUnitAmount::TimeUnitAmount(const Formattable & number,TimeUnit::UTimeUnitFields timeUnitField,UErrorCode & status)
```

Комментарий исходника

```
Construct TimeUnitAmount object with the given number and the
given time unit. 
@param number        a numeric object; number.isNumeric() must be TRUE
@param timeUnitField the time unit field of a time unit
@param status        the input-output error code. 
                     If the number is not numeric or the timeUnitField
                     is not valid,
                     then this will be set to a failing value:
                     U_ILLEGAL_ARGUMENT_ERROR.
@stable ICU 4.2
```

<a id="sym-1826979"></a>

## TimeUnitAmount::TimeUnitAmount

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tmutamt.h, строка 63 · prototype

```
TimeUnitAmount::TimeUnitAmount(double amount,TimeUnit::UTimeUnitFields timeUnitField,UErrorCode & status)
```

Комментарий исходника

```
Construct TimeUnitAmount object with the given numeric amount and the
given time unit. 
@param amount        a numeric amount.
@param timeUnitField the time unit field on which a time unit amount
                     object will be created.
@param status        the input-output error code. 
                     If the timeUnitField is not valid,
                     then this will be set to a failing value:
                     U_ILLEGAL_ARGUMENT_ERROR.
@stable ICU 4.2
```

<a id="sym-1826980"></a>

## TimeUnitAmount::TimeUnitAmount

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tmutamt.h, строка 71 · prototype

```
TimeUnitAmount::TimeUnitAmount(const TimeUnitAmount & other)
```

Комментарий исходника

```
Copy constructor 
@stable ICU 4.2
```

<a id="sym-1826981"></a>

## TimeUnitAmount::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tmutamt.h, строка 78 · prototype

```
TimeUnitAmount & TimeUnitAmount::operator =(const TimeUnitAmount & other)
```

Комментарий исходника

```
Assignment operator
@stable ICU 4.2
```

<a id="sym-1826982"></a>

## TimeUnitAmount::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tmutamt.h, строка 86 · prototype

```
UObject * TimeUnitAmount::clone() const
```

Комментарий исходника

```
Clone. 
@return a polymorphic clone of this object. The result will have the same               class as returned by getDynamicClassID().
@stable ICU 4.2
```

<a id="sym-1826983"></a>

## TimeUnitAmount::~TimeUnitAmount

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tmutamt.h, строка 93 · prototype

```
TimeUnitAmount::~TimeUnitAmount()
```

Комментарий исходника

```
Destructor
@stable ICU 4.2
```

<a id="sym-1826984"></a>

## TimeUnitAmount::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tmutamt.h, строка 102 · prototype

```
UBool TimeUnitAmount::operator ==(const UObject & other) const
```

Комментарий исходника

```
Equality operator.  
@param other  the object to compare to.
@return       true if this object is equal to the given object.
@stable ICU 4.2
```

<a id="sym-1826985"></a>

## TimeUnitAmount::operator !=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tmutamt.h, строка 111 · prototype

```
UBool TimeUnitAmount::operator !=(const UObject & other) const
```

[Разбор связанной реализации](symbols-1827.md#sym-1826990)

Комментарий исходника

```
Not-equality operator.  
@param other  the object to compare to.
@return       true if this object is not equal to the given object.
@stable ICU 4.2
```

<a id="sym-1826986"></a>

## TimeUnitAmount::getStaticClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tmutamt.h, строка 125 · prototype

```
UClassID U_EXPORT2 TimeUnitAmount::getStaticClassID(void)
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
@stable ICU 4.2
```

<a id="sym-1826987"></a>

## TimeUnitAmount::getDynamicClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tmutamt.h, строка 139 · prototype

```
UClassID TimeUnitAmount::getDynamicClassID(void) const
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
@stable ICU 4.2
```

<a id="sym-1826988"></a>

## TimeUnitAmount::getTimeUnit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tmutamt.h, строка 147 · prototype

```
const TimeUnit & TimeUnitAmount::getTimeUnit() const
```

Комментарий исходника

```
Get the time unit.
@return time unit object.
@stable ICU 4.2
```

<a id="sym-1826989"></a>

## TimeUnitAmount::getTimeUnitField

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tmutamt.h, строка 154 · prototype

```
TimeUnit::UTimeUnitFields TimeUnitAmount::getTimeUnitField() const
```

Комментарий исходника

```
Get the time unit field value.
@return time unit field value.
@stable ICU 4.2
```

<a id="sym-1826990"></a>

## TimeUnitAmount::operator !=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tmutamt.h, строка 160 · function

```
UBool TimeUnitAmount::operator !=(const UObject & other) const
```

AST · строки 160–162

```
161 Возвращает !operator==(other)
```

<a id="sym-1826991"></a>

## TimeUnitFormat::TimeUnitFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tmutfmt.h, строка 95 · prototype

```
TimeUnitFormat::TimeUnitFormat(UErrorCode & status)
```

Комментарий исходника

```
Create TimeUnitFormat with default locale, and full name style.
Use setLocale and/or setFormat to modify.
@deprecated ICU 53
```

<a id="sym-1826992"></a>

## TimeUnitFormat::TimeUnitFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tmutfmt.h, строка 101 · prototype

```
TimeUnitFormat::TimeUnitFormat(const Locale & locale,UErrorCode & status)
```

Комментарий исходника

```
Create TimeUnitFormat given locale, and full name style.
@deprecated ICU 53
```

<a id="sym-1826993"></a>

## TimeUnitFormat::TimeUnitFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tmutfmt.h, строка 107 · prototype

```
TimeUnitFormat::TimeUnitFormat(const Locale & locale,UTimeUnitFormatStyle style,UErrorCode & status)
```

Комментарий исходника

```
Create TimeUnitFormat given locale and style.
@deprecated ICU 53
```

<a id="sym-1826994"></a>

## TimeUnitFormat::TimeUnitFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tmutfmt.h, строка 113 · prototype

```
TimeUnitFormat::TimeUnitFormat(const TimeUnitFormat &)
```

Комментарий исходника

```
Copy constructor.
@deprecated ICU 53
```

<a id="sym-1826995"></a>

## TimeUnitFormat::~TimeUnitFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tmutfmt.h, строка 119 · prototype

```
TimeUnitFormat::~TimeUnitFormat()
```

Комментарий исходника

```
deconstructor
@deprecated ICU 53
```

<a id="sym-1826996"></a>

## TimeUnitFormat::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tmutfmt.h, строка 127 · prototype

```
Format * TimeUnitFormat::clone(void) const
```

Комментарий исходника

```
Clone this Format object polymorphically. The caller owns the result and
should delete it when done.
@return    A copy of the object.
@deprecated ICU 53
```

<a id="sym-1826997"></a>

## TimeUnitFormat::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tmutfmt.h, строка 133 · prototype

```
TimeUnitFormat & TimeUnitFormat::operator =(const TimeUnitFormat & other)
```

Комментарий исходника

```
Assignment operator
@deprecated ICU 53
```

<a id="sym-1826998"></a>

## TimeUnitFormat::operator !=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tmutfmt.h, строка 142 · prototype

```
UBool TimeUnitFormat::operator !=(const Format & other) const
```

[Разбор связанной реализации](symbols-1828.md#sym-1827014)

Комментарий исходника

```
Return true if the given Format objects are not semantically equal.
Objects of different subclasses are considered unequal.
@param other the object to be compared with.
@return      true if the given Format objects are not semantically equal.
@deprecated ICU 53
```

<a id="sym-1826999"></a>

## TimeUnitFormat::setLocale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tmutfmt.h, строка 150 · prototype

```
void TimeUnitFormat::setLocale(const Locale & locale,UErrorCode & status)
```

Комментарий исходника

```
Set the locale used for formatting or parsing.
@param locale  the locale to be set
@param status  output param set to success/failure code on exit
@deprecated ICU 53
```

<a id="sym-1827000"></a>

## TimeUnitFormat::setNumberFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tmutfmt.h, строка 159 · prototype

```
void TimeUnitFormat::setNumberFormat(const NumberFormat & format,UErrorCode & status)
```

Комментарий исходника

```
Set the number format used for formatting or parsing.
@param format  the number formatter to be set
@param status  output param set to success/failure code on exit
@deprecated ICU 53
```

