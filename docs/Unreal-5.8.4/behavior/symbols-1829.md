# Записи 1828001–1829000

[По модулям](README.md) · [Предыдущий том](symbols-1828.md) · [Следующий том](symbols-1830.md)

<a id="sym-1828001"></a>

## umsg_format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/umsg.h, строка 519 · prototype

```
U_STABLE int32_t U_EXPORT2 umsg_format(const UMessageFormat * fmt,UChar * result,int32_t resultLength,UErrorCode * status,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828002"></a>

## umsg_vformat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/umsg.h, строка 541 · prototype

```
U_STABLE int32_t U_EXPORT2 umsg_vformat(const UMessageFormat * fmt,UChar * result,int32_t resultLength,va_list ap,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828003"></a>

## umsg_parse

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/umsg.h, строка 562 · prototype

```
U_STABLE void U_EXPORT2 umsg_parse(const UMessageFormat * fmt,const UChar * source,int32_t sourceLength,int32_t * count,UErrorCode * status,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828004"></a>

## umsg_vparse

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/umsg.h, строка 585 · prototype

```
U_STABLE void U_EXPORT2 umsg_vparse(const UMessageFormat * fmt,const UChar * source,int32_t sourceLength,int32_t * count,va_list ap,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828005"></a>

## umsg_autoQuoteApostrophe

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/umsg.h, строка 617 · prototype

```
U_STABLE int32_t U_EXPORT2 umsg_autoQuoteApostrophe(const UChar * pattern,int32_t patternLength,UChar * dest,int32_t destCapacity,UErrorCode * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828006"></a>

## umutablecptrie_open

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/umutablecptrie.h, строка 65 · prototype

```
U_CAPI UMutableCPTrie * U_EXPORT2 umutablecptrie_open(uint32_t initialValue,uint32_t errorValue,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828007"></a>

## umutablecptrie_clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/umutablecptrie.h, строка 77 · prototype

```
U_CAPI UMutableCPTrie * U_EXPORT2 umutablecptrie_clone(const UMutableCPTrie * other,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828008"></a>

## umutablecptrie_close

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/umutablecptrie.h, строка 86 · prototype

```
U_CAPI void U_EXPORT2 umutablecptrie_close(UMutableCPTrie * trie)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828009"></a>

## U_DEFINE_LOCAL_OPEN_POINTER

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/umutablecptrie.h, строка 101 · prototype

```
U_NAMESPACE_BEGIN U_DEFINE_LOCAL_OPEN_POINTER(LocalUMutableCPTriePointer,UMutableCPTrie,umutablecptrie_close)
```

[Одноимённые определения макроса](macros.md#macro-2015)

Комментарий исходника

```
\class LocalUMutableCPTriePointer
"Smart pointer" class, closes a UMutableCPTrie via umutablecptrie_close().
For most methods see the LocalPointerBase base class.

@see LocalPointerBase
@see LocalPointer
@draft ICU 63
```

<a id="sym-1828010"></a>

## umutablecptrie_fromUCPMap

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/umutablecptrie.h, строка 117 · prototype

```
U_NAMESPACE_END U_CAPI UMutableCPTrie * U_EXPORT2 umutablecptrie_fromUCPMap(const UCPMap * map,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828011"></a>

## umutablecptrie_fromUCPTrie

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/umutablecptrie.h, строка 129 · prototype

```
U_CAPI UMutableCPTrie * U_EXPORT2 umutablecptrie_fromUCPTrie(const UCPTrie * trie,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828012"></a>

## umutablecptrie_get

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/umutablecptrie.h, строка 140 · prototype

```
U_CAPI uint32_t U_EXPORT2 umutablecptrie_get(const UMutableCPTrie * trie,UChar32 c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828013"></a>

## umutablecptrie_getRange

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/umutablecptrie.h, строка 172 · prototype

```
U_CAPI UChar32 U_EXPORT2 umutablecptrie_getRange(const UMutableCPTrie * trie,UChar32 start,UCPMapRangeOption option,uint32_t surrogateValue,UCPMapValueFilter * filter,const void * context,uint32_t * pValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828014"></a>

## umutablecptrie_set

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/umutablecptrie.h, строка 186 · prototype

```
U_CAPI void U_EXPORT2 umutablecptrie_set(UMutableCPTrie * trie,UChar32 c,uint32_t value,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828015"></a>

## umutablecptrie_setRange

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/umutablecptrie.h, строка 200 · prototype

```
U_CAPI void U_EXPORT2 umutablecptrie_setRange(UMutableCPTrie * trie,UChar32 start,UChar32 end,uint32_t value,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828016"></a>

## umutablecptrie_buildImmutable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/umutablecptrie.h, строка 235 · prototype

```
U_CAPI UCPTrie * U_EXPORT2 umutablecptrie_buildImmutable(UMutableCPTrie * trie,UCPTrieType type,UCPTrieValueWidth valueWidth,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828017"></a>

## UnicodeFilter::~UnicodeFilter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unifilt.h, строка 68 · prototype

```
UnicodeFilter::~UnicodeFilter()
```

Комментарий исходника

```
Destructor
@stable ICU 2.0
```

<a id="sym-1828018"></a>

## UnicodeFilter::contains

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unifilt.h, строка 77 · prototype

```
UBool UnicodeFilter::contains(UChar32 c) const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1828019"></a>

## UnicodeFilter::toMatcher

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unifilt.h, строка 84 · prototype

```
UnicodeMatcher * UnicodeFilter::toMatcher() const
```

Комментарий исходника

```
UnicodeFunctor API.  Cast 'this' to a UnicodeMatcher* pointer
and return the pointer.
@stable ICU 2.4
```

<a id="sym-1828020"></a>

## UnicodeFilter::matches

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unifilt.h, строка 90 · prototype

```
UMatchDegree UnicodeFilter::matches(const Replaceable & text,int32_t & offset,int32_t limit,UBool incremental)
```

Комментарий исходника

```
Implement UnicodeMatcher API.
@stable ICU 2.4
```

<a id="sym-1828021"></a>

## UnicodeFilter::setData

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unifilt.h, строка 99 · prototype

```
void UnicodeFilter::setData(const TransliterationRuleData *)
```

Комментарий исходника

```
UnicodeFunctor API.  Nothing to do.
@stable ICU 2.4
```

<a id="sym-1828022"></a>

## UnicodeFilter::getStaticClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unifilt.h, строка 106 · prototype

```
UClassID U_EXPORT2 UnicodeFilter::getStaticClassID()
```

Комментарий исходника

```
ICU "poor man's RTTI", returns a UClassID for this class.

@stable ICU 2.2
```

<a id="sym-1828023"></a>

## UnicodeFunctor::~UnicodeFunctor

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unifunct.h, строка 43 · prototype

```
UnicodeFunctor::~UnicodeFunctor()
```

Комментарий исходника

```
Destructor
@stable ICU 2.4
```

<a id="sym-1828024"></a>

## UnicodeFunctor::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unifunct.h, строка 51 · prototype

```
UnicodeFunctor * UnicodeFunctor::clone() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1828025"></a>

## UnicodeFunctor::toMatcher

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unifunct.h, строка 63 · prototype

```
UnicodeMatcher * UnicodeFunctor::toMatcher() const
```

Комментарий исходника

```
Cast 'this' to a UnicodeMatcher* pointer and return the
pointer, or null if this is not a UnicodeMatcher*.  Subclasses
that mix in UnicodeMatcher as a base class must override this.
This protocol is required because a pointer to a UnicodeFunctor
cannot be cast to a pointer to a UnicodeMatcher, since
UnicodeMatcher is a mixin that does not derive from
UnicodeFunctor.
@stable ICU 2.4
```

<a id="sym-1828026"></a>

## UnicodeFunctor::toReplacer

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unifunct.h, строка 75 · prototype

```
UnicodeReplacer * UnicodeFunctor::toReplacer() const
```

Комментарий исходника

```
Cast 'this' to a UnicodeReplacer* pointer and return the
pointer, or null if this is not a UnicodeReplacer*.  Subclasses
that mix in UnicodeReplacer as a base class must override this.
This protocol is required because a pointer to a UnicodeFunctor
cannot be cast to a pointer to a UnicodeReplacer, since
UnicodeReplacer is a mixin that does not derive from
UnicodeFunctor.
@stable ICU 2.4
```

<a id="sym-1828027"></a>

## UnicodeFunctor::getStaticClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unifunct.h, строка 83 · prototype

```
UClassID U_EXPORT2 UnicodeFunctor::getStaticClassID(void)
```

Комментарий исходника

```
Return the class ID for this class.  This is useful only for
comparing to a return value from getDynamicClassID().
@return          The class ID for all objects of this class.
@stable ICU 2.0
```

<a id="sym-1828028"></a>

## UnicodeFunctor::getDynamicClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unifunct.h, строка 100 · prototype

```
UClassID UnicodeFunctor::getDynamicClassID(void) const
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1828029"></a>

## UnicodeFunctor::setData

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unifunct.h, строка 110 · prototype

```
void UnicodeFunctor::setData(const TransliterationRuleData *)
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1828030"></a>

## UnicodeMatcher::~UnicodeMatcher

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unimatch.h, строка 77 · prototype

```
UnicodeMatcher::~UnicodeMatcher()
```

Комментарий исходника

```
Destructor.
@stable ICU 2.4
```

<a id="sym-1828031"></a>

## UnicodeMatcher::matches

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unimatch.h, строка 125 · prototype

```
UMatchDegree UnicodeMatcher::matches(const Replaceable & text,int32_t & offset,int32_t limit,UBool incremental)
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1828032"></a>

## UnicodeMatcher::toPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unimatch.h, строка 142 · prototype

```
UnicodeString & UnicodeMatcher::toPattern(UnicodeString & result,UBool escapeUnprintable=FALSE) const
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1828033"></a>

## UnicodeMatcher::matchesIndexValue

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unimatch.h, строка 152 · prototype

```
UBool UnicodeMatcher::matchesIndexValue(uint8_t v) const
```

Явное объявление · строки 152–152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1828034"></a>

## UnicodeMatcher::addMatchSetTo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unimatch.h, строка 160 · prototype

```
void UnicodeMatcher::addMatchSetTo(UnicodeSet & toUnionTo) const
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1828035"></a>

## UnicodeReplacer::~UnicodeReplacer

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unirepl.h, строка 46 · prototype

```
UnicodeReplacer::~UnicodeReplacer()
```

Комментарий исходника

```
Destructor.
@stable ICU 2.4
```

<a id="sym-1828036"></a>

## UnicodeReplacer::replace

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unirepl.h, строка 66 · prototype

```
int32_t UnicodeReplacer::replace(Replaceable & text,int32_t start,int32_t limit,int32_t & cursor)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1828037"></a>

## UnicodeReplacer::toReplacerPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unirepl.h, строка 85 · prototype

```
UnicodeString & UnicodeReplacer::toReplacerPattern(UnicodeString & result,UBool escapeUnprintable) const
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1828038"></a>

## UnicodeReplacer::addReplacementSetTo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unirepl.h, строка 94 · prototype

```
void UnicodeReplacer::addReplacementSetTo(UnicodeSet & toUnionTo) const
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1828039"></a>

## U_FINAL::isBogus

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 328 · prototype

```
UBool U_FINAL::isBogus(void) const
```

Комментарий исходника

```
Determine if this object contains a valid set.
A bogus set has no value. It is different from an empty set.
It can be used to indicate that no set value is available.

@return TRUE if the set is bogus/invalid, FALSE otherwise
@see setToBogus()
@stable ICU 4.0
```

<a id="sym-1828040"></a>

## U_FINAL::setToBogus

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 346 · prototype

```
void U_FINAL::setToBogus()
```

Комментарий исходника

```
Make this UnicodeSet object invalid.
The string will test TRUE with isBogus().

A bogus set has no value. It is different from an empty set.
It can be used to indicate that no set value is available.

This utility function is used throughout the UnicodeSet
implementation to indicate that a UnicodeSet operation failed,
and may be used in other functions,
especially but not exclusively when such functions do not
take a UErrorCode for simplicity.

@see isBogus()
@stable ICU 4.0
```

<a id="sym-1828041"></a>

## U_FINAL::UnicodeSet

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 374 · prototype

```
U_FINAL::UnicodeSet()
```

Комментарий исходника

```
Constructs an empty set.
@stable ICU 2.0
```

<a id="sym-1828042"></a>

## U_FINAL::UnicodeSet

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 384 · prototype

```
U_FINAL::UnicodeSet(UChar32 start,UChar32 end)
```

Комментарий исходника

```
Constructs a set containing the given range. If <code>end <
start</code> then an empty set is created.

@param start first character, inclusive, of range
@param end last character, inclusive, of range
@stable ICU 2.4
```

<a id="sym-1828043"></a>

## U_FINAL::UnicodeSet

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 404 · prototype

```
U_FINAL::UnicodeSet(const uint16_t buffer[],int32_t bufferLen,ESerialization serialization,UErrorCode & status)
```

Комментарий исходника

```
Constructs a set from the output of serialize().

@param buffer the 16 bit array
@param bufferLen the original length returned from serialize()
@param serialization the value 'kSerialized'
@param status error code

@internal
```

<a id="sym-1828044"></a>

## U_FINAL::UnicodeSet

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 416 · prototype

```
U_FINAL::UnicodeSet(const UnicodeString & pattern,UErrorCode & status)
```

Комментарий исходника

```
Constructs a set from the given pattern.  See the class
description for the syntax of the pattern language.
@param pattern a string specifying what characters are in the set
@param status returns <code>U_ILLEGAL_ARGUMENT_ERROR</code> if the pattern
contains a syntax error.
@stable ICU 2.0
```

<a id="sym-1828045"></a>

## U_FINAL::UnicodeSet

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 432 · prototype

```
U_FINAL::UnicodeSet(const UnicodeString & pattern,uint32_t options,const SymbolTable * symbols,UErrorCode & status)
```

Комментарий исходника

```
Constructs a set from the given pattern.  See the class
description for the syntax of the pattern language.
@param pattern a string specifying what characters are in the set
@param options bitmask for options to apply to the pattern.
Valid options are USET_IGNORE_SPACE and USET_CASE_INSENSITIVE.
@param symbols a symbol table mapping variable names to values
and stand-in characters to UnicodeSets; may be NULL
@param status returns <code>U_ILLEGAL_ARGUMENT_ERROR</code> if the pattern
contains a syntax error.
@internal
```

<a id="sym-1828046"></a>

## U_FINAL::UnicodeSet

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 451 · prototype

```
U_FINAL::UnicodeSet(const UnicodeString & pattern,ParsePosition & pos,uint32_t options,const SymbolTable * symbols,UErrorCode & status)
```

Комментарий исходника

```
Constructs a set from the given pattern.  See the class description
for the syntax of the pattern language.
@param pattern a string specifying what characters are in the set
@param pos on input, the position in pattern at which to start parsing.
On output, the position after the last character parsed.
@param options bitmask for options to apply to the pattern.
Valid options are USET_IGNORE_SPACE and USET_CASE_INSENSITIVE.
@param symbols a symbol table mapping variable names to values
and stand-in characters to UnicodeSets; may be NULL
@param status input-output error code
@stable ICU 2.8
```

<a id="sym-1828047"></a>

## U_FINAL::UnicodeSet

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 460 · prototype

```
U_FINAL::UnicodeSet(const UnicodeSet & o)
```

Комментарий исходника

```
Constructs a set that is identical to the given UnicodeSet.
@stable ICU 2.0
```

<a id="sym-1828048"></a>

## U_FINAL::~UnicodeSet

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 466 · prototype

```
U_FINAL::~UnicodeSet()
```

Комментарий исходника

```
Destructs the set.
@stable ICU 2.0
```

<a id="sym-1828049"></a>

## U_FINAL::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 473 · prototype

```
UnicodeSet & U_FINAL::operator =(const UnicodeSet & o)
```

Комментарий исходника

```
Assigns this object to be a copy of another.
A frozen set will not be modified.
@stable ICU 2.0
```

<a id="sym-1828050"></a>

## U_FINAL::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 486 · prototype

```
UBool U_FINAL::operator ==(const UnicodeSet & o) const
```

Комментарий исходника

```
Compares the specified object with this set for equality.  Returns
<tt>true</tt> if the two sets
have the same size, and every member of the specified set is
contained in this set (or equivalently, every member of this set is
contained in the specified set).

@param o set to be compared for equality with this set.
@return <tt>true</tt> if the specified set is equal to this set.
@stable ICU 2.0
```

<a id="sym-1828051"></a>

## U_FINAL::operator !=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 493 · prototype

```
UBool U_FINAL::operator !=(const UnicodeSet & o) const
```

Комментарий исходника

```
Compares the specified object with this set for equality.  Returns
<tt>true</tt> if the specified set is not equal to this set.
@stable ICU 2.0
```

<a id="sym-1828052"></a>

## U_FINAL::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 504 · prototype

```
UnicodeFunctor * U_FINAL::clone() const
```

Комментарий исходника

```
Returns a copy of this object.  All UnicodeFunctor objects have
to support cloning in order to allow classes using
UnicodeFunctors, such as Transliterator, to implement cloning.
If this set is frozen, then the clone will be frozen as well.
Use cloneAsThawed() for a mutable clone of a frozen set.
@see cloneAsThawed
@stable ICU 2.0
```

<a id="sym-1828053"></a>

## U_FINAL::hashCode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 513 · prototype

```
int32_t U_FINAL::hashCode(void) const
```

Комментарий исходника

```
Returns the hash code value for this set.

@return the hash code value for this set.
@see Object#hashCode()
@stable ICU 2.0
```

<a id="sym-1828054"></a>

## U_FINAL::fromUSet

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 523 · prototype

```
UnicodeSet * U_FINAL::fromUSet(USet * uset)
```

Комментарий исходника

```
Get a UnicodeSet pointer from a USet

@param uset a USet (the ICU plain C type for UnicodeSet)
@return the corresponding UnicodeSet pointer.

@stable ICU 4.2
```

<a id="sym-1828055"></a>

## U_FINAL::fromUSet

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 533 · prototype

```
const UnicodeSet * U_FINAL::fromUSet(const USet * uset)
```

Комментарий исходника

```
Get a UnicodeSet pointer from a const USet

@param uset a const USet (the ICU plain C type for UnicodeSet)
@return the corresponding UnicodeSet pointer.

@stable ICU 4.2
```

<a id="sym-1828056"></a>

## U_FINAL::toUSet

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 542 · prototype

```
USet * U_FINAL::toUSet()
```

Комментарий исходника

```
Produce a USet * pointer for this UnicodeSet.
USet is the plain C type for UnicodeSet

@return a USet pointer for this UnicodeSet
@stable ICU 4.2
```

<a id="sym-1828057"></a>

## U_FINAL::toUSet

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 552 · prototype

```
const USet * U_FINAL::toUSet() const
```

Комментарий исходника

```
Produce a const USet * pointer for this UnicodeSet.
USet is the plain C type for UnicodeSet

@return a const USet pointer for this UnicodeSet
@stable ICU 4.2
```

<a id="sym-1828058"></a>

## U_FINAL::isFrozen

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 567 · prototype

```
UBool U_FINAL::isFrozen() const
```

Комментарий исходника

```
Determines whether the set has been frozen (made immutable) or not.
See the ICU4J Freezable interface for details.
@return TRUE/FALSE for whether the set has been frozen
@see freeze
@see cloneAsThawed
@stable ICU 3.8
```

<a id="sym-1828059"></a>

## U_FINAL::freeze

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 582 · prototype

```
UnicodeFunctor * U_FINAL::freeze()
```

Комментарий исходника

```
Freeze the set (make it immutable).
Once frozen, it cannot be unfrozen and is therefore thread-safe
until it is deleted.
See the ICU4J Freezable interface for details.
Freezing the set may also make some operations faster, for example
contains() and span().
A frozen set will not be modified. (It remains frozen.)
@return this set.
@see isFrozen
@see cloneAsThawed
@stable ICU 3.8
```

<a id="sym-1828060"></a>

## U_FINAL::cloneAsThawed

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 592 · prototype

```
UnicodeFunctor * U_FINAL::cloneAsThawed() const
```

Комментарий исходника

```
Clone the set and make the clone mutable.
See the ICU4J Freezable interface for details.
@return the mutable clone
@see freeze
@see isFrozen
@stable ICU 3.8
```

<a id="sym-1828061"></a>

## U_FINAL::set

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 607 · prototype

```
UnicodeSet & U_FINAL::set(UChar32 start,UChar32 end)
```

Комментарий исходника

```
Make this object represent the range `start - end`.
If `end > start` then this object is set to an empty range.
A frozen set will not be modified.

@param start first character in the set, inclusive
@param end last character in the set, inclusive
@stable ICU 2.4
```

<a id="sym-1828062"></a>

## U_FINAL::resemblesPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 614 · prototype

```
UBool U_FINAL::resemblesPattern(const UnicodeString & pattern,int32_t pos)
```

Комментарий исходника

```
Return true if the given position, in the given pattern, appears
to be the start of a UnicodeSet pattern.
@stable ICU 2.4
```

<a id="sym-1828063"></a>

## U_FINAL::applyPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 629 · prototype

```
UnicodeSet & U_FINAL::applyPattern(const UnicodeString & pattern,UErrorCode & status)
```

Употребления имени в той же области · [строка 77](symbols-1827.md#sym-1826541)

Комментарий исходника

```
Modifies this set to represent the set specified by the given
pattern, ignoring Unicode Pattern_White_Space characters.
See the class description for the syntax of the pattern language.
A frozen set will not be modified.
@param pattern a string specifying what characters are in the set
@param status returns <code>U_ILLEGAL_ARGUMENT_ERROR</code> if the pattern
contains a syntax error.
<em> Empties the set passed before applying the pattern.</em>
@return a reference to this
@stable ICU 2.0
```

<a id="sym-1828064"></a>

## U_FINAL::applyPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 649 · prototype

```
UnicodeSet & U_FINAL::applyPattern(const UnicodeString & pattern,uint32_t options,const SymbolTable * symbols,UErrorCode & status)
```

Употребления имени в той же области · [строка 77](symbols-1827.md#sym-1826541)

Комментарий исходника

```
Modifies this set to represent the set specified by the given
pattern, optionally ignoring Unicode Pattern_White_Space characters.
See the class description for the syntax of the pattern language.
A frozen set will not be modified.
@param pattern a string specifying what characters are in the set
@param options bitmask for options to apply to the pattern.
Valid options are USET_IGNORE_SPACE and USET_CASE_INSENSITIVE.
@param symbols a symbol table mapping variable names to
values and stand-ins to UnicodeSets; may be NULL
@param status returns <code>U_ILLEGAL_ARGUMENT_ERROR</code> if the pattern
contains a syntax error.
<em> Empties the set passed before applying the pattern.</em>
@return a reference to this
@internal
```

<a id="sym-1828065"></a>

## U_FINAL::applyPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 686 · prototype

```
UnicodeSet & U_FINAL::applyPattern(const UnicodeString & pattern,ParsePosition & pos,uint32_t options,const SymbolTable * symbols,UErrorCode & status)
```

Употребления имени в той же области · [строка 77](symbols-1827.md#sym-1826541)

Комментарий исходника

```
Parses the given pattern, starting at the given position.  The
character at pattern.charAt(pos.getIndex()) must be '[', or the
parse fails.  Parsing continues until the corresponding closing
']'.  If a syntax error is encountered between the opening and
closing brace, the parse fails.  Upon return from a successful
parse, the ParsePosition is updated to point to the character
following the closing ']', and a StringBuffer containing a
pairs list for the parsed pattern is returned.  This method calls
itself recursively to parse embedded subpatterns.
<em> Empties the set passed before applying the pattern.</em>
A frozen set will not be modified.

@param pattern the string containing the pattern to be parsed.
The portion of the string from pos.getIndex(), which must be a
'[', to the corresponding closing ']', is parsed.
@param pos upon entry, the position at which to being parsing.
The character at pattern.charAt(pos.getIndex()) must be a '['.
Upon return from a successful parse, pos.getIndex() is either
the character after the closing ']' of the parsed pattern, or
pattern.length() if the closing ']' is the last character of
the pattern string.
@param options bitmask for options to apply to the pattern.
Valid options are USET_IGNORE_SPACE and USET_CASE_INSENSITIVE.
@param symbols a symbol table mapping variable names to
values and stand-ins to UnicodeSets; may be NULL
@param status returns <code>U_ILLEGAL_ARGUMENT_ERROR</code> if the pattern
contains a syntax error.
@return a reference to this
@stable ICU 2.8
```

<a id="sym-1828066"></a>

## U_FINAL::toPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 705 · prototype

```
UnicodeString & U_FINAL::toPattern(UnicodeString & result,UBool escapeUnprintable=FALSE) const
```

Комментарий исходника

```
Returns a string representation of this set.  If the result of
calling this function is passed to a UnicodeSet constructor, it
will produce another set that is equal to this one.
A frozen set will not be modified.
@param result the string to receive the rules.  Previous
contents will be deleted.
@param escapeUnprintable if TRUE then convert unprintable
character to their hex escape representations, \\uxxxx or
\\Uxxxxxxxx.  Unprintable characters are those other than
U+000A, U+0020..U+007E.
@stable ICU 2.0
```

<a id="sym-1828067"></a>

## U_FINAL::applyIntPropertyValue

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 730 · prototype

```
UnicodeSet & U_FINAL::applyIntPropertyValue(UCharProperty prop,int32_t value,UErrorCode & ec)
```

Комментарий исходника

```
Modifies this set to contain those code points which have the given value
for the given binary or enumerated property, as returned by
u_getIntPropertyValue.  Prior contents of this set are lost.
A frozen set will not be modified.

@param prop a property in the range UCHAR_BIN_START..UCHAR_BIN_LIMIT-1
or UCHAR_INT_START..UCHAR_INT_LIMIT-1
or UCHAR_MASK_START..UCHAR_MASK_LIMIT-1.

@param value a value in the range u_getIntPropertyMinValue(prop)..
u_getIntPropertyMaxValue(prop), with one exception.  If prop is
UCHAR_GENERAL_CATEGORY_MASK, then value should not be a UCharCategory, but
rather a mask value produced by U_GET_GC_MASK().  This allows grouped
categories such as [:L:] to be represented.

@param ec error code input/output parameter

@return a reference to this set

@stable ICU 2.4
```

<a id="sym-1828068"></a>

## U_FINAL::applyPropertyAlias

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 763 · prototype

```
UnicodeSet & U_FINAL::applyPropertyAlias(const UnicodeString & prop,const UnicodeString & value,UErrorCode & ec)
```

Комментарий исходника

```
Modifies this set to contain those code points which have the
given value for the given property.  Prior contents of this
set are lost.
A frozen set will not be modified.

@param prop a property alias, either short or long.  The name is matched
loosely.  See PropertyAliases.txt for names and a description of loose
matching.  If the value string is empty, then this string is interpreted
as either a General_Category value alias, a Script value alias, a binary
property alias, or a special ID.  Special IDs are matched loosely and
correspond to the following sets:

"ANY" = [\\u0000-\\U0010FFFF],
"ASCII" = [\\u0000-\\u007F],
"Assigned" = [:^Cn:].

@param value a value alias, either short or long.  The name is matched
loosely.  See PropertyValueAliases.txt for names and a description of
loose matching.  In addition to aliases listed, numeric values and
canonical combining classes may be expressed numerically, e.g., ("nv",
"0.5") or ("ccc", "220").  The value string may also be empty.

@param ec error code input/output parameter

@return a reference to this set

@stable ICU 2.4
```

<a id="sym-1828069"></a>

## U_FINAL::size

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 775 · prototype

```
int32_t U_FINAL::size(void) const
```

Комментарий исходника

```
Returns the number of elements in this set (its cardinality).
Note than the elements of a set may include both individual
codepoints and strings.

@return the number of elements in this set (its cardinality).
@stable ICU 2.0
```

<a id="sym-1828070"></a>

## U_FINAL::isEmpty

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 783 · prototype

```
UBool U_FINAL::isEmpty(void) const
```

Комментарий исходника

```
Returns <tt>true</tt> if this set contains no elements.

@return <tt>true</tt> if this set contains no elements.
@stable ICU 2.0
```

<a id="sym-1828071"></a>

## U_FINAL::contains

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 792 · prototype

```
UBool U_FINAL::contains(UChar32 c) const
```

Комментарий исходника

```
Returns true if this set contains the given character.
This function works faster with a frozen set.
@param c character to be checked for containment
@return true if the test condition is met
@stable ICU 2.0
```

<a id="sym-1828072"></a>

## U_FINAL::contains

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 802 · prototype

```
UBool U_FINAL::contains(UChar32 start,UChar32 end) const
```

Комментарий исходника

```
Returns true if this set contains every character
of the given range.
@param start first character, inclusive, of the range
@param end last character, inclusive, of the range
@return true if the test condition is met
@stable ICU 2.0
```

<a id="sym-1828073"></a>

## U_FINAL::contains

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 811 · prototype

```
UBool U_FINAL::contains(const UnicodeString & s) const
```

Комментарий исходника

```
Returns <tt>true</tt> if this set contains the given
multicharacter string.
@param s string to be checked for containment
@return <tt>true</tt> if this set contains the specified string
@stable ICU 2.4
```

<a id="sym-1828074"></a>

## U_FINAL::containsAll

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 820 · prototype

```
UBool U_FINAL::containsAll(const UnicodeSet & c) const
```

Комментарий исходника

```
Returns true if this set contains all the characters and strings
of the given set.
@param c set to be checked for containment
@return true if the test condition is met
@stable ICU 2.4
```

<a id="sym-1828075"></a>

## U_FINAL::containsAll

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 829 · prototype

```
UBool U_FINAL::containsAll(const UnicodeString & s) const
```

Комментарий исходника

```
Returns true if this set contains all the characters
of the given string.
@param s string containing characters to be checked for containment
@return true if the test condition is met
@stable ICU 2.4
```

<a id="sym-1828076"></a>

## U_FINAL::containsNone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 839 · prototype

```
UBool U_FINAL::containsNone(UChar32 start,UChar32 end) const
```

Комментарий исходника

```
Returns true if this set contains none of the characters
of the given range.
@param start first character, inclusive, of the range
@param end last character, inclusive, of the range
@return true if the test condition is met
@stable ICU 2.4
```

<a id="sym-1828077"></a>

## U_FINAL::containsNone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 848 · prototype

```
UBool U_FINAL::containsNone(const UnicodeSet & c) const
```

Комментарий исходника

```
Returns true if this set contains none of the characters and strings
of the given set.
@param c set to be checked for containment
@return true if the test condition is met
@stable ICU 2.4
```

<a id="sym-1828078"></a>

## U_FINAL::containsNone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 857 · prototype

```
UBool U_FINAL::containsNone(const UnicodeString & s) const
```

Комментарий исходника

```
Returns true if this set contains none of the characters
of the given string.
@param s string containing characters to be checked for containment
@return true if the test condition is met
@stable ICU 2.4
```

<a id="sym-1828079"></a>

## U_FINAL::containsSome

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 867 · prototype

```
UBool U_FINAL::containsSome(UChar32 start,UChar32 end) const
```

Комментарий исходника

```
Returns true if this set contains one or more of the characters
in the given range.
@param start first character, inclusive, of the range
@param end last character, inclusive, of the range
@return true if the condition is met
@stable ICU 2.4
```

<a id="sym-1828080"></a>

## U_FINAL::containsSome

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 876 · prototype

```
UBool U_FINAL::containsSome(const UnicodeSet & s) const
```

Комментарий исходника

```
Returns true if this set contains one or more of the characters
and strings of the given set.
@param s The set to be checked for containment
@return true if the condition is met
@stable ICU 2.4
```

<a id="sym-1828081"></a>

## U_FINAL::containsSome

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 885 · prototype

```
UBool U_FINAL::containsSome(const UnicodeString & s) const
```

Комментарий исходника

```
Returns true if this set contains one or more of the characters
of the given string.
@param s string containing characters to be checked for containment
@return true if the condition is met
@stable ICU 2.4
```

<a id="sym-1828082"></a>

## U_FINAL::span

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 905 · prototype

```
int32_t U_FINAL::span(const char16_t * s,int32_t length,USetSpanCondition spanCondition) const
```

Комментарий исходника

```
Returns the length of the initial substring of the input string which
consists only of characters and strings that are contained in this set
(USET_SPAN_CONTAINED, USET_SPAN_SIMPLE),
or only of characters and strings that are not contained
in this set (USET_SPAN_NOT_CONTAINED).
See USetSpanCondition for details.
Similar to the strspn() C library function.
Unpaired surrogates are treated according to contains() of their surrogate code points.
This function works faster with a frozen set and with a non-negative string length argument.
@param s start of the string
@param length of the string; can be -1 for NUL-terminated
@param spanCondition specifies the containment condition
@return the length of the initial substring according to the spanCondition;
        0 if the start of the string does not fit the spanCondition
@stable ICU 3.8
@see USetSpanCondition
```

<a id="sym-1828083"></a>

## U_FINAL::span

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 919 · prototype

```
int32_t U_FINAL::span(const UnicodeString & s,int32_t start,USetSpanCondition spanCondition) const
```

Комментарий исходника

```
Returns the end of the substring of the input string according to the USetSpanCondition.
Same as <code>start+span(s.getBuffer()+start, s.length()-start, spanCondition)</code>
after pinning start to 0<=start<=s.length().
@param s the string
@param start the start index in the string for the span operation
@param spanCondition specifies the containment condition
@return the exclusive end of the substring according to the spanCondition;
        the substring s.tempSubStringBetween(start, end) fulfills the spanCondition
@stable ICU 4.4
@see USetSpanCondition
```

<a id="sym-1828084"></a>

## U_FINAL::spanBack

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 938 · prototype

```
int32_t U_FINAL::spanBack(const char16_t * s,int32_t length,USetSpanCondition spanCondition) const
```

Комментарий исходника

```
Returns the start of the trailing substring of the input string which
consists only of characters and strings that are contained in this set
(USET_SPAN_CONTAINED, USET_SPAN_SIMPLE),
or only of characters and strings that are not contained
in this set (USET_SPAN_NOT_CONTAINED).
See USetSpanCondition for details.
Unpaired surrogates are treated according to contains() of their surrogate code points.
This function works faster with a frozen set and with a non-negative string length argument.
@param s start of the string
@param length of the string; can be -1 for NUL-terminated
@param spanCondition specifies the containment condition
@return the start of the trailing substring according to the spanCondition;
        the string length if the end of the string does not fit the spanCondition
@stable ICU 3.8
@see USetSpanCondition
```

<a id="sym-1828085"></a>

## U_FINAL::spanBack

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 953 · prototype

```
int32_t U_FINAL::spanBack(const UnicodeString & s,int32_t limit,USetSpanCondition spanCondition) const
```

Комментарий исходника

```
Returns the start of the substring of the input string according to the USetSpanCondition.
Same as <code>spanBack(s.getBuffer(), limit, spanCondition)</code>
after pinning limit to 0<=end<=s.length().
@param s the string
@param limit the exclusive-end index in the string for the span operation
             (use s.length() or INT32_MAX for spanning back from the end of the string)
@param spanCondition specifies the containment condition
@return the start of the substring according to the spanCondition;
        the substring s.tempSubStringBetween(start, limit) fulfills the spanCondition
@stable ICU 4.4
@see USetSpanCondition
```

<a id="sym-1828086"></a>

## U_FINAL::spanUTF8

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 973 · prototype

```
int32_t U_FINAL::spanUTF8(const char * s,int32_t length,USetSpanCondition spanCondition) const
```

Комментарий исходника

```
Returns the length of the initial substring of the input string which
consists only of characters and strings that are contained in this set
(USET_SPAN_CONTAINED, USET_SPAN_SIMPLE),
or only of characters and strings that are not contained
in this set (USET_SPAN_NOT_CONTAINED).
See USetSpanCondition for details.
Similar to the strspn() C library function.
Malformed byte sequences are treated according to contains(0xfffd).
This function works faster with a frozen set and with a non-negative string length argument.
@param s start of the string (UTF-8)
@param length of the string; can be -1 for NUL-terminated
@param spanCondition specifies the containment condition
@return the length of the initial substring according to the spanCondition;
        0 if the start of the string does not fit the spanCondition
@stable ICU 3.8
@see USetSpanCondition
```

<a id="sym-1828087"></a>

## U_FINAL::spanBackUTF8

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 992 · prototype

```
int32_t U_FINAL::spanBackUTF8(const char * s,int32_t length,USetSpanCondition spanCondition) const
```

Комментарий исходника

```
Returns the start of the trailing substring of the input string which
consists only of characters and strings that are contained in this set
(USET_SPAN_CONTAINED, USET_SPAN_SIMPLE),
or only of characters and strings that are not contained
in this set (USET_SPAN_NOT_CONTAINED).
See USetSpanCondition for details.
Malformed byte sequences are treated according to contains(0xfffd).
This function works faster with a frozen set and with a non-negative string length argument.
@param s start of the string (UTF-8)
@param length of the string; can be -1 for NUL-terminated
@param spanCondition specifies the containment condition
@return the start of the trailing substring according to the spanCondition;
        the string length if the end of the string does not fit the spanCondition
@stable ICU 3.8
@see USetSpanCondition
```

<a id="sym-1828088"></a>

## U_FINAL::matches

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 998 · prototype

```
UMatchDegree U_FINAL::matches(const Replaceable & text,int32_t & offset,int32_t limit,UBool incremental)
```

Комментарий исходника

```
Implement UnicodeMatcher::matches()
@stable ICU 2.4
```

<a id="sym-1828089"></a>

## U_FINAL::matchRest

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1026 · prototype

```
int32_t U_FINAL::matchRest(const Replaceable & text,int32_t start,int32_t limit,const UnicodeString & s)
```

Комментарий исходника

```
Returns the longest match for s in text at the given position.
If limit > start then match forward from start+1 to limit
matching all characters except s.charAt(0).  If limit < start,
go backward starting from start-1 matching all characters
except s.charAt(s.length()-1).  This method assumes that the
first character, text.charAt(start), matches s, so it does not
check it.
@param text the text to match
@param start the first character to match.  In the forward
direction, text.charAt(start) is matched against s.charAt(0).
In the reverse direction, it is matched against
s.charAt(s.length()-1).
@param limit the limit offset for matching, either last+1 in
the forward direction, or last-1 in the reverse direction,
where last is the index of the last character to match.
@param s
@return If part of s matches up to the limit, return |limit -
start|.  If all of s matches before reaching the limit, return
s.length().  If there is a mismatch between s and text, return
0
```

<a id="sym-1828090"></a>

## U_FINAL::findCodePoint

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1039 · prototype

```
int32_t U_FINAL::findCodePoint(UChar32 c) const
```

Комментарий исходника

```
Returns the smallest value i such that c < list[i].  Caller
must ensure that c is a legal value or this method will enter
an infinite loop.  This method performs a binary search.
@param c a character in the range MIN_VALUE..MAX_VALUE
inclusive
@return the smallest integer i in the range 0..len-1,
inclusive, such that c < list[i]
```

<a id="sym-1828091"></a>

## U_FINAL::addMatchSetTo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1050 · prototype

```
void U_FINAL::addMatchSetTo(UnicodeSet & toUnionTo) const
```

Комментарий исходника

```
Implementation of UnicodeMatcher API.  Union the set of all
characters that may be matched by this object into the given
set.
@param toUnionTo the set into which to union the source characters
@stable ICU 2.4
```

<a id="sym-1828092"></a>

## U_FINAL::indexOf

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1060 · prototype

```
int32_t U_FINAL::indexOf(UChar32 c) const
```

Комментарий исходника

```
Returns the index of the given character within this set, where
the set is ordered by ascending code point.  If the character
is not in this set, return -1.  The inverse of this method is
<code>charAt()</code>.
@return an index from 0..size()-1, or -1
@stable ICU 2.4
```

<a id="sym-1828093"></a>

## U_FINAL::charAt

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1071 · prototype

```
UChar32 U_FINAL::charAt(int32_t index) const
```

Комментарий исходника

```
Returns the character at the given index within this set, where
the set is ordered by ascending code point.  If the index is
out of range, return (UChar32)-1.  The inverse of this method is
<code>indexOf()</code>.
@param index an index from 0..size()-1
@return the character at the given index, or (UChar32)-1.
@stable ICU 2.4
```

<a id="sym-1828094"></a>

## U_FINAL::add

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1087 · prototype

```
UnicodeSet & U_FINAL::add(UChar32 start,UChar32 end)
```

Комментарий исходника

```
Adds the specified range to this set if it is not already
present.  If this set already contains the specified range,
the call leaves this set unchanged.  If <code>end > start</code>
then an empty range is added, leaving the set unchanged.
This is equivalent to a boolean logic OR, or a set UNION.
A frozen set will not be modified.

@param start first character, inclusive, of range to be added
to this set.
@param end last character, inclusive, of range to be added
to this set.
@stable ICU 2.0
```

<a id="sym-1828095"></a>

## U_FINAL::add

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1096 · prototype

```
UnicodeSet & U_FINAL::add(UChar32 c)
```

Комментарий исходника

```
Adds the specified character to this set if it is not already
present.  If this set already contains the specified character,
the call leaves this set unchanged.
A frozen set will not be modified.
@stable ICU 2.0
```

<a id="sym-1828096"></a>

## U_FINAL::add

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1109 · prototype

```
UnicodeSet & U_FINAL::add(const UnicodeString & s)
```

Комментарий исходника

```
Adds the specified multicharacter to this set if it is not already
present.  If this set already contains the multicharacter,
the call leaves this set unchanged.
Thus "ch" => {"ch"}
<br><b>Warning: you cannot add an empty string ("") to a UnicodeSet.</b>
A frozen set will not be modified.
@param s the source string
@return this object, for chaining
@stable ICU 2.4
```

<a id="sym-1828097"></a>

## U_FINAL::getSingleCP

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1117 · prototype

```
int32_t U_FINAL::getSingleCP(const UnicodeString & s)
```

Комментарий исходника

```
@return a code point IF the string consists of a single one.
otherwise returns -1.
@param s string to test
```

<a id="sym-1828098"></a>

## U_FINAL::_add

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1119 · prototype

```
void U_FINAL::_add(const UnicodeString & s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828099"></a>

## U_FINAL::addAll

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1130 · prototype

```
UnicodeSet & U_FINAL::addAll(const UnicodeString & s)
```

Комментарий исходника

```
Adds each of the characters in this string to the set. Thus "ch" => {"c", "h"}
If this set already any particular character, it has no effect on that character.
A frozen set will not be modified.
@param s the source string
@return this object, for chaining
@stable ICU 2.4
```

<a id="sym-1828100"></a>

## U_FINAL::retainAll

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1140 · prototype

```
UnicodeSet & U_FINAL::retainAll(const UnicodeString & s)
```

Комментарий исходника

```
Retains EACH of the characters in this string. Note: "ch" == {"c", "h"}
If this set already any particular character, it has no effect on that character.
A frozen set will not be modified.
@param s the source string
@return this object, for chaining
@stable ICU 2.4
```

<a id="sym-1828101"></a>

## U_FINAL::complementAll

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1150 · prototype

```
UnicodeSet & U_FINAL::complementAll(const UnicodeString & s)
```

Комментарий исходника

```
Complement EACH of the characters in this string. Note: "ch" == {"c", "h"}
If this set already any particular character, it has no effect on that character.
A frozen set will not be modified.
@param s the source string
@return this object, for chaining
@stable ICU 2.4
```

<a id="sym-1828102"></a>

## U_FINAL::removeAll

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1160 · prototype

```
UnicodeSet & U_FINAL::removeAll(const UnicodeString & s)
```

Комментарий исходника

```
Remove EACH of the characters in this string. Note: "ch" == {"c", "h"}
If this set already any particular character, it has no effect on that character.
A frozen set will not be modified.
@param s the source string
@return this object, for chaining
@stable ICU 2.4
```

<a id="sym-1828103"></a>

## U_FINAL::createFrom

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1170 · prototype

```
UnicodeSet * U_EXPORT2 U_FINAL::createFrom(const UnicodeString & s)
```

Комментарий исходника

```
Makes a set from a multicharacter string. Thus "ch" => {"ch"}
<br><b>Warning: you cannot add an empty string ("") to a UnicodeSet.</b>
@param s the source string
@return a newly created set containing the given string.
The caller owns the return object and is responsible for deleting it.
@stable ICU 2.4
```

<a id="sym-1828104"></a>

## U_FINAL::createFromAll

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1180 · prototype

```
UnicodeSet * U_EXPORT2 U_FINAL::createFromAll(const UnicodeString & s)
```

Комментарий исходника

```
Makes a set from each of the characters in the string. Thus "ch" => {"c", "h"}
@param s the source string
@return a newly created set containing the given characters
The caller owns the return object and is responsible for deleting it.
@stable ICU 2.4
```

<a id="sym-1828105"></a>

## U_FINAL::retain

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1195 · prototype

```
UnicodeSet & U_FINAL::retain(UChar32 start,UChar32 end)
```

Комментарий исходника

```
Retain only the elements in this set that are contained in the
specified range.  If <code>end > start</code> then an empty range is
retained, leaving the set empty.  This is equivalent to
a boolean logic AND, or a set INTERSECTION.
A frozen set will not be modified.

@param start first character, inclusive, of range to be retained
to this set.
@param end last character, inclusive, of range to be retained
to this set.
@stable ICU 2.0
```

<a id="sym-1828106"></a>

## U_FINAL::retain

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1203 · prototype

```
UnicodeSet & U_FINAL::retain(UChar32 c)
```

Комментарий исходника

```
Retain the specified character from this set if it is present.
A frozen set will not be modified.
@stable ICU 2.0
```

<a id="sym-1828107"></a>

## U_FINAL::remove

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1218 · prototype

```
UnicodeSet & U_FINAL::remove(UChar32 start,UChar32 end)
```

Комментарий исходника

```
Removes the specified range from this set if it is present.
The set will not contain the specified range once the call
returns.  If <code>end > start</code> then an empty range is
removed, leaving the set unchanged.
A frozen set will not be modified.

@param start first character, inclusive, of range to be removed
from this set.
@param end last character, inclusive, of range to be removed
from this set.
@stable ICU 2.0
```

<a id="sym-1828108"></a>

## U_FINAL::remove

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1227 · prototype

```
UnicodeSet & U_FINAL::remove(UChar32 c)
```

Комментарий исходника

```
Removes the specified character from this set if it is present.
The set will not contain the specified range once the call
returns.
A frozen set will not be modified.
@stable ICU 2.0
```

<a id="sym-1828109"></a>

## U_FINAL::remove

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1238 · prototype

```
UnicodeSet & U_FINAL::remove(const UnicodeString & s)
```

Комментарий исходника

```
Removes the specified string from this set if it is present.
The set will not contain the specified character once the call
returns.
A frozen set will not be modified.
@param s the source string
@return this object, for chaining
@stable ICU 2.4
```

<a id="sym-1828110"></a>

## U_FINAL::complement

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1247 · prototype

```
UnicodeSet & U_FINAL::complement(void)
```

Комментарий исходника

```
Inverts this set.  This operation modifies this set so that
its value is its complement.  This is equivalent to
<code>complement(MIN_VALUE, MAX_VALUE)</code>.
A frozen set will not be modified.
@stable ICU 2.0
```

<a id="sym-1828111"></a>

## U_FINAL::complement

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1263 · prototype

```
UnicodeSet & U_FINAL::complement(UChar32 start,UChar32 end)
```

Комментарий исходника

```
Complements the specified range in this set.  Any character in
the range will be removed if it is in this set, or will be
added if it is not in this set.  If <code>end > start</code>
then an empty range is complemented, leaving the set unchanged.
This is equivalent to a boolean logic XOR.
A frozen set will not be modified.

@param start first character, inclusive, of range to be removed
from this set.
@param end last character, inclusive, of range to be removed
from this set.
@stable ICU 2.0
```

<a id="sym-1828112"></a>

## U_FINAL::complement

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1272 · prototype

```
UnicodeSet & U_FINAL::complement(UChar32 c)
```

Комментарий исходника

```
Complements the specified character in this set.  The character
will be removed if it is in this set, or will be added if it is
not in this set.
A frozen set will not be modified.
@stable ICU 2.0
```

<a id="sym-1828113"></a>

## U_FINAL::complement

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1284 · prototype

```
UnicodeSet & U_FINAL::complement(const UnicodeString & s)
```

Комментарий исходника

```
Complement the specified string in this set.
The set will not contain the specified string once the call
returns.
<br><b>Warning: you cannot add an empty string ("") to a UnicodeSet.</b>
A frozen set will not be modified.
@param s the string to complement
@return this object, for chaining
@stable ICU 2.4
```

<a id="sym-1828114"></a>

## U_FINAL::addAll

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1298 · prototype

```
UnicodeSet & U_FINAL::addAll(const UnicodeSet & c)
```

Комментарий исходника

```
Adds all of the elements in the specified set to this set if
they're not already present.  This operation effectively
modifies this set so that its value is the <i>union</i> of the two
sets.  The behavior of this operation is unspecified if the specified
collection is modified while the operation is in progress.
A frozen set will not be modified.

@param c set whose elements are to be added to this set.
@see #add(UChar32, UChar32)
@stable ICU 2.0
```

<a id="sym-1828115"></a>

## U_FINAL::retainAll

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1311 · prototype

```
UnicodeSet & U_FINAL::retainAll(const UnicodeSet & c)
```

Комментарий исходника

```
Retains only the elements in this set that are contained in the
specified set.  In other words, removes from this set all of
its elements that are not contained in the specified set.  This
operation effectively modifies this set so that its value is
the <i>intersection</i> of the two sets.
A frozen set will not be modified.

@param c set that defines which elements this set will retain.
@stable ICU 2.0
```

<a id="sym-1828116"></a>

## U_FINAL::removeAll

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1324 · prototype

```
UnicodeSet & U_FINAL::removeAll(const UnicodeSet & c)
```

Комментарий исходника

```
Removes from this set all of its elements that are contained in the
specified set.  This operation effectively modifies this
set so that its value is the <i>asymmetric set difference</i> of
the two sets.
A frozen set will not be modified.

@param c set that defines which elements will be removed from
         this set.
@stable ICU 2.0
```

<a id="sym-1828117"></a>

## U_FINAL::complementAll

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1336 · prototype

```
UnicodeSet & U_FINAL::complementAll(const UnicodeSet & c)
```

Комментарий исходника

```
Complements in this set all elements contained in the specified
set.  Any character in the other set will be removed if it is
in this set, or will be added if it is not in this set.
A frozen set will not be modified.

@param c set that defines which elements will be xor'ed from
         this set.
@stable ICU 2.4
```

<a id="sym-1828118"></a>

## U_FINAL::clear

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1344 · prototype

```
UnicodeSet & U_FINAL::clear(void)
```

Комментарий исходника

```
Removes all of the elements from this set.  This set will be
empty after this call returns.
A frozen set will not be modified.
@stable ICU 2.0
```

<a id="sym-1828119"></a>

## U_FINAL::closeOver

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1371 · prototype

```
UnicodeSet & U_FINAL::closeOver(int32_t attribute)
```

Комментарий исходника

```
Close this set over the given attribute.  For the attribute
USET_CASE, the result is to modify this set so that:

1. For each character or string 'a' in this set, all strings or
characters 'b' such that foldCase(a) == foldCase(b) are added
to this set.

2. For each string 'e' in the resulting set, if e !=
foldCase(e), 'e' will be removed.

Example: [aq\\u00DF{Bc}{bC}{Fi}] => [aAqQ\\u00DF\\uFB01{ss}{bc}{fi}]

(Here foldCase(x) refers to the operation u_strFoldCase, and a
== b denotes that the contents are the same, not pointer
comparison.)

A frozen set will not be modified.

@param attribute bitmask for attributes to close over.
Currently only the USET_CASE bit is supported.  Any undefined bits
are ignored.
@return a reference to this set.
@stable ICU 4.2
```

<a id="sym-1828120"></a>

## U_FINAL::removeAllStrings

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1379 · prototype

```
UnicodeSet & U_FINAL::removeAllStrings()
```

Комментарий исходника

```
Remove all strings from this set.

@return a reference to this set.
@stable ICU 4.2
```

<a id="sym-1828121"></a>

## U_FINAL::getRangeCount

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1388 · prototype

```
int32_t U_FINAL::getRangeCount(void) const
```

Комментарий исходника

```
Iteration method that returns the number of ranges contained in
this set.
@see #getRangeStart
@see #getRangeEnd
@stable ICU 2.4
```

<a id="sym-1828122"></a>

## U_FINAL::getRangeStart

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1397 · prototype

```
UChar32 U_FINAL::getRangeStart(int32_t index) const
```

Комментарий исходника

```
Iteration method that returns the first character in the
specified range of this set.
@see #getRangeCount
@see #getRangeEnd
@stable ICU 2.4
```

<a id="sym-1828123"></a>

## U_FINAL::getRangeEnd

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1406 · prototype

```
UChar32 U_FINAL::getRangeEnd(int32_t index) const
```

Комментарий исходника

```
Iteration method that returns the last character in the
specified range of this set.
@see #getRangeStart
@see #getRangeEnd
@stable ICU 2.4
```

<a id="sym-1828124"></a>

## U_FINAL::serialize

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1456 · prototype

```
int32_t U_FINAL::serialize(uint16_t * dest,int32_t destCapacity,UErrorCode & ec) const
```

Комментарий исходника

```
Serializes this set into an array of 16-bit integers.  Serialization
(currently) only records the characters in the set; multicharacter
strings are ignored.

The array has following format (each line is one 16-bit
integer):

 length     = (n+2*m) | (m!=0?0x8000:0)
 bmpLength  = n; present if m!=0
 bmp[0]
 bmp[1]
 ...
 bmp[n-1]
 supp-high[0]
 supp-low[0]
 supp-high[1]
 supp-low[1]
 ...
 supp-high[m-1]
 supp-low[m-1]

The array starts with a header.  After the header are n bmp
code points, then m supplementary code points.  Either n or m
or both may be zero.  n+2*m is always <= 0x7FFF.

If there are no supplementary characters (if m==0) then the
header is one 16-bit integer, 'length', with value n.

If there are supplementary characters (if m!=0) then the header
is two 16-bit integers.  The first, 'length', has value
(n+2*m)|0x8000.  The second, 'bmpLength', has value n.

After the header the code points are stored in ascending order.
Supplementary code points are stored as most significant 16
bits followed by least significant 16 bits.

@param dest pointer to buffer of destCapacity 16-bit integers.
May be NULL only if destCapacity is zero.
@param destCapacity size of dest, or zero.  Must not be negative.
@param ec error code.  Will be set to U_INDEX_OUTOFBOUNDS_ERROR
if n+2*m > 0x7FFF.  Will be set to U_BUFFER_OVERFLOW_ERROR if
n+2*m+(m!=0?2:1) > destCapacity.
@return the total length of the serialized format, including
the header, that is, n+2*m+(m!=0?2:1), or 0 on error other
than U_BUFFER_OVERFLOW_ERROR.
@stable ICU 2.4
```

<a id="sym-1828125"></a>

## U_FINAL::compact

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1464 · prototype

```
UnicodeSet & U_FINAL::compact()
```

Комментарий исходника

```
Reallocate this objects internal structures to take up the least
possible space, without changing this object's value.
A frozen set will not be modified.
@stable ICU 2.4
```

<a id="sym-1828126"></a>

## U_FINAL::getStaticClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1477 · prototype

```
UClassID U_EXPORT2 U_FINAL::getStaticClassID(void)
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

<a id="sym-1828127"></a>

## U_FINAL::getDynamicClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1487 · prototype

```
UClassID U_FINAL::getDynamicClassID(void) const
```

Комментарий исходника

```
Implement UnicodeFunctor API.

@return The class ID for this object. All objects of a given
class have the same class ID.  Objects of other classes have
different class IDs.
@stable ICU 2.4
```

<a id="sym-1828128"></a>

## U_FINAL::getString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1495 · prototype

```
const UnicodeString * U_FINAL::getString(int32_t index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1828129"></a>

## U_FINAL::matchesIndexValue

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1508 · prototype

```
UBool U_FINAL::matchesIndexValue(uint8_t v) const
```

Комментарий исходника

```
Returns <tt>true</tt> if this set contains any character whose low byte
is the given value.  This is used by <tt>RuleBasedTransliterator</tt> for
indexing.
```

<a id="sym-1828130"></a>

## U_FINAL::UnicodeSet

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1517 · prototype

```
U_FINAL::UnicodeSet(const UnicodeSet & o,UBool)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828131"></a>

## U_FINAL::copyFrom

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1518 · prototype

```
UnicodeSet & U_FINAL::copyFrom(const UnicodeSet & o,UBool asThawed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828132"></a>

## U_FINAL::applyPatternIgnoreSpace

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1524 · prototype

```
void U_FINAL::applyPatternIgnoreSpace(const UnicodeString & pattern,ParsePosition & pos,const SymbolTable * symbols,UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828133"></a>

## U_FINAL::applyPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1529 · prototype

```
void U_FINAL::applyPattern(RuleCharacterIterator & chars,const SymbolTable * symbols,UnicodeString & rebuiltPat,uint32_t options,UnicodeSet & (UnicodeSet::* caseClosure)(int32_t attribute),int32_t depth,UErrorCode & ec)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 77](symbols-1827.md#sym-1826541)

<a id="sym-1828134"></a>

## U_FINAL::nextCapacity

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1541 · prototype

```
int32_t U_FINAL::nextCapacity(int32_t minCapacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828135"></a>

## U_FINAL::ensureCapacity

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1543 · prototype

```
bool U_FINAL::ensureCapacity(int32_t newLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828136"></a>

## U_FINAL::ensureBufferCapacity

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1545 · prototype

```
bool U_FINAL::ensureBufferCapacity(int32_t newLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828137"></a>

## U_FINAL::swapBuffers

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1547 · prototype

```
void U_FINAL::swapBuffers(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828138"></a>

## U_FINAL::allocateStrings

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1549 · prototype

```
UBool U_FINAL::allocateStrings(UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828139"></a>

## U_FINAL::hasStrings

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1550 · prototype

```
UBool U_FINAL::hasStrings() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1828140"></a>

## U_FINAL::stringsSize

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1551 · prototype

```
int32_t U_FINAL::stringsSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1828141"></a>

## U_FINAL::stringsContains

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1552 · prototype

```
UBool U_FINAL::stringsContains(const UnicodeString & s) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1828142"></a>

## U_FINAL::_toPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1554 · prototype

```
UnicodeString & U_FINAL::_toPattern(UnicodeString & result,UBool escapeUnprintable) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1828143"></a>

## U_FINAL::_generatePattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1557 · prototype

```
UnicodeString & U_FINAL::_generatePattern(UnicodeString & result,UBool escapeUnprintable) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1828144"></a>

## U_FINAL::_appendToPat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1560 · prototype

```
void U_FINAL::_appendToPat(UnicodeString & buf,const UnicodeString & s,UBool escapeUnprintable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828145"></a>

## U_FINAL::_appendToPat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1562 · prototype

```
void U_FINAL::_appendToPat(UnicodeString & buf,UChar32 c,UBool escapeUnprintable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828146"></a>

## U_FINAL::exclusiveOr

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1568 · prototype

```
void U_FINAL::exclusiveOr(const UChar32 * other,int32_t otherLen,int8_t polarity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828147"></a>

## U_FINAL::add

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1570 · prototype

```
void U_FINAL::add(const UChar32 * other,int32_t otherLen,int8_t polarity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828148"></a>

## U_FINAL::retain

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1572 · prototype

```
void U_FINAL::retain(const UChar32 * other,int32_t otherLen,int8_t polarity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828149"></a>

## U_FINAL::resemblesPropertyPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1579 · prototype

```
UBool U_FINAL::resemblesPropertyPattern(const UnicodeString & pattern,int32_t pos)
```

Комментарий исходника

```
Return true if the given position, in the given pattern, appears
to be the start of a property set pattern [:foo:], \\p{foo}, or
\\P{foo}, or \\N{name}.
```

<a id="sym-1828150"></a>

## U_FINAL::resemblesPropertyPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1582 · prototype

```
UBool U_FINAL::resemblesPropertyPattern(RuleCharacterIterator & chars,int32_t iterOpts)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828151"></a>

## U_FINAL::applyPropertyPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1624 · prototype

```
UnicodeSet & U_FINAL::applyPropertyPattern(const UnicodeString & pattern,ParsePosition & ppos,UErrorCode & ec)
```

Комментарий исходника

```
Parse the given property pattern at the given parse position
and set this UnicodeSet to the result.

The original design document is out of date, but still useful.
Ignore the property and value names:
http://source.icu-project.org/repos/icu/icuhtml/trunk/design/unicodeset_properties.html

Recognized syntax:

[:foo:] [:^foo:] - white space not allowed within "[:" or ":]"
\\p{foo} \\P{foo}  - white space not allowed within "\\p" or "\\P"
\\N{name}         - white space not allowed within "\\N"

Other than the above restrictions, Unicode Pattern_White_Space characters are ignored.
Case is ignored except in "\\p" and "\\P" and "\\N".  In 'name' leading
and trailing space is deleted, and internal runs of whitespace
are collapsed to a single space.

We support binary properties, enumerated properties, and the
following non-enumerated properties:

 Numeric_Value
 Name
 Unicode_1_Name

@param pattern the pattern string
@param ppos on entry, the position at which to begin parsing.
This should be one of the locations marked '^':

  [:blah:]     \\p{blah}     \\P{blah}     \\N{name}
  ^       %    ^       %    ^       %    ^       %

On return, the position after the last character parsed, that is,
the locations marked '%'.  If the parse fails, ppos is returned
unchanged.
@param ec status
@return a reference to this.
```

<a id="sym-1828152"></a>

## U_FINAL::applyPropertyPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1628 · prototype

```
void U_FINAL::applyPropertyPattern(RuleCharacterIterator & chars,UnicodeString & rebuiltPat,UErrorCode & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828153"></a>

## U_FINAL::getInclusions

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1632 · prototype

```
const UnicodeSet * U_FINAL::getInclusions(int32_t src,UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828154"></a>

## U_FINAL::applyFilter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1649 · prototype

```
void U_FINAL::applyFilter(Filter filter,void * context,const UnicodeSet * inclusions,UErrorCode & status)
```

Комментарий исходника

```
Given a filter, set this UnicodeSet to the code points
contained by that filter.  The filter MUST be
property-conformant.  That is, if it returns value v for one
code point, then it must return v for all affiliated code
points, as defined by the inclusions list.  See
getInclusions().
src is a UPropertySource value.
```

<a id="sym-1828155"></a>

## U_FINAL::applyIntPropertyValue

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1655 · prototype

```
void U_FINAL::applyIntPropertyValue(const UCPMap * map,UCPMapValueFilter * filter,const void * context,UErrorCode & errorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828156"></a>

## U_FINAL::setPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1663 · function

```
void U_FINAL::setPattern(const UnicodeString & newPat)
```

AST · строки 1663–1665

```
1664 Вызывает setPattern(newPat.getBuffer(), newPat.length())
```

<a id="sym-1828157"></a>

## U_FINAL::setPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1666 · prototype

```
void U_FINAL::setPattern(const char16_t * newPat,int32_t newPatLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828158"></a>

## U_FINAL::releasePattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1670 · prototype

```
void U_FINAL::releasePattern()
```

Комментарий исходника

```
Release existing cached pattern.
```

<a id="sym-1828159"></a>

## UnicodeSet::operator !=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1677 · function

```
UBool UnicodeSet::operator !=(const UnicodeSet & o) const
```

AST · строки 1677–1679

```
1678 Возвращает !operator==(o)
```

<a id="sym-1828160"></a>

## UnicodeSet::isFrozen

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1681 · function

```
UBool UnicodeSet::isFrozen() const
```

AST · строки 1681–1683

```
1682 Возвращает (UBool)(bmpSet!=NULL || stringSpan!=NULL)
```

<a id="sym-1828161"></a>

## UnicodeSet::containsSome

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1685 · function

```
UBool UnicodeSet::containsSome(UChar32 start,UChar32 end) const
```

AST · строки 1685–1687

```
1686 Возвращает !containsNone(start, end)
```

<a id="sym-1828162"></a>

## UnicodeSet::containsSome

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1689 · function

```
UBool UnicodeSet::containsSome(const UnicodeSet & s) const
```

AST · строки 1689–1691

```
1690 Возвращает !containsNone(s)
```

<a id="sym-1828163"></a>

## UnicodeSet::containsSome

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1693 · function

```
UBool UnicodeSet::containsSome(const UnicodeString & s) const
```

AST · строки 1693–1695

```
1694 Возвращает !containsNone(s)
```

<a id="sym-1828164"></a>

## UnicodeSet::isBogus

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1697 · function

```
UBool UnicodeSet::isBogus() const
```

AST · строки 1697–1699

```
1698 Возвращает (UBool)(fFlags & kIsBogus)
```

<a id="sym-1828165"></a>

## UnicodeSet::fromUSet

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1701 · function

```
UnicodeSet * UnicodeSet::fromUSet(USet * uset)
```

AST · строки 1701–1703

```
1702 Возвращает reinterpret_cast<UnicodeSet *>(uset)
```

<a id="sym-1828166"></a>

## UnicodeSet::fromUSet

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1705 · function

```
const UnicodeSet * UnicodeSet::fromUSet(const USet * uset)
```

AST · строки 1705–1707

```
1706 Возвращает reinterpret_cast<const UnicodeSet *>(uset)
```

<a id="sym-1828167"></a>

## UnicodeSet::toUSet

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1709 · function

```
USet * UnicodeSet::toUSet()
```

AST · строки 1709–1711

```
1710 Возвращает reinterpret_cast<USet *>(this)
```

<a id="sym-1828168"></a>

## UnicodeSet::toUSet

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1713 · function

```
const USet * UnicodeSet::toUSet() const
```

AST · строки 1713–1715

```
1714 Возвращает reinterpret_cast<const USet *>(this)
```

<a id="sym-1828169"></a>

## UnicodeSet::span

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1717 · function

```
int32_t UnicodeSet::span(const UnicodeString & s,int32_t start,USetSpanCondition spanCondition) const
```

AST · строки 1717–1725

```
1718 Объявляет — int32_t sLength=s.length();
1719 Если (start<0)
1720   Записывает в start значение 0
1721 Иначе
1721   Если (start>sLength)
1722     Записывает в start значение sLength
1724 Возвращает start+span(s.getBuffer()+start, sLength-start, spanCondition)
```

<a id="sym-1828170"></a>

## UnicodeSet::spanBack

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uniset.h, строка 1727 · function

```
int32_t UnicodeSet::spanBack(const UnicodeString & s,int32_t limit,USetSpanCondition spanCondition) const
```

AST · строки 1727–1735

```
1728 Объявляет — int32_t sLength=s.length();
1729 Если (limit<0)
1730   Записывает в limit значение 0
1731 Иначе
1731   Если (limit>sLength)
1732     Записывает в limit значение sLength
1734 Возвращает spanBack(s.getBuffer(), limit, spanCondition)
```

<a id="sym-1828171"></a>

## u_strlen

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 46 · prototype

```
U_STABLE int32_t U_EXPORT2 u_strlen(const UChar * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828172"></a>

## UnicodeString::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 322 · prototype

```
UBool UnicodeString::operator ==(const UnicodeString & text) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828433)

Комментарий исходника

```
Equality operator. Performs only bitwise comparison.
@param text The UnicodeString to compare to this one.
@return TRUE if `text` contains the same characters as this one,
FALSE otherwise.
@stable ICU 2.0
```

<a id="sym-1828173"></a>

## UnicodeString::operator !=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 331 · prototype

```
UBool UnicodeString::operator !=(const UnicodeString & text) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828434)

Комментарий исходника

```
Inequality operator. Performs only bitwise comparison.
@param text The UnicodeString to compare to this one.
@return FALSE if `text` contains the same characters as this one,
TRUE otherwise.
@stable ICU 2.0
```

<a id="sym-1828174"></a>

## UnicodeString::operator >

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 340 · prototype

```
UBool UnicodeString::operator >(const UnicodeString & text) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828435)

Комментарий исходника

```
Greater than operator. Performs only bitwise comparison.
@param text The UnicodeString to compare to this one.
@return TRUE if the characters in this are bitwise
greater than the characters in `text`, FALSE otherwise
@stable ICU 2.0
```

<a id="sym-1828175"></a>

## UnicodeString::operator <

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 349 · prototype

```
UBool UnicodeString::operator <(const UnicodeString & text) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828436)

Комментарий исходника

```
Less than operator. Performs only bitwise comparison.
@param text The UnicodeString to compare to this one.
@return TRUE if the characters in this are bitwise
less than the characters in `text`, FALSE otherwise
@stable ICU 2.0
```

<a id="sym-1828176"></a>

## UnicodeString::operator >=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 358 · prototype

```
UBool UnicodeString::operator >=(const UnicodeString & text) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828437)

Комментарий исходника

```
Greater than or equal operator. Performs only bitwise comparison.
@param text The UnicodeString to compare to this one.
@return TRUE if the characters in this are bitwise
greater than or equal to the characters in `text`, FALSE otherwise
@stable ICU 2.0
```

<a id="sym-1828177"></a>

## UnicodeString::operator <=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 367 · prototype

```
UBool UnicodeString::operator <=(const UnicodeString & text) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828438)

Комментарий исходника

```
Less than or equal operator. Performs only bitwise comparison.
@param text The UnicodeString to compare to this one.
@return TRUE if the characters in this are bitwise
less than or equal to the characters in `text`, FALSE otherwise
@stable ICU 2.0
```

<a id="sym-1828178"></a>

## UnicodeString::compare

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 380 · prototype

```
int8_t UnicodeString::compare(const UnicodeString & text) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828439)

Комментарий исходника

```
Compare the characters bitwise in this UnicodeString to
the characters in `text`.
@param text The UnicodeString to compare to this one.
@return The result of bitwise character comparison: 0 if this
contains the same characters as `text`, -1 if the characters in
this are bitwise less than the characters in `text`, +1 if the
characters in this are bitwise greater than the characters
in `text`.
@stable ICU 2.0
```

<a id="sym-1828179"></a>

## UnicodeString::compare

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 397 · prototype

```
int8_t UnicodeString::compare(int32_t start,int32_t length,const UnicodeString & text) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828440)

Комментарий исходника

```
Compare the characters bitwise in the range
[`start`, `start + length`) with the characters
in the **entire string** `text`.
(The parameters "start" and "length" are not applied to the other text "text".)
@param start the offset at which the compare operation begins
@param length the number of characters of text to compare.
@param text the other text to be compared against this string.
@return The result of bitwise character comparison: 0 if this
contains the same characters as `text`, -1 if the characters in
this are bitwise less than the characters in `text`, +1 if the
characters in this are bitwise greater than the characters
in `text`.
@stable ICU 2.0
```

<a id="sym-1828180"></a>

## UnicodeString::compare

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 418 · prototype

```
int8_t UnicodeString::compare(int32_t start,int32_t length,const UnicodeString & srcText,int32_t srcStart,int32_t srcLength) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828442)

Комментарий исходника

```
Compare the characters bitwise in the range
[`start`, `start + length`) with the characters
in `srcText` in the range
[`srcStart`, `srcStart + srcLength`).
@param start the offset at which the compare operation begins
@param length the number of characters in this to compare.
@param srcText the text to be compared
@param srcStart the offset into `srcText` to start comparison
@param srcLength the number of characters in `src` to compare
@return The result of bitwise character comparison: 0 if this
contains the same characters as `srcText`, -1 if the characters in
this are bitwise less than the characters in `srcText`, +1 if the
characters in this are bitwise greater than the characters
in `srcText`.
@stable ICU 2.0
```

<a id="sym-1828181"></a>

## UnicodeString::compare

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 436 · prototype

```
int8_t UnicodeString::compare(ConstChar16Ptr srcChars,int32_t srcLength) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828441)

Комментарий исходника

```
Compare the characters bitwise in this UnicodeString with the first
`srcLength` characters in `srcChars`.
@param srcChars The characters to compare to this UnicodeString.
@param srcLength the number of characters in `srcChars` to compare
@return The result of bitwise character comparison: 0 if this
contains the same characters as `srcChars`, -1 if the characters in
this are bitwise less than the characters in `srcChars`, +1 if the
characters in this are bitwise greater than the characters
in `srcChars`.
@stable ICU 2.0
```

<a id="sym-1828182"></a>

## UnicodeString::compare

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 453 · prototype

```
int8_t UnicodeString::compare(int32_t start,int32_t length,const char16_t * srcChars) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828443)

Комментарий исходника

```
Compare the characters bitwise in the range
[`start`, `start + length`) with the first
`length` characters in `srcChars`
@param start the offset at which the compare operation begins
@param length the number of characters to compare.
@param srcChars the characters to be compared
@return The result of bitwise character comparison: 0 if this
contains the same characters as `srcChars`, -1 if the characters in
this are bitwise less than the characters in `srcChars`, +1 if the
characters in this are bitwise greater than the characters
in `srcChars`.
@stable ICU 2.0
```

<a id="sym-1828183"></a>

## UnicodeString::compare

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 474 · prototype

```
int8_t UnicodeString::compare(int32_t start,int32_t length,const char16_t * srcChars,int32_t srcStart,int32_t srcLength) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828444)

Комментарий исходника

```
Compare the characters bitwise in the range
[`start`, `start + length`) with the characters
in `srcChars` in the range
[`srcStart`, `srcStart + srcLength`).
@param start the offset at which the compare operation begins
@param length the number of characters in this to compare
@param srcChars the characters to be compared
@param srcStart the offset into `srcChars` to start comparison
@param srcLength the number of characters in `srcChars` to compare
@return The result of bitwise character comparison: 0 if this
contains the same characters as `srcChars`, -1 if the characters in
this are bitwise less than the characters in `srcChars`, +1 if the
characters in this are bitwise greater than the characters
in `srcChars`.
@stable ICU 2.0
```

<a id="sym-1828184"></a>

## UnicodeString::compareBetween

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 497 · prototype

```
int8_t UnicodeString::compareBetween(int32_t start,int32_t limit,const UnicodeString & srcText,int32_t srcStart,int32_t srcLimit) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828445)

Комментарий исходника

```
Compare the characters bitwise in the range
[`start`, `limit`) with the characters
in `srcText` in the range
[`srcStart`, `srcLimit`).
@param start the offset at which the compare operation begins
@param limit the offset immediately following the compare operation
@param srcText the text to be compared
@param srcStart the offset into `srcText` to start comparison
@param srcLimit the offset into `srcText` to limit comparison
@return The result of bitwise character comparison: 0 if this
contains the same characters as `srcText`, -1 if the characters in
this are bitwise less than the characters in `srcText`, +1 if the
characters in this are bitwise greater than the characters
in `srcText`.
@stable ICU 2.0
```

<a id="sym-1828185"></a>

## UnicodeString::compareCodePointOrder

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 520 · prototype

```
int8_t UnicodeString::compareCodePointOrder(const UnicodeString & text) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828447)

Комментарий исходника

```
Compare two Unicode strings in code point order.
The result may be different from the results of compare(), operator<, etc.
if supplementary characters are present:

In UTF-16, supplementary characters (with code points U+10000 and above) are
stored with pairs of surrogate code units. These have values from 0xd800 to 0xdfff,
which means that they compare as less than some other BMP characters like U+feff.
This function compares Unicode strings in code point order.
If either of the UTF-16 strings is malformed (i.e., it contains unpaired surrogates), then the result is not defined.

@param text Another string to compare this one to.
@return a negative/zero/positive integer corresponding to whether
this string is less than/equal to/greater than the second one
in code point order
@stable ICU 2.0
```

<a id="sym-1828186"></a>

## UnicodeString::compareCodePointOrder

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 541 · prototype

```
int8_t UnicodeString::compareCodePointOrder(int32_t start,int32_t length,const UnicodeString & srcText) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828448)

Комментарий исходника

```
Compare two Unicode strings in code point order.
The result may be different from the results of compare(), operator<, etc.
if supplementary characters are present:

In UTF-16, supplementary characters (with code points U+10000 and above) are
stored with pairs of surrogate code units. These have values from 0xd800 to 0xdfff,
which means that they compare as less than some other BMP characters like U+feff.
This function compares Unicode strings in code point order.
If either of the UTF-16 strings is malformed (i.e., it contains unpaired surrogates), then the result is not defined.

@param start The start offset in this string at which the compare operation begins.
@param length The number of code units from this string to compare.
@param srcText Another string to compare this one to.
@return a negative/zero/positive integer corresponding to whether
this string is less than/equal to/greater than the second one
in code point order
@stable ICU 2.0
```

<a id="sym-1828187"></a>

## UnicodeString::compareCodePointOrder

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 566 · prototype

```
int8_t UnicodeString::compareCodePointOrder(int32_t start,int32_t length,const UnicodeString & srcText,int32_t srcStart,int32_t srcLength) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828450)

Комментарий исходника

```
Compare two Unicode strings in code point order.
The result may be different from the results of compare(), operator<, etc.
if supplementary characters are present:

In UTF-16, supplementary characters (with code points U+10000 and above) are
stored with pairs of surrogate code units. These have values from 0xd800 to 0xdfff,
which means that they compare as less than some other BMP characters like U+feff.
This function compares Unicode strings in code point order.
If either of the UTF-16 strings is malformed (i.e., it contains unpaired surrogates), then the result is not defined.

@param start The start offset in this string at which the compare operation begins.
@param length The number of code units from this string to compare.
@param srcText Another string to compare this one to.
@param srcStart The start offset in that string at which the compare operation begins.
@param srcLength The number of code units from that string to compare.
@return a negative/zero/positive integer corresponding to whether
this string is less than/equal to/greater than the second one
in code point order
@stable ICU 2.0
```

<a id="sym-1828188"></a>

## UnicodeString::compareCodePointOrder

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 590 · prototype

```
int8_t UnicodeString::compareCodePointOrder(ConstChar16Ptr srcChars,int32_t srcLength) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828449)

Комментарий исходника

```
Compare two Unicode strings in code point order.
The result may be different from the results of compare(), operator<, etc.
if supplementary characters are present:

In UTF-16, supplementary characters (with code points U+10000 and above) are
stored with pairs of surrogate code units. These have values from 0xd800 to 0xdfff,
which means that they compare as less than some other BMP characters like U+feff.
This function compares Unicode strings in code point order.
If either of the UTF-16 strings is malformed (i.e., it contains unpaired surrogates), then the result is not defined.

@param srcChars A pointer to another string to compare this one to.
@param srcLength The number of code units from that string to compare.
@return a negative/zero/positive integer corresponding to whether
this string is less than/equal to/greater than the second one
in code point order
@stable ICU 2.0
```

<a id="sym-1828189"></a>

## UnicodeString::compareCodePointOrder

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 612 · prototype

```
int8_t UnicodeString::compareCodePointOrder(int32_t start,int32_t length,const char16_t * srcChars) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828451)

Комментарий исходника

```
Compare two Unicode strings in code point order.
The result may be different from the results of compare(), operator<, etc.
if supplementary characters are present:

In UTF-16, supplementary characters (with code points U+10000 and above) are
stored with pairs of surrogate code units. These have values from 0xd800 to 0xdfff,
which means that they compare as less than some other BMP characters like U+feff.
This function compares Unicode strings in code point order.
If either of the UTF-16 strings is malformed (i.e., it contains unpaired surrogates), then the result is not defined.

@param start The start offset in this string at which the compare operation begins.
@param length The number of code units from this string to compare.
@param srcChars A pointer to another string to compare this one to.
@return a negative/zero/positive integer corresponding to whether
this string is less than/equal to/greater than the second one
in code point order
@stable ICU 2.0
```

<a id="sym-1828190"></a>

## UnicodeString::compareCodePointOrder

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 637 · prototype

```
int8_t UnicodeString::compareCodePointOrder(int32_t start,int32_t length,const char16_t * srcChars,int32_t srcStart,int32_t srcLength) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828452)

Комментарий исходника

```
Compare two Unicode strings in code point order.
The result may be different from the results of compare(), operator<, etc.
if supplementary characters are present:

In UTF-16, supplementary characters (with code points U+10000 and above) are
stored with pairs of surrogate code units. These have values from 0xd800 to 0xdfff,
which means that they compare as less than some other BMP characters like U+feff.
This function compares Unicode strings in code point order.
If either of the UTF-16 strings is malformed (i.e., it contains unpaired surrogates), then the result is not defined.

@param start The start offset in this string at which the compare operation begins.
@param length The number of code units from this string to compare.
@param srcChars A pointer to another string to compare this one to.
@param srcStart The start offset in that string at which the compare operation begins.
@param srcLength The number of code units from that string to compare.
@return a negative/zero/positive integer corresponding to whether
this string is less than/equal to/greater than the second one
in code point order
@stable ICU 2.0
```

<a id="sym-1828191"></a>

## UnicodeString::compareCodePointOrderBetween

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 664 · prototype

```
int8_t UnicodeString::compareCodePointOrderBetween(int32_t start,int32_t limit,const UnicodeString & srcText,int32_t srcStart,int32_t srcLimit) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828453)

Комментарий исходника

```
Compare two Unicode strings in code point order.
The result may be different from the results of compare(), operator<, etc.
if supplementary characters are present:

In UTF-16, supplementary characters (with code points U+10000 and above) are
stored with pairs of surrogate code units. These have values from 0xd800 to 0xdfff,
which means that they compare as less than some other BMP characters like U+feff.
This function compares Unicode strings in code point order.
If either of the UTF-16 strings is malformed (i.e., it contains unpaired surrogates), then the result is not defined.

@param start The start offset in this string at which the compare operation begins.
@param limit The offset after the last code unit from this string to compare.
@param srcText Another string to compare this one to.
@param srcStart The start offset in that string at which the compare operation begins.
@param srcLimit The offset after the last code unit from that string to compare.
@return a negative/zero/positive integer corresponding to whether
this string is less than/equal to/greater than the second one
in code point order
@stable ICU 2.0
```

<a id="sym-1828192"></a>

## UnicodeString::caseCompare

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 688 · prototype

```
int8_t UnicodeString::caseCompare(const UnicodeString & text,uint32_t options) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828455)

Комментарий исходника

```
Compare two strings case-insensitively using full case folding.
This is equivalent to this->foldCase(options).compare(text.foldCase(options)).

@param text Another string to compare this one to.
@param options A bit set of options:
  - U_FOLD_CASE_DEFAULT or 0 is used for default options:
    Comparison in code unit order with default case folding.

  - U_COMPARE_CODE_POINT_ORDER
    Set to choose code point order instead of code unit order
    (see u_strCompare for details).

  - U_FOLD_CASE_EXCLUDE_SPECIAL_I

@return A negative, zero, or positive integer indicating the comparison result.
@stable ICU 2.0
```

<a id="sym-1828193"></a>

## UnicodeString::caseCompare

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 710 · prototype

```
int8_t UnicodeString::caseCompare(int32_t start,int32_t length,const UnicodeString & srcText,uint32_t options) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828456)

Комментарий исходника

```
Compare two strings case-insensitively using full case folding.
This is equivalent to this->foldCase(options).compare(srcText.foldCase(options)).

@param start The start offset in this string at which the compare operation begins.
@param length The number of code units from this string to compare.
@param srcText Another string to compare this one to.
@param options A bit set of options:
  - U_FOLD_CASE_DEFAULT or 0 is used for default options:
    Comparison in code unit order with default case folding.

  - U_COMPARE_CODE_POINT_ORDER
    Set to choose code point order instead of code unit order
    (see u_strCompare for details).

  - U_FOLD_CASE_EXCLUDE_SPECIAL_I

@return A negative, zero, or positive integer indicating the comparison result.
@stable ICU 2.0
```

<a id="sym-1828194"></a>

## UnicodeString::caseCompare

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 737 · prototype

```
int8_t UnicodeString::caseCompare(int32_t start,int32_t length,const UnicodeString & srcText,int32_t srcStart,int32_t srcLength,uint32_t options) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828458)

Комментарий исходника

```
Compare two strings case-insensitively using full case folding.
This is equivalent to this->foldCase(options).compare(srcText.foldCase(options)).

@param start The start offset in this string at which the compare operation begins.
@param length The number of code units from this string to compare.
@param srcText Another string to compare this one to.
@param srcStart The start offset in that string at which the compare operation begins.
@param srcLength The number of code units from that string to compare.
@param options A bit set of options:
  - U_FOLD_CASE_DEFAULT or 0 is used for default options:
    Comparison in code unit order with default case folding.

  - U_COMPARE_CODE_POINT_ORDER
    Set to choose code point order instead of code unit order
    (see u_strCompare for details).

  - U_FOLD_CASE_EXCLUDE_SPECIAL_I

@return A negative, zero, or positive integer indicating the comparison result.
@stable ICU 2.0
```

<a id="sym-1828195"></a>

## UnicodeString::caseCompare

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 763 · prototype

```
int8_t UnicodeString::caseCompare(ConstChar16Ptr srcChars,int32_t srcLength,uint32_t options) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828457)

Комментарий исходника

```
Compare two strings case-insensitively using full case folding.
This is equivalent to this->foldCase(options).compare(srcChars.foldCase(options)).

@param srcChars A pointer to another string to compare this one to.
@param srcLength The number of code units from that string to compare.
@param options A bit set of options:
  - U_FOLD_CASE_DEFAULT or 0 is used for default options:
    Comparison in code unit order with default case folding.

  - U_COMPARE_CODE_POINT_ORDER
    Set to choose code point order instead of code unit order
    (see u_strCompare for details).

  - U_FOLD_CASE_EXCLUDE_SPECIAL_I

@return A negative, zero, or positive integer indicating the comparison result.
@stable ICU 2.0
```

<a id="sym-1828196"></a>

## UnicodeString::caseCompare

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 787 · prototype

```
int8_t UnicodeString::caseCompare(int32_t start,int32_t length,const char16_t * srcChars,uint32_t options) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828459)

Комментарий исходника

```
Compare two strings case-insensitively using full case folding.
This is equivalent to this->foldCase(options).compare(srcChars.foldCase(options)).

@param start The start offset in this string at which the compare operation begins.
@param length The number of code units from this string to compare.
@param srcChars A pointer to another string to compare this one to.
@param options A bit set of options:
  - U_FOLD_CASE_DEFAULT or 0 is used for default options:
    Comparison in code unit order with default case folding.

  - U_COMPARE_CODE_POINT_ORDER
    Set to choose code point order instead of code unit order
    (see u_strCompare for details).

  - U_FOLD_CASE_EXCLUDE_SPECIAL_I

@return A negative, zero, or positive integer indicating the comparison result.
@stable ICU 2.0
```

<a id="sym-1828197"></a>

## UnicodeString::caseCompare

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 814 · prototype

```
int8_t UnicodeString::caseCompare(int32_t start,int32_t length,const char16_t * srcChars,int32_t srcStart,int32_t srcLength,uint32_t options) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828460)

Комментарий исходника

```
Compare two strings case-insensitively using full case folding.
This is equivalent to this->foldCase(options).compare(srcChars.foldCase(options)).

@param start The start offset in this string at which the compare operation begins.
@param length The number of code units from this string to compare.
@param srcChars A pointer to another string to compare this one to.
@param srcStart The start offset in that string at which the compare operation begins.
@param srcLength The number of code units from that string to compare.
@param options A bit set of options:
  - U_FOLD_CASE_DEFAULT or 0 is used for default options:
    Comparison in code unit order with default case folding.

  - U_COMPARE_CODE_POINT_ORDER
    Set to choose code point order instead of code unit order
    (see u_strCompare for details).

  - U_FOLD_CASE_EXCLUDE_SPECIAL_I

@return A negative, zero, or positive integer indicating the comparison result.
@stable ICU 2.0
```

<a id="sym-1828198"></a>

## UnicodeString::caseCompareBetween

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 843 · prototype

```
int8_t UnicodeString::caseCompareBetween(int32_t start,int32_t limit,const UnicodeString & srcText,int32_t srcStart,int32_t srcLimit,uint32_t options) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828461)

Комментарий исходника

```
Compare two strings case-insensitively using full case folding.
This is equivalent to this->foldCase(options).compareBetween(text.foldCase(options)).

@param start The start offset in this string at which the compare operation begins.
@param limit The offset after the last code unit from this string to compare.
@param srcText Another string to compare this one to.
@param srcStart The start offset in that string at which the compare operation begins.
@param srcLimit The offset after the last code unit from that string to compare.
@param options A bit set of options:
  - U_FOLD_CASE_DEFAULT or 0 is used for default options:
    Comparison in code unit order with default case folding.

  - U_COMPARE_CODE_POINT_ORDER
    Set to choose code point order instead of code unit order
    (see u_strCompare for details).

  - U_FOLD_CASE_EXCLUDE_SPECIAL_I

@return A negative, zero, or positive integer indicating the comparison result.
@stable ICU 2.0
```

<a id="sym-1828199"></a>

## UnicodeString::startsWith

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 857 · prototype

```
UBool UnicodeString::startsWith(const UnicodeString & text) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828486)

Комментарий исходника

```
Determine if this starts with the characters in `text`
@param text The text to match.
@return TRUE if this starts with the characters in `text`,
FALSE otherwise
@stable ICU 2.0
```

<a id="sym-1828200"></a>

## UnicodeString::startsWith

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 869 · prototype

```
UBool UnicodeString::startsWith(const UnicodeString & srcText,int32_t srcStart,int32_t srcLength) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828487)

Комментарий исходника

```
Determine if this starts with the characters in `srcText`
in the range [`srcStart`, `srcStart + srcLength`).
@param srcText The text to match.
@param srcStart the offset into `srcText` to start matching
@param srcLength the number of characters in `srcText` to match
@return TRUE if this starts with the characters in `text`,
FALSE otherwise
@stable ICU 2.0
```

<a id="sym-1828201"></a>

## UnicodeString::startsWith

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 881 · prototype

```
UBool UnicodeString::startsWith(ConstChar16Ptr srcChars,int32_t srcLength) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828488)

Комментарий исходника

```
Determine if this starts with the characters in `srcChars`
@param srcChars The characters to match.
@param srcLength the number of characters in `srcChars`
@return TRUE if this starts with the characters in `srcChars`,
FALSE otherwise
@stable ICU 2.0
```

<a id="sym-1828202"></a>

## UnicodeString::startsWith

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 893 · prototype

```
UBool UnicodeString::startsWith(const char16_t * srcChars,int32_t srcStart,int32_t srcLength) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828489)

Комментарий исходника

```
Determine if this ends with the characters in `srcChars`
in the range  [`srcStart`, `srcStart + srcLength`).
@param srcChars The characters to match.
@param srcStart the offset into `srcText` to start matching
@param srcLength the number of characters in `srcChars` to match
@return TRUE if this ends with the characters in `srcChars`, FALSE otherwise
@stable ICU 2.0
```

<a id="sym-1828203"></a>

## UnicodeString::endsWith

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 904 · prototype

```
UBool UnicodeString::endsWith(const UnicodeString & text) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828490)

Комментарий исходника

```
Determine if this ends with the characters in `text`
@param text The text to match.
@return TRUE if this ends with the characters in `text`,
FALSE otherwise
@stable ICU 2.0
```

<a id="sym-1828204"></a>

## UnicodeString::endsWith

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 916 · prototype

```
UBool UnicodeString::endsWith(const UnicodeString & srcText,int32_t srcStart,int32_t srcLength) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828491)

Комментарий исходника

```
Determine if this ends with the characters in `srcText`
in the range [`srcStart`, `srcStart + srcLength`).
@param srcText The text to match.
@param srcStart the offset into `srcText` to start matching
@param srcLength the number of characters in `srcText` to match
@return TRUE if this ends with the characters in `text`,
FALSE otherwise
@stable ICU 2.0
```

<a id="sym-1828205"></a>

## UnicodeString::endsWith

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 928 · prototype

```
UBool UnicodeString::endsWith(ConstChar16Ptr srcChars,int32_t srcLength) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828492)

Комментарий исходника

```
Determine if this ends with the characters in `srcChars`
@param srcChars The characters to match.
@param srcLength the number of characters in `srcChars`
@return TRUE if this ends with the characters in `srcChars`,
FALSE otherwise
@stable ICU 2.0
```

<a id="sym-1828206"></a>

## UnicodeString::endsWith

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 941 · prototype

```
UBool UnicodeString::endsWith(const char16_t * srcChars,int32_t srcStart,int32_t srcLength) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828493)

Комментарий исходника

```
Determine if this ends with the characters in `srcChars`
in the range  [`srcStart`, `srcStart + srcLength`).
@param srcChars The characters to match.
@param srcStart the offset into `srcText` to start matching
@param srcLength the number of characters in `srcChars` to match
@return TRUE if this ends with the characters in `srcChars`,
FALSE otherwise
@stable ICU 2.0
```

<a id="sym-1828207"></a>

## UnicodeString::indexOf

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 956 · prototype

```
int32_t UnicodeString::indexOf(const UnicodeString & text) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828463)

Комментарий исходника

```
Locate in this the first occurrence of the characters in `text`,
using bitwise comparison.
@param text The text to search for.
@return The offset into this of the start of `text`,
or -1 if not found.
@stable ICU 2.0
```

<a id="sym-1828208"></a>

## UnicodeString::indexOf

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 967 · prototype

```
int32_t UnicodeString::indexOf(const UnicodeString & text,int32_t start) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828464)

Комментарий исходника

```
Locate in this the first occurrence of the characters in `text`
starting at offset `start`, using bitwise comparison.
@param text The text to search for.
@param start The offset at which searching will start.
@return The offset into this of the start of `text`,
or -1 if not found.
@stable ICU 2.0
```

<a id="sym-1828209"></a>

## UnicodeString::indexOf

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 981 · prototype

```
int32_t UnicodeString::indexOf(const UnicodeString & text,int32_t start,int32_t length) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828465)

Комментарий исходника

```
Locate in this the first occurrence in the range
[`start`, `start + length`) of the characters
in `text`, using bitwise comparison.
@param text The text to search for.
@param start The offset at which searching will start.
@param length The number of characters to search
@return The offset into this of the start of `text`,
or -1 if not found.
@stable ICU 2.0
```

<a id="sym-1828210"></a>

## UnicodeString::indexOf

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1001 · prototype

```
int32_t UnicodeString::indexOf(const UnicodeString & srcText,int32_t srcStart,int32_t srcLength,int32_t start,int32_t length) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828462)

Комментарий исходника

```
Locate in this the first occurrence in the range
[`start`, `start + length`) of the characters
 in `srcText` in the range
[`srcStart`, `srcStart + srcLength`),
using bitwise comparison.
@param srcText The text to search for.
@param srcStart the offset into `srcText` at which
to start matching
@param srcLength the number of characters in `srcText` to match
@param start the offset into this at which to start matching
@param length the number of characters in this to search
@return The offset into this of the start of `text`,
or -1 if not found.
@stable ICU 2.0
```

<a id="sym-1828211"></a>

## UnicodeString::indexOf

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1018 · prototype

```
int32_t UnicodeString::indexOf(const char16_t * srcChars,int32_t srcLength,int32_t start) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828466)

Комментарий исходника

```
Locate in this the first occurrence of the characters in
`srcChars`
starting at offset `start`, using bitwise comparison.
@param srcChars The text to search for.
@param srcLength the number of characters in `srcChars` to match
@param start the offset into this at which to start matching
@return The offset into this of the start of `text`,
or -1 if not found.
@stable ICU 2.0
```

<a id="sym-1828212"></a>

## UnicodeString::indexOf

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1034 · prototype

```
int32_t UnicodeString::indexOf(ConstChar16Ptr srcChars,int32_t srcLength,int32_t start,int32_t length) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828467)

Комментарий исходника

```
Locate in this the first occurrence in the range
[`start`, `start + length`) of the characters
in `srcChars`, using bitwise comparison.
@param srcChars The text to search for.
@param srcLength the number of characters in `srcChars`
@param start The offset at which searching will start.
@param length The number of characters to search
@return The offset into this of the start of `srcChars`,
or -1 if not found.
@stable ICU 2.0
```

<a id="sym-1828213"></a>

## UnicodeString::indexOf

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1055 · prototype

```
int32_t UnicodeString::indexOf(const char16_t * srcChars,int32_t srcStart,int32_t srcLength,int32_t start,int32_t length) const
```

Комментарий исходника

```
Locate in this the first occurrence in the range
[`start`, `start + length`) of the characters
in `srcChars` in the range
[`srcStart`, `srcStart + srcLength`),
using bitwise comparison.
@param srcChars The text to search for.
@param srcStart the offset into `srcChars` at which
to start matching
@param srcLength the number of characters in `srcChars` to match
@param start the offset into this at which to start matching
@param length the number of characters in this to search
@return The offset into this of the start of `text`,
or -1 if not found.
@stable ICU 2.0
```

<a id="sym-1828214"></a>

## UnicodeString::indexOf

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1068 · prototype

```
int32_t UnicodeString::indexOf(char16_t c) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828470)

Комментарий исходника

```
Locate in this the first occurrence of the BMP code point `c`,
using bitwise comparison.
@param c The code unit to search for.
@return The offset into this of `c`, or -1 if not found.
@stable ICU 2.0
```

<a id="sym-1828215"></a>

## UnicodeString::indexOf

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1078 · prototype

```
int32_t UnicodeString::indexOf(UChar32 c) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828471)

Комментарий исходника

```
Locate in this the first occurrence of the code point `c`,
using bitwise comparison.

@param c The code point to search for.
@return The offset into this of `c`, or -1 if not found.
@stable ICU 2.0
```

<a id="sym-1828216"></a>

## UnicodeString::indexOf

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1088 · prototype

```
int32_t UnicodeString::indexOf(char16_t c,int32_t start) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828472)

Комментарий исходника

```
Locate in this the first occurrence of the BMP code point `c`,
starting at offset `start`, using bitwise comparison.
@param c The code unit to search for.
@param start The offset at which searching will start.
@return The offset into this of `c`, or -1 if not found.
@stable ICU 2.0
```

<a id="sym-1828217"></a>

## UnicodeString::indexOf

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1100 · prototype

```
int32_t UnicodeString::indexOf(UChar32 c,int32_t start) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828473)

Комментарий исходника

```
Locate in this the first occurrence of the code point `c`
starting at offset `start`, using bitwise comparison.

@param c The code point to search for.
@param start The offset at which searching will start.
@return The offset into this of `c`, or -1 if not found.
@stable ICU 2.0
```

<a id="sym-1828218"></a>

## UnicodeString::indexOf

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1113 · prototype

```
int32_t UnicodeString::indexOf(char16_t c,int32_t start,int32_t length) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828468)

Комментарий исходника

```
Locate in this the first occurrence of the BMP code point `c`
in the range [`start`, `start + length`),
using bitwise comparison.
@param c The code unit to search for.
@param start the offset into this at which to start matching
@param length the number of characters in this to search
@return The offset into this of `c`, or -1 if not found.
@stable ICU 2.0
```

<a id="sym-1828219"></a>

## UnicodeString::indexOf

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1128 · prototype

```
int32_t UnicodeString::indexOf(UChar32 c,int32_t start,int32_t length) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828469)

Комментарий исходника

```
Locate in this the first occurrence of the code point `c`
in the range [`start`, `start + length`),
using bitwise comparison.

@param c The code point to search for.
@param start the offset into this at which to start matching
@param length the number of characters in this to search
@return The offset into this of `c`, or -1 if not found.
@stable ICU 2.0
```

<a id="sym-1828220"></a>

## UnicodeString::lastIndexOf

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1140 · prototype

```
int32_t UnicodeString::lastIndexOf(const UnicodeString & text) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828479)

Комментарий исходника

```
Locate in this the last occurrence of the characters in `text`,
using bitwise comparison.
@param text The text to search for.
@return The offset into this of the start of `text`,
or -1 if not found.
@stable ICU 2.0
```

<a id="sym-1828221"></a>

## UnicodeString::lastIndexOf

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1151 · prototype

```
int32_t UnicodeString::lastIndexOf(const UnicodeString & text,int32_t start) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828478)

Комментарий исходника

```
Locate in this the last occurrence of the characters in `text`
starting at offset `start`, using bitwise comparison.
@param text The text to search for.
@param start The offset at which searching will start.
@return The offset into this of the start of `text`,
or -1 if not found.
@stable ICU 2.0
```

<a id="sym-1828222"></a>

## UnicodeString::lastIndexOf

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1165 · prototype

```
int32_t UnicodeString::lastIndexOf(const UnicodeString & text,int32_t start,int32_t length) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828477)

Комментарий исходника

```
Locate in this the last occurrence in the range
[`start`, `start + length`) of the characters
in `text`, using bitwise comparison.
@param text The text to search for.
@param start The offset at which searching will start.
@param length The number of characters to search
@return The offset into this of the start of `text`,
or -1 if not found.
@stable ICU 2.0
```

<a id="sym-1828223"></a>

## UnicodeString::lastIndexOf

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1185 · prototype

```
int32_t UnicodeString::lastIndexOf(const UnicodeString & srcText,int32_t srcStart,int32_t srcLength,int32_t start,int32_t length) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828476)

Комментарий исходника

```
Locate in this the last occurrence in the range
[`start`, `start + length`) of the characters
in `srcText` in the range
[`srcStart`, `srcStart + srcLength`),
using bitwise comparison.
@param srcText The text to search for.
@param srcStart the offset into `srcText` at which
to start matching
@param srcLength the number of characters in `srcText` to match
@param start the offset into this at which to start matching
@param length the number of characters in this to search
@return The offset into this of the start of `text`,
or -1 if not found.
@stable ICU 2.0
```

<a id="sym-1828224"></a>

## UnicodeString::lastIndexOf

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1201 · prototype

```
int32_t UnicodeString::lastIndexOf(const char16_t * srcChars,int32_t srcLength,int32_t start) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828475)

Комментарий исходника

```
Locate in this the last occurrence of the characters in `srcChars`
starting at offset `start`, using bitwise comparison.
@param srcChars The text to search for.
@param srcLength the number of characters in `srcChars` to match
@param start the offset into this at which to start matching
@return The offset into this of the start of `text`,
or -1 if not found.
@stable ICU 2.0
```

<a id="sym-1828225"></a>

## UnicodeString::lastIndexOf

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1217 · prototype

```
int32_t UnicodeString::lastIndexOf(ConstChar16Ptr srcChars,int32_t srcLength,int32_t start,int32_t length) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828474)

Комментарий исходника

```
Locate in this the last occurrence in the range
[`start`, `start + length`) of the characters
in `srcChars`, using bitwise comparison.
@param srcChars The text to search for.
@param srcLength the number of characters in `srcChars`
@param start The offset at which searching will start.
@param length The number of characters to search
@return The offset into this of the start of `srcChars`,
or -1 if not found.
@stable ICU 2.0
```

<a id="sym-1828226"></a>

## UnicodeString::lastIndexOf

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1238 · prototype

```
int32_t UnicodeString::lastIndexOf(const char16_t * srcChars,int32_t srcStart,int32_t srcLength,int32_t start,int32_t length) const
```

Комментарий исходника

```
Locate in this the last occurrence in the range
[`start`, `start + length`) of the characters
in `srcChars` in the range
[`srcStart`, `srcStart + srcLength`),
using bitwise comparison.
@param srcChars The text to search for.
@param srcStart the offset into `srcChars` at which
to start matching
@param srcLength the number of characters in `srcChars` to match
@param start the offset into this at which to start matching
@param length the number of characters in this to search
@return The offset into this of the start of `text`,
or -1 if not found.
@stable ICU 2.0
```

<a id="sym-1828227"></a>

## UnicodeString::lastIndexOf

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1251 · prototype

```
int32_t UnicodeString::lastIndexOf(char16_t c) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828482)

Комментарий исходника

```
Locate in this the last occurrence of the BMP code point `c`,
using bitwise comparison.
@param c The code unit to search for.
@return The offset into this of `c`, or -1 if not found.
@stable ICU 2.0
```

<a id="sym-1828228"></a>

## UnicodeString::lastIndexOf

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1261 · prototype

```
int32_t UnicodeString::lastIndexOf(UChar32 c) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828483)

Комментарий исходника

```
Locate in this the last occurrence of the code point `c`,
using bitwise comparison.

@param c The code point to search for.
@return The offset into this of `c`, or -1 if not found.
@stable ICU 2.0
```

<a id="sym-1828229"></a>

## UnicodeString::lastIndexOf

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1271 · prototype

```
int32_t UnicodeString::lastIndexOf(char16_t c,int32_t start) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828484)

Комментарий исходника

```
Locate in this the last occurrence of the BMP code point `c`
starting at offset `start`, using bitwise comparison.
@param c The code unit to search for.
@param start The offset at which searching will start.
@return The offset into this of `c`, or -1 if not found.
@stable ICU 2.0
```

<a id="sym-1828230"></a>

## UnicodeString::lastIndexOf

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1283 · prototype

```
int32_t UnicodeString::lastIndexOf(UChar32 c,int32_t start) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828485)

Комментарий исходника

```
Locate in this the last occurrence of the code point `c`
starting at offset `start`, using bitwise comparison.

@param c The code point to search for.
@param start The offset at which searching will start.
@return The offset into this of `c`, or -1 if not found.
@stable ICU 2.0
```

<a id="sym-1828231"></a>

## UnicodeString::lastIndexOf

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1296 · prototype

```
int32_t UnicodeString::lastIndexOf(char16_t c,int32_t start,int32_t length) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828480)

Комментарий исходника

```
Locate in this the last occurrence of the BMP code point `c`
in the range [`start`, `start + length`),
using bitwise comparison.
@param c The code unit to search for.
@param start the offset into this at which to start matching
@param length the number of characters in this to search
@return The offset into this of `c`, or -1 if not found.
@stable ICU 2.0
```

<a id="sym-1828232"></a>

## UnicodeString::lastIndexOf

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1311 · prototype

```
int32_t UnicodeString::lastIndexOf(UChar32 c,int32_t start,int32_t length) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828481)

Комментарий исходника

```
Locate in this the last occurrence of the code point `c`
in the range [`start`, `start + length`),
using bitwise comparison.

@param c The code point to search for.
@param start the offset into this at which to start matching
@param length the number of characters in this to search
@return The offset into this of `c`, or -1 if not found.
@stable ICU 2.0
```

<a id="sym-1828233"></a>

## UnicodeString::charAt

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1326 · prototype

```
char16_t UnicodeString::charAt(int32_t offset) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828510)

Комментарий исходника

```
Return the code unit at offset `offset`.
If the offset is not valid (0..length()-1) then U+ffff is returned.
@param offset a valid offset into the text
@return the code unit at offset `offset`
        or 0xffff if the offset is not valid for this string
@stable ICU 2.0
```

<a id="sym-1828234"></a>

## UnicodeString::operator [] 

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1335 · prototype

```
char16_t UnicodeString::operator [] (int32_t offset) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828511)

Комментарий исходника

```
Return the code unit at offset `offset`.
If the offset is not valid (0..length()-1) then U+ffff is returned.
@param offset a valid offset into the text
@return the code unit at offset `offset`
@stable ICU 2.0
```

<a id="sym-1828235"></a>

## UnicodeString::char32At

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1348 · prototype

```
UChar32 UnicodeString::char32At(int32_t offset) const
```

Комментарий исходника

```
Return the code point that contains the code unit
at offset `offset`.
If the offset is not valid (0..length()-1) then U+ffff is returned.
@param offset a valid offset into the text
that indicates the text offset of any of the code units
that will be assembled into a code point (21-bit value) and returned
@return the code point of text at `offset`
        or 0xffff if the offset is not valid for this string
@stable ICU 2.0
```

<a id="sym-1828236"></a>

## UnicodeString::getChar32Start

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1365 · prototype

```
int32_t UnicodeString::getChar32Start(int32_t offset) const
```

Комментарий исходника

```
Adjust a random-access offset so that
it points to the beginning of a Unicode character.
The offset that is passed in points to
any code unit of a code point,
while the returned offset will point to the first code unit
of the same code point.
In UTF-16, if the input offset points to a second surrogate
of a surrogate pair, then the returned offset will point
to the first surrogate.
@param offset a valid offset into one code point of the text
@return offset of the first code unit of the same code point
@see U16_SET_CP_START
@stable ICU 2.0
```

<a id="sym-1828237"></a>

## UnicodeString::getChar32Limit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1383 · prototype

```
int32_t UnicodeString::getChar32Limit(int32_t offset) const
```

Комментарий исходника

```
Adjust a random-access offset so that
it points behind a Unicode character.
The offset that is passed in points behind
any code unit of a code point,
while the returned offset will point behind the last code unit
of the same code point.
In UTF-16, if the input offset points behind the first surrogate
(i.e., to the second surrogate)
of a surrogate pair, then the returned offset will point
behind the second surrogate (i.e., to the first surrogate).
@param offset a valid offset after any code unit of a code point of the text
@return offset of the first code unit after the same code point
@see U16_SET_CP_LIMIT
@stable ICU 2.0
```

<a id="sym-1828238"></a>

## UnicodeString::moveIndex32

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1435 · prototype

```
int32_t UnicodeString::moveIndex32(int32_t index,int32_t delta) const
```

Комментарий исходника

```
Move the code unit index along the string by delta code points.
Interpret the input index as a code unit-based offset into the string,
move the index forward or backward by delta code points, and
return the resulting index.
The input index should point to the first code unit of a code point,
if there is more than one.

Both input and output indexes are code unit-based as for all
string indexes/offsets in ICU (and other libraries, like MBCS char*).
If delta<0 then the index is moved backward (toward the start of the string).
If delta>0 then the index is moved forward (toward the end of the string).

This behaves like CharacterIterator::move32(delta, kCurrent).

Behavior for out-of-bounds indexes:
`moveIndex32` pins the input index to 0..length(), i.e.,
if the input index<0 then it is pinned to 0;
if it is index>length() then it is pinned to length().
Afterwards, the index is moved by `delta` code points
forward or backward,
but no further backward than to 0 and no further forward than to length().
The resulting index return value will be in between 0 and length(), inclusively.

Examples:
\code
    // s has code points 'a' U+10000 'b' U+10ffff U+2029
    UnicodeString s(u"a\U00010000b\U0010ffff\u2029");

    // initial index: position of U+10000
    int32_t index=1;

    // the following examples will all result in index==4, position of U+10ffff

    // skip 2 code points from some position in the string
    index=s.moveIndex32(index, 2); // skips U+10000 and 'b'

    // go to the 3rd code point from the start of s (0-based)
    index=s.moveIndex32(0, 3); // skips 'a', U+10000, and 'b'

    // go to the next-to-last code point of s
    index=s.moveIndex32(s.length(), -2); // backward-skips U+2029 and U+10ffff
\endcode

@param index input code unit index
@param delta (signed) code point count to move the index forward or backward
       in the string
@return the resulting code unit index
@stable ICU 2.0
```

<a id="sym-1828239"></a>

## UnicodeString::extract

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1454 · prototype

```
void UnicodeString::extract(int32_t start,int32_t length,Char16Ptr dst,int32_t dstStart=0) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828504)

Комментарий исходника

```
Copy the characters in the range
[`start`, `start + length`) into the array `dst`,
beginning at `dstStart`.
If the string aliases to `dst` itself as an external buffer,
then extract() will not copy the contents.

@param start offset of first character which will be copied into the array
@param length the number of characters to extract
@param dst array in which to copy characters.  The length of `dst`
must be at least (`dstStart + length`).
@param dstStart the offset in `dst` where the first character
will be extracted
@stable ICU 2.0
```

<a id="sym-1828240"></a>

## UnicodeString::extract

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1481 · prototype

```
int32_t UnicodeString::extract(Char16Ptr dest,int32_t destCapacity,UErrorCode & errorCode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1828241"></a>

## UnicodeString::extract

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1493 · prototype

```
void UnicodeString::extract(int32_t start,int32_t length,UnicodeString & target) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828505)

Комментарий исходника

```
Copy the characters in the range
[`start`, `start + length`) into the  UnicodeString
`target`.
@param start offset of first character which will be copied
@param length the number of characters to extract
@param target UnicodeString into which to copy characters.
@stable ICU 2.0
```

<a id="sym-1828242"></a>

## UnicodeString::extractBetween

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1508 · prototype

```
void UnicodeString::extractBetween(int32_t start,int32_t limit,char16_t * dst,int32_t dstStart=0) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828507)

Комментарий исходника

```
Copy the characters in the range [`start`, `limit`)
into the array `dst`, beginning at `dstStart`.
@param start offset of first character which will be copied into the array
@param limit offset immediately following the last character to be copied
@param dst array in which to copy characters.  The length of `dst`
must be at least (`dstStart + (limit - start)`).
@param dstStart the offset in `dst` where the first character
will be extracted
@stable ICU 2.0
```

<a id="sym-1828243"></a>

## UnicodeString::extractBetween

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1521 · prototype

```
void UnicodeString::extractBetween(int32_t start,int32_t limit,UnicodeString & target) const
```

Комментарий исходника

```
Copy the characters in the range [`start`, `limit`)
into the UnicodeString `target`.  Replaceable API.
@param start offset of first character which will be copied
@param limit offset immediately following the last character to be copied
@param target UnicodeString into which to copy characters.
@stable ICU 2.0
```

<a id="sym-1828244"></a>

## UnicodeString::extract

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1546 · prototype

```
int32_t UnicodeString::extract(int32_t start,int32_t startLength,char * target,int32_t targetCapacity,enum EInvariant inv) const
```

Комментарий исходника

```
Copy the characters in the range
[`start`, `start + startLength`) into an array of characters.
All characters must be invariant (see utypes.h).
Use US_INV as the last, signature-distinguishing parameter.

This function does not write any more than `targetCapacity`
characters but returns the length of the entire output string
so that one can allocate a larger buffer and call the function again
if necessary.
The output string is NUL-terminated if possible.

@param start offset of first character which will be copied
@param startLength the number of characters to extract
@param target the target buffer for extraction, can be NULL
              if targetLength is 0
@param targetCapacity the length of the target buffer
@param inv Signature-distinguishing paramater, use US_INV.
@return the output string length, not including the terminating NUL
@stable ICU 3.2
```

<a id="sym-1828245"></a>

## UnicodeString::extract

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1573 · prototype

```
int32_t UnicodeString::extract(int32_t start,int32_t startLength,char * target,uint32_t targetLength) const
```

Комментарий исходника

```
Copy the characters in the range
[`start`, `start + length`) into an array of characters
in the platform's default codepage.
This function does not write any more than `targetLength`
characters but returns the length of the entire output string
so that one can allocate a larger buffer and call the function again
if necessary.
The output string is NUL-terminated if possible.

@param start offset of first character which will be copied
@param startLength the number of characters to extract
@param target the target buffer for extraction
@param targetLength the length of the target buffer
If `target` is NULL, then the number of bytes required for
`target` is returned.
@return the output string length, not including the terminating NUL
@stable ICU 2.0
```

<a id="sym-1828246"></a>

## UnicodeString::extract

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1607 · prototype

```
int32_t UnicodeString::extract(int32_t start,int32_t startLength,char * target,const char * codepage=0) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828506)

Комментарий исходника

```
Copy the characters in the range
[`start`, `start + length`) into an array of characters
in a specified codepage.
The output string is NUL-terminated.

Recommendation: For invariant-character strings use
extract(int32_t start, int32_t length, char *target, int32_t targetCapacity, enum EInvariant inv) const
because it avoids object code dependencies of UnicodeString on
the conversion code.

@param start offset of first character which will be copied
@param startLength the number of characters to extract
@param target the target buffer for extraction
@param codepage the desired codepage for the characters.  0 has
the special meaning of the default codepage
If `codepage` is an empty string (`""`),
then a simple conversion is performed on the codepage-invariant
subset ("invariant characters") of the platform encoding. See utypes.h.
If `target` is NULL, then the number of bytes required for
`target` is returned. It is assumed that the target is big enough
to fit all of the characters.
@return the output string length, not including the terminating NUL
@stable ICU 2.0
```

<a id="sym-1828247"></a>

## UnicodeString::extract

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1641 · prototype

```
int32_t UnicodeString::extract(int32_t start,int32_t startLength,char * target,uint32_t targetLength,const char * codepage) const
```

Комментарий исходника

```
Copy the characters in the range
[`start`, `start + length`) into an array of characters
in a specified codepage.
This function does not write any more than `targetLength`
characters but returns the length of the entire output string
so that one can allocate a larger buffer and call the function again
if necessary.
The output string is NUL-terminated if possible.

Recommendation: For invariant-character strings use
extract(int32_t start, int32_t length, char *target, int32_t targetCapacity, enum EInvariant inv) const
because it avoids object code dependencies of UnicodeString on
the conversion code.

@param start offset of first character which will be copied
@param startLength the number of characters to extract
@param target the target buffer for extraction
@param targetLength the length of the target buffer
@param codepage the desired codepage for the characters.  0 has
the special meaning of the default codepage
If `codepage` is an empty string (`""`),
then a simple conversion is performed on the codepage-invariant
subset ("invariant characters") of the platform encoding. See utypes.h.
If `target` is NULL, then the number of bytes required for
`target` is returned.
@return the output string length, not including the terminating NUL
@stable ICU 2.0
```

<a id="sym-1828248"></a>

## UnicodeString::extract

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1664 · prototype

```
int32_t UnicodeString::extract(char * dest,int32_t destCapacity,UConverter * cnv,UErrorCode & errorCode) const
```

Комментарий исходника

```
Convert the UnicodeString into a codepage string using an existing UConverter.
The output string is NUL-terminated if possible.

This function avoids the overhead of opening and closing a converter if
multiple strings are extracted.

@param dest destination string buffer, can be NULL if destCapacity==0
@param destCapacity the number of chars available at dest
@param cnv the converter object to be used (ucnv_resetFromUnicode() will be called),
       or NULL for the default converter
@param errorCode normal ICU error code
@return the length of the output string, not counting the terminating NUL;
        if the length is greater than destCapacity, then the string will not fit
        and a buffer of the indicated length would need to be passed in
@stable ICU 2.0
```

<a id="sym-1828249"></a>

## UnicodeString::tempSubString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1683 · prototype

```
UnicodeString UnicodeString::tempSubString(int32_t start=0,int32_t length=INT32_MAX) const
```

Комментарий исходника

```
Create a temporary substring for the specified range.
Unlike the substring constructor and setTo() functions,
the object returned here will be a read-only alias (using getBuffer())
rather than copying the text.
As a result, this substring operation is much faster but requires
that the original string not be modified or deleted during the lifetime
of the returned substring object.
@param start offset of the first character visible in the substring
@param length length of the substring
@return a read-only alias UnicodeString object for the substring
@stable ICU 4.4
```

<a id="sym-1828250"></a>

## UnicodeString::tempSubStringBetween

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1695 · prototype

```
UnicodeString UnicodeString::tempSubStringBetween(int32_t start,int32_t limit=INT32_MAX) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828508)

Комментарий исходника

```
Create a temporary substring for the specified range.
Same as tempSubString(start, length) except that the substring range
is specified as a (start, limit) pair (with an exclusive limit index)
rather than a (start, length) pair.
@param start offset of the first character visible in the substring
@param limit offset immediately following the last character visible in the substring
@return a read-only alias UnicodeString object for the substring
@stable ICU 4.4
```

<a id="sym-1828251"></a>

## UnicodeString::toUTF8

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1708 · prototype

```
void UnicodeString::toUTF8(ByteSink & sink) const
```

Употребления имени в той же области · [строка 1725](symbols-1829.md#sym-1828252)

Комментарий исходника

```
Convert the UnicodeString to UTF-8 and write the result
to a ByteSink. This is called by toUTF8String().
Unpaired surrogates are replaced with U+FFFD.
Calls u_strToUTF8WithSub().

@param sink A ByteSink to which the UTF-8 version of the string is written.
            sink.Flush() is called at the end.
@stable ICU 4.2
@see toUTF8String
```

<a id="sym-1828252"></a>

## UnicodeString::toUTF8String

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1723 · function

```
StringClass & UnicodeString::toUTF8String(StringClass & result) const
```

Границы Ctags · строки 1723–1727

```
1724 Объявляет — StringByteSink<StringClass> sbs(&result, length());
1725 Вызывает toUTF8(sbs)
1726 Возвращает result
```

<a id="sym-1828253"></a>

## UnicodeString::toUTF32

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1744 · prototype

```
int32_t UnicodeString::toUTF32(UChar32 * utf32,int32_t capacity,UErrorCode & errorCode) const
```

Комментарий исходника

```
Convert the UnicodeString to UTF-32.
Unpaired surrogates are replaced with U+FFFD.
Calls u_strToUTF32WithSub().

@param utf32 destination string buffer, can be NULL if capacity==0
@param capacity the number of UChar32s available at utf32
@param errorCode Standard ICU error code. Its input value must
                 pass the U_SUCCESS() test, or else the function returns
                 immediately. Check for U_FAILURE() on output or use with
                 function chaining. (See User Guide for details.)
@return The length of the UTF-32 string.
@see fromUTF32
@stable ICU 4.2
```

<a id="sym-1828254"></a>

## UnicodeString::length

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1756 · prototype

```
int32_t UnicodeString::length(void) const
```

Комментарий исходника

```
Return the length of the UnicodeString object.
The length is the number of char16_t code units are in the UnicodeString.
If you want the number of code points, please use countChar32().
@return the length of the UnicodeString object
@see countChar32
@stable ICU 2.0
```

<a id="sym-1828255"></a>

## UnicodeString::countChar32

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1772 · prototype

```
int32_t UnicodeString::countChar32(int32_t start=0,int32_t length=INT32_MAX) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1828256"></a>

## UnicodeString::hasMoreChar32Than

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1798 · prototype

```
UBool UnicodeString::hasMoreChar32Than(int32_t start,int32_t length,int32_t number) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1828257"></a>

## UnicodeString::isEmpty

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1805 · prototype

```
UBool UnicodeString::isEmpty(void) const
```

Комментарий исходника

```
Determine if this string is empty.
@return TRUE if this string contains 0 characters, FALSE otherwise.
@stable ICU 2.0
```

<a id="sym-1828258"></a>

## UnicodeString::getCapacity

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1816 · prototype

```
int32_t UnicodeString::getCapacity(void) const
```

Комментарий исходника

```
Return the capacity of the internal buffer of the UnicodeString object.
This is useful together with the getBuffer functions.
See there for details.

@return the number of char16_ts available in the internal buffer
@see getBuffer
@stable ICU 2.0
```

<a id="sym-1828259"></a>

## UnicodeString::hashCode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1825 · prototype

```
int32_t UnicodeString::hashCode(void) const
```

Комментарий исходника

```
Generate a hash code for this object.
@return The hash code of this UnicodeString.
@stable ICU 2.0
```

<a id="sym-1828260"></a>

## UnicodeString::isBogus

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1839 · prototype

```
UBool UnicodeString::isBogus(void) const
```

Комментарий исходника

```
Determine if this object contains a valid string.
A bogus string has no value. It is different from an empty string,
although in both cases isEmpty() returns TRUE and length() returns 0.
setToBogus() and isBogus() can be used to indicate that no string value is available.
For a bogus string, getBuffer() and getTerminatedBuffer() return NULL, and
length() returns 0.

@return TRUE if the string is bogus/invalid, FALSE otherwise
@see setToBogus()
@stable ICU 2.0
```

<a id="sym-1828261"></a>

## UnicodeString::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1866 · prototype

```
UnicodeString & UnicodeString::operator =(const UnicodeString & srcText)
```

Комментарий исходника

```
Assignment operator.  Replace the characters in this UnicodeString
with the characters from `srcText`.

Starting with ICU 2.4, the assignment operator and the copy constructor
allocate a new buffer and copy the buffer contents even for readonly aliases.
By contrast, the fastCopyFrom() function implements the old,
more efficient but less safe behavior
of making this string also a readonly alias to the same buffer.

If the source object has an "open" buffer from getBuffer(minCapacity),
then the copy is an empty string.

@param srcText The text containing the characters to replace
@return a reference to this
@stable ICU 2.0
@see fastCopyFrom
```

<a id="sym-1828262"></a>

## UnicodeString::fastCopyFrom

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1893 · prototype

```
UnicodeString & UnicodeString::fastCopyFrom(const UnicodeString & src)
```

Комментарий исходника

```
Almost the same as the assignment operator.
Replace the characters in this UnicodeString
with the characters from `srcText`.

This function works the same as the assignment operator
for all strings except for ones that are readonly aliases.

Starting with ICU 2.4, the assignment operator and the copy constructor
allocate a new buffer and copy the buffer contents even for readonly aliases.
This function implements the old, more efficient but less safe behavior
of making this string also a readonly alias to the same buffer.

The fastCopyFrom function must be used only if it is known that the lifetime of
this UnicodeString does not exceed the lifetime of the aliased buffer
including its contents, for example for strings from resource bundles
or aliases to string constants.

If the source object has an "open" buffer from getBuffer(minCapacity),
then the copy is an empty string.

@param src The text containing the characters to replace.
@return a reference to this
@stable ICU 2.4
```

<a id="sym-1828263"></a>

## UnicodeString::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1903 · prototype

```
UnicodeString & UnicodeString::operator =(UnicodeString && src)
```

Комментарий исходника

```
Move assignment operator; might leave src in bogus state.
This string will have the same contents and state that the source string had.
The behavior is undefined if *this and src are the same object.
@param src source string
@return *this
@stable ICU 56
```

<a id="sym-1828264"></a>

## UnicodeString::swap

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1910 · prototype

```
void UnicodeString::swap(UnicodeString & other)
```

Комментарий исходника

```
Swap strings.
@param other other string
@stable ICU 56
```

<a id="sym-1828265"></a>

## swap

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1919 · function

```
void U_EXPORT2 swap(UnicodeString & s1,UnicodeString & s2)
```

Передаёт управление s1.swap с аргументами s2. Сам вызов записан как отдельная инструкция.

AST · строки 1919–1921

```
1920 Вызывает s1.swap(s2)
```

<a id="sym-1828266"></a>

## UnicodeString::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1930 · prototype

```
UnicodeString & UnicodeString::operator =(char16_t ch)
```

[Разбор связанной реализации](symbols-1829.md#sym-1828518)

Комментарий исходника

```
Assignment operator.  Replace the characters in this UnicodeString
with the code unit `ch`.
@param ch the code unit to replace
@return a reference to this
@stable ICU 2.0
```

<a id="sym-1828267"></a>

## UnicodeString::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1939 · prototype

```
UnicodeString & UnicodeString::operator =(UChar32 ch)
```

[Разбор связанной реализации](symbols-1829.md#sym-1828519)

Комментарий исходника

```
Assignment operator.  Replace the characters in this UnicodeString
with the code point `ch`.
@param ch the code point to replace
@return a reference to this
@stable ICU 2.0
```

<a id="sym-1828268"></a>

## UnicodeString::setTo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1952 · prototype

```
UnicodeString & UnicodeString::setTo(const UnicodeString & srcText,int32_t srcStart)
```

[Разбор связанной реализации](symbols-1829.md#sym-1828521)

Комментарий исходника

```
Set the text in the UnicodeString object to the characters
in `srcText` in the range
[`srcStart`, `srcText.length()`).
`srcText` is not modified.
@param srcText the source for the new characters
@param srcStart the offset into `srcText` where new characters
will be obtained
@return a reference to this
@stable ICU 2.2
```

<a id="sym-1828269"></a>

## UnicodeString::setTo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1968 · prototype

```
UnicodeString & UnicodeString::setTo(const UnicodeString & srcText,int32_t srcStart,int32_t srcLength)
```

[Разбор связанной реализации](symbols-1829.md#sym-1828520)

Комментарий исходника

```
Set the text in the UnicodeString object to the characters
in `srcText` in the range
[`srcStart`, `srcStart + srcLength`).
`srcText` is not modified.
@param srcText the source for the new characters
@param srcStart the offset into `srcText` where new characters
will be obtained
@param srcLength the number of characters in `srcText` in the
replace string.
@return a reference to this
@stable ICU 2.0
```

<a id="sym-1828270"></a>

## UnicodeString::setTo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1980 · prototype

```
UnicodeString & UnicodeString::setTo(const UnicodeString & srcText)
```

[Разбор связанной реализации](symbols-1829.md#sym-1828522)

Комментарий исходника

```
Set the text in the UnicodeString object to the characters in
`srcText`.
`srcText` is not modified.
@param srcText the source for the new characters
@return a reference to this
@stable ICU 2.0
```

<a id="sym-1828271"></a>

## UnicodeString::setTo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 1990 · prototype

```
UnicodeString & UnicodeString::setTo(const char16_t * srcChars,int32_t srcLength)
```

[Разбор связанной реализации](symbols-1829.md#sym-1828523)

Комментарий исходника

```
Set the characters in the UnicodeString object to the characters
in `srcChars`. `srcChars` is not modified.
@param srcChars the source for the new characters
@param srcLength the number of Unicode characters in srcChars.
@return a reference to this
@stable ICU 2.0
```

<a id="sym-1828272"></a>

## UnicodeString::setTo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2001 · prototype

```
UnicodeString & UnicodeString::setTo(char16_t srcChar)
```

[Разбор связанной реализации](symbols-1829.md#sym-1828524)

Комментарий исходника

```
Set the characters in the UnicodeString object to the code unit
`srcChar`.
@param srcChar the code unit which becomes the UnicodeString's character
content
@return a reference to this
@stable ICU 2.0
```

<a id="sym-1828273"></a>

## UnicodeString::setTo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2011 · prototype

```
UnicodeString & UnicodeString::setTo(UChar32 srcChar)
```

[Разбор связанной реализации](symbols-1829.md#sym-1828525)

Комментарий исходника

```
Set the characters in the UnicodeString object to the code point
`srcChar`.
@param srcChar the code point which becomes the UnicodeString's character
content
@return a reference to this
@stable ICU 2.0
```

<a id="sym-1828274"></a>

## UnicodeString::setTo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2036 · prototype

```
UnicodeString & UnicodeString::setTo(UBool isTerminated,ConstChar16Ptr text,int32_t textLength)
```

Комментарий исходника

```
Aliasing setTo() function, analogous to the readonly-aliasing char16_t* constructor.
The text will be used for the UnicodeString object, but
it will not be released when the UnicodeString is destroyed.
This has copy-on-write semantics:
When the string is modified, then the buffer is first copied into
newly allocated memory.
The aliased buffer is never modified.

In an assignment to another UnicodeString, when using the copy constructor
or the assignment operator, the text will be copied.
When using fastCopyFrom(), the text will be aliased again,
so that both strings then alias the same readonly-text.

@param isTerminated specifies if `text` is `NUL`-terminated.
                    This must be true if `textLength==-1`.
@param text The characters to alias for the UnicodeString.
@param textLength The number of Unicode characters in `text` to alias.
                  If -1, then this constructor will determine the length
                  by calling `u_strlen()`.
@return a reference to this
@stable ICU 2.0
```

<a id="sym-1828275"></a>

## UnicodeString::setTo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2059 · prototype

```
UnicodeString & UnicodeString::setTo(char16_t * buffer,int32_t buffLength,int32_t buffCapacity)
```

Комментарий исходника

```
Aliasing setTo() function, analogous to the writable-aliasing char16_t* constructor.
The text will be used for the UnicodeString object, but
it will not be released when the UnicodeString is destroyed.
This has write-through semantics:
For as long as the capacity of the buffer is sufficient, write operations
will directly affect the buffer. When more capacity is necessary, then
a new buffer will be allocated and the contents copied as with regularly
constructed strings.
In an assignment to another UnicodeString, the buffer will be copied.
The extract(Char16Ptr dst) function detects whether the dst pointer is the same
as the string buffer itself and will in this case not copy the contents.

@param buffer The characters to alias for the UnicodeString.
@param buffLength The number of Unicode characters in `buffer` to alias.
@param buffCapacity The size of `buffer` in char16_ts.
@return a reference to this
@stable ICU 2.0
```

<a id="sym-1828276"></a>

## UnicodeString::setToBogus

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2103 · prototype

```
void UnicodeString::setToBogus()
```

Комментарий исходника

```
Make this UnicodeString object invalid.
The string will test TRUE with isBogus().

A bogus string has no value. It is different from an empty string.
It can be used to indicate that no string value is available.
getBuffer() and getTerminatedBuffer() return NULL, and
length() returns 0.

This utility function is used throughout the UnicodeString
implementation to indicate that a UnicodeString operation failed,
and may be used in other functions,
especially but not exclusively when such functions do not
take a UErrorCode for simplicity.

The following methods, and no others, will clear a string object's bogus flag:
- remove()
- remove(0, INT32_MAX)
- truncate(0)
- operator=() (assignment operator)
- setTo(...)

The simplest ways to turn a bogus string into an empty one
is to use the remove() function.
Examples for other functions that are equivalent to "set to empty string":
\code
if(s.isBogus()) {
  s.remove();           // set to an empty string (remove all), or
  s.remove(0, INT32_MAX); // set to an empty string (remove all), or
  s.truncate(0);        // set to an empty string (complete truncation), or
  s=UnicodeString();    // assign an empty string, or
  s.setTo((UChar32)-1); // set to a pseudo code point that is out of range, or
  static const char16_t nul=0;
  s.setTo(&nul, 0);     // set to an empty C Unicode string
}
\endcode

@see isBogus()
@stable ICU 2.0
```

<a id="sym-1828277"></a>

## UnicodeString::setCharAt

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2112 · prototype

```
UnicodeString & UnicodeString::setCharAt(int32_t offset,char16_t ch)
```

Комментарий исходника

```
Set the character at the specified offset to the specified character.
@param offset A valid offset into the text of the character to set
@param ch The new character
@return A reference to this
@stable ICU 2.0
```

<a id="sym-1828278"></a>

## UnicodeString::operator +=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2125 · prototype

```
UnicodeString & UnicodeString::operator +=(char16_t ch)
```

[Разбор связанной реализации](symbols-1829.md#sym-1828531)

Комментарий исходника

```
Append operator. Append the code unit `ch` to the UnicodeString
object.
@param ch the code unit to be appended
@return a reference to this
@stable ICU 2.0
```

<a id="sym-1828279"></a>

## UnicodeString::operator +=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2134 · prototype

```
UnicodeString & UnicodeString::operator +=(UChar32 ch)
```

[Разбор связанной реализации](symbols-1829.md#sym-1828532)

Комментарий исходника

```
Append operator. Append the code point `ch` to the UnicodeString
object.
@param ch the code point to be appended
@return a reference to this
@stable ICU 2.0
```

<a id="sym-1828280"></a>

## UnicodeString::operator +=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2143 · prototype

```
UnicodeString & UnicodeString::operator +=(const UnicodeString & srcText)
```

[Разбор связанной реализации](symbols-1829.md#sym-1828533)

Комментарий исходника

```
Append operator. Append the characters in `srcText` to the
UnicodeString object. `srcText` is not modified.
@param srcText the source for the new characters
@return a reference to this
@stable ICU 2.0
```

<a id="sym-1828281"></a>

## UnicodeString::append

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2159 · prototype

```
UnicodeString & UnicodeString::append(const UnicodeString & srcText,int32_t srcStart,int32_t srcLength)
```

[Разбор связанной реализации](symbols-1829.md#sym-1828526)

Комментарий исходника

```
Append the characters
in `srcText` in the range
[`srcStart`, `srcStart + srcLength`) to the
UnicodeString object at offset `start`. `srcText`
is not modified.
@param srcText the source for the new characters
@param srcStart the offset into `srcText` where new characters
will be obtained
@param srcLength the number of characters in `srcText` in
the append string
@return a reference to this
@stable ICU 2.0
```

<a id="sym-1828282"></a>

## UnicodeString::append

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2170 · prototype

```
UnicodeString & UnicodeString::append(const UnicodeString & srcText)
```

[Разбор связанной реализации](symbols-1829.md#sym-1828527)

Комментарий исходника

```
Append the characters in `srcText` to the UnicodeString object.
`srcText` is not modified.
@param srcText the source for the new characters
@return a reference to this
@stable ICU 2.0
```

<a id="sym-1828283"></a>

## UnicodeString::append

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2185 · prototype

```
UnicodeString & UnicodeString::append(const char16_t * srcChars,int32_t srcStart,int32_t srcLength)
```

[Разбор связанной реализации](symbols-1829.md#sym-1828528)

Комментарий исходника

```
Append the characters in `srcChars` in the range
[`srcStart`, `srcStart + srcLength`) to the UnicodeString
object at offset
`start`. `srcChars` is not modified.
@param srcChars the source for the new characters
@param srcStart the offset into `srcChars` where new characters
will be obtained
@param srcLength the number of characters in `srcChars` in
                 the append string; can be -1 if `srcChars` is NUL-terminated
@return a reference to this
@stable ICU 2.0
```

<a id="sym-1828284"></a>

## UnicodeString::append

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2198 · prototype

```
UnicodeString & UnicodeString::append(ConstChar16Ptr srcChars,int32_t srcLength)
```

[Разбор связанной реализации](symbols-1829.md#sym-1828529)

Комментарий исходника

```
Append the characters in `srcChars` to the UnicodeString object
at offset `start`. `srcChars` is not modified.
@param srcChars the source for the new characters
@param srcLength the number of Unicode characters in `srcChars`;
                 can be -1 if `srcChars` is NUL-terminated
@return a reference to this
@stable ICU 2.0
```

<a id="sym-1828285"></a>

## UnicodeString::append

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2207 · prototype

```
UnicodeString & UnicodeString::append(char16_t srcChar)
```

[Разбор связанной реализации](symbols-1829.md#sym-1828530)

Комментарий исходника

```
Append the code unit `srcChar` to the UnicodeString object.
@param srcChar the code unit to append
@return a reference to this
@stable ICU 2.0
```

<a id="sym-1828286"></a>

## UnicodeString::append

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2215 · prototype

```
UnicodeString & UnicodeString::append(UChar32 srcChar)
```

Комментарий исходника

```
Append the code point `srcChar` to the UnicodeString object.
@param srcChar the code point to append
@return a reference to this
@stable ICU 2.0
```

<a id="sym-1828287"></a>

## UnicodeString::insert

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2233 · prototype

```
UnicodeString & UnicodeString::insert(int32_t start,const UnicodeString & srcText,int32_t srcStart,int32_t srcLength)
```

[Разбор связанной реализации](symbols-1829.md#sym-1828534)

Комментарий исходника

```
Insert the characters in `srcText` in the range
[`srcStart`, `srcStart + srcLength`) into the UnicodeString
object at offset `start`. `srcText` is not modified.
@param start the offset where the insertion begins
@param srcText the source for the new characters
@param srcStart the offset into `srcText` where new characters
will be obtained
@param srcLength the number of characters in `srcText` in
the insert string
@return a reference to this
@stable ICU 2.0
```

<a id="sym-1828288"></a>

## UnicodeString::insert

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2246 · prototype

```
UnicodeString & UnicodeString::insert(int32_t start,const UnicodeString & srcText)
```

[Разбор связанной реализации](symbols-1829.md#sym-1828535)

Комментарий исходника

```
Insert the characters in `srcText` into the UnicodeString object
at offset `start`. `srcText` is not modified.
@param start the offset where the insertion begins
@param srcText the source for the new characters
@return a reference to this
@stable ICU 2.0
```

<a id="sym-1828289"></a>

## UnicodeString::insert

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2262 · prototype

```
UnicodeString & UnicodeString::insert(int32_t start,const char16_t * srcChars,int32_t srcStart,int32_t srcLength)
```

[Разбор связанной реализации](symbols-1829.md#sym-1828536)

Комментарий исходника

```
Insert the characters in `srcChars` in the range
[`srcStart`, `srcStart + srcLength`) into the UnicodeString
 object at offset `start`. `srcChars` is not modified.
@param start the offset at which the insertion begins
@param srcChars the source for the new characters
@param srcStart the offset into `srcChars` where new characters
will be obtained
@param srcLength the number of characters in `srcChars`
in the insert string
@return a reference to this
@stable ICU 2.0
```

<a id="sym-1828290"></a>

## UnicodeString::insert

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2276 · prototype

```
UnicodeString & UnicodeString::insert(int32_t start,ConstChar16Ptr srcChars,int32_t srcLength)
```

[Разбор связанной реализации](symbols-1829.md#sym-1828537)

Комментарий исходника

```
Insert the characters in `srcChars` into the UnicodeString object
at offset `start`. `srcChars` is not modified.
@param start the offset where the insertion begins
@param srcChars the source for the new characters
@param srcLength the number of Unicode characters in srcChars.
@return a reference to this
@stable ICU 2.0
```

<a id="sym-1828291"></a>

## UnicodeString::insert

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2288 · prototype

```
UnicodeString & UnicodeString::insert(int32_t start,char16_t srcChar)
```

[Разбор связанной реализации](symbols-1829.md#sym-1828538)

Комментарий исходника

```
Insert the code unit `srcChar` into the UnicodeString object at
offset `start`.
@param start the offset at which the insertion occurs
@param srcChar the code unit to insert
@return a reference to this
@stable ICU 2.0
```

<a id="sym-1828292"></a>

## UnicodeString::insert

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2299 · prototype

```
UnicodeString & UnicodeString::insert(int32_t start,UChar32 srcChar)
```

[Разбор связанной реализации](symbols-1829.md#sym-1828539)

Комментарий исходника

```
Insert the code point `srcChar` into the UnicodeString object at
offset `start`.
@param start the offset at which the insertion occurs
@param srcChar the code point to insert
@return a reference to this
@stable ICU 2.0
```

<a id="sym-1828293"></a>

## UnicodeString::replace

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2322 · prototype

```
UnicodeString & UnicodeString::replace(int32_t start,int32_t length,const UnicodeString & srcText,int32_t srcStart,int32_t srcLength)
```

[Разбор связанной реализации](symbols-1829.md#sym-1828495)

Комментарий исходника

```
Replace the characters in the range
[`start`, `start + length`) with the characters in
`srcText` in the range
[`srcStart`, `srcStart + srcLength`).
`srcText` is not modified.
@param start the offset at which the replace operation begins
@param length the number of characters to replace. The character at
`start + length` is not modified.
@param srcText the source for the new characters
@param srcStart the offset into `srcText` where new characters
will be obtained
@param srcLength the number of characters in `srcText` in
the replace string
@return a reference to this
@stable ICU 2.0
```

<a id="sym-1828294"></a>

## UnicodeString::replace

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2340 · prototype

```
UnicodeString & UnicodeString::replace(int32_t start,int32_t length,const UnicodeString & srcText)
```

[Разбор связанной реализации](symbols-1829.md#sym-1828494)

Комментарий исходника

```
Replace the characters in the range
[`start`, `start + length`)
with the characters in `srcText`.  `srcText` is
 not modified.
@param start the offset at which the replace operation begins
@param length the number of characters to replace. The character at
`start + length` is not modified.
@param srcText the source for the new characters
@return a reference to this
@stable ICU 2.0
```

<a id="sym-1828295"></a>

## UnicodeString::replace

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2361 · prototype

```
UnicodeString & UnicodeString::replace(int32_t start,int32_t length,const char16_t * srcChars,int32_t srcStart,int32_t srcLength)
```

[Разбор связанной реализации](symbols-1829.md#sym-1828497)

Комментарий исходника

```
Replace the characters in the range
[`start`, `start + length`) with the characters in
`srcChars` in the range
[`srcStart`, `srcStart + srcLength`). `srcChars`
is not modified.
@param start the offset at which the replace operation begins
@param length the number of characters to replace.  The character at
`start + length` is not modified.
@param srcChars the source for the new characters
@param srcStart the offset into `srcChars` where new characters
will be obtained
@param srcLength the number of characters in `srcChars`
in the replace string
@return a reference to this
@stable ICU 2.0
```

<a id="sym-1828296"></a>

## UnicodeString::replace

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2379 · prototype

```
UnicodeString & UnicodeString::replace(int32_t start,int32_t length,ConstChar16Ptr srcChars,int32_t srcLength)
```

[Разбор связанной реализации](symbols-1829.md#sym-1828496)

Комментарий исходника

```
Replace the characters in the range
[`start`, `start + length`) with the characters in
`srcChars`.  `srcChars` is not modified.
@param start the offset at which the replace operation begins
@param length number of characters to replace.  The character at
`start + length` is not modified.
@param srcChars the source for the new characters
@param srcLength the number of Unicode characters in srcChars
@return a reference to this
@stable ICU 2.0
```

<a id="sym-1828297"></a>

## UnicodeString::replace

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2395 · prototype

```
UnicodeString & UnicodeString::replace(int32_t start,int32_t length,char16_t srcChar)
```

[Разбор связанной реализации](symbols-1829.md#sym-1828498)

Комментарий исходника

```
Replace the characters in the range
[`start`, `start + length`) with the code unit
`srcChar`.
@param start the offset at which the replace operation begins
@param length the number of characters to replace.  The character at
`start + length` is not modified.
@param srcChar the new code unit
@return a reference to this
@stable ICU 2.0
```

<a id="sym-1828298"></a>

## UnicodeString::replace

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2410 · prototype

```
UnicodeString & UnicodeString::replace(int32_t start,int32_t length,UChar32 srcChar)
```

Комментарий исходника

```
Replace the characters in the range
[`start`, `start + length`) with the code point
`srcChar`.
@param start the offset at which the replace operation begins
@param length the number of characters to replace.  The character at
`start + length` is not modified.
@param srcChar the new code point
@return a reference to this
@stable ICU 2.0
```

<a id="sym-1828299"></a>

## UnicodeString::replaceBetween

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2421 · prototype

```
UnicodeString & UnicodeString::replaceBetween(int32_t start,int32_t limit,const UnicodeString & srcText)
```

[Разбор связанной реализации](symbols-1829.md#sym-1828499)

Комментарий исходника

```
Replace the characters in the range [`start`, `limit`)
with the characters in `srcText`. `srcText` is not modified.
@param start the offset at which the replace operation begins
@param limit the offset immediately following the replace range
@param srcText the source for the new characters
@return a reference to this
@stable ICU 2.0
```

<a id="sym-1828300"></a>

## UnicodeString::replaceBetween

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2439 · prototype

```
UnicodeString & UnicodeString::replaceBetween(int32_t start,int32_t limit,const UnicodeString & srcText,int32_t srcStart,int32_t srcLimit)
```

[Разбор связанной реализации](symbols-1829.md#sym-1828500)

Комментарий исходника

```
Replace the characters in the range [`start`, `limit`)
with the characters in `srcText` in the range
[`srcStart`, `srcLimit`). `srcText` is not modified.
@param start the offset at which the replace operation begins
@param limit the offset immediately following the replace range
@param srcText the source for the new characters
@param srcStart the offset into `srcChars` where new characters
will be obtained
@param srcLimit the offset immediately following the range to copy
in `srcText`
@return a reference to this
@stable ICU 2.0
```

<a id="sym-1828301"></a>

## UnicodeString::handleReplaceBetween

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2452 · prototype

```
void UnicodeString::handleReplaceBetween(int32_t start,int32_t limit,const UnicodeString & text)
```

Комментарий исходника

```
Replace a substring of this object with the given text.
@param start the beginning index, inclusive; `0 <= start <= limit`.
@param limit the ending index, exclusive; `start <= limit <= length()`.
@param text the text to replace characters `start` to `limit - 1`
@stable ICU 2.0
```

<a id="sym-1828302"></a>

## UnicodeString::hasMetaData

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2461 · prototype

```
UBool UnicodeString::hasMetaData() const
```

Комментарий исходника

```
Replaceable API
@return TRUE if it has MetaData
@stable ICU 2.4
```

<a id="sym-1828303"></a>

## UnicodeString::copy

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2476 · prototype

```
void UnicodeString::copy(int32_t start,int32_t limit,int32_t dest)
```

Комментарий исходника

```
Copy a substring of this object, retaining attribute (out-of-band)
information.  This method is used to duplicate or reorder substrings.
The destination index must not overlap the source range.

@param start the beginning index, inclusive; `0 <= start <= limit`.
@param limit the ending index, exclusive; `start <= limit <= length()`.
@param dest the destination index.  The characters from
            `start..limit-1` will be copied to `dest`.
Implementations of this method may assume that `dest <= start ||
dest >= limit`.
@stable ICU 2.0
```

<a id="sym-1828304"></a>

## UnicodeString::findAndReplace

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2488 · prototype

```
UnicodeString & UnicodeString::findAndReplace(const UnicodeString & oldText,const UnicodeString & newText)
```

[Разбор связанной реализации](symbols-1829.md#sym-1828501)

Комментарий исходника

```
Replace all occurrences of characters in oldText with the characters
in newText
@param oldText the text containing the search text
@param newText the text containing the replacement text
@return a reference to this
@stable ICU 2.0
```

<a id="sym-1828305"></a>

## UnicodeString::findAndReplace

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2502 · prototype

```
UnicodeString & UnicodeString::findAndReplace(int32_t start,int32_t length,const UnicodeString & oldText,const UnicodeString & newText)
```

[Разбор связанной реализации](symbols-1829.md#sym-1828502)

Комментарий исходника

```
Replace all occurrences of characters in oldText with characters
in newText
in the range [`start`, `start + length`).
@param start the start of the range in which replace will performed
@param length the length of the range in which replace will be performed
@param oldText the text containing the search text
@param newText the text containing the replacement text
@return a reference to this
@stable ICU 2.0
```

<a id="sym-1828306"></a>

## UnicodeString::findAndReplace

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2524 · prototype

```
UnicodeString & UnicodeString::findAndReplace(int32_t start,int32_t length,const UnicodeString & oldText,int32_t oldStart,int32_t oldLength,const UnicodeString & newText,int32_t newStart,int32_t newLength)
```

Комментарий исходника

```
Replace all occurrences of characters in oldText in the range
[`oldStart`, `oldStart + oldLength`) with the characters
in newText in the range
[`newStart`, `newStart + newLength`)
in the range [`start`, `start + length`).
@param start the start of the range in which replace will performed
@param length the length of the range in which replace will be performed
@param oldText the text containing the search text
@param oldStart the start of the search range in `oldText`
@param oldLength the length of the search range in `oldText`
@param newText the text containing the replacement text
@param newStart the start of the replacement range in `newText`
@param newLength the length of the replacement range in `newText`
@return a reference to this
@stable ICU 2.0
```

<a id="sym-1828307"></a>

## UnicodeString::remove

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2541 · prototype

```
UnicodeString & UnicodeString::remove(void)
```

Комментарий исходника

```
Remove all characters from the UnicodeString object.
@return a reference to this
@stable ICU 2.0
```

<a id="sym-1828308"></a>

## UnicodeString::remove

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2551 · prototype

```
UnicodeString & UnicodeString::remove(int32_t start,int32_t length=(int32_t)INT32_MAX)
```

[Разбор связанной реализации](symbols-1829.md#sym-1828541)

Комментарий исходника

```
Remove the characters in the range
[`start`, `start + length`) from the UnicodeString object.
@param start the offset of the first character to remove
@param length the number of characters to remove
@return a reference to this
@stable ICU 2.0
```

<a id="sym-1828309"></a>

## UnicodeString::removeBetween

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2562 · prototype

```
UnicodeString & UnicodeString::removeBetween(int32_t start,int32_t limit=(int32_t)INT32_MAX)
```

[Разбор связанной реализации](symbols-1829.md#sym-1828542)

Комментарий исходника

```
Remove the characters in the range
[`start`, `limit`) from the UnicodeString object.
@param start the offset of the first character to remove
@param limit the offset immediately following the range to remove
@return a reference to this
@stable ICU 2.0
```

<a id="sym-1828310"></a>

## UnicodeString::retainBetween

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2574 · prototype

```
UnicodeString & UnicodeString::retainBetween(int32_t start,int32_t limit=INT32_MAX)
```

[Разбор связанной реализации](symbols-1829.md#sym-1828543)

Комментарий исходника

```
Retain only the characters in the range
[`start`, `limit`) from the UnicodeString object.
Removes characters before `start` and at and after `limit`.
@param start the offset of the first character to retain
@param limit the offset immediately following the range to retain
@return a reference to this
@stable ICU 4.4
```

<a id="sym-1828311"></a>

## UnicodeString::padLeading

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2589 · prototype

```
UBool UnicodeString::padLeading(int32_t targetLength,char16_t padChar=0x0020)
```

Комментарий исходника

```
Pad the start of this UnicodeString with the character `padChar`.
If the length of this UnicodeString is less than targetLength,
length() - targetLength copies of padChar will be added to the
beginning of this UnicodeString.
@param targetLength the desired length of the string
@param padChar the character to use for padding. Defaults to
space (U+0020)
@return TRUE if the text was padded, FALSE otherwise.
@stable ICU 2.0
```

<a id="sym-1828312"></a>

## UnicodeString::padTrailing

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2603 · prototype

```
UBool UnicodeString::padTrailing(int32_t targetLength,char16_t padChar=0x0020)
```

Комментарий исходника

```
Pad the end of this UnicodeString with the character `padChar`.
If the length of this UnicodeString is less than targetLength,
length() - targetLength copies of padChar will be added to the
end of this UnicodeString.
@param targetLength the desired length of the string
@param padChar the character to use for padding. Defaults to
space (U+0020)
@return TRUE if the text was padded, FALSE otherwise.
@stable ICU 2.0
```

<a id="sym-1828313"></a>

## UnicodeString::truncate

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2612 · prototype

```
UBool UnicodeString::truncate(int32_t targetLength)
```

[Разбор связанной реализации](symbols-1829.md#sym-1828544)

Комментарий исходника

```
Truncate this UnicodeString to the `targetLength`.
@param targetLength the desired length of this UnicodeString.
@return TRUE if the text was truncated, FALSE otherwise
@stable ICU 2.0
```

<a id="sym-1828314"></a>

## UnicodeString::trim

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2619 · prototype

```
UnicodeString & UnicodeString::trim(void)
```

Комментарий исходника

```
Trims leading and trailing whitespace from this UnicodeString.
@return a reference to this
@stable ICU 2.0
```

<a id="sym-1828315"></a>

## UnicodeString::reverse

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2629 · prototype

```
UnicodeString & UnicodeString::reverse(void)
```

Комментарий исходника

```
Reverse this UnicodeString in place.
@return a reference to this
@stable ICU 2.0
```

<a id="sym-1828316"></a>

## UnicodeString::reverse

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2639 · prototype

```
UnicodeString & UnicodeString::reverse(int32_t start,int32_t length)
```

[Разбор связанной реализации](symbols-1829.md#sym-1828546)

Комментарий исходника

```
Reverse the range [`start`, `start + length`) in
this UnicodeString.
@param start the start of the range to reverse
@param length the number of characters to to reverse
@return a reference to this
@stable ICU 2.0
```

<a id="sym-1828317"></a>

## UnicodeString::toUpper

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2648 · prototype

```
UnicodeString & UnicodeString::toUpper(void)
```

Комментарий исходника

```
Convert the characters in this to UPPER CASE following the conventions of
the default locale.
@return A reference to this.
@stable ICU 2.0
```

<a id="sym-1828318"></a>

## UnicodeString::toUpper

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2657 · prototype

```
UnicodeString & UnicodeString::toUpper(const Locale & locale)
```

Комментарий исходника

```
Convert the characters in this to UPPER CASE following the conventions of
a specific locale.
@param locale The locale containing the conventions to use.
@return A reference to this.
@stable ICU 2.0
```

<a id="sym-1828319"></a>

## UnicodeString::toLower

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2665 · prototype

```
UnicodeString & UnicodeString::toLower(void)
```

Комментарий исходника

```
Convert the characters in this to lower case following the conventions of
the default locale.
@return A reference to this.
@stable ICU 2.0
```

<a id="sym-1828320"></a>

## UnicodeString::toLower

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2674 · prototype

```
UnicodeString & UnicodeString::toLower(const Locale & locale)
```

Комментарий исходника

```
Convert the characters in this to lower case following the conventions of
a specific locale.
@param locale The locale containing the conventions to use.
@return A reference to this.
@stable ICU 2.0
```

<a id="sym-1828321"></a>

## UnicodeString::toTitle

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2704 · prototype

```
UnicodeString & UnicodeString::toTitle(BreakIterator * titleIter)
```

Комментарий исходника

```
Titlecase this string, convenience function using the default locale.

Casing is locale-dependent and context-sensitive.
Titlecasing uses a break iterator to find the first characters of words
that are to be titlecased. It titlecases those characters and lowercases
all others.

The titlecase break iterator can be provided to customize for arbitrary
styles, using rules and dictionaries beyond the standard iterators.
It may be more efficient to always provide an iterator to avoid
opening and closing one for each string.
The standard titlecase iterator for the root locale implements the
algorithm of Unicode TR 21.

This function uses only the setText(), first() and next() methods of the
provided break iterator.

@param titleIter A break iterator to find the first characters of words
                 that are to be titlecased.
                 If none is provided (0), then a standard titlecase
                 break iterator is opened.
                 Otherwise the provided iterator is set to the string's text.
@return A reference to this.
@stable ICU 2.1
```

<a id="sym-1828322"></a>

## UnicodeString::toTitle

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2733 · prototype

```
UnicodeString & UnicodeString::toTitle(BreakIterator * titleIter,const Locale & locale)
```

Комментарий исходника

```
Titlecase this string.

Casing is locale-dependent and context-sensitive.
Titlecasing uses a break iterator to find the first characters of words
that are to be titlecased. It titlecases those characters and lowercases
all others.

The titlecase break iterator can be provided to customize for arbitrary
styles, using rules and dictionaries beyond the standard iterators.
It may be more efficient to always provide an iterator to avoid
opening and closing one for each string.
The standard titlecase iterator for the root locale implements the
algorithm of Unicode TR 21.

This function uses only the setText(), first() and next() methods of the
provided break iterator.

@param titleIter A break iterator to find the first characters of words
                 that are to be titlecased.
                 If none is provided (0), then a standard titlecase
                 break iterator is opened.
                 Otherwise the provided iterator is set to the string's text.
@param locale    The locale to consider.
@return A reference to this.
@stable ICU 2.1
```

<a id="sym-1828323"></a>

## UnicodeString::toTitle

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2766 · prototype

```
UnicodeString & UnicodeString::toTitle(BreakIterator * titleIter,const Locale & locale,uint32_t options)
```

Комментарий исходника

```
Titlecase this string, with options.

Casing is locale-dependent and context-sensitive.
Titlecasing uses a break iterator to find the first characters of words
that are to be titlecased. It titlecases those characters and lowercases
all others. (This can be modified with options.)

The titlecase break iterator can be provided to customize for arbitrary
styles, using rules and dictionaries beyond the standard iterators.
It may be more efficient to always provide an iterator to avoid
opening and closing one for each string.
The standard titlecase iterator for the root locale implements the
algorithm of Unicode TR 21.

This function uses only the setText(), first() and next() methods of the
provided break iterator.

@param titleIter A break iterator to find the first characters of words
                 that are to be titlecased.
                 If none is provided (0), then a standard titlecase
                 break iterator is opened.
                 Otherwise the provided iterator is set to the string's text.
@param locale    The locale to consider.
@param options   Options bit set, usually 0. See U_TITLECASE_NO_LOWERCASE,
                 U_TITLECASE_NO_BREAK_ADJUSTMENT, U_TITLECASE_ADJUST_TO_CASED,
                 U_TITLECASE_WHOLE_STRING, U_TITLECASE_SENTENCES.
@param options Options bit set, see ucasemap_open().
@return A reference to this.
@stable ICU 3.8
```

<a id="sym-1828324"></a>

## UnicodeString::foldCase

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2783 · prototype

```
UnicodeString & UnicodeString::foldCase(uint32_t options=0)
```

Комментарий исходника

```
Case-folds the characters in this string.

Case-folding is locale-independent and not context-sensitive,
but there is an option for whether to include or exclude mappings for dotted I
and dotless i that are marked with 'T' in CaseFolding.txt.

The result may be longer or shorter than the original.

@param options Either U_FOLD_CASE_DEFAULT or U_FOLD_CASE_EXCLUDE_SPECIAL_I
@return A reference to this.
@stable ICU 2.0
```

<a id="sym-1828325"></a>

## UnicodeString::getBuffer

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2832 · prototype

```
char16_t * UnicodeString::getBuffer(int32_t minCapacity)
```

Комментарий исходника

```
Get a read/write pointer to the internal buffer.
The buffer is guaranteed to be large enough for at least minCapacity char16_ts,
writable, and is still owned by the UnicodeString object.
Calls to getBuffer(minCapacity) must not be nested, and
must be matched with calls to releaseBuffer(newLength).
If the string buffer was read-only or shared,
then it will be reallocated and copied.

An attempted nested call will return 0, and will not further modify the
state of the UnicodeString object.
It also returns 0 if the string is bogus.

The actual capacity of the string buffer may be larger than minCapacity.
getCapacity() returns the actual capacity.
For many operations, the full capacity should be used to avoid reallocations.

While the buffer is "open" between getBuffer(minCapacity)
and releaseBuffer(newLength), the following applies:
- The string length is set to 0.
- Any read API call on the UnicodeString object will behave like on a 0-length string.
- Any write API call on the UnicodeString object is disallowed and will have no effect.
- You can read from and write to the returned buffer.
- The previous string contents will still be in the buffer;
  if you want to use it, then you need to call length() before getBuffer(minCapacity).
  If the length() was greater than minCapacity, then any contents after minCapacity
  may be lost.
  The buffer contents is not NUL-terminated by getBuffer().
  If length() < getCapacity() then you can terminate it by writing a NUL
  at index length().
- You must call releaseBuffer(newLength) before and in order to
  return to normal UnicodeString operation.

@param minCapacity the minimum number of char16_ts that are to be available
       in the buffer, starting at the returned pointer;
       default to the current string capacity if minCapacity==-1
@return a writable pointer to the internal string buffer,
        or nullptr if an error occurs (nested calls, out of memory)

@see releaseBuffer
@see getTerminatedBuffer()
@stable ICU 2.0
```

<a id="sym-1828326"></a>

## UnicodeString::releaseBuffer

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2854 · prototype

```
void UnicodeString::releaseBuffer(int32_t newLength=-1)
```

Комментарий исходника

```
Release a read/write buffer on a UnicodeString object with an
"open" getBuffer(minCapacity).
This function must be called in a matched pair with getBuffer(minCapacity).
releaseBuffer(newLength) must be called if and only if a getBuffer(minCapacity) is "open".

It will set the string length to newLength, at most to the current capacity.
If newLength==-1 then it will set the length according to the
first NUL in the buffer, or to the capacity if there is no NUL.

After calling releaseBuffer(newLength) the UnicodeString is back to normal operation.

@param newLength the new length of the UnicodeString object;
       defaults to the current capacity if newLength is greater than that;
       if newLength==-1, it defaults to u_strlen(buffer) but not more than
       the current capacity of the string

@see getBuffer(int32_t minCapacity)
@stable ICU 2.0
```

<a id="sym-1828327"></a>

## UnicodeString::getBuffer

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2886 · prototype

```
const char16_t * UnicodeString::getBuffer() const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828431)

Комментарий исходника

```
Get a read-only pointer to the internal buffer.
This can be called at any time on a valid UnicodeString.

It returns 0 if the string is bogus, or
during an "open" getBuffer(minCapacity).

It can be called as many times as desired.
The pointer that it returns will remain valid until the UnicodeString object is modified,
at which time the pointer is semantically invalidated and must not be used any more.

The capacity of the buffer can be determined with getCapacity().
The part after length() may or may not be initialized and valid,
depending on the history of the UnicodeString object.

The buffer contents is (probably) not NUL-terminated.
You can check if it is with
`(s.length() < s.getCapacity() && buffer[s.length()]==0)`.
(See getTerminatedBuffer().)

The buffer may reside in read-only memory. Its contents must not
be modified.

@return a read-only pointer to the internal string buffer,
        or nullptr if the string is empty or bogus

@see getBuffer(int32_t minCapacity)
@see getTerminatedBuffer()
@stable ICU 2.0
```

<a id="sym-1828328"></a>

## UnicodeString::getTerminatedBuffer

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2921 · prototype

```
const char16_t * UnicodeString::getTerminatedBuffer()
```

Комментарий исходника

```
Get a read-only pointer to the internal buffer,
making sure that it is NUL-terminated.
This can be called at any time on a valid UnicodeString.

It returns 0 if the string is bogus, or
during an "open" getBuffer(minCapacity), or if the buffer cannot
be NUL-terminated (because memory allocation failed).

It can be called as many times as desired.
The pointer that it returns will remain valid until the UnicodeString object is modified,
at which time the pointer is semantically invalidated and must not be used any more.

The capacity of the buffer can be determined with getCapacity().
The part after length()+1 may or may not be initialized and valid,
depending on the history of the UnicodeString object.

The buffer contents is guaranteed to be NUL-terminated.
getTerminatedBuffer() may reallocate the buffer if a terminating NUL
is written.
For this reason, this function is not const, unlike getBuffer().
Note that a UnicodeString may also contain NUL characters as part of its contents.

The buffer may reside in read-only memory. Its contents must not
be modified.

@return a read-only pointer to the internal string buffer,
        or 0 if the string is empty or bogus

@see getBuffer(int32_t minCapacity)
@see getBuffer()
@stable ICU 2.2
```

<a id="sym-1828329"></a>

## UnicodeString::UnicodeString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2930 · prototype

```
UnicodeString::UnicodeString()
```

[Разбор связанной реализации](symbols-1829.md#sym-1828419)

Комментарий исходника

```
Construct an empty UnicodeString.
@stable ICU 2.0
```

<a id="sym-1828330"></a>

## UnicodeString::UnicodeString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2943 · prototype

```
UnicodeString::UnicodeString(int32_t capacity,UChar32 c,int32_t count)
```

Комментарий исходника

```
Construct a UnicodeString with capacity to hold `capacity` char16_ts
@param capacity the number of char16_ts this UnicodeString should hold
before a resize is necessary; if count is greater than 0 and count
code points c take up more space than capacity, then capacity is adjusted
accordingly.
@param c is used to initially fill the string
@param count specifies how many code points c are to be written in the
             string
@stable ICU 2.0
```

<a id="sym-1828331"></a>

## UnicodeString::UnicodeString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2954 · prototype

```
UNISTR_FROM_CHAR_EXPLICIT UnicodeString::UnicodeString(char16_t ch)
```

Комментарий исходника

```
Single char16_t (code unit) constructor.

It is recommended to mark this constructor "explicit" by
`-DUNISTR_FROM_CHAR_EXPLICIT=explicit`
on the compiler command line or similar.
@param ch the character to place in the UnicodeString
@stable ICU 2.0
```

<a id="sym-1828332"></a>

## UnicodeString::UnicodeString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2965 · prototype

```
UNISTR_FROM_CHAR_EXPLICIT UnicodeString::UnicodeString(UChar32 ch)
```

Комментарий исходника

```
Single UChar32 (code point) constructor.

It is recommended to mark this constructor "explicit" by
`-DUNISTR_FROM_CHAR_EXPLICIT=explicit`
on the compiler command line or similar.
@param ch the character to place in the UnicodeString
@stable ICU 2.0
```

<a id="sym-1828333"></a>

## UnicodeString::UnicodeString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2977 · prototype

```
UNISTR_FROM_STRING_EXPLICIT UnicodeString::UnicodeString(const char16_t * text)
```

Комментарий исходника

```
char16_t* constructor.

It is recommended to mark this constructor "explicit" by
`-DUNISTR_FROM_STRING_EXPLICIT=explicit`
on the compiler command line or similar.
@param text The characters to place in the UnicodeString.  `text`
must be NULL (U+0000) terminated.
@stable ICU 2.0
```

<a id="sym-1828334"></a>

## UnicodeString::UnicodeString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 2990 · function

```
UNISTR_FROM_STRING_EXPLICIT UnicodeString::UnicodeString(const uint16_t * text)
```

AST · строки 2990–2991

```
2991 Пустое тело функции.
```

<a id="sym-1828335"></a>

## UnicodeString::UnicodeString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3006 · function

```
UNISTR_FROM_STRING_EXPLICIT UnicodeString::UnicodeString(const wchar_t * text)
```

AST · строки 3006–3007

```
3007 Пустое тело функции.
```

<a id="sym-1828336"></a>

## UnicodeString::UnicodeString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3020 · prototype

```
UNISTR_FROM_STRING_EXPLICIT UnicodeString::UnicodeString(const std::nullptr_t text)
```

Комментарий исходника

```
nullptr_t constructor.
Effectively the same as the default constructor, makes an empty string object.

It is recommended to mark this constructor "explicit" by
`-DUNISTR_FROM_STRING_EXPLICIT=explicit`
on the compiler command line or similar.
@param text nullptr
@stable ICU 59
```

<a id="sym-1828337"></a>

## UnicodeString::UnicodeString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3029 · prototype

```
UnicodeString::UnicodeString(const char16_t * text,int32_t textLength)
```

Комментарий исходника

```
char16_t* constructor.
@param text The characters to place in the UnicodeString.
@param textLength The number of Unicode characters in `text`
to copy.
@stable ICU 2.0
```

<a id="sym-1828338"></a>

## UnicodeString::UnicodeString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3040 · function

```
UnicodeString::UnicodeString(const uint16_t * text,int32_t length)
```

AST · строки 3040–3041

```
3040 Инициализирует — : UnicodeString(ConstChar16Ptr(text), length)
3041 Пустое тело функции.
```

<a id="sym-1828339"></a>

## UnicodeString::UnicodeString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3053 · function

```
UnicodeString::UnicodeString(const wchar_t * text,int32_t length)
```

AST · строки 3053–3054

```
3053 Инициализирует — : UnicodeString(ConstChar16Ptr(text), length)
3054 Пустое тело функции.
```

<a id="sym-1828340"></a>

## UnicodeString::UnicodeString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3064 · prototype

```
UnicodeString::UnicodeString(const std::nullptr_t text,int32_t length)
```

[Разбор связанной реализации](symbols-1829.md#sym-1828421)

Комментарий исходника

```
nullptr_t constructor.
Effectively the same as the default constructor, makes an empty string object.
@param text nullptr
@param length ignored
@stable ICU 59
```

<a id="sym-1828341"></a>

## UnicodeString::UnicodeString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3088 · prototype

```
UnicodeString::UnicodeString(UBool isTerminated,ConstChar16Ptr text,int32_t textLength)
```

Комментарий исходника

```
Readonly-aliasing char16_t* constructor.
The text will be used for the UnicodeString object, but
it will not be released when the UnicodeString is destroyed.
This has copy-on-write semantics:
When the string is modified, then the buffer is first copied into
newly allocated memory.
The aliased buffer is never modified.

In an assignment to another UnicodeString, when using the copy constructor
or the assignment operator, the text will be copied.
When using fastCopyFrom(), the text will be aliased again,
so that both strings then alias the same readonly-text.

@param isTerminated specifies if `text` is `NUL`-terminated.
                    This must be true if `textLength==-1`.
@param text The characters to alias for the UnicodeString.
@param textLength The number of Unicode characters in `text` to alias.
                  If -1, then this constructor will determine the length
                  by calling `u_strlen()`.
@stable ICU 2.0
```

<a id="sym-1828342"></a>

## UnicodeString::UnicodeString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3110 · prototype

```
UnicodeString::UnicodeString(char16_t * buffer,int32_t buffLength,int32_t buffCapacity)
```

Комментарий исходника

```
Writable-aliasing char16_t* constructor.
The text will be used for the UnicodeString object, but
it will not be released when the UnicodeString is destroyed.
This has write-through semantics:
For as long as the capacity of the buffer is sufficient, write operations
will directly affect the buffer. When more capacity is necessary, then
a new buffer will be allocated and the contents copied as with regularly
constructed strings.
In an assignment to another UnicodeString, the buffer will be copied.
The extract(Char16Ptr dst) function detects whether the dst pointer is the same
as the string buffer itself and will in this case not copy the contents.

@param buffer The characters to alias for the UnicodeString.
@param buffLength The number of Unicode characters in `buffer` to alias.
@param buffCapacity The size of `buffer` in char16_ts.
@stable ICU 2.0
```

<a id="sym-1828343"></a>

## UnicodeString::UnicodeString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3121 · function

```
UnicodeString::UnicodeString(uint16_t * buffer,int32_t buffLength,int32_t buffCapacity)
```

AST · строки 3121–3122

```
3121 Инициализирует — : UnicodeString(Char16Ptr(buffer), buffLength, buffCapacity)
3122 Пустое тело функции.
```

<a id="sym-1828344"></a>

## UnicodeString::UnicodeString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3135 · function

```
UnicodeString::UnicodeString(wchar_t * buffer,int32_t buffLength,int32_t buffCapacity)
```

AST · строки 3135–3136

```
3135 Инициализирует — : UnicodeString(Char16Ptr(buffer), buffLength, buffCapacity)
3136 Пустое тело функции.
```

<a id="sym-1828345"></a>

## UnicodeString::UnicodeString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3147 · prototype

```
UnicodeString::UnicodeString(std::nullptr_t buffer,int32_t buffLength,int32_t buffCapacity)
```

[Разбор связанной реализации](symbols-1829.md#sym-1828422)

Комментарий исходника

```
Writable-aliasing nullptr_t constructor.
Effectively the same as the default constructor, makes an empty string object.
@param buffer nullptr
@param buffLength ignored
@param buffCapacity ignored
@stable ICU 59
```

<a id="sym-1828346"></a>

## UnicodeString::UnicodeString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3170 · prototype

```
UNISTR_FROM_STRING_EXPLICIT UnicodeString::UnicodeString(const char * codepageData)
```

Комментарий исходника

```
char* constructor.
Uses the default converter (and thus depends on the ICU conversion code)
unless U_CHARSET_IS_UTF8 is set to 1.

For ASCII (really "invariant character") strings it is more efficient to use
the constructor that takes a US_INV (for its enum EInvariant).
For ASCII (invariant-character) string literals, see UNICODE_STRING and
UNICODE_STRING_SIMPLE.

It is recommended to mark this constructor "explicit" by
`-DUNISTR_FROM_STRING_EXPLICIT=explicit`
on the compiler command line or similar.
@param codepageData an array of bytes, null-terminated,
                    in the platform's default codepage.
@stable ICU 2.0
@see UNICODE_STRING
@see UNICODE_STRING_SIMPLE
```

<a id="sym-1828347"></a>

## UnicodeString::UnicodeString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3180 · prototype

```
UnicodeString::UnicodeString(const char * codepageData,int32_t dataLength)
```

Комментарий исходника

```
char* constructor.
Uses the default converter (and thus depends on the ICU conversion code)
unless U_CHARSET_IS_UTF8 is set to 1.
@param codepageData an array of bytes in the platform's default codepage.
@param dataLength The number of bytes in `codepageData`.
@stable ICU 2.0
```

<a id="sym-1828348"></a>

## UnicodeString::UnicodeString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3203 · prototype

```
UnicodeString::UnicodeString(const char * codepageData,const char * codepage)
```

Комментарий исходника

```
char* constructor.
@param codepageData an array of bytes, null-terminated
@param codepage the encoding of `codepageData`.  The special
value 0 for `codepage` indicates that the text is in the
platform's default codepage.

If `codepage` is an empty string (`""`),
then a simple conversion is performed on the codepage-invariant
subset ("invariant characters") of the platform encoding. See utypes.h.
Recommendation: For invariant-character strings use the constructor
UnicodeString(const char *src, int32_t length, enum EInvariant inv)
because it avoids object code dependencies of UnicodeString on
the conversion code.

@stable ICU 2.0
```

<a id="sym-1828349"></a>

## UnicodeString::UnicodeString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3222 · prototype

```
UnicodeString::UnicodeString(const char * codepageData,int32_t dataLength,const char * codepage)
```

Комментарий исходника

```
char* constructor.
@param codepageData an array of bytes.
@param dataLength The number of bytes in `codepageData`.
@param codepage the encoding of `codepageData`.  The special
value 0 for `codepage` indicates that the text is in the
platform's default codepage.
If `codepage` is an empty string (`""`),
then a simple conversion is performed on the codepage-invariant
subset ("invariant characters") of the platform encoding. See utypes.h.
Recommendation: For invariant-character strings use the constructor
UnicodeString(const char *src, int32_t length, enum EInvariant inv)
because it avoids object code dependencies of UnicodeString on
the conversion code.

@stable ICU 2.0
```

<a id="sym-1828350"></a>

## UnicodeString::UnicodeString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3245 · prototype

```
UnicodeString::UnicodeString(const char * src,int32_t srcLength,UConverter * cnv,UErrorCode & errorCode)
```

Комментарий исходника

```
char * / UConverter constructor.
This constructor uses an existing UConverter object to
convert the codepage string to Unicode and construct a UnicodeString
from that.

The converter is reset at first.
If the error code indicates a failure before this constructor is called,
or if an error occurs during conversion or construction,
then the string will be bogus.

This function avoids the overhead of opening and closing a converter if
multiple strings are constructed.

@param src input codepage string
@param srcLength length of the input string, can be -1 for NUL-terminated strings
@param cnv converter object (ucnv_resetToUnicode() will be called),
       can be NULL for the default converter
@param errorCode normal ICU error code
@stable ICU 2.0
```

<a id="sym-1828351"></a>

## UnicodeString::UnicodeString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3275 · prototype

```
UnicodeString::UnicodeString(const char * src,int32_t length,enum EInvariant inv)
```

Комментарий исходника

```
Constructs a Unicode string from an invariant-character char * string.
About invariant characters see utypes.h.
This constructor has no runtime dependency on conversion code and is
therefore recommended over ones taking a charset name string
(where the empty string "" indicates invariant-character conversion).

Use the macro US_INV as the third, signature-distinguishing parameter.

For example:
\code
    void fn(const char *s) {
      UnicodeString ustr(s, -1, US_INV);
      // use ustr ...
    }
\endcode
@param src String using only invariant characters.
@param length Length of src, or -1 if NUL-terminated.
@param inv Signature-distinguishing paramater, use US_INV.

@see US_INV
@stable ICU 3.2
```

<a id="sym-1828352"></a>

## UnicodeString::UnicodeString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3294 · prototype

```
UnicodeString::UnicodeString(const UnicodeString & that)
```

Комментарий исходника

```
Copy constructor.

Starting with ICU 2.4, the assignment operator and the copy constructor
allocate a new buffer and copy the buffer contents even for readonly aliases.
By contrast, the fastCopyFrom() function implements the old,
more efficient but less safe behavior
of making this string also a readonly alias to the same buffer.

If the source object has an "open" buffer from getBuffer(minCapacity),
then the copy is an empty string.

@param that The UnicodeString object to copy.
@stable ICU 2.0
@see fastCopyFrom
```

<a id="sym-1828353"></a>

## UnicodeString::UnicodeString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3310 · prototype

```
UnicodeString::UnicodeString(const UnicodeString & src,int32_t srcStart)
```

Комментарий исходника

```
'Substring' constructor from tail of source string.
@param src The UnicodeString object to copy.
@param srcStart The offset into `src` at which to start copying.
@stable ICU 2.2
```

<a id="sym-1828354"></a>

## UnicodeString::UnicodeString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3319 · prototype

```
UnicodeString::UnicodeString(const UnicodeString & src,int32_t srcStart,int32_t srcLength)
```

Комментарий исходника

```
'Substring' constructor from subrange of source string.
@param src The UnicodeString object to copy.
@param srcStart The offset into `src` at which to start copying.
@param srcLength The number of characters from `src` to copy.
@stable ICU 2.2
```

<a id="sym-1828355"></a>

## UnicodeString::clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3337 · prototype

```
Replaceable * UnicodeString::clone() const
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

@see Replaceable::clone
@see getDynamicClassID
@stable ICU 2.6
```

<a id="sym-1828356"></a>

## UnicodeString::~UnicodeString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3342 · prototype

```
UnicodeString::~UnicodeString()
```

Комментарий исходника

```
Destructor.
@stable ICU 2.0
```

<a id="sym-1828357"></a>

## UnicodeString::fromUTF8

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3357 · prototype

```
UnicodeString UnicodeString::fromUTF8(StringPiece utf8)
```

Комментарий исходника

```
Create a UnicodeString from a UTF-8 string.
Illegal input is replaced with U+FFFD. Otherwise, errors result in a bogus string.
Calls u_strFromUTF8WithSub().

@param utf8 UTF-8 input string.
            Note that a StringPiece can be implicitly constructed
            from a std::string or a NUL-terminated const char * string.
@return A UnicodeString with equivalent UTF-16 contents.
@see toUTF8
@see toUTF8String
@stable ICU 4.2
```

<a id="sym-1828358"></a>

## UnicodeString::fromUTF32

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3370 · prototype

```
UnicodeString UnicodeString::fromUTF32(const UChar32 * utf32,int32_t length)
```

Комментарий исходника

```
Create a UnicodeString from a UTF-32 string.
Illegal input is replaced with U+FFFD. Otherwise, errors result in a bogus string.
Calls u_strFromUTF32WithSub().

@param utf32 UTF-32 input string. Must not be NULL.
@param length Length of the input string, or -1 if NUL-terminated.
@return A UnicodeString with equivalent UTF-16 contents.
@see toUTF32
@stable ICU 4.2
```

<a id="sym-1828359"></a>

## UnicodeString::unescape

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3408 · prototype

```
UnicodeString UnicodeString::unescape() const
```

Комментарий исходника

```
Unescape a string of characters and return a string containing
the result.  The following escape sequences are recognized:

\\uhhhh       4 hex digits; h in [0-9A-Fa-f]
\\Uhhhhhhhh   8 hex digits
\\xhh         1-2 hex digits
\\ooo         1-3 octal digits; o in [0-7]
\\cX          control-X; X is masked with 0x1F

as well as the standard ANSI C escapes:

\\a => U+0007, \\b => U+0008, \\t => U+0009, \\n => U+000A,
\\v => U+000B, \\f => U+000C, \\r => U+000D, \\e => U+001B,
\\" => U+0022, \\' => U+0027, \\? => U+003F, \\\\ => U+005C

Anything else following a backslash is generically escaped.  For
example, "[a\\-z]" returns "[a-z]".

If an escape sequence is ill-formed, this method returns an empty
string.  An example of an ill-formed sequence is "\\u" followed by
fewer than 4 hex digits.

This function is similar to u_unescape() but not identical to it.
The latter takes a source char*, so it does escape recognition
and also invariant conversion.

@return a string with backslash escapes interpreted, or an
empty string on error.
@see UnicodeString#unescapeAt()
@see u_unescape()
@see u_unescapeAt()
@stable ICU 2.0
```

<a id="sym-1828360"></a>

## UnicodeString::unescapeAt

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3429 · prototype

```
UChar32 UnicodeString::unescapeAt(int32_t & offset) const
```

Комментарий исходника

```
Unescape a single escape sequence and return the represented
character.  See unescape() for a listing of the recognized escape
sequences.  The character at offset-1 is assumed (without
checking) to be a backslash.  If the escape sequence is
ill-formed, or the offset is out of range, U_SENTINEL=-1 is
returned.

@param offset an input output parameter.  On input, it is the
offset into this string where the escape sequence is located,
after the initial backslash.  On output, it is advanced after the
last character parsed.  On error, it is not advanced at all.
@return the character represented by the escape sequence at
offset, or U_SENTINEL=-1 on error.
@see UnicodeString#unescape()
@see u_unescape()
@see u_unescapeAt()
@stable ICU 2.0
```

<a id="sym-1828361"></a>

## UnicodeString::getStaticClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3436 · prototype

```
UClassID U_EXPORT2 UnicodeString::getStaticClassID()
```

Комментарий исходника

```
ICU "poor man's RTTI", returns a UClassID for this class.

@stable ICU 2.2
```

<a id="sym-1828362"></a>

## UnicodeString::getDynamicClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3443 · prototype

```
UClassID UnicodeString::getDynamicClassID() const
```

Комментарий исходника

```
ICU "poor man's RTTI", returns a UClassID for the actual class.

@stable ICU 2.2
```

<a id="sym-1828363"></a>

## UnicodeString::getLength

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3454 · prototype

```
int32_t UnicodeString::getLength() const
```

Комментарий исходника

```
Implement Replaceable::getLength() (see jitterbug 1027).
@stable ICU 2.4
```

<a id="sym-1828364"></a>

## UnicodeString::getCharAt

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3461 · prototype

```
char16_t UnicodeString::getCharAt(int32_t offset) const
```

Комментарий исходника

```
The change in Replaceable to use virtual getCharAt() allows
UnicodeString::charAt() to be inline again (see jitterbug 709).
@stable ICU 2.4
```

<a id="sym-1828365"></a>

## UnicodeString::getChar32At

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3468 · prototype

```
UChar32 UnicodeString::getChar32At(int32_t offset) const
```

Комментарий исходника

```
The change in Replaceable to use virtual getChar32At() allows
UnicodeString::char32At() to be inline again (see jitterbug 709).
@stable ICU 2.4
```

<a id="sym-1828366"></a>

## UnicodeString::setToUTF8

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3472 · prototype

```
UnicodeString & UnicodeString::setToUTF8(StringPiece utf8)
```

Комментарий исходника

```
For char* constructors. Could be made public.
```

<a id="sym-1828367"></a>

## UnicodeString::toUTF8

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3479 · prototype

```
int32_t UnicodeString::toUTF8(int32_t start,int32_t len,char * target,int32_t capacity) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1725](symbols-1829.md#sym-1828252)

<a id="sym-1828368"></a>

## UnicodeString::doEquals

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3486 · prototype

```
UBool UnicodeString::doEquals(const UnicodeString & text,int32_t len) const
```

Комментарий исходника

```
Internal string contents comparison, called by operator==.
Requires: this & text not bogus and have same lengths.
```

<a id="sym-1828369"></a>

## UnicodeString::doCompare

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3489 · prototype

```
int8_t UnicodeString::doCompare(int32_t start,int32_t length,const UnicodeString & srcText,int32_t srcStart,int32_t srcLength) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828432)

<a id="sym-1828370"></a>

## UnicodeString::doCompare

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3495 · prototype

```
int8_t UnicodeString::doCompare(int32_t start,int32_t length,const char16_t * srcChars,int32_t srcStart,int32_t srcLength) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 3962](symbols-1829.md#sym-1828435) · [строка 3966](symbols-1829.md#sym-1828436) · [строка 3970](symbols-1829.md#sym-1828437) · [строка 3974](symbols-1829.md#sym-1828438)

<a id="sym-1828371"></a>

## UnicodeString::doCompareCodePointOrder

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3502 · prototype

```
int8_t UnicodeString::doCompareCodePointOrder(int32_t start,int32_t length,const UnicodeString & srcText,int32_t srcStart,int32_t srcLength) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828446)

<a id="sym-1828372"></a>

## UnicodeString::doCompareCodePointOrder

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3508 · prototype

```
int8_t UnicodeString::doCompareCodePointOrder(int32_t start,int32_t length,const char16_t * srcChars,int32_t srcStart,int32_t srcLength) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 4039](symbols-1829.md#sym-1828447) · [строка 4045](symbols-1829.md#sym-1828448) · [строка 4050](symbols-1829.md#sym-1828449) · [строка 4058](symbols-1829.md#sym-1828450)

<a id="sym-1828373"></a>

## UnicodeString::doCaseCompare

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3515 · prototype

```
int8_t UnicodeString::doCaseCompare(int32_t start,int32_t length,const UnicodeString & srcText,int32_t srcStart,int32_t srcLength,uint32_t options) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828454)

<a id="sym-1828374"></a>

## UnicodeString::doCaseCompare

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3523 · prototype

```
int8_t UnicodeString::doCaseCompare(int32_t start,int32_t length,const char16_t * srcChars,int32_t srcStart,int32_t srcLength,uint32_t options) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 4101](symbols-1829.md#sym-1828455) · [строка 4109](symbols-1829.md#sym-1828456) · [строка 4116](symbols-1829.md#sym-1828457) · [строка 4126](symbols-1829.md#sym-1828458)

<a id="sym-1828375"></a>

## UnicodeString::doIndexOf

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3530 · prototype

```
int32_t UnicodeString::doIndexOf(char16_t c,int32_t start,int32_t length) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 4209](symbols-1829.md#sym-1828468) · [строка 4215](symbols-1829.md#sym-1828469) · [строка 4219](symbols-1829.md#sym-1828470) · [строка 4229](symbols-1829.md#sym-1828472)

<a id="sym-1828376"></a>

## UnicodeString::doIndexOf

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3534 · prototype

```
int32_t UnicodeString::doIndexOf(UChar32 c,int32_t start,int32_t length) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 4209](symbols-1829.md#sym-1828468) · [строка 4215](symbols-1829.md#sym-1828469) · [строка 4219](symbols-1829.md#sym-1828470) · [строка 4229](symbols-1829.md#sym-1828472)

<a id="sym-1828377"></a>

## UnicodeString::doLastIndexOf

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3538 · prototype

```
int32_t UnicodeString::doLastIndexOf(char16_t c,int32_t start,int32_t length) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 4291](symbols-1829.md#sym-1828480) · [строка 4297](symbols-1829.md#sym-1828481) · [строка 4302](symbols-1829.md#sym-1828482) · [строка 4313](symbols-1829.md#sym-1828484)

<a id="sym-1828378"></a>

## UnicodeString::doLastIndexOf

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3542 · prototype

```
int32_t UnicodeString::doLastIndexOf(UChar32 c,int32_t start,int32_t length) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 4291](symbols-1829.md#sym-1828480) · [строка 4297](symbols-1829.md#sym-1828481) · [строка 4302](symbols-1829.md#sym-1828482) · [строка 4313](symbols-1829.md#sym-1828484)

<a id="sym-1828379"></a>

## UnicodeString::doExtract

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3546 · prototype

```
void UnicodeString::doExtract(int32_t start,int32_t length,char16_t * dst,int32_t dstStart) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 4464](symbols-1829.md#sym-1828504) · [строка 4470](symbols-1829.md#sym-1828505) · [строка 4494](symbols-1829.md#sym-1828507)

<a id="sym-1828380"></a>

## UnicodeString::doExtract

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3551 · prototype

```
void UnicodeString::doExtract(int32_t start,int32_t length,UnicodeString & target) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828503)

<a id="sym-1828381"></a>

## UnicodeString::doCharAt

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3555 · prototype

```
char16_t UnicodeString::doCharAt(int32_t offset) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828509)

<a id="sym-1828382"></a>

## UnicodeString::doReplace

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3557 · prototype

```
UnicodeString & UnicodeString::doReplace(int32_t start,int32_t length,const UnicodeString & srcText,int32_t srcStart,int32_t srcLength)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 4391](symbols-1829.md#sym-1828494) · [строка 4399](symbols-1829.md#sym-1828495) · [строка 4406](symbols-1829.md#sym-1828496) · [строка 4414](symbols-1829.md#sym-1828497)

<a id="sym-1828383"></a>

## UnicodeString::doReplace

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3563 · prototype

```
UnicodeString & UnicodeString::doReplace(int32_t start,int32_t length,const char16_t * srcChars,int32_t srcStart,int32_t srcLength)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 4391](symbols-1829.md#sym-1828494) · [строка 4399](symbols-1829.md#sym-1828495) · [строка 4406](symbols-1829.md#sym-1828496) · [строка 4414](symbols-1829.md#sym-1828497)

<a id="sym-1828384"></a>

## UnicodeString::doAppend

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3569 · prototype

```
UnicodeString & UnicodeString::doAppend(const UnicodeString & src,int32_t srcStart,int32_t srcLength)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 4621](symbols-1829.md#sym-1828526) · [строка 4625](symbols-1829.md#sym-1828527) · [строка 4631](symbols-1829.md#sym-1828528) · [строка 4636](symbols-1829.md#sym-1828529)

<a id="sym-1828385"></a>

## UnicodeString::doAppend

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3570 · prototype

```
UnicodeString & UnicodeString::doAppend(const char16_t * srcChars,int32_t srcStart,int32_t srcLength)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 4621](symbols-1829.md#sym-1828526) · [строка 4625](symbols-1829.md#sym-1828527) · [строка 4631](symbols-1829.md#sym-1828528) · [строка 4636](symbols-1829.md#sym-1828529)

<a id="sym-1828386"></a>

## UnicodeString::doReverse

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3572 · prototype

```
UnicodeString & UnicodeString::doReverse(int32_t start,int32_t length)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 4742](symbols-1829.md#sym-1828545) · [строка 4747](symbols-1829.md#sym-1828546)

<a id="sym-1828387"></a>

## UnicodeString::doHashCode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3576 · prototype

```
int32_t UnicodeString::doHashCode(void) const
```

Комментарий исходника

```
calculate hash code
```

<a id="sym-1828388"></a>

## UnicodeString::getArrayStart

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3580 · prototype

```
char16_t * UnicodeString::getArrayStart(void)
```

Употребления имени в той же области · [строка 4506](symbols-1829.md#sym-1828509)

Комментарий исходника

```
get pointer to start of array
these do not check for kOpenGetBuffer, unlike the public getBuffer() function
```

<a id="sym-1828389"></a>

## UnicodeString::getArrayStart

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3581 · prototype

```
const char16_t * UnicodeString::getArrayStart(void) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 4506](symbols-1829.md#sym-1828509)

<a id="sym-1828390"></a>

## UnicodeString::hasShortLength

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3583 · prototype

```
UBool UnicodeString::hasShortLength() const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828423)

<a id="sym-1828391"></a>

## UnicodeString::getShortLength

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3584 · prototype

```
int32_t UnicodeString::getShortLength() const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828424)

<a id="sym-1828392"></a>

## UnicodeString::isWritable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3588 · prototype

```
UBool UnicodeString::isWritable() const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828429)

Комментарий исходника

```
A UnicodeString object (not necessarily its current buffer)
is writable unless it isBogus() or it has an "open" getBuffer(minCapacity).
```

<a id="sym-1828393"></a>

## UnicodeString::isBufferWritable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3591 · prototype

```
UBool UnicodeString::isBufferWritable() const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828430)

Комментарий исходника

```
Is the current buffer writable?
```

<a id="sym-1828394"></a>

## UnicodeString::setZeroLength

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3594 · prototype

```
void UnicodeString::setZeroLength()
```

[Разбор связанной реализации](symbols-1829.md#sym-1828513)

Комментарий исходника

```
None of the following does releaseArray().
```

<a id="sym-1828395"></a>

## UnicodeString::setShortLength

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3595 · prototype

```
void UnicodeString::setShortLength(int32_t len)
```

[Разбор связанной реализации](symbols-1829.md#sym-1828514)

<a id="sym-1828396"></a>

## UnicodeString::setLength

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3596 · prototype

```
void UnicodeString::setLength(int32_t len)
```

[Разбор связанной реализации](symbols-1829.md#sym-1828515)

<a id="sym-1828397"></a>

## UnicodeString::setToEmpty

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3597 · prototype

```
void UnicodeString::setToEmpty()
```

[Разбор связанной реализации](symbols-1829.md#sym-1828516)

<a id="sym-1828398"></a>

## UnicodeString::setArray

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3598 · prototype

```
void UnicodeString::setArray(char16_t * array,int32_t len,int32_t capacity)
```

[Разбор связанной реализации](symbols-1829.md#sym-1828517)

<a id="sym-1828399"></a>

## UnicodeString::allocate

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3605 · prototype

```
UBool UnicodeString::allocate(int32_t capacity)
```

Комментарий исходника

```
allocate the array; result may be the stack buffer
sets refCount to 1 if appropriate
sets fArray, fCapacity, and flags
sets length to 0
returns boolean for success or failure
```

<a id="sym-1828400"></a>

## UnicodeString::releaseArray

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3608 · prototype

```
void UnicodeString::releaseArray(void)
```

Комментарий исходника

```
release the array if owned
```

<a id="sym-1828401"></a>

## UnicodeString::unBogus

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3611 · prototype

```
void UnicodeString::unBogus()
```

Комментарий исходника

```
turn a bogus string into an empty one
```

<a id="sym-1828402"></a>

## UnicodeString::copyFrom

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3614 · prototype

```
UnicodeString & UnicodeString::copyFrom(const UnicodeString & src,UBool fastCopy=FALSE)
```

Комментарий исходника

```
implements assigment operator, copy constructor, and fastCopyFrom()
```

<a id="sym-1828403"></a>

## UnicodeString::copyFieldsFrom

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3617 · prototype

```
void UnicodeString::copyFieldsFrom(UnicodeString & src,UBool setSrcToBogus)
```

Комментарий исходника

```
Copies just the fields without memory management.
```

<a id="sym-1828404"></a>

## UnicodeString::pinIndex

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3620 · prototype

```
void UnicodeString::pinIndex(int32_t & start) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828415)

Комментарий исходника

```
Pin start and limit to acceptable values.
```

<a id="sym-1828405"></a>

## UnicodeString::pinIndices

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3621 · prototype

```
void UnicodeString::pinIndices(int32_t & start,int32_t & length) const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828416)

<a id="sym-1828406"></a>

## UnicodeString::doExtract

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3627 · prototype

```
int32_t UnicodeString::doExtract(int32_t start,int32_t length,char * dest,int32_t destCapacity,UConverter * cnv,UErrorCode & errorCode) const
```

Употребления имени в той же области · [строка 4464](symbols-1829.md#sym-1828504) · [строка 4470](symbols-1829.md#sym-1828505) · [строка 4494](symbols-1829.md#sym-1828507)

Комментарий исходника

```
Internal extract() using UConverter.
```

<a id="sym-1828407"></a>

## UnicodeString::doCodepageCreate

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3642 · prototype

```
void UnicodeString::doCodepageCreate(const char * codepageData,int32_t dataLength,const char * codepage)
```

Комментарий исходника

```
Real constructor for converting from codepage data.
It assumes that it is called with !fRefCounted.

If `codepage==0`, then the default converter
is used for the platform encoding.
If `codepage` is an empty string (`""`),
then a simple conversion is performed on the codepage-invariant
subset ("invariant characters") of the platform encoding. See utypes.h.
```

<a id="sym-1828408"></a>

## UnicodeString::doCodepageCreate

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3651 · prototype

```
void UnicodeString::doCodepageCreate(const char * codepageData,int32_t dataLength,UConverter * converter,UErrorCode & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828409"></a>

## UnicodeString::cloneArrayIfNeeded

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3669 · prototype

```
UBool UnicodeString::cloneArrayIfNeeded(int32_t newCapacity=-1,int32_t growCapacity=-1,UBool doCopyArray=TRUE,int32_t ** pBufferToDelete=0,UBool forceClone=FALSE)
```

Комментарий исходника

```
This function is called when write access to the array
is necessary.

We need to make a copy of the array if
the buffer is read-only, or
the buffer is refCounted (shared), and refCount>1, or
the buffer is too small.

Return FALSE if memory could not be allocated.
```

<a id="sym-1828410"></a>

## UnicodeString::caseMap

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3681 · prototype

```
UnicodeString & UnicodeString::caseMap(int32_t caseLocale,uint32_t options,BreakIterator * iter,UStringCaseMapper * stringCaseMapper)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828411"></a>

## UnicodeString::addRef

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3688 · prototype

```
void UnicodeString::addRef(void)
```

Комментарий исходника

```
ref counting
```

<a id="sym-1828412"></a>

## UnicodeString::removeRef

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3689 · prototype

```
int32_t UnicodeString::removeRef(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828413"></a>

## UnicodeString::refCount

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3690 · prototype

```
int32_t UnicodeString::refCount(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1828414"></a>

## operator +

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3798 · prototype

```
U_COMMON_API UnicodeString U_EXPORT2 operator +(const UnicodeString & s1,const UnicodeString & s2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828415"></a>

## UnicodeString::pinIndex

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3809 · function

```
void UnicodeString::pinIndex(int32_t & start) const
```

AST · строки 3809–3817

```
3812 Если (start < 0)
3813   Записывает в start значение 0
3814 Иначе
3814   Если (start > length())
3815     Записывает в start значение length()
```

<a id="sym-1828416"></a>

## UnicodeString::pinIndices

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3820 · function

```
void UnicodeString::pinIndices(int32_t & start,int32_t & _length) const
```

AST · строки 3820–3835

```
3824 Объявляет — int32_t len = length();
3825 Если (start < 0)
3826   Записывает в start значение 0
3827 Иначе
3827   Если (start > len)
3828     Записывает в start значение len
3830 Если (_length < 0)
3831   Записывает в _length значение 0
3832 Иначе
3832   Если (_length > (len - start))
3833     Записывает в _length значение (len - start)
```

<a id="sym-1828417"></a>

## UnicodeString::getArrayStart

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3838 · function

```
char16_t * UnicodeString::getArrayStart()
```

AST · строки 3838–3841

```
3839 Возвращает (fUnion.fFields.fLengthAndFlags&kUsingStackBuffer) ? fUnion.fStackFields.fBuffer : fUnion.fFields.fArray
```

<a id="sym-1828418"></a>

## UnicodeString::getArrayStart

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3844 · function

```
const char16_t * UnicodeString::getArrayStart() const
```

AST · строки 3844–3847

```
3845 Возвращает (fUnion.fFields.fLengthAndFlags&kUsingStackBuffer) ? fUnion.fStackFields.fBuffer : fUnion.fFields.fArray
```

<a id="sym-1828419"></a>

## UnicodeString::UnicodeString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3854 · function

```
UnicodeString::UnicodeString()
```

Выполняет присваивание fUnion.fStackFields.fLengthAndFlags из kShortString. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3854–3856

```
3855 Записывает в fUnion.fStackFields.fLengthAndFlags значение kShortString
```

<a id="sym-1828420"></a>

## UnicodeString::UnicodeString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3858 · function

```
UnicodeString::UnicodeString(const std::nullptr_t)
```

Выполняет присваивание fUnion.fStackFields.fLengthAndFlags из kShortString. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3858–3860

```
3859 Записывает в fUnion.fStackFields.fLengthAndFlags значение kShortString
```

<a id="sym-1828421"></a>

## UnicodeString::UnicodeString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3862 · function

```
UnicodeString::UnicodeString(const std::nullptr_t,int32_t)
```

Выполняет присваивание fUnion.fStackFields.fLengthAndFlags из kShortString. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3862–3864

```
3863 Записывает в fUnion.fStackFields.fLengthAndFlags значение kShortString
```

<a id="sym-1828422"></a>

## UnicodeString::UnicodeString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3866 · function

```
UnicodeString::UnicodeString(std::nullptr_t,int32_t,int32_t)
```

Выполняет присваивание fUnion.fStackFields.fLengthAndFlags из kShortString. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3866–3868

```
3867 Записывает в fUnion.fStackFields.fLengthAndFlags значение kShortString
```

<a id="sym-1828423"></a>

## UnicodeString::hasShortLength

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3874 · function

```
UBool UnicodeString::hasShortLength() const
```

Результат определяет оператор >= для левого операнда fUnion.fFields.fLengthAndFlags и правого операнда 0.

AST · строки 3874–3876

```
3875 Возвращает fUnion.fFields.fLengthAndFlags>=0
```

<a id="sym-1828424"></a>

## UnicodeString::getShortLength

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3879 · function

```
int32_t UnicodeString::getShortLength() const
```

AST · строки 3879–3883

```
3882 Возвращает fUnion.fFields.fLengthAndFlags>>kLengthShift
```

<a id="sym-1828425"></a>

## UnicodeString::length

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3886 · function

```
int32_t UnicodeString::length() const
```

AST · строки 3886–3888

```
3887 Возвращает hasShortLength() ? getShortLength() : fUnion.fFields.fLength
```

<a id="sym-1828426"></a>

## UnicodeString::getCapacity

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3891 · function

```
int32_t UnicodeString::getCapacity() const
```

AST · строки 3891–3894

```
3892 Возвращает (fUnion.fFields.fLengthAndFlags&kUsingStackBuffer) ? US_STACKBUF_SIZE : fUnion.fFields.fCapacity
```

<a id="sym-1828427"></a>

## UnicodeString::hashCode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3897 · function

```
int32_t UnicodeString::hashCode() const
```

Возвращает результат doHashCode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3897–3898

```
3898 Возвращает doHashCode()
```

<a id="sym-1828428"></a>

## UnicodeString::isBogus

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3901 · function

```
UBool UnicodeString::isBogus() const
```

AST · строки 3901–3902

```
3902 Возвращает (UBool)(fUnion.fFields.fLengthAndFlags & kIsBogus)
```

<a id="sym-1828429"></a>

## UnicodeString::isWritable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3905 · function

```
UBool UnicodeString::isWritable() const
```

AST · строки 3905–3906

```
3906 Возвращает (UBool)!(fUnion.fFields.fLengthAndFlags&(kOpenGetBuffer|kIsBogus))
```

<a id="sym-1828430"></a>

## UnicodeString::isBufferWritable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3909 · function

```
UBool UnicodeString::isBufferWritable() const
```

AST · строки 3909–3914

```
3911 Возвращает (UBool)( !(fUnion.fFields.fLengthAndFlags&(kOpenGetBuffer|kIsBogus|kBufferIsReadonly)) && (!(fUnion.fFields.fLengthAndFlags&kRefCounted) || refCount()==1))
```

<a id="sym-1828431"></a>

## UnicodeString::getBuffer

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3917 · function

```
const char16_t * UnicodeString::getBuffer() const
```

AST · строки 3917–3925

```
3918 Если (fUnion.fFields.fLengthAndFlags&(kIsBogus|kOpenGetBuffer))
3919   Возвращает nullptr
3920 Иначе
3920   Если (fUnion.fFields.fLengthAndFlags&kUsingStackBuffer)
3921     Возвращает fUnion.fStackFields.fBuffer
3922   Иначе
3923     Возвращает fUnion.fFields.fArray
```

<a id="sym-1828432"></a>

## UnicodeString::doCompare

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3931 · function

```
int8_t UnicodeString::doCompare(int32_t start,int32_t thisLength,const UnicodeString & srcText,int32_t srcStart,int32_t srcLength) const
```

AST · строки 3931–3943

```
3937 Если (srcText.isBogus())
3938   Возвращает (int8_t)!isBogus()
3939 Иначе
3940   Вызывает srcText.pinIndices(srcStart, srcLength)
3941   Возвращает doCompare(start, thisLength, srcText.getArrayStart(), srcStart, srcLength)
```

<a id="sym-1828433"></a>

## UnicodeString::operator ==

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3946 · function

```
UBool UnicodeString::operator ==(const UnicodeString & text) const
```

AST · строки 3946–3954

```
3948 Если (isBogus())
3949   Возвращает text.isBogus()
3950 Иначе
3951   Объявляет — int32_t len = length(), textLength = text.length();
3952   Возвращает !text.isBogus() && len == textLength && doEquals(text, len)
```

<a id="sym-1828434"></a>

## UnicodeString::operator !=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3957 · function

```
UBool UnicodeString::operator !=(const UnicodeString & text) const
```

AST · строки 3957–3958

```
3958 Возвращает (! operator==(text))
```

<a id="sym-1828435"></a>

## UnicodeString::operator >

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3961 · function

```
UBool UnicodeString::operator >(const UnicodeString & text) const
```

AST · строки 3961–3962

```
3962 Возвращает doCompare(0, length(), text, 0, text.length()) == 1
```

<a id="sym-1828436"></a>

## UnicodeString::operator <

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3965 · function

```
UBool UnicodeString::operator <(const UnicodeString & text) const
```

AST · строки 3965–3966

```
3966 Возвращает doCompare(0, length(), text, 0, text.length()) == -1
```

<a id="sym-1828437"></a>

## UnicodeString::operator >=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3969 · function

```
UBool UnicodeString::operator >=(const UnicodeString & text) const
```

AST · строки 3969–3970

```
3970 Возвращает doCompare(0, length(), text, 0, text.length()) != -1
```

<a id="sym-1828438"></a>

## UnicodeString::operator <=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3973 · function

```
UBool UnicodeString::operator <=(const UnicodeString & text) const
```

AST · строки 3973–3974

```
3974 Возвращает doCompare(0, length(), text, 0, text.length()) != 1
```

<a id="sym-1828439"></a>

## UnicodeString::compare

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3977 · function

```
int8_t UnicodeString::compare(const UnicodeString & text) const
```

AST · строки 3977–3978

```
3978 Возвращает doCompare(0, length(), text, 0, text.length())
```

<a id="sym-1828440"></a>

## UnicodeString::compare

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3981 · function

```
int8_t UnicodeString::compare(int32_t start,int32_t _length,const UnicodeString & srcText) const
```

AST · строки 3981–3984

```
3984 Возвращает doCompare(start, _length, srcText, 0, srcText.length())
```

<a id="sym-1828441"></a>

## UnicodeString::compare

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3987 · function

```
int8_t UnicodeString::compare(ConstChar16Ptr srcChars,int32_t srcLength) const
```

AST · строки 3987–3989

```
3989 Возвращает doCompare(0, length(), srcChars, 0, srcLength)
```

<a id="sym-1828442"></a>

## UnicodeString::compare

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 3992 · function

```
int8_t UnicodeString::compare(int32_t start,int32_t _length,const UnicodeString & srcText,int32_t srcStart,int32_t srcLength) const
```

Возвращает результат doCompare с аргументами start, _length, srcText, srcStart, srcLength. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3992–3997

```
3997 Возвращает doCompare(start, _length, srcText, srcStart, srcLength)
```

<a id="sym-1828443"></a>

## UnicodeString::compare

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4000 · function

```
int8_t UnicodeString::compare(int32_t start,int32_t _length,const char16_t * srcChars) const
```

Возвращает результат doCompare с аргументами start, _length, srcChars, 0, _length. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4000–4003

```
4003 Возвращает doCompare(start, _length, srcChars, 0, _length)
```

<a id="sym-1828444"></a>

## UnicodeString::compare

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4006 · function

```
int8_t UnicodeString::compare(int32_t start,int32_t _length,const char16_t * srcChars,int32_t srcStart,int32_t srcLength) const
```

Возвращает результат doCompare с аргументами start, _length, srcChars, srcStart, srcLength. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4006–4011

```
4011 Возвращает doCompare(start, _length, srcChars, srcStart, srcLength)
```

<a id="sym-1828445"></a>

## UnicodeString::compareBetween

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4014 · function

```
int8_t UnicodeString::compareBetween(int32_t start,int32_t limit,const UnicodeString & srcText,int32_t srcStart,int32_t srcLimit) const
```

Возвращает результат doCompare с аргументами start, limit - start, srcText, srcStart, srcLimit - srcStart. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4014–4020

```
4019 Возвращает doCompare(start, limit - start, srcText, srcStart, srcLimit - srcStart)
```

<a id="sym-1828446"></a>

## UnicodeString::doCompareCodePointOrder

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4023 · function

```
int8_t UnicodeString::doCompareCodePointOrder(int32_t start,int32_t thisLength,const UnicodeString & srcText,int32_t srcStart,int32_t srcLength) const
```

AST · строки 4023–4035

```
4029 Если (srcText.isBogus())
4030   Возвращает (int8_t)!isBogus()
4031 Иначе
4032   Вызывает srcText.pinIndices(srcStart, srcLength)
4033   Возвращает doCompareCodePointOrder(start, thisLength, srcText.getArrayStart(), srcStart, srcLength)
```

<a id="sym-1828447"></a>

## UnicodeString::compareCodePointOrder

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4038 · function

```
int8_t UnicodeString::compareCodePointOrder(const UnicodeString & text) const
```

AST · строки 4038–4039

```
4039 Возвращает doCompareCodePointOrder(0, length(), text, 0, text.length())
```

<a id="sym-1828448"></a>

## UnicodeString::compareCodePointOrder

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4042 · function

```
int8_t UnicodeString::compareCodePointOrder(int32_t start,int32_t _length,const UnicodeString & srcText) const
```

AST · строки 4042–4045

```
4045 Возвращает doCompareCodePointOrder(start, _length, srcText, 0, srcText.length())
```

<a id="sym-1828449"></a>

## UnicodeString::compareCodePointOrder

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4048 · function

```
int8_t UnicodeString::compareCodePointOrder(ConstChar16Ptr srcChars,int32_t srcLength) const
```

AST · строки 4048–4050

```
4050 Возвращает doCompareCodePointOrder(0, length(), srcChars, 0, srcLength)
```

<a id="sym-1828450"></a>

## UnicodeString::compareCodePointOrder

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4053 · function

```
int8_t UnicodeString::compareCodePointOrder(int32_t start,int32_t _length,const UnicodeString & srcText,int32_t srcStart,int32_t srcLength) const
```

Возвращает результат doCompareCodePointOrder с аргументами start, _length, srcText, srcStart, srcLength. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4053–4058

```
4058 Возвращает doCompareCodePointOrder(start, _length, srcText, srcStart, srcLength)
```

<a id="sym-1828451"></a>

## UnicodeString::compareCodePointOrder

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4061 · function

```
int8_t UnicodeString::compareCodePointOrder(int32_t start,int32_t _length,const char16_t * srcChars) const
```

Возвращает результат doCompareCodePointOrder с аргументами start, _length, srcChars, 0, _length. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4061–4064

```
4064 Возвращает doCompareCodePointOrder(start, _length, srcChars, 0, _length)
```

<a id="sym-1828452"></a>

## UnicodeString::compareCodePointOrder

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4067 · function

```
int8_t UnicodeString::compareCodePointOrder(int32_t start,int32_t _length,const char16_t * srcChars,int32_t srcStart,int32_t srcLength) const
```

Возвращает результат doCompareCodePointOrder с аргументами start, _length, srcChars, srcStart, srcLength. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4067–4072

```
4072 Возвращает doCompareCodePointOrder(start, _length, srcChars, srcStart, srcLength)
```

<a id="sym-1828453"></a>

## UnicodeString::compareCodePointOrderBetween

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4075 · function

```
int8_t UnicodeString::compareCodePointOrderBetween(int32_t start,int32_t limit,const UnicodeString & srcText,int32_t srcStart,int32_t srcLimit) const
```

Возвращает результат doCompareCodePointOrder с аргументами start, limit - start, srcText, srcStart, srcLimit - srcStart. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4075–4081

```
4080 Возвращает doCompareCodePointOrder(start, limit - start, srcText, srcStart, srcLimit - srcStart)
```

<a id="sym-1828454"></a>

## UnicodeString::doCaseCompare

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4084 · function

```
int8_t UnicodeString::doCaseCompare(int32_t start,int32_t thisLength,const UnicodeString & srcText,int32_t srcStart,int32_t srcLength,uint32_t options) const
```

AST · строки 4084–4097

```
4091 Если (srcText.isBogus())
4092   Возвращает (int8_t)!isBogus()
4093 Иначе
4094   Вызывает srcText.pinIndices(srcStart, srcLength)
4095   Возвращает doCaseCompare(start, thisLength, srcText.getArrayStart(), srcStart, srcLength, options)
```

<a id="sym-1828455"></a>

## UnicodeString::caseCompare

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4100 · function

```
int8_t UnicodeString::caseCompare(const UnicodeString & text,uint32_t options) const
```

AST · строки 4100–4102

```
4101 Возвращает doCaseCompare(0, length(), text, 0, text.length(), options)
```

<a id="sym-1828456"></a>

## UnicodeString::caseCompare

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4105 · function

```
int8_t UnicodeString::caseCompare(int32_t start,int32_t _length,const UnicodeString & srcText,uint32_t options) const
```

AST · строки 4105–4110

```
4109 Возвращает doCaseCompare(start, _length, srcText, 0, srcText.length(), options)
```

<a id="sym-1828457"></a>

## UnicodeString::caseCompare

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4113 · function

```
int8_t UnicodeString::caseCompare(ConstChar16Ptr srcChars,int32_t srcLength,uint32_t options) const
```

AST · строки 4113–4117

```
4116 Возвращает doCaseCompare(0, length(), srcChars, 0, srcLength, options)
```

<a id="sym-1828458"></a>

## UnicodeString::caseCompare

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4120 · function

```
int8_t UnicodeString::caseCompare(int32_t start,int32_t _length,const UnicodeString & srcText,int32_t srcStart,int32_t srcLength,uint32_t options) const
```

Возвращает результат doCaseCompare с аргументами start, _length, srcText, srcStart, srcLength, options. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4120–4127

```
4126 Возвращает doCaseCompare(start, _length, srcText, srcStart, srcLength, options)
```

<a id="sym-1828459"></a>

## UnicodeString::caseCompare

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4130 · function

```
int8_t UnicodeString::caseCompare(int32_t start,int32_t _length,const char16_t * srcChars,uint32_t options) const
```

Возвращает результат doCaseCompare с аргументами start, _length, srcChars, 0, _length, options. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4130–4135

```
4134 Возвращает doCaseCompare(start, _length, srcChars, 0, _length, options)
```

<a id="sym-1828460"></a>

## UnicodeString::caseCompare

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4138 · function

```
int8_t UnicodeString::caseCompare(int32_t start,int32_t _length,const char16_t * srcChars,int32_t srcStart,int32_t srcLength,uint32_t options) const
```

Возвращает результат doCaseCompare с аргументами start, _length, srcChars, srcStart, srcLength, options. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4138–4145

```
4144 Возвращает doCaseCompare(start, _length, srcChars, srcStart, srcLength, options)
```

<a id="sym-1828461"></a>

## UnicodeString::caseCompareBetween

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4148 · function

```
int8_t UnicodeString::caseCompareBetween(int32_t start,int32_t limit,const UnicodeString & srcText,int32_t srcStart,int32_t srcLimit,uint32_t options) const
```

Возвращает результат doCaseCompare с аргументами start, limit - start, srcText, srcStart, srcLimit - srcStart, options. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4148–4155

```
4154 Возвращает doCaseCompare(start, limit - start, srcText, srcStart, srcLimit - srcStart, options)
```

<a id="sym-1828462"></a>

## UnicodeString::indexOf

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4158 · function

```
int32_t UnicodeString::indexOf(const UnicodeString & srcText,int32_t srcStart,int32_t srcLength,int32_t start,int32_t _length) const
```

AST · строки 4158–4171

```
4164 Если (!srcText.isBogus())
4165   Вызывает srcText.pinIndices(srcStart, srcLength)
4166   Если (srcLength > 0)
4167     Возвращает indexOf(srcText.getArrayStart(), srcStart, srcLength, start, _length)
4170 Возвращает -1
```

<a id="sym-1828463"></a>

## UnicodeString::indexOf

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4174 · function

```
int32_t UnicodeString::indexOf(const UnicodeString & text) const
```

AST · строки 4174–4175

```
4175 Возвращает indexOf(text, 0, text.length(), 0, length())
```

<a id="sym-1828464"></a>

## UnicodeString::indexOf

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4178 · function

```
int32_t UnicodeString::indexOf(const UnicodeString & text,int32_t start) const
```

AST · строки 4178–4182

```
4180 Вызывает pinIndex(start)
4181 Возвращает indexOf(text, 0, text.length(), start, length() - start)
```

<a id="sym-1828465"></a>

## UnicodeString::indexOf

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4185 · function

```
int32_t UnicodeString::indexOf(const UnicodeString & text,int32_t start,int32_t _length) const
```

AST · строки 4185–4188

```
4188 Возвращает indexOf(text, 0, text.length(), start, _length)
```

<a id="sym-1828466"></a>

## UnicodeString::indexOf

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4191 · function

```
int32_t UnicodeString::indexOf(const char16_t * srcChars,int32_t srcLength,int32_t start) const
```

AST · строки 4191–4196

```
4194 Вызывает pinIndex(start)
4195 Возвращает indexOf(srcChars, 0, srcLength, start, length() - start)
```

<a id="sym-1828467"></a>

## UnicodeString::indexOf

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4199 · function

```
int32_t UnicodeString::indexOf(ConstChar16Ptr srcChars,int32_t srcLength,int32_t start,int32_t _length) const
```

Возвращает результат indexOf с аргументами srcChars, 0, srcLength, start, _length. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4199–4203

```
4203 Возвращает indexOf(srcChars, 0, srcLength, start, _length)
```

<a id="sym-1828468"></a>

## UnicodeString::indexOf

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4206 · function

```
int32_t UnicodeString::indexOf(char16_t c,int32_t start,int32_t _length) const
```

Возвращает результат doIndexOf с аргументами c, start, _length. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4206–4209

```
4209 Возвращает doIndexOf(c, start, _length)
```

<a id="sym-1828469"></a>

## UnicodeString::indexOf

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4212 · function

```
int32_t UnicodeString::indexOf(UChar32 c,int32_t start,int32_t _length) const
```

Возвращает результат doIndexOf с аргументами c, start, _length. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4212–4215

```
4215 Возвращает doIndexOf(c, start, _length)
```

<a id="sym-1828470"></a>

## UnicodeString::indexOf

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4218 · function

```
int32_t UnicodeString::indexOf(char16_t c) const
```

AST · строки 4218–4219

```
4219 Возвращает doIndexOf(c, 0, length())
```

<a id="sym-1828471"></a>

## UnicodeString::indexOf

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4222 · function

```
int32_t UnicodeString::indexOf(UChar32 c) const
```

AST · строки 4222–4223

```
4223 Возвращает indexOf(c, 0, length())
```

<a id="sym-1828472"></a>

## UnicodeString::indexOf

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4226 · function

```
int32_t UnicodeString::indexOf(char16_t c,int32_t start) const
```

AST · строки 4226–4230

```
4228 Вызывает pinIndex(start)
4229 Возвращает doIndexOf(c, start, length() - start)
```

<a id="sym-1828473"></a>

## UnicodeString::indexOf

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4233 · function

```
int32_t UnicodeString::indexOf(UChar32 c,int32_t start) const
```

AST · строки 4233–4237

```
4235 Вызывает pinIndex(start)
4236 Возвращает indexOf(c, start, length() - start)
```

<a id="sym-1828474"></a>

## UnicodeString::lastIndexOf

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4240 · function

```
int32_t UnicodeString::lastIndexOf(ConstChar16Ptr srcChars,int32_t srcLength,int32_t start,int32_t _length) const
```

Возвращает результат lastIndexOf с аргументами srcChars, 0, srcLength, start, _length. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4240–4244

```
4244 Возвращает lastIndexOf(srcChars, 0, srcLength, start, _length)
```

<a id="sym-1828475"></a>

## UnicodeString::lastIndexOf

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4247 · function

```
int32_t UnicodeString::lastIndexOf(const char16_t * srcChars,int32_t srcLength,int32_t start) const
```

AST · строки 4247–4252

```
4250 Вызывает pinIndex(start)
4251 Возвращает lastIndexOf(srcChars, 0, srcLength, start, length() - start)
```

<a id="sym-1828476"></a>

## UnicodeString::lastIndexOf

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4255 · function

```
int32_t UnicodeString::lastIndexOf(const UnicodeString & srcText,int32_t srcStart,int32_t srcLength,int32_t start,int32_t _length) const
```

AST · строки 4255–4268

```
4261 Если (!srcText.isBogus())
4262   Вызывает srcText.pinIndices(srcStart, srcLength)
4263   Если (srcLength > 0)
4264     Возвращает lastIndexOf(srcText.getArrayStart(), srcStart, srcLength, start, _length)
4267 Возвращает -1
```

<a id="sym-1828477"></a>

## UnicodeString::lastIndexOf

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4271 · function

```
int32_t UnicodeString::lastIndexOf(const UnicodeString & text,int32_t start,int32_t _length) const
```

AST · строки 4271–4274

```
4274 Возвращает lastIndexOf(text, 0, text.length(), start, _length)
```

<a id="sym-1828478"></a>

## UnicodeString::lastIndexOf

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4277 · function

```
int32_t UnicodeString::lastIndexOf(const UnicodeString & text,int32_t start) const
```

AST · строки 4277–4281

```
4279 Вызывает pinIndex(start)
4280 Возвращает lastIndexOf(text, 0, text.length(), start, length() - start)
```

<a id="sym-1828479"></a>

## UnicodeString::lastIndexOf

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4284 · function

```
int32_t UnicodeString::lastIndexOf(const UnicodeString & text) const
```

AST · строки 4284–4285

```
4285 Возвращает lastIndexOf(text, 0, text.length(), 0, length())
```

<a id="sym-1828480"></a>

## UnicodeString::lastIndexOf

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4288 · function

```
int32_t UnicodeString::lastIndexOf(char16_t c,int32_t start,int32_t _length) const
```

Возвращает результат doLastIndexOf с аргументами c, start, _length. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4288–4291

```
4291 Возвращает doLastIndexOf(c, start, _length)
```

<a id="sym-1828481"></a>

## UnicodeString::lastIndexOf

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4294 · function

```
int32_t UnicodeString::lastIndexOf(UChar32 c,int32_t start,int32_t _length) const
```

Возвращает результат doLastIndexOf с аргументами c, start, _length. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4294–4298

```
4297 Возвращает doLastIndexOf(c, start, _length)
```

<a id="sym-1828482"></a>

## UnicodeString::lastIndexOf

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4301 · function

```
int32_t UnicodeString::lastIndexOf(char16_t c) const
```

AST · строки 4301–4302

```
4302 Возвращает doLastIndexOf(c, 0, length())
```

<a id="sym-1828483"></a>

## UnicodeString::lastIndexOf

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4305 · function

```
int32_t UnicodeString::lastIndexOf(UChar32 c) const
```

AST · строки 4305–4307

```
4306 Возвращает lastIndexOf(c, 0, length())
```

<a id="sym-1828484"></a>

## UnicodeString::lastIndexOf

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4310 · function

```
int32_t UnicodeString::lastIndexOf(char16_t c,int32_t start) const
```

AST · строки 4310–4314

```
4312 Вызывает pinIndex(start)
4313 Возвращает doLastIndexOf(c, start, length() - start)
```

<a id="sym-1828485"></a>

## UnicodeString::lastIndexOf

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4317 · function

```
int32_t UnicodeString::lastIndexOf(UChar32 c,int32_t start) const
```

AST · строки 4317–4321

```
4319 Вызывает pinIndex(start)
4320 Возвращает lastIndexOf(c, start, length() - start)
```

<a id="sym-1828486"></a>

## UnicodeString::startsWith

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4324 · function

```
UBool UnicodeString::startsWith(const UnicodeString & text) const
```

AST · строки 4324–4325

```
4325 Возвращает compare(0, text.length(), text, 0, text.length()) == 0
```

<a id="sym-1828487"></a>

## UnicodeString::startsWith

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4328 · function

```
UBool UnicodeString::startsWith(const UnicodeString & srcText,int32_t srcStart,int32_t srcLength) const
```

AST · строки 4328–4331

```
4331 Возвращает doCompare(0, srcLength, srcText, srcStart, srcLength) == 0
```

<a id="sym-1828488"></a>

## UnicodeString::startsWith

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4334 · function

```
UBool UnicodeString::startsWith(ConstChar16Ptr srcChars,int32_t srcLength) const
```

AST · строки 4334–4339

```
4335 Если (srcLength < 0)
4336   Записывает в srcLength значение u_strlen(toUCharPtr(srcChars))
4338 Возвращает doCompare(0, srcLength, srcChars, 0, srcLength) == 0
```

<a id="sym-1828489"></a>

## UnicodeString::startsWith

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4342 · function

```
UBool UnicodeString::startsWith(const char16_t * srcChars,int32_t srcStart,int32_t srcLength) const
```

AST · строки 4342–4347

```
4343 Если (srcLength < 0)
4344   Записывает в srcLength значение u_strlen(toUCharPtr(srcChars))
4346 Возвращает doCompare(0, srcLength, srcChars, srcStart, srcLength) == 0
```

<a id="sym-1828490"></a>

## UnicodeString::endsWith

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4350 · function

```
UBool UnicodeString::endsWith(const UnicodeString & text) const
```

AST · строки 4350–4352

```
4351 Возвращает doCompare(length() - text.length(), text.length(), text, 0, text.length()) == 0
```

<a id="sym-1828491"></a>

## UnicodeString::endsWith

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4355 · function

```
UBool UnicodeString::endsWith(const UnicodeString & srcText,int32_t srcStart,int32_t srcLength) const
```

AST · строки 4355–4361

```
4358 Вызывает srcText.pinIndices(srcStart, srcLength)
4359 Возвращает doCompare(length() - srcLength, srcLength, srcText, srcStart, srcLength) == 0
```

<a id="sym-1828492"></a>

## UnicodeString::endsWith

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4364 · function

```
UBool UnicodeString::endsWith(ConstChar16Ptr srcChars,int32_t srcLength) const
```

AST · строки 4364–4371

```
4366 Если (srcLength < 0)
4367   Записывает в srcLength значение u_strlen(toUCharPtr(srcChars))
4369 Возвращает doCompare(length() - srcLength, srcLength, srcChars, 0, srcLength) == 0
```

<a id="sym-1828493"></a>

## UnicodeString::endsWith

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4374 · function

```
UBool UnicodeString::endsWith(const char16_t * srcChars,int32_t srcStart,int32_t srcLength) const
```

AST · строки 4374–4382

```
4377 Если (srcLength < 0)
4378   Записывает в srcLength значение u_strlen(toUCharPtr(srcChars + srcStart))
4380 Возвращает doCompare(length() - srcLength, srcLength, srcChars, srcStart, srcLength) == 0
```

<a id="sym-1828494"></a>

## UnicodeString::replace

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4388 · function

```
UnicodeString & UnicodeString::replace(int32_t start,int32_t _length,const UnicodeString & srcText)
```

AST · строки 4388–4391

```
4391 Возвращает doReplace(start, _length, srcText, 0, srcText.length())
```

<a id="sym-1828495"></a>

## UnicodeString::replace

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4394 · function

```
UnicodeString & UnicodeString::replace(int32_t start,int32_t _length,const UnicodeString & srcText,int32_t srcStart,int32_t srcLength)
```

Возвращает результат doReplace с аргументами start, _length, srcText, srcStart, srcLength. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4394–4399

```
4399 Возвращает doReplace(start, _length, srcText, srcStart, srcLength)
```

<a id="sym-1828496"></a>

## UnicodeString::replace

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4402 · function

```
UnicodeString & UnicodeString::replace(int32_t start,int32_t _length,ConstChar16Ptr srcChars,int32_t srcLength)
```

Возвращает результат doReplace с аргументами start, _length, srcChars, 0, srcLength. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4402–4406

```
4406 Возвращает doReplace(start, _length, srcChars, 0, srcLength)
```

<a id="sym-1828497"></a>

## UnicodeString::replace

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4409 · function

```
UnicodeString & UnicodeString::replace(int32_t start,int32_t _length,const char16_t * srcChars,int32_t srcStart,int32_t srcLength)
```

Возвращает результат doReplace с аргументами start, _length, srcChars, srcStart, srcLength. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4409–4414

```
4414 Возвращает doReplace(start, _length, srcChars, srcStart, srcLength)
```

<a id="sym-1828498"></a>

## UnicodeString::replace

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4417 · function

```
UnicodeString & UnicodeString::replace(int32_t start,int32_t _length,char16_t srcChar)
```

Возвращает результат doReplace с аргументами start, _length, &srcChar, 0, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4417–4420

```
4420 Возвращает doReplace(start, _length, &srcChar, 0, 1)
```

<a id="sym-1828499"></a>

## UnicodeString::replaceBetween

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4423 · function

```
UnicodeString & UnicodeString::replaceBetween(int32_t start,int32_t limit,const UnicodeString & srcText)
```

AST · строки 4423–4426

```
4426 Возвращает doReplace(start, limit - start, srcText, 0, srcText.length())
```

<a id="sym-1828500"></a>

## UnicodeString::replaceBetween

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4429 · function

```
UnicodeString & UnicodeString::replaceBetween(int32_t start,int32_t limit,const UnicodeString & srcText,int32_t srcStart,int32_t srcLimit)
```

Возвращает результат doReplace с аргументами start, limit - start, srcText, srcStart, srcLimit - srcStart. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4429–4434

```
4434 Возвращает doReplace(start, limit - start, srcText, srcStart, srcLimit - srcStart)
```

<a id="sym-1828501"></a>

## UnicodeString::findAndReplace

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4437 · function

```
UnicodeString & UnicodeString::findAndReplace(const UnicodeString & oldText,const UnicodeString & newText)
```

AST · строки 4437–4440

```
4439 Возвращает findAndReplace(0, length(), oldText, 0, oldText.length(), newText, 0, newText.length())
```

<a id="sym-1828502"></a>

## UnicodeString::findAndReplace

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4443 · function

```
UnicodeString & UnicodeString::findAndReplace(int32_t start,int32_t _length,const UnicodeString & oldText,const UnicodeString & newText)
```

AST · строки 4443–4448

```
4447 Возвращает findAndReplace(start, _length, oldText, 0, oldText.length(), newText, 0, newText.length())
```

<a id="sym-1828503"></a>

## UnicodeString::doExtract

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4454 · function

```
void UnicodeString::doExtract(int32_t start,int32_t _length,UnicodeString & target) const
```

AST · строки 4454–4457

```
4457 Вызывает target.replace(0, target.length(), *this, start, _length)
```

<a id="sym-1828504"></a>

## UnicodeString::extract

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4460 · function

```
void UnicodeString::extract(int32_t start,int32_t _length,Char16Ptr target,int32_t targetStart) const
```

Передаёт управление doExtract с аргументами start, _length, target, targetStart. Сам вызов записан как отдельная инструкция.

AST · строки 4460–4464

```
4464 Вызывает doExtract(start, _length, target, targetStart)
```

<a id="sym-1828505"></a>

## UnicodeString::extract

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4467 · function

```
void UnicodeString::extract(int32_t start,int32_t _length,UnicodeString & target) const
```

Передаёт управление doExtract с аргументами start, _length, target. Сам вызов записан как отдельная инструкция.

AST · строки 4467–4470

```
4470 Вызывает doExtract(start, _length, target)
```

<a id="sym-1828506"></a>

## UnicodeString::extract

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4475 · function

```
int32_t UnicodeString::extract(int32_t start,int32_t _length,char * dst,const char * codepage) const
```

Возвращает результат extract с аргументами start, _length, dst, dst!=0 ? 0xffffffff : 0, codepage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4475–4483

```
4482 Возвращает extract(start, _length, dst, dst!=0 ? 0xffffffff : 0, codepage)
```

<a id="sym-1828507"></a>

## UnicodeString::extractBetween

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4488 · function

```
void UnicodeString::extractBetween(int32_t start,int32_t limit,char16_t * dst,int32_t dstStart) const
```

AST · строки 4488–4495

```
4492 Вызывает pinIndex(start)
4493 Вызывает pinIndex(limit)
4494 Вызывает doExtract(start, limit - start, dst, dstStart)
```

<a id="sym-1828508"></a>

## UnicodeString::tempSubStringBetween

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4498 · function

```
UnicodeString UnicodeString::tempSubStringBetween(int32_t start,int32_t limit) const
```

Возвращает результат tempSubString с аргументами start, limit - start. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4498–4500

```
4499 Возвращает tempSubString(start, limit - start)
```

<a id="sym-1828509"></a>

## UnicodeString::doCharAt

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4503 · function

```
char16_t UnicodeString::doCharAt(int32_t offset) const
```

AST · строки 4503–4510

```
4505 Если ((uint32_t)offset < (uint32_t)length())
4506   Возвращает getArrayStart()[offset]
4507 Иначе
4508   Возвращает kInvalidUChar
```

<a id="sym-1828510"></a>

## UnicodeString::charAt

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4513 · function

```
char16_t UnicodeString::charAt(int32_t offset) const
```

Возвращает результат doCharAt с аргументами offset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4513–4514

```
4514 Возвращает doCharAt(offset)
```

<a id="sym-1828511"></a>

## UnicodeString::operator [] 

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4517 · function

```
char16_t UnicodeString::operator [] (int32_t offset) const
```

Возвращает результат doCharAt с аргументами offset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4517–4518

```
4518 Возвращает doCharAt(offset)
```

<a id="sym-1828512"></a>

## UnicodeString::isEmpty

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4521 · function

```
UBool UnicodeString::isEmpty() const
```

AST · строки 4521–4524

```
4523 Возвращает (fUnion.fFields.fLengthAndFlags>>kLengthShift) == 0
```

<a id="sym-1828513"></a>

## UnicodeString::setZeroLength

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4530 · function

```
void UnicodeString::setZeroLength()
```

AST · строки 4530–4532

```
4531 Обновляет fUnion.fFields.fLengthAndFlags операцией &= с kAllStorageFlags
```

<a id="sym-1828514"></a>

## UnicodeString::setShortLength

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4535 · function

```
void UnicodeString::setShortLength(int32_t len)
```

AST · строки 4535–4539

```
4537 Записывает в fUnion.fFields.fLengthAndFlags значение (int16_t)((fUnion.fFields.fLengthAndFlags & kAllStorageFlags) | (len << kLengthShift))
```

<a id="sym-1828515"></a>

## UnicodeString::setLength

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4542 · function

```
void UnicodeString::setLength(int32_t len)
```

AST · строки 4542–4549

```
4543 Если (len <= kMaxShortLength)
4544   Вызывает setShortLength(len)
4545 Иначе
4546   Обновляет fUnion.fFields.fLengthAndFlags операцией |= с kLengthIsLarge
4547   Записывает в fUnion.fFields.fLength значение len
```

<a id="sym-1828516"></a>

## UnicodeString::setToEmpty

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4552 · function

```
void UnicodeString::setToEmpty()
```

Выполняет присваивание fUnion.fFields.fLengthAndFlags из kShortString. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4552–4554

```
4553 Записывает в fUnion.fFields.fLengthAndFlags значение kShortString
```

<a id="sym-1828517"></a>

## UnicodeString::setArray

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4557 · function

```
void UnicodeString::setArray(char16_t * array,int32_t len,int32_t capacity)
```

AST · строки 4557–4561

```
4558 Вызывает setLength(len)
4559 Записывает в fUnion.fFields.fArray значение array
4560 Записывает в fUnion.fFields.fCapacity значение capacity
```

<a id="sym-1828518"></a>

## UnicodeString::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4564 · function

```
UnicodeString & UnicodeString::operator =(char16_t ch)
```

AST · строки 4564–4565

```
4565 Возвращает doReplace(0, length(), &ch, 0, 1)
```

<a id="sym-1828519"></a>

## UnicodeString::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4568 · function

```
UnicodeString & UnicodeString::operator =(UChar32 ch)
```

AST · строки 4568–4569

```
4569 Возвращает replace(0, length(), ch)
```

<a id="sym-1828520"></a>

## UnicodeString::setTo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4572 · function

```
UnicodeString & UnicodeString::setTo(const UnicodeString & srcText,int32_t srcStart,int32_t srcLength)
```

AST · строки 4572–4578

```
4576 Вызывает unBogus()
4577 Возвращает doReplace(0, length(), srcText, srcStart, srcLength)
```

<a id="sym-1828521"></a>

## UnicodeString::setTo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4581 · function

```
UnicodeString & UnicodeString::setTo(const UnicodeString & srcText,int32_t srcStart)
```

AST · строки 4581–4587

```
4584 Вызывает unBogus()
4585 Вызывает srcText.pinIndex(srcStart)
4586 Возвращает doReplace(0, length(), srcText, srcStart, srcText.length() - srcStart)
```

<a id="sym-1828522"></a>

## UnicodeString::setTo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4590 · function

```
UnicodeString & UnicodeString::setTo(const UnicodeString & srcText)
```

Возвращает результат copyFrom с аргументами srcText. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4590–4593

```
4592 Возвращает copyFrom(srcText)
```

<a id="sym-1828523"></a>

## UnicodeString::setTo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4596 · function

```
UnicodeString & UnicodeString::setTo(const char16_t * srcChars,int32_t srcLength)
```

AST · строки 4596–4601

```
4599 Вызывает unBogus()
4600 Возвращает doReplace(0, length(), srcChars, 0, srcLength)
```

<a id="sym-1828524"></a>

## UnicodeString::setTo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4604 · function

```
UnicodeString & UnicodeString::setTo(char16_t srcChar)
```

AST · строки 4604–4608

```
4606 Вызывает unBogus()
4607 Возвращает doReplace(0, length(), &srcChar, 0, 1)
```

<a id="sym-1828525"></a>

## UnicodeString::setTo

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4611 · function

```
UnicodeString & UnicodeString::setTo(UChar32 srcChar)
```

AST · строки 4611–4615

```
4613 Вызывает unBogus()
4614 Возвращает replace(0, length(), srcChar)
```

<a id="sym-1828526"></a>

## UnicodeString::append

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4618 · function

```
UnicodeString & UnicodeString::append(const UnicodeString & srcText,int32_t srcStart,int32_t srcLength)
```

Возвращает результат doAppend с аргументами srcText, srcStart, srcLength. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4618–4621

```
4621 Возвращает doAppend(srcText, srcStart, srcLength)
```

<a id="sym-1828527"></a>

## UnicodeString::append

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4624 · function

```
UnicodeString & UnicodeString::append(const UnicodeString & srcText)
```

AST · строки 4624–4625

```
4625 Возвращает doAppend(srcText, 0, srcText.length())
```

<a id="sym-1828528"></a>

## UnicodeString::append

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4628 · function

```
UnicodeString & UnicodeString::append(const char16_t * srcChars,int32_t srcStart,int32_t srcLength)
```

Возвращает результат doAppend с аргументами srcChars, srcStart, srcLength. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4628–4631

```
4631 Возвращает doAppend(srcChars, srcStart, srcLength)
```

<a id="sym-1828529"></a>

## UnicodeString::append

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4634 · function

```
UnicodeString & UnicodeString::append(ConstChar16Ptr srcChars,int32_t srcLength)
```

Возвращает результат doAppend с аргументами srcChars, 0, srcLength. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4634–4636

```
4636 Возвращает doAppend(srcChars, 0, srcLength)
```

<a id="sym-1828530"></a>

## UnicodeString::append

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4639 · function

```
UnicodeString & UnicodeString::append(char16_t srcChar)
```

Возвращает результат doAppend с аргументами &srcChar, 0, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4639–4640

```
4640 Возвращает doAppend(&srcChar, 0, 1)
```

<a id="sym-1828531"></a>

## UnicodeString::operator +=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4643 · function

```
UnicodeString & UnicodeString::operator +=(char16_t ch)
```

Возвращает результат doAppend с аргументами &ch, 0, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4643–4644

```
4644 Возвращает doAppend(&ch, 0, 1)
```

<a id="sym-1828532"></a>

## UnicodeString::operator +=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4647 · function

```
UnicodeString & UnicodeString::operator +=(UChar32 ch)
```

Возвращает результат append с аргументами ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4647–4649

```
4648 Возвращает append(ch)
```

<a id="sym-1828533"></a>

## UnicodeString::operator +=

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4652 · function

```
UnicodeString & UnicodeString::operator +=(const UnicodeString & srcText)
```

AST · строки 4652–4653

```
4653 Возвращает doAppend(srcText, 0, srcText.length())
```

<a id="sym-1828534"></a>

## UnicodeString::insert

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4656 · function

```
UnicodeString & UnicodeString::insert(int32_t start,const UnicodeString & srcText,int32_t srcStart,int32_t srcLength)
```

Возвращает результат doReplace с аргументами start, 0, srcText, srcStart, srcLength. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4656–4660

```
4660 Возвращает doReplace(start, 0, srcText, srcStart, srcLength)
```

<a id="sym-1828535"></a>

## UnicodeString::insert

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4663 · function

```
UnicodeString & UnicodeString::insert(int32_t start,const UnicodeString & srcText)
```

AST · строки 4663–4665

```
4665 Возвращает doReplace(start, 0, srcText, 0, srcText.length())
```

<a id="sym-1828536"></a>

## UnicodeString::insert

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4668 · function

```
UnicodeString & UnicodeString::insert(int32_t start,const char16_t * srcChars,int32_t srcStart,int32_t srcLength)
```

Возвращает результат doReplace с аргументами start, 0, srcChars, srcStart, srcLength. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4668–4672

```
4672 Возвращает doReplace(start, 0, srcChars, srcStart, srcLength)
```

<a id="sym-1828537"></a>

## UnicodeString::insert

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4675 · function

```
UnicodeString & UnicodeString::insert(int32_t start,ConstChar16Ptr srcChars,int32_t srcLength)
```

Возвращает результат doReplace с аргументами start, 0, srcChars, 0, srcLength. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4675–4678

```
4678 Возвращает doReplace(start, 0, srcChars, 0, srcLength)
```

<a id="sym-1828538"></a>

## UnicodeString::insert

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4681 · function

```
UnicodeString & UnicodeString::insert(int32_t start,char16_t srcChar)
```

Возвращает результат doReplace с аргументами start, 0, &srcChar, 0, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4681–4683

```
4683 Возвращает doReplace(start, 0, &srcChar, 0, 1)
```

<a id="sym-1828539"></a>

## UnicodeString::insert

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4686 · function

```
UnicodeString & UnicodeString::insert(int32_t start,UChar32 srcChar)
```

Возвращает результат replace с аргументами start, 0, srcChar. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4686–4688

```
4688 Возвращает replace(start, 0, srcChar)
```

<a id="sym-1828540"></a>

## UnicodeString::remove

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4692 · function

```
UnicodeString & UnicodeString::remove()
```

AST · строки 4692–4701

```
4695 Если (isBogus())
4696   Вызывает setToEmpty()
4697 Иначе
4698   Вызывает setZeroLength()
4700 Возвращает *this
```

<a id="sym-1828541"></a>

## UnicodeString::remove

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4704 · function

```
UnicodeString & UnicodeString::remove(int32_t start,int32_t _length)
```

AST · строки 4704–4712

```
4707 Если (start <= 0 && _length == INT32_MAX)
4709   Возвращает remove()
4711 Возвращает doReplace(start, _length, NULL, 0, 0)
```

<a id="sym-1828542"></a>

## UnicodeString::removeBetween

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4715 · function

```
UnicodeString & UnicodeString::removeBetween(int32_t start,int32_t limit)
```

Возвращает результат doReplace с аргументами start, limit - start, NULL, 0, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4715–4717

```
4717 Возвращает doReplace(start, limit - start, NULL, 0, 0)
```

<a id="sym-1828543"></a>

## UnicodeString::retainBetween

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4720 · function

```
UnicodeString & UnicodeString::retainBetween(int32_t start,int32_t limit)
```

AST · строки 4720–4723

```
4721 Вызывает truncate(limit)
4722 Возвращает doReplace(0, start, NULL, 0, 0)
```

<a id="sym-1828544"></a>

## UnicodeString::truncate

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4726 · function

```
UBool UnicodeString::truncate(int32_t targetLength)
```

AST · строки 4726–4738

```
4728 Если (isBogus() && targetLength == 0)
4730   Вызывает unBogus()
4731   Возвращает FALSE
4732 Иначе
4732   Если ((uint32_t)targetLength < (uint32_t)length())
4733     Вызывает setLength(targetLength)
4734     Возвращает TRUE
4735   Иначе
4736     Возвращает FALSE
```

<a id="sym-1828545"></a>

## UnicodeString::reverse

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4741 · function

```
UnicodeString & UnicodeString::reverse()
```

AST · строки 4741–4742

```
4742 Возвращает doReverse(0, length())
```

<a id="sym-1828546"></a>

## UnicodeString::reverse

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unistr.h, строка 4745 · function

```
UnicodeString & UnicodeString::reverse(int32_t start,int32_t _length)
```

Возвращает результат doReverse с аргументами start, _length. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4745–4747

```
4747 Возвращает doReverse(start, _length)
```

<a id="sym-1828547"></a>

## unorm_normalize

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unorm.h, строка 214 · prototype

```
U_DEPRECATED int32_t U_EXPORT2 unorm_normalize(const UChar * source,int32_t sourceLength,UNormalizationMode mode,int32_t options,UChar * result,int32_t resultLength,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828548"></a>

## unorm_quickCheck

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unorm.h, строка 240 · prototype

```
U_DEPRECATED UNormalizationCheckResult U_EXPORT2 unorm_quickCheck(const UChar * source,int32_t sourcelength,UNormalizationMode mode,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828549"></a>

## unorm_quickCheckWithOptions

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unorm.h, строка 261 · prototype

```
U_DEPRECATED UNormalizationCheckResult U_EXPORT2 unorm_quickCheckWithOptions(const UChar * src,int32_t srcLength,UNormalizationMode mode,int32_t options,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828550"></a>

## unorm_isNormalized

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unorm.h, строка 287 · prototype

```
U_DEPRECATED UBool U_EXPORT2 unorm_isNormalized(const UChar * src,int32_t srcLength,UNormalizationMode mode,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828551"></a>

## unorm_isNormalizedWithOptions

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unorm.h, строка 309 · prototype

```
U_DEPRECATED UBool U_EXPORT2 unorm_isNormalizedWithOptions(const UChar * src,int32_t srcLength,UNormalizationMode mode,int32_t options,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828552"></a>

## unorm_next

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unorm.h, строка 387 · prototype

```
U_DEPRECATED int32_t U_EXPORT2 unorm_next(UCharIterator * src,UChar * dest,int32_t destCapacity,UNormalizationMode mode,int32_t options,UBool doNormalize,UBool * pNeededToNormalize,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828553"></a>

## unorm_previous

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unorm.h, строка 420 · prototype

```
U_DEPRECATED int32_t U_EXPORT2 unorm_previous(UCharIterator * src,UChar * dest,int32_t destCapacity,UNormalizationMode mode,int32_t options,UBool doNormalize,UBool * pNeededToNormalize,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828554"></a>

## unorm_concatenate

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unorm.h, строка 464 · prototype

```
U_DEPRECATED int32_t U_EXPORT2 unorm_concatenate(const UChar * left,int32_t leftLength,const UChar * right,int32_t rightLength,UChar * dest,int32_t destCapacity,UNormalizationMode mode,int32_t options,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828555"></a>

## unorm2_getNFCInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unorm2.h, строка 136 · prototype

```
U_STABLE const UNormalizer2 * U_EXPORT2 unorm2_getNFCInstance(UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828556"></a>

## unorm2_getNFDInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unorm2.h, строка 150 · prototype

```
U_STABLE const UNormalizer2 * U_EXPORT2 unorm2_getNFDInstance(UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828557"></a>

## unorm2_getNFKCInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unorm2.h, строка 164 · prototype

```
U_STABLE const UNormalizer2 * U_EXPORT2 unorm2_getNFKCInstance(UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828558"></a>

## unorm2_getNFKDInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unorm2.h, строка 178 · prototype

```
U_STABLE const UNormalizer2 * U_EXPORT2 unorm2_getNFKDInstance(UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828559"></a>

## unorm2_getNFKCCasefoldInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unorm2.h, строка 192 · prototype

```
U_STABLE const UNormalizer2 * U_EXPORT2 unorm2_getNFKCCasefoldInstance(UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828560"></a>

## unorm2_getInstance

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unorm2.h, строка 216 · prototype

```
U_STABLE const UNormalizer2 * U_EXPORT2 unorm2_getInstance(const char * packageName,const char * name,UNormalization2Mode mode,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828561"></a>

## unorm2_openFiltered

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unorm2.h, строка 237 · prototype

```
U_STABLE UNormalizer2 * U_EXPORT2 unorm2_openFiltered(const UNormalizer2 * norm2,const USet * filterSet,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828562"></a>

## unorm2_close

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unorm2.h, строка 246 · prototype

```
U_STABLE void U_EXPORT2 unorm2_close(UNormalizer2 * norm2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828563"></a>

## U_DEFINE_LOCAL_OPEN_POINTER

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unorm2.h, строка 261 · prototype

```
U_NAMESPACE_BEGIN U_DEFINE_LOCAL_OPEN_POINTER(LocalUNormalizer2Pointer,UNormalizer2,unorm2_close)
```

[Одноимённые определения макроса](macros.md#macro-2015)

Комментарий исходника

```
\class LocalUNormalizer2Pointer
"Smart pointer" class, closes a UNormalizer2 via unorm2_close().
For most methods see the LocalPointerBase base class.

@see LocalPointerBase
@see LocalPointer
@stable ICU 4.4
```

<a id="sym-1828564"></a>

## unorm2_normalize

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unorm2.h, строка 284 · prototype

```
U_NAMESPACE_END U_STABLE int32_t U_EXPORT2 unorm2_normalize(const UNormalizer2 * norm2,const UChar * src,int32_t length,UChar * dest,int32_t capacity,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828565"></a>

## unorm2_normalizeSecondAndAppend

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unorm2.h, строка 307 · prototype

```
U_STABLE int32_t U_EXPORT2 unorm2_normalizeSecondAndAppend(const UNormalizer2 * norm2,UChar * first,int32_t firstLength,int32_t firstCapacity,const UChar * second,int32_t secondLength,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828566"></a>

## unorm2_append

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unorm2.h, строка 330 · prototype

```
U_STABLE int32_t U_EXPORT2 unorm2_append(const UNormalizer2 * norm2,UChar * first,int32_t firstLength,int32_t firstCapacity,const UChar * second,int32_t secondLength,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828567"></a>

## unorm2_getDecomposition

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unorm2.h, строка 355 · prototype

```
U_STABLE int32_t U_EXPORT2 unorm2_getDecomposition(const UNormalizer2 * norm2,UChar32 c,UChar * decomposition,int32_t capacity,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828568"></a>

## unorm2_getRawDecomposition

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unorm2.h, строка 389 · prototype

```
U_STABLE int32_t U_EXPORT2 unorm2_getRawDecomposition(const UNormalizer2 * norm2,UChar32 c,UChar * decomposition,int32_t capacity,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828569"></a>

## unorm2_composePair

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unorm2.h, строка 409 · prototype

```
U_STABLE UChar32 U_EXPORT2 unorm2_composePair(const UNormalizer2 * norm2,UChar32 a,UChar32 b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828570"></a>

## unorm2_getCombiningClass

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unorm2.h, строка 421 · prototype

```
U_STABLE uint8_t U_EXPORT2 unorm2_getCombiningClass(const UNormalizer2 * norm2,UChar32 c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828571"></a>

## unorm2_isNormalized

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unorm2.h, строка 440 · prototype

```
U_STABLE UBool U_EXPORT2 unorm2_isNormalized(const UNormalizer2 * norm2,const UChar * s,int32_t length,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828572"></a>

## unorm2_quickCheck

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unorm2.h, строка 462 · prototype

```
U_STABLE UNormalizationCheckResult U_EXPORT2 unorm2_quickCheck(const UNormalizer2 * norm2,const UChar * s,int32_t length,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828573"></a>

## unorm2_spanQuickCheckYes

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unorm2.h, строка 491 · prototype

```
U_STABLE int32_t U_EXPORT2 unorm2_spanQuickCheckYes(const UNormalizer2 * norm2,const UChar * s,int32_t length,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828574"></a>

## unorm2_hasBoundaryBefore

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unorm2.h, строка 505 · prototype

```
U_STABLE UBool U_EXPORT2 unorm2_hasBoundaryBefore(const UNormalizer2 * norm2,UChar32 c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828575"></a>

## unorm2_hasBoundaryAfter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unorm2.h, строка 517 · prototype

```
U_STABLE UBool U_EXPORT2 unorm2_hasBoundaryAfter(const UNormalizer2 * norm2,UChar32 c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828576"></a>

## unorm2_isInert

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unorm2.h, строка 528 · prototype

```
U_STABLE UBool U_EXPORT2 unorm2_isInert(const UNormalizer2 * norm2,UChar32 c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828577"></a>

## unorm_compare

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unorm2.h, строка 597 · prototype

```
U_STABLE int32_t U_EXPORT2 unorm_compare(const UChar * s1,int32_t length1,const UChar * s2,int32_t length2,uint32_t options,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828578"></a>

## unum_open

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unum.h, строка 433 · prototype

```
U_STABLE UNumberFormat * U_EXPORT2 unum_open(UNumberFormatStyle style,const UChar * pattern,int32_t patternLength,const char * locale,UParseError * parseErr,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828579"></a>

## unum_close

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unum.h, строка 448 · prototype

```
U_STABLE void U_EXPORT2 unum_close(UNumberFormat * fmt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828580"></a>

## U_DEFINE_LOCAL_OPEN_POINTER

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unum.h, строка 463 · prototype

```
U_NAMESPACE_BEGIN U_DEFINE_LOCAL_OPEN_POINTER(LocalUNumberFormatPointer,UNumberFormat,unum_close)
```

[Одноимённые определения макроса](macros.md#macro-2015)

Комментарий исходника

```
\class LocalUNumberFormatPointer
"Smart pointer" class, closes a UNumberFormat via unum_close().
For most methods see the LocalPointerBase base class.

@see LocalPointerBase
@see LocalPointer
@stable ICU 4.4
```

<a id="sym-1828581"></a>

## unum_clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unum.h, строка 478 · prototype

```
U_NAMESPACE_END U_STABLE UNumberFormat * U_EXPORT2 unum_clone(const UNumberFormat * fmt,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828582"></a>

## unum_format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unum.h, строка 506 · prototype

```
U_STABLE int32_t U_EXPORT2 unum_format(const UNumberFormat * fmt,int32_t number,UChar * result,int32_t resultLength,UFieldPosition * pos,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828583"></a>

## unum_formatInt64

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unum.h, строка 538 · prototype

```
U_STABLE int32_t U_EXPORT2 unum_formatInt64(const UNumberFormat * fmt,int64_t number,UChar * result,int32_t resultLength,UFieldPosition * pos,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828584"></a>

## unum_formatDouble

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unum.h, строка 570 · prototype

```
U_STABLE int32_t U_EXPORT2 unum_formatDouble(const UNumberFormat * fmt,double number,UChar * result,int32_t resultLength,UFieldPosition * pos,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828585"></a>

## unum_formatDoubleForFields

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unum.h, строка 620 · prototype

```
U_STABLE int32_t U_EXPORT2 unum_formatDoubleForFields(const UNumberFormat * format,double number,UChar * result,int32_t resultLength,UFieldPositionIterator * fpositer,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828586"></a>

## unum_formatDecimal

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unum.h, строка 657 · prototype

```
U_STABLE int32_t U_EXPORT2 unum_formatDecimal(const UNumberFormat * fmt,const char * number,int32_t length,UChar * result,int32_t resultLength,UFieldPosition * pos,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828587"></a>

## unum_formatDoubleCurrency

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unum.h, строка 690 · prototype

```
U_STABLE int32_t U_EXPORT2 unum_formatDoubleCurrency(const UNumberFormat * fmt,double number,UChar * currency,UChar * result,int32_t resultLength,UFieldPosition * pos,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828588"></a>

## unum_formatUFormattable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unum.h, строка 719 · prototype

```
U_STABLE int32_t U_EXPORT2 unum_formatUFormattable(const UNumberFormat * fmt,const UFormattable * number,UChar * result,int32_t resultLength,UFieldPosition * pos,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828589"></a>

## unum_parse

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unum.h, строка 746 · prototype

```
U_STABLE int32_t U_EXPORT2 unum_parse(const UNumberFormat * fmt,const UChar * text,int32_t textLength,int32_t * parsePos,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828590"></a>

## unum_parseInt64

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unum.h, строка 772 · prototype

```
U_STABLE int64_t U_EXPORT2 unum_parseInt64(const UNumberFormat * fmt,const UChar * text,int32_t textLength,int32_t * parsePos,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828591"></a>

## unum_parseDouble

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unum.h, строка 798 · prototype

```
U_STABLE double U_EXPORT2 unum_parseDouble(const UNumberFormat * fmt,const UChar * text,int32_t textLength,int32_t * parsePos,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828592"></a>

## unum_parseDecimal

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unum.h, строка 833 · prototype

```
U_STABLE int32_t U_EXPORT2 unum_parseDecimal(const UNumberFormat * fmt,const UChar * text,int32_t textLength,int32_t * parsePos,char * outBuf,int32_t outBufLength,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828593"></a>

## unum_parseDoubleCurrency

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unum.h, строка 861 · prototype

```
U_STABLE double U_EXPORT2 unum_parseDoubleCurrency(const UNumberFormat * fmt,const UChar * text,int32_t textLength,int32_t * parsePos,UChar * currency,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828594"></a>

## unum_parseToUFormattable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unum.h, строка 889 · prototype

```
U_STABLE UFormattable * U_EXPORT2 unum_parseToUFormattable(const UNumberFormat * fmt,UFormattable * result,const UChar * text,int32_t textLength,int32_t * parsePos,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828595"></a>

## unum_applyPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unum.h, строка 913 · prototype

```
U_STABLE void U_EXPORT2 unum_applyPattern(UNumberFormat * format,UBool localized,const UChar * pattern,int32_t patternLength,UParseError * parseError,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828596"></a>

## unum_getAvailable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unum.h, строка 932 · prototype

```
U_STABLE const char * U_EXPORT2 unum_getAvailable(int32_t localeIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828597"></a>

## unum_countAvailable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unum.h, строка 944 · prototype

```
U_STABLE int32_t U_EXPORT2 unum_countAvailable(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828598"></a>

## unum_getAttribute

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unum.h, строка 1131 · prototype

```
U_STABLE int32_t U_EXPORT2 unum_getAttribute(const UNumberFormat * fmt,UNumberFormatAttribute attr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828599"></a>

## unum_setAttribute

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unum.h, строка 1154 · prototype

```
U_STABLE void U_EXPORT2 unum_setAttribute(UNumberFormat * fmt,UNumberFormatAttribute attr,int32_t newValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828600"></a>

## unum_getDoubleAttribute

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unum.h, строка 1174 · prototype

```
U_STABLE double U_EXPORT2 unum_getDoubleAttribute(const UNumberFormat * fmt,UNumberFormatAttribute attr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828601"></a>

## unum_setDoubleAttribute

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unum.h, строка 1192 · prototype

```
U_STABLE void U_EXPORT2 unum_setDoubleAttribute(UNumberFormat * fmt,UNumberFormatAttribute attr,double newValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828602"></a>

## unum_getTextAttribute

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unum.h, строка 1249 · prototype

```
U_STABLE int32_t U_EXPORT2 unum_getTextAttribute(const UNumberFormat * fmt,UNumberFormatTextAttribute tag,UChar * result,int32_t resultLength,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828603"></a>

## unum_setTextAttribute

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unum.h, строка 1272 · prototype

```
U_STABLE void U_EXPORT2 unum_setTextAttribute(UNumberFormat * fmt,UNumberFormatTextAttribute tag,const UChar * newValue,int32_t newValueLength,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828604"></a>

## unum_toPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unum.h, строка 1295 · prototype

```
U_STABLE int32_t U_EXPORT2 unum_toPattern(const UNumberFormat * fmt,UBool isPatternLocalized,UChar * result,int32_t resultLength,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828605"></a>

## unum_getSymbol

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unum.h, строка 1414 · prototype

```
U_STABLE int32_t U_EXPORT2 unum_getSymbol(const UNumberFormat * fmt,UNumberFormatSymbol symbol,UChar * buffer,int32_t size,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828606"></a>

## unum_setSymbol

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unum.h, строка 1434 · prototype

```
U_STABLE void U_EXPORT2 unum_setSymbol(UNumberFormat * fmt,UNumberFormatSymbol symbol,const UChar * value,int32_t length,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828607"></a>

## unum_getLocaleByType

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unum.h, строка 1451 · prototype

```
U_STABLE const char * U_EXPORT2 unum_getLocaleByType(const UNumberFormat * fmt,ULocDataLocaleType type,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828608"></a>

## unum_setContext

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unum.h, строка 1464 · prototype

```
U_STABLE void U_EXPORT2 unum_setContext(UNumberFormat * fmt,UDisplayContext value,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828609"></a>

## unum_getContext

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unum.h, строка 1476 · prototype

```
U_STABLE UDisplayContext U_EXPORT2 unum_getContext(const UNumberFormat * fmt,UDisplayContextType type,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828610"></a>

## unumf_openForSkeletonAndLocale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unumberformatter.h, строка 447 · prototype

```
U_STABLE UNumberFormatter * U_EXPORT2 unumf_openForSkeletonAndLocale(const UChar * skeleton,int32_t skeletonLen,const char * locale,UErrorCode * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828611"></a>

## unumf_openForSkeletonAndLocaleWithError

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unumberformatter.h, строка 465 · prototype

```
U_DRAFT UNumberFormatter * U_EXPORT2 unumf_openForSkeletonAndLocaleWithError(const UChar * skeleton,int32_t skeletonLen,const char * locale,UParseError * perror,UErrorCode * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828612"></a>

## unumf_openResult

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unumberformatter.h, строка 479 · prototype

```
U_STABLE UFormattedNumber * U_EXPORT2 unumf_openResult(UErrorCode * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828613"></a>

## unumf_formatInt

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unumberformatter.h, строка 498 · prototype

```
U_STABLE void U_EXPORT2 unumf_formatInt(const UNumberFormatter * uformatter,int64_t value,UFormattedNumber * uresult,UErrorCode * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828614"></a>

## unumf_formatDouble

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unumberformatter.h, строка 518 · prototype

```
U_STABLE void U_EXPORT2 unumf_formatDouble(const UNumberFormatter * uformatter,double value,UFormattedNumber * uresult,UErrorCode * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828615"></a>

## unumf_formatDecimal

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unumberformatter.h, строка 542 · prototype

```
U_STABLE void U_EXPORT2 unumf_formatDecimal(const UNumberFormatter * uformatter,const char * value,int32_t valueLen,UFormattedNumber * uresult,UErrorCode * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828616"></a>

## unumf_resultAsValue

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unumberformatter.h, строка 561 · prototype

```
U_DRAFT const UFormattedValue * U_EXPORT2 unumf_resultAsValue(const UFormattedNumber * uresult,UErrorCode * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828617"></a>

## unumf_resultToString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unumberformatter.h, строка 585 · prototype

```
U_STABLE int32_t U_EXPORT2 unumf_resultToString(const UFormattedNumber * uresult,UChar * buffer,int32_t bufferCapacity,UErrorCode * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828618"></a>

## unumf_resultNextFieldPosition

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unumberformatter.h, строка 623 · prototype

```
U_STABLE UBool U_EXPORT2 unumf_resultNextFieldPosition(const UFormattedNumber * uresult,UFieldPosition * ufpos,UErrorCode * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828619"></a>

## unumf_resultGetAllFieldPositions

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unumberformatter.h, строка 648 · prototype

```
U_STABLE void U_EXPORT2 unumf_resultGetAllFieldPositions(const UFormattedNumber * uresult,UFieldPositionIterator * ufpositer,UErrorCode * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828620"></a>

## unumf_close

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unumberformatter.h, строка 659 · prototype

```
U_STABLE void U_EXPORT2 unumf_close(UNumberFormatter * uformatter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828621"></a>

## unumf_closeResult

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unumberformatter.h, строка 669 · prototype

```
U_STABLE void U_EXPORT2 unumf_closeResult(UFormattedNumber * uresult)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828622"></a>

## U_DEFINE_LOCAL_OPEN_POINTER

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unumberformatter.h, строка 690 · prototype

```
U_NAMESPACE_BEGIN U_DEFINE_LOCAL_OPEN_POINTER(LocalUNumberFormatterPointer,UNumberFormatter,unumf_close)
```

[Одноимённые определения макроса](macros.md#macro-2015)

Комментарий исходника

```
\class LocalUNumberFormatterPointer
"Smart pointer" class; closes a UNumberFormatter via unumf_close().
For most methods see the LocalPointerBase base class.

Usage:
<pre>
LocalUNumberFormatterPointer uformatter(unumf_openForSkeletonAndLocale(...));
// no need to explicitly call unumf_close()
</pre>

@see LocalPointerBase
@see LocalPointer
@stable ICU 62
```

<a id="sym-1828623"></a>

## U_DEFINE_LOCAL_OPEN_POINTER

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unumberformatter.h, строка 707 · prototype

```
U_DEFINE_LOCAL_OPEN_POINTER(LocalUFormattedNumberPointer,UFormattedNumber,unumf_closeResult)
```

[Одноимённые определения макроса](macros.md#macro-2015)

Комментарий исходника

```
\class LocalUFormattedNumberPointer
"Smart pointer" class; closes a UFormattedNumber via unumf_closeResult().
For most methods see the LocalPointerBase base class.

Usage:
<pre>
LocalUFormattedNumberPointer uformatter(unumf_openResult(...));
// no need to explicitly call unumf_closeResult()
</pre>

@see LocalPointerBase
@see LocalPointer
@stable ICU 62
```

<a id="sym-1828624"></a>

## unumsys_open

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unumsys.h, строка 58 · prototype

```
U_STABLE UNumberingSystem * U_EXPORT2 unumsys_open(const char * locale,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828625"></a>

## unumsys_openByName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unumsys.h, строка 79 · prototype

```
U_STABLE UNumberingSystem * U_EXPORT2 unumsys_openByName(const char * name,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828626"></a>

## unumsys_close

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unumsys.h, строка 87 · prototype

```
U_STABLE void U_EXPORT2 unumsys_close(UNumberingSystem * unumsys)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828627"></a>

## U_DEFINE_LOCAL_OPEN_POINTER

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unumsys.h, строка 100 · prototype

```
U_NAMESPACE_BEGIN U_DEFINE_LOCAL_OPEN_POINTER(LocalUNumberingSystemPointer,UNumberingSystem,unumsys_close)
```

[Одноимённые определения макроса](macros.md#macro-2015)

Комментарий исходника

```
\class LocalUNumberingSystemPointer
"Smart pointer" class, closes a UNumberingSystem via unumsys_close().
For most methods see the LocalPointerBase base class.
@see LocalPointerBase
@see LocalPointer
@stable ICU 52
```

<a id="sym-1828628"></a>

## unumsys_openAvailableNames

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unumsys.h, строка 115 · prototype

```
U_NAMESPACE_END U_STABLE UEnumeration * U_EXPORT2 unumsys_openAvailableNames(UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828629"></a>

## unumsys_getName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unumsys.h, строка 127 · prototype

```
U_STABLE const char * U_EXPORT2 unumsys_getName(const UNumberingSystem * unumsys)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828630"></a>

## unumsys_isAlgorithmic

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unumsys.h, строка 138 · prototype

```
U_STABLE UBool U_EXPORT2 unumsys_isAlgorithmic(const UNumberingSystem * unumsys)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828631"></a>

## unumsys_getRadix

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unumsys.h, строка 149 · prototype

```
U_STABLE int32_t U_EXPORT2 unumsys_getRadix(const UNumberingSystem * unumsys)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828632"></a>

## unumsys_getDescription

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/unumsys.h, строка 168 · prototype

```
U_STABLE int32_t U_EXPORT2 unumsys_getDescription(const UNumberingSystem * unumsys,UChar * result,int32_t resultLength,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828633"></a>

## UMemory::NewArray

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uobject.h, строка 117 · prototype

```
void * UMemory::NewArray(int size,int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828634"></a>

## UMemory::GrowArray

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uobject.h, строка 118 · prototype

```
void * UMemory::GrowArray(void * array,int newSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828635"></a>

## UMemory::FreeArray

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uobject.h, строка 119 · prototype

```
void UMemory::FreeArray(void * array)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828636"></a>

## UMemory::operator new

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uobject.h, строка 131 · prototype

```
void * U_EXPORT2 UMemory::operator new(size_t size)
```

Комментарий исходника

```
Override for ICU4C C++ memory management.
simple, non-class types are allocated using the macros in common/cmemory.h
(uprv_malloc(), uprv_free(), uprv_realloc());
they or something else could be used here to implement C++ new/delete
for ICU4C C++ classes
@stable ICU 2.4
```

<a id="sym-1828637"></a>

## UMemory::operator new[]

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uobject.h, строка 138 · prototype

```
void * U_EXPORT2 UMemory::operator new[](size_t size)
```

Комментарий исходника

```
Override for ICU4C C++ memory management.
See new().
@stable ICU 2.4
```

<a id="sym-1828638"></a>

## UMemory::operator delete

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uobject.h, строка 148 · prototype

```
void U_EXPORT2 UMemory::operator delete(void * p)
```

Комментарий исходника

```
Override for ICU4C C++ memory management.
simple, non-class types are allocated using the macros in common/cmemory.h
(uprv_malloc(), uprv_free(), uprv_realloc());
they or something else could be used here to implement C++ new/delete
for ICU4C C++ classes
@stable ICU 2.4
```

<a id="sym-1828639"></a>

## UMemory::operator delete[]

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uobject.h, строка 155 · prototype

```
void U_EXPORT2 UMemory::operator delete[](void * p)
```

Комментарий исходника

```
Override for ICU4C C++ memory management.
See delete().
@stable ICU 2.4
```

<a id="sym-1828640"></a>

## UMemory::operator new

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uobject.h, строка 163 · function

```
void * U_EXPORT2 UMemory::operator new(size_t,void * ptr)
```

Границы Ctags · строки 163–163

```
163 Возвращает ptr
```

<a id="sym-1828641"></a>

## UMemory::operator delete

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uobject.h, строка 170 · function

```
void U_EXPORT2 UMemory::operator delete(void *,void *)
```

Границы Ctags · строки 170–170

```
170 Пустое тело функции.
```

<a id="sym-1828642"></a>

## UMemory::operator new

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uobject.h, строка 180 · prototype

```
void * U_EXPORT2 UMemory::operator new(size_t size,const char * file,int line)
```

Комментарий исходника

```
This method overrides the MFC debug version of the operator new

@param size   The requested memory size
@param file   The file where the allocation was requested
@param line   The line where the allocation was requested
```

<a id="sym-1828643"></a>

## UMemory::operator delete

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uobject.h, строка 188 · prototype

```
void U_EXPORT2 UMemory::operator delete(void * p,const char * file,int line)
```

Комментарий исходника

```
This method provides a matching delete for the MFC debug new

@param p      The pointer to the allocated memory
@param file   The file where the allocation was requested
@param line   The line where the allocation was requested
```

<a id="sym-1828644"></a>

## UObject::~UObject

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uobject.h, строка 230 · prototype

```
UObject::~UObject()
```

Комментарий исходника

```
Destructor.

@stable ICU 2.2
```

<a id="sym-1828645"></a>

## UObject::getDynamicClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uobject.h, строка 241 · prototype

```
UClassID UObject::getDynamicClassID() const
```

Комментарий исходника

```
ICU4C "poor man's RTTI", returns a UClassID for the actual ICU class.
The base class implementation returns a dummy value.

Use compiler RTTI rather than ICU's "poor man's RTTI".
Since ICU 4.6, new ICU C++ class hierarchies do not implement "poor man's RTTI".

@stable ICU 2.2
```

<a id="sym-1828646"></a>

## uplrules_open

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/upluralrules.h, строка 94 · prototype

```
U_CAPI UPluralRules * U_EXPORT2 uplrules_open(const char * locale,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828647"></a>

## uplrules_openForType

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/upluralrules.h, строка 106 · prototype

```
U_CAPI UPluralRules * U_EXPORT2 uplrules_openForType(const char * locale,UPluralType type,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828648"></a>

## uplrules_close

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/upluralrules.h, строка 114 · prototype

```
U_CAPI void U_EXPORT2 uplrules_close(UPluralRules * uplrules)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828649"></a>

## U_DEFINE_LOCAL_OPEN_POINTER

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/upluralrules.h, строка 130 · prototype

```
U_NAMESPACE_BEGIN U_DEFINE_LOCAL_OPEN_POINTER(LocalUPluralRulesPointer,UPluralRules,uplrules_close)
```

[Одноимённые определения макроса](macros.md#macro-2015)

Комментарий исходника

```
\class LocalUPluralRulesPointer
"Smart pointer" class, closes a UPluralRules via uplrules_close().
For most methods see the LocalPointerBase base class.

@see LocalPointerBase
@see LocalPointer
@stable ICU 4.8
```

<a id="sym-1828650"></a>

## uplrules_select

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/upluralrules.h, строка 150 · prototype

```
U_NAMESPACE_END U_CAPI int32_t U_EXPORT2 uplrules_select(const UPluralRules * uplrules,double number,UChar * keyword,int32_t capacity,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828651"></a>

## uplrules_selectFormatted

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/upluralrules.h, строка 174 · prototype

```
U_CAPI int32_t U_EXPORT2 uplrules_selectFormatted(const UPluralRules * uplrules,const struct UFormattedNumber * number,UChar * keyword,int32_t capacity,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828652"></a>

## uplrules_selectWithFormat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/upluralrules.h, строка 200 · prototype

```
U_INTERNAL int32_t U_EXPORT2 uplrules_selectWithFormat(const UPluralRules * uplrules,double number,const UNumberFormat * fmt,UChar * keyword,int32_t capacity,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828653"></a>

## uplrules_getKeywords

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/upluralrules.h, строка 219 · prototype

```
U_STABLE UEnumeration * U_EXPORT2 uplrules_getKeywords(const UPluralRules * uplrules,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828654"></a>

## uregex_open

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 135 · prototype

```
U_STABLE URegularExpression * U_EXPORT2 uregex_open(const UChar * pattern,int32_t patternLength,uint32_t flags,UParseError * pe,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828655"></a>

## uregex_openUText

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 165 · prototype

```
U_STABLE URegularExpression * U_EXPORT2 uregex_openUText(UText * pattern,uint32_t flags,UParseError * pe,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828656"></a>

## uregex_openC

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 195 · prototype

```
U_STABLE URegularExpression * U_EXPORT2 uregex_openC(const char * pattern,uint32_t flags,UParseError * pe,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828657"></a>

## uregex_close

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 211 · prototype

```
U_STABLE void U_EXPORT2 uregex_close(URegularExpression * regexp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828658"></a>

## U_DEFINE_LOCAL_OPEN_POINTER

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 226 · prototype

```
U_NAMESPACE_BEGIN U_DEFINE_LOCAL_OPEN_POINTER(LocalURegularExpressionPointer,URegularExpression,uregex_close)
```

[Одноимённые определения макроса](macros.md#macro-2015)

Комментарий исходника

```
\class LocalURegularExpressionPointer
"Smart pointer" class, closes a URegularExpression via uregex_close().
For most methods see the LocalPointerBase base class.

@see LocalPointerBase
@see LocalPointer
@stable ICU 4.4
```

<a id="sym-1828659"></a>

## uregex_clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 251 · prototype

```
U_NAMESPACE_END U_STABLE URegularExpression * U_EXPORT2 uregex_clone(const URegularExpression * regexp,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828660"></a>

## uregex_pattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 271 · prototype

```
U_STABLE const UChar * U_EXPORT2 uregex_pattern(const URegularExpression * regexp,int32_t * patLength,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828661"></a>

## uregex_patternUText

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 287 · prototype

```
U_STABLE UText * U_EXPORT2 uregex_patternUText(const URegularExpression * regexp,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828662"></a>

## uregex_flags

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 299 · prototype

```
U_STABLE int32_t U_EXPORT2 uregex_flags(const URegularExpression * regexp,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828663"></a>

## uregex_setText

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 324 · prototype

```
U_STABLE void U_EXPORT2 uregex_setText(URegularExpression * regexp,const UChar * text,int32_t textLength,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828664"></a>

## uregex_setUText

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 347 · prototype

```
U_STABLE void U_EXPORT2 uregex_setUText(URegularExpression * regexp,UText * text,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828665"></a>

## uregex_getText

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 372 · prototype

```
U_STABLE const UChar * U_EXPORT2 uregex_getText(URegularExpression * regexp,int32_t * textLength,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828666"></a>

## uregex_getUText

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 393 · prototype

```
U_STABLE UText * U_EXPORT2 uregex_getUText(URegularExpression * regexp,UText * dest,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828667"></a>

## uregex_refreshUText

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 423 · prototype

```
U_STABLE void U_EXPORT2 uregex_refreshUText(URegularExpression * regexp,UText * text,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828668"></a>

## uregex_matches

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 448 · prototype

```
U_STABLE UBool U_EXPORT2 uregex_matches(URegularExpression * regexp,int32_t startIndex,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828669"></a>

## uregex_matches64

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 474 · prototype

```
U_STABLE UBool U_EXPORT2 uregex_matches64(URegularExpression * regexp,int64_t startIndex,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828670"></a>

## uregex_lookingAt

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 502 · prototype

```
U_STABLE UBool U_EXPORT2 uregex_lookingAt(URegularExpression * regexp,int32_t startIndex,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828671"></a>

## uregex_lookingAt64

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 531 · prototype

```
U_STABLE UBool U_EXPORT2 uregex_lookingAt64(URegularExpression * regexp,int64_t startIndex,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828672"></a>

## uregex_find

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 555 · prototype

```
U_STABLE UBool U_EXPORT2 uregex_find(URegularExpression * regexp,int32_t startIndex,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828673"></a>

## uregex_find64

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 580 · prototype

```
U_STABLE UBool U_EXPORT2 uregex_find64(URegularExpression * regexp,int64_t startIndex,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828674"></a>

## uregex_findNext

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 598 · prototype

```
U_STABLE UBool U_EXPORT2 uregex_findNext(URegularExpression * regexp,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828675"></a>

## uregex_groupCount

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 609 · prototype

```
U_STABLE int32_t U_EXPORT2 uregex_groupCount(URegularExpression * regexp,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828676"></a>

## uregex_groupNumberFromName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 629 · prototype

```
U_STABLE int32_t U_EXPORT2 uregex_groupNumberFromName(URegularExpression * regexp,const UChar * groupName,int32_t nameLength,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828677"></a>

## uregex_groupNumberFromCName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 653 · prototype

```
U_STABLE int32_t U_EXPORT2 uregex_groupNumberFromCName(URegularExpression * regexp,const char * groupName,int32_t nameLength,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828678"></a>

## uregex_group

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 675 · prototype

```
U_STABLE int32_t U_EXPORT2 uregex_group(URegularExpression * regexp,int32_t groupNum,UChar * dest,int32_t destCapacity,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828679"></a>

## uregex_groupUText

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 704 · prototype

```
U_STABLE UText * U_EXPORT2 uregex_groupUText(URegularExpression * regexp,int32_t groupNum,UText * dest,int64_t * groupLength,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828680"></a>

## uregex_start

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 725 · prototype

```
U_STABLE int32_t U_EXPORT2 uregex_start(URegularExpression * regexp,int32_t groupNum,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828681"></a>

## uregex_start64

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 745 · prototype

```
U_STABLE int64_t U_EXPORT2 uregex_start64(URegularExpression * regexp,int32_t groupNum,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828682"></a>

## uregex_end

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 763 · prototype

```
U_STABLE int32_t U_EXPORT2 uregex_end(URegularExpression * regexp,int32_t groupNum,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828683"></a>

## uregex_end64

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 782 · prototype

```
U_STABLE int64_t U_EXPORT2 uregex_end64(URegularExpression * regexp,int32_t groupNum,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828684"></a>

## uregex_reset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 800 · prototype

```
U_STABLE void U_EXPORT2 uregex_reset(URegularExpression * regexp,int32_t index,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828685"></a>

## uregex_reset64

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 819 · prototype

```
U_STABLE void U_EXPORT2 uregex_reset64(URegularExpression * regexp,int64_t index,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828686"></a>

## uregex_setRegion

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 844 · prototype

```
U_STABLE void U_EXPORT2 uregex_setRegion(URegularExpression * regexp,int32_t regionStart,int32_t regionLimit,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828687"></a>

## uregex_setRegion64

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 871 · prototype

```
U_STABLE void U_EXPORT2 uregex_setRegion64(URegularExpression * regexp,int64_t regionStart,int64_t regionLimit,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828688"></a>

## uregex_setRegionAndStart

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 891 · prototype

```
U_STABLE void U_EXPORT2 uregex_setRegionAndStart(URegularExpression * regexp,int64_t regionStart,int64_t regionLimit,int64_t startIndex,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828689"></a>

## uregex_regionStart

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 907 · prototype

```
U_STABLE int32_t U_EXPORT2 uregex_regionStart(const URegularExpression * regexp,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828690"></a>

## uregex_regionStart64

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 921 · prototype

```
U_STABLE int64_t U_EXPORT2 uregex_regionStart64(const URegularExpression * regexp,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828691"></a>

## uregex_regionEnd

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 935 · prototype

```
U_STABLE int32_t U_EXPORT2 uregex_regionEnd(const URegularExpression * regexp,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828692"></a>

## uregex_regionEnd64

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 950 · prototype

```
U_STABLE int64_t U_EXPORT2 uregex_regionEnd64(const URegularExpression * regexp,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828693"></a>

## uregex_hasTransparentBounds

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 964 · prototype

```
U_STABLE UBool U_EXPORT2 uregex_hasTransparentBounds(const URegularExpression * regexp,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828694"></a>

## uregex_useTransparentBounds

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 988 · prototype

```
U_STABLE void U_EXPORT2 uregex_useTransparentBounds(URegularExpression * regexp,UBool b,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828695"></a>

## uregex_hasAnchoringBounds

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 1003 · prototype

```
U_STABLE UBool U_EXPORT2 uregex_hasAnchoringBounds(const URegularExpression * regexp,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828696"></a>

## uregex_useAnchoringBounds

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 1021 · prototype

```
U_STABLE void U_EXPORT2 uregex_useAnchoringBounds(URegularExpression * regexp,UBool b,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828697"></a>

## uregex_hitEnd

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 1036 · prototype

```
U_STABLE UBool U_EXPORT2 uregex_hitEnd(const URegularExpression * regexp,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828698"></a>

## uregex_requireEnd

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 1051 · prototype

```
U_STABLE UBool U_EXPORT2 uregex_requireEnd(const URegularExpression * regexp,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828699"></a>

## uregex_replaceAll

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 1083 · prototype

```
U_STABLE int32_t U_EXPORT2 uregex_replaceAll(URegularExpression * regexp,const UChar * replacementText,int32_t replacementLength,UChar * destBuf,int32_t destCapacity,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828700"></a>

## uregex_replaceAllUText

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 1112 · prototype

```
U_STABLE UText * U_EXPORT2 uregex_replaceAllUText(URegularExpression * regexp,UText * replacement,UText * dest,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828701"></a>

## uregex_replaceFirst

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 1142 · prototype

```
U_STABLE int32_t U_EXPORT2 uregex_replaceFirst(URegularExpression * regexp,const UChar * replacementText,int32_t replacementLength,UChar * destBuf,int32_t destCapacity,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828702"></a>

## uregex_replaceFirstUText

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 1171 · prototype

```
U_STABLE UText * U_EXPORT2 uregex_replaceFirstUText(URegularExpression * regexp,UText * replacement,UText * dest,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828703"></a>

## uregex_appendReplacement

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 1223 · prototype

```
U_STABLE int32_t U_EXPORT2 uregex_appendReplacement(URegularExpression * regexp,const UChar * replacementText,int32_t replacementLength,UChar ** destBuf,int32_t * destCapacity,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828704"></a>

## uregex_appendReplacementUText

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 1253 · prototype

```
U_STABLE void U_EXPORT2 uregex_appendReplacementUText(URegularExpression * regexp,UText * replacementText,UText * dest,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828705"></a>

## uregex_appendTail

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 1283 · prototype

```
U_STABLE int32_t U_EXPORT2 uregex_appendTail(URegularExpression * regexp,UChar ** destBuf,int32_t * destCapacity,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828706"></a>

## uregex_appendTailUText

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 1307 · prototype

```
U_STABLE UText * U_EXPORT2 uregex_appendTailUText(URegularExpression * regexp,UText * dest,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828707"></a>

## uregex_split

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 1363 · prototype

```
U_STABLE int32_t U_EXPORT2 uregex_split(URegularExpression * regexp,UChar * destBuf,int32_t destCapacity,int32_t * requiredCapacity,UChar * destFields[],int32_t destFieldsCapacity,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828708"></a>

## uregex_splitUText

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 1398 · prototype

```
U_STABLE int32_t U_EXPORT2 uregex_splitUText(URegularExpression * regexp,UText * destFields[],int32_t destFieldsCapacity,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828709"></a>

## uregex_setTimeLimit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 1426 · prototype

```
U_STABLE void U_EXPORT2 uregex_setTimeLimit(URegularExpression * regexp,int32_t limit,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828710"></a>

## uregex_getTimeLimit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 1440 · prototype

```
U_STABLE int32_t U_EXPORT2 uregex_getTimeLimit(const URegularExpression * regexp,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828711"></a>

## uregex_setStackLimit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 1464 · prototype

```
U_STABLE void U_EXPORT2 uregex_setStackLimit(URegularExpression * regexp,int32_t limit,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828712"></a>

## uregex_getStackLimit

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 1476 · prototype

```
U_STABLE int32_t U_EXPORT2 uregex_getStackLimit(const URegularExpression * regexp,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828713"></a>

## uregex_setMatchCallback

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 1519 · prototype

```
U_CDECL_END U_STABLE void U_EXPORT2 uregex_setMatchCallback(URegularExpression * regexp,URegexMatchCallback * callback,const void * context,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828714"></a>

## uregex_getMatchCallback

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 1537 · prototype

```
U_STABLE void U_EXPORT2 uregex_getMatchCallback(const URegularExpression * regexp,URegexMatchCallback ** callback,const void ** context,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828715"></a>

## uregex_setFindProgressCallback

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 1591 · prototype

```
U_CDECL_END U_STABLE void U_EXPORT2 uregex_setFindProgressCallback(URegularExpression * regexp,URegexFindProgressCallback * callback,const void * context,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828716"></a>

## uregex_getFindProgressCallback

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregex.h, строка 1608 · prototype

```
U_STABLE void U_EXPORT2 uregex_getFindProgressCallback(const URegularExpression * regexp,URegexFindProgressCallback ** callback,const void ** context,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828717"></a>

## uregion_getRegionFromCode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregion.h, строка 137 · prototype

```
U_STABLE const URegion * U_EXPORT2 uregion_getRegionFromCode(const char * regionCode,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828718"></a>

## uregion_getRegionFromNumericCode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregion.h, строка 145 · prototype

```
U_STABLE const URegion * U_EXPORT2 uregion_getRegionFromNumericCode(int32_t code,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828719"></a>

## uregion_getAvailable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregion.h, строка 153 · prototype

```
U_STABLE UEnumeration * U_EXPORT2 uregion_getAvailable(URegionType type,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828720"></a>

## uregion_areEqual

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregion.h, строка 160 · prototype

```
U_STABLE UBool U_EXPORT2 uregion_areEqual(const URegion * uregion,const URegion * otherRegion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828721"></a>

## uregion_getContainingRegion

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregion.h, строка 169 · prototype

```
U_STABLE const URegion * U_EXPORT2 uregion_getContainingRegion(const URegion * uregion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828722"></a>

## uregion_getContainingRegionOfType

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregion.h, строка 181 · prototype

```
U_STABLE const URegion * U_EXPORT2 uregion_getContainingRegionOfType(const URegion * uregion,URegionType type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828723"></a>

## uregion_getContainedRegions

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregion.h, строка 194 · prototype

```
U_STABLE UEnumeration * U_EXPORT2 uregion_getContainedRegions(const URegion * uregion,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828724"></a>

## uregion_getContainedRegionsOfType

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregion.h, строка 206 · prototype

```
U_STABLE UEnumeration * U_EXPORT2 uregion_getContainedRegionsOfType(const URegion * uregion,URegionType type,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828725"></a>

## uregion_contains

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregion.h, строка 214 · prototype

```
U_STABLE UBool U_EXPORT2 uregion_contains(const URegion * uregion,const URegion * otherRegion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828726"></a>

## uregion_getPreferredValues

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregion.h, строка 225 · prototype

```
U_STABLE UEnumeration * U_EXPORT2 uregion_getPreferredValues(const URegion * uregion,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828727"></a>

## uregion_getRegionCode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregion.h, строка 232 · prototype

```
U_STABLE const char * U_EXPORT2 uregion_getRegionCode(const URegion * uregion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828728"></a>

## uregion_getNumericCode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregion.h, строка 240 · prototype

```
U_STABLE int32_t U_EXPORT2 uregion_getNumericCode(const URegion * uregion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828729"></a>

## uregion_getType

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uregion.h, строка 247 · prototype

```
U_STABLE URegionType U_EXPORT2 uregion_getType(const URegion * uregion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828730"></a>

## ureldatefmt_open

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ureldatefmt.h, строка 240 · prototype

```
U_STABLE URelativeDateTimeFormatter * U_EXPORT2 ureldatefmt_open(const char * locale,UNumberFormat * nfToAdopt,UDateRelativeDateTimeFormatterStyle width,UDisplayContext capitalizationContext,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828731"></a>

## ureldatefmt_close

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ureldatefmt.h, строка 253 · prototype

```
U_STABLE void U_EXPORT2 ureldatefmt_close(URelativeDateTimeFormatter * reldatefmt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828732"></a>

## ureldatefmt_openResult

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ureldatefmt.h, строка 273 · prototype

```
U_DRAFT UFormattedRelativeDateTime * U_EXPORT2 ureldatefmt_openResult(UErrorCode * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828733"></a>

## ureldatefmt_resultAsValue

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ureldatefmt.h, строка 290 · prototype

```
U_DRAFT const UFormattedValue * U_EXPORT2 ureldatefmt_resultAsValue(const UFormattedRelativeDateTime * ufrdt,UErrorCode * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828734"></a>

## ureldatefmt_closeResult

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ureldatefmt.h, строка 299 · prototype

```
U_DRAFT void U_EXPORT2 ureldatefmt_closeResult(UFormattedRelativeDateTime * ufrdt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828735"></a>

## U_DEFINE_LOCAL_OPEN_POINTER

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ureldatefmt.h, строка 316 · prototype

```
U_NAMESPACE_BEGIN U_DEFINE_LOCAL_OPEN_POINTER(LocalURelativeDateTimeFormatterPointer,URelativeDateTimeFormatter,ureldatefmt_close)
```

[Одноимённые определения макроса](macros.md#macro-2015)

Комментарий исходника

```
\class LocalURelativeDateTimeFormatterPointer
"Smart pointer" class, closes a URelativeDateTimeFormatter via ureldatefmt_close().
For most methods see the LocalPointerBase base class.

@see LocalPointerBase
@see LocalPointer
@stable ICU 57
```

<a id="sym-1828736"></a>

## U_DEFINE_LOCAL_OPEN_POINTER

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ureldatefmt.h, строка 328 · prototype

```
U_DEFINE_LOCAL_OPEN_POINTER(LocalUFormattedRelativeDateTimePointer,UFormattedRelativeDateTime,ureldatefmt_closeResult)
```

[Одноимённые определения макроса](macros.md#macro-2015)

Комментарий исходника

```
\class LocalUFormattedRelativeDateTimePointer
"Smart pointer" class, closes a UFormattedRelativeDateTime via ureldatefmt_closeResult().
For most methods see the LocalPointerBase base class.

@see LocalPointerBase
@see LocalPointer
@draft ICU 64
```

<a id="sym-1828737"></a>

## ureldatefmt_formatNumeric

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ureldatefmt.h, строка 364 · prototype

```
U_NAMESPACE_END U_STABLE int32_t U_EXPORT2 ureldatefmt_formatNumeric(const URelativeDateTimeFormatter * reldatefmt,double offset,URelativeDateTimeUnit unit,UChar * result,int32_t resultCapacity,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828738"></a>

## ureldatefmt_formatNumericToResult

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ureldatefmt.h, строка 396 · prototype

```
U_DRAFT void U_EXPORT2 ureldatefmt_formatNumericToResult(const URelativeDateTimeFormatter * reldatefmt,double offset,URelativeDateTimeUnit unit,UFormattedRelativeDateTime * result,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828739"></a>

## ureldatefmt_format

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ureldatefmt.h, строка 433 · prototype

```
U_STABLE int32_t U_EXPORT2 ureldatefmt_format(const URelativeDateTimeFormatter * reldatefmt,double offset,URelativeDateTimeUnit unit,UChar * result,int32_t resultCapacity,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828740"></a>

## ureldatefmt_formatToResult

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ureldatefmt.h, строка 468 · prototype

```
U_DRAFT void U_EXPORT2 ureldatefmt_formatToResult(const URelativeDateTimeFormatter * reldatefmt,double offset,URelativeDateTimeUnit unit,UFormattedRelativeDateTime * result,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828741"></a>

## ureldatefmt_combineDateAndTime

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ureldatefmt.h, строка 506 · prototype

```
U_STABLE int32_t U_EXPORT2 ureldatefmt_combineDateAndTime(const URelativeDateTimeFormatter * reldatefmt,const UChar * relativeDateString,int32_t relativeDateStringLen,const UChar * timeString,int32_t timeStringLen,UChar * result,int32_t resultCapacity,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828742"></a>

## ures_open

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ures.h, строка 167 · prototype

```
U_STABLE UResourceBundle * U_EXPORT2 ures_open(const char * packageName,const char * locale,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828743"></a>

## ures_openDirect

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ures.h, строка 190 · prototype

```
U_STABLE UResourceBundle * U_EXPORT2 ures_openDirect(const char * packageName,const char * locale,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828744"></a>

## ures_openU

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ures.h, строка 213 · prototype

```
U_STABLE UResourceBundle * U_EXPORT2 ures_openU(const UChar * packageName,const char * locale,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828745"></a>

## ures_countArrayItems

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ures.h, строка 235 · prototype

```
U_DEPRECATED int32_t U_EXPORT2 ures_countArrayItems(const UResourceBundle * resourceBundle,const char * resourceKey,UErrorCode * err)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828746"></a>

## ures_close

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ures.h, строка 249 · prototype

```
U_STABLE void U_EXPORT2 ures_close(UResourceBundle * resourceBundle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828747"></a>

## U_DEFINE_LOCAL_OPEN_POINTER

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ures.h, строка 264 · prototype

```
U_NAMESPACE_BEGIN U_DEFINE_LOCAL_OPEN_POINTER(LocalUResourceBundlePointer,UResourceBundle,ures_close)
```

[Одноимённые определения макроса](macros.md#macro-2015)

Комментарий исходника

```
\class LocalUResourceBundlePointer
"Smart pointer" class, closes a UResourceBundle via ures_close().
For most methods see the LocalPointerBase base class.

@see LocalPointerBase
@see LocalPointer
@stable ICU 4.4
```

<a id="sym-1828748"></a>

## ures_getVersionNumber

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ures.h, строка 282 · prototype

```
U_NAMESPACE_END U_DEPRECATED const char * U_EXPORT2 ures_getVersionNumber(const UResourceBundle * resourceBundle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828749"></a>

## ures_getVersion

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ures.h, строка 295 · prototype

```
U_STABLE void U_EXPORT2 ures_getVersion(const UResourceBundle * resB,UVersionInfo versionInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828750"></a>

## ures_getLocale

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ures.h, строка 312 · prototype

```
U_DEPRECATED const char * U_EXPORT2 ures_getLocale(const UResourceBundle * resourceBundle,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828751"></a>

## ures_getLocaleByType

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ures.h, строка 329 · prototype

```
U_STABLE const char * U_EXPORT2 ures_getLocaleByType(const UResourceBundle * resourceBundle,ULocDataLocaleType type,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828752"></a>

## ures_openFillIn

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ures.h, строка 352 · prototype

```
U_INTERNAL void U_EXPORT2 ures_openFillIn(UResourceBundle * r,const char * packageName,const char * localeID,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828753"></a>

## ures_getString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ures.h, строка 376 · prototype

```
U_STABLE const UChar * U_EXPORT2 ures_getString(const UResourceBundle * resourceBundle,int32_t * len,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828754"></a>

## ures_getUTF8String

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ures.h, строка 428 · prototype

```
U_STABLE const char * U_EXPORT2 ures_getUTF8String(const UResourceBundle * resB,char * dest,int32_t * length,UBool forceCopy,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828755"></a>

## ures_getBinary

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ures.h, строка 451 · prototype

```
U_STABLE const uint8_t * U_EXPORT2 ures_getBinary(const UResourceBundle * resourceBundle,int32_t * len,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828756"></a>

## ures_getIntVector

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ures.h, строка 473 · prototype

```
U_STABLE const int32_t * U_EXPORT2 ures_getIntVector(const UResourceBundle * resourceBundle,int32_t * len,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828757"></a>

## ures_getUInt

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ures.h, строка 494 · prototype

```
U_STABLE uint32_t U_EXPORT2 ures_getUInt(const UResourceBundle * resourceBundle,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828758"></a>

## ures_getInt

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ures.h, строка 514 · prototype

```
U_STABLE int32_t U_EXPORT2 ures_getInt(const UResourceBundle * resourceBundle,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828759"></a>

## ures_getSize

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ures.h, строка 528 · prototype

```
U_STABLE int32_t U_EXPORT2 ures_getSize(const UResourceBundle * resourceBundle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828760"></a>

## ures_getType

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ures.h, строка 539 · prototype

```
U_STABLE UResType U_EXPORT2 ures_getType(const UResourceBundle * resourceBundle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828761"></a>

## ures_getKey

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ures.h, строка 550 · prototype

```
U_STABLE const char * U_EXPORT2 ures_getKey(const UResourceBundle * resourceBundle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828762"></a>

## ures_resetIterator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ures.h, строка 563 · prototype

```
U_STABLE void U_EXPORT2 ures_resetIterator(UResourceBundle * resourceBundle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828763"></a>

## ures_hasNext

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ures.h, строка 573 · prototype

```
U_STABLE UBool U_EXPORT2 ures_hasNext(const UResourceBundle * resourceBundle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828764"></a>

## ures_getNextResource

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ures.h, строка 588 · prototype

```
U_STABLE UResourceBundle * U_EXPORT2 ures_getNextResource(UResourceBundle * resourceBundle,UResourceBundle * fillIn,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828765"></a>

## ures_getNextString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ures.h, строка 605 · prototype

```
U_STABLE const UChar * U_EXPORT2 ures_getNextString(UResourceBundle * resourceBundle,int32_t * len,const char ** key,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828766"></a>

## ures_getByIndex

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ures.h, строка 623 · prototype

```
U_STABLE UResourceBundle * U_EXPORT2 ures_getByIndex(const UResourceBundle * resourceBundle,int32_t indexR,UResourceBundle * fillIn,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828767"></a>

## ures_getStringByIndex

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ures.h, строка 640 · prototype

```
U_STABLE const UChar * U_EXPORT2 ures_getStringByIndex(const UResourceBundle * resourceBundle,int32_t indexS,int32_t * len,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828768"></a>

## ures_getUTF8StringByIndex

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ures.h, строка 694 · prototype

```
U_STABLE const char * U_EXPORT2 ures_getUTF8StringByIndex(const UResourceBundle * resB,int32_t stringIndex,char * dest,int32_t * pLength,UBool forceCopy,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828769"></a>

## ures_getByKey

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ures.h, строка 713 · prototype

```
U_STABLE UResourceBundle * U_EXPORT2 ures_getByKey(const UResourceBundle * resourceBundle,const char * key,UResourceBundle * fillIn,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828770"></a>

## ures_getStringByKey

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ures.h, строка 731 · prototype

```
U_STABLE const UChar * U_EXPORT2 ures_getStringByKey(const UResourceBundle * resB,const char * key,int32_t * len,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828771"></a>

## ures_getUTF8StringByKey

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ures.h, строка 787 · prototype

```
U_STABLE const char * U_EXPORT2 ures_getUTF8StringByKey(const UResourceBundle * resB,const char * key,char * dest,int32_t * pLength,UBool forceCopy,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828772"></a>

## ures_getUnicodeString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ures.h, строка 809 · function

```
U_NAMESPACE_BEGIN UnicodeString ures_getUnicodeString(const UResourceBundle * resB,UErrorCode * status)
```

AST · строки 809–819

```
810 Объявляет — UnicodeString result;
811 Объявляет — int32_t len = 0;
812 Объявляет — const UChar *r = ures_getString(resB, &len, status);
813 Если (U_SUCCESS(*status))
814   Вызывает result.setTo(TRUE, r, len)
815 Иначе
816   Вызывает result.setToBogus()
818 Возвращает result
```

<a id="sym-1828773"></a>

## ures_getNextUnicodeString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ures.h, строка 834 · function

```
UnicodeString ures_getNextUnicodeString(UResourceBundle * resB,const char ** key,UErrorCode * status)
```

AST · строки 834–844

```
835 Объявляет — UnicodeString result;
836 Объявляет — int32_t len = 0;
837 Объявляет — const UChar* r = ures_getNextString(resB, &len, key, status);
838 Если (U_SUCCESS(*status))
839   Вызывает result.setTo(TRUE, r, len)
840 Иначе
841   Вызывает result.setToBogus()
843 Возвращает result
```

<a id="sym-1828774"></a>

## ures_getUnicodeStringByIndex

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ures.h, строка 856 · function

```
UnicodeString ures_getUnicodeStringByIndex(const UResourceBundle * resB,int32_t indexS,UErrorCode * status)
```

AST · строки 856–866

```
857 Объявляет — UnicodeString result;
858 Объявляет — int32_t len = 0;
859 Объявляет — const UChar* r = ures_getStringByIndex(resB, indexS, &len, status);
860 Если (U_SUCCESS(*status))
861   Вызывает result.setTo(TRUE, r, len)
862 Иначе
863   Вызывает result.setToBogus()
865 Возвращает result
```

<a id="sym-1828775"></a>

## ures_getUnicodeStringByKey

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ures.h, строка 879 · function

```
UnicodeString ures_getUnicodeStringByKey(const UResourceBundle * resB,const char * key,UErrorCode * status)
```

AST · строки 879–889

```
880 Объявляет — UnicodeString result;
881 Объявляет — int32_t len = 0;
882 Объявляет — const UChar* r = ures_getStringByKey(resB, key, &len, status);
883 Если (U_SUCCESS(*status))
884   Вызывает result.setTo(TRUE, r, len)
885 Иначе
886   Вызывает result.setToBogus()
888 Возвращает result
```

<a id="sym-1828776"></a>

## ures_openAvailableLocales

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ures.h, строка 904 · prototype

```
U_NAMESPACE_END U_STABLE UEnumeration * U_EXPORT2 ures_openAvailableLocales(const char * packageName,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828777"></a>

## uscript_getCode

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uscript.h, строка 509 · prototype

```
U_STABLE int32_t U_EXPORT2 uscript_getCode(const char * nameOrAbbrOrLocale,UScriptCode * fillIn,int32_t capacity,UErrorCode * err)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828778"></a>

## uscript_getName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uscript.h, строка 522 · prototype

```
U_STABLE const char * U_EXPORT2 uscript_getName(UScriptCode scriptCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828779"></a>

## uscript_getShortName

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uscript.h, строка 534 · prototype

```
U_STABLE const char * U_EXPORT2 uscript_getShortName(UScriptCode scriptCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828780"></a>

## uscript_getScript

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uscript.h, строка 545 · prototype

```
U_STABLE UScriptCode U_EXPORT2 uscript_getScript(UChar32 codepoint,UErrorCode * err)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828781"></a>

## uscript_hasScript

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uscript.h, строка 560 · prototype

```
U_STABLE UBool U_EXPORT2 uscript_hasScript(UChar32 c,UScriptCode sc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828782"></a>

## uscript_getScriptExtensions

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uscript.h, строка 592 · prototype

```
U_STABLE int32_t U_EXPORT2 uscript_getScriptExtensions(UChar32 c,UScriptCode * scripts,int32_t capacity,UErrorCode * errorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828783"></a>

## uscript_getSampleString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uscript.h, строка 631 · prototype

```
U_STABLE int32_t U_EXPORT2 uscript_getSampleString(UScriptCode script,UChar * dest,int32_t capacity,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828784"></a>

## uscript_getSampleUnicodeString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uscript.h, строка 649 · prototype

```
U_NAMESPACE_END U_COMMON_API icu::UnicodeString U_EXPORT2 uscript_getSampleUnicodeString(UScriptCode script)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828785"></a>

## uscript_getUsage

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uscript.h, строка 663 · prototype

```
U_STABLE UScriptUsage U_EXPORT2 uscript_getUsage(UScriptCode script)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828786"></a>

## uscript_isRightToLeft

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uscript.h, строка 674 · prototype

```
U_STABLE UBool U_EXPORT2 uscript_isRightToLeft(UScriptCode script)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828787"></a>

## uscript_breaksBetweenLetters

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uscript.h, строка 686 · prototype

```
U_STABLE UBool U_EXPORT2 uscript_breaksBetweenLetters(UScriptCode script)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828788"></a>

## uscript_isCased

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uscript.h, строка 697 · prototype

```
U_STABLE UBool U_EXPORT2 uscript_isCased(UScriptCode script)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828789"></a>

## usearch_open

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/usearch.h, строка 301 · prototype

```
U_STABLE UStringSearch * U_EXPORT2 usearch_open(const UChar * pattern,int32_t patternlength,const UChar * text,int32_t textlength,const char * locale,UBreakIterator * breakiter,UErrorCode * status)
```

Комментарий исходника

```
Creating a search iterator data struct using the argument locale language
rule set. A collator will be created in the process, which will be owned by
this search and will be deleted in <tt>usearch_close</tt>.
@param pattern for matching
@param patternlength length of the pattern, -1 for null-termination
@param text text string
@param textlength length of the text string, -1 for null-termination
@param locale name of locale for the rules to be used
@param breakiter A BreakIterator that will be used to restrict the points
                 at which matches are detected. If a match is found, but 
                 the match's start or end index is not a boundary as 
                 determined by the <tt>BreakIterator</tt>, the match will 
                 be rejected and another will be searched for. 
                 If this parameter is <tt>NULL</tt>, no break detection is 
                 attempted.
@param status for errors if it occurs. If pattern or text is NULL, or if
              patternlength or textlength is 0 then an 
              U_ILLEGAL_ARGUMENT_ERROR is returned.
@return search iterator data structure, or NULL if there is an error.
@stable ICU 2.4
```

<a id="sym-1828790"></a>

## usearch_openFromCollator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/usearch.h, строка 333 · prototype

```
U_STABLE UStringSearch * U_EXPORT2 usearch_openFromCollator(const UChar * pattern,int32_t patternlength,const UChar * text,int32_t textlength,const UCollator * collator,UBreakIterator * breakiter,UErrorCode * status)
```

Комментарий исходника

```
Creating a search iterator data struct using the argument collator language
rule set. Note, user retains the ownership of this collator, thus the 
responsibility of deletion lies with the user.
NOTE: string search cannot be instantiated from a collator that has 
collate digits as numbers (CODAN) turned on.
@param pattern for matching
@param patternlength length of the pattern, -1 for null-termination
@param text text string
@param textlength length of the text string, -1 for null-termination
@param collator used for the language rules
@param breakiter A BreakIterator that will be used to restrict the points
                 at which matches are detected. If a match is found, but 
                 the match's start or end index is not a boundary as 
                 determined by the <tt>BreakIterator</tt>, the match will 
                 be rejected and another will be searched for. 
                 If this parameter is <tt>NULL</tt>, no break detection is 
                 attempted.
@param status for errors if it occurs. If collator, pattern or text is NULL, 
              or if patternlength or textlength is 0 then an 
              U_ILLEGAL_ARGUMENT_ERROR is returned.
@return search iterator data structure, or NULL if there is an error.
@stable ICU 2.4
```

<a id="sym-1828791"></a>

## usearch_close

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/usearch.h, строка 348 · prototype

```
U_STABLE void U_EXPORT2 usearch_close(UStringSearch * searchiter)
```

Комментарий исходника

```
Destroying and cleaning up the search iterator data struct.
If a collator is created in <tt>usearch_open</tt>, it will be destroyed here.
@param searchiter data struct to clean up
@stable ICU 2.4
```

<a id="sym-1828792"></a>

## U_DEFINE_LOCAL_OPEN_POINTER

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/usearch.h, строка 363 · prototype

```
U_NAMESPACE_BEGIN U_DEFINE_LOCAL_OPEN_POINTER(LocalUStringSearchPointer,UStringSearch,usearch_close)
```

[Одноимённые определения макроса](macros.md#macro-2015)

Комментарий исходника

```
\class LocalUStringSearchPointer
"Smart pointer" class, closes a UStringSearch via usearch_close().
For most methods see the LocalPointerBase base class.

@see LocalPointerBase
@see LocalPointer
@stable ICU 4.4
```

<a id="sym-1828793"></a>

## usearch_setOffset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/usearch.h, строка 386 · prototype

```
U_NAMESPACE_END U_STABLE void U_EXPORT2 usearch_setOffset(UStringSearch * strsrch,int32_t position,UErrorCode * status)
```

Комментарий исходника

```
Sets the current position in the text string which the next search will 
start from. Clears previous states. 
This method takes the argument index and sets the position in the text 
string accordingly without checking if the index is pointing to a 
valid starting point to begin searching. 
Search positions that may render incorrect results are highlighted in the
header comments
@param strsrch search iterator data struct
@param position position to start next search from. If position is less
         than or greater than the text range for searching, 
         an U_INDEX_OUTOFBOUNDS_ERROR will be returned
@param status error status if any.
@stable ICU 2.4
```

<a id="sym-1828794"></a>

## usearch_getOffset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/usearch.h, строка 398 · prototype

```
U_STABLE int32_t U_EXPORT2 usearch_getOffset(const UStringSearch * strsrch)
```

Комментарий исходника

```
Return the current index in the string text being searched.
If the iteration has gone past the end of the text (or past the beginning 
for a backwards search), <tt>USEARCH_DONE</tt> is returned.
@param strsrch search iterator data struct
@see #USEARCH_DONE
@stable ICU 2.4
```

<a id="sym-1828795"></a>

## usearch_setAttribute

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/usearch.h, строка 411 · prototype

```
U_STABLE void U_EXPORT2 usearch_setAttribute(UStringSearch * strsrch,USearchAttribute attribute,USearchAttributeValue value,UErrorCode * status)
```

Комментарий исходника

```
Sets the text searching attributes located in the enum USearchAttribute
with values from the enum USearchAttributeValue.
<tt>USEARCH_DEFAULT</tt> can be used for all attributes for resetting.
@param strsrch search iterator data struct
@param attribute text attribute to be set
@param value text attribute value
@param status for errors if it occurs
@see #usearch_getAttribute
@stable ICU 2.4
```

<a id="sym-1828796"></a>

## usearch_getAttribute

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/usearch.h, строка 424 · prototype

```
U_STABLE USearchAttributeValue U_EXPORT2 usearch_getAttribute(const UStringSearch * strsrch,USearchAttribute attribute)
```

Комментарий исходника

```
Gets the text searching attributes.
@param strsrch search iterator data struct
@param attribute text attribute to be retrieve
@return text attribute value
@see #usearch_setAttribute
@stable ICU 2.4
```

<a id="sym-1828797"></a>

## usearch_getMatchedStart

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/usearch.h, строка 447 · prototype

```
U_STABLE int32_t U_EXPORT2 usearch_getMatchedStart(const UStringSearch * strsrch)
```

Комментарий исходника

```
Returns the index to the match in the text string that was searched.
This call returns a valid result only after a successful call to 
<tt>usearch_first</tt>, <tt>usearch_next</tt>, <tt>usearch_previous</tt>, 
or <tt>usearch_last</tt>.
Just after construction, or after a searching method returns 
<tt>USEARCH_DONE</tt>, this method will return <tt>USEARCH_DONE</tt>.
<p>
Use <tt>usearch_getMatchedLength</tt> to get the matched string length.
@param strsrch search iterator data struct
@return index to a substring within the text string that is being 
        searched.
@see #usearch_first
@see #usearch_next
@see #usearch_previous
@see #usearch_last
@see #USEARCH_DONE
@stable ICU 2.4
```

<a id="sym-1828798"></a>

## usearch_getMatchedLength

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/usearch.h, строка 467 · prototype

```
U_STABLE int32_t U_EXPORT2 usearch_getMatchedLength(const UStringSearch * strsrch)
```

Комментарий исходника

```
Returns the length of text in the string which matches the search pattern. 
This call returns a valid result only after a successful call to 
<tt>usearch_first</tt>, <tt>usearch_next</tt>, <tt>usearch_previous</tt>, 
or <tt>usearch_last</tt>.
Just after construction, or after a searching method returns 
<tt>USEARCH_DONE</tt>, this method will return 0.
@param strsrch search iterator data struct
@return The length of the match in the string text, or 0 if there is no 
        match currently.
@see #usearch_first
@see #usearch_next
@see #usearch_previous
@see #usearch_last
@see #USEARCH_DONE
@stable ICU 2.4
```

<a id="sym-1828799"></a>

## usearch_getMatchedText

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/usearch.h, строка 495 · prototype

```
U_STABLE int32_t U_EXPORT2 usearch_getMatchedText(const UStringSearch * strsrch,UChar * result,int32_t resultCapacity,UErrorCode * status)
```

Комментарий исходника

```
Returns the text that was matched by the most recent call to 
<tt>usearch_first</tt>, <tt>usearch_next</tt>, <tt>usearch_previous</tt>, 
or <tt>usearch_last</tt>.
If the iterator is not pointing at a valid match (e.g. just after 
construction or after <tt>USEARCH_DONE</tt> has been returned, returns
an empty string. If result is not large enough to store the matched text,
result will be filled with the partial text and an U_BUFFER_OVERFLOW_ERROR 
will be returned in status. result will be null-terminated whenever 
possible. If the buffer fits the matched text exactly, a null-termination 
is not possible, then a U_STRING_NOT_TERMINATED_ERROR set in status.
Pre-flighting can be either done with length = 0 or the API 
<tt>usearch_getMatchLength</tt>.
@param strsrch search iterator data struct
@param result UChar buffer to store the matched string
@param resultCapacity length of the result buffer
@param status error returned if result is not large enough
@return exact length of the matched text, not counting the null-termination
@see #usearch_first
@see #usearch_next
@see #usearch_previous
@see #usearch_last
@see #USEARCH_DONE
@stable ICU 2.4
```

<a id="sym-1828800"></a>

## usearch_setBreakIterator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/usearch.h, строка 517 · prototype

```
U_STABLE void U_EXPORT2 usearch_setBreakIterator(UStringSearch * strsrch,UBreakIterator * breakiter,UErrorCode * status)
```

Комментарий исходника

```
Set the BreakIterator that will be used to restrict the points at which 
matches are detected.
@param strsrch search iterator data struct
@param breakiter A BreakIterator that will be used to restrict the points
                 at which matches are detected. If a match is found, but 
                 the match's start or end index is not a boundary as 
                 determined by the <tt>BreakIterator</tt>, the match will 
                 be rejected and another will be searched for. 
                 If this parameter is <tt>NULL</tt>, no break detection is 
                 attempted.
@param status for errors if it occurs
@see #usearch_getBreakIterator
@stable ICU 2.4
```

<a id="sym-1828801"></a>

## usearch_getBreakIterator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/usearch.h, строка 532 · prototype

```
U_STABLE const UBreakIterator * U_EXPORT2 usearch_getBreakIterator(const UStringSearch * strsrch)
```

Комментарий исходника

```
Returns the BreakIterator that is used to restrict the points at which 
matches are detected. This will be the same object that was passed to the 
constructor or to <tt>usearch_setBreakIterator</tt>. Note that 
<tt>NULL</tt> 
is a legal value; it means that break detection should not be attempted.
@param strsrch search iterator data struct
@return break iterator used
@see #usearch_setBreakIterator
@stable ICU 2.4
```

<a id="sym-1828802"></a>

## usearch_setText

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/usearch.h, строка 550 · prototype

```
U_STABLE void U_EXPORT2 usearch_setText(UStringSearch * strsrch,const UChar * text,int32_t textlength,UErrorCode * status)
```

Комментарий исходника

```
Set the string text to be searched. Text iteration will hence begin at the 
start of the text string. This method is useful if you want to re-use an 
iterator to search for the same pattern within a different body of text.
@param strsrch search iterator data struct
@param text new string to look for match
@param textlength length of the new string, -1 for null-termination
@param status for errors if it occurs. If text is NULL, or textlength is 0 
              then an U_ILLEGAL_ARGUMENT_ERROR is returned with no change
              done to strsrch.
@see #usearch_getText
@stable ICU 2.4
```

<a id="sym-1828803"></a>

## usearch_getText

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/usearch.h, строка 563 · prototype

```
U_STABLE const UChar * U_EXPORT2 usearch_getText(const UStringSearch * strsrch,int32_t * length)
```

Комментарий исходника

```
Return the string text to be searched.
@param strsrch search iterator data struct
@param length returned string text length
@return string text 
@see #usearch_setText
@stable ICU 2.4
```

<a id="sym-1828804"></a>

## usearch_getCollator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/usearch.h, строка 576 · prototype

```
U_STABLE UCollator * U_EXPORT2 usearch_getCollator(const UStringSearch * strsrch)
```

Комментарий исходника

```
Gets the collator used for the language rules. 
<p>
Deleting the returned <tt>UCollator</tt> before calling 
<tt>usearch_close</tt> would cause the string search to fail.
<tt>usearch_close</tt> will delete the collator if this search owns it.
@param strsrch search iterator data struct
@return collator
@stable ICU 2.4
```

<a id="sym-1828805"></a>

## usearch_setCollator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/usearch.h, строка 589 · prototype

```
U_STABLE void U_EXPORT2 usearch_setCollator(UStringSearch * strsrch,const UCollator * collator,UErrorCode * status)
```

Комментарий исходника

```
Sets the collator used for the language rules. User retains the ownership 
of this collator, thus the responsibility of deletion lies with the user.
This method causes internal data such as Boyer-Moore shift tables to  
be recalculated, but the iterator's position is unchanged.
@param strsrch search iterator data struct
@param collator to be used
@param status for errors if it occurs
@stable ICU 2.4
```

<a id="sym-1828806"></a>

## usearch_setPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/usearch.h, строка 605 · prototype

```
U_STABLE void U_EXPORT2 usearch_setPattern(UStringSearch * strsrch,const UChar * pattern,int32_t patternlength,UErrorCode * status)
```

Комментарий исходника

```
Sets the pattern used for matching.
Internal data like the Boyer Moore table will be recalculated, but the 
iterator's position is unchanged.
@param strsrch search iterator data struct
@param pattern string
@param patternlength pattern length, -1 for null-terminated string
@param status for errors if it occurs. If text is NULL, or textlength is 0 
              then an U_ILLEGAL_ARGUMENT_ERROR is returned with no change
              done to strsrch.
@stable ICU 2.4
```

<a id="sym-1828807"></a>

## usearch_getPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/usearch.h, строка 618 · prototype

```
U_STABLE const UChar * U_EXPORT2 usearch_getPattern(const UStringSearch * strsrch,int32_t * length)
```

Комментарий исходника

```
Gets the search pattern
@param strsrch search iterator data struct
@param length return length of the pattern, -1 indicates that the pattern 
              is null-terminated
@return pattern string
@stable ICU 2.4
```

<a id="sym-1828808"></a>

## usearch_first

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/usearch.h, строка 639 · prototype

```
U_STABLE int32_t U_EXPORT2 usearch_first(UStringSearch * strsrch,UErrorCode * status)
```

Комментарий исходника

```
Returns the first index at which the string text matches the search 
pattern.  
The iterator is adjusted so that its current index (as returned by 
<tt>usearch_getOffset</tt>) is the match position if one was found.
If a match is not found, <tt>USEARCH_DONE</tt> will be returned and
the iterator will be adjusted to the index <tt>USEARCH_DONE</tt>.
@param strsrch search iterator data struct
@param status for errors if it occurs
@return The character index of the first match, or 
<tt>USEARCH_DONE</tt> if there are no matches.
@see #usearch_getOffset
@see #USEARCH_DONE
@stable ICU 2.4
```

<a id="sym-1828809"></a>

## usearch_following

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/usearch.h, строка 663 · prototype

```
U_STABLE int32_t U_EXPORT2 usearch_following(UStringSearch * strsrch,int32_t position,UErrorCode * status)
```

Комментарий исходника

```
Returns the first index equal or greater than <tt>position</tt> at which
the string text
matches the search pattern. The iterator is adjusted so that its current 
index (as returned by <tt>usearch_getOffset</tt>) is the match position if 
one was found.
If a match is not found, <tt>USEARCH_DONE</tt> will be returned and
the iterator will be adjusted to the index <tt>USEARCH_DONE</tt>
<p>
Search positions that may render incorrect results are highlighted in the
header comments. If position is less than or greater than the text range 
for searching, an U_INDEX_OUTOFBOUNDS_ERROR will be returned
@param strsrch search iterator data struct
@param position to start the search at
@param status for errors if it occurs
@return The character index of the first match following <tt>pos</tt>,
        or <tt>USEARCH_DONE</tt> if there are no matches.
@see #usearch_getOffset
@see #USEARCH_DONE
@stable ICU 2.4
```

<a id="sym-1828810"></a>

## usearch_last

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/usearch.h, строка 682 · prototype

```
U_STABLE int32_t U_EXPORT2 usearch_last(UStringSearch * strsrch,UErrorCode * status)
```

Комментарий исходника

```
Returns the last index in the target text at which it matches the search 
pattern. The iterator is adjusted so that its current 
index (as returned by <tt>usearch_getOffset</tt>) is the match position if 
one was found.
If a match is not found, <tt>USEARCH_DONE</tt> will be returned and
the iterator will be adjusted to the index <tt>USEARCH_DONE</tt>.
@param strsrch search iterator data struct
@param status for errors if it occurs
@return The index of the first match, or <tt>USEARCH_DONE</tt> if there 
        are no matches.
@see #usearch_getOffset
@see #USEARCH_DONE
@stable ICU 2.4
```

<a id="sym-1828811"></a>

## usearch_preceding

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/usearch.h, строка 710 · prototype

```
U_STABLE int32_t U_EXPORT2 usearch_preceding(UStringSearch * strsrch,int32_t position,UErrorCode * status)
```

Комментарий исходника

```
Returns the first index less than <tt>position</tt> at which the string text 
matches the search pattern. The iterator is adjusted so that its current 
index (as returned by <tt>usearch_getOffset</tt>) is the match position if 
one was found.
If a match is not found, <tt>USEARCH_DONE</tt> will be returned and
the iterator will be adjusted to the index <tt>USEARCH_DONE</tt>
<p>
Search positions that may render incorrect results are highlighted in the
header comments. If position is less than or greater than the text range 
for searching, an U_INDEX_OUTOFBOUNDS_ERROR will be returned.
<p>
When <tt>USEARCH_OVERLAP</tt> option is off, the last index of the
result match is always less than <tt>position</tt>.
When <tt>USERARCH_OVERLAP</tt> is on, the result match may span across
<tt>position</tt>.
@param strsrch search iterator data struct
@param position index position the search is to begin at
@param status for errors if it occurs
@return The character index of the first match preceding <tt>pos</tt>,
        or <tt>USEARCH_DONE</tt> if there are no matches.
@see #usearch_getOffset
@see #USEARCH_DONE
@stable ICU 2.4
```

<a id="sym-1828812"></a>

## usearch_next

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/usearch.h, строка 731 · prototype

```
U_STABLE int32_t U_EXPORT2 usearch_next(UStringSearch * strsrch,UErrorCode * status)
```

Комментарий исходника

```
Returns the index of the next point at which the string text matches the
search pattern, starting from the current position.
The iterator is adjusted so that its current 
index (as returned by <tt>usearch_getOffset</tt>) is the match position if 
one was found.
If a match is not found, <tt>USEARCH_DONE</tt> will be returned and
the iterator will be adjusted to the index <tt>USEARCH_DONE</tt>
@param strsrch search iterator data struct
@param status for errors if it occurs
@return The index of the next match after the current position, or 
        <tt>USEARCH_DONE</tt> if there are no more matches.
@see #usearch_first
@see #usearch_getOffset
@see #USEARCH_DONE
@stable ICU 2.4
```

<a id="sym-1828813"></a>

## usearch_previous

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/usearch.h, строка 751 · prototype

```
U_STABLE int32_t U_EXPORT2 usearch_previous(UStringSearch * strsrch,UErrorCode * status)
```

Комментарий исходника

```
Returns the index of the previous point at which the string text matches
the search pattern, starting at the current position.
The iterator is adjusted so that its current 
index (as returned by <tt>usearch_getOffset</tt>) is the match position if 
one was found.
If a match is not found, <tt>USEARCH_DONE</tt> will be returned and
the iterator will be adjusted to the index <tt>USEARCH_DONE</tt>
@param strsrch search iterator data struct
@param status for errors if it occurs
@return The index of the previous match before the current position,
        or <tt>USEARCH_DONE</tt> if there are no more matches.
@see #usearch_last
@see #usearch_getOffset
@see #USEARCH_DONE
@stable ICU 2.4
```

<a id="sym-1828814"></a>

## usearch_reset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/usearch.h, строка 764 · prototype

```
U_STABLE void U_EXPORT2 usearch_reset(UStringSearch * strsrch)
```

Комментарий исходника

```
Reset the iteration.
Search will begin at the start of the text string if a forward iteration 
is initiated before a backwards iteration. Otherwise if a backwards 
iteration is initiated before a forwards iteration, the search will begin
at the end of the text string.
@param strsrch search iterator data struct
@see #usearch_first
@stable ICU 2.4
```

<a id="sym-1828815"></a>

## usearch_search

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/usearch.h, строка 821 · prototype

```
U_INTERNAL UBool U_EXPORT2 usearch_search(UStringSearch * strsrch,int32_t startIdx,int32_t * matchStart,int32_t * matchLimit,UErrorCode * status)
```

Комментарий исходника

```
Simple forward search for the pattern, starting at a specified index,
    and using using a default set search options.

 This is an experimental function, and is not an official part of the
     ICU API.

 The collator options, such as UCOL_STRENGTH and UCOL_NORMALIZTION, are honored.

 The UStringSearch options USEARCH_CANONICAL_MATCH, USEARCH_OVERLAP and
 any Break Iterator are ignored.

 Matches obey the following constraints:

     Characters at the start or end positions of a match that are ignorable
     for collation are not included as part of the match, unless they
     are part of a combining sequence, as described below.

     A match will not include a partial combining sequence.  Combining
     character sequences  are considered to be  inseperable units,
     and either match the pattern completely, or are considered to not match
     at all.  Thus, for example, an A followed a combining accent mark will 
     not be found when searching for a plain (unaccented) A.   (unless
     the collation strength has been set to ignore all accents).

     When beginning a search, the initial starting position, startIdx,
     is assumed to be an acceptable match boundary with respect to
     combining characters.  A combining sequence that spans across the
     starting point will not supress a match beginning at startIdx.

     Characters that expand to multiple collation elements
     (German sharp-S becoming 'ss', or the composed forms of accented
     characters, for example) also must match completely.
     Searching for a single 's' in a string containing only a sharp-s will 
     find no match.


 @param strsrch    the UStringSearch struct, which references both
                   the text to be searched  and the pattern being sought.
 @param startIdx   The index into the text to begin the search.
 @param matchStart An out parameter, the starting index of the matched text.
                   This parameter may be NULL.
                   A value of -1 will be returned if no match was found.
 @param matchLimit Out parameter, the index of the first position following the matched text.
                   The matchLimit will be at a suitable position for beginning a subsequent search
                   in the input text.
                   This parameter may be NULL.
                   A value of -1 will be returned if no match was found.
         
 @param status     Report any errors.  Note that no match found is not an error.
 @return           TRUE if a match was found, FALSE otherwise.

 @internal
```

<a id="sym-1828816"></a>

## usearch_searchBackwards

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/usearch.h, строка 881 · prototype

```
U_INTERNAL UBool U_EXPORT2 usearch_searchBackwards(UStringSearch * strsrch,int32_t startIdx,int32_t * matchStart,int32_t * matchLimit,UErrorCode * status)
```

Комментарий исходника

```
Simple backwards search for the pattern, starting at a specified index,
    and using using a default set search options.

 This is an experimental function, and is not an official part of the
     ICU API.

 The collator options, such as UCOL_STRENGTH and UCOL_NORMALIZTION, are honored.

 The UStringSearch options USEARCH_CANONICAL_MATCH, USEARCH_OVERLAP and
 any Break Iterator are ignored.

 Matches obey the following constraints:

     Characters at the start or end positions of a match that are ignorable
     for collation are not included as part of the match, unless they
     are part of a combining sequence, as described below.

     A match will not include a partial combining sequence.  Combining
     character sequences  are considered to be  inseperable units,
     and either match the pattern completely, or are considered to not match
     at all.  Thus, for example, an A followed a combining accent mark will 
     not be found when searching for a plain (unaccented) A.   (unless
     the collation strength has been set to ignore all accents).

     When beginning a search, the initial starting position, startIdx,
     is assumed to be an acceptable match boundary with respect to
     combining characters.  A combining sequence that spans across the
     starting point will not supress a match beginning at startIdx.

     Characters that expand to multiple collation elements
     (German sharp-S becoming 'ss', or the composed forms of accented
     characters, for example) also must match completely.
     Searching for a single 's' in a string containing only a sharp-s will 
     find no match.


 @param strsrch    the UStringSearch struct, which references both
                   the text to be searched  and the pattern being sought.
 @param startIdx   The index into the text to begin the search.
 @param matchStart An out parameter, the starting index of the matched text.
                   This parameter may be NULL.
                   A value of -1 will be returned if no match was found.
 @param matchLimit Out parameter, the index of the first position following the matched text.
                   The matchLimit will be at a suitable position for beginning a subsequent search
                   in the input text.
                   This parameter may be NULL.
                   A value of -1 will be returned if no match was found.
         
 @param status     Report any errors.  Note that no match found is not an error.
 @return           TRUE if a match was found, FALSE otherwise.

 @internal
```

<a id="sym-1828817"></a>

## uset_openEmpty

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uset.h, строка 264 · prototype

```
U_STABLE USet * U_EXPORT2 uset_openEmpty(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828818"></a>

## uset_open

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uset.h, строка 277 · prototype

```
U_STABLE USet * U_EXPORT2 uset_open(UChar32 start,UChar32 end)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828819"></a>

## uset_openPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uset.h, строка 289 · prototype

```
U_STABLE USet * U_EXPORT2 uset_openPattern(const UChar * pattern,int32_t patternLength,UErrorCode * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828820"></a>

## uset_openPatternOptions

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uset.h, строка 304 · prototype

```
U_STABLE USet * U_EXPORT2 uset_openPatternOptions(const UChar * pattern,int32_t patternLength,uint32_t options,UErrorCode * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828821"></a>

## uset_close

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uset.h, строка 315 · prototype

```
U_STABLE void U_EXPORT2 uset_close(USet * set)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828822"></a>

## U_DEFINE_LOCAL_OPEN_POINTER

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uset.h, строка 330 · prototype

```
U_NAMESPACE_BEGIN U_DEFINE_LOCAL_OPEN_POINTER(LocalUSetPointer,USet,uset_close)
```

[Одноимённые определения макроса](macros.md#macro-2015)

Комментарий исходника

```
\class LocalUSetPointer
"Smart pointer" class, closes a USet via uset_close().
For most methods see the LocalPointerBase base class.

@see LocalPointerBase
@see LocalPointer
@stable ICU 4.4
```

<a id="sym-1828823"></a>

## uset_clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uset.h, строка 346 · prototype

```
U_NAMESPACE_END U_STABLE USet * U_EXPORT2 uset_clone(const USet * set)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828824"></a>

## uset_isFrozen

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uset.h, строка 358 · prototype

```
U_STABLE UBool U_EXPORT2 uset_isFrozen(const USet * set)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828825"></a>

## uset_freeze

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uset.h, строка 375 · prototype

```
U_STABLE void U_EXPORT2 uset_freeze(USet * set)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828826"></a>

## uset_cloneAsThawed

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uset.h, строка 388 · prototype

```
U_STABLE USet * U_EXPORT2 uset_cloneAsThawed(const USet * set)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828827"></a>

## uset_set

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uset.h, строка 400 · prototype

```
U_STABLE void U_EXPORT2 uset_set(USet * set,UChar32 start,UChar32 end)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828828"></a>

## uset_applyPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uset.h, строка 425 · prototype

```
U_STABLE int32_t U_EXPORT2 uset_applyPattern(USet * set,const UChar * pattern,int32_t patternLength,uint32_t options,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828829"></a>

## uset_applyIntPropertyValue

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uset.h, строка 453 · prototype

```
U_STABLE void U_EXPORT2 uset_applyIntPropertyValue(USet * set,UCharProperty prop,int32_t value,UErrorCode * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828830"></a>

## uset_applyPropertyAlias

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uset.h, строка 492 · prototype

```
U_STABLE void U_EXPORT2 uset_applyPropertyAlias(USet * set,const UChar * prop,int32_t propLength,const UChar * value,int32_t valueLength,UErrorCode * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828831"></a>

## uset_resemblesPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uset.h, строка 507 · prototype

```
U_STABLE UBool U_EXPORT2 uset_resemblesPattern(const UChar * pattern,int32_t patternLength,int32_t pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828832"></a>

## uset_toPattern

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uset.h, строка 526 · prototype

```
U_STABLE int32_t U_EXPORT2 uset_toPattern(const USet * set,UChar * result,int32_t resultCapacity,UBool escapeUnprintable,UErrorCode * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828833"></a>

## uset_add

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uset.h, строка 540 · prototype

```
U_STABLE void U_EXPORT2 uset_add(USet * set,UChar32 c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828834"></a>

## uset_addAll

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uset.h, строка 555 · prototype

```
U_STABLE void U_EXPORT2 uset_addAll(USet * set,const USet * additionalSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828835"></a>

## uset_addRange

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uset.h, строка 567 · prototype

```
U_STABLE void U_EXPORT2 uset_addRange(USet * set,UChar32 start,UChar32 end)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828836"></a>

## uset_addString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uset.h, строка 579 · prototype

```
U_STABLE void U_EXPORT2 uset_addString(USet * set,const UChar * str,int32_t strLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828837"></a>

## uset_addAllCodePoints

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uset.h, строка 591 · prototype

```
U_STABLE void U_EXPORT2 uset_addAllCodePoints(USet * set,const UChar * str,int32_t strLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828838"></a>

## uset_remove

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uset.h, строка 602 · prototype

```
U_STABLE void U_EXPORT2 uset_remove(USet * set,UChar32 c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828839"></a>

## uset_removeRange

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uset.h, строка 614 · prototype

```
U_STABLE void U_EXPORT2 uset_removeRange(USet * set,UChar32 start,UChar32 end)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828840"></a>

## uset_removeString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uset.h, строка 626 · prototype

```
U_STABLE void U_EXPORT2 uset_removeString(USet * set,const UChar * str,int32_t strLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828841"></a>

## uset_removeAll

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uset.h, строка 640 · prototype

```
U_STABLE void U_EXPORT2 uset_removeAll(USet * set,const USet * removeSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828842"></a>

## uset_retain

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uset.h, строка 657 · prototype

```
U_STABLE void U_EXPORT2 uset_retain(USet * set,UChar32 start,UChar32 end)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828843"></a>

## uset_retainAll

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uset.h, строка 672 · prototype

```
U_STABLE void U_EXPORT2 uset_retainAll(USet * set,const USet * retain)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828844"></a>

## uset_compact

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uset.h, строка 683 · prototype

```
U_STABLE void U_EXPORT2 uset_compact(USet * set)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828845"></a>

## uset_complement

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uset.h, строка 694 · prototype

```
U_STABLE void U_EXPORT2 uset_complement(USet * set)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828846"></a>

## uset_complementAll

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uset.h, строка 708 · prototype

```
U_STABLE void U_EXPORT2 uset_complementAll(USet * set,const USet * complement)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828847"></a>

## uset_clear

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uset.h, строка 718 · prototype

```
U_STABLE void U_EXPORT2 uset_clear(USet * set)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828848"></a>

## uset_closeOver

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uset.h, строка 747 · prototype

```
U_STABLE void U_EXPORT2 uset_closeOver(USet * set,int32_t attributes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828849"></a>

## uset_removeAllStrings

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uset.h, строка 756 · prototype

```
U_STABLE void U_EXPORT2 uset_removeAllStrings(USet * set)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828850"></a>

## uset_isEmpty

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uset.h, строка 766 · prototype

```
U_STABLE UBool U_EXPORT2 uset_isEmpty(const USet * set)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828851"></a>

## uset_contains

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uset.h, строка 777 · prototype

```
U_STABLE UBool U_EXPORT2 uset_contains(const USet * set,UChar32 c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828852"></a>

## uset_containsRange

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uset.h, строка 789 · prototype

```
U_STABLE UBool U_EXPORT2 uset_containsRange(const USet * set,UChar32 start,UChar32 end)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828853"></a>

## uset_containsString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uset.h, строка 800 · prototype

```
U_STABLE UBool U_EXPORT2 uset_containsString(const USet * set,const UChar * str,int32_t strLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828854"></a>

## uset_indexOf

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uset.h, строка 813 · prototype

```
U_STABLE int32_t U_EXPORT2 uset_indexOf(const USet * set,UChar32 c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828855"></a>

## uset_charAt

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uset.h, строка 826 · prototype

```
U_STABLE UChar32 U_EXPORT2 uset_charAt(const USet * set,int32_t charIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828856"></a>

## uset_size

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uset.h, строка 837 · prototype

```
U_STABLE int32_t U_EXPORT2 uset_size(const USet * set)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828857"></a>

## uset_getItemCount

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uset.h, строка 848 · prototype

```
U_STABLE int32_t U_EXPORT2 uset_getItemCount(const USet * set)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828858"></a>

## uset_getItem

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uset.h, строка 869 · prototype

```
U_STABLE int32_t U_EXPORT2 uset_getItem(const USet * set,int32_t itemIndex,UChar32 * start,UChar32 * end,UChar * str,int32_t strCapacity,UErrorCode * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828859"></a>

## uset_containsAll

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uset.h, строка 883 · prototype

```
U_STABLE UBool U_EXPORT2 uset_containsAll(const USet * set1,const USet * set2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828860"></a>

## uset_containsAllCodePoints

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uset.h, строка 896 · prototype

```
U_STABLE UBool U_EXPORT2 uset_containsAllCodePoints(const USet * set,const UChar * str,int32_t strLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828861"></a>

## uset_containsNone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uset.h, строка 907 · prototype

```
U_STABLE UBool U_EXPORT2 uset_containsNone(const USet * set1,const USet * set2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828862"></a>

## uset_containsSome

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uset.h, строка 918 · prototype

```
U_STABLE UBool U_EXPORT2 uset_containsSome(const USet * set1,const USet * set2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828863"></a>

## uset_span

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uset.h, строка 940 · prototype

```
U_STABLE int32_t U_EXPORT2 uset_span(const USet * set,const UChar * s,int32_t length,USetSpanCondition spanCondition)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828864"></a>

## uset_spanBack

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uset.h, строка 961 · prototype

```
U_STABLE int32_t U_EXPORT2 uset_spanBack(const USet * set,const UChar * s,int32_t length,USetSpanCondition spanCondition)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828865"></a>

## uset_spanUTF8

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uset.h, строка 983 · prototype

```
U_STABLE int32_t U_EXPORT2 uset_spanUTF8(const USet * set,const char * s,int32_t length,USetSpanCondition spanCondition)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828866"></a>

## uset_spanBackUTF8

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uset.h, строка 1004 · prototype

```
U_STABLE int32_t U_EXPORT2 uset_spanBackUTF8(const USet * set,const char * s,int32_t length,USetSpanCondition spanCondition)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828867"></a>

## uset_equals

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uset.h, строка 1015 · prototype

```
U_STABLE UBool U_EXPORT2 uset_equals(const USet * set1,const USet * set2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828868"></a>

## uset_serialize

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uset.h, строка 1071 · prototype

```
U_STABLE int32_t U_EXPORT2 uset_serialize(const USet * set,uint16_t * dest,int32_t destCapacity,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828869"></a>

## uset_getSerializedSet

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uset.h, строка 1082 · prototype

```
U_STABLE UBool U_EXPORT2 uset_getSerializedSet(USerializedSet * fillSet,const uint16_t * src,int32_t srcLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828870"></a>

## uset_setSerializedToOne

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uset.h, строка 1092 · prototype

```
U_STABLE void U_EXPORT2 uset_setSerializedToOne(USerializedSet * fillSet,UChar32 c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828871"></a>

## uset_serializedContains

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uset.h, строка 1103 · prototype

```
U_STABLE UBool U_EXPORT2 uset_serializedContains(const USerializedSet * set,UChar32 c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828872"></a>

## uset_getSerializedRangeCount

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uset.h, строка 1115 · prototype

```
U_STABLE int32_t U_EXPORT2 uset_getSerializedRangeCount(const USerializedSet * set)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828873"></a>

## uset_getSerializedRange

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uset.h, строка 1131 · prototype

```
U_STABLE UBool U_EXPORT2 uset_getSerializedRange(const USerializedSet * set,int32_t rangeIndex,UChar32 * pStart,UChar32 * pEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828874"></a>

## UnicodeSetIterator::UnicodeSetIterator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/usetiter.h, строка 109 · prototype

```
UnicodeSetIterator::UnicodeSetIterator(const UnicodeSet & set)
```

Комментарий исходника

```
Create an iterator over the given set.  The iterator is valid
only so long as <tt>set</tt> is valid.
@param set set to iterate over
@stable ICU 2.4
```

<a id="sym-1828875"></a>

## UnicodeSetIterator::UnicodeSetIterator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/usetiter.h, строка 117 · prototype

```
UnicodeSetIterator::UnicodeSetIterator()
```

Комментарий исходника

```
Create an iterator over nothing.  <tt>next()</tt> and
<tt>nextRange()</tt> return false. This is a convenience
constructor allowing the target to be set later.
@stable ICU 2.4
```

<a id="sym-1828876"></a>

## UnicodeSetIterator::~UnicodeSetIterator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/usetiter.h, строка 123 · prototype

```
UnicodeSetIterator::~UnicodeSetIterator()
```

Комментарий исходника

```
Destructor.
@stable ICU 2.4
```

<a id="sym-1828877"></a>

## UnicodeSetIterator::isString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/usetiter.h, строка 140 · prototype

```
UBool UnicodeSetIterator::isString() const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828890)

Комментарий исходника

```
Returns true if the current element is a string.  If so, the
caller can retrieve it with <tt>getString()</tt>.  If this
method returns false, the current element is a code point or
code point range, depending on whether <tt>next()</tt> or
<tt>nextRange()</tt> was called.
Elements of types string and codepoint can both be retrieved
with the function <tt>getString()</tt>.
Elements of type codepoint can also be retrieved with
<tt>getCodepoint()</tt>.
For ranges, <tt>getCodepoint()</tt> returns the starting codepoint
of the range, and <tt>getCodepointEnd()</tt> returns the end
of the range.
@stable ICU 2.4
```

<a id="sym-1828878"></a>

## UnicodeSetIterator::getCodepoint

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/usetiter.h, строка 147 · prototype

```
UChar32 UnicodeSetIterator::getCodepoint() const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828891)

Комментарий исходника

```
Returns the current code point, if <tt>isString()</tt> returned
false.  Otherwise returns an undefined result.
@stable ICU 2.4
```

<a id="sym-1828879"></a>

## UnicodeSetIterator::getCodepointEnd

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/usetiter.h, строка 155 · prototype

```
UChar32 UnicodeSetIterator::getCodepointEnd() const
```

[Разбор связанной реализации](symbols-1829.md#sym-1828892)

Комментарий исходника

```
Returns the end of the current code point range, if
<tt>isString()</tt> returned false and <tt>nextRange()</tt> was
called.  Otherwise returns an undefined result.
@stable ICU 2.4
```

<a id="sym-1828880"></a>

## UnicodeSetIterator::getString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/usetiter.h, строка 168 · prototype

```
const UnicodeString & UnicodeSetIterator::getString()
```

Комментарий исходника

```
Returns the current string, if <tt>isString()</tt> returned
true.  If the current iteration item is a code point, a UnicodeString
containing that single code point is returned.

Ownership of the returned string remains with the iterator.
The string is guaranteed to remain valid only until the iterator is
  advanced to the next item, or until the iterator is deleted.

@stable ICU 2.4
```

<a id="sym-1828881"></a>

## UnicodeSetIterator::next

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/usetiter.h, строка 192 · prototype

```
UBool UnicodeSetIterator::next()
```

Комментарий исходника

```
Advances the iteration position to the next element in the set, 
which can be either a single code point or a string.  
If there are no more elements in the set, return false.

<p>
If <tt>isString() == TRUE</tt>, the value is a
string, otherwise the value is a
single code point.  Elements of either type can be retrieved
with the function <tt>getString()</tt>, while elements of
consisting of a single code point can be retrieved with
<tt>getCodepoint()</tt>

<p>The order of iteration is all code points in sorted order,
followed by all strings sorted order.    Do not mix
calls to <tt>next()</tt> and <tt>nextRange()</tt> without
calling <tt>reset()</tt> between them.  The results of doing so
are undefined.

@return true if there was another element in the set.
@stable ICU 2.4
```

<a id="sym-1828882"></a>

## UnicodeSetIterator::nextRange

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/usetiter.h, строка 213 · prototype

```
UBool UnicodeSetIterator::nextRange()
```

Комментарий исходника

```
Returns the next element in the set, either a code point range
or a string.  If there are no more elements in the set, return
false.  If <tt>isString() == TRUE</tt>, the value is a
string and can be accessed with <tt>getString()</tt>.  Otherwise the value is a
range of one or more code points from <tt>getCodepoint()</tt> to
<tt>getCodepointeEnd()</tt> inclusive.

<p>The order of iteration is all code points ranges in sorted
order, followed by all strings sorted order.  Ranges are
disjoint and non-contiguous.  The value returned from <tt>getString()</tt>
is undefined unless <tt>isString() == TRUE</tt>.  Do not mix calls to
<tt>next()</tt> and <tt>nextRange()</tt> without calling
<tt>reset()</tt> between them.  The results of doing so are
undefined.

@return true if there was another element in the set.
@stable ICU 2.4
```

<a id="sym-1828883"></a>

## UnicodeSetIterator::reset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/usetiter.h, строка 222 · prototype

```
void UnicodeSetIterator::reset(const UnicodeSet & set)
```

Комментарий исходника

```
Sets this iterator to visit the elements of the given set and
resets it to the start of that set.  The iterator is valid only
so long as <tt>set</tt> is valid.
@param set the set to iterate over.
@stable ICU 2.4
```

<a id="sym-1828884"></a>

## UnicodeSetIterator::reset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/usetiter.h, строка 228 · prototype

```
void UnicodeSetIterator::reset()
```

Комментарий исходника

```
Resets this iterator to the start of the set.
@stable ICU 2.4
```

<a id="sym-1828885"></a>

## UnicodeSetIterator::getStaticClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/usetiter.h, строка 235 · prototype

```
UClassID U_EXPORT2 UnicodeSetIterator::getStaticClassID()
```

Комментарий исходника

```
ICU "poor man's RTTI", returns a UClassID for this class.

@stable ICU 2.4
```

<a id="sym-1828886"></a>

## UnicodeSetIterator::getDynamicClassID

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/usetiter.h, строка 242 · prototype

```
UClassID UnicodeSetIterator::getDynamicClassID() const
```

Комментарий исходника

```
ICU "poor man's RTTI", returns a UClassID for the actual class.

@stable ICU 2.4
```

<a id="sym-1828887"></a>

## UnicodeSetIterator::UnicodeSetIterator

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/usetiter.h, строка 291 · prototype

```
UnicodeSetIterator::UnicodeSetIterator(const UnicodeSetIterator &)
```

Комментарий исходника

```
Copy constructor. Disallowed.
@stable ICU 2.4
```

<a id="sym-1828888"></a>

## UnicodeSetIterator::operator =

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/usetiter.h, строка 296 · prototype

```
UnicodeSetIterator & UnicodeSetIterator::operator =(const UnicodeSetIterator &)
```

Комментарий исходника

```
Assignment operator. Disallowed.
@stable ICU 2.4
```

<a id="sym-1828889"></a>

## UnicodeSetIterator::loadRange

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/usetiter.h, строка 301 · prototype

```
void UnicodeSetIterator::loadRange(int32_t range)
```

Комментарий исходника

```
Load range
@stable ICU 2.4
```

<a id="sym-1828890"></a>

## UnicodeSetIterator::isString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/usetiter.h, строка 305 · function

```
UBool UnicodeSetIterator::isString() const
```

AST · строки 305–307

```
306 Возвращает codepoint == (UChar32)IS_STRING
```

<a id="sym-1828891"></a>

## UnicodeSetIterator::getCodepoint

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/usetiter.h, строка 309 · function

```
UChar32 UnicodeSetIterator::getCodepoint() const
```

AST · строки 309–311

```
310 Возвращает codepoint
```

<a id="sym-1828892"></a>

## UnicodeSetIterator::getCodepointEnd

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/usetiter.h, строка 313 · function

```
UChar32 UnicodeSetIterator::getCodepointEnd() const
```

AST · строки 313–315

```
314 Возвращает codepointEnd
```

<a id="sym-1828893"></a>

## u_shapeArabic

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ushape.h, строка 102 · prototype

```
U_STABLE int32_t U_EXPORT2 u_shapeArabic(const UChar * source,int32_t sourceLength,UChar * dest,int32_t destSize,uint32_t options,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828894"></a>

## uspoof_open

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uspoof.h, строка 605 · prototype

```
U_STABLE USpoofChecker * U_EXPORT2 uspoof_open(UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828895"></a>

## uspoof_openFromSerialized

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uspoof.h, строка 630 · prototype

```
U_STABLE USpoofChecker * U_EXPORT2 uspoof_openFromSerialized(const void * data,int32_t length,int32_t * pActualLength,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828896"></a>

## uspoof_openFromSource

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uspoof.h, строка 664 · prototype

```
U_STABLE USpoofChecker * U_EXPORT2 uspoof_openFromSource(const char * confusables,int32_t confusablesLen,const char * confusablesWholeScript,int32_t confusablesWholeScriptLen,int32_t * errType,UParseError * pe,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828897"></a>

## uspoof_close

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uspoof.h, строка 675 · prototype

```
U_STABLE void U_EXPORT2 uspoof_close(USpoofChecker * sc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828898"></a>

## U_DEFINE_LOCAL_OPEN_POINTER

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uspoof.h, строка 690 · prototype

```
U_NAMESPACE_BEGIN U_DEFINE_LOCAL_OPEN_POINTER(LocalUSpoofCheckerPointer,USpoofChecker,uspoof_close)
```

[Одноимённые определения макроса](macros.md#macro-2015)

Комментарий исходника

```
\class LocalUSpoofCheckerPointer
"Smart pointer" class, closes a USpoofChecker via uspoof_close().
For most methods see the LocalPointerBase base class.

@see LocalPointerBase
@see LocalPointer
@stable ICU 4.4
```

<a id="sym-1828899"></a>

## uspoof_clone

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uspoof.h, строка 706 · prototype

```
U_NAMESPACE_END U_STABLE USpoofChecker * U_EXPORT2 uspoof_clone(const USpoofChecker * sc,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828900"></a>

## uspoof_setChecks

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uspoof.h, строка 747 · prototype

```
U_STABLE void U_EXPORT2 uspoof_setChecks(USpoofChecker * sc,int32_t checks,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828901"></a>

## uspoof_getChecks

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uspoof.h, строка 761 · prototype

```
U_STABLE int32_t U_EXPORT2 uspoof_getChecks(const USpoofChecker * sc,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828902"></a>

## uspoof_setRestrictionLevel

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uspoof.h, строка 775 · prototype

```
U_STABLE void U_EXPORT2 uspoof_setRestrictionLevel(USpoofChecker * sc,URestrictionLevel restrictionLevel)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828903"></a>

## uspoof_getRestrictionLevel

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uspoof.h, строка 786 · prototype

```
U_STABLE URestrictionLevel U_EXPORT2 uspoof_getRestrictionLevel(const USpoofChecker * sc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828904"></a>

## uspoof_setAllowedLocales

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uspoof.h, строка 831 · prototype

```
U_STABLE void U_EXPORT2 uspoof_setAllowedLocales(USpoofChecker * sc,const char * localesList,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828905"></a>

## uspoof_getAllowedLocales

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uspoof.h, строка 855 · prototype

```
U_STABLE const char * U_EXPORT2 uspoof_getAllowedLocales(USpoofChecker * sc,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828906"></a>

## uspoof_setAllowedChars

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uspoof.h, строка 877 · prototype

```
U_STABLE void U_EXPORT2 uspoof_setAllowedChars(USpoofChecker * sc,const USet * chars,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828907"></a>

## uspoof_getAllowedChars

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uspoof.h, строка 901 · prototype

```
U_STABLE const USet * U_EXPORT2 uspoof_getAllowedChars(const USpoofChecker * sc,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828908"></a>

## uspoof_setAllowedUnicodeSet

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uspoof.h, строка 924 · prototype

```
U_STABLE void U_EXPORT2 uspoof_setAllowedUnicodeSet(USpoofChecker * sc,const icu::UnicodeSet * chars,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828909"></a>

## uspoof_getAllowedUnicodeSet

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uspoof.h, строка 948 · prototype

```
U_STABLE const icu::UnicodeSet * U_EXPORT2 uspoof_getAllowedUnicodeSet(const USpoofChecker * sc,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828910"></a>

## uspoof_check

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uspoof.h, строка 985 · prototype

```
U_STABLE int32_t U_EXPORT2 uspoof_check(const USpoofChecker * sc,const UChar * id,int32_t length,int32_t * position,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828911"></a>

## uspoof_checkUTF8

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uspoof.h, строка 1024 · prototype

```
U_STABLE int32_t U_EXPORT2 uspoof_checkUTF8(const USpoofChecker * sc,const char * id,int32_t length,int32_t * position,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828912"></a>

## uspoof_checkUnicodeString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uspoof.h, строка 1060 · prototype

```
U_STABLE int32_t U_EXPORT2 uspoof_checkUnicodeString(const USpoofChecker * sc,const icu::UnicodeString & id,int32_t * position,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828913"></a>

## uspoof_check2

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uspoof.h, строка 1096 · prototype

```
U_STABLE int32_t U_EXPORT2 uspoof_check2(const USpoofChecker * sc,const UChar * id,int32_t length,USpoofCheckResult * checkResult,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828914"></a>

## uspoof_check2UTF8

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uspoof.h, строка 1133 · prototype

```
U_STABLE int32_t U_EXPORT2 uspoof_check2UTF8(const USpoofChecker * sc,const char * id,int32_t length,USpoofCheckResult * checkResult,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828915"></a>

## uspoof_check2UnicodeString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uspoof.h, строка 1165 · prototype

```
U_STABLE int32_t U_EXPORT2 uspoof_check2UnicodeString(const USpoofChecker * sc,const icu::UnicodeString & id,USpoofCheckResult * checkResult,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828916"></a>

## uspoof_openCheckResult

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uspoof.h, строка 1190 · prototype

```
U_STABLE USpoofCheckResult * U_EXPORT2 uspoof_openCheckResult(UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828917"></a>

## uspoof_closeCheckResult

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uspoof.h, строка 1200 · prototype

```
U_STABLE void U_EXPORT2 uspoof_closeCheckResult(USpoofCheckResult * checkResult)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828918"></a>

## U_DEFINE_LOCAL_OPEN_POINTER

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uspoof.h, строка 1221 · prototype

```
U_NAMESPACE_BEGIN U_DEFINE_LOCAL_OPEN_POINTER(LocalUSpoofCheckResultPointer,USpoofCheckResult,uspoof_closeCheckResult)
```

[Одноимённые определения макроса](macros.md#macro-2015)

Комментарий исходника

```
\cond
Note: Doxygen is giving a bogus warning on this U_DEFINE_LOCAL_OPEN_POINTER.
      For now, suppress with a Doxygen cond
```

<a id="sym-1828919"></a>

## uspoof_getCheckResultChecks

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uspoof.h, строка 1243 · prototype

```
U_NAMESPACE_END U_STABLE int32_t U_EXPORT2 uspoof_getCheckResultChecks(const USpoofCheckResult * checkResult,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828920"></a>

## uspoof_getCheckResultRestrictionLevel

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uspoof.h, строка 1256 · prototype

```
U_STABLE URestrictionLevel U_EXPORT2 uspoof_getCheckResultRestrictionLevel(const USpoofCheckResult * checkResult,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828921"></a>

## uspoof_getCheckResultNumerics

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uspoof.h, строка 1270 · prototype

```
U_STABLE const USet * U_EXPORT2 uspoof_getCheckResultNumerics(const USpoofCheckResult * checkResult,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828922"></a>

## uspoof_areConfusable

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uspoof.h, строка 1317 · prototype

```
U_STABLE int32_t U_EXPORT2 uspoof_areConfusable(const USpoofChecker * sc,const UChar * id1,int32_t length1,const UChar * id2,int32_t length2,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828923"></a>

## uspoof_areConfusableUTF8

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uspoof.h, строка 1350 · prototype

```
U_STABLE int32_t U_EXPORT2 uspoof_areConfusableUTF8(const USpoofChecker * sc,const char * id1,int32_t length1,const char * id2,int32_t length2,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828924"></a>

## uspoof_areConfusableUnicodeString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uspoof.h, строка 1381 · prototype

```
U_STABLE int32_t U_EXPORT2 uspoof_areConfusableUnicodeString(const USpoofChecker * sc,const icu::UnicodeString & s1,const icu::UnicodeString & s2,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828925"></a>

## uspoof_getSkeleton

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uspoof.h, строка 1420 · prototype

```
U_STABLE int32_t U_EXPORT2 uspoof_getSkeleton(const USpoofChecker * sc,uint32_t type,const UChar * id,int32_t length,UChar * dest,int32_t destCapacity,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828926"></a>

## uspoof_getSkeletonUTF8

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uspoof.h, строка 1460 · prototype

```
U_STABLE int32_t U_EXPORT2 uspoof_getSkeletonUTF8(const USpoofChecker * sc,uint32_t type,const char * id,int32_t length,char * dest,int32_t destCapacity,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828927"></a>

## uspoof_getSkeletonUnicodeString

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uspoof.h, строка 1491 · prototype

```
U_I18N_API icu::UnicodeString & U_EXPORT2 uspoof_getSkeletonUnicodeString(const USpoofChecker * sc,uint32_t type,const icu::UnicodeString & id,icu::UnicodeString & dest,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828928"></a>

## uspoof_getInclusionSet

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uspoof.h, строка 1511 · prototype

```
U_STABLE const USet * U_EXPORT2 uspoof_getInclusionSet(UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828929"></a>

## uspoof_getRecommendedSet

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uspoof.h, строка 1526 · prototype

```
U_STABLE const USet * U_EXPORT2 uspoof_getRecommendedSet(UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828930"></a>

## uspoof_getInclusionUnicodeSet

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uspoof.h, строка 1543 · prototype

```
U_STABLE const icu::UnicodeSet * U_EXPORT2 uspoof_getInclusionUnicodeSet(UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828931"></a>

## uspoof_getRecommendedUnicodeSet

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uspoof.h, строка 1558 · prototype

```
U_STABLE const icu::UnicodeSet * U_EXPORT2 uspoof_getRecommendedUnicodeSet(UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828932"></a>

## uspoof_serialize

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/uspoof.h, строка 1585 · prototype

```
U_STABLE int32_t U_EXPORT2 uspoof_serialize(USpoofChecker * sc,void * data,int32_t capacity,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828933"></a>

## usprep_open

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/usprep.h, строка 185 · prototype

```
U_STABLE UStringPrepProfile * U_EXPORT2 usprep_open(const char * path,const char * fileName,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828934"></a>

## usprep_openByType

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/usprep.h, строка 201 · prototype

```
U_STABLE UStringPrepProfile * U_EXPORT2 usprep_openByType(UStringPrepProfileType type,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828935"></a>

## usprep_close

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/usprep.h, строка 210 · prototype

```
U_STABLE void U_EXPORT2 usprep_close(UStringPrepProfile * profile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828936"></a>

## U_DEFINE_LOCAL_OPEN_POINTER

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/usprep.h, строка 225 · prototype

```
U_NAMESPACE_BEGIN U_DEFINE_LOCAL_OPEN_POINTER(LocalUStringPrepProfilePointer,UStringPrepProfile,usprep_close)
```

[Одноимённые определения макроса](macros.md#macro-2015)

Комментарий исходника

```
\class LocalUStringPrepProfilePointer
"Smart pointer" class, closes a UStringPrepProfile via usprep_close().
For most methods see the LocalPointerBase base class.

@see LocalPointerBase
@see LocalPointer
@stable ICU 4.4
```

<a id="sym-1828937"></a>

## usprep_prepare

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/usprep.h, строка 261 · prototype

```
U_NAMESPACE_END U_STABLE int32_t U_EXPORT2 usprep_prepare(const UStringPrepProfile * prep,const UChar * src,int32_t srcLength,UChar * dest,int32_t destCapacity,int32_t options,UParseError * parseError,UErrorCode * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828938"></a>

## u_strlen

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 93 · prototype

```
U_STABLE int32_t U_EXPORT2 u_strlen(const UChar * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828939"></a>

## u_countChar32

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 110 · prototype

```
U_STABLE int32_t U_EXPORT2 u_countChar32(const UChar * s,int32_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828940"></a>

## u_strHasMoreChar32Than

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 131 · prototype

```
U_STABLE UBool U_EXPORT2 u_strHasMoreChar32Than(const UChar * s,int32_t length,int32_t number)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828941"></a>

## u_strcat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 144 · prototype

```
U_STABLE UChar * U_EXPORT2 u_strcat(UChar * dst,const UChar * src)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828942"></a>

## u_strncat

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 162 · prototype

```
U_STABLE UChar * U_EXPORT2 u_strncat(UChar * dst,const UChar * src,int32_t n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828943"></a>

## u_strstr

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 187 · prototype

```
U_STABLE UChar * U_EXPORT2 u_strstr(const UChar * s,const UChar * substring)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828944"></a>

## u_strFindFirst

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 211 · prototype

```
U_STABLE UChar * U_EXPORT2 u_strFindFirst(const UChar * s,int32_t length,const UChar * substring,int32_t subLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828945"></a>

## u_strchr

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 231 · prototype

```
U_STABLE UChar * U_EXPORT2 u_strchr(const UChar * s,UChar c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828946"></a>

## u_strchr32

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 251 · prototype

```
U_STABLE UChar * U_EXPORT2 u_strchr32(const UChar * s,UChar32 c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828947"></a>

## u_strrstr

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 274 · prototype

```
U_STABLE UChar * U_EXPORT2 u_strrstr(const UChar * s,const UChar * substring)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828948"></a>

## u_strFindLast

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 298 · prototype

```
U_STABLE UChar * U_EXPORT2 u_strFindLast(const UChar * s,int32_t length,const UChar * substring,int32_t subLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828949"></a>

## u_strrchr

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 318 · prototype

```
U_STABLE UChar * U_EXPORT2 u_strrchr(const UChar * s,UChar c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828950"></a>

## u_strrchr32

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 338 · prototype

```
U_STABLE UChar * U_EXPORT2 u_strrchr32(const UChar * s,UChar32 c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828951"></a>

## u_strpbrk

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 353 · prototype

```
U_STABLE UChar * U_EXPORT2 u_strpbrk(const UChar * string,const UChar * matchSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828952"></a>

## u_strcspn

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 369 · prototype

```
U_STABLE int32_t U_EXPORT2 u_strcspn(const UChar * string,const UChar * matchSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828953"></a>

## u_strspn

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 385 · prototype

```
U_STABLE int32_t U_EXPORT2 u_strspn(const UChar * string,const UChar * matchSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828954"></a>

## u_strtok_r

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 413 · prototype

```
U_STABLE UChar * U_EXPORT2 u_strtok_r(UChar * src,const UChar * delim,UChar ** saveState)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828955"></a>

## u_strcmp

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 428 · prototype

```
U_STABLE int32_t U_EXPORT2 u_strcmp(const UChar * s1,const UChar * s2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828956"></a>

## u_strcmpCodePointOrder

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 443 · prototype

```
U_STABLE int32_t U_EXPORT2 u_strcmpCodePointOrder(const UChar * s1,const UChar * s2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828957"></a>

## u_strCompare

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 473 · prototype

```
U_STABLE int32_t U_EXPORT2 u_strCompare(const UChar * s1,int32_t length1,const UChar * s2,int32_t length2,UBool codePointOrder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828958"></a>

## u_strCompareIter

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 498 · prototype

```
U_STABLE int32_t U_EXPORT2 u_strCompareIter(UCharIterator * iter1,UCharIterator * iter2,UBool codePointOrder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828959"></a>

## u_strCaseCompare

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 541 · prototype

```
U_STABLE int32_t U_EXPORT2 u_strCaseCompare(const UChar * s1,int32_t length1,const UChar * s2,int32_t length2,uint32_t options,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828960"></a>

## u_strncmp

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 559 · prototype

```
U_STABLE int32_t U_EXPORT2 u_strncmp(const UChar * ucs1,const UChar * ucs2,int32_t n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828961"></a>

## u_strncmpCodePointOrder

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 577 · prototype

```
U_STABLE int32_t U_EXPORT2 u_strncmpCodePointOrder(const UChar * s1,const UChar * s2,int32_t n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828962"></a>

## u_strcasecmp

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 599 · prototype

```
U_STABLE int32_t U_EXPORT2 u_strcasecmp(const UChar * s1,const UChar * s2,uint32_t options)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828963"></a>

## u_strncasecmp

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 623 · prototype

```
U_STABLE int32_t U_EXPORT2 u_strncasecmp(const UChar * s1,const UChar * s2,int32_t n,uint32_t options)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828964"></a>

## u_memcasecmp

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 647 · prototype

```
U_STABLE int32_t U_EXPORT2 u_memcasecmp(const UChar * s1,const UChar * s2,int32_t length,uint32_t options)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828965"></a>

## u_strcpy

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 658 · prototype

```
U_STABLE UChar * U_EXPORT2 u_strcpy(UChar * dst,const UChar * src)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828966"></a>

## u_strncpy

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 673 · prototype

```
U_STABLE UChar * U_EXPORT2 u_strncpy(UChar * dst,const UChar * src,int32_t n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828967"></a>

## u_uastrcpy

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 689 · prototype

```
U_STABLE UChar * U_EXPORT2 u_uastrcpy(UChar * dst,const char * src)
```

Комментарий исходника

```
Copy a byte string encoded in the default codepage to a ustring.
Adds a null terminator.
Performs a host byte to UChar conversion

@param dst The destination string.
@param src The source string.
@return A pointer to <code>dst</code>.
@stable ICU 2.0
```

<a id="sym-1828968"></a>

## u_uastrncpy

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 704 · prototype

```
U_STABLE UChar * U_EXPORT2 u_uastrncpy(UChar * dst,const char * src,int32_t n)
```

Комментарий исходника

```
Copy a byte string encoded in the default codepage to a ustring.
Copies at most <code>n</code> characters.  The result will be null terminated
if the length of <code>src</code> is less than <code>n</code>.
Performs a host byte to UChar conversion

@param dst The destination string.
@param src The source string.
@param n The maximum number of characters to copy.
@return A pointer to <code>dst</code>.
@stable ICU 2.0
```

<a id="sym-1828969"></a>

## u_austrcpy

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 718 · prototype

```
U_STABLE char * U_EXPORT2 u_austrcpy(char * dst,const UChar * src)
```

Комментарий исходника

```
Copy ustring to a byte string encoded in the default codepage.
Adds a null terminator.
Performs a UChar to host byte conversion

@param dst The destination string.
@param src The source string.
@return A pointer to <code>dst</code>.
@stable ICU 2.0
```

<a id="sym-1828970"></a>

## u_austrncpy

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 733 · prototype

```
U_STABLE char * U_EXPORT2 u_austrncpy(char * dst,const UChar * src,int32_t n)
```

Комментарий исходника

```
Copy ustring to a byte string encoded in the default codepage.
Copies at most <code>n</code> characters.  The result will be null terminated
if the length of <code>src</code> is less than <code>n</code>.
Performs a UChar to host byte conversion

@param dst The destination string.
@param src The source string.
@param n The maximum number of characters to copy.
@return A pointer to <code>dst</code>.
@stable ICU 2.0
```

<a id="sym-1828971"></a>

## u_memcpy

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 748 · prototype

```
U_STABLE UChar * U_EXPORT2 u_memcpy(UChar * dest,const UChar * src,int32_t count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828972"></a>

## u_memmove

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 759 · prototype

```
U_STABLE UChar * U_EXPORT2 u_memmove(UChar * dest,const UChar * src,int32_t count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828973"></a>

## u_memset

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 771 · prototype

```
U_STABLE UChar * U_EXPORT2 u_memset(UChar * dest,UChar c,int32_t count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828974"></a>

## u_memcmp

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 785 · prototype

```
U_STABLE int32_t U_EXPORT2 u_memcmp(const UChar * buf1,const UChar * buf2,int32_t count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828975"></a>

## u_memcmpCodePointOrder

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 801 · prototype

```
U_STABLE int32_t U_EXPORT2 u_memcmpCodePointOrder(const UChar * s1,const UChar * s2,int32_t count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828976"></a>

## u_memchr

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 821 · prototype

```
U_STABLE UChar * U_EXPORT2 u_memchr(const UChar * s,UChar c,int32_t count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828977"></a>

## u_memchr32

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 841 · prototype

```
U_STABLE UChar * U_EXPORT2 u_memchr32(const UChar * s,UChar32 c,int32_t count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828978"></a>

## u_memrchr

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 861 · prototype

```
U_STABLE UChar * U_EXPORT2 u_memrchr(const UChar * s,UChar c,int32_t count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828979"></a>

## u_memrchr32

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 881 · prototype

```
U_STABLE UChar * U_EXPORT2 u_memrchr32(const UChar * s,UChar32 c,int32_t count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828980"></a>

## u_unescape

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 996 · prototype

```
U_STABLE int32_t U_EXPORT2 u_unescape(const char * src,UChar * dest,int32_t destCapacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828981"></a>

## u_unescapeAt

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 1044 · prototype

```
U_CDECL_END U_STABLE UChar32 U_EXPORT2 u_unescapeAt(UNESCAPE_CHAR_AT charAt,int32_t * offset,int32_t length,void * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828982"></a>

## u_strToUpper

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 1070 · prototype

```
U_STABLE int32_t U_EXPORT2 u_strToUpper(UChar * dest,int32_t destCapacity,const UChar * src,int32_t srcLength,const char * locale,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828983"></a>

## u_strToLower

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 1096 · prototype

```
U_STABLE int32_t U_EXPORT2 u_strToLower(UChar * dest,int32_t destCapacity,const UChar * src,int32_t srcLength,const char * locale,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828984"></a>

## u_strToTitle

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 1142 · prototype

```
U_STABLE int32_t U_EXPORT2 u_strToTitle(UChar * dest,int32_t destCapacity,const UChar * src,int32_t srcLength,UBreakIterator * titleIter,const char * locale,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828985"></a>

## u_strFoldCase

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 1175 · prototype

```
U_STABLE int32_t U_EXPORT2 u_strFoldCase(UChar * dest,int32_t destCapacity,const UChar * src,int32_t srcLength,uint32_t options,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828986"></a>

## u_strToWCS

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 1204 · prototype

```
U_STABLE wchar_t * U_EXPORT2 u_strToWCS(wchar_t * dest,int32_t destCapacity,int32_t * pDestLength,const UChar * src,int32_t srcLength,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828987"></a>

## u_strFromWCS

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 1233 · prototype

```
U_STABLE UChar * U_EXPORT2 u_strFromWCS(UChar * dest,int32_t destCapacity,int32_t * pDestLength,const wchar_t * src,int32_t srcLength,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828988"></a>

## u_strToUTF8

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 1264 · prototype

```
U_STABLE char * U_EXPORT2 u_strToUTF8(char * dest,int32_t destCapacity,int32_t * pDestLength,const UChar * src,int32_t srcLength,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828989"></a>

## u_strFromUTF8

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 1294 · prototype

```
U_STABLE UChar * U_EXPORT2 u_strFromUTF8(UChar * dest,int32_t destCapacity,int32_t * pDestLength,const char * src,int32_t srcLength,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828990"></a>

## u_strToUTF8WithSub

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 1337 · prototype

```
U_STABLE char * U_EXPORT2 u_strToUTF8WithSub(char * dest,int32_t destCapacity,int32_t * pDestLength,const UChar * src,int32_t srcLength,UChar32 subchar,int32_t * pNumSubstitutions,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828991"></a>

## u_strFromUTF8WithSub

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 1382 · prototype

```
U_STABLE UChar * U_EXPORT2 u_strFromUTF8WithSub(UChar * dest,int32_t destCapacity,int32_t * pDestLength,const char * src,int32_t srcLength,UChar32 subchar,int32_t * pNumSubstitutions,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828992"></a>

## u_strFromUTF8Lenient

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 1442 · prototype

```
U_STABLE UChar * U_EXPORT2 u_strFromUTF8Lenient(UChar * dest,int32_t destCapacity,int32_t * pDestLength,const char * src,int32_t srcLength,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828993"></a>

## u_strToUTF32

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 1472 · prototype

```
U_STABLE UChar32 * U_EXPORT2 u_strToUTF32(UChar32 * dest,int32_t destCapacity,int32_t * pDestLength,const UChar * src,int32_t srcLength,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828994"></a>

## u_strFromUTF32

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 1502 · prototype

```
U_STABLE UChar * U_EXPORT2 u_strFromUTF32(UChar * dest,int32_t destCapacity,int32_t * pDestLength,const UChar32 * src,int32_t srcLength,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828995"></a>

## u_strToUTF32WithSub

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 1545 · prototype

```
U_STABLE UChar32 * U_EXPORT2 u_strToUTF32WithSub(UChar32 * dest,int32_t destCapacity,int32_t * pDestLength,const UChar * src,int32_t srcLength,UChar32 subchar,int32_t * pNumSubstitutions,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828996"></a>

## u_strFromUTF32WithSub

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 1589 · prototype

```
U_STABLE UChar * U_EXPORT2 u_strFromUTF32WithSub(UChar * dest,int32_t destCapacity,int32_t * pDestLength,const UChar32 * src,int32_t srcLength,UChar32 subchar,int32_t * pNumSubstitutions,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828997"></a>

## u_strToJavaModifiedUTF8

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 1630 · prototype

```
U_STABLE char * U_EXPORT2 u_strToJavaModifiedUTF8(char * dest,int32_t destCapacity,int32_t * pDestLength,const UChar * src,int32_t srcLength,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828998"></a>

## u_strFromJavaModifiedUTF8WithSub

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/ustring.h, строка 1680 · prototype

```
U_STABLE UChar * U_EXPORT2 u_strFromJavaModifiedUTF8WithSub(UChar * dest,int32_t destCapacity,int32_t * pDestLength,const char * src,int32_t srcLength,UChar32 subchar,int32_t * pNumSubstitutions,UErrorCode * pErrorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1828999"></a>

## utext_close

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/utext.h, строка 184 · prototype

```
U_STABLE UText * U_EXPORT2 utext_close(UText * ut)
```

Реализация для этой записи пока не установлена.

<a id="sym-1829000"></a>

## U_DEFINE_LOCAL_OPEN_POINTER

Source/ThirdParty/ICU/icu4c-64_1/include/unicode/utext.h, строка 199 · prototype

```
U_NAMESPACE_BEGIN U_DEFINE_LOCAL_OPEN_POINTER(LocalUTextPointer,UText,utext_close)
```

[Одноимённые определения макроса](macros.md#macro-2015)

Комментарий исходника

```
\class LocalUTextPointer
"Smart pointer" class, closes a UText via utext_close().
For most methods see the LocalPointerBase base class.

@see LocalPointerBase
@see LocalPointer
@stable ICU 4.4
```

