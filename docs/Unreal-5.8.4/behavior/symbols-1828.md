# Записи 1827001–1828000

[По модулям](README.md) · [Предыдущий том](symbols-1827.md) · [Следующий том](symbols-1829.md)

<a id="sym-1827001"></a>

## TimeUnitFormat::parseObject

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tmutfmt.h, строка 166 · prototype

```
void TimeUnitFormat::parseObject(const UnicodeString & source,Formattable & result,ParsePosition & pos) const
```

Комментарий исходника

```
Parse a TimeUnitAmount.
@see Format#parseObject(const UnicodeString&, Formattable&, ParsePosition&) const;
@deprecated ICU 53
```

<a id="sym-1827002"></a>

## TimeUnitFormat::getStaticClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tmutfmt.h, строка 181 · prototype

```
UClassID U_EXPORT2 TimeUnitFormat::getStaticClassID(void)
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
@deprecated ICU 53
```

<a id="sym-1827003"></a>

## TimeUnitFormat::getDynamicClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tmutfmt.h, строка 194 · prototype

```
UClassID TimeUnitFormat::getDynamicClassID(void) const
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
@deprecated ICU 53
```

<a id="sym-1827004"></a>

## TimeUnitFormat::create

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tmutfmt.h, строка 200 · prototype

```
void TimeUnitFormat::create(UTimeUnitFormatStyle style,UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827005"></a>

## TimeUnitFormat::setup

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tmutfmt.h, строка 204 · prototype

```
void TimeUnitFormat::setup(UErrorCode & status)
```

Комментарий исходника

```
it might actually be simpler to make them Decimal Formats later.
initialize all private data members
```

<a id="sym-1827006"></a>

## TimeUnitFormat::initDataMembers

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tmutfmt.h, строка 207 · prototype

```
void TimeUnitFormat::initDataMembers(UErrorCode & status)
```

Комментарий исходника

```
initialize data member without fill in data for fTimeUnitToCountToPattern
```

<a id="sym-1827007"></a>

## TimeUnitFormat::readFromCurrentLocale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tmutfmt.h, строка 210 · prototype

```
void TimeUnitFormat::readFromCurrentLocale(UTimeUnitFormatStyle style,const char * key,const UVector & pluralCounts,UErrorCode & status)
```

Комментарий исходника

```
initialize fTimeUnitToCountToPatterns from current locale's resource.
```

<a id="sym-1827008"></a>

## TimeUnitFormat::checkConsistency

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tmutfmt.h, строка 215 · prototype

```
void TimeUnitFormat::checkConsistency(UTimeUnitFormatStyle style,const char * key,UErrorCode & status)
```

Комментарий исходника

```
check completeness of fTimeUnitToCountToPatterns against all time units,
and all plural rules, fill in fallback as necessary.
```

<a id="sym-1827009"></a>

## TimeUnitFormat::searchInLocaleChain

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tmutfmt.h, строка 218 · prototype

```
void TimeUnitFormat::searchInLocaleChain(UTimeUnitFormatStyle style,const char * key,const char * localeName,TimeUnit::UTimeUnitFields field,const UnicodeString &,const char *,Hashtable *,UErrorCode &)
```

Комментарий исходника

```
fill in fTimeUnitToCountToPatterns from locale fall-back chain
```

<a id="sym-1827010"></a>

## TimeUnitFormat::initHash

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tmutfmt.h, строка 223 · prototype

```
Hashtable * TimeUnitFormat::initHash(UErrorCode & status)
```

Комментарий исходника

```
initialize hash table
```

<a id="sym-1827011"></a>

## TimeUnitFormat::deleteHash

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tmutfmt.h, строка 226 · prototype

```
void TimeUnitFormat::deleteHash(Hashtable * htable)
```

Комментарий исходника

```
delete hash table
```

<a id="sym-1827012"></a>

## TimeUnitFormat::copyHash

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tmutfmt.h, строка 229 · prototype

```
void TimeUnitFormat::copyHash(const Hashtable * source,Hashtable * target,UErrorCode & status)
```

Комментарий исходника

```
copy hash table
```

<a id="sym-1827013"></a>

## TimeUnitFormat::getTimeUnitName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tmutfmt.h, строка 232 · prototype

```
const char * TimeUnitFormat::getTimeUnitName(TimeUnit::UTimeUnitFields field,UErrorCode & status)
```

Комментарий исходника

```
get time unit name, such as "year", from time unit field enum, such as
UTIMEUNIT_YEAR.
```

<a id="sym-1827014"></a>

## TimeUnitFormat::operator !=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tmutfmt.h, строка 238 · function

```
UBool TimeUnitFormat::operator !=(const Format & other) const
```

AST · строки 238–240

```
239 Возвращает !operator==(other)
```

<a id="sym-1827015"></a>

## Transliterator::integerToken

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 533 · prototype

```
Token Transliterator::integerToken(int32_t)
```

[Разбор связанной реализации](symbols-1828.md#sym-1827080)

Комментарий исходника

```
Return a token containing an integer.
@return a token containing an integer.
@internal
```

<a id="sym-1827016"></a>

## Transliterator::pointerToken

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 540 · prototype

```
Token Transliterator::pointerToken(void *)
```

[Разбор связанной реализации](symbols-1828.md#sym-1827081)

Комментарий исходника

```
Return a token containing a pointer.
@return a token containing a pointer.
@internal
```

<a id="sym-1827017"></a>

## Transliterator::Transliterator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 571 · prototype

```
Transliterator::Transliterator(const UnicodeString & ID,UnicodeFilter * adoptedFilter)
```

Комментарий исходника

```
Default constructor.
@param ID the string identifier for this transliterator
@param adoptedFilter the filter.  Any character for which
<tt>filter.contains()</tt> returns <tt>false</tt> will not be
altered by this transliterator.  If <tt>filter</tt> is
<tt>null</tt> then no filtering is applied.
@stable ICU 2.4
```

<a id="sym-1827018"></a>

## Transliterator::Transliterator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 577 · prototype

```
Transliterator::Transliterator(const Transliterator &)
```

Комментарий исходника

```
Copy constructor.
@stable ICU 2.4
```

<a id="sym-1827019"></a>

## Transliterator::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 583 · prototype

```
Transliterator & Transliterator::operator =(const Transliterator &)
```

Комментарий исходника

```
Assignment operator.
@stable ICU 2.4
```

<a id="sym-1827020"></a>

## Transliterator::createBasicInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 596 · prototype

```
Transliterator * Transliterator::createBasicInstance(const UnicodeString & id,const UnicodeString * canon)
```

Комментарий исходника

```
Create a transliterator from a basic ID.  This is an ID
containing only the forward direction source, target, and
variant.
@param id a basic ID of the form S-T or S-T/V.
@param canon canonical ID to assign to the object, or
NULL to leave the ID unchanged
@return a newly created Transliterator or null if the ID is
invalid.
@stable ICU 2.4
```

<a id="sym-1827021"></a>

## Transliterator::~Transliterator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 609 · prototype

```
Transliterator::~Transliterator()
```

Комментарий исходника

```
Destructor.
@stable ICU 2.0
```

<a id="sym-1827022"></a>

## Transliterator::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 625 · prototype

```
Transliterator * Transliterator::clone() const
```

Комментарий исходника

```
Implements Cloneable.
All subclasses are encouraged to implement this method if it is
possible and reasonable to do so.  Subclasses that are to be
registered with the system using <tt>registerInstance()</tt>
are required to implement this method.  If a subclass does not
implement clone() properly and is registered with the system
using registerInstance(), then the default clone() implementation
will return null, and calls to createInstance() will fail.

@return a copy of the object.
@see #registerInstance
@stable ICU 2.0
```

<a id="sym-1827023"></a>

## Transliterator::transliterate

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 642 · prototype

```
int32_t Transliterator::transliterate(Replaceable & text,int32_t start,int32_t limit) const
```

Комментарий исходника

```
Transliterates a segment of a string, with optional filtering.

@param text the string to be transliterated
@param start the beginning index, inclusive; <code>0 <= start
<= limit</code>.
@param limit the ending index, exclusive; <code>start <= limit
<= text.length()</code>.
@return The new limit index.  The text previously occupying <code>[start,
limit)</code> has been transliterated, possibly to a string of a different
length, at <code>[start, </code><em>new-limit</em><code>)</code>, where
<em>new-limit</em> is the return value. If the input offsets are out of bounds,
the returned value is -1 and the input string remains unchanged.
@stable ICU 2.0
```

<a id="sym-1827024"></a>

## Transliterator::transliterate

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 650 · prototype

```
void Transliterator::transliterate(Replaceable & text) const
```

Комментарий исходника

```
Transliterates an entire string in place. Convenience method.
@param text the string to be transliterated
@stable ICU 2.0
```

<a id="sym-1827025"></a>

## Transliterator::transliterate

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 716 · prototype

```
void Transliterator::transliterate(Replaceable & text,UTransPosition & index,const UnicodeString & insertion,UErrorCode & status) const
```

Комментарий исходника

```
Transliterates the portion of the text buffer that can be
transliterated unambiguosly after new text has been inserted,
typically as a result of a keyboard event.  The new text in
<code>insertion</code> will be inserted into <code>text</code>
at <code>index.limit</code>, advancing
<code>index.limit</code> by <code>insertion.length()</code>.
Then the transliterator will try to transliterate characters of
<code>text</code> between <code>index.cursor</code> and
<code>index.limit</code>.  Characters before
<code>index.cursor</code> will not be changed.

<p>Upon return, values in <code>index</code> will be updated.
<code>index.start</code> will be advanced to the first
character that future calls to this method will read.
<code>index.cursor</code> and <code>index.limit</code> will
be adjusted to delimit the range of text that future calls to
this method may change.

<p>Typical usage of this method begins with an initial call
with <code>index.start</code> and <code>index.limit</code>
set to indicate the portion of <code>text</code> to be
transliterated, and <code>index.cursor == index.start</code>.
Thereafter, <code>index</code> can be used without
modification in future calls, provided that all changes to
<code>text</code> are made via this method.

<p>This method assumes that future calls may be made that will
insert new text into the buffer.  As a result, it only performs
unambiguous transliterations.  After the last call to this
method, there may be untransliterated text that is waiting for
more input to resolve an ambiguity.  In order to perform these
pending transliterations, clients should call {@link
#finishTransliteration } after the last call to this
method has been made.

@param text the buffer holding transliterated and untransliterated text
@param index an array of three integers.

<ul><li><code>index.start</code>: the beginning index,
inclusive; <code>0 <= index.start <= index.limit</code>.

<li><code>index.limit</code>: the ending index, exclusive;
<code>index.start <= index.limit <= text.length()</code>.
<code>insertion</code> is inserted at
<code>index.limit</code>.

<li><code>index.cursor</code>: the next character to be
considered for transliteration; <code>index.start <=
index.cursor <= index.limit</code>.  Characters before
<code>index.cursor</code> will not be changed by future calls
to this method.</ul>

@param insertion text to be inserted and possibly
transliterated into the translation buffer at
<code>index.limit</code>.  If <code>null</code> then no text
is inserted.
@param status    Output param to filled in with a success or an error.
@see #handleTransliterate
@exception IllegalArgumentException if <code>index</code>
is invalid
@see UTransPosition
@stable ICU 2.0
```

<a id="sym-1827026"></a>

## Transliterator::transliterate

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 735 · prototype

```
void Transliterator::transliterate(Replaceable & text,UTransPosition & index,UChar32 insertion,UErrorCode & status) const
```

Комментарий исходника

```
Transliterates the portion of the text buffer that can be
transliterated unambiguosly after a new character has been
inserted, typically as a result of a keyboard event.  This is a
convenience method.
@param text the buffer holding transliterated and
untransliterated text
@param index an array of three integers.
@param insertion text to be inserted and possibly
transliterated into the translation buffer at
<code>index.limit</code>.
@param status    Output param to filled in with a success or an error.
@see #transliterate(Replaceable&, UTransPosition&, const UnicodeString&, UErrorCode&) const
@stable ICU 2.0
```

<a id="sym-1827027"></a>

## Transliterator::transliterate

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 752 · prototype

```
void Transliterator::transliterate(Replaceable & text,UTransPosition & index,UErrorCode & status) const
```

Комментарий исходника

```
Transliterates the portion of the text buffer that can be
transliterated unambiguosly.  This is a convenience method; see
{@link
#transliterate(Replaceable&, UTransPosition&, const UnicodeString&, UErrorCode&) const }
for details.
@param text the buffer holding transliterated and
untransliterated text
@param index an array of three integers.
@param status    Output param to filled in with a success or an error.
@see #transliterate(Replaceable&, UTransPosition&, const UnicodeString&, UErrorCode &) const
@stable ICU 2.0
```

<a id="sym-1827028"></a>

## Transliterator::finishTransliteration

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 766 · prototype

```
void Transliterator::finishTransliteration(Replaceable & text,UTransPosition & index) const
```

Комментарий исходника

```
Finishes any pending transliterations that were waiting for
more characters.  Clients should call this method as the last
call after a sequence of one or more calls to
<code>transliterate()</code>.
@param text the buffer holding transliterated and
untransliterated text.
@param index the array of indices previously passed to {@link
#transliterate }
@stable ICU 2.0
```

<a id="sym-1827029"></a>

## Transliterator::_transliterate

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 786 · prototype

```
void Transliterator::_transliterate(Replaceable & text,UTransPosition & index,const UnicodeString * insertion,UErrorCode & status) const
```

Комментарий исходника

```
This internal method does incremental transliteration.  If the
'insertion' is non-null then we append it to 'text' before
proceeding.  This method calls through to the pure virtual
framework method handleTransliterate() to do the actual
work.
@param text the buffer holding transliterated and
untransliterated text
@param index an array of three integers.  See {@link
#transliterate(Replaceable, int[], String)}.
@param insertion text to be inserted and possibly
transliterated into the translation buffer at
<code>index.limit</code>.
@param status    Output param to filled in with a success or an error.
```

<a id="sym-1827030"></a>

## Transliterator::handleTransliterate

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 872 · prototype

```
void Transliterator::handleTransliterate(Replaceable & text,UTransPosition & pos,UBool incremental) const
```

Явное объявление · строки 872–872

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1827031"></a>

## Transliterator::filteredTransliterate

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 888 · prototype

```
void Transliterator::filteredTransliterate(Replaceable & text,UTransPosition & index,UBool incremental) const
```

Комментарий исходника

```
Transliterate a substring of text, as specified by index, taking filters
into account.  This method is for subclasses that need to delegate to
another transliterator.
@param text the text to be transliterated
@param index the position indices
@param incremental if TRUE, then assume more characters may be inserted
at index.limit, and postpone processing to accomodate future incoming
characters
@stable ICU 2.4
```

<a id="sym-1827032"></a>

## Transliterator::filteredTransliterate

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 921 · prototype

```
void Transliterator::filteredTransliterate(Replaceable & text,UTransPosition & index,UBool incremental,UBool rollback) const
```

Комментарий исходника

```
Top-level transliteration method, handling filtering, incremental and
non-incremental transliteration, and rollback.  All transliteration
public API methods eventually call this method with a rollback argument
of TRUE.  Other entities may call this method but rollback should be
FALSE.

<p>If this transliterator has a filter, break up the input text into runs
of unfiltered characters.  Pass each run to
subclass.handleTransliterate().

<p>In incremental mode, if rollback is TRUE, perform a special
incremental procedure in which several passes are made over the input
text, adding one character at a time, and committing successful
transliterations as they occur.  Unsuccessful transliterations are rolled
back and retried with additional characters to give correct results.

@param text the text to be transliterated
@param index the position indices
@param incremental if TRUE, then assume more characters may be inserted
at index.limit, and postpone processing to accomodate future incoming
characters
@param rollback if TRUE and if incremental is TRUE, then perform special
incremental processing, as described above, and undo partial
transliterations where necessary.  If incremental is FALSE then this
parameter is ignored.
```

<a id="sym-1827033"></a>

## Transliterator::getMaximumContextLength

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 941 · prototype

```
int32_t Transliterator::getMaximumContextLength(void) const
```

[Разбор связанной реализации](symbols-1828.md#sym-1827078)

Комментарий исходника

```
Returns the length of the longest context required by this transliterator.
This is <em>preceding</em> context.  The default implementation supplied
by <code>Transliterator</code> returns zero; subclasses
that use preceding context should override this method to return the
correct value.  For example, if a transliterator translates "ddd" (where
d is any digit) to "555" when preceded by "(ddd)", then the preceding
context length is 5, the length of "(ddd)".

@return The maximum number of preceding context characters this
transliterator needs to examine
@stable ICU 2.0
```

<a id="sym-1827034"></a>

## Transliterator::setMaximumContextLength

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 951 · prototype

```
void Transliterator::setMaximumContextLength(int32_t maxContextLength)
```

Комментарий исходника

```
Method for subclasses to use to set the maximum context length.
@param maxContextLength the new value to be set.
@see #getMaximumContextLength
@stable ICU 2.4
```

<a id="sym-1827035"></a>

## Transliterator::getID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 965 · prototype

```
const UnicodeString & Transliterator::getID(void) const
```

Комментарий исходника

```
Returns a programmatic identifier for this transliterator.
If this identifier is passed to <code>createInstance()</code>, it
will return this object, if it has been registered.
@return a programmatic identifier for this transliterator.
@see #registerInstance
@see #registerFactory
@see #getAvailableIDs
@stable ICU 2.0
```

<a id="sym-1827036"></a>

## Transliterator::getDisplayName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 976 · prototype

```
UnicodeString & U_EXPORT2 Transliterator::getDisplayName(const UnicodeString & ID,UnicodeString & result)
```

Комментарий исходника

```
Returns a name for this transliterator that is appropriate for
display to the user in the default locale.  See {@link
#getDisplayName } for details.
@param ID     the string identifier for this transliterator
@param result Output param to receive the display name
@return       A reference to 'result'.
@stable ICU 2.0
```

<a id="sym-1827037"></a>

## Transliterator::getDisplayName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 1000 · prototype

```
UnicodeString & U_EXPORT2 Transliterator::getDisplayName(const UnicodeString & ID,const Locale & inLocale,UnicodeString & result)
```

Комментарий исходника

```
Returns a name for this transliterator that is appropriate for
display to the user in the given locale.  This name is taken
from the locale resource data in the standard manner of the
<code>java.text</code> package.

<p>If no localized names exist in the system resource bundles,
a name is synthesized using a localized
<code>MessageFormat</code> pattern from the resource data.  The
arguments to this pattern are an integer followed by one or two
strings.  The integer is the number of strings, either 1 or 2.
The strings are formed by splitting the ID for this
transliterator at the first '-'.  If there is no '-', then the
entire ID forms the only string.
@param ID       the string identifier for this transliterator
@param inLocale the Locale in which the display name should be
                localized.
@param result   Output param to receive the display name
@return         A reference to 'result'.
@stable ICU 2.0
```

<a id="sym-1827038"></a>

## Transliterator::getFilter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 1011 · prototype

```
const UnicodeFilter * Transliterator::getFilter(void) const
```

Комментарий исходника

```
Returns the filter used by this transliterator, or <tt>NULL</tt>
if this transliterator uses no filter.
@return the filter used by this transliterator, or <tt>NULL</tt>
        if this transliterator uses no filter.
@stable ICU 2.0
```

<a id="sym-1827039"></a>

## Transliterator::orphanFilter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 1022 · prototype

```
UnicodeFilter * Transliterator::orphanFilter(void)
```

Комментарий исходника

```
Returns the filter used by this transliterator, or <tt>NULL</tt> if this
transliterator uses no filter.  The caller must eventually delete the
result.  After this call, this transliterator's filter is set to
<tt>NULL</tt>.
@return the filter used by this transliterator, or <tt>NULL</tt> if this
        transliterator uses no filter.
@stable ICU 2.4
```

<a id="sym-1827040"></a>

## Transliterator::adoptFilter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 1034 · prototype

```
void Transliterator::adoptFilter(UnicodeFilter * adoptedFilter)
```

Комментарий исходника

```
Changes the filter used by this transliterator.  If the filter
is set to <tt>null</tt> then no filtering will occur.

<p>Callers must take care if a transliterator is in use by
multiple threads.  The filter should not be changed by one
thread while another thread may be transliterating.
@param adoptedFilter the new filter to be adopted.
@stable ICU 2.0
```

<a id="sym-1827041"></a>

## Transliterator::createInverse

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 1055 · prototype

```
Transliterator * Transliterator::createInverse(UErrorCode & status) const
```

Комментарий исходника

```
Returns this transliterator's inverse.  See the class
documentation for details.  This implementation simply inverts
the two entities in the ID and attempts to retrieve the
resulting transliterator.  That is, if <code>getID()</code>
returns "A-B", then this method will return the result of
<code>createInstance("B-A")</code>, or <code>null</code> if that
call fails.

<p>Subclasses with knowledge of their inverse may wish to
override this method.

@param status Output param to filled in with a success or an error.
@return a transliterator that is an inverse, not necessarily
exact, of this transliterator, or <code>null</code> if no such
transliterator is registered.
@see #registerInstance
@stable ICU 2.0
```

<a id="sym-1827042"></a>

## Transliterator::createInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 1073 · prototype

```
Transliterator * U_EXPORT2 Transliterator::createInstance(const UnicodeString & ID,UTransDirection dir,UParseError & parseError,UErrorCode & status)
```

Комментарий исходника

```
Returns a <code>Transliterator</code> object given its ID.
The ID must be either a system transliterator ID or a ID registered
using <code>registerInstance()</code>.

@param ID a valid ID, as enumerated by <code>getAvailableIDs()</code>
@param dir        either FORWARD or REVERSE.
@param parseError Struct to recieve information on position
                  of error if an error is encountered
@param status     Output param to filled in with a success or an error.
@return A <code>Transliterator</code> object with the given ID
@see #registerInstance
@see #getAvailableIDs
@see #getID
@stable ICU 2.0
```

<a id="sym-1827043"></a>

## Transliterator::createInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 1088 · prototype

```
Transliterator * U_EXPORT2 Transliterator::createInstance(const UnicodeString & ID,UTransDirection dir,UErrorCode & status)
```

Комментарий исходника

```
Returns a <code>Transliterator</code> object given its ID.
The ID must be either a system transliterator ID or a ID registered
using <code>registerInstance()</code>.
@param ID a valid ID, as enumerated by <code>getAvailableIDs()</code>
@param dir        either FORWARD or REVERSE.
@param status     Output param to filled in with a success or an error.
@return A <code>Transliterator</code> object with the given ID
@stable ICU 2.0
```

<a id="sym-1827044"></a>

## Transliterator::createFromRules

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 1109 · prototype

```
Transliterator * U_EXPORT2 Transliterator::createFromRules(const UnicodeString & ID,const UnicodeString & rules,UTransDirection dir,UParseError & parseError,UErrorCode & status)
```

Комментарий исходника

```
Returns a <code>Transliterator</code> object constructed from
the given rule string.  This will be a rule-based Transliterator,
if the rule string contains only rules, or a
compound Transliterator, if it contains ID blocks, or a
null Transliterator, if it contains ID blocks which parse as
empty for the given direction.

@param ID            the id for the transliterator.
@param rules         rules, separated by ';'
@param dir           either FORWARD or REVERSE.
@param parseError    Struct to receive information on position
                     of error if an error is encountered
@param status        Output param set to success/failure code.
@return a newly created Transliterator
@stable ICU 2.0
```

<a id="sym-1827045"></a>

## Transliterator::toRules

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 1126 · prototype

```
UnicodeString & Transliterator::toRules(UnicodeString & result,UBool escapeUnprintable) const
```

Комментарий исходника

```
Create a rule string that can be passed to createFromRules()
to recreate this transliterator.
@param result the string to receive the rules.  Previous
contents will be deleted.
@param escapeUnprintable if TRUE then convert unprintable
character to their hex escape representations, \\uxxxx or
\\Uxxxxxxxx.  Unprintable characters are those other than
U+000A, U+0020..U+007E.
@stable ICU 2.0
```

<a id="sym-1827046"></a>

## Transliterator::countElements

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 1141 · prototype

```
int32_t Transliterator::countElements() const
```

Комментарий исходника

```
Return the number of elements that make up this transliterator.
For example, if the transliterator "NFD;Jamo-Latin;Latin-Greek"
were created, the return value of this method would be 3.

<p>If this transliterator is not composed of other
transliterators, then this method returns 1.
@return the number of transliterators that compose this
transliterator, or 1 if this transliterator is not composed of
multiple transliterators
@stable ICU 3.0
```

<a id="sym-1827047"></a>

## Transliterator::getElement

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 1162 · prototype

```
const Transliterator & Transliterator::getElement(int32_t index,UErrorCode & ec) const
```

Комментарий исходника

```
Return an element that makes up this transliterator.  For
example, if the transliterator "NFD;Jamo-Latin;Latin-Greek"
were created, the return value of this method would be one
of the three transliterator objects that make up that
transliterator: [NFD, Jamo-Latin, Latin-Greek].

<p>If this transliterator is not composed of other
transliterators, then this method will return a reference to
this transliterator when given the index 0.
@param index a value from 0..countElements()-1 indicating the
transliterator to return
@param ec input-output error code
@return one of the transliterators that makes up this
transliterator, if this transliterator is made up of multiple
transliterators, otherwise a reference to this object if given
an index of 0
@stable ICU 3.0
```

<a id="sym-1827048"></a>

## Transliterator::getSourceSet

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 1179 · prototype

```
UnicodeSet & Transliterator::getSourceSet(UnicodeSet & result) const
```

Комментарий исходника

```
Returns the set of all characters that may be modified in the
input text by this Transliterator.  This incorporates this
object's current filter; if the filter is changed, the return
value of this function will change.  The default implementation
returns an empty set.  Some subclasses may override {@link
#handleGetSourceSet } to return a more precise result.  The
return result is approximate in any case and is intended for
use by tests, tools, or utilities.
@param result receives result set; previous contents lost
@return a reference to result
@see #getTargetSet
@see #handleGetSourceSet
@stable ICU 2.4
```

<a id="sym-1827049"></a>

## Transliterator::handleGetSourceSet

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 1195 · prototype

```
void Transliterator::handleGetSourceSet(UnicodeSet & result) const
```

Комментарий исходника

```
Framework method that returns the set of all characters that
may be modified in the input text by this Transliterator,
ignoring the effect of this object's filter.  The base class
implementation returns the empty set.  Subclasses that wish to
implement this should override this method.
@return the set of characters that this transliterator may
modify.  The set may be modified, so subclasses should return a
newly-created object.
@param result receives result set; previous contents lost
@see #getSourceSet
@see #getTargetSet
@stable ICU 2.4
```

<a id="sym-1827050"></a>

## Transliterator::getTargetSet

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 1210 · prototype

```
UnicodeSet & Transliterator::getTargetSet(UnicodeSet & result) const
```

Комментарий исходника

```
Returns the set of all characters that may be generated as
replacement text by this transliterator.  The default
implementation returns the empty set.  Some subclasses may
override this method to return a more precise result.  The
return result is approximate in any case and is intended for
use by tests, tools, or utilities requiring such
meta-information.
@param result receives result set; previous contents lost
@return a reference to result
@see #getTargetSet
@stable ICU 2.4
```

<a id="sym-1827051"></a>

## Transliterator::registerFactory

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 1230 · prototype

```
void U_EXPORT2 Transliterator::registerFactory(const UnicodeString & id,Factory factory,Token context)
```

Комментарий исходника

```
Registers a factory function that creates transliterators of
a given ID.

Because ICU may choose to cache Transliterators internally, this must
be called at application startup, prior to any calls to
Transliterator::createXXX to avoid undefined behavior.

@param id the ID being registered
@param factory a function pointer that will be copied and
called later when the given ID is passed to createInstance()
@param context a context pointer that will be stored and
later passed to the factory function when an ID matching
the registration ID is being instantiated with this factory.
@stable ICU 2.0
```

<a id="sym-1827052"></a>

## Transliterator::registerInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 1255 · prototype

```
void U_EXPORT2 Transliterator::registerInstance(Transliterator * adoptedObj)
```

Комментарий исходника

```
Registers an instance <tt>obj</tt> of a subclass of
<code>Transliterator</code> with the system.  When
<tt>createInstance()</tt> is called with an ID string that is
equal to <tt>obj->getID()</tt>, then <tt>obj->clone()</tt> is
returned.

After this call the Transliterator class owns the adoptedObj
and will delete it.

Because ICU may choose to cache Transliterators internally, this must
be called at application startup, prior to any calls to
Transliterator::createXXX to avoid undefined behavior.

@param adoptedObj an instance of subclass of
<code>Transliterator</code> that defines <tt>clone()</tt>
@see #createInstance
@see #registerFactory
@see #unregister
@stable ICU 2.0
```

<a id="sym-1827053"></a>

## Transliterator::registerAlias

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 1271 · prototype

```
void U_EXPORT2 Transliterator::registerAlias(const UnicodeString & aliasID,const UnicodeString & realID)
```

Комментарий исходника

```
Registers an ID string as an alias of another ID string.
That is, after calling this function, <tt>createInstance(aliasID)</tt>
will return the same thing as <tt>createInstance(realID)</tt>.
This is generally used to create shorter, more mnemonic aliases
for long compound IDs.

@param aliasID The new ID being registered.
@param realID The ID that the new ID is to be an alias for.
This can be a compound ID and can include filters and should
refer to transliterators that have already been registered with
the framework, although this isn't checked.
@stable ICU 3.6
```

<a id="sym-1827054"></a>

## Transliterator::_registerFactory

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 1286 · prototype

```
void Transliterator::_registerFactory(const UnicodeString & id,Factory factory,Token context)
```

Комментарий исходника

```
@param id the ID being registered
@param factory a function pointer that will be copied and
called later when the given ID is passed to createInstance()
@param context a context pointer that will be stored and
later passed to the factory function when an ID matching
the registration ID is being instantiated with this factory.
@internal
```

<a id="sym-1827055"></a>

## Transliterator::_registerInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 1293 · prototype

```
void Transliterator::_registerInstance(Transliterator * adoptedObj)
```

Комментарий исходника

```
@internal
```

<a id="sym-1827056"></a>

## Transliterator::_registerAlias

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 1298 · prototype

```
void Transliterator::_registerAlias(const UnicodeString & aliasID,const UnicodeString & realID)
```

Комментарий исходника

```
@internal
```

<a id="sym-1827057"></a>

## Transliterator::_registerSpecialInverse

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 1333 · prototype

```
void Transliterator::_registerSpecialInverse(const UnicodeString & target,const UnicodeString & inverseTarget,UBool bidirectional)
```

Комментарий исходника

```
Register two targets as being inverses of one another.  For
example, calling registerSpecialInverse("NFC", "NFD", true) causes
Transliterator to form the following inverse relationships:

<pre>NFC => NFD
Any-NFC => Any-NFD
NFD => NFC
Any-NFD => Any-NFC</pre>

(Without the special inverse registration, the inverse of NFC
would be NFC-Any.)  Note that NFD is shorthand for Any-NFD, but
that the presence or absence of "Any-" is preserved.

<p>The relationship is symmetrical; registering (a, b) is
equivalent to registering (b, a).

<p>The relevant IDs must still be registered separately as
factories or classes.

<p>Only the targets are specified.  Special inverses always
have the form Any-Target1 <=> Any-Target2.  The target should
have canonical casing (the casing desired to be produced when
an inverse is formed) and should contain no whitespace or other
extraneous characters.

@param target the target against which to register the inverse
@param inverseTarget the inverse of target, that is
Any-target.getInverse() => Any-inverseTarget
@param bidirectional if true, register the reverse relation
as well, that is, Any-inverseTarget.getInverse() => Any-target
@internal
```

<a id="sym-1827058"></a>

## Transliterator::unregister

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 1357 · prototype

```
void U_EXPORT2 Transliterator::unregister(const UnicodeString & ID)
```

Комментарий исходника

```
Unregisters a transliterator or class.  This may be either
a system transliterator or a user transliterator or class.
Any attempt to construct an unregistered transliterator based
on its ID will fail.

Because ICU may choose to cache Transliterators internally, this should
be called during application shutdown, after all calls to
Transliterator::createXXX to avoid undefined behavior.

@param ID the ID of the transliterator or class
@return the <code>Object</code> that was registered with
<code>ID</code>, or <code>null</code> if none was
@see #registerInstance
@see #registerFactory
@stable ICU 2.0
```

<a id="sym-1827059"></a>

## Transliterator::getAvailableIDs

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 1370 · prototype

```
StringEnumeration * U_EXPORT2 Transliterator::getAvailableIDs(UErrorCode & ec)
```

Комментарий исходника

```
Return a StringEnumeration over the IDs available at the time of the
call, including user-registered IDs.
@param ec input-output error code
@return a newly-created StringEnumeration over the transliterators
available at the time of the call. The caller should delete this object
when done using it.
@stable ICU 3.0
```

<a id="sym-1827060"></a>

## Transliterator::countAvailableSources

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 1377 · prototype

```
int32_t U_EXPORT2 Transliterator::countAvailableSources(void)
```

Комментарий исходника

```
Return the number of registered source specifiers.
@return the number of registered source specifiers.
@stable ICU 2.0
```

<a id="sym-1827061"></a>

## Transliterator::getAvailableSource

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 1388 · prototype

```
UnicodeString & U_EXPORT2 Transliterator::getAvailableSource(int32_t index,UnicodeString & result)
```

Комментарий исходника

```
Return a registered source specifier.
@param index which specifier to return, from 0 to n-1, where
n = countAvailableSources()
@param result fill-in paramter to receive the source specifier.
If index is out of range, result will be empty.
@return reference to result
@stable ICU 2.0
```

<a id="sym-1827062"></a>

## Transliterator::countAvailableTargets

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 1399 · prototype

```
int32_t U_EXPORT2 Transliterator::countAvailableTargets(const UnicodeString & source)
```

Комментарий исходника

```
Return the number of registered target specifiers for a given
source specifier.
@param source the given source specifier.
@return the number of registered target specifiers for a given
        source specifier.
@stable ICU 2.0
```

<a id="sym-1827063"></a>

## Transliterator::getAvailableTarget

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 1412 · prototype

```
UnicodeString & U_EXPORT2 Transliterator::getAvailableTarget(int32_t index,const UnicodeString & source,UnicodeString & result)
```

Комментарий исходника

```
Return a registered target specifier for a given source.
@param index which specifier to return, from 0 to n-1, where
n = countAvailableTargets(source)
@param source the source specifier
@param result fill-in paramter to receive the target specifier.
If source is invalid or if index is out of range, result will
be empty.
@return reference to result
@stable ICU 2.0
```

<a id="sym-1827064"></a>

## Transliterator::countAvailableVariants

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 1423 · prototype

```
int32_t U_EXPORT2 Transliterator::countAvailableVariants(const UnicodeString & source,const UnicodeString & target)
```

Комментарий исходника

```
Return the number of registered variant specifiers for a given
source-target pair.
@param source    the source specifiers.
@param target    the target specifiers.
@stable ICU 2.0
```

<a id="sym-1827065"></a>

## Transliterator::getAvailableVariant

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 1439 · prototype

```
UnicodeString & U_EXPORT2 Transliterator::getAvailableVariant(int32_t index,const UnicodeString & source,const UnicodeString & target,UnicodeString & result)
```

Комментарий исходника

```
Return a registered variant specifier for a given source-target
pair.
@param index which specifier to return, from 0 to n-1, where
n = countAvailableVariants(source, target)
@param source the source specifier
@param target the target specifier
@param result fill-in paramter to receive the variant
specifier.  If source is invalid or if target is invalid or if
index is out of range, result will be empty.
@return reference to result
@stable ICU 2.0
```

<a id="sym-1827066"></a>

## Transliterator::_countAvailableSources

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 1451 · prototype

```
int32_t Transliterator::_countAvailableSources(void)
```

Комментарий исходника

```
Non-mutexed internal method
@internal
```

<a id="sym-1827067"></a>

## Transliterator::_getAvailableSource

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 1457 · prototype

```
UnicodeString & Transliterator::_getAvailableSource(int32_t index,UnicodeString & result)
```

Комментарий исходника

```
Non-mutexed internal method
@internal
```

<a id="sym-1827068"></a>

## Transliterator::_countAvailableTargets

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 1464 · prototype

```
int32_t Transliterator::_countAvailableTargets(const UnicodeString & source)
```

Комментарий исходника

```
Non-mutexed internal method
@internal
```

<a id="sym-1827069"></a>

## Transliterator::_getAvailableTarget

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 1470 · prototype

```
UnicodeString & Transliterator::_getAvailableTarget(int32_t index,const UnicodeString & source,UnicodeString & result)
```

Комментарий исходника

```
Non-mutexed internal method
@internal
```

<a id="sym-1827070"></a>

## Transliterator::_countAvailableVariants

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 1478 · prototype

```
int32_t Transliterator::_countAvailableVariants(const UnicodeString & source,const UnicodeString & target)
```

Комментарий исходника

```
Non-mutexed internal method
@internal
```

<a id="sym-1827071"></a>

## Transliterator::_getAvailableVariant

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 1485 · prototype

```
UnicodeString & Transliterator::_getAvailableVariant(int32_t index,const UnicodeString & source,const UnicodeString & target,UnicodeString & result)
```

Комментарий исходника

```
Non-mutexed internal method
@internal
```

<a id="sym-1827072"></a>

## Transliterator::setID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 1499 · prototype

```
void Transliterator::setID(const UnicodeString & id)
```

[Разбор связанной реализации](symbols-1828.md#sym-1827079)

Комментарий исходника

```
Set the ID of this transliterators.  Subclasses shouldn't do
this, unless the underlying script behavior has changed.
@param id the new id t to be set.
@stable ICU 2.4
```

<a id="sym-1827073"></a>

## Transliterator::getStaticClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 1513 · prototype

```
UClassID U_EXPORT2 Transliterator::getStaticClassID(void)
```

Комментарий исходника

```
Return the class ID for this class.  This is useful only for
comparing to a return value from getDynamicClassID().
Note that Transliterator is an abstract base class, and therefor
no fully constructed object will  have a dynamic
UCLassID that equals the UClassID returned from
TRansliterator::getStaticClassID().
@return       The class ID for class Transliterator.
@stable ICU 2.0
```

<a id="sym-1827074"></a>

## Transliterator::getDynamicClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 1530 · prototype

```
UClassID Transliterator::getDynamicClassID(void) const
```

Явное объявление · строки 1530–1530

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1827075"></a>

## Transliterator::initializeRegistry

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 1533 · prototype

```
UBool Transliterator::initializeRegistry(UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827076"></a>

## Transliterator::countAvailableIDs

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 1544 · prototype

```
int32_t U_EXPORT2 Transliterator::countAvailableIDs(void)
```

Комментарий исходника

```
Return the number of IDs currently registered with the system.
To retrieve the actual IDs, call getAvailableID(i) with
i from 0 to countAvailableIDs() - 1.
@return the number of IDs currently registered with the system.
@obsolete ICU 3.4 use getAvailableIDs() instead
```

<a id="sym-1827077"></a>

## Transliterator::getAvailableID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 1558 · prototype

```
const UnicodeString & U_EXPORT2 Transliterator::getAvailableID(int32_t index)
```

Комментарий исходника

```
Return the index-th available ID.  index must be between 0
and countAvailableIDs() - 1, inclusive.  If index is out of
range, the result of getAvailableID(0) is returned.
@param index the given ID index.
@return      the index-th available ID.  index must be between 0
             and countAvailableIDs() - 1, inclusive.  If index is out of
             range, the result of getAvailableID(0) is returned.
@obsolete ICU 3.4 use getAvailableIDs() instead; this function
is not thread safe, since it returns a reference to storage that
may become invalid if another thread calls unregister
```

<a id="sym-1827078"></a>

## Transliterator::getMaximumContextLength

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 1562 · function

```
int32_t Transliterator::getMaximumContextLength(void) const
```

AST · строки 1562–1564

```
1563 Возвращает maximumContextLength
```

<a id="sym-1827079"></a>

## Transliterator::setID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 1566 · function

```
void Transliterator::setID(const UnicodeString & id)
```

AST · строки 1566–1571

```
1567 Записывает в ID значение id
1569 Вызывает ID.append((char16_t)0)
1570 Вызывает ID.truncate(ID.length()-1)
```

<a id="sym-1827080"></a>

## Transliterator::integerToken

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 1574 · function

```
Transliterator::Token Transliterator::integerToken(int32_t i)
```

AST · строки 1574–1578

```
1575 Объявляет — Token t;
1576 Записывает в t.integer значение i
1577 Возвращает t
```

<a id="sym-1827081"></a>

## Transliterator::pointerToken

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/translit.h, строка 1580 · function

```
Transliterator::Token Transliterator::pointerToken(void * p)
```

AST · строки 1580–1584

```
1581 Объявляет — Token t;
1582 Записывает в t.pointer значение p
1583 Возвращает t
```

<a id="sym-1827082"></a>

## TimeZoneFormat::TimeZoneFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 278 · prototype

```
TimeZoneFormat::TimeZoneFormat(const TimeZoneFormat & other)
```

Комментарий исходника

```
Copy constructor.
@stable ICU 50
```

<a id="sym-1827083"></a>

## TimeZoneFormat::~TimeZoneFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 284 · prototype

```
TimeZoneFormat::~TimeZoneFormat()
```

Комментарий исходника

```
Destructor.
@stable ICU 50
```

<a id="sym-1827084"></a>

## TimeZoneFormat::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 290 · prototype

```
TimeZoneFormat & TimeZoneFormat::operator =(const TimeZoneFormat & other)
```

Комментарий исходника

```
Assignment operator.
@stable ICU 50
```

<a id="sym-1827085"></a>

## TimeZoneFormat::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 300 · prototype

```
UBool TimeZoneFormat::operator ==(const Format & other) const
```

Комментарий исходника

```
Return true if the given Format objects are semantically equal.
Objects of different subclasses are considered unequal.
@param other The object to be compared with.
@return Return TRUE if the given Format objects are semantically equal.
               Objects of different subclasses are considered unequal.
@stable ICU 50
```

<a id="sym-1827086"></a>

## TimeZoneFormat::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 308 · prototype

```
Format * TimeZoneFormat::clone() const
```

Комментарий исходника

```
Clone this object polymorphically. The caller is responsible
for deleting the result when done.
@return A copy of the object
@stable ICU 50
```

<a id="sym-1827087"></a>

## TimeZoneFormat::createInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 318 · prototype

```
TimeZoneFormat * U_EXPORT2 TimeZoneFormat::createInstance(const Locale & locale,UErrorCode & status)
```

Комментарий исходника

```
Creates an instance of <code>TimeZoneFormat</code> for the given locale.
@param locale The locale.
@param status Receives the status.
@return An instance of <code>TimeZoneFormat</code> for the given locale,
         owned by the caller.
@stable ICU 50
```

<a id="sym-1827088"></a>

## TimeZoneFormat::getTimeZoneNames

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 325 · prototype

```
const TimeZoneNames * TimeZoneFormat::getTimeZoneNames() const
```

Комментарий исходника

```
Returns the time zone display name data used by this instance.
@return The time zone display name data.
@stable ICU 50
```

<a id="sym-1827089"></a>

## TimeZoneFormat::adoptTimeZoneNames

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 334 · prototype

```
void TimeZoneFormat::adoptTimeZoneNames(TimeZoneNames * tznames)
```

Комментарий исходника

```
Sets the time zone display name data to this format instnace.
The caller should not delete the TimeZoenNames object after it is adopted
by this call.
@param tznames TimeZoneNames object to be adopted.
@stable ICU 50
```

<a id="sym-1827090"></a>

## TimeZoneFormat::setTimeZoneNames

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 341 · prototype

```
void TimeZoneFormat::setTimeZoneNames(const TimeZoneNames & tznames)
```

Комментарий исходника

```
Sets the time zone display name data to this format instnace.
@param tznames TimeZoneNames object to be set.
@stable ICU 50
```

<a id="sym-1827091"></a>

## TimeZoneFormat::getGMTPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 350 · prototype

```
UnicodeString & TimeZoneFormat::getGMTPattern(UnicodeString & pattern) const
```

Комментарий исходника

```
Returns the localized GMT format pattern.
@param pattern Receives the localized GMT format pattern.
@return A reference to the result pattern.
@see #setGMTPattern
@stable ICU 50
```

<a id="sym-1827092"></a>

## TimeZoneFormat::setGMTPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 360 · prototype

```
void TimeZoneFormat::setGMTPattern(const UnicodeString & pattern,UErrorCode & status)
```

Комментарий исходника

```
Sets the localized GMT format pattern. The pattern must contain
a single argument {0}, for example "GMT {0}".
@param pattern The localized GMT format pattern to be used by this object.
@param status Recieves the status.
@see #getGMTPattern
@stable ICU 50
```

<a id="sym-1827093"></a>

## TimeZoneFormat::getGMTOffsetPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 370 · prototype

```
UnicodeString & TimeZoneFormat::getGMTOffsetPattern(UTimeZoneFormatGMTOffsetPatternType type,UnicodeString & pattern) const
```

Комментарий исходника

```
Returns the offset pattern used for localized GMT format.
@param type The offset pattern type enum.
@param pattern Receives the offset pattern.
@return A reference to the result pattern.
@see #setGMTOffsetPattern
@stable ICU 50
```

<a id="sym-1827094"></a>

## TimeZoneFormat::setGMTOffsetPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 380 · prototype

```
void TimeZoneFormat::setGMTOffsetPattern(UTimeZoneFormatGMTOffsetPatternType type,const UnicodeString & pattern,UErrorCode & status)
```

Комментарий исходника

```
Sets the offset pattern for the given offset type.
@param type The offset pattern type enum.
@param pattern The offset pattern used for localized GMT format for the type.
@param status Receives the status.
@see #getGMTOffsetPattern
@stable ICU 50
```

<a id="sym-1827095"></a>

## TimeZoneFormat::getGMTOffsetDigits

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 391 · prototype

```
UnicodeString & TimeZoneFormat::getGMTOffsetDigits(UnicodeString & digits) const
```

Комментарий исходника

```
Returns the decimal digit characters used for localized GMT format.
The return string contains exactly 10 code points (may include Unicode
supplementary character) representing digit 0 to digit 9 in the ascending
order.
@param digits Receives the decimal digits used for localized GMT format.
@see #setGMTOffsetDigits
@stable ICU 50
```

<a id="sym-1827096"></a>

## TimeZoneFormat::setGMTOffsetDigits

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 405 · prototype

```
void TimeZoneFormat::setGMTOffsetDigits(const UnicodeString & digits,UErrorCode & status)
```

Комментарий исходника

```
Sets the decimal digit characters used for localized GMT format.
The input <code>digits</code> must contain exactly 10 code points
(Unicode supplementary characters are also allowed) representing
digit 0 to digit 9 in the ascending order. When the input <code>digits</code>
does not satisfy the condition, <code>U_ILLEGAL_ARGUMENT_ERROR</code>
will be set to the return status.
@param digits The decimal digits used for localized GMT format.
@param status Receives the status.
@see #getGMTOffsetDigits
@stable ICU 50
```

<a id="sym-1827097"></a>

## TimeZoneFormat::getGMTZeroFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 414 · prototype

```
UnicodeString & TimeZoneFormat::getGMTZeroFormat(UnicodeString & gmtZeroFormat) const
```

Комментарий исходника

```
Returns the localized GMT format string for GMT(UTC) itself (GMT offset is 0).
@param gmtZeroFormat Receives the localized GMT string string for GMT(UTC) itself.
@return A reference to the result GMT string.
@see #setGMTZeroFormat
@stable ICU 50
```

<a id="sym-1827098"></a>

## TimeZoneFormat::setGMTZeroFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 423 · prototype

```
void TimeZoneFormat::setGMTZeroFormat(const UnicodeString & gmtZeroFormat,UErrorCode & status)
```

Комментарий исходника

```
Sets the localized GMT format string for GMT(UTC) itself (GMT offset is 0).
@param gmtZeroFormat The localized GMT format string for GMT(UTC).
@param status Receives the status.
@see #getGMTZeroFormat
@stable ICU 50
```

<a id="sym-1827099"></a>

## TimeZoneFormat::getDefaultParseOptions

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 432 · prototype

```
uint32_t TimeZoneFormat::getDefaultParseOptions(void) const
```

Комментарий исходника

```
Returns the bitwise flags of UTimeZoneFormatParseOption representing the default parse
options used by this object.
@return the default parse options.
@see ParseOption
@stable ICU 50
```

<a id="sym-1827100"></a>

## TimeZoneFormat::setDefaultParseOptions

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 442 · prototype

```
void TimeZoneFormat::setDefaultParseOptions(uint32_t flags)
```

Комментарий исходника

```
Sets the default parse options.
<p><b>Note</b>: By default, an instance of <code>TimeZoneFormat</code>
created by {@link #createInstance} has no parse options set (UTZFMT_PARSE_OPTION_NONE).
To specify multipe options, use bitwise flags of UTimeZoneFormatParseOption.
@see #UTimeZoneFormatParseOption
@stable ICU 50
```

<a id="sym-1827101"></a>

## TimeZoneFormat::formatOffsetISO8601Basic

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 459 · prototype

```
UnicodeString & TimeZoneFormat::formatOffsetISO8601Basic(int32_t offset,UBool useUtcIndicator,UBool isShort,UBool ignoreSeconds,UnicodeString & result,UErrorCode & status) const
```

Комментарий исходника

```
Returns the ISO 8601 basic time zone string for the given offset.
For example, "-08", "-0830" and "Z"

@param offset the offset from GMT(UTC) in milliseconds.
@param useUtcIndicator true if ISO 8601 UTC indicator "Z" is used when the offset is 0.
@param isShort true if shortest form is used.
@param ignoreSeconds true if non-zero offset seconds is appended.
@param result Receives the ISO format string.
@param status Receives the status
@return the ISO 8601 basic format.
@see #formatOffsetISO8601Extended
@see #parseOffsetISO8601
@stable ICU 51
```

<a id="sym-1827102"></a>

## TimeZoneFormat::formatOffsetISO8601Extended

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 477 · prototype

```
UnicodeString & TimeZoneFormat::formatOffsetISO8601Extended(int32_t offset,UBool useUtcIndicator,UBool isShort,UBool ignoreSeconds,UnicodeString & result,UErrorCode & status) const
```

Комментарий исходника

```
Returns the ISO 8601 extended time zone string for the given offset.
For example, "-08:00", "-08:30" and "Z"

@param offset the offset from GMT(UTC) in milliseconds.
@param useUtcIndicator true if ISO 8601 UTC indicator "Z" is used when the offset is 0.
@param isShort true if shortest form is used.
@param ignoreSeconds true if non-zero offset seconds is appended.
@param result Receives the ISO format string.
@param status Receives the status
@return the ISO 8601 basic format.
@see #formatOffsetISO8601Extended
@see #parseOffsetISO8601
@stable ICU 51
```

<a id="sym-1827103"></a>

## TimeZoneFormat::formatOffsetLocalizedGMT

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 499 · prototype

```
UnicodeString & TimeZoneFormat::formatOffsetLocalizedGMT(int32_t offset,UnicodeString & result,UErrorCode & status) const
```

Комментарий исходника

```
Returns the localized GMT(UTC) offset format for the given offset.
The localized GMT offset is defined by;
<ul>
<li>GMT format pattern (e.g. "GMT {0}" - see {@link #getGMTPattern})
<li>Offset time pattern (e.g. "+HH:mm" - see {@link #getGMTOffsetPattern})
<li>Offset digits (e.g. "0123456789" - see {@link #getGMTOffsetDigits})
<li>GMT zero format (e.g. "GMT" - see {@link #getGMTZeroFormat})
</ul>
This format always uses 2 digit hours and minutes. When the given offset has non-zero
seconds, 2 digit seconds field will be appended. For example,
GMT+05:00 and GMT+05:28:06.
@param offset the offset from GMT(UTC) in milliseconds.
@param status Receives the status
@param result Receives the localized GMT format string.
@return A reference to the result.
@see #parseOffsetLocalizedGMT
@stable ICU 50
```

<a id="sym-1827104"></a>

## TimeZoneFormat::formatOffsetShortLocalizedGMT

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 520 · prototype

```
UnicodeString & TimeZoneFormat::formatOffsetShortLocalizedGMT(int32_t offset,UnicodeString & result,UErrorCode & status) const
```

Комментарий исходника

```
Returns the short localized GMT(UTC) offset format for the given offset.
The short localized GMT offset is defined by;
<ul>
<li>GMT format pattern (e.g. "GMT {0}" - see {@link #getGMTPattern})
<li>Offset time pattern (e.g. "+HH:mm" - see {@link #getGMTOffsetPattern})
<li>Offset digits (e.g. "0123456789" - see {@link #getGMTOffsetDigits})
<li>GMT zero format (e.g. "GMT" - see {@link #getGMTZeroFormat})
</ul>
This format uses the shortest representation of offset. The hours field does not
have leading zero and lower fields with zero will be truncated. For example,
GMT+5 and GMT+530.
@param offset the offset from GMT(UTC) in milliseconds.
@param status Receives the status
@param result Receives the short localized GMT format string.
@return A reference to the result.
@see #parseOffsetShortLocalizedGMT
@stable ICU 51
```

<a id="sym-1827105"></a>

## TimeZoneFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 537 · prototype

```
UnicodeString & TimeZoneFormat::format(UTimeZoneFormatStyle style,const TimeZone & tz,UDate date,UnicodeString & name,UTimeZoneFormatTimeType * timeType=NULL) const
```

Комментарий исходника

```
Returns the display name of the time zone at the given date for the style.
@param style The style (e.g. <code>UTZFMT_STYLE_GENERIC_LONG</code>, <code>UTZFMT_STYLE_LOCALIZED_GMT</code>...)
@param tz The time zone.
@param date The date.
@param name Receives the display name.
@param timeType the output argument for receiving the time type (standard/daylight/unknown)
used for the display name, or NULL if the information is not necessary.
@return A reference to the result
@see #UTimeZoneFormatStyle
@see #UTimeZoneFormatTimeType
@stable ICU 50
```

<a id="sym-1827106"></a>

## TimeZoneFormat::parseOffsetISO8601

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 554 · prototype

```
int32_t TimeZoneFormat::parseOffsetISO8601(const UnicodeString & text,ParsePosition & pos) const
```

Комментарий исходника

```
Returns offset from GMT(UTC) in milliseconds for the given ISO 8601
style time zone string. When the given string is not an ISO 8601 time zone
string, this method sets the current position as the error index
to <code>ParsePosition pos</code> and returns 0.
@param text The text contains ISO8601 style time zone string (e.g. "-08:00", "Z")
             at the position.
@param pos The ParsePosition object.
@return The offset from GMT(UTC) in milliseconds for the given ISO 8601 style
             time zone string.
@see #formatOffsetISO8601Basic
@see #formatOffsetISO8601Extended
@stable ICU 50
```

<a id="sym-1827107"></a>

## TimeZoneFormat::parseOffsetLocalizedGMT

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 568 · prototype

```
int32_t TimeZoneFormat::parseOffsetLocalizedGMT(const UnicodeString & text,ParsePosition & pos) const
```

Комментарий исходника

```
Returns offset from GMT(UTC) in milliseconds for the given localized GMT
offset format string. When the given string cannot be parsed, this method
sets the current position as the error index to <code>ParsePosition pos</code>
and returns 0.
@param text The text contains a localized GMT offset string at the position.
@param pos The ParsePosition object.
@return The offset from GMT(UTC) in milliseconds for the given localized GMT
         offset format string.
@see #formatOffsetLocalizedGMT
@stable ICU 50
```

<a id="sym-1827108"></a>

## TimeZoneFormat::parseOffsetShortLocalizedGMT

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 582 · prototype

```
int32_t TimeZoneFormat::parseOffsetShortLocalizedGMT(const UnicodeString & text,ParsePosition & pos) const
```

Комментарий исходника

```
Returns offset from GMT(UTC) in milliseconds for the given short localized GMT
offset format string. When the given string cannot be parsed, this method
sets the current position as the error index to <code>ParsePosition pos</code>
and returns 0.
@param text The text contains a short localized GMT offset string at the position.
@param pos The ParsePosition object.
@return The offset from GMT(UTC) in milliseconds for the given short localized GMT
         offset format string.
@see #formatOffsetShortLocalizedGMT
@stable ICU 51
```

<a id="sym-1827109"></a>

## TimeZoneFormat::parse

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 600 · prototype

```
TimeZone * TimeZoneFormat::parse(UTimeZoneFormatStyle style,const UnicodeString & text,ParsePosition & pos,int32_t parseOptions,UTimeZoneFormatTimeType * timeType=NULL) const
```

Комментарий исходника

```
Returns a <code>TimeZone</code> by parsing the time zone string according to
the given parse position, the specified format style and parse options.

@param text The text contains a time zone string at the position.
@param style The format style
@param pos The position.
@param parseOptions The parse options repesented by bitwise flags of UTimeZoneFormatParseOption.
@param timeType The output argument for receiving the time type (standard/daylight/unknown),
or NULL if the information is not necessary.
@return A <code>TimeZone</code>, or null if the input could not be parsed.
@see UTimeZoneFormatStyle
@see UTimeZoneFormatParseOption
@see UTimeZoneFormatTimeType
@stable ICU 50
```

<a id="sym-1827110"></a>

## TimeZoneFormat::parse

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 618 · prototype

```
TimeZone * TimeZoneFormat::parse(UTimeZoneFormatStyle style,const UnicodeString & text,ParsePosition & pos,UTimeZoneFormatTimeType * timeType=NULL) const
```

Комментарий исходника

```
Returns a <code>TimeZone</code> by parsing the time zone string according to
the given parse position, the specified format style and the default parse options.

@param text The text contains a time zone string at the position.
@param style The format style
@param pos The position.
@param timeType The output argument for receiving the time type (standard/daylight/unknown),
or NULL if the information is not necessary.
@return A <code>TimeZone</code>, or null if the input could not be parsed.
@see UTimeZoneFormatStyle
@see UTimeZoneFormatParseOption
@see UTimeZoneFormatTimeType
@stable ICU 50
```

<a id="sym-1827111"></a>

## TimeZoneFormat::format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 636 · prototype

```
UnicodeString & TimeZoneFormat::format(const Formattable & obj,UnicodeString & appendTo,FieldPosition & pos,UErrorCode & status) const
```

Комментарий исходника

```
Format an object to produce a time zone display string using localized GMT offset format.
This method handles Formattable objects with a <code>TimeZone</code>. If a the Formattable
object type is not a <code>TimeZone</code>, then it returns a failing UErrorCode.
@param obj The object to format. Must be a <code>TimeZone</code>.
@param appendTo Output parameter to receive result. Result is appended to existing contents.
@param pos On input: an alignment field, if desired. On output: the offsets of the alignment field.
@param status Output param filled with success/failure status.
@return Reference to 'appendTo' parameter.
@stable ICU 50
```

<a id="sym-1827112"></a>

## TimeZoneFormat::parseObject

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 651 · prototype

```
void TimeZoneFormat::parseObject(const UnicodeString & source,Formattable & result,ParsePosition & parse_pos) const
```

Комментарий исходника

```
Parse a string to produce an object. This methods handles parsing of
time zone display strings into Formattable objects with <code>TimeZone</code>.
@param source The string to be parsed into an object.
@param result Formattable to be set to the parse result. If parse fails, return contents are undefined.
@param parse_pos The position to start parsing at. Upon return this param is set to the position after the
                 last character successfully parsed. If the source is not parsed successfully, this param
                 will remain unchanged.
@return A newly created Formattable* object, or NULL on failure.  The caller owns this and should
                delete it when done.
@stable ICU 50
```

<a id="sym-1827113"></a>

## TimeZoneFormat::getStaticClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 657 · prototype

```
UClassID U_EXPORT2 TimeZoneFormat::getStaticClassID(void)
```

Комментарий исходника

```
ICU "poor man's RTTI", returns a UClassID for this class.
@stable ICU 50
```

<a id="sym-1827114"></a>

## TimeZoneFormat::getDynamicClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 663 · prototype

```
UClassID TimeZoneFormat::getDynamicClassID() const
```

Комментарий исходника

```
ICU "poor man's RTTI", returns a UClassID for the actual class.
@stable ICU 50
```

<a id="sym-1827115"></a>

## TimeZoneFormat::TimeZoneFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 672 · prototype

```
TimeZoneFormat::TimeZoneFormat(const Locale & locale,UErrorCode & status)
```

Комментарий исходника

```
Constructs a TimeZoneFormat object for the specified locale.
@param locale the locale
@param status receives the status.
@stable ICU 50
```

<a id="sym-1827116"></a>

## TimeZoneFormat::formatSpecific

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 724 · prototype

```
UnicodeString & TimeZoneFormat::formatSpecific(const TimeZone & tz,UTimeZoneNameType stdType,UTimeZoneNameType dstType,UDate date,UnicodeString & name,UTimeZoneFormatTimeType * timeType) const
```

Комментарий исходника

```
Returns the time zone's specific format string.
@param tz the time zone
@param stdType the name type used for standard time
@param dstType the name type used for daylight time
@param date the date
@param name receives the time zone's specific format name string
@param timeType when null, actual time type is set
@return a reference to name.
```

<a id="sym-1827117"></a>

## TimeZoneFormat::formatGeneric

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 735 · prototype

```
UnicodeString & TimeZoneFormat::formatGeneric(const TimeZone & tz,int32_t genType,UDate date,UnicodeString & name) const
```

Комментарий исходника

```
Returns the time zone's generic format string.
@param tz the time zone
@param genType the generic name type
@param date the date
@param name receives the time zone's generic format name string
@return a reference to name.
```

<a id="sym-1827118"></a>

## TimeZoneFormat::getTimeZoneGenericNames

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 742 · prototype

```
const TimeZoneGenericNames * TimeZoneFormat::getTimeZoneGenericNames(UErrorCode & status) const
```

Комментарий исходника

```
Lazily create a TimeZoneGenericNames instance
@param status receives the status
@return the cached TimeZoneGenericNames.
```

<a id="sym-1827119"></a>

## TimeZoneFormat::getTZDBTimeZoneNames

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 749 · prototype

```
const TZDBTimeZoneNames * TimeZoneFormat::getTZDBTimeZoneNames(UErrorCode & status) const
```

Комментарий исходника

```
Lazily create a TZDBTimeZoneNames instance
@param status receives the status
@return the cached TZDBTimeZoneNames.
```

<a id="sym-1827120"></a>

## TimeZoneFormat::formatExemplarLocation

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 758 · prototype

```
UnicodeString & TimeZoneFormat::formatExemplarLocation(const TimeZone & tz,UnicodeString & name) const
```

Комментарий исходника

```
Private method returning the time zone's exemplar location string.
This method will never return empty.
@param tz the time zone
@param name receives the time zone's exemplar location name
@return a reference to name.
```

<a id="sym-1827121"></a>

## TimeZoneFormat::initGMTPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 776 · prototype

```
void TimeZoneFormat::initGMTPattern(const UnicodeString & gmtPattern,UErrorCode & status)
```

Комментарий исходника

```
Parses the localized GMT pattern string and initialize
localized gmt pattern fields.
@param gmtPattern the localized GMT pattern string such as "GMT {0}"
@param status U_ILLEGAL_ARGUMENT_ERROR is set when the specified pattern does not
              contain an argument "{0}".
```

<a id="sym-1827122"></a>

## TimeZoneFormat::parseOffsetPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 786 · prototype

```
UVector * TimeZoneFormat::parseOffsetPattern(const UnicodeString & pattern,OffsetFields required,UErrorCode & status)
```

Комментарий исходника

```
Parse the GMT offset pattern into runtime optimized format.
@param pattern the offset pattern string
@param required the required set of fields, such as FIELDS_HM
@param status U_ILLEGAL_ARGUMENT is set when the specified pattern does not contain
              pattern letters for the required fields.
@return A list of GMTOffsetField objects, or NULL on error.
```

<a id="sym-1827123"></a>

## TimeZoneFormat::expandOffsetPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 796 · prototype

```
UnicodeString & TimeZoneFormat::expandOffsetPattern(const UnicodeString & offsetHM,UnicodeString & result,UErrorCode & status)
```

Комментарий исходника

```
Appends seconds field to the offset pattern with hour/minute
Note: This code will be obsoleted once we add hour-minute-second pattern data in CLDR.
@param offsetHM the offset pattern including hours and minutes fields
@param result the output offset pattern including hour, minute and seconds fields
@param status receives the status
@return a reference to result
```

<a id="sym-1827124"></a>

## TimeZoneFormat::truncateOffsetPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 806 · prototype

```
UnicodeString & TimeZoneFormat::truncateOffsetPattern(const UnicodeString & offsetHM,UnicodeString & result,UErrorCode & status)
```

Комментарий исходника

```
Truncates minutes field to the offset pattern with hour/minute
Note: This code will be obsoleted once we add hour pattern data in CLDR.
@param offsetHM the offset pattern including hours and minutes fields
@param result the output offset pattern including only hours field
@param status receives the status
@return a reference to result
```

<a id="sym-1827125"></a>

## TimeZoneFormat::toCodePoints

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 818 · prototype

```
UBool TimeZoneFormat::toCodePoints(const UnicodeString & str,UChar32 * codeArray,int32_t capacity)
```

Комментарий исходника

```
Break input string into UChar32[]. Each array element represents
a code point. This method is used for parsing localized digit
characters and support characters in Unicode supplemental planes.
@param str the string
@param codeArray receives the result
@param capacity the capacity of codeArray
@return TRUE when the specified code array is fully filled with code points
        (no under/overflow).
```

<a id="sym-1827126"></a>

## TimeZoneFormat::formatOffsetISO8601

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 830 · prototype

```
UnicodeString & TimeZoneFormat::formatOffsetISO8601(int32_t offset,UBool isBasic,UBool useUtcIndicator,UBool isShort,UBool ignoreSeconds,UnicodeString & result,UErrorCode & status) const
```

Комментарий исходника

```
Private method supprting all of ISO8601 formats
@param offset the offset from GMT(UTC) in milliseconds.
@param useUtcIndicator true if ISO 8601 UTC indicator "Z" is used when the offset is 0.
@param isShort true if shortest form is used.
@param ignoreSeconds true if non-zero offset seconds is appended.
@param result Receives the result
@param status Receives the status
@return the ISO 8601 basic format.
```

<a id="sym-1827127"></a>

## TimeZoneFormat::formatOffsetLocalizedGMT

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 840 · prototype

```
UnicodeString & TimeZoneFormat::formatOffsetLocalizedGMT(int32_t offset,UBool isShort,UnicodeString & result,UErrorCode & status) const
```

Комментарий исходника

```
Private method used for localized GMT formatting.
@param offset the zone's UTC offset
@param isShort true if the short localized GMT format is desired.
@param result receives the localized GMT format string
@param status receives the status
```

<a id="sym-1827128"></a>

## TimeZoneFormat::parseOffsetISO8601

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 856 · prototype

```
int32_t TimeZoneFormat::parseOffsetISO8601(const UnicodeString & text,ParsePosition & pos,UBool extendedOnly,UBool * hasDigitOffset=NULL) const
```

Комментарий исходника

```
Returns offset from GMT(UTC) in milliseconds for the given ISO 8601 style
(extended format) time zone string. When the given string is not an ISO 8601 time
zone string, this method sets the current position as the error index
to <code>ParsePosition pos</code> and returns 0.
@param text the text contains ISO 8601 style time zone string (e.g. "-08:00", "Z")
     at the position.
@param pos the position, non-negative error index will be set on failure.
@param extendedOnly TRUE if parsing the text as ISO 8601 extended offset format (e.g. "-08:00"),
     or FALSE to evaluate the text as basic format.
@param hasDigitOffset receiving if the parsed zone string contains offset digits.
@return the offset from GMT(UTC) in milliseconds for the given ISO 8601 style
     time zone string.
```

<a id="sym-1827129"></a>

## TimeZoneFormat::appendOffsetDigits

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 866 · prototype

```
void TimeZoneFormat::appendOffsetDigits(UnicodeString & buf,int32_t n,uint8_t minDigits) const
```

Комментарий исходника

```
Appends localized digits to the buffer.
This code assumes that the input number is 0 - 59
@param buf the target buffer
@param n the integer number
@param minDigits the minimum digits width
```

<a id="sym-1827130"></a>

## TimeZoneFormat::parseOffsetLocalizedGMT

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 880 · prototype

```
int32_t TimeZoneFormat::parseOffsetLocalizedGMT(const UnicodeString & text,ParsePosition & pos,UBool isShort,UBool * hasDigitOffset) const
```

Комментарий исходника

```
Returns offset from GMT(UTC) in milliseconds for the given localized GMT
offset format string. When the given string cannot be parsed, this method
sets the current position as the error index to <code>ParsePosition pos</code>
and returns 0.
@param text the text contains a localized GMT offset string at the position.
@param pos the position, non-negative error index will be set on failure.
@param isShort true if this parser to try the short format first
@param hasDigitOffset receiving if the parsed zone string contains offset digits.
@return the offset from GMT(UTC) in milliseconds for the given localized GMT
     offset format string.
```

<a id="sym-1827131"></a>

## TimeZoneFormat::parseOffsetLocalizedGMTPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 892 · prototype

```
int32_t TimeZoneFormat::parseOffsetLocalizedGMTPattern(const UnicodeString & text,int32_t start,UBool isShort,int32_t & parsedLen) const
```

Комментарий исходника

```
Parse localized GMT format generated by the patter used by this formatter, except
GMT Zero format.
@param text the input text
@param start the start index
@param isShort true if the short localized format is parsed.
@param parsedLen receives the parsed length
@return the parsed offset in milliseconds
```

<a id="sym-1827132"></a>

## TimeZoneFormat::parseOffsetFields

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 903 · prototype

```
int32_t TimeZoneFormat::parseOffsetFields(const UnicodeString & text,int32_t start,UBool isShort,int32_t & parsedLen) const
```

Комментарий исходника

```
Parses localized GMT offset fields into offset.
@param text the input text
@param start the start index
@param isShort true if this is a short format - currently not used
@param parsedLen the parsed length, or 0 on failure.
@return the parsed offset in milliseconds.
```

<a id="sym-1827133"></a>

## TimeZoneFormat::parseOffsetFieldsWithPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 916 · prototype

```
int32_t TimeZoneFormat::parseOffsetFieldsWithPattern(const UnicodeString & text,int32_t start,UVector * patternItems,UBool forceSingleHourDigit,int32_t & hour,int32_t & min,int32_t & sec) const
```

Комментарий исходника

```
Parse localized GMT offset fields with the given pattern.
@param text the input text
@param start the start index
@param pattenItems the pattern (already itemized)
@param forceSingleHourDigit true if hours field is parsed as a single digit
@param hour receives the hour offset field
@param min receives the minute offset field
@param sec receives the second offset field
@return the parsed length
```

<a id="sym-1827134"></a>

## TimeZoneFormat::parseAbuttingOffsetFields

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 926 · prototype

```
int32_t TimeZoneFormat::parseAbuttingOffsetFields(const UnicodeString & text,int32_t start,int32_t & parsedLen) const
```

Комментарий исходника

```
Parses abutting localized GMT offset fields (such as 0800) into offset.
@param text the input text
@param start the start index
@param parsedLen the parsed length, or 0 on failure
@return the parsed offset in milliseconds.
```

<a id="sym-1827135"></a>

## TimeZoneFormat::parseOffsetDefaultLocalizedGMT

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 935 · prototype

```
int32_t TimeZoneFormat::parseOffsetDefaultLocalizedGMT(const UnicodeString & text,int start,int32_t & parsedLen) const
```

Комментарий исходника

```
Parses the input text using the default format patterns (e.g. "UTC{0}").
@param text the input text
@param start the start index
@param parsedLen the parsed length, or 0 on failure
@return the parsed offset in milliseconds.
```

<a id="sym-1827136"></a>

## TimeZoneFormat::parseDefaultOffsetFields

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 945 · prototype

```
int32_t TimeZoneFormat::parseDefaultOffsetFields(const UnicodeString & text,int32_t start,char16_t separator,int32_t & parsedLen) const
```

Комментарий исходника

```
Parses the input GMT offset fields with the default offset pattern.
@param text the input text
@param start the start index
@param separator the separator character, e.g. ':'
@param parsedLen the parsed length, or 0 on failure.
@return the parsed offset in milliseconds.
```

<a id="sym-1827137"></a>

## TimeZoneFormat::parseOffsetFieldWithLocalizedDigits

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 962 · prototype

```
int32_t TimeZoneFormat::parseOffsetFieldWithLocalizedDigits(const UnicodeString & text,int32_t start,uint8_t minDigits,uint8_t maxDigits,uint16_t minVal,uint16_t maxVal,int32_t & parsedLen) const
```

Комментарий исходника

```
Reads an offset field value. This method will stop parsing when
1) number of digits reaches <code>maxDigits</code>
2) just before already parsed number exceeds <code>maxVal</code>

@param text the text
@param start the start offset
@param minDigits the minimum number of required digits
@param maxDigits the maximum number of digits
@param minVal the minimum value
@param maxVal the maximum value
@param parsedLen the actual parsed length.
@return the integer value parsed
```

<a id="sym-1827138"></a>

## TimeZoneFormat::parseSingleLocalizedDigit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 974 · prototype

```
int32_t TimeZoneFormat::parseSingleLocalizedDigit(const UnicodeString & text,int32_t start,int32_t & len) const
```

Комментарий исходника

```
Reads a single decimal digit, either localized digits used by this object
or any Unicode numeric character.
@param text the text
@param start the start index
@param len the actual length read from the text
the start index is not a decimal number.
@return the integer value of the parsed digit, or -1 on failure.
```

<a id="sym-1827139"></a>

## TimeZoneFormat::formatOffsetWithAsciiDigits

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 985 · prototype

```
UnicodeString & TimeZoneFormat::formatOffsetWithAsciiDigits(int32_t offset,char16_t sep,OffsetFields minFields,OffsetFields maxFields,UnicodeString & result)
```

Комментарий исходника

```
Formats offset using ASCII digits. The input offset range must be
within +/-24 hours (exclusive).
@param offset The offset
@param sep The field separator character or 0 if not required
@param minFields The minimum fields
@param maxFields The maximum fields
@return The offset string
```

<a id="sym-1827140"></a>

## TimeZoneFormat::parseAbuttingAsciiOffsetFields

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 1000 · prototype

```
int32_t TimeZoneFormat::parseAbuttingAsciiOffsetFields(const UnicodeString & text,ParsePosition & pos,OffsetFields minFields,OffsetFields maxFields,UBool fixedHourWidth)
```

Комментарий исходника

```
Parses offset represented by contiguous ASCII digits.
<p>
Note: This method expects the input position is already at the start of
ASCII digits and does not parse sign (+/-).
@param text The text contains a sequence of ASCII digits
@param pos The parse position
@param minFields The minimum Fields to be parsed
@param maxFields The maximum Fields to be parsed
@param fixedHourWidth true if hours field must be width of 2
@return Parsed offset, 0 or positive number.
```

<a id="sym-1827141"></a>

## TimeZoneFormat::parseAsciiOffsetFields

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 1015 · prototype

```
int32_t TimeZoneFormat::parseAsciiOffsetFields(const UnicodeString & text,ParsePosition & pos,char16_t sep,OffsetFields minFields,OffsetFields maxFields)
```

Комментарий исходника

```
Parses offset represented by ASCII digits and separators.
<p>
Note: This method expects the input position is already at the start of
ASCII digits and does not parse sign (+/-).
@param text The text
@param pos The parse position
@param sep The separator character
@param minFields The minimum Fields to be parsed
@param maxFields The maximum Fields to be parsed
@return Parsed offset, 0 or positive number.
```

<a id="sym-1827142"></a>

## TimeZoneFormat::unquote

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 1024 · prototype

```
UnicodeString & TimeZoneFormat::unquote(const UnicodeString & pattern,UnicodeString & result)
```

Комментарий исходника

```
Unquotes the message format style pattern.
@param pattern the pattern
@param result receive the unquoted pattern.
@return A reference to result.
```

<a id="sym-1827143"></a>

## TimeZoneFormat::initGMTOffsetPatterns

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 1031 · prototype

```
void TimeZoneFormat::initGMTOffsetPatterns(UErrorCode & status)
```

Комментарий исходника

```
Initialize localized GMT format offset hour/min/sec patterns.
This method parses patterns into optimized run-time format.
@param status receives the status.
```

<a id="sym-1827144"></a>

## TimeZoneFormat::checkAbuttingHoursAndMinutes

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 1039 · prototype

```
void TimeZoneFormat::checkAbuttingHoursAndMinutes()
```

Комментарий исходника

```
Check if there are any GMT format offset patterns without
any separators between hours field and minutes field and update
fAbuttingOffsetHoursAndMinutes field. This method must be called
after all patterns are parsed into pattern items.
```

<a id="sym-1827145"></a>

## TimeZoneFormat::createTimeZoneForOffset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 1046 · prototype

```
TimeZone * TimeZoneFormat::createTimeZoneForOffset(int32_t offset) const
```

Комментарий исходника

```
Creates an instance of TimeZone for the given offset
@param offset the offset
@return A TimeZone with the given offset
```

<a id="sym-1827146"></a>

## TimeZoneFormat::getTimeType

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 1053 · prototype

```
UTimeZoneFormatTimeType TimeZoneFormat::getTimeType(UTimeZoneNameType nameType)
```

Комментарий исходника

```
Returns the time type for the given name type
@param nameType the name type
@return the time type (unknown/standard/daylight)
```

<a id="sym-1827147"></a>

## TimeZoneFormat::getTimeZoneID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 1063 · prototype

```
UnicodeString & TimeZoneFormat::getTimeZoneID(const TimeZoneNames::MatchInfoCollection * matches,int32_t idx,UnicodeString & tzID) const
```

Комментарий исходника

```
Returns the time zone ID of a match at the specified index within
the MatchInfoCollection.
@param matches the collection of matches
@param idx the index withing matches
@param tzID receives the resolved time zone ID
@return a reference to tzID.
```

<a id="sym-1827148"></a>

## TimeZoneFormat::parseZoneID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 1073 · prototype

```
UnicodeString & TimeZoneFormat::parseZoneID(const UnicodeString & text,ParsePosition & pos,UnicodeString & tzID) const
```

Комментарий исходника

```
Parse a zone ID.
@param text the text contains a time zone ID string at the position.
@param pos the position
@param tzID receives the zone ID
@return a reference to tzID
```

<a id="sym-1827149"></a>

## TimeZoneFormat::parseShortZoneID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 1082 · prototype

```
UnicodeString & TimeZoneFormat::parseShortZoneID(const UnicodeString & text,ParsePosition & pos,UnicodeString & tzID) const
```

Комментарий исходника

```
Parse a short zone ID.
@param text the text contains a short time zone ID string at the position.
@param pos the position
@param tzID receives the short zone ID
@return a reference to tzID
```

<a id="sym-1827150"></a>

## TimeZoneFormat::parseExemplarLocation

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzfmt.h, строка 1091 · prototype

```
UnicodeString & TimeZoneFormat::parseExemplarLocation(const UnicodeString & text,ParsePosition & pos,UnicodeString & tzID) const
```

Комментарий исходника

```
Parse an exemplar location string.
@param text the text contains an exemplar location string at the position.
@param pos the position.
@param tzID receives the time zone ID
@return a reference to tzID
```

<a id="sym-1827151"></a>

## TimeZoneNames::~TimeZoneNames

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tznames.h, строка 135 · prototype

```
TimeZoneNames::~TimeZoneNames()
```

Комментарий исходника

```
Destructor.
@stable ICU 50
```

<a id="sym-1827152"></a>

## TimeZoneNames::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tznames.h, строка 143 · prototype

```
UBool TimeZoneNames::operator ==(const TimeZoneNames & other) const
```

Явное объявление · строки 143–143

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-1827153"></a>

## TimeZoneNames::operator !=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tznames.h, строка 152 · function

```
UBool TimeZoneNames::operator !=(const TimeZoneNames & other) const
```

AST · строки 152–152

```
152 Возвращает !operator==(other)
```

<a id="sym-1827154"></a>

## TimeZoneNames::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tznames.h, строка 160 · prototype

```
TimeZoneNames * TimeZoneNames::clone() const
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1827155"></a>

## TimeZoneNames::createInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tznames.h, строка 170 · prototype

```
TimeZoneNames * U_EXPORT2 TimeZoneNames::createInstance(const Locale & locale,UErrorCode & status)
```

Комментарий исходника

```
Returns an instance of <code>TimeZoneNames</code> for the specified locale.

@param locale The locale.
@param status Receives the status.
@return An instance of <code>TimeZoneNames</code>
@stable ICU 50
```

<a id="sym-1827156"></a>

## TimeZoneNames::createTZDBInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tznames.h, строка 182 · prototype

```
TimeZoneNames * U_EXPORT2 TimeZoneNames::createTZDBInstance(const Locale & locale,UErrorCode & status)
```

Комментарий исходника

```
Returns an instance of <code>TimeZoneNames</code> containing only short specific
zone names (SHORT_STANDARD and SHORT_DAYLIGHT),
compatible with the IANA tz database's zone abbreviations (not localized).
<br>
Note: The input locale is used for resolving ambiguous names (e.g. "IST" is parsed
as Israel Standard Time for Israel, while it is parsed as India Standard Time for
all other regions). The zone names returned by this instance are not localized.
@stable ICU 54
```

<a id="sym-1827157"></a>

## TimeZoneNames::getAvailableMetaZoneIDs

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tznames.h, строка 190 · prototype

```
StringEnumeration * TimeZoneNames::getAvailableMetaZoneIDs(UErrorCode & status) const
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1827158"></a>

## TimeZoneNames::getAvailableMetaZoneIDs

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tznames.h, строка 199 · prototype

```
StringEnumeration * TimeZoneNames::getAvailableMetaZoneIDs(const UnicodeString & tzID,UErrorCode & status) const
```

Явное объявление · строки 199–199

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1827159"></a>

## TimeZoneNames::getMetaZoneID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tznames.h, строка 211 · prototype

```
UnicodeString & TimeZoneNames::getMetaZoneID(const UnicodeString & tzID,UDate date,UnicodeString & mzID) const
```

Явное объявление · строки 211–211

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1827160"></a>

## TimeZoneNames::getReferenceZoneID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tznames.h, строка 229 · prototype

```
UnicodeString & TimeZoneNames::getReferenceZoneID(const UnicodeString & mzID,const char * region,UnicodeString & tzID) const
```

Явное объявление · строки 229–229

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1827161"></a>

## TimeZoneNames::getMetaZoneDisplayName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tznames.h, строка 241 · prototype

```
UnicodeString & TimeZoneNames::getMetaZoneDisplayName(const UnicodeString & mzID,UTimeZoneNameType type,UnicodeString & name) const
```

Явное объявление · строки 241–241

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1827162"></a>

## TimeZoneNames::getTimeZoneDisplayName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tznames.h, строка 253 · prototype

```
UnicodeString & TimeZoneNames::getTimeZoneDisplayName(const UnicodeString & tzID,UTimeZoneNameType type,UnicodeString & name) const
```

Явное объявление · строки 253–253

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1827163"></a>

## TimeZoneNames::getExemplarLocationName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tznames.h, строка 274 · prototype

```
UnicodeString & TimeZoneNames::getExemplarLocationName(const UnicodeString & tzID,UnicodeString & name) const
```

Комментарий исходника

```
Returns the exemplar location name for the given time zone. When this object does not have a localized location
name, the default implementation may still returns a programmatically generated name with the logic described
below.
<ol>
<li>Check if the ID contains "/". If not, return null.
<li>Check if the ID does not start with "Etc/" or "SystemV/". If it does, return null.
<li>Extract a substring after the last occurrence of "/".
<li>Replace "_" with " ".
</ol>
For example, "New York" is returned for the time zone ID "America/New_York" when this object does not have the
localized location name.

@param tzID The canonical time zone ID
@param name Receives the exemplar location name for the given time zone, or "bogus" state is set when a localized
         location name is not available and the fallback logic described above cannot extract location from the ID.
@return A reference to the result.
@stable ICU 50
```

<a id="sym-1827164"></a>

## TimeZoneNames::getDisplayName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tznames.h, строка 291 · prototype

```
UnicodeString & TimeZoneNames::getDisplayName(const UnicodeString & tzID,UTimeZoneNameType type,UDate date,UnicodeString & name) const
```

Комментарий исходника

```
Returns the display name of the time zone at the given date.
<p>
<b>Note:</b> This method calls the subclass's {@link #getTimeZoneDisplayName} first. When the
result is bogus, this method calls {@link #getMetaZoneID} to get the meta zone ID mapped from the
time zone, then calls {@link #getMetaZoneDisplayName}.

@param tzID The canonical time zone ID.
@param type The display name type. See {@link #UTimeZoneNameType}.
@param date The date.
@param name Receives the display name for the time zone at the given date. When this object does not have a localized display
         name for the time zone with the specified type and date, "bogus" state is set.
@return A reference to the result.
@stable ICU 50
```

<a id="sym-1827165"></a>

## TimeZoneNames::loadAllDisplayNames

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tznames.h, строка 296 · prototype

```
void TimeZoneNames::loadAllDisplayNames(UErrorCode & status)
```

Комментарий исходника

```
@internal ICU internal only, for specific users only until proposed publicly.
```

<a id="sym-1827166"></a>

## TimeZoneNames::getDisplayNames

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tznames.h, строка 301 · prototype

```
void TimeZoneNames::getDisplayNames(const UnicodeString & tzID,const UTimeZoneNameType types[],int32_t numTypes,UDate date,UnicodeString dest[],UErrorCode & status) const
```

Комментарий исходника

```
@internal ICU internal only, for specific users only until proposed publicly.
```

<a id="sym-1827167"></a>

## TimeZoneNames::MatchInfoCollection::MatchInfoCollection

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tznames.h, строка 314 · prototype

```
TimeZoneNames::MatchInfoCollection::MatchInfoCollection()
```

Комментарий исходника

```
Constructor.
@internal
```

<a id="sym-1827168"></a>

## TimeZoneNames::MatchInfoCollection::~MatchInfoCollection

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tznames.h, строка 319 · prototype

```
TimeZoneNames::MatchInfoCollection::~MatchInfoCollection()
```

Комментарий исходника

```
Destructor.
@internal
```

<a id="sym-1827169"></a>

## TimeZoneNames::MatchInfoCollection::addZone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tznames.h, строка 330 · prototype

```
void TimeZoneNames::MatchInfoCollection::addZone(UTimeZoneNameType nameType,int32_t matchLength,const UnicodeString & tzID,UErrorCode & status)
```

Комментарий исходника

```
Adds a zone match.
@param nameType The name type.
@param matchLength The match length.
@param tzID The time zone ID.
@param status Receives the status
@internal
```

<a id="sym-1827170"></a>

## TimeZoneNames::MatchInfoCollection::addMetaZone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tznames.h, строка 341 · prototype

```
void TimeZoneNames::MatchInfoCollection::addMetaZone(UTimeZoneNameType nameType,int32_t matchLength,const UnicodeString & mzID,UErrorCode & status)
```

Комментарий исходника

```
Adds a meata zone match.
@param nameType The name type.
@param matchLength The match length.
@param mzID The metazone ID.
@param status Receives the status
@internal
```

<a id="sym-1827171"></a>

## TimeZoneNames::MatchInfoCollection::size

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tznames.h, строка 349 · prototype

```
int32_t TimeZoneNames::MatchInfoCollection::size() const
```

Комментарий исходника

```
Returns the number of entries available in this object.
@return The number of entries.
@internal
```

<a id="sym-1827172"></a>

## TimeZoneNames::MatchInfoCollection::getNameTypeAt

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tznames.h, строка 359 · prototype

```
UTimeZoneNameType TimeZoneNames::MatchInfoCollection::getNameTypeAt(int32_t idx) const
```

Комментарий исходника

```
Returns the time zone name type of a match at the specified index.
@param idx The index
@return The time zone name type. If the specified idx is out of range,
     it returns UTZNM_UNKNOWN.
@see UTimeZoneNameType
@internal
```

<a id="sym-1827173"></a>

## TimeZoneNames::MatchInfoCollection::getMatchLengthAt

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tznames.h, строка 368 · prototype

```
int32_t TimeZoneNames::MatchInfoCollection::getMatchLengthAt(int32_t idx) const
```

Комментарий исходника

```
Returns the match length of a match at the specified index.
@param idx The index
@return The match length. If the specified idx is out of range,
     it returns 0.
@internal
```

<a id="sym-1827174"></a>

## TimeZoneNames::MatchInfoCollection::getTimeZoneIDAt

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tznames.h, строка 377 · prototype

```
UBool TimeZoneNames::MatchInfoCollection::getTimeZoneIDAt(int32_t idx,UnicodeString & tzID) const
```

Комментарий исходника

```
Gets the zone ID of a match at the specified index.
@param idx The index
@param tzID Receives the zone ID.
@return TRUE if the zone ID was set to tzID.
@internal
```

<a id="sym-1827175"></a>

## TimeZoneNames::MatchInfoCollection::getMetaZoneIDAt

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tznames.h, строка 386 · prototype

```
UBool TimeZoneNames::MatchInfoCollection::getMetaZoneIDAt(int32_t idx,UnicodeString & mzID) const
```

Комментарий исходника

```
Gets the metazone ID of a match at the specified index.
@param idx The index
@param mzID Receives the metazone ID
@return TRUE if the meta zone ID was set to mzID.
@internal
```

<a id="sym-1827176"></a>

## TimeZoneNames::MatchInfoCollection::matches

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tznames.h, строка 392 · prototype

```
UVector * TimeZoneNames::MatchInfoCollection::matches(UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827177"></a>

## TimeZoneNames::find

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tznames.h, строка 408 · prototype

```
MatchInfoCollection * TimeZoneNames::find(const UnicodeString & text,int32_t start,uint32_t types,UErrorCode & status) const
```

Явное объявление · строки 408–408

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1827178"></a>

## TimeZoneRule::~TimeZoneRule

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 40 · prototype

```
TimeZoneRule::~TimeZoneRule()
```

Комментарий исходника

```
Destructor.
@stable ICU 3.8
```

<a id="sym-1827179"></a>

## TimeZoneRule::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 48 · prototype

```
TimeZoneRule * TimeZoneRule::clone(void) const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1827180"></a>

## TimeZoneRule::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 57 · prototype

```
UBool TimeZoneRule::operator ==(const TimeZoneRule & that) const
```

Комментарий исходника

```
Return true if the given <code>TimeZoneRule</code> objects are semantically equal. Objects
of different subclasses are considered unequal.
@param that  The object to be compared with.
@return  true if the given <code>TimeZoneRule</code> objects are semantically equal.
@stable ICU 3.8
```

<a id="sym-1827181"></a>

## TimeZoneRule::operator !=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 66 · prototype

```
UBool TimeZoneRule::operator !=(const TimeZoneRule & that) const
```

Комментарий исходника

```
Return true if the given <code>TimeZoneRule</code> objects are semantically unequal. Objects
of different subclasses are considered unequal.
@param that  The object to be compared with.
@return  true if the given <code>TimeZoneRule</code> objects are semantically unequal.
@stable ICU 3.8
```

<a id="sym-1827182"></a>

## TimeZoneRule::getName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 74 · prototype

```
UnicodeString & TimeZoneRule::getName(UnicodeString & name) const
```

Комментарий исходника

```
Fills in "name" with the name of this time zone.
@param name  Receives the name of this time zone.
@return  A reference to "name"
@stable ICU 3.8
```

<a id="sym-1827183"></a>

## TimeZoneRule::getRawOffset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 81 · prototype

```
int32_t TimeZoneRule::getRawOffset(void) const
```

Комментарий исходника

```
Gets the standard time offset.
@return  The standard time offset from UTC in milliseconds.
@stable ICU 3.8
```

<a id="sym-1827184"></a>

## TimeZoneRule::getDSTSavings

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 89 · prototype

```
int32_t TimeZoneRule::getDSTSavings(void) const
```

Комментарий исходника

```
Gets the amount of daylight saving delta time from the standard time.
@return  The amount of daylight saving offset used by this rule
         in milliseconds.
@stable ICU 3.8
```

<a id="sym-1827185"></a>

## TimeZoneRule::isEquivalentTo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 99 · prototype

```
UBool TimeZoneRule::isEquivalentTo(const TimeZoneRule & other) const
```

Комментарий исходника

```
Returns if this rule represents the same rule and offsets as another.
When two <code>TimeZoneRule</code> objects differ only its names, this method
returns true.
@param other The <code>TimeZoneRule</code> object to be compared with.
@return  true if the other <code>TimeZoneRule</code> is the same as this one.
@stable ICU 3.8
```

<a id="sym-1827186"></a>

## TimeZoneRule::getFirstStart

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 112 · prototype

```
UBool TimeZoneRule::getFirstStart(int32_t prevRawOffset,int32_t prevDSTSavings,UDate & result) const
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1827187"></a>

## TimeZoneRule::getFinalStart

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 125 · prototype

```
UBool TimeZoneRule::getFinalStart(int32_t prevRawOffset,int32_t prevDSTSavings,UDate & result) const
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1827188"></a>

## TimeZoneRule::getNextStart

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 141 · prototype

```
UBool TimeZoneRule::getNextStart(UDate base,int32_t prevRawOffset,int32_t prevDSTSavings,UBool inclusive,UDate & result) const
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1827189"></a>

## TimeZoneRule::getPreviousStart

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 158 · prototype

```
UBool TimeZoneRule::getPreviousStart(UDate base,int32_t prevRawOffset,int32_t prevDSTSavings,UBool inclusive,UDate & result) const
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1827190"></a>

## TimeZoneRule::TimeZoneRule

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 172 · prototype

```
TimeZoneRule::TimeZoneRule(const UnicodeString & name,int32_t rawOffset,int32_t dstSavings)
```

Комментарий исходника

```
Constructs a <code>TimeZoneRule</code> with the name, the GMT offset of its
standard time and the amount of daylight saving offset adjustment.
@param name          The time zone name.
@param rawOffset     The UTC offset of its standard time in milliseconds.
@param dstSavings    The amount of daylight saving offset adjustment in milliseconds.
                     If this ia a rule for standard time, the value of this argument is 0.
@stable ICU 3.8
```

<a id="sym-1827191"></a>

## TimeZoneRule::TimeZoneRule

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 179 · prototype

```
TimeZoneRule::TimeZoneRule(const TimeZoneRule & source)
```

Комментарий исходника

```
Copy constructor.
@param source    The TimeZoneRule object to be copied.
@stable ICU 3.8
```

<a id="sym-1827192"></a>

## TimeZoneRule::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 186 · prototype

```
TimeZoneRule & TimeZoneRule::operator =(const TimeZoneRule & right)
```

Комментарий исходника

```
Assignment operator.
@param right The object to be copied.
@stable ICU 3.8
```

<a id="sym-1827193"></a>

## InitialTimeZoneRule::InitialTimeZoneRule

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 211 · prototype

```
InitialTimeZoneRule::InitialTimeZoneRule(const UnicodeString & name,int32_t rawOffset,int32_t dstSavings)
```

Комментарий исходника

```
Constructs an <code>InitialTimeZoneRule</code> with the name, the GMT offset of its
standard time and the amount of daylight saving offset adjustment.
@param name          The time zone name.
@param rawOffset     The UTC offset of its standard time in milliseconds.
@param dstSavings    The amount of daylight saving offset adjustment in milliseconds.
                     If this ia a rule for standard time, the value of this argument is 0.
@stable ICU 3.8
```

<a id="sym-1827194"></a>

## InitialTimeZoneRule::InitialTimeZoneRule

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 218 · prototype

```
InitialTimeZoneRule::InitialTimeZoneRule(const InitialTimeZoneRule & source)
```

Комментарий исходника

```
Copy constructor.
@param source    The InitialTimeZoneRule object to be copied.
@stable ICU 3.8
```

<a id="sym-1827195"></a>

## InitialTimeZoneRule::~InitialTimeZoneRule

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 224 · prototype

```
InitialTimeZoneRule::~InitialTimeZoneRule()
```

Комментарий исходника

```
Destructor.
@stable ICU 3.8
```

<a id="sym-1827196"></a>

## InitialTimeZoneRule::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 232 · prototype

```
InitialTimeZoneRule * InitialTimeZoneRule::clone(void) const
```

Комментарий исходника

```
Clone this InitialTimeZoneRule object polymorphically. The caller owns the result and
should delete it when done.
@return    A copy of the object.
@stable ICU 3.8
```

<a id="sym-1827197"></a>

## InitialTimeZoneRule::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 239 · prototype

```
InitialTimeZoneRule & InitialTimeZoneRule::operator =(const InitialTimeZoneRule & right)
```

Комментарий исходника

```
Assignment operator.
@param right The object to be copied.
@stable ICU 3.8
```

<a id="sym-1827198"></a>

## InitialTimeZoneRule::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 248 · prototype

```
UBool InitialTimeZoneRule::operator ==(const TimeZoneRule & that) const
```

Комментарий исходника

```
Return true if the given <code>TimeZoneRule</code> objects are semantically equal. Objects
of different subclasses are considered unequal.
@param that  The object to be compared with.
@return  true if the given <code>TimeZoneRule</code> objects are semantically equal.
@stable ICU 3.8
```

<a id="sym-1827199"></a>

## InitialTimeZoneRule::operator !=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 257 · prototype

```
UBool InitialTimeZoneRule::operator !=(const TimeZoneRule & that) const
```

Комментарий исходника

```
Return true if the given <code>TimeZoneRule</code> objects are semantically unequal. Objects
of different subclasses are considered unequal.
@param that  The object to be compared with.
@return  true if the given <code>TimeZoneRule</code> objects are semantically unequal.
@stable ICU 3.8
```

<a id="sym-1827200"></a>

## InitialTimeZoneRule::getStartInYear

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 271 · prototype

```
UBool InitialTimeZoneRule::getStartInYear(int32_t year,int32_t prevRawOffset,int32_t prevDSTSavings,UDate & result) const
```

Комментарий исходника

```
Gets the time when this rule takes effect in the given year.
@param year              The Gregorian year, with 0 == 1 BCE, -1 == 2 BCE, etc.
@param prevRawOffset     The standard time offset from UTC before this rule
                         takes effect in milliseconds.
@param prevDSTSavings    The amount of daylight saving offset from the
                         standard time.
@param result            Receives the start time in the year.
@return  true if this rule takes effect in the year and the result is set to
         "result".
@stable ICU 3.8
```

<a id="sym-1827201"></a>

## InitialTimeZoneRule::isEquivalentTo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 281 · prototype

```
UBool InitialTimeZoneRule::isEquivalentTo(const TimeZoneRule & that) const
```

Комментарий исходника

```
Returns if this rule represents the same rule and offsets as another.
When two <code>TimeZoneRule</code> objects differ only its names, this method
returns true.
@param that  The <code>TimeZoneRule</code> object to be compared with.
@return  true if the other <code>TimeZoneRule</code> is equivalent to this one.
@stable ICU 3.8
```

<a id="sym-1827202"></a>

## InitialTimeZoneRule::getFirstStart

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 294 · prototype

```
UBool InitialTimeZoneRule::getFirstStart(int32_t prevRawOffset,int32_t prevDSTSavings,UDate & result) const
```

Комментарий исходника

```
Gets the very first time when this rule takes effect.
@param prevRawOffset     The standard time offset from UTC before this rule
                         takes effect in milliseconds.
@param prevDSTSavings    The amount of daylight saving offset from the
                         standard time.
@param result            Receives the very first time when this rule takes effect.
@return  true if the start time is available.  When false is returned, output parameter
         "result" is unchanged.
@stable ICU 3.8
```

<a id="sym-1827203"></a>

## InitialTimeZoneRule::getFinalStart

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 307 · prototype

```
UBool InitialTimeZoneRule::getFinalStart(int32_t prevRawOffset,int32_t prevDSTSavings,UDate & result) const
```

Комментарий исходника

```
Gets the final time when this rule takes effect.
@param prevRawOffset     The standard time offset from UTC before this rule
                         takes effect in milliseconds.
@param prevDSTSavings    The amount of daylight saving offset from the
                         standard time.
@param result            Receives the final time when this rule takes effect.
@return  true if the start time is available.  When false is returned, output parameter
         "result" is unchanged.
@stable ICU 3.8
```

<a id="sym-1827204"></a>

## InitialTimeZoneRule::getNextStart

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 323 · prototype

```
UBool InitialTimeZoneRule::getNextStart(UDate base,int32_t prevRawOffset,int32_t prevDSTSavings,UBool inclusive,UDate & result) const
```

Комментарий исходника

```
Gets the first time when this rule takes effect after the specified time.
@param base              The first start time after this base time will be returned.
@param prevRawOffset     The standard time offset from UTC before this rule
                         takes effect in milliseconds.
@param prevDSTSavings    The amount of daylight saving offset from the
                         standard time.
@param inclusive         Whether the base time is inclusive or not.
@param result            Receives The first time when this rule takes effect after
                         the specified base time.
@return  true if the start time is available.  When false is returned, output parameter
         "result" is unchanged.
@stable ICU 3.8
```

<a id="sym-1827205"></a>

## InitialTimeZoneRule::getPreviousStart

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 340 · prototype

```
UBool InitialTimeZoneRule::getPreviousStart(UDate base,int32_t prevRawOffset,int32_t prevDSTSavings,UBool inclusive,UDate & result) const
```

Комментарий исходника

```
Gets the most recent time when this rule takes effect before the specified time.
@param base              The most recent time before this base time will be returned.
@param prevRawOffset     The standard time offset from UTC before this rule
                         takes effect in milliseconds.
@param prevDSTSavings    The amount of daylight saving offset from the
                         standard time.
@param inclusive         Whether the base time is inclusive or not.
@param result            Receives The most recent time when this rule takes effect before
                         the specified base time.
@return  true if the start time is available.  When false is returned, output parameter
         "result" is unchanged.
@stable ICU 3.8
```

<a id="sym-1827206"></a>

## InitialTimeZoneRule::getStaticClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 355 · prototype

```
UClassID U_EXPORT2 InitialTimeZoneRule::getStaticClassID(void)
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

<a id="sym-1827207"></a>

## InitialTimeZoneRule::getDynamicClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 368 · prototype

```
UClassID InitialTimeZoneRule::getDynamicClassID(void) const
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

<a id="sym-1827208"></a>

## AnnualTimeZoneRule::AnnualTimeZoneRule

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 402 · prototype

```
AnnualTimeZoneRule::AnnualTimeZoneRule(const UnicodeString & name,int32_t rawOffset,int32_t dstSavings,const DateTimeRule & dateTimeRule,int32_t startYear,int32_t endYear)
```

Комментарий исходника

```
Constructs a <code>AnnualTimeZoneRule</code> with the name, the GMT offset of its
standard time, the amount of daylight saving offset adjustment, the annual start
time rule and the start/until years.  The input DateTimeRule is copied by this
constructor, so the caller remains responsible for deleting the object.
@param name          The time zone name.
@param rawOffset     The GMT offset of its standard time in milliseconds.
@param dstSavings    The amount of daylight saving offset adjustment in
                     milliseconds.  If this ia a rule for standard time,
                     the value of this argument is 0.
@param dateTimeRule  The start date/time rule repeated annually.
@param startYear     The first year when this rule takes effect.
@param endYear       The last year when this rule takes effect.  If this
                     rule is effective forever in future, specify MAX_YEAR.
@stable ICU 3.8
```

<a id="sym-1827209"></a>

## AnnualTimeZoneRule::AnnualTimeZoneRule

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 421 · prototype

```
AnnualTimeZoneRule::AnnualTimeZoneRule(const UnicodeString & name,int32_t rawOffset,int32_t dstSavings,DateTimeRule * dateTimeRule,int32_t startYear,int32_t endYear)
```

Комментарий исходника

```
Constructs a <code>AnnualTimeZoneRule</code> with the name, the GMT offset of its
standard time, the amount of daylight saving offset adjustment, the annual start
time rule and the start/until years.  The input DateTimeRule object is adopted
by this object, therefore, the caller must not delete the object.
@param name          The time zone name.
@param rawOffset     The GMT offset of its standard time in milliseconds.
@param dstSavings    The amount of daylight saving offset adjustment in
                     milliseconds.  If this ia a rule for standard time,
                     the value of this argument is 0.
@param dateTimeRule  The start date/time rule repeated annually.
@param startYear     The first year when this rule takes effect.
@param endYear       The last year when this rule takes effect.  If this
                     rule is effective forever in future, specify MAX_YEAR.
@stable ICU 3.8
```

<a id="sym-1827210"></a>

## AnnualTimeZoneRule::AnnualTimeZoneRule

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 429 · prototype

```
AnnualTimeZoneRule::AnnualTimeZoneRule(const AnnualTimeZoneRule & source)
```

Комментарий исходника

```
Copy constructor.
@param source    The AnnualTimeZoneRule object to be copied.
@stable ICU 3.8
```

<a id="sym-1827211"></a>

## AnnualTimeZoneRule::~AnnualTimeZoneRule

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 435 · prototype

```
AnnualTimeZoneRule::~AnnualTimeZoneRule()
```

Комментарий исходника

```
Destructor.
@stable ICU 3.8
```

<a id="sym-1827212"></a>

## AnnualTimeZoneRule::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 443 · prototype

```
AnnualTimeZoneRule * AnnualTimeZoneRule::clone(void) const
```

Комментарий исходника

```
Clone this AnnualTimeZoneRule object polymorphically. The caller owns the result and
should delete it when done.
@return    A copy of the object.
@stable ICU 3.8
```

<a id="sym-1827213"></a>

## AnnualTimeZoneRule::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 450 · prototype

```
AnnualTimeZoneRule & AnnualTimeZoneRule::operator =(const AnnualTimeZoneRule & right)
```

Комментарий исходника

```
Assignment operator.
@param right The object to be copied.
@stable ICU 3.8
```

<a id="sym-1827214"></a>

## AnnualTimeZoneRule::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 459 · prototype

```
UBool AnnualTimeZoneRule::operator ==(const TimeZoneRule & that) const
```

Комментарий исходника

```
Return true if the given <code>TimeZoneRule</code> objects are semantically equal. Objects
of different subclasses are considered unequal.
@param that  The object to be compared with.
@return  true if the given <code>TimeZoneRule</code> objects are semantically equal.
@stable ICU 3.8
```

<a id="sym-1827215"></a>

## AnnualTimeZoneRule::operator !=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 468 · prototype

```
UBool AnnualTimeZoneRule::operator !=(const TimeZoneRule & that) const
```

Комментарий исходника

```
Return true if the given <code>TimeZoneRule</code> objects are semantically unequal. Objects
of different subclasses are considered unequal.
@param that  The object to be compared with.
@return  true if the given <code>TimeZoneRule</code> objects are semantically unequal.
@stable ICU 3.8
```

<a id="sym-1827216"></a>

## AnnualTimeZoneRule::getRule

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 476 · prototype

```
const DateTimeRule * AnnualTimeZoneRule::getRule(void) const
```

Комментарий исходника

```
Gets the start date/time rule used by this rule.
@return  The <code>AnnualDateTimeRule</code> which represents the start date/time
         rule used by this time zone rule.
@stable ICU 3.8
```

<a id="sym-1827217"></a>

## AnnualTimeZoneRule::getStartYear

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 484 · prototype

```
int32_t AnnualTimeZoneRule::getStartYear(void) const
```

Комментарий исходника

```
Gets the first year when this rule takes effect.
@return  The start year of this rule.  The year is in Gregorian calendar
         with 0 == 1 BCE, -1 == 2 BCE, etc.
@stable ICU 3.8
```

<a id="sym-1827218"></a>

## AnnualTimeZoneRule::getEndYear

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 492 · prototype

```
int32_t AnnualTimeZoneRule::getEndYear(void) const
```

Комментарий исходника

```
Gets the end year when this rule takes effect.
@return  The end year of this rule (inclusive). The year is in Gregorian calendar
         with 0 == 1 BCE, -1 == 2 BCE, etc.
@stable ICU 3.8
```

<a id="sym-1827219"></a>

## AnnualTimeZoneRule::getStartInYear

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 506 · prototype

```
UBool AnnualTimeZoneRule::getStartInYear(int32_t year,int32_t prevRawOffset,int32_t prevDSTSavings,UDate & result) const
```

Комментарий исходника

```
Gets the time when this rule takes effect in the given year.
@param year              The Gregorian year, with 0 == 1 BCE, -1 == 2 BCE, etc.
@param prevRawOffset     The standard time offset from UTC before this rule
                         takes effect in milliseconds.
@param prevDSTSavings    The amount of daylight saving offset from the
                         standard time.
@param result            Receives the start time in the year.
@return  true if this rule takes effect in the year and the result is set to
         "result".
@stable ICU 3.8
```

<a id="sym-1827220"></a>

## AnnualTimeZoneRule::isEquivalentTo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 516 · prototype

```
UBool AnnualTimeZoneRule::isEquivalentTo(const TimeZoneRule & that) const
```

Комментарий исходника

```
Returns if this rule represents the same rule and offsets as another.
When two <code>TimeZoneRule</code> objects differ only its names, this method
returns true.
@param that  The <code>TimeZoneRule</code> object to be compared with.
@return  true if the other <code>TimeZoneRule</code> is equivalent to this one.
@stable ICU 3.8
```

<a id="sym-1827221"></a>

## AnnualTimeZoneRule::getFirstStart

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 529 · prototype

```
UBool AnnualTimeZoneRule::getFirstStart(int32_t prevRawOffset,int32_t prevDSTSavings,UDate & result) const
```

Комментарий исходника

```
Gets the very first time when this rule takes effect.
@param prevRawOffset     The standard time offset from UTC before this rule
                         takes effect in milliseconds.
@param prevDSTSavings    The amount of daylight saving offset from the
                         standard time.
@param result            Receives the very first time when this rule takes effect.
@return  true if the start time is available.  When false is returned, output parameter
         "result" is unchanged.
@stable ICU 3.8
```

<a id="sym-1827222"></a>

## AnnualTimeZoneRule::getFinalStart

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 542 · prototype

```
UBool AnnualTimeZoneRule::getFinalStart(int32_t prevRawOffset,int32_t prevDSTSavings,UDate & result) const
```

Комментарий исходника

```
Gets the final time when this rule takes effect.
@param prevRawOffset     The standard time offset from UTC before this rule
                         takes effect in milliseconds.
@param prevDSTSavings    The amount of daylight saving offset from the
                         standard time.
@param result            Receives the final time when this rule takes effect.
@return  true if the start time is available.  When false is returned, output parameter
         "result" is unchanged.
@stable ICU 3.8
```

<a id="sym-1827223"></a>

## AnnualTimeZoneRule::getNextStart

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 558 · prototype

```
UBool AnnualTimeZoneRule::getNextStart(UDate base,int32_t prevRawOffset,int32_t prevDSTSavings,UBool inclusive,UDate & result) const
```

Комментарий исходника

```
Gets the first time when this rule takes effect after the specified time.
@param base              The first start time after this base time will be returned.
@param prevRawOffset     The standard time offset from UTC before this rule
                         takes effect in milliseconds.
@param prevDSTSavings    The amount of daylight saving offset from the
                         standard time.
@param inclusive         Whether the base time is inclusive or not.
@param result            Receives The first time when this rule takes effect after
                         the specified base time.
@return  true if the start time is available.  When false is returned, output parameter
         "result" is unchanged.
@stable ICU 3.8
```

<a id="sym-1827224"></a>

## AnnualTimeZoneRule::getPreviousStart

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 575 · prototype

```
UBool AnnualTimeZoneRule::getPreviousStart(UDate base,int32_t prevRawOffset,int32_t prevDSTSavings,UBool inclusive,UDate & result) const
```

Комментарий исходника

```
Gets the most recent time when this rule takes effect before the specified time.
@param base              The most recent time before this base time will be returned.
@param prevRawOffset     The standard time offset from UTC before this rule
                         takes effect in milliseconds.
@param prevDSTSavings    The amount of daylight saving offset from the
                         standard time.
@param inclusive         Whether the base time is inclusive or not.
@param result            Receives The most recent time when this rule takes effect before
                         the specified base time.
@return  true if the start time is available.  When false is returned, output parameter
         "result" is unchanged.
@stable ICU 3.8
```

<a id="sym-1827225"></a>

## AnnualTimeZoneRule::getStaticClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 596 · prototype

```
UClassID U_EXPORT2 AnnualTimeZoneRule::getStaticClassID(void)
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

<a id="sym-1827226"></a>

## AnnualTimeZoneRule::getDynamicClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 609 · prototype

```
UClassID AnnualTimeZoneRule::getDynamicClassID(void) const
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

<a id="sym-1827227"></a>

## TimeArrayTimeZoneRule::TimeArrayTimeZoneRule

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 637 · prototype

```
TimeArrayTimeZoneRule::TimeArrayTimeZoneRule(const UnicodeString & name,int32_t rawOffset,int32_t dstSavings,const UDate * startTimes,int32_t numStartTimes,DateTimeRule::TimeRuleType timeRuleType)
```

Комментарий исходника

```
Constructs a <code>TimeArrayTimeZoneRule</code> with the name, the GMT offset of its
standard time, the amount of daylight saving offset adjustment and
the array of times when this rule takes effect.
@param name          The time zone name.
@param rawOffset     The UTC offset of its standard time in milliseconds.
@param dstSavings    The amount of daylight saving offset adjustment in
                     milliseconds.  If this ia a rule for standard time,
                     the value of this argument is 0.
@param startTimes    The array start times in milliseconds since the base time
                     (January 1, 1970, 00:00:00).
@param numStartTimes The number of elements in the parameter "startTimes"
@param timeRuleType  The time type of the start times, which is one of
                     <code>DataTimeRule::WALL_TIME</code>, <code>STANDARD_TIME</code>
                     and <code>UTC_TIME</code>.
@stable ICU 3.8
```

<a id="sym-1827228"></a>

## TimeArrayTimeZoneRule::TimeArrayTimeZoneRule

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 645 · prototype

```
TimeArrayTimeZoneRule::TimeArrayTimeZoneRule(const TimeArrayTimeZoneRule & source)
```

Комментарий исходника

```
Copy constructor.
@param source    The TimeArrayTimeZoneRule object to be copied.
@stable ICU 3.8
```

<a id="sym-1827229"></a>

## TimeArrayTimeZoneRule::~TimeArrayTimeZoneRule

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 651 · prototype

```
TimeArrayTimeZoneRule::~TimeArrayTimeZoneRule()
```

Комментарий исходника

```
Destructor.
@stable ICU 3.8
```

<a id="sym-1827230"></a>

## TimeArrayTimeZoneRule::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 659 · prototype

```
TimeArrayTimeZoneRule * TimeArrayTimeZoneRule::clone(void) const
```

Комментарий исходника

```
Clone this TimeArrayTimeZoneRule object polymorphically. The caller owns the result and
should delete it when done.
@return    A copy of the object.
@stable ICU 3.8
```

<a id="sym-1827231"></a>

## TimeArrayTimeZoneRule::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 666 · prototype

```
TimeArrayTimeZoneRule & TimeArrayTimeZoneRule::operator =(const TimeArrayTimeZoneRule & right)
```

Комментарий исходника

```
Assignment operator.
@param right The object to be copied.
@stable ICU 3.8
```

<a id="sym-1827232"></a>

## TimeArrayTimeZoneRule::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 675 · prototype

```
UBool TimeArrayTimeZoneRule::operator ==(const TimeZoneRule & that) const
```

Комментарий исходника

```
Return true if the given <code>TimeZoneRule</code> objects are semantically equal. Objects
of different subclasses are considered unequal.
@param that  The object to be compared with.
@return  true if the given <code>TimeZoneRule</code> objects are semantically equal.
@stable ICU 3.8
```

<a id="sym-1827233"></a>

## TimeArrayTimeZoneRule::operator !=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 684 · prototype

```
UBool TimeArrayTimeZoneRule::operator !=(const TimeZoneRule & that) const
```

Комментарий исходника

```
Return true if the given <code>TimeZoneRule</code> objects are semantically unequal. Objects
of different subclasses are considered unequal.
@param that  The object to be compared with.
@return  true if the given <code>TimeZoneRule</code> objects are semantically unequal.
@stable ICU 3.8
```

<a id="sym-1827234"></a>

## TimeArrayTimeZoneRule::getTimeType

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 694 · prototype

```
DateTimeRule::TimeRuleType TimeArrayTimeZoneRule::getTimeType(void) const
```

Комментарий исходника

```
Gets the time type of the start times used by this rule.  The return value
is either <code>DateTimeRule::WALL_TIME</code> or <code>STANDARD_TIME</code>
or <code>UTC_TIME</code>.

@return The time type used of the start times used by this rule.
@stable ICU 3.8
```

<a id="sym-1827235"></a>

## TimeArrayTimeZoneRule::getStartTimeAt

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 705 · prototype

```
UBool TimeArrayTimeZoneRule::getStartTimeAt(int32_t index,UDate & result) const
```

Комментарий исходника

```
Gets a start time at the index stored in this rule.
@param index     The index of start times
@param result    Receives the start time at the index
@return  true if the index is within the valid range and
         and the result is set.  When false, the output
         parameger "result" is unchanged.
@stable ICU 3.8
```

<a id="sym-1827236"></a>

## TimeArrayTimeZoneRule::countStartTimes

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 712 · prototype

```
int32_t TimeArrayTimeZoneRule::countStartTimes(void) const
```

Комментарий исходника

```
Returns the number of start times stored in this rule
@return The number of start times.
@stable ICU 3.8
```

<a id="sym-1827237"></a>

## TimeArrayTimeZoneRule::isEquivalentTo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 722 · prototype

```
UBool TimeArrayTimeZoneRule::isEquivalentTo(const TimeZoneRule & that) const
```

Комментарий исходника

```
Returns if this rule represents the same rule and offsets as another.
When two <code>TimeZoneRule</code> objects differ only its names, this method
returns true.
@param that  The <code>TimeZoneRule</code> object to be compared with.
@return  true if the other <code>TimeZoneRule</code> is equivalent to this one.
@stable ICU 3.8
```

<a id="sym-1827238"></a>

## TimeArrayTimeZoneRule::getFirstStart

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 735 · prototype

```
UBool TimeArrayTimeZoneRule::getFirstStart(int32_t prevRawOffset,int32_t prevDSTSavings,UDate & result) const
```

Комментарий исходника

```
Gets the very first time when this rule takes effect.
@param prevRawOffset     The standard time offset from UTC before this rule
                         takes effect in milliseconds.
@param prevDSTSavings    The amount of daylight saving offset from the
                         standard time.
@param result            Receives the very first time when this rule takes effect.
@return  true if the start time is available.  When false is returned, output parameter
         "result" is unchanged.
@stable ICU 3.8
```

<a id="sym-1827239"></a>

## TimeArrayTimeZoneRule::getFinalStart

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 748 · prototype

```
UBool TimeArrayTimeZoneRule::getFinalStart(int32_t prevRawOffset,int32_t prevDSTSavings,UDate & result) const
```

Комментарий исходника

```
Gets the final time when this rule takes effect.
@param prevRawOffset     The standard time offset from UTC before this rule
                         takes effect in milliseconds.
@param prevDSTSavings    The amount of daylight saving offset from the
                         standard time.
@param result            Receives the final time when this rule takes effect.
@return  true if the start time is available.  When false is returned, output parameter
         "result" is unchanged.
@stable ICU 3.8
```

<a id="sym-1827240"></a>

## TimeArrayTimeZoneRule::getNextStart

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 764 · prototype

```
UBool TimeArrayTimeZoneRule::getNextStart(UDate base,int32_t prevRawOffset,int32_t prevDSTSavings,UBool inclusive,UDate & result) const
```

Комментарий исходника

```
Gets the first time when this rule takes effect after the specified time.
@param base              The first start time after this base time will be returned.
@param prevRawOffset     The standard time offset from UTC before this rule
                         takes effect in milliseconds.
@param prevDSTSavings    The amount of daylight saving offset from the
                         standard time.
@param inclusive         Whether the base time is inclusive or not.
@param result            Receives The first time when this rule takes effect after
                         the specified base time.
@return  true if the start time is available.  When false is returned, output parameter
         "result" is unchanged.
@stable ICU 3.8
```

<a id="sym-1827241"></a>

## TimeArrayTimeZoneRule::getPreviousStart

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 781 · prototype

```
UBool TimeArrayTimeZoneRule::getPreviousStart(UDate base,int32_t prevRawOffset,int32_t prevDSTSavings,UBool inclusive,UDate & result) const
```

Комментарий исходника

```
Gets the most recent time when this rule takes effect before the specified time.
@param base              The most recent time before this base time will be returned.
@param prevRawOffset     The standard time offset from UTC before this rule
                         takes effect in milliseconds.
@param prevDSTSavings    The amount of daylight saving offset from the
                         standard time.
@param inclusive         Whether the base time is inclusive or not.
@param result            Receives The most recent time when this rule takes effect before
                         the specified base time.
@return  true if the start time is available.  When false is returned, output parameter
         "result" is unchanged.
@stable ICU 3.8
```

<a id="sym-1827242"></a>

## TimeArrayTimeZoneRule::initStartTimes

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 787 · prototype

```
UBool TimeArrayTimeZoneRule::initStartTimes(const UDate source[],int32_t size,UErrorCode & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827243"></a>

## TimeArrayTimeZoneRule::getUTC

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 788 · prototype

```
UDate TimeArrayTimeZoneRule::getUTC(UDate time,int32_t raw,int32_t dst) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1827244"></a>

## TimeArrayTimeZoneRule::getStaticClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 807 · prototype

```
UClassID U_EXPORT2 TimeArrayTimeZoneRule::getStaticClassID(void)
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

<a id="sym-1827245"></a>

## TimeArrayTimeZoneRule::getDynamicClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tzrule.h, строка 820 · prototype

```
UClassID TimeArrayTimeZoneRule::getDynamicClassID(void) const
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

<a id="sym-1827246"></a>

## TimeZoneTransition::TimeZoneTransition

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tztrans.h, строка 44 · prototype

```
TimeZoneTransition::TimeZoneTransition(UDate time,const TimeZoneRule & from,const TimeZoneRule & to)
```

Комментарий исходника

```
Constructs a <code>TimeZoneTransition</code> with the time and the rules before/after
the transition.

@param time  The time of transition in milliseconds since the base time.
@param from  The time zone rule used before the transition.
@param to    The time zone rule used after the transition.
@stable ICU 3.8
```

<a id="sym-1827247"></a>

## TimeZoneTransition::TimeZoneTransition

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tztrans.h, строка 50 · prototype

```
TimeZoneTransition::TimeZoneTransition()
```

Комментарий исходника

```
Constructs an empty <code>TimeZoneTransition</code>
@stable ICU 3.8
```

<a id="sym-1827248"></a>

## TimeZoneTransition::TimeZoneTransition

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tztrans.h, строка 57 · prototype

```
TimeZoneTransition::TimeZoneTransition(const TimeZoneTransition & source)
```

Комментарий исходника

```
Copy constructor.
@param source    The TimeZoneTransition object to be copied.
@stable ICU 3.8
```

<a id="sym-1827249"></a>

## TimeZoneTransition::~TimeZoneTransition

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tztrans.h, строка 63 · prototype

```
TimeZoneTransition::~TimeZoneTransition()
```

Комментарий исходника

```
Destructor.
@stable ICU 3.8
```

<a id="sym-1827250"></a>

## TimeZoneTransition::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tztrans.h, строка 71 · prototype

```
TimeZoneTransition * TimeZoneTransition::clone(void) const
```

Комментарий исходника

```
Clone this TimeZoneTransition object polymorphically. The caller owns the result and
should delete it when done.
@return  A copy of the object.
@stable ICU 3.8
```

<a id="sym-1827251"></a>

## TimeZoneTransition::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tztrans.h, строка 78 · prototype

```
TimeZoneTransition & TimeZoneTransition::operator =(const TimeZoneTransition & right)
```

Комментарий исходника

```
Assignment operator.
@param right The object to be copied.
@stable ICU 3.8
```

<a id="sym-1827252"></a>

## TimeZoneTransition::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tztrans.h, строка 87 · prototype

```
UBool TimeZoneTransition::operator ==(const TimeZoneTransition & that) const
```

Комментарий исходника

```
Return true if the given TimeZoneTransition objects are semantically equal. Objects
of different subclasses are considered unequal.
@param that  The object to be compared with.
@return  true if the given TimeZoneTransition objects are semantically equal.
@stable ICU 3.8
```

<a id="sym-1827253"></a>

## TimeZoneTransition::operator !=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tztrans.h, строка 96 · prototype

```
UBool TimeZoneTransition::operator !=(const TimeZoneTransition & that) const
```

Комментарий исходника

```
Return true if the given TimeZoneTransition objects are semantically unequal. Objects
of different subclasses are considered unequal.
@param that  The object to be compared with.
@return  true if the given TimeZoneTransition objects are semantically unequal.
@stable ICU 3.8
```

<a id="sym-1827254"></a>

## TimeZoneTransition::getTime

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tztrans.h, строка 103 · prototype

```
UDate TimeZoneTransition::getTime(void) const
```

Комментарий исходника

```
Returns the time of transition in milliseconds.
@return The time of the transition in milliseconds since the 1970 Jan 1 epoch time.
@stable ICU 3.8
```

<a id="sym-1827255"></a>

## TimeZoneTransition::setTime

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tztrans.h, строка 110 · prototype

```
void TimeZoneTransition::setTime(UDate time)
```

Комментарий исходника

```
Sets the time of transition in milliseconds.
@param time The time of the transition in milliseconds since the 1970 Jan 1 epoch time.
@stable ICU 3.8
```

<a id="sym-1827256"></a>

## TimeZoneTransition::getFrom

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tztrans.h, строка 117 · prototype

```
const TimeZoneRule * TimeZoneTransition::getFrom(void) const
```

Комментарий исходника

```
Returns the rule used before the transition.
@return The time zone rule used after the transition.
@stable ICU 3.8
```

<a id="sym-1827257"></a>

## TimeZoneTransition::setFrom

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tztrans.h, строка 125 · prototype

```
void TimeZoneTransition::setFrom(const TimeZoneRule & from)
```

Комментарий исходника

```
Sets the rule used before the transition.  The caller remains
responsible for deleting the <code>TimeZoneRule</code> object.
@param from The time zone rule used before the transition.
@stable ICU 3.8
```

<a id="sym-1827258"></a>

## TimeZoneTransition::adoptFrom

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tztrans.h, строка 133 · prototype

```
void TimeZoneTransition::adoptFrom(TimeZoneRule * from)
```

Комментарий исходника

```
Adopts the rule used before the transition.  The caller must
not delete the <code>TimeZoneRule</code> object passed in.
@param from The time zone rule used before the transition.
@stable ICU 3.8
```

<a id="sym-1827259"></a>

## TimeZoneTransition::setTo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tztrans.h, строка 141 · prototype

```
void TimeZoneTransition::setTo(const TimeZoneRule & to)
```

Комментарий исходника

```
Sets the rule used after the transition.  The caller remains
responsible for deleting the <code>TimeZoneRule</code> object.
@param to The time zone rule used after the transition.
@stable ICU 3.8
```

<a id="sym-1827260"></a>

## TimeZoneTransition::adoptTo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tztrans.h, строка 149 · prototype

```
void TimeZoneTransition::adoptTo(TimeZoneRule * to)
```

Комментарий исходника

```
Adopts the rule used after the transition.  The caller must
not delete the <code>TimeZoneRule</code> object passed in.
@param to The time zone rule used after the transition.
@stable ICU 3.8
```

<a id="sym-1827261"></a>

## TimeZoneTransition::getTo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tztrans.h, строка 156 · prototype

```
const TimeZoneRule * TimeZoneTransition::getTo(void) const
```

Комментарий исходника

```
Returns the rule used after the transition.
@return The time zone rule used after the transition.
@stable ICU 3.8
```

<a id="sym-1827262"></a>

## TimeZoneTransition::getStaticClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tztrans.h, строка 175 · prototype

```
UClassID U_EXPORT2 TimeZoneTransition::getStaticClassID(void)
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

<a id="sym-1827263"></a>

## TimeZoneTransition::getDynamicClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/tztrans.h, строка 188 · prototype

```
UClassID TimeZoneTransition::getDynamicClassID(void) const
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

<a id="sym-1827264"></a>

## ubidi_open

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubidi.h, строка 500 · prototype

```
U_STABLE UBiDi * U_EXPORT2 ubidi_open(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827265"></a>

## ubidi_openSized

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubidi.h, строка 537 · prototype

```
U_STABLE UBiDi * U_EXPORT2 ubidi_openSized(int32_t maxLength,int32_t maxRunCount,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827266"></a>

## ubidi_close

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubidi.h, строка 560 · prototype

```
U_STABLE void U_EXPORT2 ubidi_close(UBiDi * pBiDi)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827267"></a>

## U_DEFINE_LOCAL_OPEN_POINTER

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubidi.h, строка 575 · prototype

```
U_NAMESPACE_BEGIN U_DEFINE_LOCAL_OPEN_POINTER(LocalUBiDiPointer,UBiDi,ubidi_close)
```

[Одноимённые определения макроса](macros.md#macro-2015)

Комментарий исходника

```
\class LocalUBiDiPointer
"Smart pointer" class, closes a UBiDi via ubidi_close().
For most methods see the LocalPointerBase base class.

@see LocalPointerBase
@see LocalPointer
@stable ICU 4.4
```

<a id="sym-1827268"></a>

## ubidi_setInverse

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubidi.h, строка 630 · prototype

```
U_NAMESPACE_END U_STABLE void U_EXPORT2 ubidi_setInverse(UBiDi * pBiDi,UBool isInverse)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827269"></a>

## ubidi_isInverse

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubidi.h, строка 649 · prototype

```
U_STABLE UBool U_EXPORT2 ubidi_isInverse(UBiDi * pBiDi)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827270"></a>

## ubidi_orderParagraphsLTR

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubidi.h, строка 672 · prototype

```
U_STABLE void U_EXPORT2 ubidi_orderParagraphsLTR(UBiDi * pBiDi,UBool orderParagraphsLTR)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827271"></a>

## ubidi_isOrderParagraphsLTR

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubidi.h, строка 686 · prototype

```
U_STABLE UBool U_EXPORT2 ubidi_isOrderParagraphsLTR(UBiDi * pBiDi)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827272"></a>

## ubidi_setReorderingMode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubidi.h, строка 890 · prototype

```
U_STABLE void U_EXPORT2 ubidi_setReorderingMode(UBiDi * pBiDi,UBiDiReorderingMode reorderingMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827273"></a>

## ubidi_getReorderingMode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubidi.h, строка 901 · prototype

```
U_STABLE UBiDiReorderingMode U_EXPORT2 ubidi_getReorderingMode(UBiDi * pBiDi)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827274"></a>

## ubidi_setReorderingOptions

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubidi.h, строка 1046 · prototype

```
U_STABLE void U_EXPORT2 ubidi_setReorderingOptions(UBiDi * pBiDi,uint32_t reorderingOptions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827275"></a>

## ubidi_getReorderingOptions

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubidi.h, строка 1057 · prototype

```
U_STABLE uint32_t U_EXPORT2 ubidi_getReorderingOptions(UBiDi * pBiDi)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827276"></a>

## ubidi_setContext

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubidi.h, строка 1144 · prototype

```
U_STABLE void U_EXPORT2 ubidi_setContext(UBiDi * pBiDi,const UChar * prologue,int32_t proLength,const UChar * epilogue,int32_t epiLength,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827277"></a>

## ubidi_setPara

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubidi.h, строка 1232 · prototype

```
U_STABLE void U_EXPORT2 ubidi_setPara(UBiDi * pBiDi,const UChar * text,int32_t length,UBiDiLevel paraLevel,UBiDiLevel * embeddingLevels,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827278"></a>

## ubidi_setLine

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubidi.h, строка 1283 · prototype

```
U_STABLE void U_EXPORT2 ubidi_setLine(const UBiDi * pParaBiDi,int32_t start,int32_t limit,UBiDi * pLineBiDi,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827279"></a>

## ubidi_getDirection

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubidi.h, строка 1304 · prototype

```
U_STABLE UBiDiDirection U_EXPORT2 ubidi_getDirection(const UBiDi * pBiDi)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827280"></a>

## ubidi_getBaseDirection

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubidi.h, строка 1334 · prototype

```
U_STABLE UBiDiDirection U_EXPORT2 ubidi_getBaseDirection(const UChar * text,int32_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827281"></a>

## ubidi_getText

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubidi.h, строка 1348 · prototype

```
U_STABLE const UChar * U_EXPORT2 ubidi_getText(const UBiDi * pBiDi)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827282"></a>

## ubidi_getLength

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubidi.h, строка 1359 · prototype

```
U_STABLE int32_t U_EXPORT2 ubidi_getLength(const UBiDi * pBiDi)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827283"></a>

## ubidi_getParaLevel

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubidi.h, строка 1377 · prototype

```
U_STABLE UBiDiLevel U_EXPORT2 ubidi_getParaLevel(const UBiDi * pBiDi)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827284"></a>

## ubidi_countParagraphs

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubidi.h, строка 1388 · prototype

```
U_STABLE int32_t U_EXPORT2 ubidi_countParagraphs(UBiDi * pBiDi)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827285"></a>

## ubidi_getParagraph

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubidi.h, строка 1425 · prototype

```
U_STABLE int32_t U_EXPORT2 ubidi_getParagraph(const UBiDi * pBiDi,int32_t charIndex,int32_t * pParaStart,int32_t * pParaLimit,UBiDiLevel * pParaLevel,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827286"></a>

## ubidi_getParagraphByIndex

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubidi.h, строка 1457 · prototype

```
U_STABLE void U_EXPORT2 ubidi_getParagraphByIndex(const UBiDi * pBiDi,int32_t paraIndex,int32_t * pParaStart,int32_t * pParaLimit,UBiDiLevel * pParaLevel,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827287"></a>

## ubidi_getLevelAt

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubidi.h, строка 1477 · prototype

```
U_STABLE UBiDiLevel U_EXPORT2 ubidi_getLevelAt(const UBiDi * pBiDi,int32_t charIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827288"></a>

## ubidi_getLevels

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubidi.h, строка 1498 · prototype

```
U_STABLE const UBiDiLevel * U_EXPORT2 ubidi_getLevels(UBiDi * pBiDi,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827289"></a>

## ubidi_getLogicalRun

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubidi.h, строка 1525 · prototype

```
U_STABLE void U_EXPORT2 ubidi_getLogicalRun(const UBiDi * pBiDi,int32_t logicalPosition,int32_t * pLogicalLimit,UBiDiLevel * pLevel)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827290"></a>

## ubidi_countRuns

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubidi.h, строка 1544 · prototype

```
U_STABLE int32_t U_EXPORT2 ubidi_countRuns(UBiDi * pBiDi,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827291"></a>

## ubidi_getVisualRun

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubidi.h, строка 1603 · prototype

```
U_STABLE UBiDiDirection U_EXPORT2 ubidi_getVisualRun(UBiDi * pBiDi,int32_t runIndex,int32_t * pLogicalStart,int32_t * pLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827292"></a>

## ubidi_getVisualIndex

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubidi.h, строка 1644 · prototype

```
U_STABLE int32_t U_EXPORT2 ubidi_getVisualIndex(UBiDi * pBiDi,int32_t logicalIndex,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827293"></a>

## ubidi_getLogicalIndex

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubidi.h, строка 1679 · prototype

```
U_STABLE int32_t U_EXPORT2 ubidi_getLogicalIndex(UBiDi * pBiDi,int32_t visualIndex,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827294"></a>

## ubidi_getLogicalMap

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubidi.h, строка 1722 · prototype

```
U_STABLE void U_EXPORT2 ubidi_getLogicalMap(UBiDi * pBiDi,int32_t * indexMap,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827295"></a>

## ubidi_getVisualMap

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubidi.h, строка 1758 · prototype

```
U_STABLE void U_EXPORT2 ubidi_getVisualMap(UBiDi * pBiDi,int32_t * indexMap,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827296"></a>

## ubidi_reorderLogical

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubidi.h, строка 1781 · prototype

```
U_STABLE void U_EXPORT2 ubidi_reorderLogical(const UBiDiLevel * levels,int32_t length,int32_t * indexMap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827297"></a>

## ubidi_reorderVisual

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubidi.h, строка 1804 · prototype

```
U_STABLE void U_EXPORT2 ubidi_reorderVisual(const UBiDiLevel * levels,int32_t length,int32_t * indexMap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827298"></a>

## ubidi_invertMap

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubidi.h, строка 1839 · prototype

```
U_STABLE void U_EXPORT2 ubidi_invertMap(const int32_t * srcMap,int32_t * destMap,int32_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827299"></a>

## ubidi_getProcessedLength

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubidi.h, строка 1944 · prototype

```
U_STABLE int32_t U_EXPORT2 ubidi_getProcessedLength(const UBiDi * pBiDi)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827300"></a>

## ubidi_getResultLength

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubidi.h, строка 1974 · prototype

```
U_STABLE int32_t U_EXPORT2 ubidi_getResultLength(const UBiDi * pBiDi)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827301"></a>

## ubidi_getCustomizedClass

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubidi.h, строка 2032 · prototype

```
U_CDECL_END U_STABLE UCharDirection U_EXPORT2 ubidi_getCustomizedClass(UBiDi * pBiDi,UChar32 c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827302"></a>

## ubidi_setClassCallback

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubidi.h, строка 2062 · prototype

```
U_STABLE void U_EXPORT2 ubidi_setClassCallback(UBiDi * pBiDi,UBiDiClassCallback * newFn,const void * newContext,UBiDiClassCallback ** oldFn,const void ** oldContext,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827303"></a>

## ubidi_getClassCallback

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubidi.h, строка 2079 · prototype

```
U_STABLE void U_EXPORT2 ubidi_getClassCallback(UBiDi * pBiDi,UBiDiClassCallback ** fn,const void ** context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827304"></a>

## ubidi_writeReordered

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubidi.h, строка 2147 · prototype

```
U_STABLE int32_t U_EXPORT2 ubidi_writeReordered(UBiDi * pBiDi,UChar * dest,int32_t destSize,uint16_t options,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827305"></a>

## ubidi_writeReverse

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubidi.h, строка 2199 · prototype

```
U_STABLE int32_t U_EXPORT2 ubidi_writeReverse(const UChar * src,int32_t srcLength,UChar * dest,int32_t destSize,uint16_t options,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827306"></a>

## ubiditransform_transform

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubiditransform.h, строка 249 · prototype

```
U_STABLE uint32_t U_EXPORT2 ubiditransform_transform(UBiDiTransform * pBiDiTransform,const UChar * src,int32_t srcLength,UChar * dest,int32_t destSize,UBiDiLevel inParaLevel,UBiDiOrder inOrder,UBiDiLevel outParaLevel,UBiDiOrder outOrder,UBiDiMirroring doMirroring,uint32_t shapingOptions,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827307"></a>

## ubiditransform_open

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubiditransform.h, строка 295 · prototype

```
U_STABLE UBiDiTransform * U_EXPORT2 ubiditransform_open(UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827308"></a>

## ubiditransform_close

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubiditransform.h, строка 302 · prototype

```
U_STABLE void U_EXPORT2 ubiditransform_close(UBiDiTransform * pBidiTransform)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827309"></a>

## U_DEFINE_LOCAL_OPEN_POINTER

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubiditransform.h, строка 317 · prototype

```
U_NAMESPACE_BEGIN U_DEFINE_LOCAL_OPEN_POINTER(LocalUBiDiTransformPointer,UBiDiTransform,ubiditransform_close)
```

[Одноимённые определения макроса](macros.md#macro-2015)

Комментарий исходника

```
\class LocalUBiDiTransformPointer
"Smart pointer" class, closes a UBiDiTransform via ubiditransform_close().
For most methods see the LocalPointerBase base class.

@see LocalPointerBase
@see LocalPointer
@stable ICU 58
```

<a id="sym-1827310"></a>

## ubrk_open

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubrk.h, строка 242 · prototype

```
U_STABLE UBreakIterator * U_EXPORT2 ubrk_open(UBreakIteratorType type,const char * locale,const UChar * text,int32_t textLength,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827311"></a>

## ubrk_openRules

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubrk.h, строка 264 · prototype

```
U_STABLE UBreakIterator * U_EXPORT2 ubrk_openRules(const UChar * rules,int32_t rulesLength,const UChar * text,int32_t textLength,UParseError * parseErr,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827312"></a>

## ubrk_openBinaryRules

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubrk.h, строка 292 · prototype

```
U_STABLE UBreakIterator * U_EXPORT2 ubrk_openBinaryRules(const uint8_t * binaryRules,int32_t rulesLength,const UChar * text,int32_t textLength,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827313"></a>

## ubrk_safeClone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubrk.h, строка 315 · prototype

```
U_STABLE UBreakIterator * U_EXPORT2 ubrk_safeClone(const UBreakIterator * bi,void * stackBuffer,int32_t * pBufferSize,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827314"></a>

## ubrk_close

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubrk.h, строка 338 · prototype

```
U_STABLE void U_EXPORT2 ubrk_close(UBreakIterator * bi)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827315"></a>

## U_DEFINE_LOCAL_OPEN_POINTER

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubrk.h, строка 353 · prototype

```
U_NAMESPACE_BEGIN U_DEFINE_LOCAL_OPEN_POINTER(LocalUBreakIteratorPointer,UBreakIterator,ubrk_close)
```

[Одноимённые определения макроса](macros.md#macro-2015)

Комментарий исходника

```
\class LocalUBreakIteratorPointer
"Smart pointer" class, closes a UBreakIterator via ubrk_close().
For most methods see the LocalPointerBase base class.

@see LocalPointerBase
@see LocalPointer
@stable ICU 4.4
```

<a id="sym-1827316"></a>

## ubrk_setText

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubrk.h, строка 372 · prototype

```
U_NAMESPACE_END U_STABLE void U_EXPORT2 ubrk_setText(UBreakIterator * bi,const UChar * text,int32_t textLength,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827317"></a>

## ubrk_setUText

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubrk.h, строка 396 · prototype

```
U_STABLE void U_EXPORT2 ubrk_setUText(UBreakIterator * bi,UText * text,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827318"></a>

## ubrk_current

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubrk.h, строка 411 · prototype

```
U_STABLE int32_t U_EXPORT2 ubrk_current(const UBreakIterator * bi)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827319"></a>

## ubrk_next

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubrk.h, строка 423 · prototype

```
U_STABLE int32_t U_EXPORT2 ubrk_next(UBreakIterator * bi)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827320"></a>

## ubrk_previous

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubrk.h, строка 435 · prototype

```
U_STABLE int32_t U_EXPORT2 ubrk_previous(UBreakIterator * bi)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827321"></a>

## ubrk_first

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubrk.h, строка 445 · prototype

```
U_STABLE int32_t U_EXPORT2 ubrk_first(UBreakIterator * bi)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827322"></a>

## ubrk_last

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubrk.h, строка 457 · prototype

```
U_STABLE int32_t U_EXPORT2 ubrk_last(UBreakIterator * bi)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827323"></a>

## ubrk_preceding

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubrk.h, строка 469 · prototype

```
U_STABLE int32_t U_EXPORT2 ubrk_preceding(UBreakIterator * bi,int32_t offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827324"></a>

## ubrk_following

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubrk.h, строка 482 · prototype

```
U_STABLE int32_t U_EXPORT2 ubrk_following(UBreakIterator * bi,int32_t offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827325"></a>

## ubrk_getAvailable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubrk.h, строка 495 · prototype

```
U_STABLE const char * U_EXPORT2 ubrk_getAvailable(int32_t index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827326"></a>

## ubrk_countAvailable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubrk.h, строка 506 · prototype

```
U_STABLE int32_t U_EXPORT2 ubrk_countAvailable(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827327"></a>

## ubrk_isBoundary

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubrk.h, строка 519 · prototype

```
U_STABLE UBool U_EXPORT2 ubrk_isBoundary(UBreakIterator * bi,int32_t offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827328"></a>

## ubrk_getRuleStatus

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubrk.h, строка 531 · prototype

```
U_STABLE int32_t U_EXPORT2 ubrk_getRuleStatus(UBreakIterator * bi)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827329"></a>

## ubrk_getRuleStatusVec

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubrk.h, строка 551 · prototype

```
U_STABLE int32_t U_EXPORT2 ubrk_getRuleStatusVec(UBreakIterator * bi,int32_t * fillInVec,int32_t capacity,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827330"></a>

## ubrk_getLocaleByType

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubrk.h, строка 563 · prototype

```
U_STABLE const char * U_EXPORT2 ubrk_getLocaleByType(const UBreakIterator * bi,ULocDataLocaleType type,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827331"></a>

## ubrk_refreshUText

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubrk.h, строка 591 · prototype

```
U_STABLE void U_EXPORT2 ubrk_refreshUText(UBreakIterator * bi,UText * text,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827332"></a>

## ubrk_getBinaryRules

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ubrk.h, строка 622 · prototype

```
U_STABLE int32_t U_EXPORT2 ubrk_getBinaryRules(UBreakIterator * bi,uint8_t * binaryRules,int32_t rulesCapacity,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827333"></a>

## ucal_openTimeZoneIDEnumeration

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucal.h, строка 586 · prototype

```
U_STABLE UEnumeration * U_EXPORT2 ucal_openTimeZoneIDEnumeration(USystemTimeZoneType zoneType,const char * region,const int32_t * rawOffset,UErrorCode * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827334"></a>

## ucal_openTimeZones

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucal.h, строка 601 · prototype

```
U_STABLE UEnumeration * U_EXPORT2 ucal_openTimeZones(UErrorCode * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827335"></a>

## ucal_openCountryTimeZones

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucal.h, строка 620 · prototype

```
U_STABLE UEnumeration * U_EXPORT2 ucal_openCountryTimeZones(const char * country,UErrorCode * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827336"></a>

## ucal_getDefaultTimeZone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucal.h, строка 646 · prototype

```
U_STABLE int32_t U_EXPORT2 ucal_getDefaultTimeZone(UChar * result,int32_t resultCapacity,UErrorCode * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827337"></a>

## ucal_setDefaultTimeZone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucal.h, строка 658 · prototype

```
U_STABLE void U_EXPORT2 ucal_setDefaultTimeZone(const UChar * zoneID,UErrorCode * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827338"></a>

## ucal_getDSTSavings

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucal.h, строка 677 · prototype

```
U_STABLE int32_t U_EXPORT2 ucal_getDSTSavings(const UChar * zoneID,UErrorCode * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827339"></a>

## ucal_getNow

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucal.h, строка 686 · prototype

```
U_STABLE UDate U_EXPORT2 ucal_getNow(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827340"></a>

## ucal_open

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucal.h, строка 712 · prototype

```
U_STABLE UCalendar * U_EXPORT2 ucal_open(const UChar * zoneID,int32_t len,const char * locale,UCalendarType type,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827341"></a>

## ucal_close

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucal.h, строка 725 · prototype

```
U_STABLE void U_EXPORT2 ucal_close(UCalendar * cal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827342"></a>

## U_DEFINE_LOCAL_OPEN_POINTER

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucal.h, строка 740 · prototype

```
U_NAMESPACE_BEGIN U_DEFINE_LOCAL_OPEN_POINTER(LocalUCalendarPointer,UCalendar,ucal_close)
```

[Одноимённые определения макроса](macros.md#macro-2015)

Комментарий исходника

```
\class LocalUCalendarPointer
"Smart pointer" class, closes a UCalendar via ucal_close().
For most methods see the LocalPointerBase base class.

@see LocalPointerBase
@see LocalPointer
@stable ICU 4.4
```

<a id="sym-1827343"></a>

## ucal_clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucal.h, строка 755 · prototype

```
U_NAMESPACE_END U_STABLE UCalendar * U_EXPORT2 ucal_clone(const UCalendar * cal,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827344"></a>

## ucal_setTimeZone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucal.h, строка 768 · prototype

```
U_STABLE void U_EXPORT2 ucal_setTimeZone(UCalendar * cal,const UChar * zoneID,int32_t len,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827345"></a>

## ucal_getTimeZoneID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucal.h, строка 784 · prototype

```
U_STABLE int32_t U_EXPORT2 ucal_getTimeZoneID(const UCalendar * cal,UChar * result,int32_t resultLength,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827346"></a>

## ucal_getTimeZoneDisplayName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucal.h, строка 821 · prototype

```
U_STABLE int32_t U_EXPORT2 ucal_getTimeZoneDisplayName(const UCalendar * cal,UCalendarDisplayNameType type,const char * locale,UChar * result,int32_t resultLength,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827347"></a>

## ucal_inDaylightTime

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucal.h, строка 837 · prototype

```
U_STABLE UBool U_EXPORT2 ucal_inDaylightTime(const UCalendar * cal,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827348"></a>

## ucal_setGregorianChange

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucal.h, строка 861 · prototype

```
U_STABLE void U_EXPORT2 ucal_setGregorianChange(UCalendar * cal,UDate date,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827349"></a>

## ucal_getGregorianChange

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucal.h, строка 884 · prototype

```
U_STABLE UDate U_EXPORT2 ucal_getGregorianChange(const UCalendar * cal,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827350"></a>

## ucal_getAttribute

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucal.h, строка 965 · prototype

```
U_STABLE int32_t U_EXPORT2 ucal_getAttribute(const UCalendar * cal,UCalendarAttribute attr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827351"></a>

## ucal_setAttribute

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucal.h, строка 980 · prototype

```
U_STABLE void U_EXPORT2 ucal_setAttribute(UCalendar * cal,UCalendarAttribute attr,int32_t newValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827352"></a>

## ucal_getAvailable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucal.h, строка 994 · prototype

```
U_STABLE const char * U_EXPORT2 ucal_getAvailable(int32_t localeIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827353"></a>

## ucal_countAvailable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucal.h, строка 1005 · prototype

```
U_STABLE int32_t U_EXPORT2 ucal_countAvailable(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827354"></a>

## ucal_getMillis

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucal.h, строка 1019 · prototype

```
U_STABLE UDate U_EXPORT2 ucal_getMillis(const UCalendar * cal,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827355"></a>

## ucal_setMillis

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucal.h, строка 1034 · prototype

```
U_STABLE void U_EXPORT2 ucal_setMillis(UCalendar * cal,UDate dateTime,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827356"></a>

## ucal_setDate

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucal.h, строка 1053 · prototype

```
U_STABLE void U_EXPORT2 ucal_setDate(UCalendar * cal,int32_t year,int32_t month,int32_t date,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827357"></a>

## ucal_setDateTime

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucal.h, строка 1077 · prototype

```
U_STABLE void U_EXPORT2 ucal_setDateTime(UCalendar * cal,int32_t year,int32_t month,int32_t date,int32_t hour,int32_t minute,int32_t second,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827358"></a>

## ucal_equivalentTo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucal.h, строка 1096 · prototype

```
U_STABLE UBool U_EXPORT2 ucal_equivalentTo(const UCalendar * cal1,const UCalendar * cal2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827359"></a>

## ucal_add

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucal.h, строка 1118 · prototype

```
U_STABLE void U_EXPORT2 ucal_add(UCalendar * cal,UCalendarDateFields field,int32_t amount,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827360"></a>

## ucal_roll

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucal.h, строка 1148 · prototype

```
U_STABLE void U_EXPORT2 ucal_roll(UCalendar * cal,UCalendarDateFields field,int32_t amount,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827361"></a>

## ucal_get

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucal.h, строка 1170 · prototype

```
U_STABLE int32_t U_EXPORT2 ucal_get(const UCalendar * cal,UCalendarDateFields field,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827362"></a>

## ucal_set

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucal.h, строка 1190 · prototype

```
U_STABLE void U_EXPORT2 ucal_set(UCalendar * cal,UCalendarDateFields field,int32_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827363"></a>

## ucal_isSet

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucal.h, строка 1210 · prototype

```
U_STABLE UBool U_EXPORT2 ucal_isSet(const UCalendar * cal,UCalendarDateFields field)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827364"></a>

## ucal_clearField

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucal.h, строка 1228 · prototype

```
U_STABLE void U_EXPORT2 ucal_clearField(UCalendar * cal,UCalendarDateFields field)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827365"></a>

## ucal_clear

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucal.h, строка 1242 · prototype

```
U_STABLE void U_EXPORT2 ucal_clear(UCalendar * calendar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827366"></a>

## ucal_getLimit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucal.h, строка 1281 · prototype

```
U_STABLE int32_t U_EXPORT2 ucal_getLimit(const UCalendar * cal,UCalendarDateFields field,UCalendarLimitType type,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827367"></a>

## ucal_getLocaleByType

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucal.h, строка 1294 · prototype

```
U_STABLE const char * U_EXPORT2 ucal_getLocaleByType(const UCalendar * cal,ULocDataLocaleType type,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827368"></a>

## ucal_getTZDataVersion

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucal.h, строка 1303 · prototype

```
U_STABLE const char * U_EXPORT2 ucal_getTZDataVersion(UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827369"></a>

## ucal_getCanonicalTimeZoneID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucal.h, строка 1324 · prototype

```
U_STABLE int32_t U_EXPORT2 ucal_getCanonicalTimeZoneID(const UChar * id,int32_t len,UChar * result,int32_t resultCapacity,UBool * isSystemID,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827370"></a>

## ucal_getType

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucal.h, строка 1334 · prototype

```
U_STABLE const char * U_EXPORT2 ucal_getType(const UCalendar * cal,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827371"></a>

## ucal_getKeywordValuesForLocale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucal.h, строка 1353 · prototype

```
U_STABLE UEnumeration * U_EXPORT2 ucal_getKeywordValuesForLocale(const char * key,const char * locale,UBool commonlyUsed,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827372"></a>

## ucal_getDayOfWeekType

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucal.h, строка 1408 · prototype

```
U_STABLE UCalendarWeekdayType U_EXPORT2 ucal_getDayOfWeekType(const UCalendar * cal,UCalendarDaysOfWeek dayOfWeek,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827373"></a>

## ucal_getWeekendTransition

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucal.h, строка 1426 · prototype

```
U_STABLE int32_t U_EXPORT2 ucal_getWeekendTransition(const UCalendar * cal,UCalendarDaysOfWeek dayOfWeek,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827374"></a>

## ucal_isWeekend

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucal.h, строка 1439 · prototype

```
U_STABLE UBool U_EXPORT2 ucal_isWeekend(const UCalendar * cal,UDate date,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827375"></a>

## ucal_getFieldDifference

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucal.h, строка 1466 · prototype

```
U_STABLE int32_t U_EXPORT2 ucal_getFieldDifference(UCalendar * cal,UDate target,UCalendarDateFields field,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827376"></a>

## ucal_getTimeZoneTransitionDate

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucal.h, строка 1520 · prototype

```
U_STABLE UBool U_EXPORT2 ucal_getTimeZoneTransitionDate(const UCalendar * cal,UTimeZoneTransitionType type,UDate * transition,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827377"></a>

## ucal_getWindowsTimeZoneID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucal.h, строка 1548 · prototype

```
U_STABLE int32_t U_EXPORT2 ucal_getWindowsTimeZoneID(const UChar * id,int32_t len,UChar * winid,int32_t winidCapacity,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827378"></a>

## ucal_getTimeZoneIDForWindowsID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucal.h, строка 1580 · prototype

```
U_STABLE int32_t U_EXPORT2 ucal_getTimeZoneIDForWindowsID(const UChar * winid,int32_t len,const char * region,UChar * id,int32_t idCapacity,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827379"></a>

## ucasemap_open

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucasemap.h, строка 73 · prototype

```
U_STABLE UCaseMap * U_EXPORT2 ucasemap_open(const char * locale,uint32_t options,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827380"></a>

## ucasemap_close

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucasemap.h, строка 81 · prototype

```
U_STABLE void U_EXPORT2 ucasemap_close(UCaseMap * csm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827381"></a>

## U_DEFINE_LOCAL_OPEN_POINTER

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucasemap.h, строка 96 · prototype

```
U_NAMESPACE_BEGIN U_DEFINE_LOCAL_OPEN_POINTER(LocalUCaseMapPointer,UCaseMap,ucasemap_close)
```

[Одноимённые определения макроса](macros.md#macro-2015)

Комментарий исходника

```
\class LocalUCaseMapPointer
"Smart pointer" class, closes a UCaseMap via ucasemap_close().
For most methods see the LocalPointerBase base class.

@see LocalPointerBase
@see LocalPointer
@stable ICU 4.4
```

<a id="sym-1827382"></a>

## ucasemap_getLocale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucasemap.h, строка 109 · prototype

```
U_NAMESPACE_END U_STABLE const char * U_EXPORT2 ucasemap_getLocale(const UCaseMap * csm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827383"></a>

## ucasemap_getOptions

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucasemap.h, строка 118 · prototype

```
U_STABLE uint32_t U_EXPORT2 ucasemap_getOptions(const UCaseMap * csm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827384"></a>

## ucasemap_setLocale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucasemap.h, строка 132 · prototype

```
U_STABLE void U_EXPORT2 ucasemap_setLocale(UCaseMap * csm,const char * locale,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827385"></a>

## ucasemap_setOptions

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucasemap.h, строка 146 · prototype

```
U_STABLE void U_EXPORT2 ucasemap_setOptions(UCaseMap * csm,uint32_t options,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827386"></a>

## ucasemap_getBreakIterator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucasemap.h, строка 158 · prototype

```
U_STABLE const UBreakIterator * U_EXPORT2 ucasemap_getBreakIterator(const UCaseMap * csm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827387"></a>

## ucasemap_setBreakIterator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucasemap.h, строка 181 · prototype

```
U_STABLE void U_EXPORT2 ucasemap_setBreakIterator(UCaseMap * csm,UBreakIterator * iterToAdopt,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827388"></a>

## ucasemap_toTitle

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucasemap.h, строка 230 · prototype

```
U_STABLE int32_t U_EXPORT2 ucasemap_toTitle(UCaseMap * csm,UChar * dest,int32_t destCapacity,const UChar * src,int32_t srcLength,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827389"></a>

## ucasemap_utf8ToLower

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucasemap.h, строка 261 · prototype

```
U_STABLE int32_t U_EXPORT2 ucasemap_utf8ToLower(const UCaseMap * csm,char * dest,int32_t destCapacity,const char * src,int32_t srcLength,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827390"></a>

## ucasemap_utf8ToUpper

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucasemap.h, строка 290 · prototype

```
U_STABLE int32_t U_EXPORT2 ucasemap_utf8ToUpper(const UCaseMap * csm,char * dest,int32_t destCapacity,const char * src,int32_t srcLength,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827391"></a>

## ucasemap_utf8ToTitle

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucasemap.h, строка 342 · prototype

```
U_STABLE int32_t U_EXPORT2 ucasemap_utf8ToTitle(UCaseMap * csm,char * dest,int32_t destCapacity,const char * src,int32_t srcLength,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827392"></a>

## ucasemap_utf8FoldCase

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucasemap.h, строка 380 · prototype

```
U_STABLE int32_t U_EXPORT2 ucasemap_utf8FoldCase(const UCaseMap * csm,char * dest,int32_t destCapacity,const char * src,int32_t srcLength,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827393"></a>

## u_catopen

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucat.h, строка 107 · prototype

```
U_STABLE u_nl_catd U_EXPORT2 u_catopen(const char * name,const char * locale,UErrorCode * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827394"></a>

## u_catclose

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucat.h, строка 118 · prototype

```
U_STABLE void U_EXPORT2 u_catclose(u_nl_catd catd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827395"></a>

## u_catgets

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucat.h, строка 153 · prototype

```
U_STABLE const UChar * U_EXPORT2 u_catgets(u_nl_catd catd,int32_t set_num,int32_t msg_num,const UChar * s,int32_t * len,UErrorCode * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827396"></a>

## u_hasBinaryProperty

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 2579 · prototype

```
U_STABLE UBool U_EXPORT2 u_hasBinaryProperty(UChar32 c,UCharProperty which)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827397"></a>

## u_getBinaryPropertySet

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 2599 · prototype

```
U_CAPI const USet * U_EXPORT2 u_getBinaryPropertySet(UCharProperty property,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827398"></a>

## u_isUAlphabetic

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 2616 · prototype

```
U_STABLE UBool U_EXPORT2 u_isUAlphabetic(UChar32 c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827399"></a>

## u_isULowercase

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 2631 · prototype

```
U_STABLE UBool U_EXPORT2 u_isULowercase(UChar32 c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827400"></a>

## u_isUUppercase

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 2646 · prototype

```
U_STABLE UBool U_EXPORT2 u_isUUppercase(UChar32 c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827401"></a>

## u_isUWhiteSpace

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 2667 · prototype

```
U_STABLE UBool U_EXPORT2 u_isUWhiteSpace(UChar32 c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827402"></a>

## u_getIntPropertyValue

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 2708 · prototype

```
U_STABLE int32_t U_EXPORT2 u_getIntPropertyValue(UChar32 c,UCharProperty which)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827403"></a>

## u_getIntPropertyMinValue

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 2729 · prototype

```
U_STABLE int32_t U_EXPORT2 u_getIntPropertyMinValue(UCharProperty which)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827404"></a>

## u_getIntPropertyMaxValue

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 2758 · prototype

```
U_STABLE int32_t U_EXPORT2 u_getIntPropertyMaxValue(UCharProperty which)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827405"></a>

## u_getIntPropertyMap

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 2778 · prototype

```
U_CAPI const UCPMap * U_EXPORT2 u_getIntPropertyMap(UCharProperty property,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827406"></a>

## u_getNumericValue

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 2805 · prototype

```
U_STABLE double U_EXPORT2 u_getNumericValue(UChar32 c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827407"></a>

## u_islower

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 2840 · prototype

```
U_STABLE UBool U_EXPORT2 u_islower(UChar32 c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827408"></a>

## u_isupper

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 2867 · prototype

```
U_STABLE UBool U_EXPORT2 u_isupper(UChar32 c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827409"></a>

## u_istitle

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 2884 · prototype

```
U_STABLE UBool U_EXPORT2 u_istitle(UChar32 c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827410"></a>

## u_isdigit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 2905 · prototype

```
U_STABLE UBool U_EXPORT2 u_isdigit(UChar32 c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827411"></a>

## u_isalpha

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 2926 · prototype

```
U_STABLE UBool U_EXPORT2 u_isalpha(UChar32 c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827412"></a>

## u_isalnum

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 2947 · prototype

```
U_STABLE UBool U_EXPORT2 u_isalnum(UChar32 c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827413"></a>

## u_isxdigit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 2970 · prototype

```
U_STABLE UBool U_EXPORT2 u_isxdigit(UChar32 c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827414"></a>

## u_ispunct

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 2986 · prototype

```
U_STABLE UBool U_EXPORT2 u_ispunct(UChar32 c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827415"></a>

## u_isgraph

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 3005 · prototype

```
U_STABLE UBool U_EXPORT2 u_isgraph(UChar32 c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827416"></a>

## u_isblank

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 3033 · prototype

```
U_STABLE UBool U_EXPORT2 u_isblank(UChar32 c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827417"></a>

## u_isdefined

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 3058 · prototype

```
U_STABLE UBool U_EXPORT2 u_isdefined(UChar32 c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827418"></a>

## u_isspace

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 3079 · prototype

```
U_STABLE UBool U_EXPORT2 u_isspace(UChar32 c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827419"></a>

## u_isJavaSpaceChar

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 3100 · prototype

```
U_STABLE UBool U_EXPORT2 u_isJavaSpaceChar(UChar32 c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827420"></a>

## u_isWhitespace

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 3140 · prototype

```
U_STABLE UBool U_EXPORT2 u_isWhitespace(UChar32 c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827421"></a>

## u_iscntrl

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 3164 · prototype

```
U_STABLE UBool U_EXPORT2 u_iscntrl(UChar32 c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827422"></a>

## u_isISOControl

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 3179 · prototype

```
U_STABLE UBool U_EXPORT2 u_isISOControl(UChar32 c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827423"></a>

## u_isprint

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 3197 · prototype

```
U_STABLE UBool U_EXPORT2 u_isprint(UChar32 c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827424"></a>

## u_isbase

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 3218 · prototype

```
U_STABLE UBool U_EXPORT2 u_isbase(UChar32 c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827425"></a>

## u_charDirection

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 3237 · prototype

```
U_STABLE UCharDirection U_EXPORT2 u_charDirection(UChar32 c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827426"></a>

## u_isMirrored

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 3255 · prototype

```
U_STABLE UBool U_EXPORT2 u_isMirrored(UChar32 c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827427"></a>

## u_charMirror

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 3277 · prototype

```
U_STABLE UChar32 U_EXPORT2 u_charMirror(UChar32 c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827428"></a>

## u_getBidiPairedBracket

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 3296 · prototype

```
U_STABLE UChar32 U_EXPORT2 u_getBidiPairedBracket(UChar32 c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827429"></a>

## u_charType

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 3310 · prototype

```
U_STABLE int8_t U_EXPORT2 u_charType(UChar32 c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827430"></a>

## u_enumCharTypes

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 3367 · prototype

```
U_STABLE void U_EXPORT2 u_enumCharTypes(UCharEnumTypeRange * enumRange,const void * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827431"></a>

## u_getCombiningClass

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 3379 · prototype

```
U_STABLE uint8_t U_EXPORT2 u_getCombiningClass(UChar32 c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827432"></a>

## u_charDigitValue

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 3407 · prototype

```
U_STABLE int32_t U_EXPORT2 u_charDigitValue(UChar32 c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827433"></a>

## ublock_getCode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 3419 · prototype

```
U_STABLE UBlockCode U_EXPORT2 ublock_getCode(UChar32 c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827434"></a>

## u_charName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 3454 · prototype

```
U_STABLE int32_t U_EXPORT2 u_charName(UChar32 code,UCharNameChoice nameChoice,char * buffer,int32_t bufferLength,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827435"></a>

## u_getISOComment

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 3478 · prototype

```
U_DEPRECATED int32_t U_EXPORT2 u_getISOComment(UChar32 c,char * dest,int32_t destCapacity,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827436"></a>

## u_charFromName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 3504 · prototype

```
U_STABLE UChar32 U_EXPORT2 u_charFromName(UCharNameChoice nameChoice,const char * name,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827437"></a>

## u_enumCharNames

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 3553 · prototype

```
U_STABLE void U_EXPORT2 u_enumCharNames(UChar32 start,UChar32 limit,UEnumCharNamesFn * fn,void * context,UCharNameChoice nameChoice,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827438"></a>

## u_getPropertyName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 3591 · prototype

```
U_STABLE const char * U_EXPORT2 u_getPropertyName(UCharProperty property,UPropertyNameChoice nameChoice)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827439"></a>

## u_getPropertyEnum

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 3614 · prototype

```
U_STABLE UCharProperty U_EXPORT2 u_getPropertyEnum(const char * alias)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827440"></a>

## u_getPropertyValueName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 3664 · prototype

```
U_STABLE const char * U_EXPORT2 u_getPropertyValueName(UCharProperty property,int32_t value,UPropertyNameChoice nameChoice)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827441"></a>

## u_getPropertyValueEnum

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 3700 · prototype

```
U_STABLE int32_t U_EXPORT2 u_getPropertyValueEnum(UCharProperty property,const char * alias)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827442"></a>

## u_isIDStart

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 3721 · prototype

```
U_STABLE UBool U_EXPORT2 u_isIDStart(UChar32 c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827443"></a>

## u_isIDPart

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 3745 · prototype

```
U_STABLE UBool U_EXPORT2 u_isIDPart(UChar32 c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827444"></a>

## u_isIDIgnorable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 3768 · prototype

```
U_STABLE UBool U_EXPORT2 u_isIDIgnorable(UChar32 c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827445"></a>

## u_isJavaIDStart

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 3787 · prototype

```
U_STABLE UBool U_EXPORT2 u_isJavaIDStart(UChar32 c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827446"></a>

## u_isJavaIDPart

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 3808 · prototype

```
U_STABLE UBool U_EXPORT2 u_isJavaIDPart(UChar32 c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827447"></a>

## u_tolower

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 3833 · prototype

```
U_STABLE UChar32 U_EXPORT2 u_tolower(UChar32 c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827448"></a>

## u_toupper

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 3858 · prototype

```
U_STABLE UChar32 U_EXPORT2 u_toupper(UChar32 c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827449"></a>

## u_totitle

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 3883 · prototype

```
U_STABLE UChar32 U_EXPORT2 u_totitle(UChar32 c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827450"></a>

## u_foldCase

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 3908 · prototype

```
U_STABLE UChar32 U_EXPORT2 u_foldCase(UChar32 c,uint32_t options)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827451"></a>

## u_digit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 3949 · prototype

```
U_STABLE int32_t U_EXPORT2 u_digit(UChar32 ch,int8_t radix)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827452"></a>

## u_forDigit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 3980 · prototype

```
U_STABLE UChar32 U_EXPORT2 u_forDigit(int32_t digit,int8_t radix)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827453"></a>

## u_charAge

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 3997 · prototype

```
U_STABLE void U_EXPORT2 u_charAge(UChar32 c,UVersionInfo versionArray)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827454"></a>

## u_getUnicodeVersion

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 4011 · prototype

```
U_STABLE void U_EXPORT2 u_getUnicodeVersion(UVersionInfo versionArray)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827455"></a>

## u_getFC_NFKC_Closure

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchar.h, строка 4036 · prototype

```
U_STABLE int32_t U_EXPORT2 u_getFC_NFKC_Closure(UChar32 c,UChar * dest,int32_t destCapacity,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827456"></a>

## UCharsTrie::UCharsTrie

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstrie.h, строка 66 · function

```
UCharsTrie::UCharsTrie(ConstChar16Ptr trieUChars)
```

AST · строки 66–68

```
67 Инициализирует — : ownedArray_(NULL), uchars_(trieUChars), pos_(uchars_), remainingMatchLength_(-1)
68 Пустое тело функции.
```

<a id="sym-1827457"></a>

## UCharsTrie::~UCharsTrie

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstrie.h, строка 74 · prototype

```
UCharsTrie::~UCharsTrie()
```

Комментарий исходника

```
Destructor.
@stable ICU 4.8
```

<a id="sym-1827458"></a>

## UCharsTrie::UCharsTrie

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstrie.h, строка 82 · function

```
UCharsTrie::UCharsTrie(const UCharsTrie & other)
```

AST · строки 82–84

```
83 Инициализирует — : ownedArray_(NULL), uchars_(other.uchars_), pos_(other.pos_), remainingMatchLength_(other.remainingMatchLength_)
84 Пустое тело функции.
```

<a id="sym-1827459"></a>

## UCharsTrie::reset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstrie.h, строка 91 · function

```
UCharsTrie & UCharsTrie::reset()
```

Границы Ctags · строки 91–95

```
92 Записывает в pos_ значение uchars_
93 Записывает в remainingMatchLength_ значение -1
94 Возвращает *this
```

<a id="sym-1827460"></a>

## UCharsTrie::State::State

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstrie.h, строка 108 · function

```
UCharsTrie::State::State()
```

Выполняет присваивание uchars из NULL. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 108–108

```
108 Записывает в uchars значение NULL
```

<a id="sym-1827461"></a>

## UCharsTrie::saveState

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstrie.h, строка 124 · function

```
const UCharsTrie & UCharsTrie::saveState(State & state) const
```

Границы Ctags · строки 124–129

```
125 Записывает в state.uchars значение uchars_
126 Записывает в state.pos значение pos_
127 Записывает в state.remainingMatchLength значение remainingMatchLength_
128 Возвращает *this
```

<a id="sym-1827462"></a>

## UCharsTrie::resetToState

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstrie.h, строка 141 · function

```
UCharsTrie & UCharsTrie::resetToState(const State & state)
```

Границы Ctags · строки 141–147

```
142 Если (uchars_==state.uchars && uchars_!=NULL)
143   Записывает в pos_ значение state.pos
144   Записывает в remainingMatchLength_ значение state.remainingMatchLength
146 Возвращает *this
```

<a id="sym-1827463"></a>

## UCharsTrie::current

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstrie.h, строка 155 · prototype

```
UStringTrieResult UCharsTrie::current() const
```

Комментарий исходника

```
Determines whether the string so far matches, whether it has a value,
and whether another input char16_t can continue a matching string.
@return The match/value Result.
@stable ICU 4.8
```

<a id="sym-1827464"></a>

## UCharsTrie::first

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstrie.h, строка 164 · function

```
UStringTrieResult UCharsTrie::first(int32_t uchar)
```

AST · строки 164–167

```
165 Записывает в remainingMatchLength_ значение -1
166 Возвращает nextImpl(uchars_, uchar)
```

<a id="sym-1827465"></a>

## UCharsTrie::firstForCodePoint

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstrie.h, строка 177 · prototype

```
UStringTrieResult UCharsTrie::firstForCodePoint(UChar32 cp)
```

Комментарий исходника

```
Traverses the trie from the initial state for the
one or two UTF-16 code units for this input code point.
Equivalent to reset().nextForCodePoint(cp).
@param cp A Unicode code point 0..0x10ffff.
@return The match/value Result.
@stable ICU 4.8
```

<a id="sym-1827466"></a>

## UCharsTrie::next

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstrie.h, строка 185 · prototype

```
UStringTrieResult UCharsTrie::next(int32_t uchar)
```

Комментарий исходника

```
Traverses the trie from the current state for this input char16_t.
@param uchar Input char value. Values below 0 and above 0xffff will never match.
@return The match/value Result.
@stable ICU 4.8
```

<a id="sym-1827467"></a>

## UCharsTrie::nextForCodePoint

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstrie.h, строка 194 · prototype

```
UStringTrieResult UCharsTrie::nextForCodePoint(UChar32 cp)
```

Комментарий исходника

```
Traverses the trie from the current state for the
one or two UTF-16 code units for this input code point.
@param cp A Unicode code point 0..0x10ffff.
@return The match/value Result.
@stable ICU 4.8
```

<a id="sym-1827468"></a>

## UCharsTrie::next

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstrie.h, строка 211 · prototype

```
UStringTrieResult UCharsTrie::next(ConstChar16Ptr s,int32_t length)
```

Комментарий исходника

```
Traverses the trie from the current state for this string.
Equivalent to
\code
Result result=current();
for(each c in s)
  if(!USTRINGTRIE_HAS_NEXT(result)) return USTRINGTRIE_NO_MATCH;
  result=next(c);
return result;
\endcode
@param s A string. Can be NULL if length is 0.
@param length The length of the string. Can be -1 if NUL-terminated.
@return The match/value Result.
@stable ICU 4.8
```

<a id="sym-1827469"></a>

## UCharsTrie::getValue

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstrie.h, строка 222 · function

```
int32_t UCharsTrie::getValue() const
```

AST · строки 222–228

```
223 Объявляет — const char16_t *pos=pos_;
224 Объявляет — int32_t leadUnit=*pos++;
226 Возвращает leadUnit&kValueIsFinal ? readValue(pos, leadUnit&0x7fff) : readNodeValue(pos, leadUnit)
```

<a id="sym-1827470"></a>

## UCharsTrie::hasUniqueValue

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstrie.h, строка 239 · function

```
UBool UCharsTrie::hasUniqueValue(int32_t & uniqueValue) const
```

AST · строки 239–243

```
240 Объявляет — const char16_t *pos=pos_;
242 Возвращает pos!=NULL && findUniqueValue(pos+remainingMatchLength_+1, FALSE, uniqueValue)
```

<a id="sym-1827471"></a>

## UCharsTrie::getNextUChars

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstrie.h, строка 252 · prototype

```
int32_t UCharsTrie::getNextUChars(Appendable & out) const
```

Комментарий исходника

```
Finds each char16_t which continues the string from the current state.
That is, each char16_t c for which it would be next(c)!=USTRINGTRIE_NO_MATCH now.
@param out Each next char16_t is appended to this object.
@return the number of char16_ts which continue the string from here
@stable ICU 4.8
```

<a id="sym-1827472"></a>

## UCharsTrie::Iterator::Iterator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstrie.h, строка 271 · prototype

```
UCharsTrie::Iterator::Iterator(ConstChar16Ptr trieUChars,int32_t maxStringLength,UErrorCode & errorCode)
```

Комментарий исходника

```
Iterates from the root of a char16_t-serialized UCharsTrie.
@param trieUChars The trie char16_ts.
@param maxStringLength If 0, the iterator returns full strings.
                       Otherwise, the iterator returns strings with this maximum length.
@param errorCode Standard ICU error code. Its input value must
                 pass the U_SUCCESS() test, or else the function returns
                 immediately. Check for U_FAILURE() on output or use with
                 function chaining. (See User Guide for details.)
@stable ICU 4.8
```

<a id="sym-1827473"></a>

## UCharsTrie::Iterator::Iterator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstrie.h, строка 284 · prototype

```
UCharsTrie::Iterator::Iterator(const UCharsTrie & trie,int32_t maxStringLength,UErrorCode & errorCode)
```

Комментарий исходника

```
Iterates from the current state of the specified UCharsTrie.
@param trie The trie whose state will be copied for iteration.
@param maxStringLength If 0, the iterator returns full strings.
                       Otherwise, the iterator returns strings with this maximum length.
@param errorCode Standard ICU error code. Its input value must
                 pass the U_SUCCESS() test, or else the function returns
                 immediately. Check for U_FAILURE() on output or use with
                 function chaining. (See User Guide for details.)
@stable ICU 4.8
```

<a id="sym-1827474"></a>

## UCharsTrie::Iterator::~Iterator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstrie.h, строка 290 · prototype

```
UCharsTrie::Iterator::~Iterator()
```

Комментарий исходника

```
Destructor.
@stable ICU 4.8
```

<a id="sym-1827475"></a>

## UCharsTrie::Iterator::reset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstrie.h, строка 297 · prototype

```
Iterator & UCharsTrie::Iterator::reset()
```

Комментарий исходника

```
Resets this iterator to its initial state.
@return *this
@stable ICU 4.8
```

<a id="sym-1827476"></a>

## UCharsTrie::Iterator::hasNext

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstrie.h, строка 303 · prototype

```
UBool UCharsTrie::Iterator::hasNext() const
```

Комментарий исходника

```
@return TRUE if there are more elements.
@stable ICU 4.8
```

<a id="sym-1827477"></a>

## UCharsTrie::Iterator::next

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstrie.h, строка 319 · prototype

```
UBool UCharsTrie::Iterator::next(UErrorCode & errorCode)
```

Комментарий исходника

```
Finds the next (string, value) pair if there is one.

If the string is truncated to the maximum length and does not
have a real value, then the value is set to -1.
In this case, this "not a real value" is indistinguishable from
a real value of -1.
@param errorCode Standard ICU error code. Its input value must
                 pass the U_SUCCESS() test, or else the function returns
                 immediately. Check for U_FAILURE() on output or use with
                 function chaining. (See User Guide for details.)
@return TRUE if there is another element.
@stable ICU 4.8
```

<a id="sym-1827478"></a>

## UCharsTrie::Iterator::getString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstrie.h, строка 325 · function

```
const UnicodeString & UCharsTrie::Iterator::getString() const
```

Границы Ctags · строки 325–325

```
325 Возвращает str_
```

<a id="sym-1827479"></a>

## UCharsTrie::Iterator::getValue

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstrie.h, строка 330 · function

```
int32_t UCharsTrie::Iterator::getValue() const
```

AST · строки 330–330

```
330 Возвращает value_
```

<a id="sym-1827480"></a>

## UCharsTrie::Iterator::truncateAndStop

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstrie.h, строка 333 · function

```
UBool UCharsTrie::Iterator::truncateAndStop()
```

AST · строки 333–337

```
334 Записывает в pos_ значение NULL
335 Записывает в value_ значение -1
336 Возвращает TRUE
```

<a id="sym-1827481"></a>

## UCharsTrie::Iterator::branchNext

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstrie.h, строка 339 · prototype

```
const char16_t * UCharsTrie::Iterator::branchNext(const char16_t * pos,int32_t length,UErrorCode & errorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827482"></a>

## UCharsTrie::UCharsTrie

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstrie.h, строка 371 · function

```
UCharsTrie::UCharsTrie(char16_t * adoptUChars,const char16_t * trieUChars)
```

AST · строки 371–373

```
372 Инициализирует — : ownedArray_(adoptUChars), uchars_(trieUChars), pos_(uchars_), remainingMatchLength_(-1)
373 Пустое тело функции.
```

<a id="sym-1827483"></a>

## UCharsTrie::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstrie.h, строка 376 · prototype

```
UCharsTrie & UCharsTrie::operator =(const UCharsTrie & other)
```

Комментарий исходника

```
No assignment operator.
```

<a id="sym-1827484"></a>

## UCharsTrie::stop

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstrie.h, строка 378 · function

```
void UCharsTrie::stop()
```

Выполняет присваивание pos_ из NULL. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 378–380

```
379 Записывает в pos_ значение NULL
```

<a id="sym-1827485"></a>

## UCharsTrie::readValue

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstrie.h, строка 384 · function

```
int32_t UCharsTrie::readValue(const char16_t * pos,int32_t leadUnit)
```

AST · строки 384–394

```
385 Объявляет — int32_t value;
386 Если (leadUnit<kMinTwoUnitValueLead)
387   Записывает в value значение leadUnit
388 Иначе
388   Если (leadUnit<kThreeUnitValueLead)
389     Записывает в value значение ((leadUnit-kMinTwoUnitValueLead)<<16)|*pos
390   Иначе
391     Записывает в value значение (pos[0]<<16)|pos[1]
393 Возвращает value
```

<a id="sym-1827486"></a>

## UCharsTrie::skipValue

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstrie.h, строка 395 · function

```
const char16_t * UCharsTrie::skipValue(const char16_t * pos,int32_t leadUnit)
```

AST · строки 395–404

```
396 Если (leadUnit>=kMinTwoUnitValueLead)
397   Если (leadUnit<kThreeUnitValueLead)
398     Операция — ++pos
399   Иначе
400     Обновляет pos операцией += с 2
403 Возвращает pos
```

<a id="sym-1827487"></a>

## UCharsTrie::skipValue

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstrie.h, строка 405 · function

```
const char16_t * UCharsTrie::skipValue(const char16_t * pos)
```

AST · строки 405–408

```
406 Объявляет — int32_t leadUnit=*pos++;
407 Возвращает skipValue(pos, leadUnit&0x7fff)
```

<a id="sym-1827488"></a>

## UCharsTrie::readNodeValue

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstrie.h, строка 410 · function

```
int32_t UCharsTrie::readNodeValue(const char16_t * pos,int32_t leadUnit)
```

AST · строки 410–421

```
412 Объявляет — int32_t value;
413 Если (leadUnit<kMinTwoUnitNodeValueLead)
414   Записывает в value значение (leadUnit>>6)-1
415 Иначе
415   Если (leadUnit<kThreeUnitNodeValueLead)
416     Записывает в value значение (((leadUnit&0x7fc0)-kMinTwoUnitNodeValueLead)<<10)|*pos
417   Иначе
418     Записывает в value значение (pos[0]<<16)|pos[1]
420 Возвращает value
```

<a id="sym-1827489"></a>

## UCharsTrie::skipNodeValue

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstrie.h, строка 422 · function

```
const char16_t * UCharsTrie::skipNodeValue(const char16_t * pos,int32_t leadUnit)
```

AST · строки 422–432

```
424 Если (leadUnit>=kMinTwoUnitNodeValueLead)
425   Если (leadUnit<kThreeUnitNodeValueLead)
426     Операция — ++pos
427   Иначе
428     Обновляет pos операцией += с 2
431 Возвращает pos
```

<a id="sym-1827490"></a>

## UCharsTrie::jumpByDelta

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstrie.h, строка 434 · function

```
const char16_t * UCharsTrie::jumpByDelta(const char16_t * pos)
```

AST · строки 434–445

```
435 Объявляет — int32_t delta=*pos++;
436 Если (delta>=kMinTwoUnitDeltaLead)
437   Если (delta==kThreeUnitDeltaLead)
438     Записывает в delta значение (pos[0]<<16)|pos[1]
439     Обновляет pos операцией += с 2
440   Иначе
441     Записывает в delta значение ((delta-kMinTwoUnitDeltaLead)<<16)|*pos++
444 Возвращает pos+delta
```

<a id="sym-1827491"></a>

## UCharsTrie::skipDelta

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstrie.h, строка 447 · function

```
const char16_t * UCharsTrie::skipDelta(const char16_t * pos)
```

AST · строки 447–457

```
448 Объявляет — int32_t delta=*pos++;
449 Если (delta>=kMinTwoUnitDeltaLead)
450   Если (delta==kThreeUnitDeltaLead)
451     Обновляет pos операцией += с 2
452   Иначе
453     Операция — ++pos
456 Возвращает pos
```

<a id="sym-1827492"></a>

## UCharsTrie::valueResult

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstrie.h, строка 459 · function

```
UStringTrieResult UCharsTrie::valueResult(int32_t node)
```

AST · строки 459–461

```
460 Возвращает (UStringTrieResult)(USTRINGTRIE_INTERMEDIATE_VALUE-(node>>15))
```

<a id="sym-1827493"></a>

## UCharsTrie::branchNext

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstrie.h, строка 464 · prototype

```
UStringTrieResult UCharsTrie::branchNext(const char16_t * pos,int32_t length,int32_t uchar)
```

Комментарий исходника

```
Handles a branch node for both next(uchar) and next(string).
```

<a id="sym-1827494"></a>

## UCharsTrie::nextImpl

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstrie.h, строка 467 · prototype

```
UStringTrieResult UCharsTrie::nextImpl(const char16_t * pos,int32_t uchar)
```

Комментарий исходника

```
Requires remainingLength_<0.
```

<a id="sym-1827495"></a>

## UCharsTrie::findUniqueValueFromBranch

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstrie.h, строка 472 · prototype

```
const char16_t * UCharsTrie::findUniqueValueFromBranch(const char16_t * pos,int32_t length,UBool haveUniqueValue,int32_t & uniqueValue)
```

Комментарий исходника

```
Helper functions for hasUniqueValue().
Recursively finds a unique value (or whether there is not a unique one)
from a branch.
```

<a id="sym-1827496"></a>

## UCharsTrie::findUniqueValue

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstrie.h, строка 476 · prototype

```
UBool UCharsTrie::findUniqueValue(const char16_t * pos,UBool haveUniqueValue,int32_t & uniqueValue)
```

Комментарий исходника

```
Recursively finds a unique value (or whether there is not a unique one)
starting from a position on a node lead unit.
```

<a id="sym-1827497"></a>

## UCharsTrie::getNextBranchUChars

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstrie.h, строка 480 · prototype

```
void UCharsTrie::getNextBranchUChars(const char16_t * pos,int32_t length,Appendable & out)
```

Комментарий исходника

```
Helper functions for getNextUChars().
getNextUChars() when pos is on a branch node.
```

<a id="sym-1827498"></a>

## UCharsTrieBuilder::UCharsTrieBuilder

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstriebuilder.h, строка 47 · prototype

```
UCharsTrieBuilder::UCharsTrieBuilder(UErrorCode & errorCode)
```

Комментарий исходника

```
Constructs an empty builder.
@param errorCode Standard ICU error code.
@stable ICU 4.8
```

<a id="sym-1827499"></a>

## UCharsTrieBuilder::~UCharsTrieBuilder

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstriebuilder.h, строка 53 · prototype

```
UCharsTrieBuilder::~UCharsTrieBuilder()
```

Комментарий исходника

```
Destructor.
@stable ICU 4.8
```

<a id="sym-1827500"></a>

## UCharsTrieBuilder::add

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstriebuilder.h, строка 69 · prototype

```
UCharsTrieBuilder & UCharsTrieBuilder::add(const UnicodeString & s,int32_t value,UErrorCode & errorCode)
```

Комментарий исходника

```
Adds a (string, value) pair.
The string must be unique.
The string contents will be copied; the builder does not keep
a reference to the input UnicodeString or its buffer.
@param s The input string.
@param value The value associated with this string.
@param errorCode Standard ICU error code. Its input value must
                 pass the U_SUCCESS() test, or else the function returns
                 immediately. Check for U_FAILURE() on output or use with
                 function chaining. (See User Guide for details.)
@return *this
@stable ICU 4.8
```

<a id="sym-1827501"></a>

## UCharsTrieBuilder::build

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstriebuilder.h, строка 89 · prototype

```
UCharsTrie * UCharsTrieBuilder::build(UStringTrieBuildOption buildOption,UErrorCode & errorCode)
```

Комментарий исходника

```
Builds a UCharsTrie for the add()ed data.
Once built, no further data can be add()ed until clear() is called.

A UCharsTrie cannot be empty. At least one (string, value) pair
must have been add()ed.

This method passes ownership of the builder's internal result array to the new trie object.
Another call to any build() variant will re-serialize the trie.
After clear() has been called, a new array will be used as well.
@param buildOption Build option, see UStringTrieBuildOption.
@param errorCode Standard ICU error code. Its input value must
                 pass the U_SUCCESS() test, or else the function returns
                 immediately. Check for U_FAILURE() on output or use with
                 function chaining. (See User Guide for details.)
@return A new UCharsTrie for the add()ed data.
@stable ICU 4.8
```

<a id="sym-1827502"></a>

## UCharsTrieBuilder::buildUnicodeString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstriebuilder.h, строка 115 · prototype

```
UnicodeString & UCharsTrieBuilder::buildUnicodeString(UStringTrieBuildOption buildOption,UnicodeString & result,UErrorCode & errorCode)
```

Комментарий исходника

```
Builds a UCharsTrie for the add()ed data and char16_t-serializes it.
Once built, no further data can be add()ed until clear() is called.

A UCharsTrie cannot be empty. At least one (string, value) pair
must have been add()ed.

Multiple calls to buildUnicodeString() set the UnicodeStrings to the
builder's same char16_t array, without rebuilding.
If buildUnicodeString() is called after build(), the trie will be
re-serialized into a new array.
If build() is called after buildUnicodeString(), the trie object will become
the owner of the previously returned array.
After clear() has been called, a new array will be used as well.
@param buildOption Build option, see UStringTrieBuildOption.
@param result A UnicodeString which will be set to the char16_t-serialized
              UCharsTrie for the add()ed data.
@param errorCode Standard ICU error code. Its input value must
                 pass the U_SUCCESS() test, or else the function returns
                 immediately. Check for U_FAILURE() on output or use with
                 function chaining. (See User Guide for details.)
@return result
@stable ICU 4.8
```

<a id="sym-1827503"></a>

## UCharsTrieBuilder::clear

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstriebuilder.h, строка 124 · function

```
UCharsTrieBuilder & UCharsTrieBuilder::clear()
```

Границы Ctags · строки 124–129

```
125 Вызывает strings.remove()
126 Записывает в elementsLength значение 0
127 Записывает в ucharsLength значение 0
128 Возвращает *this
```

<a id="sym-1827504"></a>

## UCharsTrieBuilder::UCharsTrieBuilder

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstriebuilder.h, строка 132 · prototype

```
UCharsTrieBuilder::UCharsTrieBuilder(const UCharsTrieBuilder & other)
```

Вхождение вызова · строки 132–132

```
132 В теле другой функции вызывается UCharsTrieBuilder(const UCharsTrieBuilder &other). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1827505"></a>

## UCharsTrieBuilder::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstriebuilder.h, строка 133 · prototype

```
UCharsTrieBuilder & UCharsTrieBuilder::operator =(const UCharsTrieBuilder & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827506"></a>

## UCharsTrieBuilder::buildUChars

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstriebuilder.h, строка 135 · prototype

```
void UCharsTrieBuilder::buildUChars(UStringTrieBuildOption buildOption,UErrorCode & errorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827507"></a>

## UCharsTrieBuilder::getElementStringLength

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstriebuilder.h, строка 137 · prototype

```
int32_t UCharsTrieBuilder::getElementStringLength(int32_t i) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1827508"></a>

## UCharsTrieBuilder::getElementUnit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstriebuilder.h, строка 138 · prototype

```
char16_t UCharsTrieBuilder::getElementUnit(int32_t i,int32_t unitIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1827509"></a>

## UCharsTrieBuilder::getElementValue

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstriebuilder.h, строка 139 · prototype

```
int32_t UCharsTrieBuilder::getElementValue(int32_t i) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1827510"></a>

## UCharsTrieBuilder::getLimitOfLinearMatch

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstriebuilder.h, строка 141 · prototype

```
int32_t UCharsTrieBuilder::getLimitOfLinearMatch(int32_t first,int32_t last,int32_t unitIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1827511"></a>

## UCharsTrieBuilder::countElementUnits

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstriebuilder.h, строка 143 · prototype

```
int32_t UCharsTrieBuilder::countElementUnits(int32_t start,int32_t limit,int32_t unitIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1827512"></a>

## UCharsTrieBuilder::skipElementsBySomeUnits

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstriebuilder.h, строка 144 · prototype

```
int32_t UCharsTrieBuilder::skipElementsBySomeUnits(int32_t i,int32_t unitIndex,int32_t count) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1827513"></a>

## UCharsTrieBuilder::indexOfElementWithNextUnit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstriebuilder.h, строка 145 · prototype

```
int32_t UCharsTrieBuilder::indexOfElementWithNextUnit(int32_t i,int32_t unitIndex,char16_t unit) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1827514"></a>

## UCharsTrieBuilder::matchNodesCanHaveValues

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstriebuilder.h, строка 147 · function

```
UBool UCharsTrieBuilder::matchNodesCanHaveValues() const
```

AST · строки 147–147

```
147 Возвращает TRUE
```

<a id="sym-1827515"></a>

## UCharsTrieBuilder::getMaxBranchLinearSubNodeLength

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstriebuilder.h, строка 149 · function

```
int32_t UCharsTrieBuilder::getMaxBranchLinearSubNodeLength() const
```

AST · строки 149–149

```
149 Возвращает UCharsTrie::kMaxBranchLinearSubNodeLength
```

<a id="sym-1827516"></a>

## UCharsTrieBuilder::getMinLinearMatch

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstriebuilder.h, строка 150 · function

```
int32_t UCharsTrieBuilder::getMinLinearMatch() const
```

AST · строки 150–150

```
150 Возвращает UCharsTrie::kMinLinearMatch
```

<a id="sym-1827517"></a>

## UCharsTrieBuilder::getMaxLinearMatchLength

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstriebuilder.h, строка 151 · function

```
int32_t UCharsTrieBuilder::getMaxLinearMatchLength() const
```

AST · строки 151–151

```
151 Возвращает UCharsTrie::kMaxLinearMatchLength
```

<a id="sym-1827518"></a>

## UCharsTrieBuilder::UCTLinearMatchNode::UCTLinearMatchNode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstriebuilder.h, строка 155 · prototype

```
UCharsTrieBuilder::UCTLinearMatchNode::UCTLinearMatchNode(const char16_t * units,int32_t len,Node * nextNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827519"></a>

## UCharsTrieBuilder::UCTLinearMatchNode::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstriebuilder.h, строка 156 · prototype

```
UBool UCharsTrieBuilder::UCTLinearMatchNode::operator ==(const Node & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1827520"></a>

## UCharsTrieBuilder::UCTLinearMatchNode::write

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstriebuilder.h, строка 157 · prototype

```
void UCharsTrieBuilder::UCTLinearMatchNode::write(StringTrieBuilder & builder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827521"></a>

## UCharsTrieBuilder::createLinearMatchNode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstriebuilder.h, строка 162 · prototype

```
Node * UCharsTrieBuilder::createLinearMatchNode(int32_t i,int32_t unitIndex,int32_t length,Node * nextNode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1827522"></a>

## UCharsTrieBuilder::ensureCapacity

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstriebuilder.h, строка 165 · prototype

```
UBool UCharsTrieBuilder::ensureCapacity(int32_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827523"></a>

## UCharsTrieBuilder::write

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstriebuilder.h, строка 166 · prototype

```
int32_t UCharsTrieBuilder::write(int32_t unit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827524"></a>

## UCharsTrieBuilder::write

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstriebuilder.h, строка 167 · prototype

```
int32_t UCharsTrieBuilder::write(const char16_t * s,int32_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827525"></a>

## UCharsTrieBuilder::writeElementUnits

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstriebuilder.h, строка 168 · prototype

```
int32_t UCharsTrieBuilder::writeElementUnits(int32_t i,int32_t unitIndex,int32_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827526"></a>

## UCharsTrieBuilder::writeValueAndFinal

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstriebuilder.h, строка 169 · prototype

```
int32_t UCharsTrieBuilder::writeValueAndFinal(int32_t i,UBool isFinal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827527"></a>

## UCharsTrieBuilder::writeValueAndType

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstriebuilder.h, строка 170 · prototype

```
int32_t UCharsTrieBuilder::writeValueAndType(UBool hasValue,int32_t value,int32_t node)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827528"></a>

## UCharsTrieBuilder::writeDeltaTo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucharstriebuilder.h, строка 171 · prototype

```
int32_t UCharsTrieBuilder::writeDeltaTo(int32_t jumpTarget)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827529"></a>

## UCharCharacterIterator::UCharCharacterIterator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchriter.h, строка 46 · prototype

```
UCharCharacterIterator::UCharCharacterIterator(ConstChar16Ptr textPtr,int32_t length)
```

Комментарий исходника

```
Create an iterator over the char16_t array referred to by "textPtr".
The iteration range is 0 to <code>length-1</code>.
text is only aliased, not adopted (the
destructor will not delete it).
@param textPtr The char16_t array to be iterated over
@param length The length of the char16_t array
@stable ICU 2.0
```

<a id="sym-1827530"></a>

## UCharCharacterIterator::UCharCharacterIterator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchriter.h, строка 61 · prototype

```
UCharCharacterIterator::UCharCharacterIterator(ConstChar16Ptr textPtr,int32_t length,int32_t position)
```

Комментарий исходника

```
Create an iterator over the char16_t array referred to by "textPtr".
The iteration range is 0 to <code>length-1</code>.
text is only aliased, not adopted (the
destructor will not delete it).
The starting
position is specified by "position". If "position" is outside the valid
iteration range, the behavior of this object is undefined.
@param textPtr The char16_t array to be iteratd over
@param length The length of the char16_t array
@param position The starting position of the iteration
@stable ICU 2.0
```

<a id="sym-1827531"></a>

## UCharCharacterIterator::UCharCharacterIterator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchriter.h, строка 80 · prototype

```
UCharCharacterIterator::UCharCharacterIterator(ConstChar16Ptr textPtr,int32_t length,int32_t textBegin,int32_t textEnd,int32_t position)
```

Комментарий исходника

```
Create an iterator over the char16_t array referred to by "textPtr".
The iteration range is 0 to <code>end-1</code>.
text is only aliased, not adopted (the
destructor will not delete it).
The starting
position is specified by "position". If begin and end do not
form a valid iteration range or "position" is outside the valid
iteration range, the behavior of this object is undefined.
@param textPtr The char16_t array to be iterated over
@param length The length of the char16_t array
@param textBegin  The begin position of the iteration range
@param textEnd    The end position of the iteration range
@param position    The starting position of the iteration
@stable ICU 2.0
```

<a id="sym-1827532"></a>

## UCharCharacterIterator::UCharCharacterIterator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchriter.h, строка 92 · prototype

```
UCharCharacterIterator::UCharCharacterIterator(const UCharCharacterIterator & that)
```

Комментарий исходника

```
Copy constructor.  The new iterator iterates over the same range
of the same string as "that", and its initial position is the
same as "that"'s current position.
@param that The UCharCharacterIterator to be copied
@stable ICU 2.0
```

<a id="sym-1827533"></a>

## UCharCharacterIterator::~UCharCharacterIterator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchriter.h, строка 98 · prototype

```
UCharCharacterIterator::~UCharCharacterIterator()
```

Комментарий исходника

```
Destructor.
@stable ICU 2.0
```

<a id="sym-1827534"></a>

## UCharCharacterIterator::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchriter.h, строка 109 · prototype

```
UCharCharacterIterator & UCharCharacterIterator::operator =(const UCharCharacterIterator & that)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827535"></a>

## UCharCharacterIterator::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchriter.h, строка 119 · prototype

```
UBool UCharCharacterIterator::operator ==(const ForwardCharacterIterator & that) const
```

Комментарий исходника

```
Returns true if the iterators iterate over the same range of the
same string and are pointing at the same character.
@param that The ForwardCharacterIterator used to be compared for equality
@return true if the iterators iterate over the same range of the
same string and are pointing at the same character.
@stable ICU 2.0
```

<a id="sym-1827536"></a>

## UCharCharacterIterator::hashCode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchriter.h, строка 126 · prototype

```
int32_t UCharCharacterIterator::hashCode(void) const
```

Комментарий исходника

```
Generates a hash code for this iterator.
@return the hash code.
@stable ICU 2.0
```

<a id="sym-1827537"></a>

## UCharCharacterIterator::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchriter.h, строка 135 · prototype

```
CharacterIterator * UCharCharacterIterator::clone(void) const
```

Комментарий исходника

```
Returns a new UCharCharacterIterator referring to the same
character in the same range of the same string as this one.  The
caller must delete the new iterator.
@return the CharacterIterator newly created
@stable ICU 2.0
```

<a id="sym-1827538"></a>

## UCharCharacterIterator::first

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchriter.h, строка 144 · prototype

```
char16_t UCharCharacterIterator::first(void)
```

Комментарий исходника

```
Sets the iterator to refer to the first code unit in its
iteration range, and returns that code unit.
This can be used to begin an iteration with next().
@return the first code unit in its iteration range.
@stable ICU 2.0
```

<a id="sym-1827539"></a>

## UCharCharacterIterator::firstPostInc

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchriter.h, строка 154 · prototype

```
char16_t UCharCharacterIterator::firstPostInc(void)
```

Комментарий исходника

```
Sets the iterator to refer to the first code unit in its
iteration range, returns that code unit, and moves the position
to the second code unit. This is an alternative to setToStart()
for forward iteration with nextPostInc().
@return the first code unit in its iteration range
@stable ICU 2.0
```

<a id="sym-1827540"></a>

## UCharCharacterIterator::first32

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchriter.h, строка 165 · prototype

```
UChar32 UCharCharacterIterator::first32(void)
```

Комментарий исходника

```
Sets the iterator to refer to the first code point in its
iteration range, and returns that code unit,
This can be used to begin an iteration with next32().
Note that an iteration with next32PostInc(), beginning with,
e.g., setToStart() or firstPostInc(), is more efficient.
@return the first code point in its iteration range
@stable ICU 2.0
```

<a id="sym-1827541"></a>

## UCharCharacterIterator::first32PostInc

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchriter.h, строка 175 · prototype

```
UChar32 UCharCharacterIterator::first32PostInc(void)
```

Комментарий исходника

```
Sets the iterator to refer to the first code point in its
iteration range, returns that code point, and moves the position
to the second code point. This is an alternative to setToStart()
for forward iteration with next32PostInc().
@return the first code point in its iteration range.
@stable ICU 2.0
```

<a id="sym-1827542"></a>

## UCharCharacterIterator::last

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchriter.h, строка 184 · prototype

```
char16_t UCharCharacterIterator::last(void)
```

Комментарий исходника

```
Sets the iterator to refer to the last code unit in its
iteration range, and returns that code unit.
This can be used to begin an iteration with previous().
@return the last code unit in its iteration range.
@stable ICU 2.0
```

<a id="sym-1827543"></a>

## UCharCharacterIterator::last32

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchriter.h, строка 193 · prototype

```
UChar32 UCharCharacterIterator::last32(void)
```

Комментарий исходника

```
Sets the iterator to refer to the last code point in its
iteration range, and returns that code unit.
This can be used to begin an iteration with previous32().
@return the last code point in its iteration range.
@stable ICU 2.0
```

<a id="sym-1827544"></a>

## UCharCharacterIterator::setIndex

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchriter.h, строка 203 · prototype

```
char16_t UCharCharacterIterator::setIndex(int32_t position)
```

Комментарий исходника

```
Sets the iterator to refer to the "position"-th code unit
in the text-storage object the iterator refers to, and
returns that code unit.
@param position the position within the text-storage object
@return the code unit
@stable ICU 2.0
```

<a id="sym-1827545"></a>

## UCharCharacterIterator::setIndex32

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchriter.h, строка 216 · prototype

```
UChar32 UCharCharacterIterator::setIndex32(int32_t position)
```

Комментарий исходника

```
Sets the iterator to refer to the beginning of the code point
that contains the "position"-th code unit
in the text-storage object the iterator refers to, and
returns that code point.
The current position is adjusted to the beginning of the code point
(its first code unit).
@param position the position within the text-storage object
@return the code unit
@stable ICU 2.0
```

<a id="sym-1827546"></a>

## UCharCharacterIterator::current

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchriter.h, строка 223 · prototype

```
char16_t UCharCharacterIterator::current(void) const
```

Комментарий исходника

```
Returns the code unit the iterator currently refers to.
@return the code unit the iterator currently refers to.
@stable ICU 2.0
```

<a id="sym-1827547"></a>

## UCharCharacterIterator::current32

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchriter.h, строка 230 · prototype

```
UChar32 UCharCharacterIterator::current32(void) const
```

Комментарий исходника

```
Returns the code point the iterator currently refers to.
@return the code point the iterator currently refers to.
@stable ICU 2.0
```

<a id="sym-1827548"></a>

## UCharCharacterIterator::next

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchriter.h, строка 239 · prototype

```
char16_t UCharCharacterIterator::next(void)
```

Комментарий исходника

```
Advances to the next code unit in the iteration range (toward
endIndex()), and returns that code unit.  If there are no more
code units to return, returns DONE.
@return the next code unit in the iteration range.
@stable ICU 2.0
```

<a id="sym-1827549"></a>

## UCharCharacterIterator::nextPostInc

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchriter.h, строка 249 · prototype

```
char16_t UCharCharacterIterator::nextPostInc(void)
```

Комментарий исходника

```
Gets the current code unit for returning and advances to the next code unit
in the iteration range
(toward endIndex()).  If there are
no more code units to return, returns DONE.
@return the current code unit.
@stable ICU 2.0
```

<a id="sym-1827550"></a>

## UCharCharacterIterator::next32

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchriter.h, строка 261 · prototype

```
UChar32 UCharCharacterIterator::next32(void)
```

Комментарий исходника

```
Advances to the next code point in the iteration range (toward
endIndex()), and returns that code point.  If there are no more
code points to return, returns DONE.
Note that iteration with "pre-increment" semantics is less
efficient than iteration with "post-increment" semantics
that is provided by next32PostInc().
@return the next code point in the iteration range.
@stable ICU 2.0
```

<a id="sym-1827551"></a>

## UCharCharacterIterator::next32PostInc

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchriter.h, строка 271 · prototype

```
UChar32 UCharCharacterIterator::next32PostInc(void)
```

Комментарий исходника

```
Gets the current code point for returning and advances to the next code point
in the iteration range
(toward endIndex()).  If there are
no more code points to return, returns DONE.
@return the current point.
@stable ICU 2.0
```

<a id="sym-1827552"></a>

## UCharCharacterIterator::hasNext

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchriter.h, строка 282 · prototype

```
UBool UCharCharacterIterator::hasNext()
```

Комментарий исходника

```
Returns FALSE if there are no more code units or code points
at or after the current position in the iteration range.
This is used with nextPostInc() or next32PostInc() in forward
iteration.
@return FALSE if there are no more code units or code points
at or after the current position in the iteration range.
@stable ICU 2.0
```

<a id="sym-1827553"></a>

## UCharCharacterIterator::previous

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchriter.h, строка 291 · prototype

```
char16_t UCharCharacterIterator::previous(void)
```

Комментарий исходника

```
Advances to the previous code unit in the iteration range (toward
startIndex()), and returns that code unit.  If there are no more
code units to return, returns DONE.
@return the previous code unit in the iteration range.
@stable ICU 2.0
```

<a id="sym-1827554"></a>

## UCharCharacterIterator::previous32

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchriter.h, строка 300 · prototype

```
UChar32 UCharCharacterIterator::previous32(void)
```

Комментарий исходника

```
Advances to the previous code point in the iteration range (toward
startIndex()), and returns that code point.  If there are no more
code points to return, returns DONE.
@return the previous code point in the iteration range.
@stable ICU 2.0
```

<a id="sym-1827555"></a>

## UCharCharacterIterator::hasPrevious

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchriter.h, строка 311 · prototype

```
UBool UCharCharacterIterator::hasPrevious()
```

Комментарий исходника

```
Returns FALSE if there are no more code units or code points
before the current position in the iteration range.
This is used with previous() or previous32() in backward
iteration.
@return FALSE if there are no more code units or code points
before the current position in the iteration range.
@stable ICU 2.0
```

<a id="sym-1827556"></a>

## UCharCharacterIterator::move

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchriter.h, строка 324 · prototype

```
int32_t UCharCharacterIterator::move(int32_t delta,EOrigin origin)
```

Комментарий исходника

```
Moves the current position relative to the start or end of the
iteration range, or relative to the current position itself.
The movement is expressed in numbers of code units forward
or backward by specifying a positive or negative delta.
@param delta the position relative to origin. A positive delta means forward;
a negative delta means backward.
@param origin Origin enumeration {kStart, kCurrent, kEnd}
@return the new position
@stable ICU 2.0
```

<a id="sym-1827557"></a>

## UCharCharacterIterator::move32

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchriter.h, строка 341 · prototype

```
int32_t UCharCharacterIterator::move32(int32_t delta,EOrigin origin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827558"></a>

## UCharCharacterIterator::setText

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchriter.h, строка 347 · prototype

```
void UCharCharacterIterator::setText(ConstChar16Ptr newText,int32_t newTextLength)
```

Комментарий исходника

```
Sets the iterator to iterate over a new range of text
@stable ICU 2.0
```

<a id="sym-1827559"></a>

## UCharCharacterIterator::getText

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchriter.h, строка 356 · prototype

```
void UCharCharacterIterator::getText(UnicodeString & result)
```

Комментарий исходника

```
Copies the char16_t array under iteration into the UnicodeString
referred to by "result".  Even if this iterator iterates across
only a part of this string, the whole string is copied.
@param result Receives a copy of the text under iteration.
@stable ICU 2.0
```

<a id="sym-1827560"></a>

## UCharCharacterIterator::getStaticClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchriter.h, строка 363 · prototype

```
UClassID U_EXPORT2 UCharCharacterIterator::getStaticClassID(void)
```

Комментарий исходника

```
Return a class ID for this class (not really public)
@return a class ID for this class
@stable ICU 2.0
```

<a id="sym-1827561"></a>

## UCharCharacterIterator::getDynamicClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchriter.h, строка 370 · prototype

```
UClassID UCharCharacterIterator::getDynamicClassID(void) const
```

Комментарий исходника

```
Return a class ID for this object (not really public)
@return a class ID for this object.
@stable ICU 2.0
```

<a id="sym-1827562"></a>

## UCharCharacterIterator::UCharCharacterIterator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uchriter.h, строка 377 · prototype

```
UCharCharacterIterator::UCharCharacterIterator()
```

Комментарий исходника

```
Protected constructor
@stable ICU 2.0
```

<a id="sym-1827563"></a>

## u_init

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uclean.h, строка 53 · prototype

```
U_STABLE void U_EXPORT2 u_init(UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827564"></a>

## u_cleanup

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uclean.h, строка 102 · prototype

```
U_STABLE void U_EXPORT2 u_cleanup(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827565"></a>

## u_setMemoryFunctions

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uclean.h, строка 152 · prototype

```
U_STABLE void U_EXPORT2 u_setMemoryFunctions(const void * context,UMemAllocFn * U_CALLCONV_FPTR a,UMemReallocFn * U_CALLCONV_FPTR r,UMemFreeFn * U_CALLCONV_FPTR f,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827566"></a>

## u_setDataFileFunctions

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uclean.h, строка 159 · prototype

```
U_STABLE void U_EXPORT2 u_setDataFileFunctions(const void * context,UDataFileOpenFn * o,UDataFileCloseFn * c,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827567"></a>

## u_setMutexFunctions

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uclean.h, строка 232 · prototype

```
U_CDECL_END U_DEPRECATED void U_EXPORT2 u_setMutexFunctions(const void * context,UMtxInitFn * init,UMtxFn * destroy,UMtxFn * lock,UMtxFn * unlock,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827568"></a>

## u_setAtomicIncDecFunctions

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uclean.h, строка 262 · prototype

```
U_DEPRECATED void U_EXPORT2 u_setAtomicIncDecFunctions(const void * context,UMtxAtomicFn * inc,UMtxAtomicFn * dec,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827569"></a>

## ucnv_compareNames

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 312 · prototype

```
U_CDECL_END U_STABLE int U_EXPORT2 ucnv_compareNames(const char * name1,const char * name2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827570"></a>

## ucnv_open

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 366 · prototype

```
U_STABLE UConverter * U_EXPORT2 ucnv_open(const char * converterName,UErrorCode * err)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827571"></a>

## ucnv_openU

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 396 · prototype

```
U_STABLE UConverter * U_EXPORT2 ucnv_openU(const UChar * name,UErrorCode * err)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827572"></a>

## ucnv_openCCSID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 464 · prototype

```
U_STABLE UConverter * U_EXPORT2 ucnv_openCCSID(int32_t codepage,UConverterPlatform platform,UErrorCode * err)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827573"></a>

## ucnv_openPackage

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 499 · prototype

```
U_STABLE UConverter * U_EXPORT2 ucnv_openPackage(const char * packageName,const char * converterName,UErrorCode * err)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827574"></a>

## ucnv_safeClone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 541 · prototype

```
U_STABLE UConverter * U_EXPORT2 ucnv_safeClone(const UConverter * cnv,void * stackBuffer,int32_t * pBufferSize,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827575"></a>

## ucnv_close

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 570 · prototype

```
U_STABLE void U_EXPORT2 ucnv_close(UConverter * converter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827576"></a>

## U_DEFINE_LOCAL_OPEN_POINTER

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 585 · prototype

```
U_NAMESPACE_BEGIN U_DEFINE_LOCAL_OPEN_POINTER(LocalUConverterPointer,UConverter,ucnv_close)
```

[Одноимённые определения макроса](macros.md#macro-2015)

Комментарий исходника

```
\class LocalUConverterPointer
"Smart pointer" class, closes a UConverter via ucnv_close().
For most methods see the LocalPointerBase base class.

@see LocalPointerBase
@see LocalPointer
@stable ICU 4.4
```

<a id="sym-1827577"></a>

## ucnv_getSubstChars

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 609 · prototype

```
U_NAMESPACE_END U_STABLE void U_EXPORT2 ucnv_getSubstChars(const UConverter * converter,char * subChars,int8_t * len,UErrorCode * err)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827578"></a>

## ucnv_setSubstChars

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 634 · prototype

```
U_STABLE void U_EXPORT2 ucnv_setSubstChars(UConverter * converter,const char * subChars,int8_t len,UErrorCode * err)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827579"></a>

## ucnv_setSubstString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 667 · prototype

```
U_STABLE void U_EXPORT2 ucnv_setSubstString(UConverter * cnv,const UChar * s,int32_t length,UErrorCode * err)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827580"></a>

## ucnv_getInvalidChars

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 686 · prototype

```
U_STABLE void U_EXPORT2 ucnv_getInvalidChars(const UConverter * converter,char * errBytes,int8_t * len,UErrorCode * err)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827581"></a>

## ucnv_getInvalidUChars

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 705 · prototype

```
U_STABLE void U_EXPORT2 ucnv_getInvalidUChars(const UConverter * converter,UChar * errUChars,int8_t * len,UErrorCode * err)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827582"></a>

## ucnv_reset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 718 · prototype

```
U_STABLE void U_EXPORT2 ucnv_reset(UConverter * converter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827583"></a>

## ucnv_resetToUnicode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 729 · prototype

```
U_STABLE void U_EXPORT2 ucnv_resetToUnicode(UConverter * converter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827584"></a>

## ucnv_resetFromUnicode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 740 · prototype

```
U_STABLE void U_EXPORT2 ucnv_resetFromUnicode(UConverter * converter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827585"></a>

## ucnv_getMaxCharSize

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 793 · prototype

```
U_STABLE int8_t U_EXPORT2 ucnv_getMaxCharSize(const UConverter * converter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827586"></a>

## ucnv_getMinCharSize

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 826 · prototype

```
U_STABLE int8_t U_EXPORT2 ucnv_getMinCharSize(const UConverter * converter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827587"></a>

## ucnv_getDisplayName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 843 · prototype

```
U_STABLE int32_t U_EXPORT2 ucnv_getDisplayName(const UConverter * converter,const char * displayLocale,UChar * displayName,int32_t displayNameCapacity,UErrorCode * err)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827588"></a>

## ucnv_getName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 860 · prototype

```
U_STABLE const char * U_EXPORT2 ucnv_getName(const UConverter * converter,UErrorCode * err)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827589"></a>

## ucnv_getCCSID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 886 · prototype

```
U_STABLE int32_t U_EXPORT2 ucnv_getCCSID(const UConverter * converter,UErrorCode * err)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827590"></a>

## ucnv_getPlatform

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 900 · prototype

```
U_STABLE UConverterPlatform U_EXPORT2 ucnv_getPlatform(const UConverter * converter,UErrorCode * err)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827591"></a>

## ucnv_getType

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 912 · prototype

```
U_STABLE UConverterType U_EXPORT2 ucnv_getType(const UConverter * converter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827592"></a>

## ucnv_getStarters

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 930 · prototype

```
U_STABLE void U_EXPORT2 ucnv_getStarters(const UConverter * converter,UBool starters[256],UErrorCode * err)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827593"></a>

## ucnv_getUnicodeSet

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 1001 · prototype

```
U_STABLE void U_EXPORT2 ucnv_getUnicodeSet(const UConverter * cnv,USet * setFillIn,UConverterUnicodeSet whichSet,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827594"></a>

## ucnv_getToUCallBack

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 1018 · prototype

```
U_STABLE void U_EXPORT2 ucnv_getToUCallBack(const UConverter * converter,UConverterToUCallback * action,const void ** context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827595"></a>

## ucnv_getFromUCallBack

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 1034 · prototype

```
U_STABLE void U_EXPORT2 ucnv_getFromUCallBack(const UConverter * converter,UConverterFromUCallback * action,const void ** context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827596"></a>

## ucnv_setToUCallBack

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 1054 · prototype

```
U_STABLE void U_EXPORT2 ucnv_setToUCallBack(UConverter * converter,UConverterToUCallback newAction,const void * newContext,UConverterToUCallback * oldAction,const void ** oldContext,UErrorCode * err)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827597"></a>

## ucnv_setFromUCallBack

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 1077 · prototype

```
U_STABLE void U_EXPORT2 ucnv_setFromUCallBack(UConverter * converter,UConverterFromUCallback newAction,const void * newContext,UConverterFromUCallback * oldAction,const void ** oldContext,UErrorCode * err)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827598"></a>

## ucnv_fromUnicode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 1143 · prototype

```
U_STABLE void U_EXPORT2 ucnv_fromUnicode(UConverter * converter,char ** target,const char * targetLimit,const UChar ** source,const UChar * sourceLimit,int32_t * offsets,UBool flush,UErrorCode * err)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827599"></a>

## ucnv_toUnicode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 1212 · prototype

```
U_STABLE void U_EXPORT2 ucnv_toUnicode(UConverter * converter,UChar ** target,const UChar * targetLimit,const char ** source,const char * sourceLimit,int32_t * offsets,UBool flush,UErrorCode * err)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827600"></a>

## ucnv_fromUChars

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 1249 · prototype

```
U_STABLE int32_t U_EXPORT2 ucnv_fromUChars(UConverter * cnv,char * dest,int32_t destCapacity,const UChar * src,int32_t srcLength,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827601"></a>

## ucnv_toUChars

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 1281 · prototype

```
U_STABLE int32_t U_EXPORT2 ucnv_toUChars(UConverter * cnv,UChar * dest,int32_t destCapacity,const char * src,int32_t srcLength,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827602"></a>

## ucnv_getNextUChar

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 1357 · prototype

```
U_STABLE UChar32 U_EXPORT2 ucnv_getNextUChar(UConverter * converter,const char ** source,const char * sourceLimit,UErrorCode * err)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827603"></a>

## ucnv_convertEx

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 1501 · prototype

```
U_STABLE void U_EXPORT2 ucnv_convertEx(UConverter * targetCnv,UConverter * sourceCnv,char ** target,const char * targetLimit,const char ** source,const char * sourceLimit,UChar * pivotStart,UChar ** pivotSource,UChar ** pivotTarget,const UChar * pivotLimit,UBool reset,UBool flush,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827604"></a>

## ucnv_convert

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 1565 · prototype

```
U_STABLE int32_t U_EXPORT2 ucnv_convert(const char * toConverterName,const char * fromConverterName,char * target,int32_t targetCapacity,const char * source,int32_t sourceLength,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827605"></a>

## ucnv_toAlgorithmic

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 1619 · prototype

```
U_STABLE int32_t U_EXPORT2 ucnv_toAlgorithmic(UConverterType algorithmicType,UConverter * cnv,char * target,int32_t targetCapacity,const char * source,int32_t sourceLength,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827606"></a>

## ucnv_fromAlgorithmic

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 1671 · prototype

```
U_STABLE int32_t U_EXPORT2 ucnv_fromAlgorithmic(UConverter * cnv,UConverterType algorithmicType,char * target,int32_t targetCapacity,const char * source,int32_t sourceLength,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827607"></a>

## ucnv_flushCache

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 1685 · prototype

```
U_STABLE int32_t U_EXPORT2 ucnv_flushCache(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827608"></a>

## ucnv_countAvailable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 1695 · prototype

```
U_STABLE int32_t U_EXPORT2 ucnv_countAvailable(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827609"></a>

## ucnv_getAvailableName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 1708 · prototype

```
U_STABLE const char * U_EXPORT2 ucnv_getAvailableName(int32_t n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827610"></a>

## ucnv_openAllNames

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 1723 · prototype

```
U_STABLE UEnumeration * U_EXPORT2 ucnv_openAllNames(UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827611"></a>

## ucnv_countAliases

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 1736 · prototype

```
U_STABLE uint16_t U_EXPORT2 ucnv_countAliases(const char * alias,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827612"></a>

## ucnv_getAlias

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 1751 · prototype

```
U_STABLE const char * U_EXPORT2 ucnv_getAlias(const char * alias,uint16_t n,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827613"></a>

## ucnv_getAliases

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 1767 · prototype

```
U_STABLE void U_EXPORT2 ucnv_getAliases(const char * alias,const char ** aliases,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827614"></a>

## ucnv_openStandardNames

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 1793 · prototype

```
U_STABLE UEnumeration * U_EXPORT2 ucnv_openStandardNames(const char * convName,const char * standard,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827615"></a>

## ucnv_countStandards

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 1803 · prototype

```
U_STABLE uint16_t U_EXPORT2 ucnv_countStandards(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827616"></a>

## ucnv_getStandard

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 1813 · prototype

```
U_STABLE const char * U_EXPORT2 ucnv_getStandard(uint16_t n,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827617"></a>

## ucnv_getStandardName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 1835 · prototype

```
U_STABLE const char * U_EXPORT2 ucnv_getStandardName(const char * name,const char * standard,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827618"></a>

## ucnv_getCanonicalName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 1857 · prototype

```
U_STABLE const char * U_EXPORT2 ucnv_getCanonicalName(const char * alias,const char * standard,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827619"></a>

## ucnv_getDefaultName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 1874 · prototype

```
U_STABLE const char * U_EXPORT2 ucnv_getDefaultName(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827620"></a>

## ucnv_setDefaultName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 1894 · prototype

```
U_STABLE void U_EXPORT2 ucnv_setDefaultName(const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827621"></a>

## ucnv_fixFileSeparator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 1915 · prototype

```
U_STABLE void U_EXPORT2 ucnv_fixFileSeparator(const UConverter * cnv,UChar * source,int32_t sourceLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827622"></a>

## ucnv_isAmbiguous

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 1926 · prototype

```
U_STABLE UBool U_EXPORT2 ucnv_isAmbiguous(const UConverter * cnv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827623"></a>

## ucnv_setFallback

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 1944 · prototype

```
U_STABLE void U_EXPORT2 ucnv_setFallback(UConverter * cnv,UBool usesFallback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827624"></a>

## ucnv_usesFallback

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 1956 · prototype

```
U_STABLE UBool U_EXPORT2 ucnv_usesFallback(const UConverter * cnv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827625"></a>

## ucnv_detectUnicodeSignature

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 1988 · prototype

```
U_STABLE const char * U_EXPORT2 ucnv_detectUnicodeSignature(const char * source,int32_t sourceLength,int32_t * signatureLength,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827626"></a>

## ucnv_fromUCountPending

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 2005 · prototype

```
U_STABLE int32_t U_EXPORT2 ucnv_fromUCountPending(const UConverter * cnv,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827627"></a>

## ucnv_toUCountPending

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 2019 · prototype

```
U_STABLE int32_t U_EXPORT2 ucnv_toUCountPending(const UConverter * cnv,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827628"></a>

## ucnv_isFixedWidth

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv.h, строка 2037 · prototype

```
U_STABLE UBool U_EXPORT2 ucnv_isFixedWidth(UConverter * cnv,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827629"></a>

## ucnv_cbFromUWriteBytes

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv_cb.h, строка 88 · prototype

```
U_STABLE void U_EXPORT2 ucnv_cbFromUWriteBytes(UConverterFromUnicodeArgs * args,const char * source,int32_t length,int32_t offsetIndex,UErrorCode * err)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827630"></a>

## ucnv_cbFromUWriteSub

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv_cb.h, строка 108 · prototype

```
U_STABLE void U_EXPORT2 ucnv_cbFromUWriteSub(UConverterFromUnicodeArgs * args,int32_t offsetIndex,UErrorCode * err)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827631"></a>

## ucnv_cbFromUWriteUChars

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv_cb.h, строка 124 · prototype

```
U_STABLE void U_EXPORT2 ucnv_cbFromUWriteUChars(UConverterFromUnicodeArgs * args,const UChar ** source,const UChar * sourceLimit,int32_t offsetIndex,UErrorCode * err)
```

Комментарий исходника

```
ONLY used by fromU callback functions.  
This function will write out the error character(s) to the target UChar buffer.

@param args callback fromUnicode arguments
@param source pointer to pointer to first UChar to write [on exit: 1 after last UChar processed]
@param sourceLimit pointer after last UChar to write
@param offsetIndex the relative offset index from callback which will be set
@param err error status <TT>U_BUFFER_OVERFLOW</TT>
@see ucnv_cbToUWriteSub
@stable ICU 2.0
```

<a id="sym-1827632"></a>

## ucnv_cbToUWriteUChars

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv_cb.h, строка 143 · prototype

```
U_STABLE void U_EXPORT2 ucnv_cbToUWriteUChars(UConverterToUnicodeArgs * args,const UChar * source,int32_t length,int32_t offsetIndex,UErrorCode * err)
```

Комментарий исходника

```
ONLY used by ToU callback functions.
 This function will write out the specified characters to the target 
UChar buffer.

@param args callback toUnicode arguments
@param source source string to write
@param length the length of source string
@param offsetIndex the relative offset index which will be written.
@param err error status <TT>U_BUFFER_OVERFLOW</TT>
@see ucnv_cbToUWriteSub
@stable ICU 2.0
```

<a id="sym-1827633"></a>

## ucnv_cbToUWriteSub

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv_cb.h, строка 159 · prototype

```
U_STABLE void U_EXPORT2 ucnv_cbToUWriteSub(UConverterToUnicodeArgs * args,int32_t offsetIndex,UErrorCode * err)
```

Комментарий исходника

```
ONLY used by ToU  callback functions.  
This function will write out the Unicode substitution character (U+FFFD).

@param args callback fromUnicode arguments
@param offsetIndex the relative offset index from callback.
@param err error status <TT>U_BUFFER_OVERFLOW</TT>
@see ucnv_cbToUWriteUChars
@stable ICU 2.0
```

<a id="sym-1827634"></a>

## UCNV_FROM_U_CALLBACK_STOP

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv_err.h, строка 236 · prototype

```
U_STABLE void U_EXPORT2 UCNV_FROM_U_CALLBACK_STOP(const void * context,UConverterFromUnicodeArgs * fromUArgs,const UChar * codeUnits,int32_t length,UChar32 codePoint,UConverterCallbackReason reason,UErrorCode * err)
```

Комментарий исходника

```
DO NOT CALL THIS FUNCTION DIRECTLY!
This From Unicode callback STOPS at the ILLEGAL_SEQUENCE,
returning the error code back to the caller immediately.

@param context Pointer to the callback's private data
@param fromUArgs Information about the conversion in progress
@param codeUnits Points to 'length' UChars of the concerned Unicode sequence
@param length Size (in bytes) of the concerned codepage sequence
@param codePoint Single UChar32 (UTF-32) containing the concerend Unicode codepoint.
@param reason Defines the reason the callback was invoked
@param err This should always be set to a failure status prior to calling.
@stable ICU 2.0
```

<a id="sym-1827635"></a>

## UCNV_TO_U_CALLBACK_STOP

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv_err.h, строка 260 · prototype

```
U_STABLE void U_EXPORT2 UCNV_TO_U_CALLBACK_STOP(const void * context,UConverterToUnicodeArgs * toUArgs,const char * codeUnits,int32_t length,UConverterCallbackReason reason,UErrorCode * err)
```

Комментарий исходника

```
DO NOT CALL THIS FUNCTION DIRECTLY!
This To Unicode callback STOPS at the ILLEGAL_SEQUENCE,
returning the error code back to the caller immediately.

@param context Pointer to the callback's private data
@param toUArgs Information about the conversion in progress
@param codeUnits Points to 'length' bytes of the concerned codepage sequence
@param length Size (in bytes) of the concerned codepage sequence
@param reason Defines the reason the callback was invoked
@param err This should always be set to a failure status prior to calling.
@stable ICU 2.0
```

<a id="sym-1827636"></a>

## UCNV_FROM_U_CALLBACK_SKIP

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv_err.h, строка 287 · prototype

```
U_STABLE void U_EXPORT2 UCNV_FROM_U_CALLBACK_SKIP(const void * context,UConverterFromUnicodeArgs * fromUArgs,const UChar * codeUnits,int32_t length,UChar32 codePoint,UConverterCallbackReason reason,UErrorCode * err)
```

Комментарий исходника

```
DO NOT CALL THIS FUNCTION DIRECTLY!
This From Unicode callback skips any ILLEGAL_SEQUENCE, or
skips only UNASSINGED_SEQUENCE depending on the context parameter
simply ignoring those characters. 

@param context  The function currently recognizes the callback options:
                UCNV_SKIP_STOP_ON_ILLEGAL: STOPS at the ILLEGAL_SEQUENCE,
                     returning the error code back to the caller immediately.
                NULL: Skips any ILLEGAL_SEQUENCE
@param fromUArgs Information about the conversion in progress
@param codeUnits Points to 'length' UChars of the concerned Unicode sequence
@param length Size (in bytes) of the concerned codepage sequence
@param codePoint Single UChar32 (UTF-32) containing the concerend Unicode codepoint.
@param reason Defines the reason the callback was invoked
@param err Return value will be set to success if the callback was handled,
     otherwise this value will be set to a failure status.
@stable ICU 2.0
```

<a id="sym-1827637"></a>

## UCNV_FROM_U_CALLBACK_SUBSTITUTE

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv_err.h, строка 317 · prototype

```
U_STABLE void U_EXPORT2 UCNV_FROM_U_CALLBACK_SUBSTITUTE(const void * context,UConverterFromUnicodeArgs * fromUArgs,const UChar * codeUnits,int32_t length,UChar32 codePoint,UConverterCallbackReason reason,UErrorCode * err)
```

Комментарий исходника

```
DO NOT CALL THIS FUNCTION DIRECTLY!
This From Unicode callback will Substitute the ILLEGAL SEQUENCE, or 
UNASSIGNED_SEQUENCE depending on context parameter, with the
current substitution string for the converter. This is the default
callback.

@param context The function currently recognizes the callback options:
                UCNV_SUB_STOP_ON_ILLEGAL: STOPS at the ILLEGAL_SEQUENCE,
                     returning the error code back to the caller immediately.
                NULL: Substitutes any ILLEGAL_SEQUENCE
@param fromUArgs Information about the conversion in progress
@param codeUnits Points to 'length' UChars of the concerned Unicode sequence
@param length Size (in bytes) of the concerned codepage sequence
@param codePoint Single UChar32 (UTF-32) containing the concerend Unicode codepoint.
@param reason Defines the reason the callback was invoked
@param err Return value will be set to success if the callback was handled,
     otherwise this value will be set to a failure status.
@see ucnv_setSubstChars
@stable ICU 2.0
```

<a id="sym-1827638"></a>

## UCNV_FROM_U_CALLBACK_ESCAPE

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv_err.h, строка 373 · prototype

```
U_STABLE void U_EXPORT2 UCNV_FROM_U_CALLBACK_ESCAPE(const void * context,UConverterFromUnicodeArgs * fromUArgs,const UChar * codeUnits,int32_t length,UChar32 codePoint,UConverterCallbackReason reason,UErrorCode * err)
```

Комментарий исходника

```
DO NOT CALL THIS FUNCTION DIRECTLY!
This From Unicode callback will Substitute the ILLEGAL SEQUENCE with the
hexadecimal representation of the illegal codepoints

@param context The function currently recognizes the callback options:
       <ul>
       <li>UCNV_ESCAPE_ICU: Substitues the  ILLEGAL SEQUENCE with the hexadecimal 
         representation in the format  %UXXXX, e.g. "%uFFFE%u00AC%uC8FE"). 
         In the Event the converter doesn't support the characters {%,U}[A-F][0-9], 
         it will  substitute  the illegal sequence with the substitution characters.
         Note that  codeUnit(32bit int eg: unit of a surrogate pair) is represented as
         %UD84D%UDC56</li>
       <li>UCNV_ESCAPE_JAVA: Substitues the  ILLEGAL SEQUENCE with the hexadecimal 
         representation in the format  \\uXXXX, e.g. "\\uFFFE\\u00AC\\uC8FE"). 
         In the Event the converter doesn't support the characters {\,u}[A-F][0-9], 
         it will  substitute  the illegal sequence with the substitution characters.
         Note that  codeUnit(32bit int eg: unit of a surrogate pair) is represented as
         \\uD84D\\uDC56</li>
       <li>UCNV_ESCAPE_C: Substitues the  ILLEGAL SEQUENCE with the hexadecimal 
         representation in the format  \\uXXXX, e.g. "\\uFFFE\\u00AC\\uC8FE"). 
         In the Event the converter doesn't support the characters {\,u,U}[A-F][0-9], 
         it will  substitute  the illegal sequence with the substitution characters.
         Note that  codeUnit(32bit int eg: unit of a surrogate pair) is represented as
         \\U00023456</li>
       <li>UCNV_ESCAPE_XML_DEC: Substitues the  ILLEGAL SEQUENCE with the decimal 
         representation in the format \htmlonly&amp;#DDDDDDDD;, e.g. "&amp;#65534;&amp;#172;&amp;#51454;")\endhtmlonly. 
         In the Event the converter doesn't support the characters {&amp;,#}[0-9], 
         it will  substitute  the illegal sequence with the substitution characters.
         Note that  codeUnit(32bit int eg: unit of a surrogate pair) is represented as
         &amp;#144470; and Zero padding is ignored.</li>
       <li>UCNV_ESCAPE_XML_HEX:Substitues the  ILLEGAL SEQUENCE with the decimal 
         representation in the format \htmlonly&amp;#xXXXX; e.g. "&amp;#xFFFE;&amp;#x00AC;&amp;#xC8FE;")\endhtmlonly. 
         In the Event the converter doesn't support the characters {&,#,x}[0-9], 
         it will  substitute  the illegal sequence with the substitution characters.
         Note that  codeUnit(32bit int eg: unit of a surrogate pair) is represented as
         \htmlonly&amp;#x23456;\endhtmlonly</li>
       </ul>
@param fromUArgs Information about the conversion in progress
@param codeUnits Points to 'length' UChars of the concerned Unicode sequence
@param length Size (in bytes) of the concerned codepage sequence
@param codePoint Single UChar32 (UTF-32) containing the concerend Unicode codepoint.
@param reason Defines the reason the callback was invoked
@param err Return value will be set to success if the callback was handled,
     otherwise this value will be set to a failure status.
@stable ICU 2.0
```

<a id="sym-1827639"></a>

## UCNV_TO_U_CALLBACK_SKIP

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv_err.h, строка 401 · prototype

```
U_STABLE void U_EXPORT2 UCNV_TO_U_CALLBACK_SKIP(const void * context,UConverterToUnicodeArgs * toUArgs,const char * codeUnits,int32_t length,UConverterCallbackReason reason,UErrorCode * err)
```

Комментарий исходника

```
DO NOT CALL THIS FUNCTION DIRECTLY!
This To Unicode callback skips any ILLEGAL_SEQUENCE, or
skips only UNASSINGED_SEQUENCE depending on the context parameter
simply ignoring those characters. 

@param context  The function currently recognizes the callback options:
                UCNV_SKIP_STOP_ON_ILLEGAL: STOPS at the ILLEGAL_SEQUENCE,
                     returning the error code back to the caller immediately.
                NULL: Skips any ILLEGAL_SEQUENCE
@param toUArgs Information about the conversion in progress
@param codeUnits Points to 'length' bytes of the concerned codepage sequence
@param length Size (in bytes) of the concerned codepage sequence
@param reason Defines the reason the callback was invoked
@param err Return value will be set to success if the callback was handled,
     otherwise this value will be set to a failure status.
@stable ICU 2.0
```

<a id="sym-1827640"></a>

## UCNV_TO_U_CALLBACK_SUBSTITUTE

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv_err.h, строка 427 · prototype

```
U_STABLE void U_EXPORT2 UCNV_TO_U_CALLBACK_SUBSTITUTE(const void * context,UConverterToUnicodeArgs * toUArgs,const char * codeUnits,int32_t length,UConverterCallbackReason reason,UErrorCode * err)
```

Комментарий исходника

```
DO NOT CALL THIS FUNCTION DIRECTLY!
This To Unicode callback will Substitute the ILLEGAL SEQUENCE,or 
UNASSIGNED_SEQUENCE depending on context parameter,  with the
Unicode substitution character, U+FFFD.

@param context  The function currently recognizes the callback options:
                UCNV_SUB_STOP_ON_ILLEGAL: STOPS at the ILLEGAL_SEQUENCE,
                     returning the error code back to the caller immediately.
                NULL: Substitutes any ILLEGAL_SEQUENCE
@param toUArgs Information about the conversion in progress
@param codeUnits Points to 'length' bytes of the concerned codepage sequence
@param length Size (in bytes) of the concerned codepage sequence
@param reason Defines the reason the callback was invoked
@param err Return value will be set to success if the callback was handled,
     otherwise this value will be set to a failure status.
@stable ICU 2.0
```

<a id="sym-1827641"></a>

## UCNV_TO_U_CALLBACK_ESCAPE

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnv_err.h, строка 453 · prototype

```
U_STABLE void U_EXPORT2 UCNV_TO_U_CALLBACK_ESCAPE(const void * context,UConverterToUnicodeArgs * toUArgs,const char * codeUnits,int32_t length,UConverterCallbackReason reason,UErrorCode * err)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827642"></a>

## ucnvsel_open

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnvsel.h, строка 76 · prototype

```
U_STABLE UConverterSelector * U_EXPORT2 ucnvsel_open(const char * const * converterList,int32_t converterListSize,const USet * excludedCodePoints,const UConverterUnicodeSet whichSet,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827643"></a>

## ucnvsel_close

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnvsel.h, строка 94 · prototype

```
U_STABLE void U_EXPORT2 ucnvsel_close(UConverterSelector * sel)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827644"></a>

## U_DEFINE_LOCAL_OPEN_POINTER

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnvsel.h, строка 109 · prototype

```
U_NAMESPACE_BEGIN U_DEFINE_LOCAL_OPEN_POINTER(LocalUConverterSelectorPointer,UConverterSelector,ucnvsel_close)
```

[Одноимённые определения макроса](macros.md#macro-2015)

Комментарий исходника

```
\class LocalUConverterSelectorPointer
"Smart pointer" class, closes a UConverterSelector via ucnvsel_close().
For most methods see the LocalPointerBase base class.

@see LocalPointerBase
@see LocalPointer
@stable ICU 4.4
```

<a id="sym-1827645"></a>

## ucnvsel_openFromSerialized

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnvsel.h, строка 131 · prototype

```
U_NAMESPACE_END U_STABLE UConverterSelector * U_EXPORT2 ucnvsel_openFromSerialized(const void * buffer,int32_t length,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827646"></a>

## ucnvsel_serialize

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnvsel.h, строка 148 · prototype

```
U_STABLE int32_t U_EXPORT2 ucnvsel_serialize(const UConverterSelector * sel,void * buffer,int32_t bufferCapacity,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827647"></a>

## ucnvsel_selectForString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnvsel.h, строка 166 · prototype

```
U_STABLE UEnumeration * U_EXPORT2 ucnvsel_selectForString(const UConverterSelector * sel,const UChar * s,int32_t length,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827648"></a>

## ucnvsel_selectForUTF8

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucnvsel.h, строка 184 · prototype

```
U_STABLE UEnumeration * U_EXPORT2 ucnvsel_selectForUTF8(const UConverterSelector * sel,const char * s,int32_t length,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827649"></a>

## ucol_open

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucol.h, строка 400 · prototype

```
U_STABLE UCollator * U_EXPORT2 ucol_open(const char * loc,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827650"></a>

## ucol_openRules

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucol.h, строка 428 · prototype

```
U_STABLE UCollator * U_EXPORT2 ucol_openRules(const UChar * rules,int32_t rulesLength,UColAttributeValue normalizationMode,UCollationStrength strength,UParseError * parseError,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827651"></a>

## ucol_openFromShortString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucol.h, строка 470 · prototype

```
U_DEPRECATED UCollator * U_EXPORT2 ucol_openFromShortString(const char * definition,UBool forceDefaults,UParseError * parseError,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827652"></a>

## ucol_getContractions

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucol.h, строка 491 · prototype

```
U_DEPRECATED int32_t U_EXPORT2 ucol_getContractions(const UCollator * coll,USet * conts,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827653"></a>

## ucol_getContractionsAndExpansions

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucol.h, строка 508 · prototype

```
U_STABLE void U_EXPORT2 ucol_getContractionsAndExpansions(const UCollator * coll,USet * contractions,USet * expansions,UBool addPrefixes,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827654"></a>

## ucol_close

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucol.h, строка 523 · prototype

```
U_STABLE void U_EXPORT2 ucol_close(UCollator * coll)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827655"></a>

## U_DEFINE_LOCAL_OPEN_POINTER

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucol.h, строка 538 · prototype

```
U_NAMESPACE_BEGIN U_DEFINE_LOCAL_OPEN_POINTER(LocalUCollatorPointer,UCollator,ucol_close)
```

[Одноимённые определения макроса](macros.md#macro-2015)

Комментарий исходника

```
\class LocalUCollatorPointer
"Smart pointer" class, closes a UCollator via ucol_close().
For most methods see the LocalPointerBase base class.

@see LocalPointerBase
@see LocalPointer
@stable ICU 4.4
```

<a id="sym-1827656"></a>

## ucol_strcoll

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucol.h, строка 560 · prototype

```
U_NAMESPACE_END U_STABLE UCollationResult U_EXPORT2 ucol_strcoll(const UCollator * coll,const UChar * source,int32_t sourceLength,const UChar * target,int32_t targetLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827657"></a>

## ucol_strcollUTF8

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucol.h, строка 585 · prototype

```
U_STABLE UCollationResult U_EXPORT2 ucol_strcollUTF8(const UCollator * coll,const char * source,int32_t sourceLength,const char * target,int32_t targetLength,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827658"></a>

## ucol_greater

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucol.h, строка 608 · prototype

```
U_STABLE UBool U_EXPORT2 ucol_greater(const UCollator * coll,const UChar * source,int32_t sourceLength,const UChar * target,int32_t targetLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827659"></a>

## ucol_greaterOrEqual

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucol.h, строка 627 · prototype

```
U_STABLE UBool U_EXPORT2 ucol_greaterOrEqual(const UCollator * coll,const UChar * source,int32_t sourceLength,const UChar * target,int32_t targetLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827660"></a>

## ucol_equal

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucol.h, строка 646 · prototype

```
U_STABLE UBool U_EXPORT2 ucol_equal(const UCollator * coll,const UChar * source,int32_t sourceLength,const UChar * target,int32_t targetLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827661"></a>

## ucol_strcollIter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucol.h, строка 663 · prototype

```
U_STABLE UCollationResult U_EXPORT2 ucol_strcollIter(const UCollator * coll,UCharIterator * sIter,UCharIterator * tIter,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827662"></a>

## ucol_getStrength

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucol.h, строка 678 · prototype

```
U_STABLE UCollationStrength U_EXPORT2 ucol_getStrength(const UCollator * coll)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827663"></a>

## ucol_setStrength

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucol.h, строка 690 · prototype

```
U_STABLE void U_EXPORT2 ucol_setStrength(UCollator * coll,UCollationStrength strength)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827664"></a>

## ucol_getReorderCodes

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucol.h, строка 710 · prototype

```
U_STABLE int32_t U_EXPORT2 ucol_getReorderCodes(const UCollator * coll,int32_t * dest,int32_t destCapacity,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827665"></a>

## ucol_setReorderCodes

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucol.h, строка 755 · prototype

```
U_STABLE void U_EXPORT2 ucol_setReorderCodes(UCollator * coll,const int32_t * reorderCodes,int32_t reorderCodesLength,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827666"></a>

## ucol_getEquivalentReorderCodes

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucol.h, строка 780 · prototype

```
U_STABLE int32_t U_EXPORT2 ucol_getEquivalentReorderCodes(int32_t reorderCode,int32_t * dest,int32_t destCapacity,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827667"></a>

## ucol_getDisplayName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucol.h, строка 798 · prototype

```
U_STABLE int32_t U_EXPORT2 ucol_getDisplayName(const char * objLoc,const char * dispLoc,UChar * result,int32_t resultLength,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827668"></a>

## ucol_getAvailable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucol.h, строка 814 · prototype

```
U_STABLE const char * U_EXPORT2 ucol_getAvailable(int32_t localeIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827669"></a>

## ucol_countAvailable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucol.h, строка 825 · prototype

```
U_STABLE int32_t U_EXPORT2 ucol_countAvailable(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827670"></a>

## ucol_openAvailableLocales

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucol.h, строка 837 · prototype

```
U_STABLE UEnumeration * U_EXPORT2 ucol_openAvailableLocales(UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827671"></a>

## ucol_getKeywords

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucol.h, строка 850 · prototype

```
U_STABLE UEnumeration * U_EXPORT2 ucol_getKeywords(UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827672"></a>

## ucol_getKeywordValues

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucol.h, строка 864 · prototype

```
U_STABLE UEnumeration * U_EXPORT2 ucol_getKeywordValues(const char * keyword,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827673"></a>

## ucol_getKeywordValuesForLocale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucol.h, строка 883 · prototype

```
U_STABLE UEnumeration * U_EXPORT2 ucol_getKeywordValuesForLocale(const char * key,const char * locale,UBool commonlyUsed,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827674"></a>

## ucol_getFunctionalEquivalent

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucol.h, строка 920 · prototype

```
U_STABLE int32_t U_EXPORT2 ucol_getFunctionalEquivalent(char * result,int32_t resultCapacity,const char * keyword,const char * locale,UBool * isAvailable,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827675"></a>

## ucol_getRules

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucol.h, строка 933 · prototype

```
U_STABLE const UChar * U_EXPORT2 ucol_getRules(const UCollator * coll,int32_t * length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827676"></a>

## ucol_getShortDefinitionString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucol.h, строка 958 · prototype

```
U_DEPRECATED int32_t U_EXPORT2 ucol_getShortDefinitionString(const UCollator * coll,const char * locale,char * buffer,int32_t capacity,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827677"></a>

## ucol_normalizeShortDefinitionString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucol.h, строка 985 · prototype

```
U_DEPRECATED int32_t U_EXPORT2 ucol_normalizeShortDefinitionString(const char * source,char * destination,int32_t capacity,UParseError * parseError,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827678"></a>

## ucol_getSortKey

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucol.h, строка 1016 · prototype

```
U_STABLE int32_t U_EXPORT2 ucol_getSortKey(const UCollator * coll,const UChar * source,int32_t sourceLength,uint8_t * result,int32_t resultLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827679"></a>

## ucol_nextSortKeyPart

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucol.h, строка 1044 · prototype

```
U_STABLE int32_t U_EXPORT2 ucol_nextSortKeyPart(const UCollator * coll,UCharIterator * iter,uint32_t state[2],uint8_t * dest,int32_t count,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827680"></a>

## ucol_getBound

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucol.h, строка 1111 · prototype

```
U_STABLE int32_t U_EXPORT2 ucol_getBound(const uint8_t * source,int32_t sourceLength,UColBoundMode boundType,uint32_t noOfLevels,uint8_t * result,int32_t resultLength,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827681"></a>

## ucol_getVersion

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucol.h, строка 1128 · prototype

```
U_STABLE void U_EXPORT2 ucol_getVersion(const UCollator * coll,UVersionInfo info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827682"></a>

## ucol_getUCAVersion

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucol.h, строка 1138 · prototype

```
U_STABLE void U_EXPORT2 ucol_getUCAVersion(const UCollator * coll,UVersionInfo info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827683"></a>

## ucol_mergeSortkeys

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucol.h, строка 1188 · prototype

```
U_STABLE int32_t U_EXPORT2 ucol_mergeSortkeys(const uint8_t * src1,int32_t src1Length,const uint8_t * src2,int32_t src2Length,uint8_t * dest,int32_t destCapacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827684"></a>

## ucol_setAttribute

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucol.h, строка 1204 · prototype

```
U_STABLE void U_EXPORT2 ucol_setAttribute(UCollator * coll,UColAttribute attr,UColAttributeValue value,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827685"></a>

## ucol_getAttribute

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucol.h, строка 1218 · prototype

```
U_STABLE UColAttributeValue U_EXPORT2 ucol_getAttribute(const UCollator * coll,UColAttribute attr,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827686"></a>

## ucol_setMaxVariable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucol.h, строка 1237 · prototype

```
U_STABLE void U_EXPORT2 ucol_setMaxVariable(UCollator * coll,UColReorderCode group,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827687"></a>

## ucol_getMaxVariable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucol.h, строка 1247 · prototype

```
U_STABLE UColReorderCode U_EXPORT2 ucol_getMaxVariable(const UCollator * coll)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827688"></a>

## ucol_setVariableTop

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucol.h, строка 1271 · prototype

```
U_DEPRECATED uint32_t U_EXPORT2 ucol_setVariableTop(UCollator * coll,const UChar * varTop,int32_t len,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827689"></a>

## ucol_getVariableTop

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucol.h, строка 1287 · prototype

```
U_STABLE uint32_t U_EXPORT2 ucol_getVariableTop(const UCollator * coll,UErrorCode * status)
```

Комментарий исходника

```
Gets the variable top value of a Collator. 
@param coll collator which variable top needs to be retrieved
@param status error code (not changed by function). If error code is set, 
              the return value is undefined.
@return the variable top primary weight
@see ucol_getMaxVariable
@see ucol_setVariableTop
@see ucol_restoreVariableTop
@stable ICU 2.0
```

<a id="sym-1827690"></a>

## ucol_restoreVariableTop

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucol.h, строка 1305 · prototype

```
U_DEPRECATED void U_EXPORT2 ucol_restoreVariableTop(UCollator * coll,const uint32_t varTop,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827691"></a>

## ucol_safeClone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucol.h, строка 1332 · prototype

```
U_STABLE UCollator * U_EXPORT2 ucol_safeClone(const UCollator * coll,void * stackBuffer,int32_t * pBufferSize,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827692"></a>

## ucol_getRulesEx

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucol.h, строка 1362 · prototype

```
U_STABLE int32_t U_EXPORT2 ucol_getRulesEx(const UCollator * coll,UColRuleOption delta,UChar * buffer,int32_t bufferLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827693"></a>

## ucol_getLocale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucol.h, строка 1380 · prototype

```
U_DEPRECATED const char * U_EXPORT2 ucol_getLocale(const UCollator * coll,ULocDataLocaleType type,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827694"></a>

## ucol_getLocaleByType

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucol.h, строка 1398 · prototype

```
U_STABLE const char * U_EXPORT2 ucol_getLocaleByType(const UCollator * coll,ULocDataLocaleType type,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827695"></a>

## ucol_getTailoredSet

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucol.h, строка 1411 · prototype

```
U_STABLE USet * U_EXPORT2 ucol_getTailoredSet(const UCollator * coll,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827696"></a>

## ucol_getUnsafeSet

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucol.h, строка 1426 · prototype

```
U_INTERNAL int32_t U_EXPORT2 ucol_getUnsafeSet(const UCollator * coll,USet * unsafe,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827697"></a>

## ucol_prepareShortStringOpen

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucol.h, строка 1451 · prototype

```
U_INTERNAL void U_EXPORT2 ucol_prepareShortStringOpen(const char * definition,UBool forceDefaults,UParseError * parseError,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827698"></a>

## ucol_cloneBinary

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucol.h, строка 1469 · prototype

```
U_STABLE int32_t U_EXPORT2 ucol_cloneBinary(const UCollator * coll,uint8_t * buffer,int32_t capacity,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827699"></a>

## ucol_openBinary

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucol.h, строка 1491 · prototype

```
U_STABLE UCollator * U_EXPORT2 ucol_openBinary(const uint8_t * bin,int32_t length,const UCollator * base,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827700"></a>

## ucol_openElements

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucoleitr.h, строка 113 · prototype

```
U_STABLE UCollationElements * U_EXPORT2 ucol_openElements(const UCollator * coll,const UChar * text,int32_t textLength,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827701"></a>

## ucol_keyHashCode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucoleitr.h, строка 127 · prototype

```
U_STABLE int32_t U_EXPORT2 ucol_keyHashCode(const uint8_t * key,int32_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827702"></a>

## ucol_closeElements

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucoleitr.h, строка 136 · prototype

```
U_STABLE void U_EXPORT2 ucol_closeElements(UCollationElements * elems)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827703"></a>

## ucol_reset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucoleitr.h, строка 148 · prototype

```
U_STABLE void U_EXPORT2 ucol_reset(UCollationElements * elems)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827704"></a>

## ucol_next

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucoleitr.h, строка 160 · prototype

```
U_STABLE int32_t U_EXPORT2 ucol_next(UCollationElements * elems,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827705"></a>

## ucol_previous

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucoleitr.h, строка 176 · prototype

```
U_STABLE int32_t U_EXPORT2 ucol_previous(UCollationElements * elems,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827706"></a>

## ucol_getMaxExpansion

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucoleitr.h, строка 190 · prototype

```
U_STABLE int32_t U_EXPORT2 ucol_getMaxExpansion(const UCollationElements * elems,int32_t order)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827707"></a>

## ucol_setText

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucoleitr.h, строка 205 · prototype

```
U_STABLE void U_EXPORT2 ucol_setText(UCollationElements * elems,const UChar * text,int32_t textLength,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827708"></a>

## ucol_getOffset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucoleitr.h, строка 220 · prototype

```
U_STABLE int32_t U_EXPORT2 ucol_getOffset(const UCollationElements * elems)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827709"></a>

## ucol_setOffset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucoleitr.h, строка 235 · prototype

```
U_STABLE void U_EXPORT2 ucol_setOffset(UCollationElements * elems,int32_t offset,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827710"></a>

## ucol_primaryOrder

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucoleitr.h, строка 246 · prototype

```
U_STABLE int32_t U_EXPORT2 ucol_primaryOrder(int32_t order)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827711"></a>

## ucol_secondaryOrder

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucoleitr.h, строка 255 · prototype

```
U_STABLE int32_t U_EXPORT2 ucol_secondaryOrder(int32_t order)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827712"></a>

## ucol_tertiaryOrder

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucoleitr.h, строка 264 · prototype

```
U_STABLE int32_t U_EXPORT2 ucol_tertiaryOrder(int32_t order)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827713"></a>

## ucpmap_get

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucpmap.h, строка 99 · prototype

```
U_CAPI uint32_t U_EXPORT2 ucpmap_get(const UCPMap * map,UChar32 c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827714"></a>

## ucpmap_getRange

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucpmap.h, строка 155 · prototype

```
U_CAPI UChar32 U_EXPORT2 ucpmap_getRange(const UCPMap * map,UChar32 start,UCPMapRangeOption option,uint32_t surrogateValue,UCPMapValueFilter * filter,const void * context,uint32_t * pValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827715"></a>

## ucptrie_openFromBinary

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucptrie.h, строка 206 · prototype

```
U_CAPI UCPTrie * U_EXPORT2 ucptrie_openFromBinary(UCPTrieType type,UCPTrieValueWidth valueWidth,const void * data,int32_t length,int32_t * pActualLength,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827716"></a>

## ucptrie_close

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucptrie.h, строка 217 · prototype

```
U_CAPI void U_EXPORT2 ucptrie_close(UCPTrie * trie)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827717"></a>

## U_DEFINE_LOCAL_OPEN_POINTER

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucptrie.h, строка 232 · prototype

```
U_NAMESPACE_BEGIN U_DEFINE_LOCAL_OPEN_POINTER(LocalUCPTriePointer,UCPTrie,ucptrie_close)
```

[Одноимённые определения макроса](macros.md#macro-2015)

Комментарий исходника

```
\class LocalUCPTriePointer
"Smart pointer" class, closes a UCPTrie via ucptrie_close().
For most methods see the LocalPointerBase base class.

@see LocalPointerBase
@see LocalPointer
@draft ICU 63
```

<a id="sym-1827718"></a>

## ucptrie_getType

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucptrie.h, строка 248 · prototype

```
U_NAMESPACE_END U_CAPI UCPTrieType U_EXPORT2 ucptrie_getType(const UCPTrie * trie)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827719"></a>

## ucptrie_getValueWidth

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucptrie.h, строка 260 · prototype

```
U_CAPI UCPTrieValueWidth U_EXPORT2 ucptrie_getValueWidth(const UCPTrie * trie)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827720"></a>

## ucptrie_get

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucptrie.h, строка 277 · prototype

```
U_CAPI uint32_t U_EXPORT2 ucptrie_get(const UCPTrie * trie,UChar32 c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827721"></a>

## ucptrie_getRange

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucptrie.h, строка 316 · prototype

```
U_CAPI UChar32 U_EXPORT2 ucptrie_getRange(const UCPTrie * trie,UChar32 start,UCPMapRangeOption option,uint32_t surrogateValue,UCPMapValueFilter * filter,const void * context,uint32_t * pValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827722"></a>

## ucptrie_toBinary

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucptrie.h, строка 336 · prototype

```
U_CAPI int32_t U_EXPORT2 ucptrie_toBinary(const UCPTrie * trie,void * data,int32_t capacity,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827723"></a>

## ucptrie_internalSmallIndex

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucptrie.h, строка 605 · prototype

```
U_INTERNAL int32_t U_EXPORT2 ucptrie_internalSmallIndex(const UCPTrie * trie,UChar32 c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827724"></a>

## ucptrie_internalSmallU8Index

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucptrie.h, строка 609 · prototype

```
U_INTERNAL int32_t U_EXPORT2 ucptrie_internalSmallU8Index(const UCPTrie * trie,int32_t lt1,uint8_t t2,uint8_t t3)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827725"></a>

## ucptrie_internalU8PrevIndex

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucptrie.h, строка 617 · prototype

```
U_INTERNAL int32_t U_EXPORT2 ucptrie_internalU8PrevIndex(const UCPTrie * trie,UChar32 c,const uint8_t * start,const uint8_t * src)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827726"></a>

## ucsdet_open

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucsdet.h, строка 79 · prototype

```
U_STABLE UCharsetDetector * U_EXPORT2 ucsdet_open(UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827727"></a>

## ucsdet_close

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucsdet.h, строка 91 · prototype

```
U_STABLE void U_EXPORT2 ucsdet_close(UCharsetDetector * ucsd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827728"></a>

## U_DEFINE_LOCAL_OPEN_POINTER

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucsdet.h, строка 106 · prototype

```
U_NAMESPACE_BEGIN U_DEFINE_LOCAL_OPEN_POINTER(LocalUCharsetDetectorPointer,UCharsetDetector,ucsdet_close)
```

[Одноимённые определения макроса](macros.md#macro-2015)

Комментарий исходника

```
\class LocalUCharsetDetectorPointer
"Smart pointer" class, closes a UCharsetDetector via ucsdet_close().
For most methods see the LocalPointerBase base class.

@see LocalPointerBase
@see LocalPointer
@stable ICU 4.4
```

<a id="sym-1827729"></a>

## ucsdet_setText

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucsdet.h, строка 128 · prototype

```
U_NAMESPACE_END U_STABLE void U_EXPORT2 ucsdet_setText(UCharsetDetector * ucsd,const char * textIn,int32_t len,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827730"></a>

## ucsdet_setDeclaredEncoding

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucsdet.h, строка 150 · prototype

```
U_STABLE void U_EXPORT2 ucsdet_setDeclaredEncoding(UCharsetDetector * ucsd,const char * encoding,int32_t length,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827731"></a>

## ucsdet_detect

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucsdet.h, строка 179 · prototype

```
U_STABLE const UCharsetMatch * U_EXPORT2 ucsdet_detect(UCharsetDetector * ucsd,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827732"></a>

## ucsdet_detectAll

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucsdet.h, строка 213 · prototype

```
U_STABLE const UCharsetMatch ** U_EXPORT2 ucsdet_detectAll(UCharsetDetector * ucsd,int32_t * matchesFound,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827733"></a>

## ucsdet_getName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucsdet.h, строка 233 · prototype

```
U_STABLE const char * U_EXPORT2 ucsdet_getName(const UCharsetMatch * ucsm,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827734"></a>

## ucsdet_getConfidence

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucsdet.h, строка 259 · prototype

```
U_STABLE int32_t U_EXPORT2 ucsdet_getConfidence(const UCharsetMatch * ucsm,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827735"></a>

## ucsdet_getLanguage

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucsdet.h, строка 291 · prototype

```
U_STABLE const char * U_EXPORT2 ucsdet_getLanguage(const UCharsetMatch * ucsm,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827736"></a>

## ucsdet_getUChars

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucsdet.h, строка 317 · prototype

```
U_STABLE int32_t U_EXPORT2 ucsdet_getUChars(const UCharsetMatch * ucsm,UChar * buf,int32_t cap,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827737"></a>

## ucsdet_getAllDetectableCharsets

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucsdet.h, строка 351 · prototype

```
U_STABLE UEnumeration * U_EXPORT2 ucsdet_getAllDetectableCharsets(const UCharsetDetector * ucsd,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827738"></a>

## ucsdet_isInputFilterEnabled

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucsdet.h, строка 365 · prototype

```
U_STABLE UBool U_EXPORT2 ucsdet_isInputFilterEnabled(const UCharsetDetector * ucsd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827739"></a>

## ucsdet_enableInputFilter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucsdet.h, строка 380 · prototype

```
U_STABLE UBool U_EXPORT2 ucsdet_enableInputFilter(UCharsetDetector * ucsd,UBool filter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827740"></a>

## ucsdet_getDetectableCharsets

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucsdet.h, строка 397 · prototype

```
U_INTERNAL UEnumeration * U_EXPORT2 ucsdet_getDetectableCharsets(const UCharsetDetector * ucsd,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827741"></a>

## ucsdet_setDetectableCharset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucsdet.h, строка 413 · prototype

```
U_INTERNAL void U_EXPORT2 ucsdet_setDetectableCharset(UCharsetDetector * ucsd,const char * encoding,UBool enabled,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827742"></a>

## ucurr_forLocale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucurr.h, строка 82 · prototype

```
U_STABLE int32_t U_EXPORT2 ucurr_forLocale(const char * locale,UChar * buff,int32_t buffCapacity,UErrorCode * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827743"></a>

## ucurr_register

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucurr.h, строка 137 · prototype

```
U_STABLE UCurrRegistryKey U_EXPORT2 ucurr_register(const UChar * isoCode,const char * locale,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827744"></a>

## ucurr_unregister

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucurr.h, строка 152 · prototype

```
U_STABLE UBool U_EXPORT2 ucurr_unregister(UCurrRegistryKey key,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827745"></a>

## ucurr_getName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucurr.h, строка 173 · prototype

```
U_STABLE const UChar * U_EXPORT2 ucurr_getName(const UChar * currency,const char * locale,UCurrNameStyle nameStyle,UBool * isChoiceFormat,int32_t * len,UErrorCode * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827746"></a>

## ucurr_getPluralName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucurr.h, строка 197 · prototype

```
U_STABLE const UChar * U_EXPORT2 ucurr_getPluralName(const UChar * currency,const char * locale,UBool * isChoiceFormat,const char * pluralCount,int32_t * len,UErrorCode * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827747"></a>

## ucurr_getDefaultFractionDigits

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucurr.h, строка 222 · prototype

```
U_STABLE int32_t U_EXPORT2 ucurr_getDefaultFractionDigits(const UChar * currency,UErrorCode * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827748"></a>

## ucurr_getDefaultFractionDigitsForUsage

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucurr.h, строка 243 · prototype

```
U_STABLE int32_t U_EXPORT2 ucurr_getDefaultFractionDigitsForUsage(const UChar * currency,const UCurrencyUsage usage,UErrorCode * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827749"></a>

## ucurr_getRoundingIncrement

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucurr.h, строка 258 · prototype

```
U_STABLE double U_EXPORT2 ucurr_getRoundingIncrement(const UChar * currency,UErrorCode * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827750"></a>

## ucurr_getRoundingIncrementForUsage

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucurr.h, строка 272 · prototype

```
U_STABLE double U_EXPORT2 ucurr_getRoundingIncrementForUsage(const UChar * currency,const UCurrencyUsage usage,UErrorCode * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827751"></a>

## ucurr_openISOCurrencies

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucurr.h, строка 329 · prototype

```
U_STABLE UEnumeration * U_EXPORT2 ucurr_openISOCurrencies(uint32_t currType,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827752"></a>

## ucurr_isAvailable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucurr.h, строка 358 · prototype

```
U_STABLE UBool U_EXPORT2 ucurr_isAvailable(const UChar * isoCode,UDate from,UDate to,UErrorCode * errorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827753"></a>

## ucurr_countCurrencies

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucurr.h, строка 378 · prototype

```
U_STABLE int32_t U_EXPORT2 ucurr_countCurrencies(const char * locale,UDate date,UErrorCode * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827754"></a>

## ucurr_forLocaleAndDate

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucurr.h, строка 402 · prototype

```
U_STABLE int32_t U_EXPORT2 ucurr_forLocaleAndDate(const char * locale,UDate date,int32_t index,UChar * buff,int32_t buffCapacity,UErrorCode * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827755"></a>

## ucurr_getKeywordValuesForLocale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucurr.h, строка 426 · prototype

```
U_STABLE UEnumeration * U_EXPORT2 ucurr_getKeywordValuesForLocale(const char * key,const char * locale,UBool commonlyUsed,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827756"></a>

## ucurr_getNumericCode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ucurr.h, строка 441 · prototype

```
U_STABLE int32_t U_EXPORT2 ucurr_getNumericCode(const UChar * currency)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827757"></a>

## udat_toCalendarDateField

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udat.h, строка 842 · prototype

```
U_CAPI UCalendarDateFields U_EXPORT2 udat_toCalendarDateField(UDateFormatField field)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827758"></a>

## udat_open

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udat.h, строка 874 · prototype

```
U_CAPI UDateFormat * U_EXPORT2 udat_open(UDateFormatStyle timeStyle,UDateFormatStyle dateStyle,const char * locale,const UChar * tzID,int32_t tzIDLength,const UChar * pattern,int32_t patternLength,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827759"></a>

## udat_close

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udat.h, строка 891 · prototype

```
U_CAPI void U_EXPORT2 udat_close(UDateFormat * format)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827760"></a>

## udat_getBooleanAttribute

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udat.h, строка 944 · prototype

```
U_CAPI UBool U_EXPORT2 udat_getBooleanAttribute(const UDateFormat * fmt,UDateFormatBooleanAttribute attr,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827761"></a>

## udat_setBooleanAttribute

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udat.h, строка 957 · prototype

```
U_CAPI void U_EXPORT2 udat_setBooleanAttribute(UDateFormat * fmt,UDateFormatBooleanAttribute attr,UBool newValue,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827762"></a>

## U_DEFINE_LOCAL_OPEN_POINTER

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udat.h, строка 974 · prototype

```
U_NAMESPACE_BEGIN U_DEFINE_LOCAL_OPEN_POINTER(LocalUDateFormatPointer,UDateFormat,udat_close)
```

[Одноимённые определения макроса](macros.md#macro-2015)

Комментарий исходника

```
\class LocalUDateFormatPointer
"Smart pointer" class, closes a UDateFormat via udat_close().
For most methods see the LocalPointerBase base class.

@see LocalPointerBase
@see LocalPointer
@stable ICU 4.4
```

<a id="sym-1827763"></a>

## udat_clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udat.h, строка 989 · prototype

```
U_NAMESPACE_END U_CAPI UDateFormat * U_EXPORT2 udat_clone(const UDateFormat * fmt,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827764"></a>

## udat_format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udat.h, строка 1011 · prototype

```
U_CAPI int32_t U_EXPORT2 udat_format(const UDateFormat * format,UDate dateToFormat,UChar * result,int32_t resultLength,UFieldPosition * position,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827765"></a>

## udat_formatCalendar

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udat.h, строка 1041 · prototype

```
U_CAPI int32_t U_EXPORT2 udat_formatCalendar(const UDateFormat * format,UCalendar * calendar,UChar * result,int32_t capacity,UFieldPosition * position,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827766"></a>

## udat_formatForFields

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udat.h, строка 1076 · prototype

```
U_CAPI int32_t U_EXPORT2 udat_formatForFields(const UDateFormat * format,UDate dateToFormat,UChar * result,int32_t resultLength,UFieldPositionIterator * fpositer,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827767"></a>

## udat_formatCalendarForFields

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udat.h, строка 1114 · prototype

```
U_CAPI int32_t U_EXPORT2 udat_formatCalendarForFields(const UDateFormat * format,UCalendar * calendar,UChar * result,int32_t capacity,UFieldPositionIterator * fpositer,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827768"></a>

## udat_parse

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udat.h, строка 1148 · prototype

```
U_CAPI UDate U_EXPORT2 udat_parse(const UDateFormat * format,const UChar * text,int32_t textLength,int32_t * parsePos,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827769"></a>

## udat_parseCalendar

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udat.h, строка 1176 · prototype

```
U_CAPI void U_EXPORT2 udat_parseCalendar(const UDateFormat * format,UCalendar * calendar,const UChar * text,int32_t textLength,int32_t * parsePos,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827770"></a>

## udat_isLenient

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udat.h, строка 1193 · prototype

```
U_CAPI UBool U_EXPORT2 udat_isLenient(const UDateFormat * fmt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827771"></a>

## udat_setLenient

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udat.h, строка 1205 · prototype

```
U_CAPI void U_EXPORT2 udat_setLenient(UDateFormat * fmt,UBool isLenient)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827772"></a>

## udat_getCalendar

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udat.h, строка 1218 · prototype

```
U_CAPI const UCalendar * U_EXPORT2 udat_getCalendar(const UDateFormat * fmt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827773"></a>

## udat_setCalendar

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udat.h, строка 1230 · prototype

```
U_CAPI void U_EXPORT2 udat_setCalendar(UDateFormat * fmt,const UCalendar * calendarToSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827774"></a>

## udat_getNumberFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udat.h, строка 1243 · prototype

```
U_CAPI const UNumberFormat * U_EXPORT2 udat_getNumberFormat(const UDateFormat * fmt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827775"></a>

## udat_getNumberFormatForField

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udat.h, строка 1255 · prototype

```
U_CAPI const UNumberFormat * U_EXPORT2 udat_getNumberFormatForField(const UDateFormat * fmt,UChar field)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827776"></a>

## udat_adoptNumberFormatForFields

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udat.h, строка 1273 · prototype

```
U_CAPI void U_EXPORT2 udat_adoptNumberFormatForFields(UDateFormat * fmt,const UChar * fields,UNumberFormat * numberFormatToSet,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827777"></a>

## udat_setNumberFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udat.h, строка 1290 · prototype

```
U_CAPI void U_EXPORT2 udat_setNumberFormat(UDateFormat * fmt,const UNumberFormat * numberFormatToSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827778"></a>

## udat_adoptNumberFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udat.h, строка 1302 · prototype

```
U_CAPI void U_EXPORT2 udat_adoptNumberFormat(UDateFormat * fmt,UNumberFormat * numberFormatToAdopt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827779"></a>

## udat_getAvailable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udat.h, строка 1314 · prototype

```
U_CAPI const char * U_EXPORT2 udat_getAvailable(int32_t localeIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827780"></a>

## udat_countAvailable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udat.h, строка 1325 · prototype

```
U_CAPI int32_t U_EXPORT2 udat_countAvailable(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827781"></a>

## udat_get2DigitYearStart

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udat.h, строка 1338 · prototype

```
U_CAPI UDate U_EXPORT2 udat_get2DigitYearStart(const UDateFormat * fmt,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827782"></a>

## udat_set2DigitYearStart

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udat.h, строка 1352 · prototype

```
U_CAPI void U_EXPORT2 udat_set2DigitYearStart(UDateFormat * fmt,UDate d,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827783"></a>

## udat_toPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udat.h, строка 1369 · prototype

```
U_CAPI int32_t U_EXPORT2 udat_toPattern(const UDateFormat * fmt,UBool localized,UChar * result,int32_t resultLength,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827784"></a>

## udat_applyPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udat.h, строка 1386 · prototype

```
U_CAPI void U_EXPORT2 udat_applyPattern(UDateFormat * format,UBool localized,const UChar * pattern,int32_t patternLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827785"></a>

## udat_getSymbols

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udat.h, строка 1512 · prototype

```
U_CAPI int32_t U_EXPORT2 udat_getSymbols(const UDateFormat * fmt,UDateFormatSymbolType type,int32_t symbolIndex,UChar * result,int32_t resultLength,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827786"></a>

## udat_countSymbols

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udat.h, строка 1532 · prototype

```
U_CAPI int32_t U_EXPORT2 udat_countSymbols(const UDateFormat * fmt,UDateFormatSymbolType type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827787"></a>

## udat_setSymbols

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udat.h, строка 1551 · prototype

```
U_CAPI void U_EXPORT2 udat_setSymbols(UDateFormat * format,UDateFormatSymbolType type,int32_t symbolIndex,UChar * value,int32_t valueLength,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827788"></a>

## udat_getLocaleByType

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udat.h, строка 1568 · prototype

```
U_CAPI const char * U_EXPORT2 udat_getLocaleByType(const UDateFormat * fmt,ULocDataLocaleType type,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827789"></a>

## udat_setContext

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udat.h, строка 1581 · prototype

```
U_CAPI void U_EXPORT2 udat_setContext(UDateFormat * fmt,UDisplayContext value,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827790"></a>

## udat_getContext

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udat.h, строка 1593 · prototype

```
U_CAPI UDisplayContext U_EXPORT2 udat_getContext(const UDateFormat * fmt,UDisplayContextType type,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827791"></a>

## udat_toPatternRelativeDate

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udat.h, строка 1608 · prototype

```
U_INTERNAL int32_t U_EXPORT2 udat_toPatternRelativeDate(const UDateFormat * fmt,UChar * result,int32_t resultLength,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827792"></a>

## udat_toPatternRelativeTime

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udat.h, строка 1625 · prototype

```
U_INTERNAL int32_t U_EXPORT2 udat_toPatternRelativeTime(const UDateFormat * fmt,UChar * result,int32_t resultLength,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827793"></a>

## udat_applyPatternRelative

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udat.h, строка 1643 · prototype

```
U_INTERNAL void U_EXPORT2 udat_applyPatternRelative(UDateFormat * format,const UChar * datePattern,int32_t datePatternLength,const UChar * timePattern,int32_t timePatternLength,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827794"></a>

## udat_registerOpener

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udat.h, строка 1668 · prototype

```
U_INTERNAL void U_EXPORT2 udat_registerOpener(UDateFormatOpener opener,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827795"></a>

## udat_unregisterOpener

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udat.h, строка 1675 · prototype

```
U_INTERNAL UDateFormatOpener U_EXPORT2 udat_unregisterOpener(UDateFormatOpener opener,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827796"></a>

## udata_open

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udata.h, строка 201 · prototype

```
U_STABLE UDataMemory * U_EXPORT2 udata_open(const char * path,const char * type,const char * name,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827797"></a>

## udata_openChoice

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udata.h, строка 253 · prototype

```
U_STABLE UDataMemory * U_EXPORT2 udata_openChoice(const char * path,const char * type,const char * name,UDataMemoryIsAcceptable * isAcceptable,void * context,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827798"></a>

## udata_close

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udata.h, строка 265 · prototype

```
U_STABLE void U_EXPORT2 udata_close(UDataMemory * pData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827799"></a>

## U_DEFINE_LOCAL_OPEN_POINTER

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udata.h, строка 280 · prototype

```
U_NAMESPACE_BEGIN U_DEFINE_LOCAL_OPEN_POINTER(LocalUDataMemoryPointer,UDataMemory,udata_close)
```

[Одноимённые определения макроса](macros.md#macro-2015)

Комментарий исходника

```
\class LocalUDataMemoryPointer
"Smart pointer" class, closes a UDataMemory via udata_close().
For most methods see the LocalPointerBase base class.

@see LocalPointerBase
@see LocalPointer
@stable ICU 4.4
```

<a id="sym-1827800"></a>

## udata_getMemory

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udata.h, строка 296 · prototype

```
U_NAMESPACE_END U_STABLE const void * U_EXPORT2 udata_getMemory(UDataMemory * pData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827801"></a>

## udata_getInfo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udata.h, строка 317 · prototype

```
U_STABLE void U_EXPORT2 udata_getInfo(UDataMemory * pData,UDataInfo * pInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827802"></a>

## udata_setCommonData

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udata.h, строка 363 · prototype

```
U_STABLE void U_EXPORT2 udata_setCommonData(const void * data,UErrorCode * err)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827803"></a>

## udata_setAppData

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udata.h, строка 394 · prototype

```
U_STABLE void U_EXPORT2 udata_setAppData(const char * packageName,const void * data,UErrorCode * err)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827804"></a>

## udata_setFileAccess

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udata.h, строка 433 · prototype

```
U_STABLE void U_EXPORT2 udata_setFileAccess(UDataFileAccess access,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827805"></a>

## udtitvfmt_open

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udateintervalformat.h, строка 119 · prototype

```
U_STABLE UDateIntervalFormat * U_EXPORT2 udtitvfmt_open(const char * locale,const UChar * skeleton,int32_t skeletonLength,const UChar * tzID,int32_t tzIDLength,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827806"></a>

## udtitvfmt_close

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udateintervalformat.h, строка 133 · prototype

```
U_STABLE void U_EXPORT2 udtitvfmt_close(UDateIntervalFormat * formatter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827807"></a>

## udtitvfmt_openResult

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udateintervalformat.h, строка 147 · prototype

```
U_CAPI UFormattedDateInterval * U_EXPORT2 udtitvfmt_openResult(UErrorCode * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827808"></a>

## udtitvfmt_resultAsValue

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udateintervalformat.h, строка 172 · prototype

```
U_CAPI const UFormattedValue * U_EXPORT2 udtitvfmt_resultAsValue(const UFormattedDateInterval * uresult,UErrorCode * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827809"></a>

## udtitvfmt_closeResult

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udateintervalformat.h, строка 181 · prototype

```
U_CAPI void U_EXPORT2 udtitvfmt_closeResult(UFormattedDateInterval * uresult)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827810"></a>

## U_DEFINE_LOCAL_OPEN_POINTER

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udateintervalformat.h, строка 198 · prototype

```
U_NAMESPACE_BEGIN U_DEFINE_LOCAL_OPEN_POINTER(LocalUDateIntervalFormatPointer,UDateIntervalFormat,udtitvfmt_close)
```

[Одноимённые определения макроса](macros.md#macro-2015)

Комментарий исходника

```
\class LocalUDateIntervalFormatPointer
"Smart pointer" class, closes a UDateIntervalFormat via udtitvfmt_close().
For most methods see the LocalPointerBase base class.

@see LocalPointerBase
@see LocalPointer
@stable ICU 4.8
```

<a id="sym-1827811"></a>

## U_DEFINE_LOCAL_OPEN_POINTER

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udateintervalformat.h, строка 210 · prototype

```
U_DEFINE_LOCAL_OPEN_POINTER(LocalUFormattedDateIntervalPointer,UFormattedDateInterval,udtitvfmt_closeResult)
```

[Одноимённые определения макроса](macros.md#macro-2015)

Комментарий исходника

```
\class LocalUFormattedDateIntervalPointer
"Smart pointer" class, closes a UFormattedDateInterval via udtitvfmt_close().
For most methods see the LocalPointerBase base class.

@see LocalPointerBase
@see LocalPointer
@draft ICU 64
```

<a id="sym-1827812"></a>

## udtitvfmt_format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udateintervalformat.h, строка 248 · prototype

```
U_NAMESPACE_END U_STABLE int32_t U_EXPORT2 udtitvfmt_format(const UDateIntervalFormat * formatter,UDate fromDate,UDate toDate,UChar * result,int32_t resultCapacity,UFieldPosition * position,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827813"></a>

## udtitvfmt_formatToResult

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udateintervalformat.h, строка 275 · prototype

```
U_DRAFT void U_EXPORT2 udtitvfmt_formatToResult(const UDateIntervalFormat * formatter,UFormattedDateInterval * result,UDate fromDate,UDate toDate,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827814"></a>

## udatpg_open

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udatpg.h, строка 162 · prototype

```
U_STABLE UDateTimePatternGenerator * U_EXPORT2 udatpg_open(const char * locale,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827815"></a>

## udatpg_openEmpty

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udatpg.h, строка 172 · prototype

```
U_STABLE UDateTimePatternGenerator * U_EXPORT2 udatpg_openEmpty(UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827816"></a>

## udatpg_close

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udatpg.h, строка 180 · prototype

```
U_STABLE void U_EXPORT2 udatpg_close(UDateTimePatternGenerator * dtpg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827817"></a>

## U_DEFINE_LOCAL_OPEN_POINTER

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udatpg.h, строка 195 · prototype

```
U_NAMESPACE_BEGIN U_DEFINE_LOCAL_OPEN_POINTER(LocalUDateTimePatternGeneratorPointer,UDateTimePatternGenerator,udatpg_close)
```

[Одноимённые определения макроса](macros.md#macro-2015)

Комментарий исходника

```
\class LocalUDateTimePatternGeneratorPointer
"Smart pointer" class, closes a UDateTimePatternGenerator via udatpg_close().
For most methods see the LocalPointerBase base class.

@see LocalPointerBase
@see LocalPointer
@stable ICU 4.4
```

<a id="sym-1827818"></a>

## udatpg_clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udatpg.h, строка 210 · prototype

```
U_NAMESPACE_END U_STABLE UDateTimePatternGenerator * U_EXPORT2 udatpg_clone(const UDateTimePatternGenerator * dtpg,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827819"></a>

## udatpg_getBestPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udatpg.h, строка 236 · prototype

```
U_STABLE int32_t U_EXPORT2 udatpg_getBestPattern(UDateTimePatternGenerator * dtpg,const UChar * skeleton,int32_t length,UChar * bestPattern,int32_t capacity,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827820"></a>

## udatpg_getBestPatternWithOptions

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udatpg.h, строка 272 · prototype

```
U_STABLE int32_t U_EXPORT2 udatpg_getBestPatternWithOptions(UDateTimePatternGenerator * dtpg,const UChar * skeleton,int32_t length,UDateTimePatternMatchOptions options,UChar * bestPattern,int32_t capacity,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827821"></a>

## udatpg_getSkeleton

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udatpg.h, строка 300 · prototype

```
U_STABLE int32_t U_EXPORT2 udatpg_getSkeleton(UDateTimePatternGenerator * unusedDtpg,const UChar * pattern,int32_t length,UChar * skeleton,int32_t capacity,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827822"></a>

## udatpg_getBaseSkeleton

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udatpg.h, строка 330 · prototype

```
U_STABLE int32_t U_EXPORT2 udatpg_getBaseSkeleton(UDateTimePatternGenerator * unusedDtpg,const UChar * pattern,int32_t length,UChar * baseSkeleton,int32_t capacity,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827823"></a>

## udatpg_addPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udatpg.h, строка 360 · prototype

```
U_STABLE UDateTimePatternConflict U_EXPORT2 udatpg_addPattern(UDateTimePatternGenerator * dtpg,const UChar * pattern,int32_t patternLength,UBool override,UChar * conflictingPattern,int32_t capacity,int32_t * pLength,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827824"></a>

## udatpg_setAppendItemFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udatpg.h, строка 387 · prototype

```
U_STABLE void U_EXPORT2 udatpg_setAppendItemFormat(UDateTimePatternGenerator * dtpg,UDateTimePatternField field,const UChar * value,int32_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827825"></a>

## udatpg_getAppendItemFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udatpg.h, строка 402 · prototype

```
U_STABLE const UChar * U_EXPORT2 udatpg_getAppendItemFormat(const UDateTimePatternGenerator * dtpg,UDateTimePatternField field,int32_t * pLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827826"></a>

## udatpg_setAppendItemName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udatpg.h, строка 420 · prototype

```
U_STABLE void U_EXPORT2 udatpg_setAppendItemName(UDateTimePatternGenerator * dtpg,UDateTimePatternField field,const UChar * value,int32_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827827"></a>

## udatpg_getAppendItemName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udatpg.h, строка 437 · prototype

```
U_STABLE const UChar * U_EXPORT2 udatpg_getAppendItemName(const UDateTimePatternGenerator * dtpg,UDateTimePatternField field,int32_t * pLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827828"></a>

## udatpg_getFieldDisplayName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udatpg.h, строка 467 · prototype

```
U_STABLE int32_t U_EXPORT2 udatpg_getFieldDisplayName(const UDateTimePatternGenerator * dtpg,UDateTimePatternField field,UDateTimePGDisplayWidth width,UChar * fieldName,int32_t capacity,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827829"></a>

## udatpg_setDateTimeFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udatpg.h, строка 497 · prototype

```
U_STABLE void U_EXPORT2 udatpg_setDateTimeFormat(const UDateTimePatternGenerator * dtpg,const UChar * dtFormat,int32_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827830"></a>

## udatpg_getDateTimeFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udatpg.h, строка 508 · prototype

```
U_STABLE const UChar * U_EXPORT2 udatpg_getDateTimeFormat(const UDateTimePatternGenerator * dtpg,int32_t * pLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827831"></a>

## udatpg_setDecimal

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udatpg.h, строка 525 · prototype

```
U_STABLE void U_EXPORT2 udatpg_setDecimal(UDateTimePatternGenerator * dtpg,const UChar * decimal,int32_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827832"></a>

## udatpg_getDecimal

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udatpg.h, строка 537 · prototype

```
U_STABLE const UChar * U_EXPORT2 udatpg_getDecimal(const UDateTimePatternGenerator * dtpg,int32_t * pLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827833"></a>

## udatpg_replaceFieldTypes

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udatpg.h, строка 566 · prototype

```
U_STABLE int32_t U_EXPORT2 udatpg_replaceFieldTypes(UDateTimePatternGenerator * dtpg,const UChar * pattern,int32_t patternLength,const UChar * skeleton,int32_t skeletonLength,UChar * dest,int32_t destCapacity,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827834"></a>

## udatpg_replaceFieldTypesWithOptions

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udatpg.h, строка 603 · prototype

```
U_STABLE int32_t U_EXPORT2 udatpg_replaceFieldTypesWithOptions(UDateTimePatternGenerator * dtpg,const UChar * pattern,int32_t patternLength,const UChar * skeleton,int32_t skeletonLength,UDateTimePatternMatchOptions options,UChar * dest,int32_t destCapacity,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827835"></a>

## udatpg_openSkeletons

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udatpg.h, строка 622 · prototype

```
U_STABLE UEnumeration * U_EXPORT2 udatpg_openSkeletons(const UDateTimePatternGenerator * dtpg,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827836"></a>

## udatpg_openBaseSkeletons

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udatpg.h, строка 635 · prototype

```
U_STABLE UEnumeration * U_EXPORT2 udatpg_openBaseSkeletons(const UDateTimePatternGenerator * dtpg,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827837"></a>

## udatpg_getPatternForSkeleton

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/udatpg.h, строка 648 · prototype

```
U_STABLE const UChar * U_EXPORT2 udatpg_getPatternForSkeleton(const UDateTimePatternGenerator * dtpg,const UChar * skeleton,int32_t skeletonLength,int32_t * pLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827838"></a>

## uenum_close

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uenum.h, строка 53 · prototype

```
U_STABLE void U_EXPORT2 uenum_close(UEnumeration * en)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827839"></a>

## U_DEFINE_LOCAL_OPEN_POINTER

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uenum.h, строка 68 · prototype

```
U_NAMESPACE_BEGIN U_DEFINE_LOCAL_OPEN_POINTER(LocalUEnumerationPointer,UEnumeration,uenum_close)
```

[Одноимённые определения макроса](macros.md#macro-2015)

Комментарий исходника

```
\class LocalUEnumerationPointer
"Smart pointer" class, closes a UEnumeration via uenum_close().
For most methods see the LocalPointerBase base class.

@see LocalPointerBase
@see LocalPointer
@stable ICU 4.4
```

<a id="sym-1827840"></a>

## uenum_count

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uenum.h, строка 89 · prototype

```
U_NAMESPACE_END U_STABLE int32_t U_EXPORT2 uenum_count(UEnumeration * en,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827841"></a>

## uenum_unext

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uenum.h, строка 113 · prototype

```
U_STABLE const UChar * U_EXPORT2 uenum_unext(UEnumeration * en,int32_t * resultLength,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827842"></a>

## uenum_next

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uenum.h, строка 146 · prototype

```
U_STABLE const char * U_EXPORT2 uenum_next(UEnumeration * en,int32_t * resultLength,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827843"></a>

## uenum_reset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uenum.h, строка 160 · prototype

```
U_STABLE void U_EXPORT2 uenum_reset(UEnumeration * en,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827844"></a>

## uenum_openFromStringEnumeration

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uenum.h, строка 174 · prototype

```
U_STABLE UEnumeration * U_EXPORT2 uenum_openFromStringEnumeration(icu::StringEnumeration * adopted,UErrorCode * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827845"></a>

## uenum_openUCharStringsEnumeration

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uenum.h, строка 190 · prototype

```
U_STABLE UEnumeration * U_EXPORT2 uenum_openUCharStringsEnumeration(const UChar * const strings[],int32_t count,UErrorCode * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827846"></a>

## uenum_openCharStringsEnumeration

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uenum.h, строка 205 · prototype

```
U_STABLE UEnumeration * U_EXPORT2 uenum_openCharStringsEnumeration(const char * const strings[],int32_t count,UErrorCode * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827847"></a>

## ufieldpositer_open

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ufieldpositer.h, строка 56 · prototype

```
U_STABLE UFieldPositionIterator * U_EXPORT2 ufieldpositer_open(UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827848"></a>

## ufieldpositer_close

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ufieldpositer.h, строка 65 · prototype

```
U_STABLE void U_EXPORT2 ufieldpositer_close(UFieldPositionIterator * fpositer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827849"></a>

## U_DEFINE_LOCAL_OPEN_POINTER

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ufieldpositer.h, строка 81 · prototype

```
U_NAMESPACE_BEGIN U_DEFINE_LOCAL_OPEN_POINTER(LocalUFieldPositionIteratorPointer,UFieldPositionIterator,ufieldpositer_close)
```

[Одноимённые определения макроса](macros.md#macro-2015)

Комментарий исходника

```
\class LocalUFieldPositionIteratorPointer
"Smart pointer" class, closes a UFieldPositionIterator via ufieldpositer_close().
For most methods see the LocalPointerBase base class.

@see LocalPointerBase
@see LocalPointer
@stable ICU 55
```

<a id="sym-1827850"></a>

## ufieldpositer_next

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ufieldpositer.h, строка 116 · prototype

```
U_NAMESPACE_END U_STABLE int32_t U_EXPORT2 ufieldpositer_next(UFieldPositionIterator * fpositer,int32_t * beginIndex,int32_t * endIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827851"></a>

## ufmt_open

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uformattable.h, строка 83 · prototype

```
U_STABLE UFormattable * U_EXPORT2 ufmt_open(UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827852"></a>

## ufmt_close

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uformattable.h, строка 92 · prototype

```
U_STABLE void U_EXPORT2 ufmt_close(UFormattable * fmt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827853"></a>

## U_DEFINE_LOCAL_OPEN_POINTER

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uformattable.h, строка 107 · prototype

```
U_NAMESPACE_BEGIN U_DEFINE_LOCAL_OPEN_POINTER(LocalUFormattablePointer,UFormattable,ufmt_close)
```

[Одноимённые определения макроса](macros.md#macro-2015)

Комментарий исходника

```
\class LocalUFormattablePointer
"Smart pointer" class, closes a UFormattable via ufmt_close().
For most methods see the LocalPointerBase base class.

@see LocalPointerBase
@see LocalPointer
@stable ICU 52
```

<a id="sym-1827854"></a>

## ufmt_getType

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uformattable.h, строка 124 · prototype

```
U_NAMESPACE_END U_STABLE UFormattableType U_EXPORT2 ufmt_getType(const UFormattable * fmt,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827855"></a>

## ufmt_isNumeric

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uformattable.h, строка 135 · prototype

```
U_STABLE UBool U_EXPORT2 ufmt_isNumeric(const UFormattable * fmt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827856"></a>

## ufmt_getDate

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uformattable.h, строка 148 · prototype

```
U_STABLE UDate U_EXPORT2 ufmt_getDate(const UFormattable * fmt,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827857"></a>

## ufmt_getDouble

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uformattable.h, строка 166 · prototype

```
U_STABLE double U_EXPORT2 ufmt_getDouble(UFormattable * fmt,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827858"></a>

## ufmt_getLong

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uformattable.h, строка 187 · prototype

```
U_STABLE int32_t U_EXPORT2 ufmt_getLong(UFormattable * fmt,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827859"></a>

## ufmt_getInt64

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uformattable.h, строка 208 · prototype

```
U_STABLE int64_t U_EXPORT2 ufmt_getInt64(UFormattable * fmt,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827860"></a>

## ufmt_getObject

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uformattable.h, строка 221 · prototype

```
U_STABLE const void * U_EXPORT2 ufmt_getObject(const UFormattable * fmt,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827861"></a>

## ufmt_getUChars

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uformattable.h, строка 236 · prototype

```
U_STABLE const UChar * U_EXPORT2 ufmt_getUChars(UFormattable * fmt,int32_t * len,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827862"></a>

## ufmt_getArrayLength

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uformattable.h, строка 247 · prototype

```
U_STABLE int32_t U_EXPORT2 ufmt_getArrayLength(const UFormattable * fmt,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827863"></a>

## ufmt_getArrayItemByIndex

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uformattable.h, строка 259 · prototype

```
U_STABLE UFormattable * U_EXPORT2 ufmt_getArrayItemByIndex(UFormattable * fmt,int32_t n,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827864"></a>

## ufmt_getDecNumChars

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uformattable.h, строка 284 · prototype

```
U_STABLE const char * U_EXPORT2 ufmt_getDecNumChars(UFormattable * fmt,int32_t * len,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827865"></a>

## ucfpos_open

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uformattedvalue.h, строка 125 · prototype

```
U_DRAFT UConstrainedFieldPosition * U_EXPORT2 ucfpos_open(UErrorCode * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827866"></a>

## ucfpos_reset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uformattedvalue.h, строка 138 · prototype

```
U_DRAFT void U_EXPORT2 ucfpos_reset(UConstrainedFieldPosition * ucfpos,UErrorCode * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827867"></a>

## ucfpos_close

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uformattedvalue.h, строка 150 · prototype

```
U_DRAFT void U_EXPORT2 ucfpos_close(UConstrainedFieldPosition * ucfpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827868"></a>

## ucfpos_constrainCategory

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uformattedvalue.h, строка 179 · prototype

```
U_DRAFT void U_EXPORT2 ucfpos_constrainCategory(UConstrainedFieldPosition * ucfpos,int32_t category,UErrorCode * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827869"></a>

## ucfpos_constrainField

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uformattedvalue.h, строка 212 · prototype

```
U_DRAFT void U_EXPORT2 ucfpos_constrainField(UConstrainedFieldPosition * ucfpos,int32_t category,int32_t field,UErrorCode * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827870"></a>

## ucfpos_getCategory

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uformattedvalue.h, строка 232 · prototype

```
U_DRAFT int32_t U_EXPORT2 ucfpos_getCategory(const UConstrainedFieldPosition * ucfpos,UErrorCode * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827871"></a>

## ucfpos_getField

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uformattedvalue.h, строка 250 · prototype

```
U_DRAFT int32_t U_EXPORT2 ucfpos_getField(const UConstrainedFieldPosition * ucfpos,UErrorCode * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827872"></a>

## ucfpos_getIndexes

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uformattedvalue.h, строка 267 · prototype

```
U_DRAFT void U_EXPORT2 ucfpos_getIndexes(const UConstrainedFieldPosition * ucfpos,int32_t * pStart,int32_t * pLimit,UErrorCode * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827873"></a>

## ucfpos_getInt64IterationContext

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uformattedvalue.h, строка 287 · prototype

```
U_DRAFT int64_t U_EXPORT2 ucfpos_getInt64IterationContext(const UConstrainedFieldPosition * ucfpos,UErrorCode * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827874"></a>

## ucfpos_setInt64IterationContext

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uformattedvalue.h, строка 303 · prototype

```
U_DRAFT void U_EXPORT2 ucfpos_setInt64IterationContext(UConstrainedFieldPosition * ucfpos,int64_t context,UErrorCode * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827875"></a>

## ucfpos_matchesField

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uformattedvalue.h, строка 322 · prototype

```
U_DRAFT UBool U_EXPORT2 ucfpos_matchesField(const UConstrainedFieldPosition * ucfpos,int32_t category,int32_t field,UErrorCode * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827876"></a>

## ucfpos_setState

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uformattedvalue.h, строка 346 · prototype

```
U_DRAFT void U_EXPORT2 ucfpos_setState(UConstrainedFieldPosition * ucfpos,int32_t category,int32_t field,int32_t start,int32_t limit,UErrorCode * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827877"></a>

## ufmtval_getString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uformattedvalue.h, строка 379 · prototype

```
U_DRAFT const UChar * U_EXPORT2 ufmtval_getString(const UFormattedValue * ufmtval,int32_t * pLength,UErrorCode * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827878"></a>

## ufmtval_nextPosition

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uformattedvalue.h, строка 409 · prototype

```
U_DRAFT UBool U_EXPORT2 ufmtval_nextPosition(const UFormattedValue * ufmtval,UConstrainedFieldPosition * ucfpos,UErrorCode * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827879"></a>

## U_DEFINE_LOCAL_OPEN_POINTER

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uformattedvalue.h, строка 430 · prototype

```
U_NAMESPACE_BEGIN U_DEFINE_LOCAL_OPEN_POINTER(LocalUConstrainedFieldPositionPointer,UConstrainedFieldPosition,ucfpos_close)
```

[Одноимённые определения макроса](macros.md#macro-2015)

Комментарий исходника

```
\class LocalUConstrainedFieldPositionPointer
"Smart pointer" class; closes a UConstrainedFieldPosition via ucfpos_close().
For most methods see the LocalPointerBase base class.

Usage:

    LocalUConstrainedFieldPositionPointer ucfpos(ucfpos_open(ec));
    // no need to explicitly call ucfpos_close()

@draft ICU 64
```

<a id="sym-1827880"></a>

## ugender_getInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ugender.h, строка 67 · prototype

```
U_STABLE const UGenderInfo * U_EXPORT2 ugender_getInstance(const char * locale,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827881"></a>

## ugender_getListGender

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ugender.h, строка 80 · prototype

```
U_STABLE UGender U_EXPORT2 ugender_getListGender(const UGenderInfo * genderInfo,const UGender * genders,int32_t size,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827882"></a>

## uidna_openUTS46

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uidna.h, строка 142 · prototype

```
U_STABLE UIDNA * U_EXPORT2 uidna_openUTS46(uint32_t options,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827883"></a>

## uidna_close

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uidna.h, строка 150 · prototype

```
U_STABLE void U_EXPORT2 uidna_close(UIDNA * idna)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827884"></a>

## U_DEFINE_LOCAL_OPEN_POINTER

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uidna.h, строка 165 · prototype

```
U_NAMESPACE_BEGIN U_DEFINE_LOCAL_OPEN_POINTER(LocalUIDNAPointer,UIDNA,uidna_close)
```

[Одноимённые определения макроса](macros.md#macro-2015)

Комментарий исходника

```
\class LocalUIDNAPointer
"Smart pointer" class, closes a UIDNA via uidna_close().
For most methods see the LocalPointerBase base class.

@see LocalPointerBase
@see LocalPointer
@stable ICU 4.6
```

<a id="sym-1827885"></a>

## uidna_labelToASCII

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uidna.h, строка 234 · prototype

```
U_STABLE int32_t U_EXPORT2 uidna_labelToASCII(const UIDNA * idna,const UChar * label,int32_t length,UChar * dest,int32_t capacity,UIDNAInfo * pInfo,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827886"></a>

## uidna_labelToUnicode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uidna.h, строка 261 · prototype

```
U_STABLE int32_t U_EXPORT2 uidna_labelToUnicode(const UIDNA * idna,const UChar * label,int32_t length,UChar * dest,int32_t capacity,UIDNAInfo * pInfo,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827887"></a>

## uidna_nameToASCII

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uidna.h, строка 290 · prototype

```
U_STABLE int32_t U_EXPORT2 uidna_nameToASCII(const UIDNA * idna,const UChar * name,int32_t length,UChar * dest,int32_t capacity,UIDNAInfo * pInfo,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827888"></a>

## uidna_nameToUnicode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uidna.h, строка 317 · prototype

```
U_STABLE int32_t U_EXPORT2 uidna_nameToUnicode(const UIDNA * idna,const UChar * name,int32_t length,UChar * dest,int32_t capacity,UIDNAInfo * pInfo,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827889"></a>

## uidna_labelToASCII_UTF8

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uidna.h, строка 342 · prototype

```
U_STABLE int32_t U_EXPORT2 uidna_labelToASCII_UTF8(const UIDNA * idna,const char * label,int32_t length,char * dest,int32_t capacity,UIDNAInfo * pInfo,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827890"></a>

## uidna_labelToUnicodeUTF8

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uidna.h, строка 365 · prototype

```
U_STABLE int32_t U_EXPORT2 uidna_labelToUnicodeUTF8(const UIDNA * idna,const char * label,int32_t length,char * dest,int32_t capacity,UIDNAInfo * pInfo,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827891"></a>

## uidna_nameToASCII_UTF8

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uidna.h, строка 388 · prototype

```
U_STABLE int32_t U_EXPORT2 uidna_nameToASCII_UTF8(const UIDNA * idna,const char * name,int32_t length,char * dest,int32_t capacity,UIDNAInfo * pInfo,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827892"></a>

## uidna_nameToUnicodeUTF8

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uidna.h, строка 411 · prototype

```
U_STABLE int32_t U_EXPORT2 uidna_nameToUnicodeUTF8(const UIDNA * idna,const char * name,int32_t length,char * dest,int32_t capacity,UIDNAInfo * pInfo,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827893"></a>

## uidna_toASCII

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uidna.h, строка 576 · prototype

```
U_DEPRECATED int32_t U_EXPORT2 uidna_toASCII(const UChar * src,int32_t srcLength,UChar * dest,int32_t destCapacity,int32_t options,UParseError * parseError,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827894"></a>

## uidna_toUnicode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uidna.h, строка 624 · prototype

```
U_DEPRECATED int32_t U_EXPORT2 uidna_toUnicode(const UChar * src,int32_t srcLength,UChar * dest,int32_t destCapacity,int32_t options,UParseError * parseError,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827895"></a>

## uidna_IDNToASCII

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uidna.h, строка 675 · prototype

```
U_DEPRECATED int32_t U_EXPORT2 uidna_IDNToASCII(const UChar * src,int32_t srcLength,UChar * dest,int32_t destCapacity,int32_t options,UParseError * parseError,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827896"></a>

## uidna_IDNToUnicode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uidna.h, строка 722 · prototype

```
U_DEPRECATED int32_t U_EXPORT2 uidna_IDNToUnicode(const UChar * src,int32_t srcLength,UChar * dest,int32_t destCapacity,int32_t options,UParseError * parseError,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827897"></a>

## uidna_compare

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uidna.h, строка 763 · prototype

```
U_DEPRECATED int32_t U_EXPORT2 uidna_compare(const UChar * s1,int32_t length1,const UChar * s2,int32_t length2,int32_t options,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827898"></a>

## uiter_current32

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uiter.h, строка 496 · prototype

```
U_STABLE UChar32 U_EXPORT2 uiter_current32(UCharIterator * iter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827899"></a>

## uiter_next32

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uiter.h, строка 513 · prototype

```
U_STABLE UChar32 U_EXPORT2 uiter_next32(UCharIterator * iter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827900"></a>

## uiter_previous32

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uiter.h, строка 530 · prototype

```
U_STABLE UChar32 U_EXPORT2 uiter_previous32(UCharIterator * iter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827901"></a>

## uiter_getState

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uiter.h, строка 551 · prototype

```
U_STABLE uint32_t U_EXPORT2 uiter_getState(const UCharIterator * iter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827902"></a>

## uiter_setState

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uiter.h, строка 569 · prototype

```
U_STABLE void U_EXPORT2 uiter_setState(UCharIterator * iter,uint32_t state,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827903"></a>

## uiter_setString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uiter.h, строка 594 · prototype

```
U_STABLE void U_EXPORT2 uiter_setString(UCharIterator * iter,const UChar * s,int32_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827904"></a>

## uiter_setUTF16BE

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uiter.h, строка 617 · prototype

```
U_STABLE void U_EXPORT2 uiter_setUTF16BE(UCharIterator * iter,const char * s,int32_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827905"></a>

## uiter_setUTF8

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uiter.h, строка 653 · prototype

```
U_STABLE void U_EXPORT2 uiter_setUTF8(UCharIterator * iter,const char * s,int32_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827906"></a>

## uiter_setCharacterIterator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uiter.h, строка 678 · prototype

```
U_STABLE void U_EXPORT2 uiter_setCharacterIterator(UCharIterator * iter,icu::CharacterIterator * charIter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827907"></a>

## uiter_setReplaceable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uiter.h, строка 703 · prototype

```
U_STABLE void U_EXPORT2 uiter_setReplaceable(UCharIterator * iter,const icu::Replaceable * rep)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827908"></a>

## uldn_open

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uldnames.h, строка 69 · prototype

```
U_STABLE ULocaleDisplayNames * U_EXPORT2 uldn_open(const char * locale,UDialectHandling dialectHandling,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827909"></a>

## uldn_close

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uldnames.h, строка 79 · prototype

```
U_STABLE void U_EXPORT2 uldn_close(ULocaleDisplayNames * ldn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827910"></a>

## U_DEFINE_LOCAL_OPEN_POINTER

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uldnames.h, строка 94 · prototype

```
U_NAMESPACE_BEGIN U_DEFINE_LOCAL_OPEN_POINTER(LocalULocaleDisplayNamesPointer,ULocaleDisplayNames,uldn_close)
```

[Одноимённые определения макроса](macros.md#macro-2015)

Комментарий исходника

```
\class LocalULocaleDisplayNamesPointer
"Smart pointer" class, closes a ULocaleDisplayNames via uldn_close().
For most methods see the LocalPointerBase base class.

@see LocalPointerBase
@see LocalPointer
@stable ICU 4.4
```

<a id="sym-1827911"></a>

## uldn_getLocale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uldnames.h, строка 110 · prototype

```
U_NAMESPACE_END U_STABLE const char * U_EXPORT2 uldn_getLocale(const ULocaleDisplayNames * ldn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827912"></a>

## uldn_getDialectHandling

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uldnames.h, строка 119 · prototype

```
U_STABLE UDialectHandling U_EXPORT2 uldn_getDialectHandling(const ULocaleDisplayNames * ldn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827913"></a>

## uldn_localeDisplayName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uldnames.h, строка 135 · prototype

```
U_STABLE int32_t U_EXPORT2 uldn_localeDisplayName(const ULocaleDisplayNames * ldn,const char * locale,UChar * result,int32_t maxResultSize,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827914"></a>

## uldn_languageDisplayName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uldnames.h, строка 155 · prototype

```
U_STABLE int32_t U_EXPORT2 uldn_languageDisplayName(const ULocaleDisplayNames * ldn,const char * lang,UChar * result,int32_t maxResultSize,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827915"></a>

## uldn_scriptDisplayName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uldnames.h, строка 173 · prototype

```
U_STABLE int32_t U_EXPORT2 uldn_scriptDisplayName(const ULocaleDisplayNames * ldn,const char * script,UChar * result,int32_t maxResultSize,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827916"></a>

## uldn_scriptCodeDisplayName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uldnames.h, строка 191 · prototype

```
U_STABLE int32_t U_EXPORT2 uldn_scriptCodeDisplayName(const ULocaleDisplayNames * ldn,UScriptCode scriptCode,UChar * result,int32_t maxResultSize,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827917"></a>

## uldn_regionDisplayName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uldnames.h, строка 209 · prototype

```
U_STABLE int32_t U_EXPORT2 uldn_regionDisplayName(const ULocaleDisplayNames * ldn,const char * region,UChar * result,int32_t maxResultSize,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827918"></a>

## uldn_variantDisplayName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uldnames.h, строка 227 · prototype

```
U_STABLE int32_t U_EXPORT2 uldn_variantDisplayName(const ULocaleDisplayNames * ldn,const char * variant,UChar * result,int32_t maxResultSize,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827919"></a>

## uldn_keyDisplayName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uldnames.h, строка 245 · prototype

```
U_STABLE int32_t U_EXPORT2 uldn_keyDisplayName(const ULocaleDisplayNames * ldn,const char * key,UChar * result,int32_t maxResultSize,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827920"></a>

## uldn_keyValueDisplayName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uldnames.h, строка 264 · prototype

```
U_STABLE int32_t U_EXPORT2 uldn_keyValueDisplayName(const ULocaleDisplayNames * ldn,const char * key,const char * value,UChar * result,int32_t maxResultSize,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827921"></a>

## uldn_openForContext

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uldnames.h, строка 286 · prototype

```
U_STABLE ULocaleDisplayNames * U_EXPORT2 uldn_openForContext(const char * locale,UDisplayContext * contexts,int32_t length,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827922"></a>

## uldn_getContext

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uldnames.h, строка 300 · prototype

```
U_STABLE UDisplayContext U_EXPORT2 uldn_getContext(const ULocaleDisplayNames * ldn,UDisplayContextType type,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827923"></a>

## ulistfmt_open

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ulistformatter.h, строка 83 · prototype

```
U_CAPI UListFormatter * U_EXPORT2 ulistfmt_open(const char * locale,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827924"></a>

## ulistfmt_close

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ulistformatter.h, строка 93 · prototype

```
U_CAPI void U_EXPORT2 ulistfmt_close(UListFormatter * listfmt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827925"></a>

## ulistfmt_openResult

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ulistformatter.h, строка 106 · prototype

```
U_CAPI UFormattedList * U_EXPORT2 ulistfmt_openResult(UErrorCode * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827926"></a>

## ulistfmt_resultAsValue

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ulistformatter.h, строка 130 · prototype

```
U_CAPI const UFormattedValue * U_EXPORT2 ulistfmt_resultAsValue(const UFormattedList * uresult,UErrorCode * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827927"></a>

## ulistfmt_closeResult

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ulistformatter.h, строка 139 · prototype

```
U_CAPI void U_EXPORT2 ulistfmt_closeResult(UFormattedList * uresult)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827928"></a>

## U_DEFINE_LOCAL_OPEN_POINTER

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ulistformatter.h, строка 156 · prototype

```
U_NAMESPACE_BEGIN U_DEFINE_LOCAL_OPEN_POINTER(LocalUListFormatterPointer,UListFormatter,ulistfmt_close)
```

[Одноимённые определения макроса](macros.md#macro-2015)

Комментарий исходника

```
\class LocalUListFormatterPointer
"Smart pointer" class, closes a UListFormatter via ulistfmt_close().
For most methods see the LocalPointerBase base class.

@see LocalPointerBase
@see LocalPointer
@stable ICU 55
```

<a id="sym-1827929"></a>

## U_DEFINE_LOCAL_OPEN_POINTER

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ulistformatter.h, строка 168 · prototype

```
U_DEFINE_LOCAL_OPEN_POINTER(LocalUFormattedListPointer,UFormattedList,ulistfmt_closeResult)
```

[Одноимённые определения макроса](macros.md#macro-2015)

Комментарий исходника

```
\class LocalUFormattedListPointer
"Smart pointer" class, closes a UFormattedList via ulistfmt_closeResult().
For most methods see the LocalPointerBase base class.

@see LocalPointerBase
@see LocalPointer
@draft ICU 64
```

<a id="sym-1827930"></a>

## ulistfmt_format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ulistformatter.h, строка 210 · prototype

```
U_NAMESPACE_END U_CAPI int32_t U_EXPORT2 ulistfmt_format(const UListFormatter * listfmt,const UChar * const strings[],const int32_t * stringLengths,int32_t stringCount,UChar * result,int32_t resultCapacity,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827931"></a>

## ulistfmt_formatStringsToResult

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ulistformatter.h, строка 246 · prototype

```
U_CAPI void U_EXPORT2 ulistfmt_formatStringsToResult(const UListFormatter * listfmt,const UChar * const strings[],const int32_t * stringLengths,int32_t stringCount,UFormattedList * uresult,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827932"></a>

## uloc_getDefault

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uloc.h, строка 375 · prototype

```
U_STABLE const char * U_EXPORT2 uloc_getDefault(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827933"></a>

## uloc_setDefault

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uloc.h, строка 395 · prototype

```
U_STABLE void U_EXPORT2 uloc_setDefault(const char * localeID,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827934"></a>

## uloc_getLanguage

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uloc.h, строка 412 · prototype

```
U_STABLE int32_t U_EXPORT2 uloc_getLanguage(const char * localeID,char * language,int32_t languageCapacity,UErrorCode * err)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827935"></a>

## uloc_getScript

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uloc.h, строка 430 · prototype

```
U_STABLE int32_t U_EXPORT2 uloc_getScript(const char * localeID,char * script,int32_t scriptCapacity,UErrorCode * err)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827936"></a>

## uloc_getCountry

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uloc.h, строка 448 · prototype

```
U_STABLE int32_t U_EXPORT2 uloc_getCountry(const char * localeID,char * country,int32_t countryCapacity,UErrorCode * err)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827937"></a>

## uloc_getVariant

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uloc.h, строка 466 · prototype

```
U_STABLE int32_t U_EXPORT2 uloc_getVariant(const char * localeID,char * variant,int32_t variantCapacity,UErrorCode * err)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827938"></a>

## uloc_getName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uloc.h, строка 489 · prototype

```
U_STABLE int32_t U_EXPORT2 uloc_getName(const char * localeID,char * name,int32_t nameCapacity,UErrorCode * err)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827939"></a>

## uloc_canonicalize

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uloc.h, строка 512 · prototype

```
U_STABLE int32_t U_EXPORT2 uloc_canonicalize(const char * localeID,char * name,int32_t nameCapacity,UErrorCode * err)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827940"></a>

## uloc_getISO3Language

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uloc.h, строка 525 · prototype

```
U_STABLE const char * U_EXPORT2 uloc_getISO3Language(const char * localeID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827941"></a>

## uloc_getISO3Country

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uloc.h, строка 536 · prototype

```
U_STABLE const char * U_EXPORT2 uloc_getISO3Country(const char * localeID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827942"></a>

## uloc_getLCID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uloc.h, строка 550 · prototype

```
U_STABLE uint32_t U_EXPORT2 uloc_getLCID(const char * localeID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827943"></a>

## uloc_getDisplayLanguage

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uloc.h, строка 569 · prototype

```
U_STABLE int32_t U_EXPORT2 uloc_getDisplayLanguage(const char * locale,const char * displayLocale,UChar * language,int32_t languageCapacity,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827944"></a>

## uloc_getDisplayScript

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uloc.h, строка 592 · prototype

```
U_STABLE int32_t U_EXPORT2 uloc_getDisplayScript(const char * locale,const char * displayLocale,UChar * script,int32_t scriptCapacity,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827945"></a>

## uloc_getDisplayCountry

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uloc.h, строка 617 · prototype

```
U_STABLE int32_t U_EXPORT2 uloc_getDisplayCountry(const char * locale,const char * displayLocale,UChar * country,int32_t countryCapacity,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827946"></a>

## uloc_getDisplayVariant

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uloc.h, строка 641 · prototype

```
U_STABLE int32_t U_EXPORT2 uloc_getDisplayVariant(const char * locale,const char * displayLocale,UChar * variant,int32_t variantCapacity,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827947"></a>

## uloc_getDisplayKeyword

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uloc.h, строка 688 · prototype

```
U_STABLE int32_t U_EXPORT2 uloc_getDisplayKeyword(const char * keyword,const char * displayLocale,UChar * dest,int32_t destCapacity,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827948"></a>

## uloc_getDisplayKeywordValue

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uloc.h, строка 714 · prototype

```
U_STABLE int32_t U_EXPORT2 uloc_getDisplayKeywordValue(const char * locale,const char * keyword,const char * displayLocale,UChar * dest,int32_t destCapacity,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827949"></a>

## uloc_getDisplayName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uloc.h, строка 737 · prototype

```
U_STABLE int32_t U_EXPORT2 uloc_getDisplayName(const char * localeID,const char * inLocaleID,UChar * result,int32_t maxResultSize,UErrorCode * err)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827950"></a>

## uloc_getAvailable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uloc.h, строка 755 · prototype

```
U_STABLE const char * U_EXPORT2 uloc_getAvailable(int32_t n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827951"></a>

## uloc_countAvailable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uloc.h, строка 763 · prototype

```
U_STABLE int32_t U_EXPORT2 uloc_countAvailable(void)
```

Комментарий исходника

```
Gets the size of the all available locale list.

@return the size of the locale list
@stable ICU 2.0
```

<a id="sym-1827952"></a>

## uloc_getISOLanguages

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uloc.h, строка 777 · prototype

```
U_STABLE const char * const * U_EXPORT2 uloc_getISOLanguages(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827953"></a>

## uloc_getISOCountries

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uloc.h, строка 789 · prototype

```
U_STABLE const char * const * U_EXPORT2 uloc_getISOCountries(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827954"></a>

## uloc_getParent

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uloc.h, строка 805 · prototype

```
U_STABLE int32_t U_EXPORT2 uloc_getParent(const char * localeID,char * parent,int32_t parentCapacity,UErrorCode * err)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827955"></a>

## uloc_getBaseName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uloc.h, строка 836 · prototype

```
U_STABLE int32_t U_EXPORT2 uloc_getBaseName(const char * localeID,char * name,int32_t nameCapacity,UErrorCode * err)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827956"></a>

## uloc_openKeywords

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uloc.h, строка 851 · prototype

```
U_STABLE UEnumeration * U_EXPORT2 uloc_openKeywords(const char * localeID,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827957"></a>

## uloc_getKeywordValue

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uloc.h, строка 868 · prototype

```
U_STABLE int32_t U_EXPORT2 uloc_getKeywordValue(const char * localeID,const char * keywordName,char * buffer,int32_t bufferCapacity,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827958"></a>

## uloc_setKeywordValue

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uloc.h, строка 905 · prototype

```
U_STABLE int32_t U_EXPORT2 uloc_setKeywordValue(const char * keywordName,const char * keywordValue,char * buffer,int32_t bufferCapacity,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827959"></a>

## uloc_isRightToLeft

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uloc.h, строка 925 · prototype

```
U_STABLE UBool U_EXPORT2 uloc_isRightToLeft(const char * locale)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827960"></a>

## uloc_getCharacterOrientation

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uloc.h, строка 949 · prototype

```
U_STABLE ULayoutType U_EXPORT2 uloc_getCharacterOrientation(const char * localeId,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827961"></a>

## uloc_getLineOrientation

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uloc.h, строка 961 · prototype

```
U_STABLE ULayoutType U_EXPORT2 uloc_getLineOrientation(const char * localeId,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827962"></a>

## uloc_acceptLanguageFromHTTP

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uloc.h, строка 992 · prototype

```
U_STABLE int32_t U_EXPORT2 uloc_acceptLanguageFromHTTP(char * result,int32_t resultAvailable,UAcceptResult * outResult,const char * httpAcceptLanguage,UEnumeration * availableLocales,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827963"></a>

## uloc_acceptLanguage

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uloc.h, строка 1012 · prototype

```
U_STABLE int32_t U_EXPORT2 uloc_acceptLanguage(char * result,int32_t resultAvailable,UAcceptResult * outResult,const char ** acceptList,int32_t acceptListCount,UEnumeration * availableLocales,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827964"></a>

## uloc_getLocaleForLCID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uloc.h, строка 1032 · prototype

```
U_STABLE int32_t U_EXPORT2 uloc_getLocaleForLCID(uint32_t hostID,char * locale,int32_t localeCapacity,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827965"></a>

## uloc_addLikelySubtags

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uloc.h, строка 1070 · prototype

```
U_STABLE int32_t U_EXPORT2 uloc_addLikelySubtags(const char * localeID,char * maximizedLocaleID,int32_t maximizedLocaleIDCapacity,UErrorCode * err)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827966"></a>

## uloc_minimizeSubtags

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uloc.h, строка 1110 · prototype

```
U_STABLE int32_t U_EXPORT2 uloc_minimizeSubtags(const char * localeID,char * minimizedLocaleID,int32_t minimizedLocaleIDCapacity,UErrorCode * err)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827967"></a>

## uloc_forLanguageTag

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uloc.h, строка 1139 · prototype

```
U_STABLE int32_t U_EXPORT2 uloc_forLanguageTag(const char * langtag,char * localeID,int32_t localeIDCapacity,int32_t * parsedLength,UErrorCode * err)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827968"></a>

## uloc_toLanguageTag

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uloc.h, строка 1167 · prototype

```
U_STABLE int32_t U_EXPORT2 uloc_toLanguageTag(const char * localeID,char * langtag,int32_t langtagCapacity,UBool strict,UErrorCode * err)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827969"></a>

## uloc_toUnicodeLocaleKey

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uloc.h, строка 1195 · prototype

```
U_STABLE const char * U_EXPORT2 uloc_toUnicodeLocaleKey(const char * keyword)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827970"></a>

## uloc_toUnicodeLocaleType

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uloc.h, строка 1226 · prototype

```
U_STABLE const char * U_EXPORT2 uloc_toUnicodeLocaleType(const char * keyword,const char * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827971"></a>

## uloc_toLegacyKey

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uloc.h, строка 1241 · prototype

```
U_STABLE const char * U_EXPORT2 uloc_toLegacyKey(const char * keyword)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827972"></a>

## uloc_toLegacyType

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uloc.h, строка 1270 · prototype

```
U_STABLE const char * U_EXPORT2 uloc_toLegacyType(const char * keyword,const char * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827973"></a>

## ulocdata_open

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ulocdata.h, строка 91 · prototype

```
U_STABLE ULocaleData * U_EXPORT2 ulocdata_open(const char * localeID,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827974"></a>

## ulocdata_close

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ulocdata.h, строка 100 · prototype

```
U_STABLE void U_EXPORT2 ulocdata_close(ULocaleData * uld)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827975"></a>

## U_DEFINE_LOCAL_OPEN_POINTER

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ulocdata.h, строка 115 · prototype

```
U_NAMESPACE_BEGIN U_DEFINE_LOCAL_OPEN_POINTER(LocalULocaleDataPointer,ULocaleData,ulocdata_close)
```

[Одноимённые определения макроса](macros.md#macro-2015)

Комментарий исходника

```
\class LocalULocaleDataPointer
"Smart pointer" class, closes a ULocaleData via ulocdata_close().
For most methods see the LocalPointerBase base class.

@see LocalPointerBase
@see LocalPointer
@stable ICU 4.4
```

<a id="sym-1827976"></a>

## ulocdata_setNoSubstitute

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ulocdata.h, строка 133 · prototype

```
U_NAMESPACE_END U_STABLE void U_EXPORT2 ulocdata_setNoSubstitute(ULocaleData * uld,UBool setting)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827977"></a>

## ulocdata_getNoSubstitute

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ulocdata.h, строка 147 · prototype

```
U_STABLE UBool U_EXPORT2 ulocdata_getNoSubstitute(ULocaleData * uld)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827978"></a>

## ulocdata_getExemplarSet

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ulocdata.h, строка 177 · prototype

```
U_STABLE USet * U_EXPORT2 ulocdata_getExemplarSet(ULocaleData * uld,USet * fillIn,uint32_t options,ULocaleDataExemplarSetType extype,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827979"></a>

## ulocdata_getDelimiter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ulocdata.h, строка 194 · prototype

```
U_STABLE int32_t U_EXPORT2 ulocdata_getDelimiter(ULocaleData * uld,ULocaleDataDelimiterType type,UChar * result,int32_t resultLength,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827980"></a>

## ulocdata_getMeasurementSystem

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ulocdata.h, строка 224 · prototype

```
U_STABLE UMeasurementSystem U_EXPORT2 ulocdata_getMeasurementSystem(const char * localeID,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827981"></a>

## ulocdata_getPaperSize

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ulocdata.h, строка 243 · prototype

```
U_STABLE void U_EXPORT2 ulocdata_getPaperSize(const char * localeID,int32_t * height,int32_t * width,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827982"></a>

## ulocdata_getCLDRVersion

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ulocdata.h, строка 252 · prototype

```
U_STABLE void U_EXPORT2 ulocdata_getCLDRVersion(UVersionInfo versionArray,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827983"></a>

## ulocdata_getLocaleDisplayPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ulocdata.h, строка 270 · prototype

```
U_STABLE int32_t U_EXPORT2 ulocdata_getLocaleDisplayPattern(ULocaleData * uld,UChar * pattern,int32_t patternCapacity,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827984"></a>

## ulocdata_getLocaleSeparator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ulocdata.h, строка 292 · prototype

```
U_STABLE int32_t U_EXPORT2 ulocdata_getLocaleSeparator(ULocaleData * uld,UChar * separator,int32_t separatorCapacity,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827985"></a>

## u_formatMessage

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/umsg.h, строка 179 · prototype

```
U_STABLE int32_t U_EXPORT2 u_formatMessage(const char * locale,const UChar * pattern,int32_t patternLength,UChar * result,int32_t resultLength,UErrorCode * status,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827986"></a>

## u_vformatMessage

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/umsg.h, строка 206 · prototype

```
U_STABLE int32_t U_EXPORT2 u_vformatMessage(const char * locale,const UChar * pattern,int32_t patternLength,UChar * result,int32_t resultLength,va_list ap,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827987"></a>

## u_parseMessage

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/umsg.h, строка 231 · prototype

```
U_STABLE void U_EXPORT2 u_parseMessage(const char * locale,const UChar * pattern,int32_t patternLength,const UChar * source,int32_t sourceLength,UErrorCode * status,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827988"></a>

## u_vparseMessage

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/umsg.h, строка 256 · prototype

```
U_STABLE void U_EXPORT2 u_vparseMessage(const char * locale,const UChar * pattern,int32_t patternLength,const UChar * source,int32_t sourceLength,va_list ap,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827989"></a>

## u_formatMessageWithError

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/umsg.h, строка 285 · prototype

```
U_STABLE int32_t U_EXPORT2 u_formatMessageWithError(const char * locale,const UChar * pattern,int32_t patternLength,UChar * result,int32_t resultLength,UParseError * parseError,UErrorCode * status,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827990"></a>

## u_vformatMessageWithError

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/umsg.h, строка 314 · prototype

```
U_STABLE int32_t U_EXPORT2 u_vformatMessageWithError(const char * locale,const UChar * pattern,int32_t patternLength,UChar * result,int32_t resultLength,UParseError * parseError,va_list ap,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827991"></a>

## u_parseMessageWithError

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/umsg.h, строка 342 · prototype

```
U_STABLE void U_EXPORT2 u_parseMessageWithError(const char * locale,const UChar * pattern,int32_t patternLength,const UChar * source,int32_t sourceLength,UParseError * parseError,UErrorCode * status,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827992"></a>

## u_vparseMessageWithError

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/umsg.h, строка 370 · prototype

```
U_STABLE void U_EXPORT2 u_vparseMessageWithError(const char * locale,const UChar * pattern,int32_t patternLength,const UChar * source,int32_t sourceLength,va_list ap,UParseError * parseError,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827993"></a>

## umsg_open

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/umsg.h, строка 400 · prototype

```
U_STABLE UMessageFormat * U_EXPORT2 umsg_open(const UChar * pattern,int32_t patternLength,const char * locale,UParseError * parseError,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827994"></a>

## umsg_close

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/umsg.h, строка 413 · prototype

```
U_STABLE void U_EXPORT2 umsg_close(UMessageFormat * format)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827995"></a>

## U_DEFINE_LOCAL_OPEN_POINTER

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/umsg.h, строка 428 · prototype

```
U_NAMESPACE_BEGIN U_DEFINE_LOCAL_OPEN_POINTER(LocalUMessageFormatPointer,UMessageFormat,umsg_close)
```

[Одноимённые определения макроса](macros.md#macro-2015)

Комментарий исходника

```
\class LocalUMessageFormatPointer
"Smart pointer" class, closes a UMessageFormat via umsg_close().
For most methods see the LocalPointerBase base class.

@see LocalPointerBase
@see LocalPointer
@stable ICU 4.4
```

<a id="sym-1827996"></a>

## umsg_clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/umsg.h, строка 443 · prototype

```
U_NAMESPACE_END U_STABLE UMessageFormat U_EXPORT2 umsg_clone(const UMessageFormat * fmt,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827997"></a>

## umsg_setLocale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/umsg.h, строка 454 · prototype

```
U_STABLE void U_EXPORT2 umsg_setLocale(UMessageFormat * fmt,const char * locale)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827998"></a>

## umsg_getLocale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/umsg.h, строка 465 · prototype

```
U_STABLE const char * U_EXPORT2 umsg_getLocale(const UMessageFormat * fmt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1827999"></a>

## umsg_applyPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/umsg.h, строка 480 · prototype

```
U_STABLE void U_EXPORT2 umsg_applyPattern(UMessageFormat * fmt,const UChar * pattern,int32_t patternLength,UParseError * parseError,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828000"></a>

## umsg_toPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/umsg.h, строка 498 · prototype

```
U_STABLE int32_t U_EXPORT2 umsg_toPattern(const UMessageFormat * fmt,UChar * result,int32_t resultLength,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

