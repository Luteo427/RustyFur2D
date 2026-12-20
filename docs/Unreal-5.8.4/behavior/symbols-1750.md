# Записи 1749001–1750000

[По модулям](README.md) · [Предыдущий том](symbols-1749.md) · [Следующий том](symbols-1751.md)

<a id="sym-1749001"></a>

## boost::spirit::chset::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset.hpp, строка 74 · prototype

```
void boost::spirit::chset::clear(range<CharT> const & arg_)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749155)

<a id="sym-1749002"></a>

## boost::spirit::chset::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset.hpp, строка 75 · prototype

```
void boost::spirit::chset::clear(negated_char_parser<range<CharT>> const & arg_)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749156)

<a id="sym-1749003"></a>

## boost::spirit::chset::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset.hpp, строка 76 · prototype

```
bool boost::spirit::chset::test(CharT ch) const
```

[Разбор связанной реализации](symbols-1750.md#sym-1749157)

<a id="sym-1749004"></a>

## boost::spirit::chset::inverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset.hpp, строка 77 · prototype

```
chset & boost::spirit::chset::inverse()
```

Реализация для этой записи пока не установлена.

<a id="sym-1749005"></a>

## boost::spirit::chset::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset.hpp, строка 78 · prototype

```
void boost::spirit::chset::swap(chset & x)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749159)

<a id="sym-1749006"></a>

## boost::spirit::chset::operator |=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset.hpp, строка 80 · prototype

```
chset & boost::spirit::chset::operator |=(chset const & x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1749007"></a>

## boost::spirit::chset::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset.hpp, строка 81 · prototype

```
chset & boost::spirit::chset::operator &=(chset const & x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1749008"></a>

## boost::spirit::chset::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset.hpp, строка 82 · prototype

```
chset & boost::spirit::chset::operator -=(chset const & x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1749009"></a>

## boost::spirit::chset::operator ^=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset.hpp, строка 83 · prototype

```
chset & boost::spirit::chset::operator ^=(chset const & x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1749010"></a>

## boost::spirit::chset_p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset.hpp, строка 97 · function

```
chset<CharT> boost::spirit::chset_p(chlit<CharT> const & arg_)
```

AST · строки 97–98

```
98 Возвращает chset<CharT>(arg_)
```

<a id="sym-1749011"></a>

## boost::spirit::chset_p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset.hpp, строка 103 · function

```
chset<CharT> boost::spirit::chset_p(range<CharT> const & arg_)
```

AST · строки 103–104

```
104 Возвращает chset<CharT>(arg_)
```

<a id="sym-1749012"></a>

## boost::spirit::chset_p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset.hpp, строка 108 · function

```
chset<CharT> boost::spirit::chset_p(negated_char_parser<chlit<CharT>> const & arg_)
```

AST · строки 108–109

```
109 Возвращает chset<CharT>(arg_)
```

<a id="sym-1749013"></a>

## boost::spirit::chset_p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset.hpp, строка 113 · function

```
chset<CharT> boost::spirit::chset_p(negated_char_parser<range<CharT>> const & arg_)
```

AST · строки 113–114

```
114 Возвращает chset<CharT>(arg_)
```

<a id="sym-1749014"></a>

## boost::spirit::chset_p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset.hpp, строка 118 · function

```
chset<char> boost::spirit::chset_p(char const * init)
```

AST · строки 118–119

```
119 Возвращает chset<char>(init)
```

<a id="sym-1749015"></a>

## boost::spirit::chset_p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset.hpp, строка 123 · function

```
chset<wchar_t> boost::spirit::chset_p(wchar_t const * init)
```

AST · строки 123–124

```
124 Возвращает chset<wchar_t>(init)
```

<a id="sym-1749016"></a>

## boost::spirit::chset_p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset.hpp, строка 128 · function

```
chset<char> boost::spirit::chset_p(char ch)
```

AST · строки 128–129

```
129 Возвращает chset<char>(ch)
```

<a id="sym-1749017"></a>

## boost::spirit::chset_p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset.hpp, строка 133 · function

```
chset<wchar_t> boost::spirit::chset_p(wchar_t ch)
```

AST · строки 133–134

```
134 Возвращает chset<wchar_t>(ch)
```

<a id="sym-1749018"></a>

## boost::spirit::chset_p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset.hpp, строка 138 · function

```
chset<int> boost::spirit::chset_p(int ch)
```

AST · строки 138–139

```
139 Возвращает chset<int>(ch)
```

<a id="sym-1749019"></a>

## boost::spirit::chset_p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset.hpp, строка 143 · function

```
chset<unsigned int> boost::spirit::chset_p(unsigned int ch)
```

AST · строки 143–144

```
144 Возвращает chset<unsigned int>(ch)
```

<a id="sym-1749020"></a>

## boost::spirit::chset_p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset.hpp, строка 148 · function

```
chset<short> boost::spirit::chset_p(short ch)
```

AST · строки 148–149

```
149 Возвращает chset<short>(ch)
```

<a id="sym-1749021"></a>

## boost::spirit::chset_p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset.hpp, строка 154 · function

```
chset<unsigned short> boost::spirit::chset_p(unsigned short ch)
```

AST · строки 154–155

```
155 Возвращает chset<unsigned short>(ch)
```

<a id="sym-1749022"></a>

## boost::spirit::chset_p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset.hpp, строка 159 · function

```
chset<long> boost::spirit::chset_p(long ch)
```

AST · строки 159–160

```
160 Возвращает chset<long>(ch)
```

<a id="sym-1749023"></a>

## boost::spirit::chset_p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset.hpp, строка 164 · function

```
chset<unsigned long> boost::spirit::chset_p(unsigned long ch)
```

AST · строки 164–165

```
165 Возвращает chset<unsigned long>(ch)
```

<a id="sym-1749024"></a>

## boost::spirit::chset_p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset.hpp, строка 170 · function

```
chset<::boost::long_long_type> boost::spirit::chset_p(::boost::long_long_type ch)
```

AST · строки 170–171

```
171 Возвращает chset< ::boost::long_long_type>(ch)
```

<a id="sym-1749025"></a>

## boost::spirit::chset_p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset.hpp, строка 175 · function

```
chset<::boost::ulong_long_type> boost::spirit::chset_p(::boost::ulong_long_type ch)
```

AST · строки 175–176

```
176 Возвращает chset< ::boost::ulong_long_type>(ch)
```

<a id="sym-1749026"></a>

## boost::spirit::operator ~

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 36 · prototype

```
BOOST_SPIRIT_CLASSIC_NAMESPACE_BEGIN chset<CharT> boost::spirit::operator ~(chset<CharT> const & a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1749027"></a>

## boost::spirit::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 41 · prototype

```
chset<CharT> boost::spirit::operator |(chset<CharT> const & a,chset<CharT> const & b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1749028"></a>

## boost::spirit::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 46 · prototype

```
chset<CharT> boost::spirit::operator &(chset<CharT> const & a,chset<CharT> const & b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749254)

<a id="sym-1749029"></a>

## boost::spirit::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 51 · prototype

```
chset<CharT> boost::spirit::operator -(chset<CharT> const & a,chset<CharT> const & b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749252)

<a id="sym-1749030"></a>

## boost::spirit::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 56 · prototype

```
chset<CharT> boost::spirit::operator ^(chset<CharT> const & a,chset<CharT> const & b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749255)

<a id="sym-1749031"></a>

## boost::spirit::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 69 · prototype

```
chset<CharT> boost::spirit::operator |(chset<CharT> const & a,range<CharT> const & b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749256)

<a id="sym-1749032"></a>

## boost::spirit::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 74 · prototype

```
chset<CharT> boost::spirit::operator &(chset<CharT> const & a,range<CharT> const & b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749257)

<a id="sym-1749033"></a>

## boost::spirit::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 79 · prototype

```
chset<CharT> boost::spirit::operator -(chset<CharT> const & a,range<CharT> const & b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749258)

<a id="sym-1749034"></a>

## boost::spirit::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 84 · prototype

```
chset<CharT> boost::spirit::operator ^(chset<CharT> const & a,range<CharT> const & b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749259)

<a id="sym-1749035"></a>

## boost::spirit::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 89 · prototype

```
chset<CharT> boost::spirit::operator |(range<CharT> const & a,chset<CharT> const & b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749260)

<a id="sym-1749036"></a>

## boost::spirit::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 94 · prototype

```
chset<CharT> boost::spirit::operator &(range<CharT> const & a,chset<CharT> const & b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749261)

<a id="sym-1749037"></a>

## boost::spirit::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 99 · prototype

```
chset<CharT> boost::spirit::operator -(range<CharT> const & a,chset<CharT> const & b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749262)

<a id="sym-1749038"></a>

## boost::spirit::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 104 · prototype

```
chset<CharT> boost::spirit::operator ^(range<CharT> const & a,chset<CharT> const & b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749263)

<a id="sym-1749039"></a>

## boost::spirit::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 117 · prototype

```
chset<CharT> boost::spirit::operator |(chset<CharT> const & a,chlit<CharT> const & b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749272)

<a id="sym-1749040"></a>

## boost::spirit::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 122 · prototype

```
chset<CharT> boost::spirit::operator &(chset<CharT> const & a,chlit<CharT> const & b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749273)

<a id="sym-1749041"></a>

## boost::spirit::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 127 · prototype

```
chset<CharT> boost::spirit::operator -(chset<CharT> const & a,chlit<CharT> const & b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749274)

<a id="sym-1749042"></a>

## boost::spirit::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 132 · prototype

```
chset<CharT> boost::spirit::operator ^(chset<CharT> const & a,chlit<CharT> const & b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749275)

<a id="sym-1749043"></a>

## boost::spirit::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 137 · prototype

```
chset<CharT> boost::spirit::operator |(chlit<CharT> const & a,chset<CharT> const & b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749276)

<a id="sym-1749044"></a>

## boost::spirit::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 142 · prototype

```
chset<CharT> boost::spirit::operator &(chlit<CharT> const & a,chset<CharT> const & b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749277)

<a id="sym-1749045"></a>

## boost::spirit::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 147 · prototype

```
chset<CharT> boost::spirit::operator -(chlit<CharT> const & a,chset<CharT> const & b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749278)

<a id="sym-1749046"></a>

## boost::spirit::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 152 · prototype

```
chset<CharT> boost::spirit::operator ^(chlit<CharT> const & a,chset<CharT> const & b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749279)

<a id="sym-1749047"></a>

## boost::spirit::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 165 · prototype

```
chset<CharT> boost::spirit::operator |(chset<CharT> const & a,negated_char_parser<range<CharT>> const & b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749280)

<a id="sym-1749048"></a>

## boost::spirit::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 170 · prototype

```
chset<CharT> boost::spirit::operator &(chset<CharT> const & a,negated_char_parser<range<CharT>> const & b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749281)

<a id="sym-1749049"></a>

## boost::spirit::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 175 · prototype

```
chset<CharT> boost::spirit::operator -(chset<CharT> const & a,negated_char_parser<range<CharT>> const & b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749282)

<a id="sym-1749050"></a>

## boost::spirit::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 180 · prototype

```
chset<CharT> boost::spirit::operator ^(chset<CharT> const & a,negated_char_parser<range<CharT>> const & b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749283)

<a id="sym-1749051"></a>

## boost::spirit::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 185 · prototype

```
chset<CharT> boost::spirit::operator |(negated_char_parser<range<CharT>> const & a,chset<CharT> const & b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749284)

<a id="sym-1749052"></a>

## boost::spirit::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 190 · prototype

```
chset<CharT> boost::spirit::operator &(negated_char_parser<range<CharT>> const & a,chset<CharT> const & b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749285)

<a id="sym-1749053"></a>

## boost::spirit::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 195 · prototype

```
chset<CharT> boost::spirit::operator -(negated_char_parser<range<CharT>> const & a,chset<CharT> const & b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749286)

<a id="sym-1749054"></a>

## boost::spirit::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 200 · prototype

```
chset<CharT> boost::spirit::operator ^(negated_char_parser<range<CharT>> const & a,chset<CharT> const & b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749287)

<a id="sym-1749055"></a>

## boost::spirit::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 213 · prototype

```
chset<CharT> boost::spirit::operator |(chset<CharT> const & a,negated_char_parser<chlit<CharT>> const & b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749288)

<a id="sym-1749056"></a>

## boost::spirit::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 218 · prototype

```
chset<CharT> boost::spirit::operator &(chset<CharT> const & a,negated_char_parser<chlit<CharT>> const & b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749289)

<a id="sym-1749057"></a>

## boost::spirit::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 223 · prototype

```
chset<CharT> boost::spirit::operator -(chset<CharT> const & a,negated_char_parser<chlit<CharT>> const & b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749290)

<a id="sym-1749058"></a>

## boost::spirit::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 228 · prototype

```
chset<CharT> boost::spirit::operator ^(chset<CharT> const & a,negated_char_parser<chlit<CharT>> const & b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749291)

<a id="sym-1749059"></a>

## boost::spirit::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 233 · prototype

```
chset<CharT> boost::spirit::operator |(negated_char_parser<chlit<CharT>> const & a,chset<CharT> const & b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749292)

<a id="sym-1749060"></a>

## boost::spirit::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 238 · prototype

```
chset<CharT> boost::spirit::operator &(negated_char_parser<chlit<CharT>> const & a,chset<CharT> const & b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749293)

<a id="sym-1749061"></a>

## boost::spirit::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 243 · prototype

```
chset<CharT> boost::spirit::operator -(negated_char_parser<chlit<CharT>> const & a,chset<CharT> const & b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749294)

<a id="sym-1749062"></a>

## boost::spirit::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 248 · prototype

```
chset<CharT> boost::spirit::operator ^(negated_char_parser<chlit<CharT>> const & a,chset<CharT> const & b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749295)

<a id="sym-1749063"></a>

## boost::spirit::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 262 · prototype

```
chset<CharT> boost::spirit::operator |(chset<CharT> const & a,CharT b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749264)

<a id="sym-1749064"></a>

## boost::spirit::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 267 · prototype

```
chset<CharT> boost::spirit::operator &(chset<CharT> const & a,CharT b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749265)

<a id="sym-1749065"></a>

## boost::spirit::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 272 · prototype

```
chset<CharT> boost::spirit::operator -(chset<CharT> const & a,CharT b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749266)

<a id="sym-1749066"></a>

## boost::spirit::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 277 · prototype

```
chset<CharT> boost::spirit::operator ^(chset<CharT> const & a,CharT b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749267)

<a id="sym-1749067"></a>

## boost::spirit::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 282 · prototype

```
chset<CharT> boost::spirit::operator |(CharT a,chset<CharT> const & b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749268)

<a id="sym-1749068"></a>

## boost::spirit::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 287 · prototype

```
chset<CharT> boost::spirit::operator &(CharT a,chset<CharT> const & b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749269)

<a id="sym-1749069"></a>

## boost::spirit::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 292 · prototype

```
chset<CharT> boost::spirit::operator -(CharT a,chset<CharT> const & b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749270)

<a id="sym-1749070"></a>

## boost::spirit::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 297 · prototype

```
chset<CharT> boost::spirit::operator ^(CharT a,chset<CharT> const & b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749271)

<a id="sym-1749071"></a>

## boost::spirit::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 310 · prototype

```
chset<CharT> boost::spirit::operator |(chset<CharT> const & a,anychar_parser b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749298)

<a id="sym-1749072"></a>

## boost::spirit::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 315 · prototype

```
chset<CharT> boost::spirit::operator &(chset<CharT> const & a,anychar_parser b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749299)

<a id="sym-1749073"></a>

## boost::spirit::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 320 · prototype

```
chset<CharT> boost::spirit::operator -(chset<CharT> const & a,anychar_parser b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749300)

<a id="sym-1749074"></a>

## boost::spirit::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 325 · prototype

```
chset<CharT> boost::spirit::operator ^(chset<CharT> const & a,anychar_parser b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749301)

<a id="sym-1749075"></a>

## boost::spirit::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 330 · prototype

```
chset<CharT> boost::spirit::operator |(anychar_parser a,chset<CharT> const & b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749302)

<a id="sym-1749076"></a>

## boost::spirit::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 335 · prototype

```
chset<CharT> boost::spirit::operator &(anychar_parser a,chset<CharT> const & b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749303)

<a id="sym-1749077"></a>

## boost::spirit::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 340 · prototype

```
chset<CharT> boost::spirit::operator -(anychar_parser a,chset<CharT> const & b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749304)

<a id="sym-1749078"></a>

## boost::spirit::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 345 · prototype

```
chset<CharT> boost::spirit::operator ^(anychar_parser a,chset<CharT> const & b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749305)

<a id="sym-1749079"></a>

## boost::spirit::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 358 · prototype

```
chset<CharT> boost::spirit::operator |(chset<CharT> const & a,nothing_parser b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749306)

<a id="sym-1749080"></a>

## boost::spirit::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 363 · prototype

```
chset<CharT> boost::spirit::operator &(chset<CharT> const & a,nothing_parser b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749307)

<a id="sym-1749081"></a>

## boost::spirit::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 368 · prototype

```
chset<CharT> boost::spirit::operator -(chset<CharT> const & a,nothing_parser b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749308)

<a id="sym-1749082"></a>

## boost::spirit::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 373 · prototype

```
chset<CharT> boost::spirit::operator ^(chset<CharT> const & a,nothing_parser b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749309)

<a id="sym-1749083"></a>

## boost::spirit::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 378 · prototype

```
chset<CharT> boost::spirit::operator |(nothing_parser a,chset<CharT> const & b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749310)

<a id="sym-1749084"></a>

## boost::spirit::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 383 · prototype

```
chset<CharT> boost::spirit::operator &(nothing_parser a,chset<CharT> const & b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749311)

<a id="sym-1749085"></a>

## boost::spirit::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 388 · prototype

```
chset<CharT> boost::spirit::operator -(nothing_parser a,chset<CharT> const & b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749312)

<a id="sym-1749086"></a>

## boost::spirit::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/chset_operators.hpp, строка 393 · prototype

```
chset<CharT> boost::spirit::operator ^(nothing_parser a,chset<CharT> const & b)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749313)

<a id="sym-1749087"></a>

## boost::spirit::confix_parser::confix_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/confix.hpp, строка 60 · function

```
boost::spirit::confix_parser::confix_parser(OpenT const & open_,ExprT const & expr_,CloseT const & close_)
```

AST · строки 60–62

```
61 Инициализирует — : open(open_), expr(expr_), close(close_)
62 Пустое тело функции.
```

<a id="sym-1749088"></a>

## boost::spirit::confix_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/confix.hpp, строка 66 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::confix_parser::parse(ScannerT const & scan) const
```

AST · строки 66–70

```
68 Возвращает impl::confix_parser_type<CategoryT>:: parse(NestedT(), LexemeT(), *this, scan, open, expr, close)
```

<a id="sym-1749089"></a>

## boost::spirit::confix_parser_gen::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/confix.hpp, строка 167 · function

```
paren_op_result_type<StartT,ExprT,EndT>::type boost::spirit::confix_parser_gen::operator ()(StartT const & start_,ExprT const & expr_,EndT const & end_) const
```

AST · строки 167–177

```
169 Операция — typedef typename paren_op_result_type<StartT,ExprT,EndT>::type return_t;
172 Возвращает return_t( as_parser<StartT>::convert(start_), as_parser<ExprT>::convert(expr_), as_parser<EndT>::convert(end_) )
```

<a id="sym-1749090"></a>

## boost::spirit::confix_parser_gen::direct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/confix.hpp, строка 198 · function

```
direct_result_type<StartT,ExprT,EndT>::type boost::spirit::confix_parser_gen::direct(StartT const & start_,ExprT const & expr_,EndT const & end_) const
```

AST · строки 198–208

```
200 Операция — typedef typename direct_result_type<StartT,ExprT,EndT>::type return_t;
203 Возвращает return_t( as_parser<StartT>::convert(start_), as_parser<ExprT>::convert(expr_), as_parser<EndT>::convert(end_) )
```

<a id="sym-1749091"></a>

## boost::spirit::comment_parser_gen::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/confix.hpp, строка 275 · function

```
paren_op1_result_type<StartT>::type boost::spirit::comment_parser_gen::operator () (StartT const & start_) const
```

AST · строки 275–285

```
277 Операция — typedef typename paren_op1_result_type<StartT>::type return_t;
280 Возвращает return_t( as_parser<StartT>::convert(start_), *anychar_p, eol_p | end_p )
```

<a id="sym-1749092"></a>

## boost::spirit::comment_parser_gen::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/confix.hpp, строка 305 · function

```
paren_op2_result_type<StartT,EndT>::type boost::spirit::comment_parser_gen::operator () (StartT const & start_,EndT const & end_) const
```

AST · строки 305–315

```
307 Операция — typedef typename paren_op2_result_type<StartT,EndT>::type return_t;
310 Возвращает return_t( as_parser<StartT>::convert(start_), *anychar_p, as_parser<EndT>::convert(end_) )
```

<a id="sym-1749093"></a>

## boost::spirit::comment_nest_parser::comment_nest_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/confix.hpp, строка 344 · function

```
boost::spirit::comment_nest_parser::comment_nest_parser(OpenT const & open_,CloseT const & close_)
```

AST · строки 344–346

```
344 Инициализирует — : open(open_), close(close_)
346 Пустое тело функции.
```

<a id="sym-1749094"></a>

## boost::spirit::comment_nest_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/confix.hpp, строка 350 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::comment_nest_parser::parse(ScannerT const & scan) const
```

AST · строки 350–355

```
352 Возвращает do_parse( open >> *(*this | (anychar_p - close)) >> close, scan)
```

<a id="sym-1749095"></a>

## boost::spirit::comment_nest_parser::do_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/confix.hpp, строка 360 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::comment_nest_parser::do_parse(ParserT const & p,ScannerT const & scan) const
```

AST · строки 360–366

```
362 Возвращает impl::contiguous_parser_parse< typename parser_result<ParserT, ScannerT>::type >(p, scan, scan)
```

<a id="sym-1749096"></a>

## boost::spirit::comment_nest_p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/confix.hpp, строка 389 · function

```
comment_nest_p_result<OpenT,CloseT>::type boost::spirit::comment_nest_p(OpenT const & open,CloseT const & close)
```

AST · строки 389–398

```
391 Операция — typedef typename comment_nest_p_result<OpenT,CloseT>::type result_t;
394 Возвращает result_t( as_parser<OpenT>::convert(open), as_parser<CloseT>::convert(close) )
```

<a id="sym-1749097"></a>

## boost::spirit::distinct_parser::distinct_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/distinct.hpp, строка 44 · function

```
boost::spirit::distinct_parser::distinct_parser()
```

AST · строки 44–47

```
45 Инициализирует — : tail(chset<CharT>())
46 Пустое тело функции.
```

<a id="sym-1749098"></a>

## boost::spirit::distinct_parser::distinct_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/distinct.hpp, строка 49 · function

```
boost::spirit::distinct_parser::distinct_parser(parser<TailT> const & tail_)
```

AST · строки 49–52

```
50 Инициализирует — : tail(tail_.derived())
51 Пустое тело функции.
```

<a id="sym-1749099"></a>

## boost::spirit::distinct_parser::distinct_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/distinct.hpp, строка 54 · function

```
boost::spirit::distinct_parser::distinct_parser(CharT const * letters)
```

AST · строки 54–57

```
55 Инициализирует — : tail(chset_p(letters))
56 Пустое тело функции.
```

<a id="sym-1749100"></a>

## boost::spirit::distinct_parser::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/distinct.hpp, строка 59 · function

```
result_t boost::spirit::distinct_parser::operator ()(CharT const * str) const
```

AST · строки 59–62

```
61 Возвращает lexeme_d[chseq_p(str) >> ~epsilon_p(tail)]
```

<a id="sym-1749101"></a>

## boost::spirit::distinct_directive::distinct_directive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/distinct.hpp, строка 88 · function

```
boost::spirit::distinct_directive::distinct_directive()
```

AST · строки 88–91

```
89 Инициализирует — : tail(chset<CharT>())
90 Пустое тело функции.
```

<a id="sym-1749102"></a>

## boost::spirit::distinct_directive::distinct_directive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/distinct.hpp, строка 93 · function

```
boost::spirit::distinct_directive::distinct_directive(CharT const * letters)
```

AST · строки 93–96

```
94 Инициализирует — : tail(chset_p(letters))
95 Пустое тело функции.
```

<a id="sym-1749103"></a>

## boost::spirit::distinct_directive::distinct_directive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/distinct.hpp, строка 98 · function

```
boost::spirit::distinct_directive::distinct_directive(parser<TailT> const & tail_)
```

AST · строки 98–101

```
99 Инициализирует — : tail(tail_.derived())
100 Пустое тело функции.
```

<a id="sym-1749104"></a>

## boost::spirit::distinct_directive::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/distinct.hpp, строка 105 · function

```
result<typename as_parser<ParserT>::type>::type boost::spirit::distinct_directive::operator [](ParserT const & subject) const
```

AST · строки 105–109

```
107 Возвращает lexeme_d[as_parser<ParserT>::convert(subject) >> ~epsilon_p(tail)]
```

<a id="sym-1749105"></a>

## boost::spirit::dynamic_distinct_parser::dynamic_distinct_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/distinct.hpp, строка 142 · function

```
boost::spirit::dynamic_distinct_parser::dynamic_distinct_parser()
```

AST · строки 142–145

```
143 Инициализирует — : tail(nothing_p)
144 Пустое тело функции.
```

<a id="sym-1749106"></a>

## boost::spirit::dynamic_distinct_parser::dynamic_distinct_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/distinct.hpp, строка 148 · function

```
boost::spirit::dynamic_distinct_parser::dynamic_distinct_parser(parser<ParserT> const & tail_)
```

AST · строки 148–151

```
149 Инициализирует — : tail(tail_.derived())
150 Пустое тело функции.
```

<a id="sym-1749107"></a>

## boost::spirit::dynamic_distinct_parser::dynamic_distinct_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/distinct.hpp, строка 153 · function

```
boost::spirit::dynamic_distinct_parser::dynamic_distinct_parser(char_t const * letters)
```

AST · строки 153–156

```
154 Инициализирует — : tail(chset_p(letters))
155 Пустое тело функции.
```

<a id="sym-1749108"></a>

## boost::spirit::dynamic_distinct_parser::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/distinct.hpp, строка 158 · function

```
result_t boost::spirit::dynamic_distinct_parser::operator ()(char_t const * str) const
```

AST · строки 158–161

```
160 Возвращает lexeme_d[chseq_p(str) >> ~epsilon_p(tail)]
```

<a id="sym-1749109"></a>

## boost::spirit::dynamic_distinct_directive::dynamic_distinct_directive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/distinct.hpp, строка 197 · function

```
boost::spirit::dynamic_distinct_directive::dynamic_distinct_directive()
```

AST · строки 197–200

```
198 Инициализирует — : tail(nothing_p)
199 Пустое тело функции.
```

<a id="sym-1749110"></a>

## boost::spirit::dynamic_distinct_directive::dynamic_distinct_directive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/distinct.hpp, строка 203 · function

```
boost::spirit::dynamic_distinct_directive::dynamic_distinct_directive(parser<ParserT> const & tail_)
```

AST · строки 203–206

```
204 Инициализирует — : tail(tail_.derived())
205 Пустое тело функции.
```

<a id="sym-1749111"></a>

## boost::spirit::dynamic_distinct_directive::dynamic_distinct_directive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/distinct.hpp, строка 208 · function

```
boost::spirit::dynamic_distinct_directive::dynamic_distinct_directive(char_t const * letters)
```

AST · строки 208–211

```
209 Инициализирует — : tail(chset_p(letters))
210 Пустое тело функции.
```

<a id="sym-1749112"></a>

## boost::spirit::dynamic_distinct_directive::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/distinct.hpp, строка 215 · function

```
result<typename as_parser<ParserT>::type>::type boost::spirit::dynamic_distinct_directive::operator [](ParserT const & subject) const
```

AST · строки 215–219

```
217 Возвращает lexeme_d[as_parser<ParserT>::convert(subject) >> ~epsilon_p(tail)]
```

<a id="sym-1749113"></a>

## boost::spirit::escape_char_action::escape_char_action

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/escape_char.hpp, строка 67 · function

```
boost::spirit::escape_char_action::escape_char_action(ParserT const & p,ActionT const & a)
```

AST · строки 67–68

```
68 Инициализирует — : base_t(p), actor(a)
68 Пустое тело функции.
```

<a id="sym-1749114"></a>

## boost::spirit::escape_char_action::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/escape_char.hpp, строка 72 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::escape_char_action::parse(ScannerT const & scan) const
```

AST · строки 72–76

```
74 Возвращает impl::escape_char_action_parse<Flags, CharT>:: parse(scan, *this)
```

<a id="sym-1749115"></a>

## boost::spirit::escape_char_action::predicate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/escape_char.hpp, строка 78 · function

```
ActionT const & boost::spirit::escape_char_action::predicate() const
```

Границы Ctags · строки 78–78

```
78 Возвращает actor
```

<a id="sym-1749116"></a>

## boost::spirit::escape_char_parser::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/escape_char.hpp, строка 138 · function

```
escape_char_action<self_t,ActionT,Flags,CharT> boost::spirit::escape_char_parser::operator [](ActionT const & actor) const
```

AST · строки 138–141

```
140 Возвращает escape_char_action<self_t, ActionT, Flags, CharT>(*this, actor)
```

<a id="sym-1749117"></a>

## boost::spirit::escape_char_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/escape_char.hpp, строка 145 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::escape_char_parser::parse(ScannerT const & scan) const
```

AST · строки 145–148

```
147 Возвращает impl::escape_char_parse<CharT>::parse(scan, *this)
```

<a id="sym-1749118"></a>

## boost::spirit::escape_char_action_parser_gen::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/escape_char.hpp, строка 156 · function

```
escape_char_action<ParserT,ActionT,Flags,CharT> boost::spirit::escape_char_action_parser_gen::generate(ParserT const & p,ActionT const & actor)
```

AST · строки 156–162

```
158 Операция — typedef escape_char_action<ParserT, ActionT, Flags, CharT> action_parser_t;
161 Возвращает action_parser_t(p, actor)
```

<a id="sym-1749119"></a>

## boost::spirit::impl::flush_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/flush_multi_pass.hpp, строка 24 · function

```
void boost::spirit::impl::flush_iterator(T &)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-1749120"></a>

## boost::spirit::impl::flush_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/flush_multi_pass.hpp, строка 27 · function

```
void boost::spirit::impl::flush_iterator(BOOST_SPIRIT_CLASSIC_NS::multi_pass<T1,T2,T3,T4,BOOST_SPIRIT_CLASSIC_NS::multi_pass_policies::std_deque> & i)
```

Передаёт управление i.clear_queue без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 27–31

```
30 Вызывает i.clear_queue()
```

<a id="sym-1749121"></a>

## boost::spirit::flush_multi_pass_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/flush_multi_pass.hpp, строка 54 · function

```
parser_result<this_t,ScannerT>::type boost::spirit::flush_multi_pass_parser::parse(ScannerT const & scan) const
```

AST · строки 54–58

```
56 Вызывает impl::flush_iterator(scan.first)
57 Возвращает scan.empty_match()
```

<a id="sym-1749122"></a>

## boost::spirit::functor_parser::functor_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/functor_parser.hpp, строка 35 · function

```
boost::spirit::functor_parser::functor_parser()
```

AST · строки 35–35

```
35 Инициализирует — : functor()
35 Пустое тело функции.
```

<a id="sym-1749123"></a>

## boost::spirit::functor_parser::functor_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/functor_parser.hpp, строка 36 · function

```
boost::spirit::functor_parser::functor_parser(FunctorT const & functor_)
```

AST · строки 36–36

```
36 Инициализирует — : functor(functor_)
36 Пустое тело функции.
```

<a id="sym-1749124"></a>

## boost::spirit::functor_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/functor_parser.hpp, строка 50 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::functor_parser::parse(ScannerT const & scan) const
```

AST · строки 50–62

```
52 Операция — typedef typename ScannerT::iterator_t iterator_t;
54 Объявляет — iterator_t const s(scan.first);
55 Объявляет — functor_result_t functor_result;
56 Объявляет — std::ptrdiff_t len = functor(scan, functor_result);
58 Если (len < 0)
59   Возвращает scan.no_match()
60 Иначе
61   Возвращает scan.create_match(std::size_t(len), functor_result, s, scan.first)
```

<a id="sym-1749125"></a>

## boost::spirit::impl::assign_zero_to_tuple_member::do_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/grammar_def.hpp, строка 100 · function

```
void boost::spirit::impl::assign_zero_to_tuple_member::do_(TupleT & t)
```

AST · строки 100–104

```
102 Объявляет — ::phoenix::tuple_index<N> const idx;
103 Записывает в t[idx] значение 0
```

<a id="sym-1749126"></a>

## boost::spirit::impl::assign_zero_to_tuple_member::do_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/grammar_def.hpp, строка 111 · function

```
void boost::spirit::impl::assign_zero_to_tuple_member::do_(TupleT &)
```

AST · строки 111–111

```
111 Пустое тело функции.
```

<a id="sym-1749127"></a>

## boost::spirit::impl::init_tuple_member::do_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/grammar_def.hpp, строка 124 · function

```
void boost::spirit::impl::init_tuple_member::do_(TupleT & t)
```

AST · строки 124–134

```
126 Операция — typedef typename boost::mpl::eval_if_c< (N < TupleT::length), ::phoenix::tuple_element<N, TupleT>, phoenix_nil_type >::type element_type;
133 Вызывает assign_zero_to_tuple_member<N, element_type>::do_(t)
```

<a id="sym-1749128"></a>

## boost::spirit::grammar_def::BOOST_PP_REPEAT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/grammar_def.hpp, строка 232 · function

```
boost::spirit::grammar_def::BOOST_PP_REPEAT(BOOST_SPIRIT_GRAMMAR_STARTRULE_TYPE_LIMIT_A,BOOST_SPIRIT_GRAMMARDEF_ENUM_START,_)
```

Границы Ctags с фрагментами · строки 232–262

```
257 Объявляет — using ::phoenix::tuple_index_names::_1;
258 Записывает в t[_1] значение 0
259 Вызывает BOOST_PP_REPEAT_FROM_TO( 1, BOOST_SPIRIT_GRAMMAR_STARTRULE_TYPE_LIMIT_A, BOOST_SPIRIT_GRAMMARDEF_ENUM_INIT, _)
```

<a id="sym-1749129"></a>

## boost::spirit::grammar_def::start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/grammar_def.hpp, строка 269 · function

```
T const & boost::spirit::grammar_def::start() const
```

AST · строки 269–278

```
275 Объявляет — using ::phoenix::tuple_index_names::_1;
276 Вызывает BOOST_SPIRIT_ASSERT(0 != t[_1])
277 Возвращает *t[_1]
```

<a id="sym-1749130"></a>

## boost::spirit::grammar_def::get_start_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/grammar_def.hpp, строка 282 · function

```
::phoenix::tuple_element<N,tuple_t>::crtype boost::spirit::grammar_def::get_start_parser() const
```

AST · строки 282–301

```
287 Вызывает BOOST_STATIC_ASSERT(N > 0 && N < tuple_t::length)
289 Объявляет — ::phoenix::tuple_index<N> const idx;
298 Вызывает BOOST_SPIRIT_ASSERT(0 != t[idx])
300 Возвращает t[idx]
```

<a id="sym-1749131"></a>

## boost::spirit::utility::impl::detach

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset.ipp, строка 30 · function

```
void boost::spirit::utility::impl::detach(boost::shared_ptr<basic_chset<CharT>> & ptr)
```

AST · строки 30–35

```
32 Если (!ptr.unique())
33   Записывает в ptr значение boost::shared_ptr<basic_chset<CharT> > (new basic_chset<CharT>(*ptr))
```

<a id="sym-1749132"></a>

## boost::spirit::utility::impl::detach_clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset.ipp, строка 39 · function

```
void boost::spirit::utility::impl::detach_clear(boost::shared_ptr<basic_chset<CharT>> & ptr)
```

AST · строки 39–45

```
41 Если (ptr.unique())
42   Вызывает ptr->clear()
43 Иначе
44   Вызывает ptr.reset(new basic_chset<CharT>())
```

<a id="sym-1749133"></a>

## boost::spirit::utility::impl::construct_chset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset.ipp, строка 48 · function

```
void boost::spirit::utility::impl::construct_chset(boost::shared_ptr<basic_chset<CharT>> & ptr,CharT2 const * definition)
```

AST · строки 48–72

```
51 Объявляет — CharT2 ch = *definition++;
52 Цикл с условием — while (ch)
54   Объявляет — CharT2 next = *definition++;
55   Если (next == '-')
57     Записывает в next значение *definition++
58     Если (next == 0)
60       Вызывает ptr->set(ch)
61       Вызывает ptr->set('-')
62       Выходит из ближайшего цикла или switch — break;
64     Вызывает ptr->set(ch, next)
66   Иначе
68     Вызывает ptr->set(ch)
70   Записывает в ch значение next
```

<a id="sym-1749134"></a>

## boost::spirit::chset::chset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset.ipp, строка 77 · function

```
boost::spirit::chset::chset()
```

AST · строки 77–78

```
78 Инициализирует — : ptr(new basic_chset<CharT>())
78 Пустое тело функции.
```

<a id="sym-1749135"></a>

## boost::spirit::chset::chset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset.ipp, строка 81 · function

```
boost::spirit::chset::chset(chset const & arg_)
```

AST · строки 81–82

```
82 Инициализирует — : ptr(new basic_chset<CharT>(*arg_.ptr))
82 Пустое тело функции.
```

<a id="sym-1749136"></a>

## boost::spirit::chset::chset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset.ipp, строка 85 · function

```
boost::spirit::chset::chset(CharT arg_)
```

AST · строки 85–87

```
86 Инициализирует — : ptr(new basic_chset<CharT>())
87 Вызывает ptr->set(arg_)
```

<a id="sym-1749137"></a>

## boost::spirit::chset::chset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset.ipp, строка 90 · function

```
boost::spirit::chset::chset(anychar_parser)
```

AST · строки 90–97

```
91 Инициализирует — : ptr(new basic_chset<CharT>())
93 Вызывает ptr->set( (std::numeric_limits<CharT>::min)(), (std::numeric_limits<CharT>::max)() )
```

<a id="sym-1749138"></a>

## boost::spirit::chset::chset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset.ipp, строка 100 · function

```
boost::spirit::chset::chset(nothing_parser)
```

AST · строки 100–101

```
101 Инициализирует — : ptr(new basic_chset<CharT>())
101 Пустое тело функции.
```

<a id="sym-1749139"></a>

## boost::spirit::chset::chset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset.ipp, строка 104 · function

```
boost::spirit::chset::chset(chlit<CharT> const & arg_)
```

AST · строки 104–106

```
105 Инициализирует — : ptr(new basic_chset<CharT>())
106 Вызывает ptr->set(arg_.ch)
```

<a id="sym-1749140"></a>

## boost::spirit::chset::chset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset.ipp, строка 109 · function

```
boost::spirit::chset::chset(range<CharT> const & arg_)
```

AST · строки 109–111

```
110 Инициализирует — : ptr(new basic_chset<CharT>())
111 Вызывает ptr->set(arg_.first, arg_.last)
```

<a id="sym-1749141"></a>

## boost::spirit::chset::chset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset.ipp, строка 114 · function

```
boost::spirit::chset::chset(negated_char_parser<chlit<CharT>> const & arg_)
```

AST · строки 114–118

```
115 Инициализирует — : ptr(new basic_chset<CharT>())
117 Вызывает set(arg_)
```

<a id="sym-1749142"></a>

## boost::spirit::chset::chset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset.ipp, строка 121 · function

```
boost::spirit::chset::chset(negated_char_parser<range<CharT>> const & arg_)
```

AST · строки 121–125

```
122 Инициализирует — : ptr(new basic_chset<CharT>())
124 Вызывает set(arg_)
```

<a id="sym-1749143"></a>

## boost::spirit::chset::~chset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset.ipp, строка 128 · function

```
boost::spirit::chset::~chset()
```

AST · строки 128–128

```
128 Пустое тело функции.
```

<a id="sym-1749144"></a>

## boost::spirit::chset::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset.ipp, строка 132 · function

```
chset<CharT> & boost::spirit::chset::operator =(chset const & rhs)
```

AST · строки 132–136

```
134 Записывает в ptr значение rhs.ptr
135 Возвращает *this
```

<a id="sym-1749145"></a>

## boost::spirit::chset::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset.ipp, строка 140 · function

```
chset<CharT> & boost::spirit::chset::operator =(CharT rhs)
```

AST · строки 140–145

```
142 Вызывает utility::impl::detach_clear(ptr)
143 Вызывает ptr->set(rhs)
144 Возвращает *this
```

<a id="sym-1749146"></a>

## boost::spirit::chset::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset.ipp, строка 149 · function

```
chset<CharT> & boost::spirit::chset::operator =(anychar_parser)
```

AST · строки 149–157

```
151 Вызывает utility::impl::detach_clear(ptr)
152 Вызывает ptr->set( (std::numeric_limits<CharT>::min)(), (std::numeric_limits<CharT>::max)() )
156 Возвращает *this
```

<a id="sym-1749147"></a>

## boost::spirit::chset::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset.ipp, строка 161 · function

```
chset<CharT> & boost::spirit::chset::operator =(nothing_parser)
```

AST · строки 161–165

```
163 Вызывает utility::impl::detach_clear(ptr)
164 Возвращает *this
```

<a id="sym-1749148"></a>

## boost::spirit::chset::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset.ipp, строка 169 · function

```
chset<CharT> & boost::spirit::chset::operator =(chlit<CharT> const & rhs)
```

AST · строки 169–174

```
171 Вызывает utility::impl::detach_clear(ptr)
172 Вызывает ptr->set(rhs.ch)
173 Возвращает *this
```

<a id="sym-1749149"></a>

## boost::spirit::chset::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset.ipp, строка 178 · function

```
chset<CharT> & boost::spirit::chset::operator =(range<CharT> const & rhs)
```

AST · строки 178–183

```
180 Вызывает utility::impl::detach_clear(ptr)
181 Вызывает ptr->set(rhs.first, rhs.last)
182 Возвращает *this
```

<a id="sym-1749150"></a>

## boost::spirit::chset::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset.ipp, строка 187 · function

```
chset<CharT> & boost::spirit::chset::operator =(negated_char_parser<chlit<CharT>> const & rhs)
```

AST · строки 187–192

```
189 Вызывает utility::impl::detach_clear(ptr)
190 Вызывает set(rhs)
191 Возвращает *this
```

<a id="sym-1749151"></a>

## boost::spirit::chset::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset.ipp, строка 196 · function

```
chset<CharT> & boost::spirit::chset::operator =(negated_char_parser<range<CharT>> const & rhs)
```

AST · строки 196–201

```
198 Вызывает utility::impl::detach_clear(ptr)
199 Вызывает set(rhs)
200 Возвращает *this
```

<a id="sym-1749152"></a>

## boost::spirit::chset::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset.ipp, строка 205 · function

```
void boost::spirit::chset::set(range<CharT> const & arg_)
```

AST · строки 205–209

```
207 Вызывает utility::impl::detach(ptr)
208 Вызывает ptr->set(arg_.first, arg_.last)
```

<a id="sym-1749153"></a>

## boost::spirit::chset::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset.ipp, строка 213 · function

```
void boost::spirit::chset::set(negated_char_parser<chlit<CharT>> const & arg_)
```

AST · строки 213–223

```
215 Вызывает utility::impl::detach(ptr)
217 Если (arg_.positive.ch != (std::numeric_limits<CharT>::min)())
218   Вызывает ptr->set((std::numeric_limits<CharT>::min)(), arg_.positive.ch - 1)
220 Если (arg_.positive.ch != (std::numeric_limits<CharT>::max)())
221   Вызывает ptr->set(arg_.positive.ch + 1, (std::numeric_limits<CharT>::max)())
```

<a id="sym-1749154"></a>

## boost::spirit::chset::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset.ipp, строка 227 · function

```
void boost::spirit::chset::set(negated_char_parser<range<CharT>> const & arg_)
```

AST · строки 227–237

```
229 Вызывает utility::impl::detach(ptr)
231 Если (arg_.positive.first != (std::numeric_limits<CharT>::min)())
232   Вызывает ptr->set((std::numeric_limits<CharT>::min)(), arg_.positive.first - 1)
234 Если (arg_.positive.last != (std::numeric_limits<CharT>::max)())
235   Вызывает ptr->set(arg_.positive.last + 1, (std::numeric_limits<CharT>::max)())
```

<a id="sym-1749155"></a>

## boost::spirit::chset::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset.ipp, строка 241 · function

```
void boost::spirit::chset::clear(range<CharT> const & arg_)
```

AST · строки 241–245

```
243 Вызывает utility::impl::detach(ptr)
244 Вызывает ptr->clear(arg_.first, arg_.last)
```

<a id="sym-1749156"></a>

## boost::spirit::chset::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset.ipp, строка 249 · function

```
void boost::spirit::chset::clear(negated_char_parser<range<CharT>> const & arg_)
```

AST · строки 249–259

```
251 Вызывает utility::impl::detach(ptr)
253 Если (arg_.positive.first != (std::numeric_limits<CharT>::min)())
254   Вызывает ptr->clear((std::numeric_limits<CharT>::min)(), arg_.positive.first - 1)
256 Если (arg_.positive.last != (std::numeric_limits<CharT>::max)())
257   Вызывает ptr->clear(arg_.positive.last + 1, (std::numeric_limits<CharT>::max)())
```

<a id="sym-1749157"></a>

## boost::spirit::chset::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset.ipp, строка 263 · function

```
bool boost::spirit::chset::test(CharT ch) const
```

Возвращает результат ptr->test с аргументами ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–264

```
264 Возвращает ptr->test(ch)
```

<a id="sym-1749158"></a>

## boost::spirit::chset::inverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset.ipp, строка 268 · function

```
chset<CharT> & boost::spirit::chset::inverse()
```

AST · строки 268–273

```
270 Вызывает utility::impl::detach(ptr)
271 Вызывает ptr->inverse()
272 Возвращает *this
```

<a id="sym-1749159"></a>

## boost::spirit::chset::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset.ipp, строка 277 · function

```
void boost::spirit::chset::swap(chset & x)
```

Передаёт управление ptr.swap с аргументами x.ptr. Сам вызов записан как отдельная инструкция.

AST · строки 277–278

```
278 Вызывает ptr.swap(x.ptr)
```

<a id="sym-1749160"></a>

## boost::spirit::chset::operator |=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset.ipp, строка 282 · function

```
chset<CharT> & boost::spirit::chset::operator |=(chset const & x)
```

AST · строки 282–287

```
284 Вызывает utility::impl::detach(ptr)
285 Обновляет *ptr операцией |= с *x.ptr
286 Возвращает *this
```

<a id="sym-1749161"></a>

## boost::spirit::chset::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset.ipp, строка 291 · function

```
chset<CharT> & boost::spirit::chset::operator &=(chset const & x)
```

AST · строки 291–296

```
293 Вызывает utility::impl::detach(ptr)
294 Обновляет *ptr операцией &= с *x.ptr
295 Возвращает *this
```

<a id="sym-1749162"></a>

## boost::spirit::chset::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset.ipp, строка 300 · function

```
chset<CharT> & boost::spirit::chset::operator -=(chset const & x)
```

AST · строки 300–305

```
302 Вызывает utility::impl::detach(ptr)
303 Обновляет *ptr операцией -= с *x.ptr
304 Возвращает *this
```

<a id="sym-1749163"></a>

## boost::spirit::chset::operator ^=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset.ipp, строка 309 · function

```
chset<CharT> & boost::spirit::chset::operator ^=(chset const & x)
```

AST · строки 309–314

```
311 Вызывает utility::impl::detach(ptr)
312 Обновляет *ptr операцией ^= с *x.ptr
313 Возвращает *this
```

<a id="sym-1749164"></a>

## boost::spirit::basic_chset::basic_chset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/basic_chset.hpp, строка 31 · prototype

```
boost::spirit::basic_chset::basic_chset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1749165"></a>

## boost::spirit::basic_chset::basic_chset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/basic_chset.hpp, строка 32 · prototype

```
boost::spirit::basic_chset::basic_chset(basic_chset const & arg_)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749193)

<a id="sym-1749166"></a>

## boost::spirit::basic_chset::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/basic_chset.hpp, строка 34 · prototype

```
bool boost::spirit::basic_chset::test(CharT v) const
```

[Разбор связанной реализации](symbols-1750.md#sym-1749194)

<a id="sym-1749167"></a>

## boost::spirit::basic_chset::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/basic_chset.hpp, строка 35 · prototype

```
void boost::spirit::basic_chset::set(CharT from,CharT to)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749195)

<a id="sym-1749168"></a>

## boost::spirit::basic_chset::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/basic_chset.hpp, строка 36 · prototype

```
void boost::spirit::basic_chset::set(CharT c)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749196)

<a id="sym-1749169"></a>

## boost::spirit::basic_chset::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/basic_chset.hpp, строка 37 · prototype

```
void boost::spirit::basic_chset::clear(CharT from,CharT to)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749197)

<a id="sym-1749170"></a>

## boost::spirit::basic_chset::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/basic_chset.hpp, строка 38 · prototype

```
void boost::spirit::basic_chset::clear(CharT c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1749171"></a>

## boost::spirit::basic_chset::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/basic_chset.hpp, строка 39 · prototype

```
void boost::spirit::basic_chset::clear()
```

[Разбор связанной реализации](symbols-1750.md#sym-1749198)

<a id="sym-1749172"></a>

## boost::spirit::basic_chset::inverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/basic_chset.hpp, строка 41 · prototype

```
void boost::spirit::basic_chset::inverse()
```

[Разбор связанной реализации](symbols-1750.md#sym-1749199)

<a id="sym-1749173"></a>

## boost::spirit::basic_chset::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/basic_chset.hpp, строка 42 · prototype

```
void boost::spirit::basic_chset::swap(basic_chset & x)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749200)

<a id="sym-1749174"></a>

## boost::spirit::basic_chset::operator |=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/basic_chset.hpp, строка 44 · prototype

```
basic_chset & boost::spirit::basic_chset::operator |=(basic_chset const & x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1749175"></a>

## boost::spirit::basic_chset::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/basic_chset.hpp, строка 45 · prototype

```
basic_chset & boost::spirit::basic_chset::operator &=(basic_chset const & x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1749176"></a>

## boost::spirit::basic_chset::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/basic_chset.hpp, строка 46 · prototype

```
basic_chset & boost::spirit::basic_chset::operator -=(basic_chset const & x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1749177"></a>

## boost::spirit::basic_chset::operator ^=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/basic_chset.hpp, строка 47 · prototype

```
basic_chset & boost::spirit::basic_chset::operator ^=(basic_chset const & x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1749178"></a>

## boost::spirit::basic_chset_8bit::basic_chset_8bit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/basic_chset.hpp, строка 63 · prototype

```
boost::spirit::basic_chset_8bit::basic_chset_8bit()
```

[Разбор связанной реализации](symbols-1750.md#sym-1749205)

<a id="sym-1749179"></a>

## boost::spirit::basic_chset_8bit::basic_chset_8bit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/basic_chset.hpp, строка 64 · prototype

```
boost::spirit::basic_chset_8bit::basic_chset_8bit(basic_chset_8bit const & arg_)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749206)

<a id="sym-1749180"></a>

## boost::spirit::basic_chset_8bit::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/basic_chset.hpp, строка 66 · prototype

```
bool boost::spirit::basic_chset_8bit::test(CharT v) const
```

[Разбор связанной реализации](symbols-1750.md#sym-1749207)

<a id="sym-1749181"></a>

## boost::spirit::basic_chset_8bit::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/basic_chset.hpp, строка 67 · prototype

```
void boost::spirit::basic_chset_8bit::set(CharT from,CharT to)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749208)

<a id="sym-1749182"></a>

## boost::spirit::basic_chset_8bit::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/basic_chset.hpp, строка 68 · prototype

```
void boost::spirit::basic_chset_8bit::set(CharT c)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749209)

<a id="sym-1749183"></a>

## boost::spirit::basic_chset_8bit::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/basic_chset.hpp, строка 69 · prototype

```
void boost::spirit::basic_chset_8bit::clear(CharT from,CharT to)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749210)

<a id="sym-1749184"></a>

## boost::spirit::basic_chset_8bit::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/basic_chset.hpp, строка 70 · prototype

```
void boost::spirit::basic_chset_8bit::clear(CharT c)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749211)

<a id="sym-1749185"></a>

## boost::spirit::basic_chset_8bit::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/basic_chset.hpp, строка 71 · prototype

```
void boost::spirit::basic_chset_8bit::clear()
```

[Разбор связанной реализации](symbols-1750.md#sym-1749212)

<a id="sym-1749186"></a>

## boost::spirit::basic_chset_8bit::inverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/basic_chset.hpp, строка 73 · prototype

```
void boost::spirit::basic_chset_8bit::inverse()
```

[Разбор связанной реализации](symbols-1750.md#sym-1749213)

<a id="sym-1749187"></a>

## boost::spirit::basic_chset_8bit::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/basic_chset.hpp, строка 74 · prototype

```
void boost::spirit::basic_chset_8bit::swap(basic_chset_8bit & x)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749214)

<a id="sym-1749188"></a>

## boost::spirit::basic_chset_8bit::operator |=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/basic_chset.hpp, строка 76 · prototype

```
basic_chset_8bit & boost::spirit::basic_chset_8bit::operator |=(basic_chset_8bit const & x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1749189"></a>

## boost::spirit::basic_chset_8bit::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/basic_chset.hpp, строка 77 · prototype

```
basic_chset_8bit & boost::spirit::basic_chset_8bit::operator &=(basic_chset_8bit const & x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1749190"></a>

## boost::spirit::basic_chset_8bit::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/basic_chset.hpp, строка 78 · prototype

```
basic_chset_8bit & boost::spirit::basic_chset_8bit::operator -=(basic_chset_8bit const & x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1749191"></a>

## boost::spirit::basic_chset_8bit::operator ^=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/basic_chset.hpp, строка 79 · prototype

```
basic_chset_8bit & boost::spirit::basic_chset_8bit::operator ^=(basic_chset_8bit const & x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1749192"></a>

## boost::spirit::basic_chset::basic_chset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/basic_chset.ipp, строка 28 · function

```
BOOST_SPIRIT_CLASSIC_NAMESPACE_BEGIN boost::spirit::basic_chset::basic_chset()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1749193"></a>

## boost::spirit::basic_chset::basic_chset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/basic_chset.ipp, строка 32 · function

```
boost::spirit::basic_chset::basic_chset(basic_chset const & arg_)
```

AST · строки 32–33

```
33 Инициализирует — : rr(arg_.rr)
33 Пустое тело функции.
```

<a id="sym-1749194"></a>

## boost::spirit::basic_chset::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/basic_chset.ipp, строка 38 · function

```
bool boost::spirit::basic_chset::test(CharT v) const
```

Возвращает результат rr.test с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–39

```
39 Возвращает rr.test(v)
```

<a id="sym-1749195"></a>

## boost::spirit::basic_chset::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/basic_chset.ipp, строка 44 · function

```
void boost::spirit::basic_chset::set(CharT from,CharT to)
```

AST · строки 44–45

```
45 Вызывает rr.set(utility::impl::range<CharT>(from, to))
```

<a id="sym-1749196"></a>

## boost::spirit::basic_chset::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/basic_chset.ipp, строка 50 · function

```
void boost::spirit::basic_chset::set(CharT c)
```

AST · строки 50–51

```
51 Вызывает rr.set(utility::impl::range<CharT>(c, c))
```

<a id="sym-1749197"></a>

## boost::spirit::basic_chset::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/basic_chset.ipp, строка 56 · function

```
void boost::spirit::basic_chset::clear(CharT from,CharT to)
```

AST · строки 56–57

```
57 Вызывает rr.clear(utility::impl::range<CharT>(from, to))
```

<a id="sym-1749198"></a>

## boost::spirit::basic_chset::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/basic_chset.ipp, строка 62 · function

```
void boost::spirit::basic_chset::clear()
```

Передаёт управление rr.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 62–63

```
63 Вызывает rr.clear()
```

<a id="sym-1749199"></a>

## boost::spirit::basic_chset::inverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/basic_chset.ipp, строка 68 · function

```
void boost::spirit::basic_chset::inverse()
```

AST · строки 68–77

```
70 Объявляет — basic_chset inv;
71 Вызывает inv.set( (std::numeric_limits<CharT>::min)(), (std::numeric_limits<CharT>::max)() )
75 Обновляет inv операцией -= с *this
76 Вызывает swap(inv)
```

<a id="sym-1749200"></a>

## boost::spirit::basic_chset::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/basic_chset.ipp, строка 82 · function

```
void boost::spirit::basic_chset::swap(basic_chset & x)
```

Передаёт управление rr.swap с аргументами x.rr. Сам вызов записан как отдельная инструкция.

AST · строки 82–83

```
83 Вызывает rr.swap(x.rr)
```

<a id="sym-1749201"></a>

## boost::spirit::basic_chset::operator |=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/basic_chset.ipp, строка 88 · function

```
basic_chset<CharT> & boost::spirit::basic_chset::operator |=(basic_chset<CharT> const & x)
```

AST · строки 88–94

```
90 Операция — typedef typename utility::impl::range_run<CharT>::const_iterator const_iterator;
91 Цикл — for (const_iterator iter = x.rr.begin(); iter != x.rr.end(); ++iter)
92   Вызывает rr.set(*iter)
93 Возвращает *this
```

<a id="sym-1749202"></a>

## boost::spirit::basic_chset::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/basic_chset.ipp, строка 99 · function

```
basic_chset<CharT> & boost::spirit::basic_chset::operator &=(basic_chset<CharT> const & x)
```

AST · строки 99–109

```
101 Объявляет — basic_chset inv;
102 Вызывает inv.set( (std::numeric_limits<CharT>::min)(), (std::numeric_limits<CharT>::max)() )
106 Обновляет inv операцией -= с x
107 Обновляет *this операцией -= с inv
108 Возвращает *this
```

<a id="sym-1749203"></a>

## boost::spirit::basic_chset::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/basic_chset.ipp, строка 114 · function

```
basic_chset<CharT> & boost::spirit::basic_chset::operator -=(basic_chset<CharT> const & x)
```

AST · строки 114–120

```
116 Операция — typedef typename utility::impl::range_run<CharT>::const_iterator const_iterator;
117 Цикл — for (const_iterator iter = x.rr.begin(); iter != x.rr.end(); ++iter)
118   Вызывает rr.clear(*iter)
119 Возвращает *this
```

<a id="sym-1749204"></a>

## boost::spirit::basic_chset::operator ^=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/basic_chset.ipp, строка 125 · function

```
basic_chset<CharT> & boost::spirit::basic_chset::operator ^=(basic_chset<CharT> const & x)
```

AST · строки 125–132

```
127 Объявляет — basic_chset bma = x;
128 Обновляет bma операцией -= с *this
129 Обновляет *this операцией -= с x
130 Обновляет *this операцией |= с bma
131 Возвращает *this
```

<a id="sym-1749205"></a>

## boost::spirit::basic_chset_8bit::basic_chset_8bit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/basic_chset.ipp, строка 142 · function

```
boost::spirit::basic_chset_8bit::basic_chset_8bit()
```

AST · строки 142–142

```
142 Пустое тело функции.
```

<a id="sym-1749206"></a>

## boost::spirit::basic_chset_8bit::basic_chset_8bit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/basic_chset.ipp, строка 146 · function

```
boost::spirit::basic_chset_8bit::basic_chset_8bit(basic_chset_8bit const & arg_)
```

AST · строки 146–147

```
147 Инициализирует — : bset(arg_.bset)
147 Пустое тело функции.
```

<a id="sym-1749207"></a>

## boost::spirit::basic_chset_8bit::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/basic_chset.ipp, строка 152 · function

```
bool boost::spirit::basic_chset_8bit::test(CharT v) const
```

AST · строки 152–153

```
153 Возвращает bset.test((unsigned char)v)
```

<a id="sym-1749208"></a>

## boost::spirit::basic_chset_8bit::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/basic_chset.ipp, строка 158 · function

```
void boost::spirit::basic_chset_8bit::set(CharT from,CharT to)
```

AST · строки 158–162

```
160 Цикл — for (int i = from; i <= to; ++i)
161   Вызывает bset.set((unsigned char)i)
```

<a id="sym-1749209"></a>

## boost::spirit::basic_chset_8bit::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/basic_chset.ipp, строка 167 · function

```
void boost::spirit::basic_chset_8bit::set(CharT c)
```

AST · строки 167–168

```
168 Вызывает bset.set((unsigned char)c)
```

<a id="sym-1749210"></a>

## boost::spirit::basic_chset_8bit::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/basic_chset.ipp, строка 173 · function

```
void boost::spirit::basic_chset_8bit::clear(CharT from,CharT to)
```

AST · строки 173–177

```
175 Цикл — for (int i = from; i <= to; ++i)
176   Вызывает bset.reset((unsigned char)i)
```

<a id="sym-1749211"></a>

## boost::spirit::basic_chset_8bit::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/basic_chset.ipp, строка 182 · function

```
void boost::spirit::basic_chset_8bit::clear(CharT c)
```

AST · строки 182–183

```
183 Вызывает bset.reset((unsigned char)c)
```

<a id="sym-1749212"></a>

## boost::spirit::basic_chset_8bit::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/basic_chset.ipp, строка 188 · function

```
void boost::spirit::basic_chset_8bit::clear()
```

Передаёт управление bset.reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 188–189

```
189 Вызывает bset.reset()
```

<a id="sym-1749213"></a>

## boost::spirit::basic_chset_8bit::inverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/basic_chset.ipp, строка 194 · function

```
void boost::spirit::basic_chset_8bit::inverse()
```

Передаёт управление bset.flip без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 194–195

```
195 Вызывает bset.flip()
```

<a id="sym-1749214"></a>

## boost::spirit::basic_chset_8bit::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/basic_chset.ipp, строка 200 · function

```
void boost::spirit::basic_chset_8bit::swap(basic_chset_8bit & x)
```

Передаёт управление std::swap с аргументами bset, x.bset. Сам вызов записан как отдельная инструкция.

AST · строки 200–201

```
201 Вызывает std::swap(bset, x.bset)
```

<a id="sym-1749215"></a>

## boost::spirit::basic_chset_8bit::operator |=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/basic_chset.ipp, строка 206 · function

```
basic_chset_8bit<CharT> & boost::spirit::basic_chset_8bit::operator |=(basic_chset_8bit const & x)
```

AST · строки 206–210

```
208 Обновляет bset операцией |= с x.bset
209 Возвращает *this
```

<a id="sym-1749216"></a>

## boost::spirit::basic_chset_8bit::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/basic_chset.ipp, строка 215 · function

```
basic_chset_8bit<CharT> & boost::spirit::basic_chset_8bit::operator &=(basic_chset_8bit const & x)
```

AST · строки 215–219

```
217 Обновляет bset операцией &= с x.bset
218 Возвращает *this
```

<a id="sym-1749217"></a>

## boost::spirit::basic_chset_8bit::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/basic_chset.ipp, строка 224 · function

```
basic_chset_8bit<CharT> & boost::spirit::basic_chset_8bit::operator -=(basic_chset_8bit const & x)
```

AST · строки 224–228

```
226 Обновляет bset операцией &= с ~x.bset
227 Возвращает *this
```

<a id="sym-1749218"></a>

## boost::spirit::basic_chset_8bit::operator ^=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/basic_chset.ipp, строка 233 · function

```
basic_chset_8bit<CharT> & boost::spirit::basic_chset_8bit::operator ^=(basic_chset_8bit const & x)
```

AST · строки 233–237

```
235 Обновляет bset операцией ^= с x.bset
236 Возвращает *this
```

<a id="sym-1749219"></a>

## boost::spirit::utility::impl::range::range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/range_run.hpp, строка 37 · prototype

```
boost::spirit::utility::impl::range::range(CharT first,CharT last)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749237)

<a id="sym-1749220"></a>

## boost::spirit::utility::impl::range::is_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/range_run.hpp, строка 39 · prototype

```
bool boost::spirit::utility::impl::range::is_valid() const
```

[Разбор связанной реализации](symbols-1750.md#sym-1749238)

<a id="sym-1749221"></a>

## boost::spirit::utility::impl::range::includes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/range_run.hpp, строка 40 · prototype

```
bool boost::spirit::utility::impl::range::includes(CharT v) const
```

[Разбор связанной реализации](symbols-1750.md#sym-1749240)

<a id="sym-1749222"></a>

## boost::spirit::utility::impl::range::includes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/range_run.hpp, строка 41 · prototype

```
bool boost::spirit::utility::impl::range::includes(range const & r) const
```

[Разбор связанной реализации](symbols-1750.md#sym-1749239)

<a id="sym-1749223"></a>

## boost::spirit::utility::impl::range::overlaps

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/range_run.hpp, строка 42 · prototype

```
bool boost::spirit::utility::impl::range::overlaps(range const & r) const
```

[Разбор связанной реализации](symbols-1750.md#sym-1749241)

<a id="sym-1749224"></a>

## boost::spirit::utility::impl::range::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/range_run.hpp, строка 43 · prototype

```
void boost::spirit::utility::impl::range::merge(range const & r)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749242)

<a id="sym-1749225"></a>

## boost::spirit::utility::impl::range_char_compare::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/range_run.hpp, строка 53 · function

```
bool boost::spirit::utility::impl::range_char_compare::operator ()(range<CharT> const & x,const CharT y) const
```

Результат определяет оператор < для левого операнда x.first и правого операнда y.

AST · строки 53–54

```
54 Возвращает x.first < y
```

<a id="sym-1749226"></a>

## boost::spirit::utility::impl::range_char_compare::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/range_run.hpp, строка 56 · function

```
bool boost::spirit::utility::impl::range_char_compare::operator ()(const CharT x,range<CharT> const & y) const
```

Результат определяет оператор < для левого операнда x и правого операнда y.first.

AST · строки 56–57

```
57 Возвращает x < y.first
```

<a id="sym-1749227"></a>

## boost::spirit::utility::impl::range_char_compare::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/range_run.hpp, строка 63 · function

```
bool boost::spirit::utility::impl::range_char_compare::operator ()(range<CharT> const & x,range<CharT> const & y) const
```

Результат определяет оператор < для левого операнда x.first и правого операнда y.first.

AST · строки 63–64

```
64 Возвращает x.first < y.first
```

<a id="sym-1749228"></a>

## boost::spirit::utility::impl::range_compare::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/range_run.hpp, строка 71 · function

```
bool boost::spirit::utility::impl::range_compare::operator ()(range<CharT> const & x,range<CharT> const & y) const
```

Результат определяет оператор < для левого операнда x.first и правого операнда y.first.

AST · строки 71–72

```
72 Возвращает x.first < y.first
```

<a id="sym-1749229"></a>

## boost::spirit::utility::impl::range_run::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/range_run.hpp, строка 103 · prototype

```
void boost::spirit::utility::impl::range_run::swap(range_run & rr)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749244)

<a id="sym-1749230"></a>

## boost::spirit::utility::impl::range_run::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/range_run.hpp, строка 104 · prototype

```
bool boost::spirit::utility::impl::range_run::test(CharT v) const
```

[Разбор связанной реализации](symbols-1750.md#sym-1749243)

<a id="sym-1749231"></a>

## boost::spirit::utility::impl::range_run::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/range_run.hpp, строка 105 · prototype

```
void boost::spirit::utility::impl::range_run::set(range_t const & r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1749232"></a>

## boost::spirit::utility::impl::range_run::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/range_run.hpp, строка 106 · prototype

```
void boost::spirit::utility::impl::range_run::clear(range_t const & r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1749233"></a>

## boost::spirit::utility::impl::range_run::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/range_run.hpp, строка 107 · prototype

```
void boost::spirit::utility::impl::range_run::clear()
```

[Разбор связанной реализации](symbols-1750.md#sym-1749248)

<a id="sym-1749234"></a>

## boost::spirit::utility::impl::range_run::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/range_run.hpp, строка 109 · prototype

```
const_iterator boost::spirit::utility::impl::range_run::begin() const
```

[Разбор связанной реализации](symbols-1750.md#sym-1749249)

<a id="sym-1749235"></a>

## boost::spirit::utility::impl::range_run::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/range_run.hpp, строка 110 · prototype

```
const_iterator boost::spirit::utility::impl::range_run::end() const
```

[Разбор связанной реализации](symbols-1750.md#sym-1749250)

<a id="sym-1749236"></a>

## boost::spirit::utility::impl::range_run::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/range_run.hpp, строка 114 · prototype

```
void boost::spirit::utility::impl::range_run::merge(iterator iter,range_t const & r)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 139](symbols-1750.md#sym-1749246)

<a id="sym-1749237"></a>

## boost::spirit::utility::impl::range::range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/range_run.ipp, строка 32 · function

```
boost::spirit::utility::impl::range::range(CharT first_,CharT last_)
```

AST · строки 32–33

```
33 Инициализирует — : first(first_), last(last_)
33 Пустое тело функции.
```

<a id="sym-1749238"></a>

## boost::spirit::utility::impl::range::is_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/range_run.ipp, строка 38 · function

```
bool boost::spirit::utility::impl::range::is_valid() const
```

Результат определяет оператор <= для левого операнда first и правого операнда last.

AST · строки 38–39

```
39 Возвращает first <= last
```

<a id="sym-1749239"></a>

## boost::spirit::utility::impl::range::includes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/range_run.ipp, строка 44 · function

```
bool boost::spirit::utility::impl::range::includes(range const & r) const
```

AST · строки 44–45

```
45 Возвращает (first <= r.first) && (last >= r.last)
```

<a id="sym-1749240"></a>

## boost::spirit::utility::impl::range::includes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/range_run.ipp, строка 50 · function

```
bool boost::spirit::utility::impl::range::includes(CharT v) const
```

AST · строки 50–51

```
51 Возвращает (first <= v) && (last >= v)
```

<a id="sym-1749241"></a>

## boost::spirit::utility::impl::range::overlaps

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/range_run.ipp, строка 56 · function

```
bool boost::spirit::utility::impl::range::overlaps(range const & r) const
```

AST · строки 56–64

```
58 Объявляет — CharT decr_first = first == (std::numeric_limits<CharT>::min)() ? first : first-1;
60 Объявляет — CharT incr_last = last == (std::numeric_limits<CharT>::max)() ? last : last+1;
63 Возвращает (decr_first <= r.last) && (incr_last >= r.first)
```

<a id="sym-1749242"></a>

## boost::spirit::utility::impl::range::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/range_run.ipp, строка 69 · function

```
void boost::spirit::utility::impl::range::merge(range const & r)
```

AST · строки 69–73

```
71 Записывает в first значение (std::min)(first, r.first)
72 Записывает в last значение (std::max)(last, r.last)
```

<a id="sym-1749243"></a>

## boost::spirit::utility::impl::range_run::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/range_run.ipp, строка 82 · function

```
bool boost::spirit::utility::impl::range_run::test(CharT v) const
```

AST · строки 82–98

```
84 Если (!run.empty())
86   Объявляет — const_iterator iter = std::lower_bound( run.begin(), run.end(), v, range_char_compare<CharT>() );
92   Если (iter != run.end() && iter->includes(v))
93     Возвращает true
94   Если (iter != run.begin())
95     Возвращает (--iter)->includes(v)
97 Возвращает false
```

<a id="sym-1749244"></a>

## boost::spirit::utility::impl::range_run::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/range_run.ipp, строка 103 · function

```
void boost::spirit::utility::impl::range_run::swap(range_run & rr)
```

Передаёт управление run.swap с аргументами rr.run. Сам вызов записан как отдельная инструкция.

AST · строки 103–104

```
104 Вызывает run.swap(rr.run)
```

<a id="sym-1749245"></a>

## boost::spirit::utility::impl::range_run::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/range_run.ipp, строка 109 · function

```
void boost::spirit::utility::impl::range_run::merge(iterator iter,range<CharT> const & r)
```

AST · строки 109–118

```
111 Вызывает iter->merge(r)
112 Объявляет — iterator i = iter + 1;
114 Цикл с условием — while (i != run.end() && iter->overlaps(*i))
115   Вызывает iter->merge(*i++)
117 Вызывает run.erase(iter+1, i)
```

<a id="sym-1749246"></a>

## boost::spirit::utility::impl::range_run::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/range_run.ipp, строка 123 · function

```
void boost::spirit::utility::impl::range_run::set(range<CharT> const & r)
```

AST · строки 123–151

```
125 Вызывает BOOST_SPIRIT_ASSERT(r.is_valid())
126 Если (!run.empty())
128   Объявляет — iterator iter = std::lower_bound( run.begin(), run.end(), r, range_compare<CharT>() );
134   Если ((iter != run.end() && iter->includes(r)) || ((iter != run.begin()) && (iter - 1)->includes(r)))
136     Завершает вызов без значения
138   Если (iter != run.begin() && (iter - 1)->overlaps(r))
139     Вызывает merge(--iter, r)
141   Иначе
141     Если (iter != run.end() && iter->overlaps(r))
142       Вызывает merge(iter, r)
144     Иначе
145       Вызывает run.insert(iter, r)
147 Иначе
149   Вызывает run.push_back(r)
```

<a id="sym-1749247"></a>

## boost::spirit::utility::impl::range_run::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/range_run.ipp, строка 156 · function

```
void boost::spirit::utility::impl::range_run::clear(range<CharT> const & r)
```

AST · строки 156–192

```
158 Вызывает BOOST_SPIRIT_ASSERT(r.is_valid())
159 Если (!run.empty())
161   Объявляет — iterator iter = std::lower_bound( run.begin(), run.end(), r, range_compare<CharT>() );
167   Объявляет — iterator left_iter;
169   Если ((iter != run.begin()) && (left_iter = (iter - 1))->includes(r.first))
172     Если (left_iter->last > r.last)
174       Объявляет — CharT save_last = left_iter->last;
175       Записывает в left_iter->last значение r.first-1
176       Вызывает run.insert(iter, range<CharT>(r.last+1, save_last))
177       Завершает вызов без значения
179     Иначе
181       Записывает в left_iter->last значение r.first-1
185   Объявляет — iterator i = iter;
186   Цикл с условием — while (i != run.end() && r.includes(*i))
187     Операция — i++
188   Если (i != run.end() && i->includes(r.last))
189     Записывает в i->first значение r.last+1
190   Вызывает run.erase(iter, i)
```

<a id="sym-1749248"></a>

## boost::spirit::utility::impl::range_run::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/range_run.ipp, строка 197 · function

```
void boost::spirit::utility::impl::range_run::clear()
```

Передаёт управление run.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 197–198

```
198 Вызывает run.clear()
```

<a id="sym-1749249"></a>

## boost::spirit::utility::impl::range_run::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/range_run.ipp, строка 203 · function

```
range_run<CharT>::const_iterator boost::spirit::utility::impl::range_run::begin() const
```

Возвращает результат run.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–204

```
204 Возвращает run.begin()
```

<a id="sym-1749250"></a>

## boost::spirit::utility::impl::range_run::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset/range_run.ipp, строка 209 · function

```
range_run<CharT>::const_iterator boost::spirit::utility::impl::range_run::end() const
```

Возвращает результат run.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–210

```
210 Возвращает run.end()
```

<a id="sym-1749251"></a>

## boost::spirit::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 27 · function

```
BOOST_SPIRIT_CLASSIC_NAMESPACE_BEGIN chset<CharT> boost::spirit::operator |(chset<CharT> const & a,chset<CharT> const & b)
```

AST · строки 27–30

```
29 Возвращает chset<CharT>(a) |= b
```

<a id="sym-1749252"></a>

## boost::spirit::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 35 · function

```
chset<CharT> boost::spirit::operator -(chset<CharT> const & a,chset<CharT> const & b)
```

AST · строки 35–38

```
37 Возвращает chset<CharT>(a) -= b
```

<a id="sym-1749253"></a>

## boost::spirit::operator ~

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 43 · function

```
chset<CharT> boost::spirit::operator ~(chset<CharT> const & a)
```

AST · строки 43–46

```
45 Возвращает chset<CharT>(a).inverse()
```

<a id="sym-1749254"></a>

## boost::spirit::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 51 · function

```
chset<CharT> boost::spirit::operator &(chset<CharT> const & a,chset<CharT> const & b)
```

AST · строки 51–54

```
53 Возвращает chset<CharT>(a) &= b
```

<a id="sym-1749255"></a>

## boost::spirit::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 59 · function

```
chset<CharT> boost::spirit::operator ^(chset<CharT> const & a,chset<CharT> const & b)
```

AST · строки 59–62

```
61 Возвращает chset<CharT>(a) ^= b
```

<a id="sym-1749256"></a>

## boost::spirit::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 71 · function

```
chset<CharT> boost::spirit::operator |(chset<CharT> const & a,range<CharT> const & b)
```

AST · строки 71–76

```
73 Объявляет — chset<CharT> a_(a);
74 Вызывает a_.set(b)
75 Возвращает a_
```

<a id="sym-1749257"></a>

## boost::spirit::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 81 · function

```
chset<CharT> boost::spirit::operator &(chset<CharT> const & a,range<CharT> const & b)
```

AST · строки 81–91

```
83 Объявляет — chset<CharT> a_(a);
84 Если (b.first != (std::numeric_limits<CharT>::min)())
85   Вызывает a_.clear(range<CharT>((std::numeric_limits<CharT>::min)(), b.first - 1))
87 Если (b.last != (std::numeric_limits<CharT>::max)())
88   Вызывает a_.clear(range<CharT>(b.last + 1, (std::numeric_limits<CharT>::max)()))
90 Возвращает a_
```

<a id="sym-1749258"></a>

## boost::spirit::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 96 · function

```
chset<CharT> boost::spirit::operator -(chset<CharT> const & a,range<CharT> const & b)
```

AST · строки 96–101

```
98 Объявляет — chset<CharT> a_(a);
99 Вызывает a_.clear(b)
100 Возвращает a_
```

<a id="sym-1749259"></a>

## boost::spirit::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 106 · function

```
chset<CharT> boost::spirit::operator ^(chset<CharT> const & a,range<CharT> const & b)
```

AST · строки 106–109

```
108 Возвращает a ^ chset<CharT>(b)
```

<a id="sym-1749260"></a>

## boost::spirit::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 114 · function

```
chset<CharT> boost::spirit::operator |(range<CharT> const & a,chset<CharT> const & b)
```

AST · строки 114–119

```
116 Объявляет — chset<CharT> b_(b);
117 Вызывает b_.set(a)
118 Возвращает b_
```

<a id="sym-1749261"></a>

## boost::spirit::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 124 · function

```
chset<CharT> boost::spirit::operator &(range<CharT> const & a,chset<CharT> const & b)
```

AST · строки 124–134

```
126 Объявляет — chset<CharT> b_(b);
127 Если (a.first != (std::numeric_limits<CharT>::min)())
128   Вызывает b_.clear(range<CharT>((std::numeric_limits<CharT>::min)(), a.first - 1))
130 Если (a.last != (std::numeric_limits<CharT>::max)())
131   Вызывает b_.clear(range<CharT>(a.last + 1, (std::numeric_limits<CharT>::max)()))
133 Возвращает b_
```

<a id="sym-1749262"></a>

## boost::spirit::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 139 · function

```
chset<CharT> boost::spirit::operator -(range<CharT> const & a,chset<CharT> const & b)
```

AST · строки 139–142

```
141 Возвращает chset<CharT>(a) - b
```

<a id="sym-1749263"></a>

## boost::spirit::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 147 · function

```
chset<CharT> boost::spirit::operator ^(range<CharT> const & a,chset<CharT> const & b)
```

AST · строки 147–150

```
149 Возвращает chset<CharT>(a) ^ b
```

<a id="sym-1749264"></a>

## boost::spirit::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 159 · function

```
chset<CharT> boost::spirit::operator |(chset<CharT> const & a,CharT b)
```

AST · строки 159–162

```
161 Возвращает a | chset<CharT>(b)
```

<a id="sym-1749265"></a>

## boost::spirit::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 167 · function

```
chset<CharT> boost::spirit::operator &(chset<CharT> const & a,CharT b)
```

AST · строки 167–170

```
169 Возвращает a & chset<CharT>(b)
```

<a id="sym-1749266"></a>

## boost::spirit::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 175 · function

```
chset<CharT> boost::spirit::operator -(chset<CharT> const & a,CharT b)
```

AST · строки 175–178

```
177 Возвращает a - chset<CharT>(b)
```

<a id="sym-1749267"></a>

## boost::spirit::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 183 · function

```
chset<CharT> boost::spirit::operator ^(chset<CharT> const & a,CharT b)
```

AST · строки 183–186

```
185 Возвращает a ^ chset<CharT>(b)
```

<a id="sym-1749268"></a>

## boost::spirit::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 191 · function

```
chset<CharT> boost::spirit::operator |(CharT a,chset<CharT> const & b)
```

AST · строки 191–194

```
193 Возвращает chset<CharT>(a) | b
```

<a id="sym-1749269"></a>

## boost::spirit::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 199 · function

```
chset<CharT> boost::spirit::operator &(CharT a,chset<CharT> const & b)
```

AST · строки 199–202

```
201 Возвращает chset<CharT>(a) & b
```

<a id="sym-1749270"></a>

## boost::spirit::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 207 · function

```
chset<CharT> boost::spirit::operator -(CharT a,chset<CharT> const & b)
```

AST · строки 207–210

```
209 Возвращает chset<CharT>(a) - b
```

<a id="sym-1749271"></a>

## boost::spirit::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 215 · function

```
chset<CharT> boost::spirit::operator ^(CharT a,chset<CharT> const & b)
```

AST · строки 215–218

```
217 Возвращает chset<CharT>(a) ^ b
```

<a id="sym-1749272"></a>

## boost::spirit::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 227 · function

```
chset<CharT> boost::spirit::operator |(chset<CharT> const & a,chlit<CharT> const & b)
```

AST · строки 227–230

```
229 Возвращает a | chset<CharT>(b.ch)
```

<a id="sym-1749273"></a>

## boost::spirit::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 235 · function

```
chset<CharT> boost::spirit::operator &(chset<CharT> const & a,chlit<CharT> const & b)
```

AST · строки 235–238

```
237 Возвращает a & chset<CharT>(b.ch)
```

<a id="sym-1749274"></a>

## boost::spirit::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 243 · function

```
chset<CharT> boost::spirit::operator -(chset<CharT> const & a,chlit<CharT> const & b)
```

AST · строки 243–246

```
245 Возвращает a - chset<CharT>(b.ch)
```

<a id="sym-1749275"></a>

## boost::spirit::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 251 · function

```
chset<CharT> boost::spirit::operator ^(chset<CharT> const & a,chlit<CharT> const & b)
```

AST · строки 251–254

```
253 Возвращает a ^ chset<CharT>(b.ch)
```

<a id="sym-1749276"></a>

## boost::spirit::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 259 · function

```
chset<CharT> boost::spirit::operator |(chlit<CharT> const & a,chset<CharT> const & b)
```

AST · строки 259–262

```
261 Возвращает chset<CharT>(a.ch) | b
```

<a id="sym-1749277"></a>

## boost::spirit::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 267 · function

```
chset<CharT> boost::spirit::operator &(chlit<CharT> const & a,chset<CharT> const & b)
```

AST · строки 267–270

```
269 Возвращает chset<CharT>(a.ch) & b
```

<a id="sym-1749278"></a>

## boost::spirit::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 275 · function

```
chset<CharT> boost::spirit::operator -(chlit<CharT> const & a,chset<CharT> const & b)
```

AST · строки 275–278

```
277 Возвращает chset<CharT>(a.ch) - b
```

<a id="sym-1749279"></a>

## boost::spirit::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 283 · function

```
chset<CharT> boost::spirit::operator ^(chlit<CharT> const & a,chset<CharT> const & b)
```

AST · строки 283–286

```
285 Возвращает chset<CharT>(a.ch) ^ b
```

<a id="sym-1749280"></a>

## boost::spirit::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 295 · function

```
chset<CharT> boost::spirit::operator |(chset<CharT> const & a,negated_char_parser<range<CharT>> const & b)
```

AST · строки 295–298

```
297 Возвращает a | chset<CharT>(b)
```

<a id="sym-1749281"></a>

## boost::spirit::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 303 · function

```
chset<CharT> boost::spirit::operator &(chset<CharT> const & a,negated_char_parser<range<CharT>> const & b)
```

AST · строки 303–306

```
305 Возвращает a & chset<CharT>(b)
```

<a id="sym-1749282"></a>

## boost::spirit::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 311 · function

```
chset<CharT> boost::spirit::operator -(chset<CharT> const & a,negated_char_parser<range<CharT>> const & b)
```

AST · строки 311–314

```
313 Возвращает a - chset<CharT>(b)
```

<a id="sym-1749283"></a>

## boost::spirit::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 319 · function

```
chset<CharT> boost::spirit::operator ^(chset<CharT> const & a,negated_char_parser<range<CharT>> const & b)
```

AST · строки 319–322

```
321 Возвращает a ^ chset<CharT>(b)
```

<a id="sym-1749284"></a>

## boost::spirit::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 327 · function

```
chset<CharT> boost::spirit::operator |(negated_char_parser<range<CharT>> const & a,chset<CharT> const & b)
```

AST · строки 327–330

```
329 Возвращает chset<CharT>(a) | b
```

<a id="sym-1749285"></a>

## boost::spirit::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 335 · function

```
chset<CharT> boost::spirit::operator &(negated_char_parser<range<CharT>> const & a,chset<CharT> const & b)
```

AST · строки 335–338

```
337 Возвращает chset<CharT>(a) & b
```

<a id="sym-1749286"></a>

## boost::spirit::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 343 · function

```
chset<CharT> boost::spirit::operator -(negated_char_parser<range<CharT>> const & a,chset<CharT> const & b)
```

AST · строки 343–346

```
345 Возвращает chset<CharT>(a) - b
```

<a id="sym-1749287"></a>

## boost::spirit::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 351 · function

```
chset<CharT> boost::spirit::operator ^(negated_char_parser<range<CharT>> const & a,chset<CharT> const & b)
```

AST · строки 351–354

```
353 Возвращает chset<CharT>(a) ^ b
```

<a id="sym-1749288"></a>

## boost::spirit::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 363 · function

```
chset<CharT> boost::spirit::operator |(chset<CharT> const & a,negated_char_parser<chlit<CharT>> const & b)
```

AST · строки 363–366

```
365 Возвращает a | chset<CharT>(b)
```

<a id="sym-1749289"></a>

## boost::spirit::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 371 · function

```
chset<CharT> boost::spirit::operator &(chset<CharT> const & a,negated_char_parser<chlit<CharT>> const & b)
```

AST · строки 371–374

```
373 Возвращает a & chset<CharT>(b)
```

<a id="sym-1749290"></a>

## boost::spirit::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 379 · function

```
chset<CharT> boost::spirit::operator -(chset<CharT> const & a,negated_char_parser<chlit<CharT>> const & b)
```

AST · строки 379–382

```
381 Возвращает a - chset<CharT>(b)
```

<a id="sym-1749291"></a>

## boost::spirit::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 387 · function

```
chset<CharT> boost::spirit::operator ^(chset<CharT> const & a,negated_char_parser<chlit<CharT>> const & b)
```

AST · строки 387–390

```
389 Возвращает a ^ chset<CharT>(b)
```

<a id="sym-1749292"></a>

## boost::spirit::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 395 · function

```
chset<CharT> boost::spirit::operator |(negated_char_parser<chlit<CharT>> const & a,chset<CharT> const & b)
```

AST · строки 395–398

```
397 Возвращает chset<CharT>(a) | b
```

<a id="sym-1749293"></a>

## boost::spirit::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 403 · function

```
chset<CharT> boost::spirit::operator &(negated_char_parser<chlit<CharT>> const & a,chset<CharT> const & b)
```

AST · строки 403–406

```
405 Возвращает chset<CharT>(a) & b
```

<a id="sym-1749294"></a>

## boost::spirit::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 411 · function

```
chset<CharT> boost::spirit::operator -(negated_char_parser<chlit<CharT>> const & a,chset<CharT> const & b)
```

AST · строки 411–414

```
413 Возвращает chset<CharT>(a) - b
```

<a id="sym-1749295"></a>

## boost::spirit::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 419 · function

```
chset<CharT> boost::spirit::operator ^(negated_char_parser<chlit<CharT>> const & a,chset<CharT> const & b)
```

AST · строки 419–422

```
421 Возвращает chset<CharT>(a) ^ b
```

<a id="sym-1749296"></a>

## boost::spirit::impl::full

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 437 · function

```
BOOST_SPIRIT_CLASSIC_NS::range<CharT> const & boost::spirit::impl::full()
```

AST · строки 437–443

```
439 Объявляет — static BOOST_SPIRIT_CLASSIC_NS::range<CharT> full_( (std::numeric_limits<CharT>::min)(), (std::numeric_limits<CharT>::max)());
442 Возвращает full_
```

<a id="sym-1749297"></a>

## boost::spirit::impl::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 447 · function

```
BOOST_SPIRIT_CLASSIC_NS::range<CharT> const & boost::spirit::impl::empty()
```

AST · строки 447–451

```
449 Объявляет — static BOOST_SPIRIT_CLASSIC_NS::range<CharT> empty_;
450 Возвращает empty_
```

<a id="sym-1749298"></a>

## boost::spirit::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 457 · function

```
chset<CharT> boost::spirit::operator |(chset<CharT> const &,anychar_parser)
```

AST · строки 457–460

```
459 Возвращает chset<CharT>(impl::full<CharT>())
```

<a id="sym-1749299"></a>

## boost::spirit::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 465 · function

```
chset<CharT> boost::spirit::operator &(chset<CharT> const & a,anychar_parser)
```

AST · строки 465–468

```
467 Возвращает a
```

<a id="sym-1749300"></a>

## boost::spirit::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 473 · function

```
chset<CharT> boost::spirit::operator -(chset<CharT> const &,anychar_parser)
```

AST · строки 473–476

```
475 Возвращает chset<CharT>()
```

<a id="sym-1749301"></a>

## boost::spirit::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 481 · function

```
chset<CharT> boost::spirit::operator ^(chset<CharT> const & a,anychar_parser)
```

AST · строки 481–484

```
483 Возвращает ~a
```

<a id="sym-1749302"></a>

## boost::spirit::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 489 · function

```
chset<CharT> boost::spirit::operator |(anychar_parser,chset<CharT> const &)
```

AST · строки 489–492

```
491 Возвращает chset<CharT>(impl::full<CharT>())
```

<a id="sym-1749303"></a>

## boost::spirit::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 497 · function

```
chset<CharT> boost::spirit::operator &(anychar_parser,chset<CharT> const & b)
```

AST · строки 497–500

```
499 Возвращает b
```

<a id="sym-1749304"></a>

## boost::spirit::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 505 · function

```
chset<CharT> boost::spirit::operator -(anychar_parser,chset<CharT> const & b)
```

AST · строки 505–508

```
507 Возвращает ~b
```

<a id="sym-1749305"></a>

## boost::spirit::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 513 · function

```
chset<CharT> boost::spirit::operator ^(anychar_parser,chset<CharT> const & b)
```

AST · строки 513–516

```
515 Возвращает ~b
```

<a id="sym-1749306"></a>

## boost::spirit::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 525 · function

```
chset<CharT> boost::spirit::operator |(chset<CharT> const & a,nothing_parser)
```

AST · строки 525–528

```
527 Возвращает a
```

<a id="sym-1749307"></a>

## boost::spirit::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 533 · function

```
chset<CharT> boost::spirit::operator &(chset<CharT> const &,nothing_parser)
```

AST · строки 533–536

```
535 Возвращает impl::empty<CharT>()
```

<a id="sym-1749308"></a>

## boost::spirit::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 541 · function

```
chset<CharT> boost::spirit::operator -(chset<CharT> const & a,nothing_parser)
```

AST · строки 541–544

```
543 Возвращает a
```

<a id="sym-1749309"></a>

## boost::spirit::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 549 · function

```
chset<CharT> boost::spirit::operator ^(chset<CharT> const & a,nothing_parser)
```

AST · строки 549–552

```
551 Возвращает a
```

<a id="sym-1749310"></a>

## boost::spirit::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 557 · function

```
chset<CharT> boost::spirit::operator |(nothing_parser,chset<CharT> const & b)
```

AST · строки 557–560

```
559 Возвращает b
```

<a id="sym-1749311"></a>

## boost::spirit::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 565 · function

```
chset<CharT> boost::spirit::operator &(nothing_parser,chset<CharT> const &)
```

AST · строки 565–568

```
567 Возвращает impl::empty<CharT>()
```

<a id="sym-1749312"></a>

## boost::spirit::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 573 · function

```
chset<CharT> boost::spirit::operator -(nothing_parser,chset<CharT> const &)
```

AST · строки 573–576

```
575 Возвращает impl::empty<CharT>()
```

<a id="sym-1749313"></a>

## boost::spirit::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/chset_operators.ipp, строка 581 · function

```
chset<CharT> boost::spirit::operator ^(nothing_parser,chset<CharT> const & b)
```

AST · строки 581–584

```
583 Возвращает b
```

<a id="sym-1749314"></a>

## boost::spirit::impl::select_confix_parse_lexeme::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/confix.ipp, строка 56 · function

```
parser_result<ParserT,ScannerT>::type boost::spirit::impl::select_confix_parse_lexeme::parse(ParserT const & p,ScannerT const & scan)
```

AST · строки 56–60

```
58 Операция — typedef typename parser_result<ParserT, ScannerT>::type result_t;
59 Возвращает contiguous_parser_parse<result_t>(p, scan, scan)
```

<a id="sym-1749315"></a>

## boost::spirit::impl::select_confix_parse_lexeme::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/confix.ipp, строка 68 · function

```
parser_result<ParserT,ScannerT>::type boost::spirit::impl::select_confix_parse_lexeme::parse(ParserT const & p,ScannerT const & scan)
```

Возвращает результат p.parse с аргументами scan. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает p.parse(scan)
```

<a id="sym-1749316"></a>

## boost::spirit::impl::select_confix_parse_refactor::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/confix.ipp, строка 88 · function

```
parser_result<ParserT,ScannerT>::type boost::spirit::impl::select_confix_parse_refactor::parse(LexemeT const &,ParserT const & this_,ScannerT const & scan,OpenT const & open,ExprT const & expr,CloseT const & close)
```

AST · строки 88–100

```
92 Операция — typedef refactor_action_gen<refactor_unary_gen<> > refactor_t;
93 Объявляет — const refactor_t refactor_body_d = refactor_t(refactor_unary_d);
95 Возвращает select_confix_parse_lexeme<LexemeT>::parse(( open >> (this_ | refactor_body_d[expr - close]) >> close ), scan)
```

<a id="sym-1749317"></a>

## boost::spirit::impl::select_confix_parse_refactor::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/confix.ipp, строка 111 · function

```
parser_result<ParserT,ScannerT>::type boost::spirit::impl::select_confix_parse_refactor::parse(LexemeT const &,ParserT const &,ScannerT const & scan,OpenT const & open,ExprT const & expr,CloseT const & close)
```

AST · строки 111–123

```
115 Операция — typedef refactor_action_gen<refactor_unary_gen<> > refactor_t;
116 Объявляет — const refactor_t refactor_body_d = refactor_t(refactor_unary_d);
118 Возвращает select_confix_parse_lexeme<LexemeT>::parse(( open >> refactor_body_d[expr - close] >> close ), scan)
```

<a id="sym-1749318"></a>

## boost::spirit::impl::select_confix_parse_no_refactor::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/confix.ipp, строка 140 · function

```
parser_result<ParserT,ScannerT>::type boost::spirit::impl::select_confix_parse_no_refactor::parse(LexemeT const &,ParserT const & this_,ScannerT const & scan,OpenT const & open,ExprT const & expr,CloseT const & close)
```

AST · строки 140–149

```
144 Возвращает select_confix_parse_lexeme<LexemeT>::parse(( open >> (this_ | (expr - close)) >> close ), scan)
```

<a id="sym-1749319"></a>

## boost::spirit::impl::select_confix_parse_no_refactor::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/confix.ipp, строка 160 · function

```
parser_result<ParserT,ScannerT>::type boost::spirit::impl::select_confix_parse_no_refactor::parse(LexemeT const &,ParserT const &,ScannerT const & scan,OpenT const & open,ExprT const & expr,CloseT const & close)
```

AST · строки 160–169

```
164 Возвращает select_confix_parse_lexeme<LexemeT>::parse(( open >> (expr - close) >> close ), scan)
```

<a id="sym-1749320"></a>

## boost::spirit::impl::confix_parser_type::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/confix.ipp, строка 184 · function

```
parser_result<ParserT,ScannerT>::type boost::spirit::impl::confix_parser_type::parse(NestedT const &,LexemeT const & lexeme,ParserT const & this_,ScannerT const & scan,OpenT const & open,ExprT const & expr,CloseT const & close)
```

AST · строки 184–191

```
189 Возвращает select_confix_parse_refactor<NestedT>:: parse(lexeme, this_, scan, open, expr, close)
```

<a id="sym-1749321"></a>

## boost::spirit::impl::confix_parser_type::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/confix.ipp, строка 203 · function

```
parser_result<ParserT,ScannerT>::type boost::spirit::impl::confix_parser_type::parse(NestedT const &,LexemeT const & lexeme,ParserT const & this_,ScannerT const & scan,OpenT const & open,ExprT const & expr,CloseT const & close)
```

AST · строки 203–210

```
208 Возвращает select_confix_parse_no_refactor<NestedT>:: parse(lexeme, this_, scan, open, expr, close)
```

<a id="sym-1749322"></a>

## boost::spirit::impl::escape_char_action_parse::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/escape_char.ipp, строка 45 · function

```
parser_result<ParserT,ScannerT>::type boost::spirit::impl::escape_char_action_parse::parse(ScannerT const & scan,ParserT const & p)
```

AST · строки 45–167

```
48 Операция — typedef CharT char_t;
49 Операция — typedef typename ScannerT::iterator_t iterator_t;
50 Операция — typedef typename parser_result<ParserT, ScannerT>::type result_t;
52 Если (scan.first != scan.last)
54   Объявляет — iterator_t save = scan.first;
55   Если (result_t hit = p.subject().parse(scan))
57     Объявляет — char_t unescaped;
59     Записывает в scan.first значение save
60     Если (*scan.first == '\\')
62       Операция — ++scan.first
63       Выбор ветви — switch (*scan.first)
64         Ветка 'b'
64           Записывает в unescaped значение '\b'
64           Операция — ++scan.first
64           Выходит из ближайшего цикла или switch — break;
65         Ветка 't'
65           Записывает в unescaped значение '\t'
65           Операция — ++scan.first
65           Выходит из ближайшего цикла или switch — break;
66         Ветка 'n'
66           Записывает в unescaped значение '\n'
66           Операция — ++scan.first
66           Выходит из ближайшего цикла или switch — break;
67         Ветка 'f'
67           Записывает в unescaped значение '\f'
67           Операция — ++scan.first
67           Выходит из ближайшего цикла или switch — break;
68         Ветка 'r'
68           Записывает в unescaped значение '\r'
68           Операция — ++scan.first
68           Выходит из ближайшего цикла или switch — break;
69         Ветка '"'
69           Записывает в unescaped значение '"'
69           Операция — ++scan.first
69           Выходит из ближайшего цикла или switch — break;
70         Ветка '\''
70           Записывает в unescaped значение '\''
70           Операция — ++scan.first
70           Выходит из ближайшего цикла или switch — break;
71         Ветка '\\'
71           Записывает в unescaped значение '\\'
71           Операция — ++scan.first
71           Выходит из ближайшего цикла или switch — break;
73         Ветка 'x'
73         Ветка 'X'
75           Объявляет — char_t hex = 0;
76           Объявляет — char_t const lim = (std::numeric_limits<char_t>::max)() >> 4;
79           Операция — ++scan.first
80           Цикл с условием — while (scan.first != scan.last)
82             Объявляет — char_t c = *scan.first;
83             Если (hex > lim && impl::isxdigit_(c))
86               Записывает в scan.first значение save
87               Возвращает scan.no_match()
89             Если (impl::isdigit_(c))
91               Обновляет hex операцией <<= с 4
92               Обновляет hex операцией |= с c - '0'
93               Операция — ++scan.first
95             Иначе
95               Если (impl::isxdigit_(c))
97                 Обновляет hex операцией <<= с 4
98                 Записывает в c значение impl::toupper_(c)
99                 Обновляет hex операцией |= с c - 'A' + 0xA
100                 Операция — ++scan.first
102               Иначе
104                 Выходит из ближайшего цикла или switch — break;
107           Записывает в unescaped значение hex
109           Выходит из ближайшего цикла или switch — break;
111         Ветка '0'
111         Ветка '1'
111         Ветка '2'
111         Ветка '3'
112         Ветка '4'
112         Ветка '5'
112         Ветка '6'
112         Ветка '7'
114           Объявляет — char_t oct = 0;
115           Объявляет — char_t const lim = (std::numeric_limits<char_t>::max)() >> 3;
117           Цикл с условием — while (scan.first != scan.last)
119             Объявляет — char_t c = *scan.first;
120             Если (oct > lim && (c >= '0' && c <= '7'))
123               Записывает в scan.first значение save
124               Возвращает scan.no_match()
127             Если (c >= '0' && c <= '7')
129               Обновляет oct операцией <<= с 3
130               Обновляет oct операцией |= с c - '0'
131               Операция — ++scan.first
133             Иначе
135               Выходит из ближайшего цикла или switch — break;
138           Записывает в unescaped значение oct
140           Выходит из ближайшего цикла или switch — break;
142         Ветка default
143           Если (Flags & c_escapes)
146             Записывает в scan.first значение save
147             Возвращает scan.no_match()
149           Иначе
151             Записывает в unescaped значение *scan.first
152             Операция — ++scan.first
154           Выходит из ближайшего цикла или switch — break;
157     Иначе
158       Записывает в unescaped значение *scan.first
159       Операция — ++scan.first
162     Вызывает scan.do_action(p.predicate(), unescaped, save, scan.first)
163     Возвращает hit
166 Возвращает scan.no_match()
```

<a id="sym-1749323"></a>

## boost::spirit::impl::escape_char_parse::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/escape_char.ipp, строка 179 · function

```
parser_result<ParserT,ScannerT>::type boost::spirit::impl::escape_char_parse::parse(ScannerT const & scan,ParserT const &)
```

AST · строки 179–212

```
181 Операция — typedef uint_parser<CharT, 8, 1, std::numeric_limits<CharT>::digits / 3 + 1 > oct_parser_t;
186 Операция — typedef uint_parser<CharT, 16, 1, std::numeric_limits<CharT>::digits / 4 + 1 > hex_parser_t;
192 Операция — typedef alternative<difference<anychar_parser, chlit<CharT> >, sequence<chlit<CharT>, alternative<alternative<oct_parser_t, sequence<inhibit_case<chlit<CharT> >, hex_parser_t > >, difference<difference<anychar_parser, inhibit_case<chlit<CharT> > >, oct_parser_t > > > > parser_t;
199 Объявляет — static parser_t p = ( (anychar_p - chlit<CharT>(CharT('\\'))) | (chlit<CharT>(CharT('\\')) >> ( oct_parser_t() | as_lower_d[chlit<CharT>(CharT('x'))] >> hex_parser_t() | (anychar_p - as_lower_d[chlit<CharT>(CharT('x'))] - oct_parser_t()) ) ));
208 Вызывает BOOST_SPIRIT_DEBUG_TRACE_NODE(p, (BOOST_SPIRIT_DEBUG_FLAGS & BOOST_SPIRIT_DEBUG_FLAGS_ESCAPE_CHAR) != 0)
211 Возвращает p.parse(scan)
```

<a id="sym-1749324"></a>

## boost::spirit::impl::select_list_parse_refactor::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/lists.ipp, строка 44 · function

```
parser_result<ParserT,ScannerT>::type boost::spirit::impl::select_list_parse_refactor::parse(ScannerT const & scan,ParserT const &,ItemT const & item,DelimT const & delim,EndT const & end)
```

AST · строки 44–55

```
47 Операция — typedef refactor_action_gen<refactor_unary_gen<> > refactor_t;
48 Объявляет — const refactor_t refactor_item_d = refactor_t(refactor_unary_d);
50 Возвращает ( refactor_item_d[item - (end | delim)] >> *(delim >> refactor_item_d[item - (end | delim)]) >> !(delim >> end) ).parse(scan)
```

<a id="sym-1749325"></a>

## boost::spirit::impl::select_list_parse_refactor::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/lists.ipp, строка 67 · function

```
parser_result<ParserT,ScannerT>::type boost::spirit::impl::select_list_parse_refactor::parse(ScannerT const & scan,ParserT const &,ItemT const & item,DelimT const & delim,no_list_endtoken const &)
```

AST · строки 67–77

```
70 Операция — typedef refactor_action_gen<refactor_unary_gen<> > refactor_t;
71 Объявляет — const refactor_t refactor_item_d = refactor_t(refactor_unary_d);
73 Возвращает ( refactor_item_d[item - delim] >> *(delim >> refactor_item_d[item - delim]) ).parse(scan)
```

<a id="sym-1749326"></a>

## boost::spirit::impl::select_list_parse_no_refactor::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/lists.ipp, строка 95 · function

```
parser_result<ParserT,ScannerT>::type boost::spirit::impl::select_list_parse_no_refactor::parse(ScannerT const & scan,ParserT const &,ItemT const & item,DelimT const & delim,EndT const & end)
```

AST · строки 95–103

```
98 Возвращает ( (item - (end | delim)) >> *(delim >> (item - (end | delim))) >> !(delim >> end) ).parse(scan)
```

<a id="sym-1749327"></a>

## boost::spirit::impl::select_list_parse_no_refactor::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/lists.ipp, строка 115 · function

```
parser_result<ParserT,ScannerT>::type boost::spirit::impl::select_list_parse_no_refactor::parse(ScannerT const & scan,ParserT const &,ItemT const & item,DelimT const & delim,no_list_endtoken const &)
```

AST · строки 115–122

```
118 Возвращает ( (item - delim) >> *(delim >> (item - delim)) ).parse(scan)
```

<a id="sym-1749328"></a>

## boost::spirit::impl::list_parser_type::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/lists.ipp, строка 136 · function

```
parser_result<ParserT,ScannerT>::type boost::spirit::impl::list_parser_type::parse(ScannerT const & scan,ParserT const & p,ItemT const & item,DelimT const & delim,EndT const & end)
```

AST · строки 136–141

```
139 Возвращает select_list_parse_refactor<EndT>:: parse(scan, p, item, delim, end)
```

<a id="sym-1749329"></a>

## boost::spirit::impl::list_parser_type::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/lists.ipp, строка 152 · function

```
parser_result<ParserT,ScannerT>::type boost::spirit::impl::list_parser_type::parse(ScannerT const & scan,ParserT const & p,ItemT const & item,DelimT const & delim,EndT const & end)
```

AST · строки 152–157

```
155 Возвращает select_list_parse_no_refactor<EndT>:: parse(scan, p, item, delim, end)
```

<a id="sym-1749330"></a>

## boost::spirit::impl::rx_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/regex.ipp, строка 24 · function

```
const char * boost::spirit::impl::rx_prefix(char)
```

AST · строки 24–24

```
24 Возвращает "\\A"
```

<a id="sym-1749331"></a>

## boost::spirit::impl::rx_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/regex.ipp, строка 25 · function

```
const wchar_t * boost::spirit::impl::rx_prefix(wchar_t)
```

AST · строки 25–25

```
25 Возвращает L"\\A"
```

<a id="sym-1749332"></a>

## boost::spirit::impl::rx_parser::rx_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/regex.ipp, строка 39 · function

```
boost::spirit::impl::rx_parser::rx_parser(CharT const * first,CharT const * last)
```

AST · строки 39–42

```
41 Записывает в rxstr значение string_t(rx_prefix(CharT())) + string_t(first, last)
```

<a id="sym-1749333"></a>

## boost::spirit::impl::rx_parser::rx_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/regex.ipp, строка 44 · function

```
boost::spirit::impl::rx_parser::rx_parser(CharT const * first)
```

AST · строки 44–48

```
46 Записывает в rxstr значение string_t(rx_prefix(CharT())) + string_t(first, impl::get_last(first))
```

<a id="sym-1749334"></a>

## boost::spirit::impl::rx_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/impl/regex.ipp, строка 52 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::impl::rx_parser::parse(ScannerT const & scan) const
```

AST · строки 52–64

```
54 Объявляет — boost::match_results<typename ScannerT::iterator_t> what;
55 Вызывает boost::regex_search(scan.first, scan.last, what, rxstr, boost::match_default)
58 Если (!what[0].matched)
59   Возвращает scan.no_match()
61 Записывает в scan.first значение what[0].second
62 Возвращает scan.create_match(what[0].length(), nil_t(), what[0].first, scan.first)
```

<a id="sym-1749335"></a>

## boost::spirit::list_parser::list_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/lists.hpp, строка 107 · function

```
boost::spirit::list_parser::list_parser(ItemT const & item_,DelimT const & delim_,EndT const & end_=no_list_endtoken ())
```

AST · строки 107–110

```
109 Инициализирует — : item(item_), delim(delim_), end(end_)
110 Пустое тело функции.
```

<a id="sym-1749336"></a>

## boost::spirit::list_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/lists.hpp, строка 114 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::list_parser::parse(ScannerT const & scan) const
```

AST · строки 114–118

```
116 Возвращает impl::list_parser_type<CategoryT> ::parse(scan, *this, item, delim, end)
```

<a id="sym-1749337"></a>

## boost::spirit::list_parser_gen::list_parser_gen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/lists.hpp, строка 174 · function

```
boost::spirit::list_parser_gen::list_parser_gen()
```

AST · строки 174–177

```
175 Инициализирует — : list_parser<kleene_star<anychar_parser>, chlit<CharT> > (*anychar_p, chlit<CharT>(','))
177 Пустое тело функции.
```

<a id="sym-1749338"></a>

## boost::spirit::list_parser_gen::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/lists.hpp, строка 196 · function

```
list_parser<kleene_star<anychar_parser>,typename as_parser<DelimT>::type,no_list_endtoken,unary_parser_category> boost::spirit::list_parser_gen::operator ()(DelimT const & delim_) const
```

AST · строки 196–206

```
198 Операция — typedef kleene_star<anychar_parser> item_t;
199 Операция — typedef typename as_parser<DelimT>::type delim_t;
201 Операция — typedef list_parser<item_t, delim_t, no_list_endtoken, unary_parser_category> return_t;
205 Возвращает return_t(*anychar_p, as_parser<DelimT>::convert(delim_))
```

<a id="sym-1749339"></a>

## boost::spirit::list_parser_gen::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/lists.hpp, строка 215 · function

```
list_parser<typename as_parser<ItemT>::type,typename as_parser<DelimT>::type,no_list_endtoken,typename as_parser<ItemT>::type::parser_category_t> boost::spirit::list_parser_gen::operator ()(ItemT const & item_,DelimT const & delim_) const
```

AST с фрагментами · строки 215–227

```
217 Операция — typedef typename as_parser<ItemT>::type item_t;
218 Операция — typedef typename as_parser<DelimT>::type delim_t;
219 Операция — typedef list_parser<item_t, delim_t, no_list_endtoken, BOOST_DEDUCED_TYPENAME item_t::parser_category_t> return_t;
223 Возвращает return_t( as_parser<ItemT>::convert(item_), as_parser<DelimT>::convert(delim_) )
```

<a id="sym-1749340"></a>

## boost::spirit::list_parser_gen::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/lists.hpp, строка 241 · function

```
boost::spirit::list_parser_gen::operator ()(ItemT const & item_,DelimT const & delim_,EndT const & end_) const
```

AST с фрагментами · строки 241–257

```
244 Операция — typedef typename as_parser<ItemT>::type item_t;
245 Операция — typedef typename as_parser<DelimT>::type delim_t;
246 Операция — typedef typename as_parser<EndT>::type end_t;
248 Операция — typedef list_parser<item_t, delim_t, end_t, BOOST_DEDUCED_TYPENAME item_t::parser_category_t> return_t;
252 Возвращает return_t( as_parser<ItemT>::convert(item_), as_parser<DelimT>::convert(delim_), as_parser<EndT>::convert(end_) )
```

<a id="sym-1749341"></a>

## boost::spirit::list_parser_gen::direct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/lists.hpp, строка 276 · function

```
list_parser<typename as_parser<ItemT>::type,typename as_parser<DelimT>::type,no_list_endtoken,plain_parser_category> boost::spirit::list_parser_gen::direct(ItemT const & item_,DelimT const & delim_) const
```

AST · строки 276–288

```
278 Операция — typedef typename as_parser<ItemT>::type item_t;
279 Операция — typedef typename as_parser<DelimT>::type delim_t;
280 Операция — typedef list_parser<item_t, delim_t, no_list_endtoken, plain_parser_category> return_t;
284 Возвращает return_t( as_parser<ItemT>::convert(item_), as_parser<DelimT>::convert(delim_) )
```

<a id="sym-1749342"></a>

## boost::spirit::list_parser_gen::direct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/lists.hpp, строка 302 · function

```
list_parser<typename as_parser<ItemT>::type,typename as_parser<DelimT>::type,typename as_parser<EndT>::type,plain_parser_category> boost::spirit::list_parser_gen::direct(ItemT const & item_,DelimT const & delim_,EndT const & end_) const
```

AST · строки 302–318

```
305 Операция — typedef typename as_parser<ItemT>::type item_t;
306 Операция — typedef typename as_parser<DelimT>::type delim_t;
307 Операция — typedef typename as_parser<EndT>::type end_t;
309 Операция — typedef list_parser<item_t, delim_t, end_t, plain_parser_category> return_t;
313 Возвращает return_t( as_parser<ItemT>::convert(item_), as_parser<DelimT>::convert(delim_), as_parser<EndT>::convert(end_) )
```

<a id="sym-1749343"></a>

## boost::spirit::fixed_loop::fixed_loop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/loops.hpp, строка 52 · function

```
boost::spirit::fixed_loop::fixed_loop(ParserT const & subject_,ExactT const & exact)
```

AST · строки 52–53

```
53 Инициализирует — : base_t(subject_), m_exact(exact)
53 Пустое тело функции.
```

<a id="sym-1749344"></a>

## boost::spirit::fixed_loop::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/loops.hpp, строка 57 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::fixed_loop::parse(ScannerT const & scan) const
```

AST · строки 57–76

```
59 Операция — typedef typename parser_result<self_t, ScannerT>::type result_t;
60 Объявляет — result_t hit = scan.empty_match();
61 Объявляет — std::size_t n = m_exact;
63 Цикл — for (std::size_t i = 0; i < n; ++i)
65   Если (result_t next = this->subject().parse(scan))
67     Вызывает scan.concat_match(hit, next)
69   Иначе
71     Возвращает scan.no_match()
75 Возвращает hit
```

<a id="sym-1749345"></a>

## boost::spirit::finite_loop::finite_loop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/loops.hpp, строка 117 · function

```
boost::spirit::finite_loop::finite_loop(ParserT const & subject_,MinT const & min,MaxT const & max)
```

AST · строки 117–118

```
118 Инициализирует — : base_t(subject_), m_min(min), m_max(max)
118 Пустое тело функции.
```

<a id="sym-1749346"></a>

## boost::spirit::finite_loop::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/loops.hpp, строка 122 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::finite_loop::parse(ScannerT const & scan) const
```

AST · строки 122–153

```
124 Вызывает BOOST_SPIRIT_ASSERT(m_min <= m_max)
125 Операция — typedef typename parser_result<self_t, ScannerT>::type result_t;
126 Объявляет — result_t hit = scan.empty_match();
128 Объявляет — std::size_t n1 = m_min;
129 Объявляет — std::size_t n2 = m_max;
131 Цикл — for (std::size_t i = 0; i < n2; ++i)
133   Объявляет — typename ScannerT::iterator_t save = scan.first;
134   Объявляет — result_t next = this->subject().parse(scan);
136   Если (!next)
138     Если (i >= n1)
140       Записывает в scan.first значение save
141       Выходит из ближайшего цикла или switch — break;
143     Иначе
145       Возвращает scan.no_match()
149   Вызывает scan.concat_match(hit, next)
152 Возвращает hit
```

<a id="sym-1749347"></a>

## boost::spirit::infinite_loop::infinite_loop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/loops.hpp, строка 200 · function

```
boost::spirit::infinite_loop::infinite_loop(ParserT const & subject_,MinT const & min,more_t const &)
```

AST · строки 200–205

```
205 Инициализирует — : base_t(subject_), m_min(min)
205 Пустое тело функции.
```

<a id="sym-1749348"></a>

## boost::spirit::infinite_loop::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/loops.hpp, строка 209 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::infinite_loop::parse(ScannerT const & scan) const
```

AST · строки 209–237

```
211 Операция — typedef typename parser_result<self_t, ScannerT>::type result_t;
212 Объявляет — result_t hit = scan.empty_match();
213 Объявляет — std::size_t n = m_min;
215 Цикл — for (std::size_t i = 0; ; ++i)
217   Объявляет — typename ScannerT::iterator_t save = scan.first;
218   Объявляет — result_t next = this->subject().parse(scan);
220   Если (!next)
222     Если (i >= n)
224       Записывает в scan.first значение save
225       Выходит из ближайшего цикла или switch — break;
227     Иначе
229       Возвращает scan.no_match()
233   Вызывает scan.concat_match(hit, next)
236 Возвращает hit
```

<a id="sym-1749349"></a>

## boost::spirit::fixed_loop_gen::fixed_loop_gen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/loops.hpp, строка 253 · function

```
boost::spirit::fixed_loop_gen::fixed_loop_gen(ExactT const & exact)
```

AST · строки 253–254

```
254 Инициализирует — : m_exact (exact)
254 Пустое тело функции.
```

<a id="sym-1749350"></a>

## boost::spirit::fixed_loop_gen::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/loops.hpp, строка 258 · function

```
fixed_loop<ParserT,ExactT> boost::spirit::fixed_loop_gen::operator [](parser<ParserT> const & subject_) const
```

AST · строки 258–261

```
260 Возвращает fixed_loop <ParserT, ExactT> (subject_.derived (), m_exact)
```

<a id="sym-1749351"></a>

## boost::spirit::nonfixed_loop_gen::nonfixed_loop_gen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/loops.hpp, строка 283 · function

```
boost::spirit::nonfixed_loop_gen::nonfixed_loop_gen(MinT min,MaxT max)
```

AST · строки 283–284

```
284 Инициализирует — : m_min (min), m_max (max)
284 Пустое тело функции.
```

<a id="sym-1749352"></a>

## boost::spirit::nonfixed_loop_gen::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/loops.hpp, строка 288 · function

```
impl::loop_traits<ParserT,MinT,MaxT>::type boost::spirit::nonfixed_loop_gen::operator [](parser<ParserT> const & subject_) const
```

AST · строки 288–295

```
290 Операция — typedef typename impl::loop_traits<ParserT, MinT, MaxT>::type ret_t;
291 Возвращает ret_t( subject_.derived(), m_min, m_max)
```

<a id="sym-1749353"></a>

## boost::spirit::repeat_p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/loops.hpp, строка 303 · function

```
fixed_loop_gen<ExactT> boost::spirit::repeat_p(ExactT const & exact)
```

AST · строки 303–306

```
305 Возвращает fixed_loop_gen <ExactT> (exact)
```

<a id="sym-1749354"></a>

## boost::spirit::repeat_p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/loops.hpp, строка 310 · function

```
nonfixed_loop_gen<MinT,MaxT> boost::spirit::repeat_p(MinT const & min,MaxT const & max)
```

AST · строки 310–313

```
312 Возвращает nonfixed_loop_gen <MinT, MaxT> (min, max)
```

<a id="sym-1749355"></a>

## boost::spirit::rxstrlit::rxstrlit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/regex.hpp, строка 64 · function

```
boost::spirit::rxstrlit::rxstrlit(CharT const * first,CharT const * last)
```

AST · строки 64–65

```
65 Инициализирует — : rx(first, last)
65 Пустое тело функции.
```

<a id="sym-1749356"></a>

## boost::spirit::rxstrlit::rxstrlit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/regex.hpp, строка 66 · function

```
boost::spirit::rxstrlit::rxstrlit(CharT const * first)
```

AST · строки 66–67

```
67 Инициализирует — : rx(first)
67 Пустое тело функции.
```

<a id="sym-1749357"></a>

## boost::spirit::rxstrlit::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/regex.hpp, строка 71 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::rxstrlit::parse(ScannerT const & scan) const
```

AST · строки 71–88

```
76 Операция — typedef typename ScannerT::iterator_t iterator_t;
77 Операция — typedef typename std::iterator_traits<iterator_t>::iterator_category iterator_category;
81 Вызывает BOOST_STATIC_ASSERT(( boost::is_convertible<iterator_category, std::bidirectional_iterator_tag>::value ))
86 Операция — typedef typename parser_result<self_t, ScannerT>::type result_t;
87 Возвращает impl::contiguous_parser_parse<result_t>(rx, scan, scan)
```

<a id="sym-1749358"></a>

## boost::spirit::regex_p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/regex.hpp, строка 98 · function

```
rxstrlit<CharT> boost::spirit::regex_p(CharT const * first)
```

AST · строки 98–99

```
99 Возвращает rxstrlit<CharT>(first)
```

<a id="sym-1749359"></a>

## boost::spirit::regex_p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/regex.hpp, строка 104 · function

```
rxstrlit<CharT> boost::spirit::regex_p(CharT const * first,CharT const * last)
```

AST · строки 104–105

```
105 Возвращает rxstrlit<CharT>(first, last)
```

<a id="sym-1749360"></a>

## boost::spirit::embed_by_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/rule_parser.hpp, строка 340 · prototype

```
parser_reference<P> boost::spirit::embed_by_reference(parser<P> const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1749361"></a>

## boost::spirit::parser_reference::parser_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/rule_parser.hpp, строка 865 · function

```
boost::spirit::parser_reference::parser_reference(P & that)
```

AST · строки 865–868

```
867 Инициализирует — : ref_that(that)
868 Пустое тело функции.
```

<a id="sym-1749362"></a>

## boost::spirit::parser_reference::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/rule_parser.hpp, строка 879 · function

```
result<ScannerT>::type boost::spirit::parser_reference::parse(ScannerT const & scan) const
```

Возвращает результат this->ref_that.parse с аргументами scan. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 879–880

```
880 Возвращает this->ref_that.parse(scan)
```

<a id="sym-1749363"></a>

## boost::spirit::embed_by_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/rule_parser.hpp, строка 884 · function

```
parser_reference<P> boost::spirit::embed_by_reference(::BOOST_SPIRIT_CLASSIC_NS::parser<P> & p)
```

AST · строки 884–885

```
885 Возвращает p
```

<a id="sym-1749364"></a>

## boost::spirit::type_of::nop_functor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/rule_parser.hpp, строка 908 · function

```
bool boost::spirit::type_of::nop_functor::operator ()(T const &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 908–909

```
909 Возвращает false
```

<a id="sym-1749365"></a>

## boost::spirit::type_of::nop_functor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/rule_parser.hpp, строка 911 · function

```
bool boost::spirit::type_of::nop_functor::operator ()(T const &,U const &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 911–912

```
912 Возвращает false
```

<a id="sym-1749366"></a>

## boost::spirit::type_of::composite_action::composite_action

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/rule_parser.hpp, строка 925 · function

```
boost::spirit::type_of::composite_action::composite_action(Action1 const & a1,Action2 const & a2)
```

AST · строки 925–927

```
926 Инициализирует — : fnc_a1(a1), fnc_a2(a2)
927 Пустое тело функции.
```

<a id="sym-1749367"></a>

## boost::spirit::type_of::composite_action::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/rule_parser.hpp, строка 930 · function

```
void boost::spirit::type_of::composite_action::operator ()(T const & inp) const
```

AST · строки 930–931

```
931 Вызывает fnc_a1(inp)
931 Вызывает fnc_a2(inp)
```

<a id="sym-1749368"></a>

## boost::spirit::type_of::composite_action::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/rule_parser.hpp, строка 934 · function

```
void boost::spirit::type_of::composite_action::operator ()(T const & inp1,U const inp2) const
```

AST · строки 934–935

```
935 Вызывает fnc_a1(inp1, inp2)
935 Вызывает fnc_a2(inp1, inp2)
```

<a id="sym-1749369"></a>

## boost::spirit::type_of::action_concatenator::concatenate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/rule_parser.hpp, строка 945 · function

```
type boost::spirit::type_of::action_concatenator::concatenate(Action1 const & a1,Action2 const & a2)
```

AST · строки 945–946

```
946 Возвращает composite_action<Action1,Action2>(a1,a2)
```

<a id="sym-1749370"></a>

## boost::spirit::type_of::action_concatenator::concatenate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/rule_parser.hpp, строка 952 · function

```
type boost::spirit::type_of::action_concatenator::concatenate(nop_functor const &,Action const & a)
```

AST · строки 952–953

```
953 Возвращает a
```

<a id="sym-1749371"></a>

## boost::spirit::type_of::action_concatenator::concatenate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/rule_parser.hpp, строка 959 · function

```
type boost::spirit::type_of::action_concatenator::concatenate(Action const & a,nop_functor const &)
```

AST · строки 959–960

```
960 Возвращает a
```

<a id="sym-1749372"></a>

## boost::spirit::type_of::action_concatenator::concatenate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/rule_parser.hpp, строка 966 · function

```
type boost::spirit::type_of::action_concatenator::concatenate(nop_functor const &,nop_functor const &)
```

Возвращает результат nop_functor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 966–967

```
967 Возвращает nop_functor()
```

<a id="sym-1749373"></a>

## boost::spirit::type_of::concatenate_actions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/rule_parser.hpp, строка 972 · function

```
action_concatenator<Action1,Action2>::type boost::spirit::type_of::concatenate_actions(Action1 const & a1,Action2 const & a2)
```

AST · строки 972–975

```
974 Возвращает action_concatenator<Action1,Action2>::concatenate(a1,a2)
```

<a id="sym-1749374"></a>

## boost::spirit::type_of::action_chain::action_chain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/rule_parser.hpp, строка 986 · function

```
boost::spirit::type_of::action_chain::action_chain(Action const & a)
```

AST · строки 986–988

```
987 Инициализирует — : fnc_action(a)
988 Пустое тело функции.
```

<a id="sym-1749375"></a>

## boost::spirit::type_of::action_chain::action

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/rule_parser.hpp, строка 992 · function

```
Action const & boost::spirit::type_of::action_chain::action() const
```

Границы Ctags · строки 992–992

```
992 Возвращает fnc_action
```

<a id="sym-1749376"></a>

## boost::spirit::type_of::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/rule_parser.hpp, строка 998 · function

```
action_chain<PH,M,typename action_concatenator<A1,A2>::type> boost::spirit::type_of::operator ,(action_chain<PH,M,A1> const & chain,A2 const & a)
```

AST · строки 998–1002

```
1000 Возвращает action_chain<PH,M,typename action_concatenator<A1,A2>::type> ( concatenate_actions(chain.action(), a) )
```

<a id="sym-1749377"></a>

## boost::spirit::type_of::action_chains::action_chains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/rule_parser.hpp, строка 1011 · function

```
boost::spirit::type_of::action_chains::action_chains(ChainOrChains const & head,LastChain const & tail)
```

AST · строки 1011–1013

```
1012 Инициализирует — : obj_head(head), obj_tail(tail)
1013 Пустое тело функции.
```

<a id="sym-1749378"></a>

## boost::spirit::type_of::action_chains::head

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/rule_parser.hpp, строка 1018 · function

```
head_type const & boost::spirit::type_of::action_chains::head() const
```

Границы Ctags · строки 1018–1018

```
1018 Возвращает obj_head
```

<a id="sym-1749379"></a>

## boost::spirit::type_of::action_chains::tail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/rule_parser.hpp, строка 1019 · function

```
tail_type const & boost::spirit::type_of::action_chains::tail() const
```

Границы Ctags · строки 1019–1019

```
1019 Возвращает obj_tail
```

<a id="sym-1749380"></a>

## boost::spirit::type_of::make_chain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/rule_parser.hpp, строка 1024 · function

```
action_chains<Head,Tail> boost::spirit::type_of::make_chain(Head const & h,Tail const & t)
```

AST · строки 1024–1025

```
1025 Возвращает action_chains<Head,Tail>(h,t)
```

<a id="sym-1749381"></a>

## boost::spirit::type_of::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/rule_parser.hpp, строка 1030 · function

```
action_chains<action_chain<PH1,M1,A1>,action_chain<PH2,M2,A2>> boost::spirit::type_of::operator ,(action_chain<PH1,M1,A1> const & h,action_chain<PH2,M2,A2> const & t)
```

Возвращает результат make_chain с аргументами h,t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1030–1032

```
1032 Возвращает make_chain(h,t)
```

<a id="sym-1749382"></a>

## boost::spirit::type_of::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/rule_parser.hpp, строка 1036 · function

```
action_chains<action_chains<Head,Tail>,action_chain<PH,M,A>> boost::spirit::type_of::operator ,(action_chains<Head,Tail> const & h,action_chain<PH,M,A> const & t)
```

Возвращает результат make_chain с аргументами h,t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1036–1037

```
1037 Возвращает make_chain(h,t)
```

<a id="sym-1749383"></a>

## boost::spirit::type_of::placeholdee::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/rule_parser.hpp, строка 1047 · function

```
type boost::spirit::type_of::placeholdee::get(StartAction const & a,NewChainOrChains const &)
```

AST · строки 1047–1048

```
1048 Возвращает a
```

<a id="sym-1749384"></a>

## boost::spirit::type_of::get_placeholdee

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/rule_parser.hpp, строка 1054 · function

```
placeholdee<Placeholder,StartAction,NewChainOrChains>::type boost::spirit::type_of::get_placeholdee(StartAction const & a,NewChainOrChains const & c)
```

AST · строки 1054–1055

```
1055 Возвращает placeholdee<Placeholder,StartAction,NewChainOrChains>::get(a,c)
```

<a id="sym-1749385"></a>

## boost::spirit::type_of::placeholdee::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/rule_parser.hpp, строка 1065 · function

```
type boost::spirit::type_of::placeholdee::get(StartAction const & a,action_chains<Head,Tail> const & c)
```

AST · строки 1065–1069

```
1067 Возвращает get_placeholdee<Placeholder>( get_placeholdee<Placeholder>(a,c.head()), c.tail() )
```

<a id="sym-1749386"></a>

## boost::spirit::type_of::placeholdee::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/rule_parser.hpp, строка 1078 · function

```
type boost::spirit::type_of::placeholdee::get(StartAction const &,action_chain<Placeholder,replace,A> const & c)
```

Возвращает результат c.action без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1078–1080

```
1080 Возвращает c.action()
```

<a id="sym-1749387"></a>

## boost::spirit::type_of::placeholdee::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/rule_parser.hpp, строка 1089 · function

```
type boost::spirit::type_of::placeholdee::get(StartAction const & a,action_chain<Placeholder,append,A> const & c)
```

AST · строки 1089–1091

```
1091 Возвращает concatenate_actions(a,c.action())
```

<a id="sym-1749388"></a>

## boost::spirit::type_of::depend_on_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/rule_parser.hpp, строка 1116 · function

```
X const & boost::spirit::type_of::depend_on_type(X const & x)
```

Границы Ctags · строки 1116–1117

```
1117 Возвращает x
```

<a id="sym-1749389"></a>

## boost::spirit::scoped_lock_parser::scoped_lock_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/scoped_lock.hpp, строка 43 · function

```
boost::spirit::scoped_lock_parser::scoped_lock_parser(mutex_t & m,parser_t const & p)
```

AST · строки 43–46

```
44 Инициализирует — : unary< ParserT, parser< scoped_lock_parser<MutexT, ParserT> > >(p) , mutex(m)
46 Пустое тело функции.
```

<a id="sym-1749390"></a>

## boost::spirit::scoped_lock_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/scoped_lock.hpp, строка 51 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::scoped_lock_parser::parse(ScannerT const & scan) const
```

AST · строки 51–56

```
53 Операция — typedef boost::unique_lock<mutex_t> scoped_lock_t;
54 Объявляет — scoped_lock_t lock(mutex);
55 Возвращает this->subject().parse(scan)
```

<a id="sym-1749391"></a>

## boost::spirit::scoped_lock_parser_gen::scoped_lock_parser_gen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/scoped_lock.hpp, строка 73 · function

```
boost::spirit::scoped_lock_parser_gen::scoped_lock_parser_gen(mutex_t & m)
```

AST · строки 73–73

```
73 Инициализирует — : mutex(m)
73 Пустое тело функции.
```

<a id="sym-1749392"></a>

## boost::spirit::scoped_lock_parser_gen::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/scoped_lock.hpp, строка 81 · function

```
scoped_lock_parser<MutexT,typename as_parser<ParserT>::type> boost::spirit::scoped_lock_parser_gen::operator [](ParserT const & p) const
```

AST · строки 81–88

```
83 Операция — typedef ::BOOST_SPIRIT_CLASSIC_NS::as_parser<ParserT> as_parser_t;
84 Операция — typedef typename as_parser_t::type parser_t;
86 Возвращает scoped_lock_parser<mutex_t, parser_t> (mutex, as_parser_t::convert(p))
```

<a id="sym-1749393"></a>

## boost::spirit::scoped_lock_d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/utility/scoped_lock.hpp, строка 103 · function

```
scoped_lock_parser_gen<MutexT> boost::spirit::scoped_lock_d(MutexT & mutex)
```

AST · строки 103–106

```
105 Возвращает scoped_lock_parser_gen<MutexT>(mutex)
```

<a id="sym-1749394"></a>

## boost::spirit::karma::action::action

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/action/action.hpp, строка 46 · function

```
boost::spirit::karma::action::action(Subject const & subject,Action f)
```

AST · строки 46–47

```
47 Инициализирует — : subject(subject), f(f)
47 Пустое тело функции.
```

<a id="sym-1749395"></a>

## boost::spirit::karma::action::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/action/action.hpp, строка 52 · function

```
bool boost::spirit::karma::action::generate(OutputIterator & sink,Context & ctx,Delimiter const & d,Attribute const & attr_) const
```

AST · строки 52–69

```
55 Операция — typedef typename attribute<Context, unused_type>::type attr_type;
60 Операция — typedef traits::transform_attribute< Attribute const, attr_type, domain> transform;
63 Объявляет — attr_type attr = transform::pre(attr_);
67 Возвращает traits::action_dispatch<Subject>()(f, attr, ctx) && subject.generate(sink, ctx, d, attr)
```

<a id="sym-1749396"></a>

## boost::spirit::karma::action::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/action/action.hpp, строка 72 · function

```
info boost::spirit::karma::action::what(Context & context) const
```

Возвращает результат subject.what с аргументами context. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–76

```
75 Возвращает subject.what(context)
```

<a id="sym-1749397"></a>

## boost::spirit::make_component::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/action/action.hpp, строка 111 · function

```
result<make_component (Elements,unused_type)>::type boost::spirit::make_component::operator ()(Elements const & elements,unused_type) const
```

AST · строки 111–116

```
113 Объявляет — typename result<make_component(Elements, unused_type)>::type result(elements.car, elements.cdr.car);
115 Возвращает result
```

<a id="sym-1749398"></a>

## boost::spirit::karma::auto_generator::auto_generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auto/auto.hpp, строка 68 · function

```
boost::spirit::karma::auto_generator::auto_generator(Modifiers const & modifiers)
```

AST · строки 68–69

```
69 Инициализирует — : modifiers_(modifiers)
69 Пустое тело функции.
```

<a id="sym-1749399"></a>

## boost::spirit::karma::auto_generator::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auto/auto.hpp, строка 75 · function

```
bool boost::spirit::karma::auto_generator::generate(OutputIterator & sink,Context & context,Delimiter const & d,Attribute const & attr) const
```

AST · строки 75–80

```
78 Возвращает compile<karma::domain>(create_generator<Attribute>(), modifiers_) .generate(sink, context, d, attr)
```

<a id="sym-1749400"></a>

## boost::spirit::karma::auto_generator::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auto/auto.hpp, строка 87 · function

```
bool boost::spirit::karma::auto_generator::generate(OutputIterator &,Context &,Delimiter const &,unused_type)
```

AST с фрагментами · строки 87–95

```
93 Вызывает BOOST_SPIRIT_ASSERT_FAIL(OutputIterator, auto_not_usable_without_attribute, ())
94 Возвращает false
```

<a id="sym-1749401"></a>

## boost::spirit::karma::auto_generator::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auto/auto.hpp, строка 98 · function

```
info boost::spirit::karma::auto_generator::what(Context &) const
```

Возвращает результат info с аргументами "auto_". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает info("auto_")
```

<a id="sym-1749402"></a>

## boost::spirit::karma::lit_auto_generator::lit_auto_generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auto/auto.hpp, строка 119 · function

```
boost::spirit::karma::lit_auto_generator::lit_auto_generator(typename add_reference<T>::type t,Modifiers const & modifiers)
```

AST · строки 119–122

```
120 Инициализирует — : t_(t) , generator_(compile<karma::domain>(create_generator<T>(), modifiers))
122 Пустое тело функции.
```

<a id="sym-1749403"></a>

## boost::spirit::karma::lit_auto_generator::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auto/auto.hpp, строка 128 · function

```
bool boost::spirit::karma::lit_auto_generator::generate(OutputIterator & sink,Context & context,Delimiter const & d,Attribute const &) const
```

Возвращает результат generator_.generate с аргументами sink, context, d, t_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–132

```
131 Возвращает generator_.generate(sink, context, d, t_)
```

<a id="sym-1749404"></a>

## boost::spirit::karma::lit_auto_generator::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auto/auto.hpp, строка 135 · function

```
info boost::spirit::karma::lit_auto_generator::what(Context &) const
```

Возвращает результат info с аргументами "auto_". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает info("auto_")
```

<a id="sym-1749405"></a>

## boost::spirit::karma::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auto/auto.hpp, строка 160 · function

```
result_type boost::spirit::karma::make_primitive::operator ()(unused_type,Modifiers const & modifiers) const
```

Возвращает результат result_type с аргументами modifiers. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–163

```
162 Возвращает result_type(modifiers)
```

<a id="sym-1749406"></a>

## boost::spirit::karma::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auto/auto.hpp, строка 176 · function

```
result_type boost::spirit::karma::make_primitive::operator ()(Terminal const & term,Modifiers const & modifiers) const
```

AST · строки 176–179

```
178 Возвращает result_type(fusion::at_c<0>(term.args), modifiers)
```

<a id="sym-1749407"></a>

## boost::spirit::karma::create_generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auto/create_generator.hpp, строка 30 · function

```
result_of::create_generator<T>::type boost::spirit::karma::create_generator()
```

AST · строки 30–33

```
32 Возвращает spirit::traits::meta_create<karma::domain, T>::call()
```

<a id="sym-1749408"></a>

## boost::spirit::karma::meta_create_container::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auto/meta_create.hpp, строка 44 · function

```
type boost::spirit::karma::meta_create_container::call()
```

Возвращает результат make_proto_expr::call без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает make_proto_expr::call()
```

<a id="sym-1749409"></a>

## boost::spirit::karma::meta_create_string::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auto/meta_create.hpp, строка 56 · function

```
type const boost::spirit::karma::meta_create_string::call()
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает type()
```

<a id="sym-1749410"></a>

## boost::spirit::karma::meta_create_string::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auto/meta_create.hpp, строка 63 · function

```
type const boost::spirit::karma::meta_create_string::call()
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает type()
```

<a id="sym-1749411"></a>

## boost::spirit::karma::meta_create_string::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auto/meta_create.hpp, строка 70 · function

```
type const boost::spirit::karma::meta_create_string::call()
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает type()
```

<a id="sym-1749412"></a>

## boost::spirit::karma::meta_create_string::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auto/meta_create.hpp, строка 77 · function

```
type const boost::spirit::karma::meta_create_string::call()
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает type()
```

<a id="sym-1749413"></a>

## boost::spirit::karma::meta_create_string::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auto/meta_create.hpp, строка 84 · function

```
type const boost::spirit::karma::meta_create_string::call()
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–84

```
84 Возвращает type()
```

<a id="sym-1749414"></a>

## boost::spirit::karma::meta_create_string::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auto/meta_create.hpp, строка 91 · function

```
type const boost::spirit::karma::meta_create_string::call()
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает type()
```

<a id="sym-1749415"></a>

## boost::spirit::karma::meta_create_string::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auto/meta_create.hpp, строка 98 · function

```
type const boost::spirit::karma::meta_create_string::call()
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает type()
```

<a id="sym-1749416"></a>

## boost::spirit::karma::meta_create_string::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auto/meta_create.hpp, строка 105 · function

```
type const boost::spirit::karma::meta_create_string::call()
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–105

```
105 Возвращает type()
```

<a id="sym-1749417"></a>

## boost::spirit::karma::meta_create_sequence::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auto/meta_create.hpp, строка 125 · function

```
type boost::spirit::karma::meta_create_sequence::call()
```

Возвращает результат make_proto_expr::call без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает make_proto_expr::call()
```

<a id="sym-1749418"></a>

## boost::spirit::karma::meta_create::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auto/meta_create.hpp, строка 177 · function

```
type boost::spirit::karma::meta_create::call()
```

Возвращает результат make_proto_expr::call без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–180

```
179 Возвращает make_proto_expr::call()
```

<a id="sym-1749419"></a>

## boost::spirit::karma::meta_create::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auto/meta_create.hpp, строка 195 · function

```
type boost::spirit::karma::meta_create::call()
```

Возвращает результат make_proto_expr::call без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–198

```
197 Возвращает make_proto_expr::call()
```

<a id="sym-1749420"></a>

## boost::spirit::karma::meta_create::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auto/meta_create.hpp, строка 209 · function

```
type const boost::spirit::karma::meta_create::call()
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–209

```
209 Возвращает type()
```

<a id="sym-1749421"></a>

## boost::spirit::karma::meta_create::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auto/meta_create.hpp, строка 215 · function

```
type const boost::spirit::karma::meta_create::call()
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–215

```
215 Возвращает type()
```

<a id="sym-1749422"></a>

## boost::spirit::karma::meta_create::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auto/meta_create.hpp, строка 221 · function

```
type const boost::spirit::karma::meta_create::call()
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–221

```
221 Возвращает type()
```

<a id="sym-1749423"></a>

## boost::spirit::karma::meta_create::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auto/meta_create.hpp, строка 228 · function

```
type const boost::spirit::karma::meta_create::call()
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–228

```
228 Возвращает type()
```

<a id="sym-1749424"></a>

## boost::spirit::karma::meta_create::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auto/meta_create.hpp, строка 236 · function

```
type boost::spirit::karma::meta_create::call()
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–236

```
236 Возвращает type()
```

<a id="sym-1749425"></a>

## boost::spirit::karma::meta_create::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auto/meta_create.hpp, строка 244 · function

```
type boost::spirit::karma::meta_create::call()
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–244

```
244 Возвращает type()
```

<a id="sym-1749426"></a>

## boost::spirit::karma::meta_create::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auto/meta_create.hpp, строка 250 · function

```
type boost::spirit::karma::meta_create::call()
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–250

```
250 Возвращает type()
```

<a id="sym-1749427"></a>

## boost::spirit::karma::meta_create::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auto/meta_create.hpp, строка 256 · function

```
type boost::spirit::karma::meta_create::call()
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–256

```
256 Возвращает type()
```

<a id="sym-1749428"></a>

## boost::spirit::karma::meta_create::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auto/meta_create.hpp, строка 262 · function

```
type boost::spirit::karma::meta_create::call()
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–262

```
262 Возвращает type()
```

<a id="sym-1749429"></a>

## boost::spirit::karma::meta_create::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auto/meta_create.hpp, строка 269 · function

```
type boost::spirit::karma::meta_create::call()
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 269–269

```
269 Возвращает type()
```

<a id="sym-1749430"></a>

## boost::spirit::karma::meta_create::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auto/meta_create.hpp, строка 276 · function

```
type boost::spirit::karma::meta_create::call()
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 276–276

```
276 Возвращает type()
```

<a id="sym-1749431"></a>

## boost::spirit::karma::meta_create::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auto/meta_create.hpp, строка 284 · function

```
type boost::spirit::karma::meta_create::call()
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–284

```
284 Возвращает type()
```

<a id="sym-1749432"></a>

## boost::spirit::karma::meta_create::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auto/meta_create.hpp, строка 290 · function

```
type boost::spirit::karma::meta_create::call()
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 290–290

```
290 Возвращает type()
```

<a id="sym-1749433"></a>

## boost::spirit::karma::meta_create::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auto/meta_create.hpp, строка 299 · function

```
type boost::spirit::karma::meta_create::call()
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 299–299

```
299 Возвращает type()
```

<a id="sym-1749434"></a>

## boost::spirit::karma::meta_create::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auto/meta_create.hpp, строка 305 · function

```
type boost::spirit::karma::meta_create::call()
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 305–305

```
305 Возвращает type()
```

<a id="sym-1749435"></a>

## boost::spirit::karma::meta_create::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auto/meta_create.hpp, строка 311 · function

```
type boost::spirit::karma::meta_create::call()
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 311–311

```
311 Возвращает type()
```

<a id="sym-1749436"></a>

## boost::spirit::karma::attr_cast_generator::attr_cast_generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auxiliary/attr_cast.hpp, строка 55 · function

```
boost::spirit::karma::attr_cast_generator::attr_cast_generator(Subject const & subject)
```

AST · строки 55–62

```
56 Инициализирует — : subject(subject)
61 Вызывает BOOST_SPIRIT_ASSERT_MATCH(karma::domain, Subject)
```

<a id="sym-1749437"></a>

## boost::spirit::karma::attr_cast_generator::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auxiliary/attr_cast.hpp, строка 75 · function

```
bool boost::spirit::karma::attr_cast_generator::generate(OutputIterator & sink,Context & ctx,Delimiter const & d,Attribute const & attr) const
```

AST · строки 75–84

```
78 Операция — typedef traits::transform_attribute< Attribute const, transformed_attribute_type, domain> transform;
82 Возвращает compile<karma::domain>(subject).generate( sink, ctx, d, transform::pre(attr))
```

<a id="sym-1749438"></a>

## boost::spirit::karma::attr_cast_generator::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auxiliary/attr_cast.hpp, строка 87 · function

```
info boost::spirit::karma::attr_cast_generator::what(Context & context) const
```

AST · строки 87–91

```
89 Возвращает info("attr_cast" , compile<karma::domain>(subject).what(context))
```

<a id="sym-1749439"></a>

## boost::spirit::karma::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auxiliary/attr_cast.hpp, строка 107 · function

```
result_type boost::spirit::karma::make_primitive::operator ()(Terminal const & term,unused_type) const
```

AST · строки 107–113

```
109 Операция — typedef tag::stateful_tag< Expr, tag::attr_cast, Exposed, Transformed> tag_type;
111 Объявляет — using spirit::detail::get_stateful_data;
112 Возвращает result_type(get_stateful_data<tag_type>::call(term))
```

<a id="sym-1749440"></a>

## boost::spirit::karma::eol_generator::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auxiliary/eol.hpp, строка 52 · function

```
bool boost::spirit::karma::eol_generator::generate(OutputIterator & sink,Context &,Delimiter const & d,Attribute const &)
```

AST · строки 52–57

```
55 Возвращает detail::generate_to(sink, '\n') && karma::delimit_out(sink, d)
```

<a id="sym-1749441"></a>

## boost::spirit::karma::eol_generator::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auxiliary/eol.hpp, строка 60 · function

```
info boost::spirit::karma::eol_generator::what(Context const &) const
```

Возвращает результат info с аргументами "eol". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает info("eol")
```

<a id="sym-1749442"></a>

## boost::spirit::karma::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auxiliary/eol.hpp, строка 73 · function

```
result_type boost::spirit::karma::make_primitive::operator ()(unused_type,unused_type) const
```

Возвращает результат result_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает result_type()
```

<a id="sym-1749443"></a>

## boost::spirit::karma::eps_generator::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auxiliary/eps.hpp, строка 64 · function

```
bool boost::spirit::karma::eps_generator::generate(OutputIterator & sink,Context &,Delimiter const & d,Attribute const &)
```

Возвращает результат karma::delimit_out с аргументами sink, d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–68

```
67 Возвращает karma::delimit_out(sink, d)
```

<a id="sym-1749444"></a>

## boost::spirit::karma::eps_generator::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auxiliary/eps.hpp, строка 71 · function

```
info boost::spirit::karma::eps_generator::what(Context const &) const
```

Возвращает результат info с аргументами "eps". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает info("eps")
```

<a id="sym-1749445"></a>

## boost::spirit::karma::semantic_predicate::semantic_predicate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auxiliary/eps.hpp, строка 85 · function

```
boost::spirit::karma::semantic_predicate::semantic_predicate(bool predicate)
```

AST · строки 85–87

```
86 Инициализирует — : predicate_(predicate)
87 Пустое тело функции.
```

<a id="sym-1749446"></a>

## boost::spirit::karma::semantic_predicate::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auxiliary/eps.hpp, строка 92 · function

```
bool boost::spirit::karma::semantic_predicate::generate(OutputIterator & sink,Context &,Delimiter const & d,Attribute const &) const
```

AST · строки 92–97

```
96 Возвращает predicate_ && karma::delimit_out(sink, d)
```

<a id="sym-1749447"></a>

## boost::spirit::karma::semantic_predicate::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auxiliary/eps.hpp, строка 100 · function

```
info boost::spirit::karma::semantic_predicate::what(Context const &) const
```

Возвращает результат info с аргументами "semantic-predicate". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает info("semantic-predicate")
```

<a id="sym-1749448"></a>

## boost::spirit::karma::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auxiliary/eps.hpp, строка 115 · function

```
result_type boost::spirit::karma::make_primitive::operator ()(unused_type,unused_type) const
```

Возвращает результат result_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает result_type()
```

<a id="sym-1749449"></a>

## boost::spirit::karma::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auxiliary/eps.hpp, строка 129 · function

```
result_type boost::spirit::karma::make_primitive::operator ()(Terminal const & term,unused_type) const
```

AST · строки 129–132

```
131 Возвращает result_type(fusion::at_c<0>(term.args))
```

<a id="sym-1749450"></a>

## boost::spirit::karma::detail::lazy_generate_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auxiliary/lazy.hpp, строка 57 · function

```
bool boost::spirit::karma::detail::lazy_generate_impl(Generator const & g,OutputIterator & sink,Context & context,Delimiter const & delim,Attribute const & attr,mpl::false_)
```

Возвращает результат g.generate с аргументами sink, context, delim, attr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–62

```
61 Возвращает g.generate(sink, context, delim, attr)
```

<a id="sym-1749451"></a>

## boost::spirit::karma::detail::lazy_generate_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auxiliary/lazy.hpp, строка 66 · function

```
bool boost::spirit::karma::detail::lazy_generate_impl(Generator const & g,OutputIterator & sink,Context & context,Delimiter const & delim,Attribute const &,mpl::true_)
```

Возвращает результат g.generate с аргументами sink, context, delim, unused. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–73

```
72 Возвращает g.generate(sink, context, delim, unused)
```

<a id="sym-1749452"></a>

## boost::spirit::karma::detail::lazy_generate_impl_main

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auxiliary/lazy.hpp, строка 77 · function

```
bool boost::spirit::karma::detail::lazy_generate_impl_main(Generator const & g,OutputIterator & sink,Context & context,Delimiter const & delim,Attribute const & attr)
```

AST · строки 77–84

```
82 Операция — typedef typename traits::has_semantic_action<Generator>::type auto_rule;
83 Возвращает lazy_generate_impl(g, sink, context, delim, attr, auto_rule())
```

<a id="sym-1749453"></a>

## boost::spirit::karma::lazy_generator::attribute::BOOST_SPIRIT_ASSERT_MATCH

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auxiliary/lazy.hpp, строка 108 · prototype

```
boost::spirit::karma::lazy_generator::attribute::BOOST_SPIRIT_ASSERT_MATCH(karma::domain,expr_type)
```

[Одноимённые определения макроса](macros.md#macro-140)

Комментарий исходника

```
If you got an error_invalid_expression error message here,
then the expression (expr_type) is not a valid spirit karma
expression.
```

<a id="sym-1749454"></a>

## boost::spirit::karma::lazy_generator::lazy_generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auxiliary/lazy.hpp, строка 119 · function

```
boost::spirit::karma::lazy_generator::lazy_generator(Function const & func,Modifiers const & modifiers)
```

AST · строки 119–120

```
120 Инициализирует — : func(func), modifiers(modifiers)
120 Пустое тело функции.
```

<a id="sym-1749455"></a>

## boost::spirit::karma::lazy_generator::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auxiliary/lazy.hpp, строка 126 · function

```
bool boost::spirit::karma::lazy_generator::generate(OutputIterator & sink,Context & context,Delimiter const & d,Attribute const & attr) const
```

AST · строки 126–133

```
129 Возвращает detail::lazy_generate_impl_main( compile<karma::domain>(func(unused, context) , karma_modify()(tag::lazy_eval(), modifiers)) , sink, context, d, attr)
```

<a id="sym-1749456"></a>

## boost::spirit::karma::lazy_generator::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auxiliary/lazy.hpp, строка 136 · function

```
info boost::spirit::karma::lazy_generator::what(Context & context) const
```

AST · строки 136–143

```
138 Возвращает info("lazy" , compile<karma::domain>(func(unused, context) , karma_modify()(tag::lazy_eval(), modifiers)) .what(context) )
```

<a id="sym-1749457"></a>

## boost::spirit::karma::lazy_directive::attribute::BOOST_SPIRIT_ASSERT_MATCH

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auxiliary/lazy.hpp, строка 182 · prototype

```
boost::spirit::karma::lazy_directive::attribute::BOOST_SPIRIT_ASSERT_MATCH(karma::domain,expr_type)
```

[Одноимённые определения макроса](macros.md#macro-140)

Комментарий исходника

```
If you got an error_invalid_expression error message here,
then the expression (expr_type) is not a valid spirit karma
expression.
```

<a id="sym-1749458"></a>

## boost::spirit::karma::lazy_directive::lazy_directive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auxiliary/lazy.hpp, строка 193 · function

```
boost::spirit::karma::lazy_directive::lazy_directive(Function const & function,Subject const & subject,Modifiers const & modifiers)
```

AST · строки 193–195

```
195 Инициализирует — : function(function), subject(subject), modifiers(modifiers)
195 Пустое тело функции.
```

<a id="sym-1749459"></a>

## boost::spirit::karma::lazy_directive::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auxiliary/lazy.hpp, строка 199 · function

```
bool boost::spirit::karma::lazy_directive::generate(OutputIterator & sink,Context & ctx,Delimiter const & d,Attribute const & attr) const
```

AST · строки 199–207

```
202 Возвращает detail::lazy_generate_impl_main(compile<karma::domain>( proto::make_expr<proto::tag::subscript>( function(unused, ctx), subject) , karma_modify()(tag::lazy_eval(), modifiers)) , sink, ctx, d, attr)
```

<a id="sym-1749460"></a>

## boost::spirit::karma::lazy_directive::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auxiliary/lazy.hpp, строка 210 · function

```
info boost::spirit::karma::lazy_directive::what(Context & ctx) const
```

AST · строки 210–219

```
212 Возвращает info("lazy-directive" , compile<karma::domain>( proto::make_expr<proto::tag::subscript>( function(unused, ctx), subject) , karma_modify()(tag::lazy_eval(), modifiers)) .what(ctx) )
```

<a id="sym-1749461"></a>

## boost::spirit::karma::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auxiliary/lazy.hpp, строка 233 · function

```
result_type boost::spirit::karma::make_primitive::operator ()(phoenix::actor<Eval> const & f,Modifiers const & modifiers) const
```

Возвращает результат result_type с аргументами f, modifiers. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–237

```
236 Возвращает result_type(f, modifiers)
```

<a id="sym-1749462"></a>

## boost::spirit::karma::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auxiliary/lazy.hpp, строка 244 · function

```
result_type boost::spirit::karma::make_primitive::operator ()(lazy_terminal<Terminal,Actor,Arity> const & lt,Modifiers const & modifiers) const
```

Возвращает результат result_type с аргументами lt.actor, modifiers. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–249

```
248 Возвращает result_type(lt.actor, modifiers)
```

<a id="sym-1749463"></a>

## boost::spirit::karma::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/auxiliary/lazy.hpp, строка 259 · function

```
result_type boost::spirit::karma::make_directive::operator ()(lazy_terminal<Terminal,Actor,Arity> const & lt,Subject const & subject,Modifiers const & modifiers) const
```

Возвращает результат result_type с аргументами lt.actor, subject, modifiers. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 259–264

```
263 Возвращает result_type(lt.actor, subject, modifiers)
```

<a id="sym-1749464"></a>

## boost::spirit::karma::detail::what::is

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/binary/binary.hpp, строка 204 · function

```
info boost::spirit::karma::detail::what::is()
```

Возвращает результат info с аргументами "little-endian binary". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–207

```
206 Возвращает info("little-endian binary")
```

<a id="sym-1749465"></a>

## boost::spirit::karma::detail::what::is

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/binary/binary.hpp, строка 213 · function

```
info boost::spirit::karma::detail::what::is()
```

Возвращает результат info с аргументами "big-endian binary". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–216

```
215 Возвращает info("big-endian binary")
```

<a id="sym-1749466"></a>

## boost::spirit::karma::any_binary_generator::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/binary/binary.hpp, строка 231 · function

```
bool boost::spirit::karma::any_binary_generator::generate(OutputIterator & sink,Context & context,Delimiter const & d,Attribute const & attr)
```

AST · строки 231–258

```
234 Если (!traits::has_optional_value(attr))
235   Возвращает false
237 Объявляет — boost::endian::endian_arithmetic<endian, typename T::type, bits> p;
239 Ветка препроцессора — #if defined(BOOST_MSVC)
241   Операция — #pragma warning(push)
242   Операция — #pragma warning(disable: 4244)
244 Операция — typedef typename T::type attribute_type;
245 Записывает в p значение traits::extract_from<attribute_type>(attr, context)
246 Ветка препроцессора — #if defined(BOOST_MSVC)
247   Операция — #pragma warning(pop)
250 Объявляет — unsigned char const* bytes = p.data();
252 Цикл — for (unsigned int i = 0; i < sizeof(p); ++i)
254   Если (!detail::generate_to(sink, *bytes++))
255     Возвращает false
257 Возвращает karma::delimit_out(sink, d)
```

<a id="sym-1749467"></a>

## boost::spirit::karma::any_binary_generator::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/binary/binary.hpp, строка 264 · function

```
bool boost::spirit::karma::any_binary_generator::generate(OutputIterator &,Context &,Delimiter const &,unused_type)
```

AST с фрагментами · строки 264–274

```
271 Вызывает BOOST_SPIRIT_ASSERT_FAIL(OutputIterator, binary_generator_not_usable_without_attribute, ())
273 Возвращает false
```

<a id="sym-1749468"></a>

## boost::spirit::karma::any_binary_generator::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/binary/binary.hpp, строка 277 · function

```
info boost::spirit::karma::any_binary_generator::what(Context const &)
```

AST · строки 277–280

```
279 Возвращает karma::detail::what<endian>::is()
```

<a id="sym-1749469"></a>

## boost::spirit::karma::literal_binary_generator::literal_binary_generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/binary/binary.hpp, строка 295 · function

```
boost::spirit::karma::literal_binary_generator::literal_binary_generator(V const & v)
```

AST · строки 295–306

```
297 Ветка препроцессора — #if defined(BOOST_MSVC)
299   Операция — #pragma warning(push)
300   Операция — #pragma warning(disable: 4244)
302 Записывает в data_ значение v
303 Ветка препроцессора — #if defined(BOOST_MSVC)
304   Операция — #pragma warning(pop)
```

<a id="sym-1749470"></a>

## boost::spirit::karma::literal_binary_generator::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/binary/binary.hpp, строка 311 · function

```
bool boost::spirit::karma::literal_binary_generator::generate(OutputIterator & sink,Context &,Delimiter const & d,Attribute const &) const
```

AST · строки 311–322

```
314 Объявляет — unsigned char const* bytes = data_.data();
316 Цикл — for (unsigned int i = 0; i < sizeof(data_type); ++i)
318   Если (!detail::generate_to(sink, *bytes++))
319     Возвращает false
321 Возвращает karma::delimit_out(sink, d)
```

<a id="sym-1749471"></a>

## boost::spirit::karma::literal_binary_generator::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/binary/binary.hpp, строка 325 · function

```
info boost::spirit::karma::literal_binary_generator::what(Context const &)
```

AST · строки 325–328

```
327 Возвращает karma::detail::what<endian>::is()
```

<a id="sym-1749472"></a>

## boost::spirit::karma::detail::basic_binary::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/binary/binary.hpp, строка 347 · function

```
result_type boost::spirit::karma::detail::basic_binary::operator ()(unused_type,unused_type) const
```

Возвращает результат result_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 347–350

```
349 Возвращает result_type()
```

<a id="sym-1749473"></a>

## boost::spirit::karma::detail::basic_binary_literal::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/binary/binary.hpp, строка 360 · function

```
result_type boost::spirit::karma::detail::basic_binary_literal::operator ()(Terminal const & term,unused_type) const
```

AST · строки 360–363

```
362 Возвращает result_type(fusion::at_c<0>(term.args))
```

<a id="sym-1749474"></a>

## boost::spirit::karma::binary_padding_generator::binary_padding_generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/binary/padding.hpp, строка 64 · function

```
boost::spirit::karma::binary_padding_generator::binary_padding_generator(int numpadbytes)
```

AST · строки 64–66

```
65 Инициализирует — : numpadbytes_(numpadbytes)
66 Пустое тело функции.
```

<a id="sym-1749475"></a>

## boost::spirit::karma::binary_padding_generator::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/binary/padding.hpp, строка 71 · function

```
bool boost::spirit::karma::binary_padding_generator::generate(OutputIterator & sink,Context &,Delimiter const & d,Attribute const &) const
```

AST · строки 71–85

```
74 Объявляет — std::size_t count = sink.get_out_count() % numpadbytes_;
75 Если (count)
76   Записывает в count значение numpadbytes_ - count
78 Объявляет — bool result = true;
79 Цикл с условием — while (result && count-- != 0)
80   Записывает в result значение detail::generate_to(sink, '\0')
82 Если (result)
83   Записывает в result значение karma::delimit_out(sink, d)
84 Возвращает result
```

<a id="sym-1749476"></a>

## boost::spirit::karma::binary_padding_generator::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/binary/padding.hpp, строка 88 · function

```
info boost::spirit::karma::binary_padding_generator::what(Context const &)
```

Возвращает результат info с аргументами "pad". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает info("pad")
```

<a id="sym-1749477"></a>

## boost::spirit::karma::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/binary/padding.hpp, строка 107 · function

```
result_type boost::spirit::karma::make_primitive::operator ()(Terminal const & term,unused_type) const
```

AST · строки 107–110

```
109 Возвращает result_type(fusion::at_c<0>(term.args))
```

<a id="sym-1749478"></a>

## boost::spirit::karma::any_char::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/char/char.hpp, строка 125 · function

```
bool boost::spirit::karma::any_char::test(Attribute const & attr,CharParam & ch,Context &) const
```

AST · строки 125–129

```
127 Записывает в ch значение CharParam(attr)
128 Возвращает true
```

<a id="sym-1749479"></a>

## boost::spirit::karma::any_char::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/char/char.hpp, строка 134 · function

```
bool boost::spirit::karma::any_char::test(unused_type,CharParam &,Context &) const
```

AST с фрагментами · строки 134–142

```
140 Вызывает BOOST_SPIRIT_ASSERT_FAIL(CharParam, char_not_usable_without_attribute, ())
141 Возвращает false
```

<a id="sym-1749480"></a>

## boost::spirit::karma::any_char::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/char/char.hpp, строка 145 · function

```
info boost::spirit::karma::any_char::what(Context const &)
```

Возвращает результат info с аргументами "any-char". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–148

```
147 Возвращает info("any-char")
```

<a id="sym-1749481"></a>

## boost::spirit::karma::literal_char::literal_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/char/char.hpp, строка 166 · function

```
boost::spirit::karma::literal_char::literal_char(char_type ch)
```

AST · строки 166–168

```
167 Инициализирует — : ch (spirit::char_class::convert<char_encoding>::to(Tag(), ch))
168 Пустое тело функции.
```

<a id="sym-1749482"></a>

## boost::spirit::karma::literal_char::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/char/char.hpp, строка 180 · function

```
bool boost::spirit::karma::literal_char::test(Attribute const & attr,CharParam & ch_,Context &) const
```

AST · строки 180–185

```
183 Записывает в ch_ значение static_cast<char_type>(attr)
184 Возвращает attr == ch
```

<a id="sym-1749483"></a>

## boost::spirit::karma::literal_char::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/char/char.hpp, строка 190 · function

```
bool boost::spirit::karma::literal_char::test(unused_type,CharParam & ch_,Context &) const
```

AST · строки 190–194

```
192 Записывает в ch_ значение ch
193 Возвращает true
```

<a id="sym-1749484"></a>

## boost::spirit::karma::literal_char::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/char/char.hpp, строка 197 · function

```
info boost::spirit::karma::literal_char::what(Context const &) const
```

AST · строки 197–200

```
199 Возвращает info("literal-char", char_encoding::toucs4(ch))
```

<a id="sym-1749485"></a>

## boost::spirit::karma::char_range::char_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/char/char.hpp, строка 214 · function

```
boost::spirit::karma::char_range::char_range(char_type from,char_type to)
```

AST · строки 214–217

```
215 Инициализирует — : from(spirit::char_class::convert<char_encoding>::to(Tag(), from)) , to(spirit::char_class::convert<char_encoding>::to(Tag(), to))
217 Пустое тело функции.
```

<a id="sym-1749486"></a>

## boost::spirit::karma::char_range::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/char/char.hpp, строка 222 · function

```
bool boost::spirit::karma::char_range::test(Attribute const & attr,CharParam & ch,Context &) const
```

AST · строки 222–227

```
225 Записывает в ch значение attr
226 Возвращает (from <= char_type(attr)) && (char_type(attr) <= to)
```

<a id="sym-1749487"></a>

## boost::spirit::karma::char_range::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/char/char.hpp, строка 231 · function

```
bool boost::spirit::karma::char_range::test(unused_type,CharParam &,Context &) const
```

AST с фрагментами · строки 231–240

```
237 Вызывает BOOST_SPIRIT_ASSERT_FAIL(CharParam , char_range_not_usable_without_attribute, ())
239 Возвращает false
```

<a id="sym-1749488"></a>

## boost::spirit::karma::char_range::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/char/char.hpp, строка 243 · function

```
info boost::spirit::karma::char_range::what(Context &) const
```

AST · строки 243–249

```
245 Объявляет — info result("char-range", char_encoding::toucs4(from));
246 Обновляет boost::get<std::string>(result.value) операцией += с '-'
247 Обновляет boost::get<std::string>(result.value) операцией += с to_utf8(char_encoding::toucs4(to))
248 Возвращает result
```

<a id="sym-1749489"></a>

## boost::spirit::karma::char_set::char_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/char/char.hpp, строка 270 · function

```
boost::spirit::karma::char_set::char_set(String const & str)
```

AST · строки 270–303

```
272 Операция — typedef typename traits::char_type_of<String>::type in_type;
274 Вызывает BOOST_SPIRIT_ASSERT_MSG(( (sizeof(char_type) == sizeof(in_type)) ), cannot_convert_string, (String))
278 Операция — typedef spirit::char_class::convert<char_encoding> convert_type;
280 Объявляет — char_type const* definition = (char_type const*)traits::get_c_string(str);
282 Объявляет — char_type ch = convert_type::to(Tag(), *definition++);
283 Цикл с условием — while (ch)
285   Объявляет — char_type next = convert_type::to(Tag(), *definition++);
286   Если (next == '-')
288     Записывает в next значение convert_type::to(Tag(), *definition++)
289     Если (next == 0)
291       Вызывает chset.set(ch)
292       Вызывает chset.set('-')
293       Выходит из ближайшего цикла или switch — break;
295     Вызывает chset.set(ch, next)
297   Иначе
299     Вызывает chset.set(ch)
301   Записывает в ch значение next
```

<a id="sym-1749490"></a>

## boost::spirit::karma::char_set::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/char/char.hpp, строка 308 · function

```
bool boost::spirit::karma::char_set::test(Attribute const & attr,CharParam & ch,Context &) const
```

AST · строки 308–313

```
311 Записывает в ch значение attr
312 Возвращает chset.test(char_type(attr))
```

<a id="sym-1749491"></a>

## boost::spirit::karma::char_set::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/char/char.hpp, строка 317 · function

```
bool boost::spirit::karma::char_set::test(unused_type,CharParam &,Context &) const
```

AST с фрагментами · строки 317–326

```
323 Вызывает BOOST_SPIRIT_ASSERT_FAIL(CharParam , char_set_not_usable_without_attribute, ())
325 Возвращает false
```

<a id="sym-1749492"></a>

## boost::spirit::karma::char_set::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/char/char.hpp, строка 329 · function

```
info boost::spirit::karma::char_set::what(Context &) const
```

Возвращает результат info с аргументами "char-set". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 329–332

```
331 Возвращает info("char-set")
```

<a id="sym-1749493"></a>

## boost::spirit::karma::detail::basic_literal::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/char/char.hpp, строка 358 · function

```
result_type boost::spirit::karma::detail::basic_literal::operator ()(Char ch,unused_type) const
```

Возвращает результат result_type с аргументами ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 358–361

```
360 Возвращает result_type(ch)
```

<a id="sym-1749494"></a>

## boost::spirit::karma::detail::basic_literal::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/char/char.hpp, строка 364 · function

```
result_type boost::spirit::karma::detail::basic_literal::operator ()(Char const * str,unused_type) const
```

Возвращает результат result_type с аргументами str[0]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 364–367

```
366 Возвращает result_type(str[0])
```

<a id="sym-1749495"></a>

## boost::spirit::karma::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/char/char.hpp, строка 404 · function

```
result_type boost::spirit::karma::make_primitive::operator ()(unused_type,unused_type) const
```

Возвращает результат result_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 404–407

```
406 Возвращает result_type()
```

<a id="sym-1749496"></a>

## boost::spirit::karma::detail::make_char_direct::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/char/char.hpp, строка 434 · function

```
result_type boost::spirit::karma::detail::make_char_direct::operator ()(Terminal const & term,unused_type) const
```

AST · строки 434–437

```
436 Возвращает result_type(fusion::at_c<0>(term.args))
```

<a id="sym-1749497"></a>

## boost::spirit::karma::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/char/char.hpp, строка 484 · function

```
result_type boost::spirit::karma::make_primitive::operator ()(Terminal const & term,unused_type) const
```

AST · строки 484–487

```
486 Возвращает result_type(fusion::at_c<0>(term.args)[0])
```

<a id="sym-1749498"></a>

## boost::spirit::karma::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/char/char.hpp, строка 512 · function

```
result_type boost::spirit::karma::make_primitive::operator ()(Terminal const & term,unused_type) const
```

AST · строки 512–516

```
514 Возвращает result_type(fusion::at_c<0>(term.args) , fusion::at_c<1>(term.args))
```

<a id="sym-1749499"></a>

## boost::spirit::karma::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/char/char.hpp, строка 539 · function

```
result_type boost::spirit::karma::make_primitive::operator ()(Terminal const & term,unused_type) const
```

AST · строки 539–543

```
541 Возвращает result_type(fusion::at_c<0>(term.args)[0] , fusion::at_c<1>(term.args)[0])
```

<a id="sym-1749500"></a>

## boost::spirit::karma::char_class::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/char/char_class.hpp, строка 86 · function

```
bool boost::spirit::karma::char_class::test(Attribute const & attr,CharParam & ch,Context &) const
```

AST · строки 86–92

```
88 Записывает в ch значение attr
90 Объявляет — using spirit::char_class::classify;
91 Возвращает classify<char_encoding>::is(classification(), attr)
```

<a id="sym-1749501"></a>

## boost::spirit::karma::char_class::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/char/char_class.hpp, строка 96 · function

```
bool boost::spirit::karma::char_class::test(unused_type,CharParam &,Context &) const
```

AST с фрагментами · строки 96–105

```
102 Вызывает BOOST_SPIRIT_ASSERT_FAIL(CharParam , char_class_not_usable_without_attribute, ())
104 Возвращает false
```

<a id="sym-1749502"></a>

## boost::spirit::karma::char_class::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/char/char_class.hpp, строка 108 · function

```
info boost::spirit::karma::char_class::what(Context const &)
```

AST · строки 108–112

```
110 Операция — typedef spirit::char_class::what<char_encoding> what_;
111 Возвращает info(what_::is(classification()))
```

<a id="sym-1749503"></a>

## boost::spirit::karma::any_space::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/char/char_class.hpp, строка 136 · function

```
bool boost::spirit::karma::any_space::test(Attribute const & attr,CharParam & ch,Context &) const
```

AST · строки 136–142

```
138 Записывает в ch значение CharParam(attr)
140 Объявляет — using spirit::char_class::classify;
141 Возвращает classify<char_encoding>::is(tag::space(), attr)
```

<a id="sym-1749504"></a>

## boost::spirit::karma::any_space::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/char/char_class.hpp, строка 146 · function

```
bool boost::spirit::karma::any_space::test(unused_type,CharParam & ch,Context &) const
```

AST · строки 146–150

```
148 Записывает в ch значение ' '
149 Возвращает true
```

<a id="sym-1749505"></a>

## boost::spirit::karma::any_space::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/char/char_class.hpp, строка 153 · function

```
info boost::spirit::karma::any_space::what(Context const &)
```

Возвращает результат info с аргументами "space". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–156

```
155 Возвращает info("space")
```

<a id="sym-1749506"></a>

## boost::spirit::karma::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/char/char_class.hpp, строка 206 · function

```
result_type boost::spirit::karma::make_primitive::operator ()(unused_type,unused_type) const
```

Возвращает результат result_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–209

```
208 Возвращает result_type()
```

<a id="sym-1749507"></a>

## boost::spirit::karma::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/char/char_class.hpp, строка 218 · function

```
result_type boost::spirit::karma::make_primitive::operator ()(unused_type,unused_type) const
```

Возвращает результат result_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–221

```
220 Возвращает result_type()
```

<a id="sym-1749508"></a>

## boost::spirit::karma::char_generator::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/char/char_generator.hpp, строка 73 · function

```
bool boost::spirit::karma::char_generator::generate(OutputIterator & sink,Context & context,Delimiter const & d,Attribute const & attr) const
```

AST · строки 73–85

```
76 Если (!traits::has_optional_value(attr))
77   Возвращает false
79 Объявляет — Attr ch = Attr();
80 Если (!this->derived().test(traits::extract_from<Attr>(attr, context), ch, context))
81   Возвращает false
83 Возвращает karma::detail::generate_to(sink, ch, char_encoding(), tag()) && karma::delimit_out(sink, d)
```

<a id="sym-1749509"></a>

## boost::spirit::karma::negated_char_generator::negated_char_generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/char/char_generator.hpp, строка 102 · function

```
boost::spirit::karma::negated_char_generator::negated_char_generator(Positive const & positive)
```

AST · строки 102–103

```
103 Инициализирует — : positive(positive)
103 Пустое тело функции.
```

<a id="sym-1749510"></a>

## boost::spirit::karma::negated_char_generator::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/char/char_generator.hpp, строка 106 · function

```
bool boost::spirit::karma::negated_char_generator::test(Attribute const & attr,CharParam & ch,Context & context) const
```

AST · строки 106–109

```
108 Возвращает !positive.test(attr, ch, context)
```

<a id="sym-1749511"></a>

## boost::spirit::karma::negated_char_generator::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/char/char_generator.hpp, строка 112 · function

```
info boost::spirit::karma::negated_char_generator::what(Context & context) const
```

AST · строки 112–115

```
114 Возвращает info("not", positive.what(context))
```

<a id="sym-1749512"></a>

## boost::spirit::karma::detail::make_negated_char_generator::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/char/char_generator.hpp, строка 129 · function

```
result_type boost::spirit::karma::detail::make_negated_char_generator::operator ()(Positive const & positive) const
```

Возвращает результат result_type с аргументами positive. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает result_type(positive)
```

<a id="sym-1749513"></a>

## boost::spirit::karma::detail::make_negated_char_generator::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/char/char_generator.hpp, строка 139 · function

```
result_type boost::spirit::karma::detail::make_negated_char_generator::operator ()(negated_char_generator<Positive> const & ncg) const
```

AST · строки 139–142

```
141 Возвращает ncg.positive
```

<a id="sym-1749514"></a>

## boost::spirit::karma::make_composite::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/char/char_generator.hpp, строка 161 · function

```
result_type boost::spirit::karma::make_composite::operator ()(Elements const & elements,unused_type) const
```

AST · строки 161–165

```
163 Возвращает detail::make_negated_char_generator<subject>()( fusion::at_c<0>(elements))
```

<a id="sym-1749515"></a>

## boost::spirit::karma::BOOST_SCOPED_ENUM_START

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/delimit_flag.hpp, строка 18 · function

```
boost::spirit::karma::BOOST_SCOPED_ENUM_START(delimit_flag)
```

Текст тела в диапазоне Ctags · строки 18–22

```
20 Строка реализации — predelimit,         // force predelimiting in generate_delimited()
21 Строка реализации — dont_predelimit     // inhibit predelimiting in generate_delimited()
```

<a id="sym-1749516"></a>

## boost::spirit::karma::delimit_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/delimit_out.hpp, строка 23 · function

```
bool boost::spirit::karma::delimit_out(OutputIterator & sink,Delimiter const & d)
```

Возвращает результат d.generate с аргументами sink, unused, unused, unused. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает d.generate(sink, unused, unused, unused)
```

<a id="sym-1749517"></a>

## boost::spirit::karma::delimit_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/delimit_out.hpp, строка 29 · function

```
bool boost::spirit::karma::delimit_out(OutputIterator &,unused_type)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–32

```
31 Возвращает true
```

<a id="sym-1749518"></a>

## boost::spirit::karma::delimit_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/delimit_out.hpp, строка 36 · function

```
bool boost::spirit::karma::delimit_out(OutputIterator &,detail::unused_delimiter<Delimiter> const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–40

```
39 Возвращает true
```

<a id="sym-1749519"></a>

## boost::spirit::karma::detail::alternative_generate::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/alternative_function.hpp, строка 41 · function

```
bool boost::spirit::karma::detail::alternative_generate::call(Component const &,OutputIterator &,Context &,Delimiter const &,Attribute const &,bool & failed)
```

AST · строки 41–46

```
44 Записывает в failed значение true
45 Возвращает false
```

<a id="sym-1749520"></a>

## boost::spirit::karma::detail::alternative_generate::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/alternative_function.hpp, строка 54 · function

```
bool boost::spirit::karma::detail::alternative_generate::call(Component const & component,OutputIterator & sink,Context & ctx,Delimiter const & d,unused_type,bool &)
```

AST · строки 54–62

```
57 Ветка препроцессора — #if BOOST_WORKAROUND(BOOST_MSVC, BOOST_TESTED_AT(1600))
58   Операция — (void)component
61 Возвращает component.generate(sink, ctx, d, unused)
```

<a id="sym-1749521"></a>

## boost::spirit::karma::detail::alternative_generate::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/alternative_function.hpp, строка 86 · function

```
bool boost::spirit::karma::detail::alternative_generate::call(Component const & component,OutputIterator & sink,Context & ctx,Delimiter const & d,Attribute const & attr,bool &)
```

AST · строки 86–94

```
89 Ветка препроцессора — #if BOOST_WORKAROUND(BOOST_MSVC, BOOST_TESTED_AT(1600))
90   Операция — (void)component
92 Возвращает call(component, sink, ctx, d, attr , spirit::traits::not_is_variant_or_variant_in_optional<Attribute, karma::domain>())
```

<a id="sym-1749522"></a>

## boost::spirit::karma::detail::alternative_generate::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/alternative_function.hpp, строка 98 · function

```
bool boost::spirit::karma::detail::alternative_generate::call(Component const & component,OutputIterator & sink,Context & ctx,Delimiter const & d,Attribute const & attr,mpl::true_)
```

AST · строки 98–105

```
101 Ветка препроцессора — #if BOOST_WORKAROUND(BOOST_MSVC, BOOST_TESTED_AT(1600))
102   Операция — (void)component
104 Возвращает component.generate(sink, ctx, d, attr)
```

<a id="sym-1749523"></a>

## boost::spirit::karma::detail::alternative_generate::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/alternative_function.hpp, строка 109 · function

```
bool boost::spirit::karma::detail::alternative_generate::call(Component const & component,OutputIterator & sink,Context & ctx,Delimiter const & d,Attribute const & attr,mpl::false_)
```

AST · строки 109–134

```
112 Ветка препроцессора — #if BOOST_WORKAROUND(BOOST_MSVC, BOOST_TESTED_AT(1600))
113   Операция — (void)component
115 Операция — typedef traits::compute_compatible_component<Expected, Attribute, domain> component_type;
120 Если (!traits::has_optional_value(attr))
121   Возвращает false
125 Объявляет — typename traits::optional_attribute<Attribute>::type attr_ = traits::optional_value(attr);
127 Если (!component_type::is_compatible(spirit::traits::which(attr_)))
128   Возвращает false
131 Операция — typedef typename component_type::compatible_type compatible_type;
132 Возвращает component.generate(sink, ctx, d , boost::get<compatible_type>(attr_))
```

<a id="sym-1749524"></a>

## boost::spirit::karma::detail::alternative_generate_function::alternative_generate_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/alternative_function.hpp, строка 150 · function

```
boost::spirit::karma::detail::alternative_generate_function::alternative_generate_function(OutputIterator & sink_,Context & ctx_,Delimiter const & d,Attribute const & attr_)
```

AST · строки 150–152

```
152 Инициализирует — : sink(sink_), ctx(ctx_), delim(d), attr(attr_)
152 Пустое тело функции.
```

<a id="sym-1749525"></a>

## boost::spirit::karma::detail::alternative_generate_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/alternative_function.hpp, строка 155 · function

```
bool boost::spirit::karma::detail::alternative_generate_function::operator ()(Component const & component)
```

AST · строки 155–176

```
157 Операция — typedef typename traits::attribute_of<Component, Context>::type expected_type;
160 Операция — typedef alternative_generate<Component, Attribute, expected_type> generate;
166 Объявляет — detail::enable_buffering<OutputIterator> buffering(sink);
167 Объявляет — bool r = false;
168 Объявляет — bool failed = false;
170 Объявляет — detail::disable_counting<OutputIterator> nocounting(sink);
171 Записывает в r значение generate::call(component, sink, ctx, delim, attr, failed)
173 Если (r)
174   Вызывает buffering.buffer_copy()
175 Возвращает r
```

<a id="sym-1749526"></a>

## boost::spirit::karma::detail::alternative_generate_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/alternative_function.hpp, строка 180 · function

```
bool boost::spirit::karma::detail::alternative_generate_function::operator ()(buffer_directive<Component> const & component)
```

AST · строки 180–191

```
182 Операция — typedef typename traits::attribute_of<Component, Context>::type expected_type;
185 Операция — typedef alternative_generate< buffer_directive<Component>, Attribute, expected_type> generate;
189 Объявляет — bool failed = false;
190 Возвращает generate::call(component, sink, ctx, delim, attr, failed)
```

<a id="sym-1749527"></a>

## boost::spirit::karma::detail::alternative_generate_function::alternative_generate_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/alternative_function.hpp, строка 205 · function

```
boost::spirit::karma::detail::alternative_generate_function::alternative_generate_function(OutputIterator & sink_,Context & ctx_,Delimiter const & d,Attribute const & attr_)
```

AST · строки 205–207

```
207 Инициализирует — : sink(sink_), ctx(ctx_), delim(d), attr(attr_), failed(false)
207 Пустое тело функции.
```

<a id="sym-1749528"></a>

## boost::spirit::karma::detail::alternative_generate_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/alternative_function.hpp, строка 210 · function

```
bool boost::spirit::karma::detail::alternative_generate_function::operator ()(Component const & component)
```

AST · строки 210–236

```
212 Операция — typedef typename traits::attribute_of<Component, Context>::type expected_type;
215 Операция — typedef alternative_generate<Component, Attribute, expected_type> generate;
219 Если (failed)
220   Возвращает false
224 Объявляет — detail::enable_buffering<OutputIterator> buffering(sink);
225 Объявляет — bool r = false;
227 Объявляет — detail::disable_counting<OutputIterator> nocounting(sink);
228 Записывает в r значение generate::call(component, sink, ctx, delim, attr, failed)
230 Если (r && !failed)
232   Вызывает buffering.buffer_copy()
233   Возвращает true
235 Возвращает false
```

<a id="sym-1749529"></a>

## boost::spirit::traits::as

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/as.hpp, строка 28 · function

```
spirit::result_of::attribute_as<T,Attribute>::type boost::spirit::traits::as(Attribute const & attr)
```

AST · строки 28–31

```
30 Возвращает attribute_as<T, Attribute>::call(attr)
```

<a id="sym-1749530"></a>

## boost::spirit::traits::as

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/as.hpp, строка 34 · function

```
unused_type boost::spirit::traits::as(unused_type)
```

AST · строки 34–37

```
36 Возвращает unused
```

<a id="sym-1749531"></a>

## boost::spirit::traits::valid_as

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/as.hpp, строка 41 · function

```
bool boost::spirit::traits::valid_as(Attribute const & attr)
```

AST · строки 41–44

```
43 Возвращает attribute_as<T, Attribute>::is_valid(attr)
```

<a id="sym-1749532"></a>

## boost::spirit::traits::valid_as

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/as.hpp, строка 47 · function

```
bool boost::spirit::traits::valid_as(unused_type)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–50

```
49 Возвращает true
```

<a id="sym-1749533"></a>

## boost::spirit::karma::transform_attribute::pre

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/attributes.hpp, строка 21 · function

```
Transformed boost::spirit::karma::transform_attribute::pre(Exposed & val)
```

AST · строки 21–24

```
23 Возвращает Transformed(traits::extract_from<Transformed>(val, unused))
```

<a id="sym-1749534"></a>

## boost::spirit::karma::disable_if::type::pre

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/attributes.hpp, строка 33 · function

```
Transformed const & boost::spirit::karma::disable_if::type::pre(boost::optional<Exposed> const & val)
```

Границы Ctags · строки 33–36

```
35 Возвращает boost::get<Transformed>(val)
```

<a id="sym-1749535"></a>

## boost::spirit::karma::transform_attribute::pre

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/attributes.hpp, строка 43 · function

```
Attribute const & boost::spirit::karma::transform_attribute::pre(Attribute const & val)
```

Границы Ctags · строки 43–43

```
43 Возвращает val
```

<a id="sym-1749536"></a>

## boost::spirit::karma::transform_attribute::pre

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/attributes.hpp, строка 52 · function

```
unused_type boost::spirit::karma::transform_attribute::pre(unused_type)
```

AST · строки 52–52

```
52 Возвращает unused
```

<a id="sym-1749537"></a>

## boost::spirit::karma::detail::default_width::operator int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/default_width.hpp, строка 49 · function

```
boost::spirit::karma::detail::default_width::operator int() const
```

Границы Ctags · строки 49–52

```
51 Возвращает BOOST_KARMA_DEFAULT_FIELD_LENGTH
```

<a id="sym-1749538"></a>

## boost::spirit::karma::detail::default_max_width::operator int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/default_width.hpp, строка 58 · function

```
boost::spirit::karma::detail::default_max_width::operator int() const
```

Границы Ctags · строки 58–61

```
60 Возвращает BOOST_KARMA_DEFAULT_FIELD_MAXWIDTH
```

<a id="sym-1749539"></a>

## boost::spirit::karma::detail::default_columns::operator int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/default_width.hpp, строка 67 · function

```
boost::spirit::karma::detail::default_columns::operator int() const
```

Границы Ctags · строки 67–70

```
69 Возвращает BOOST_KARMA_DEFAULT_COLUMNS
```

<a id="sym-1749540"></a>

## boost::spirit::traits::extract_from_attribute_base::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/extract_from.hpp, строка 53 · function

```
type boost::spirit::traits::extract_from_attribute_base::call(Attribute const & attr,Context &)
```

AST · строки 53–56

```
55 Возвращает attr
```

<a id="sym-1749541"></a>

## boost::spirit::traits::extract_from_attribute_base::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/extract_from.hpp, строка 74 · function

```
type boost::spirit::traits::extract_from_attribute_base::call(Attribute const & attr,Context & ctx)
```

AST · строки 74–77

```
76 Возвращает extract_from<Exposed>(fusion::at_c<0>(attr), ctx)
```

<a id="sym-1749542"></a>

## boost::spirit::traits::extract_from_attribute::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/extract_from.hpp, строка 92 · function

```
type boost::spirit::traits::extract_from_attribute::call(boost::optional<Attribute> const & attr,Context & ctx)
```

AST · строки 92–95

```
94 Возвращает extract_from<Exposed>(boost::get<Attribute>(attr), ctx)
```

<a id="sym-1749543"></a>

## boost::spirit::traits::extract_from_attribute::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/extract_from.hpp, строка 104 · function

```
type boost::spirit::traits::extract_from_attribute::call(boost::optional<Attribute const> const & attr,Context & ctx)
```

AST · строки 104–107

```
106 Возвращает extract_from<Exposed>(boost::get<Attribute const>(attr), ctx)
```

<a id="sym-1749544"></a>

## boost::spirit::traits::extract_from_attribute::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/extract_from.hpp, строка 117 · function

```
type boost::spirit::traits::extract_from_attribute::call(reference_wrapper<Attribute> const & attr,Context & ctx)
```

AST · строки 117–120

```
119 Возвращает extract_from<Exposed>(attr.get(), ctx)
```

<a id="sym-1749545"></a>

## boost::spirit::traits::extract_from_container::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/extract_from.hpp, строка 141 · function

```
type boost::spirit::traits::extract_from_container::call(Attribute const & attr,Context &,mpl::true_,Pred)
```

AST · строки 141–151

```
144 Операция — typedef typename traits::container_iterator<Attribute const>::type iterator_type;
147 Объявляет — iterator_type it = traits::begin(attr);
148 Объявляет — type result = *it;
149 Операция — ++it
150 Возвращает result
```

<a id="sym-1749546"></a>

## boost::spirit::traits::extract_from_container::append_to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/extract_from.hpp, строка 155 · function

```
void boost::spirit::traits::extract_from_container::append_to_string(Exposed & result,Iterator begin,Iterator end)
```

AST · строки 155–159

```
157 Цикл — for (Iterator i = begin; i != end; ++i)
158   Вызывает push_back(result, *i)
```

<a id="sym-1749547"></a>

## boost::spirit::traits::extract_from_container::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/extract_from.hpp, строка 162 · function

```
type boost::spirit::traits::extract_from_container::call(Attribute const & attr,Context &,mpl::false_,mpl::true_)
```

AST · строки 162–170

```
164 Операция — typedef typename char_type_of<Attribute>::type char_type;
166 Объявляет — Exposed result;
167 Вызывает append_to_string(result, traits::get_begin<char_type>(attr) , traits::get_end<char_type>(attr))
169 Возвращает result
```

<a id="sym-1749548"></a>

## boost::spirit::traits::extract_from_container::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/extract_from.hpp, строка 174 · function

```
type boost::spirit::traits::extract_from_container::call(Attribute const & attr,Context &,mpl::false_,mpl::false_)
```

Возвращает результат type с аргументами attr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–177

```
176 Возвращает type(attr)
```

<a id="sym-1749549"></a>

## boost::spirit::traits::extract_from_container::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/extract_from.hpp, строка 180 · function

```
type boost::spirit::traits::extract_from_container::call(Attribute const & attr,Context & ctx)
```

AST · строки 180–189

```
182 Операция — typedef typename mpl::and_< traits::is_string<Exposed>, traits::is_string<Attribute> >::type handle_strings;
187 Возвращает call(attr, ctx, is_convertible_to_value_type() , handle_strings())
```

<a id="sym-1749550"></a>

## boost::spirit::traits::extract_from_container::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/extract_from.hpp, строка 198 · function

```
type boost::spirit::traits::extract_from_container::call(Attribute const & attr,Context &)
```

AST · строки 198–201

```
200 Возвращает attr
```

<a id="sym-1749551"></a>

## boost::spirit::traits::detail::extract_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/extract_from.hpp, строка 210 · function

```
spirit::result_of::extract_from<Exposed,Attribute>::type boost::spirit::traits::detail::extract_from(Attribute const & attr,Context & ctx,mpl::false_)
```

AST · строки 210–213

```
212 Возвращает extract_from_attribute<Attribute, Exposed>::call(attr, ctx)
```

<a id="sym-1749552"></a>

## boost::spirit::traits::detail::extract_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/extract_from.hpp, строка 219 · function

```
spirit::result_of::extract_from<Exposed,Attribute>::type boost::spirit::traits::detail::extract_from(Attribute const & attr,Context & ctx,mpl::true_)
```

AST · строки 219–222

```
221 Возвращает extract_from_container<Attribute, Exposed>::call(attr, ctx)
```

<a id="sym-1749553"></a>

## boost::spirit::traits::extract_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/extract_from.hpp, строка 227 · function

```
spirit::result_of::extract_from<Exposed,Attribute>::type boost::spirit::traits::extract_from(Attribute const & attr,Context & ctx,typename enable_if<traits::not_is_unused<Attribute>>::type *)
```

AST · строки 227–242

```
234 Операция — typedef typename mpl::and_< traits::is_container<Attribute> , traits::not_is_variant<Attribute> , traits::not_is_optional<Attribute> >::type is_not_wrapped_container;
240 Возвращает detail::extract_from<Exposed>(attr, ctx , is_not_wrapped_container())
```

<a id="sym-1749554"></a>

## boost::spirit::traits::extract_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/extract_from.hpp, строка 245 · function

```
unused_type boost::spirit::traits::extract_from(unused_type,Context &)
```

AST · строки 245–248

```
247 Возвращает unused
```

<a id="sym-1749555"></a>

## boost::spirit::karma::detail::fail_function::fail_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/fail_function.hpp, строка 28 · function

```
boost::spirit::karma::detail::fail_function::fail_function(OutputIterator & sink_,Context & context_,Delimiter const & delim_)
```

AST · строки 28–31

```
30 Инициализирует — : sink(sink_), ctx(context_), delim(delim_)
31 Пустое тело функции.
```

<a id="sym-1749556"></a>

## boost::spirit::karma::detail::fail_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/fail_function.hpp, строка 34 · function

```
bool boost::spirit::karma::detail::fail_function::operator ()(Component const & component,Attribute const & attr) const
```

AST · строки 34–41

```
36 Ветка препроцессора — #if BOOST_WORKAROUND(BOOST_MSVC, BOOST_TESTED_AT(1600))
37   Операция — (void)component
40 Возвращает !component.generate(sink, ctx, delim, attr)
```

<a id="sym-1749557"></a>

## boost::spirit::karma::detail::fail_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/fail_function.hpp, строка 44 · function

```
bool boost::spirit::karma::detail::fail_function::operator ()(Component const & component) const
```

AST · строки 44–51

```
46 Ветка препроцессора — #if BOOST_WORKAROUND(BOOST_MSVC, BOOST_TESTED_AT(1600))
47   Операция — (void)component
50 Возвращает !component.generate(sink, ctx, delim, unused)
```

<a id="sym-1749558"></a>

## boost::spirit::karma::detail::generate_impl::BOOST_SPIRIT_ASSERT_MATCH

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/generate.hpp, строка 32 · prototype

```
boost::spirit::karma::detail::generate_impl::BOOST_SPIRIT_ASSERT_MATCH(karma::domain,Expr)
```

[Одноимённые определения макроса](macros.md#macro-140)

Комментарий исходника

```
Report invalid expression error as early as possible.
If you got an error_invalid_expression error message here,
then the expression (Expr) is not a valid spirit karma expression.
Did you intend to use the auto_ facilities while forgetting to
#include <boost/spirit/include/karma_auto.hpp>?
```

<a id="sym-1749559"></a>

## boost::spirit::karma::detail::generate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/generate.hpp, строка 40 · function

```
bool boost::spirit::karma::detail::generate_impl::call(OutputIterator & target_sink,Expr const & expr)
```

AST · строки 40–53

```
44 Операция — typedef traits::properties_of< typename result_of::compile<karma::domain, Expr>::type > properties;
49 Объявляет — output_iterator<OutputIterator , mpl::int_<properties::value> > sink(target_sink);
51 Возвращает compile<karma::domain>(expr). generate(sink, unused, unused, unused)
```

<a id="sym-1749560"></a>

## boost::spirit::karma::detail::generate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/generate.hpp, строка 56 · function

```
bool boost::spirit::karma::detail::generate_impl::call(detail::output_iterator<OutputIterator,Properties> & sink,Expr const & expr)
```

AST · строки 56–62

```
60 Возвращает compile<karma::domain>(expr). generate(sink, unused, unused, unused)
```

<a id="sym-1749561"></a>

## boost::spirit::karma::detail::generate_delimited_impl::BOOST_SPIRIT_ASSERT_MATCH

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/generate.hpp, строка 74 · prototype

```
boost::spirit::karma::detail::generate_delimited_impl::BOOST_SPIRIT_ASSERT_MATCH(karma::domain,Expr)
```

[Одноимённые определения макроса](macros.md#macro-140)

Комментарий исходника

```
Report invalid expression error as early as possible.
If you got an error_invalid_expression error message here,
then the expression (Expr) is not a valid spirit karma expression.
Did you intend to use the auto_ facilities while forgetting to
#include <boost/spirit/include/karma_auto.hpp>?
```

<a id="sym-1749562"></a>

## boost::spirit::karma::detail::generate_delimited_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/generate.hpp, строка 82 · function

```
bool boost::spirit::karma::detail::generate_delimited_impl::call(OutputIterator & target_sink,Expr const & expr,Delimiter const & delimiter,BOOST_SCOPED_ENUM (delimit_flag)pre_delimit)
```

AST · строки 82–100

```
88 Операция — typedef traits::properties_of< typename result_of::compile<karma::domain, Expr>::type > properties;
91 Операция — typedef traits::properties_of< typename result_of::compile<karma::domain, Delimiter>::type > delimiter_properties;
96 Объявляет — detail::output_iterator<OutputIterator , mpl::int_<properties::value | delimiter_properties::value> > sink(target_sink);
99 Возвращает call(sink, expr, delimiter, pre_delimit)
```

<a id="sym-1749563"></a>

## boost::spirit::karma::detail::generate_delimited_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/generate.hpp, строка 104 · function

```
bool boost::spirit::karma::detail::generate_delimited_impl::call(detail::output_iterator<OutputIterator,Properties> & sink,Expr const & expr,Delimiter const & delimiter,BOOST_SCOPED_ENUM (delimit_flag)pre_delimit)
```

AST · строки 104–125

```
113 Вызывает BOOST_SPIRIT_ASSERT_MATCH(karma::domain, Delimiter)
115 Объявляет — typename result_of::compile<karma::domain, Delimiter>::type const delimiter_ = compile<karma::domain>(delimiter);
118 Если (pre_delimit == delimit_flag::predelimit && !karma::delimit_out(sink, delimiter_))
121   Возвращает false
123 Возвращает compile<karma::domain>(expr). generate(sink, unused, delimiter_, unused)
```

<a id="sym-1749564"></a>

## boost::spirit::karma::detail::generate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/generate_auto.hpp, строка 31 · function

```
bool boost::spirit::karma::detail::generate_impl::call(OutputIterator & sink,Expr const & expr)
```

AST · строки 31–36

```
35 Возвращает karma::generate(sink, create_generator<Expr>(), expr)
```

<a id="sym-1749565"></a>

## boost::spirit::karma::detail::generate_delimited_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/generate_auto.hpp, строка 49 · function

```
bool boost::spirit::karma::detail::generate_delimited_impl::call(OutputIterator & sink,Expr const & expr,Delimiter const & delimiter,BOOST_SCOPED_ENUM (delimit_flag)pre_delimit)
```

AST · строки 49–57

```
55 Возвращает karma::generate_delimited( sink, create_generator<Expr>(), delimiter, pre_delimit, expr)
```

<a id="sym-1749566"></a>

## boost::spirit::karma::detail::generate_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/generate_to.hpp, строка 28 · function

```
bool boost::spirit::karma::detail::generate_to(OutputIterator & sink,Attribute const & p,CharEncoding,Tag)
```

AST · строки 28–33

```
30 Записывает в *sink значение spirit::char_class::convert<CharEncoding>::to(Tag(), p)
31 Операция — ++sink
32 Возвращает detail::sink_is_good(sink)
```

<a id="sym-1749567"></a>

## boost::spirit::karma::detail::generate_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/generate_to.hpp, строка 37 · function

```
bool boost::spirit::karma::detail::generate_to(OutputIterator & sink,Attribute const & p,unused_type,unused_type)
```

AST · строки 37–42

```
39 Записывает в *sink значение p
40 Операция — ++sink
41 Возвращает detail::sink_is_good(sink)
```

<a id="sym-1749568"></a>

## boost::spirit::karma::detail::generate_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/generate_to.hpp, строка 45 · function

```
bool boost::spirit::karma::detail::generate_to(OutputIterator &,unused_type,CharEncoding,Tag)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–48

```
47 Возвращает true
```

<a id="sym-1749569"></a>

## boost::spirit::karma::detail::generate_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/generate_to.hpp, строка 52 · function

```
bool boost::spirit::karma::detail::generate_to(OutputIterator & sink,Attribute const & p)
```

AST · строки 52–57

```
54 Записывает в *sink значение p
55 Операция — ++sink
56 Возвращает detail::sink_is_good(sink)
```

<a id="sym-1749570"></a>

## boost::spirit::karma::detail::generate_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/generate_to.hpp, строка 60 · function

```
bool boost::spirit::karma::detail::generate_to(OutputIterator &,unused_type)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 60–63

```
62 Возвращает true
```

<a id="sym-1749571"></a>

## boost::spirit::karma::detail::indirect_iterator::indirect_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/indirect_iterator.hpp, строка 42 · function

```
boost::spirit::karma::detail::indirect_iterator::indirect_iterator(Iterator & iter)
```

AST · строки 42–44

```
43 Инициализирует — : iter_(&iter)
44 Пустое тело функции.
```

<a id="sym-1749572"></a>

## boost::spirit::karma::detail::indirect_iterator::indirect_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/indirect_iterator.hpp, строка 45 · function

```
boost::spirit::karma::detail::indirect_iterator::indirect_iterator(indirect_iterator const & iter)
```

AST · строки 45–47

```
46 Инициализирует — : iter_(iter.iter_)
47 Пустое тело функции.
```

<a id="sym-1749573"></a>

## boost::spirit::karma::detail::indirect_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/indirect_iterator.hpp, строка 52 · function

```
void boost::spirit::karma::detail::indirect_iterator::increment()
```

AST · строки 52–55

```
54 Операция — ++*iter_
```

<a id="sym-1749574"></a>

## boost::spirit::karma::detail::indirect_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/indirect_iterator.hpp, строка 57 · function

```
bool boost::spirit::karma::detail::indirect_iterator::equal(indirect_iterator const & other) const
```

AST · строки 57–60

```
59 Возвращает *iter_ == *other.iter_
```

<a id="sym-1749575"></a>

## boost::spirit::karma::detail::indirect_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/indirect_iterator.hpp, строка 62 · function

```
base_reference_type boost::spirit::karma::detail::indirect_iterator::dereference() const
```

AST · строки 62–65

```
64 Возвращает **iter_
```

<a id="sym-1749576"></a>

## boost::spirit::karma::detail::position_sink::position_sink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 37 · function

```
boost::spirit::karma::detail::position_sink::position_sink()
```

AST · строки 37–37

```
37 Инициализирует — : count(0), line(1), column(1)
37 Пустое тело функции.
```

<a id="sym-1749577"></a>

## boost::spirit::karma::detail::position_sink::tidy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 38 · function

```
void boost::spirit::karma::detail::position_sink::tidy()
```

AST · строки 38–38

```
38 Записывает в count значение 0
38 Записывает в line значение 1
38 Записывает в column значение 1
```

<a id="sym-1749578"></a>

## boost::spirit::karma::detail::position_sink::output

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 41 · function

```
void boost::spirit::karma::detail::position_sink::output(T const & value)
```

AST · строки 41–51

```
43 Операция — ++count
44 Если (value == '\n')
45   Операция — ++line
46   Записывает в column значение 1
48 Иначе
49   Операция — ++column
```

<a id="sym-1749579"></a>

## boost::spirit::karma::detail::position_sink::get_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 52 · function

```
std::size_t boost::spirit::karma::detail::position_sink::get_count() const
```

AST · строки 52–52

```
52 Возвращает count
```

<a id="sym-1749580"></a>

## boost::spirit::karma::detail::position_sink::get_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 53 · function

```
std::size_t boost::spirit::karma::detail::position_sink::get_line() const
```

AST · строки 53–53

```
53 Возвращает line
```

<a id="sym-1749581"></a>

## boost::spirit::karma::detail::position_sink::get_column

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 54 · function

```
std::size_t boost::spirit::karma::detail::position_sink::get_column() const
```

AST · строки 54–54

```
54 Возвращает column
```

<a id="sym-1749582"></a>

## boost::spirit::karma::detail::position_policy::position_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 65 · function

```
boost::spirit::karma::detail::position_policy::position_policy()
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-1749583"></a>

## boost::spirit::karma::detail::position_policy::position_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 66 · function

```
boost::spirit::karma::detail::position_policy::position_policy(position_policy const & rhs)
```

AST · строки 66–67

```
67 Инициализирует — : track_position_data(rhs.track_position_data)
67 Пустое тело функции.
```

<a id="sym-1749584"></a>

## boost::spirit::karma::detail::position_policy::output

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 70 · function

```
void boost::spirit::karma::detail::position_policy::output(T const & value)
```

Передаёт управление track_position_data.output с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 70–74

```
73 Вызывает track_position_data.output(value)
```

<a id="sym-1749585"></a>

## boost::spirit::karma::detail::position_policy::get_out_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 77 · function

```
std::size_t boost::spirit::karma::detail::position_policy::get_out_count() const
```

Возвращает результат track_position_data.get_count без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает track_position_data.get_count()
```

<a id="sym-1749586"></a>

## boost::spirit::karma::detail::position_policy::get_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 83 · function

```
std::size_t boost::spirit::karma::detail::position_policy::get_line() const
```

Возвращает результат track_position_data.get_line без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает track_position_data.get_line()
```

<a id="sym-1749587"></a>

## boost::spirit::karma::detail::position_policy::get_column

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 89 · function

```
std::size_t boost::spirit::karma::detail::position_policy::get_column() const
```

Возвращает результат track_position_data.get_column без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает track_position_data.get_column()
```

<a id="sym-1749588"></a>

## boost::spirit::karma::detail::no_position_policy::no_position_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 100 · function

```
boost::spirit::karma::detail::no_position_policy::no_position_policy()
```

AST · строки 100–100

```
100 Пустое тело функции.
```

<a id="sym-1749589"></a>

## boost::spirit::karma::detail::no_position_policy::no_position_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 101 · function

```
boost::spirit::karma::detail::no_position_policy::no_position_policy(no_position_policy const &)
```

AST · строки 101–101

```
101 Пустое тело функции.
```

<a id="sym-1749590"></a>

## boost::spirit::karma::detail::no_position_policy::output

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 104 · function

```
void boost::spirit::karma::detail::no_position_policy::output(T const &)
```

AST · строки 104–104

```
104 Пустое тело функции.
```

<a id="sym-1749591"></a>

## boost::spirit::karma::detail::counting_sink::counting_sink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 115 · function

```
boost::spirit::karma::detail::counting_sink::counting_sink(OutputIterator & sink_,std::size_t count_=0,bool enabled=true)
```

AST · строки 115–120

```
117 Инициализирует — : count(count_), initial_count(count), prev_count(0), sink(sink_)
119 Записывает в prev_count значение sink.chain_counting(enabled ? this : NULL)
```

<a id="sym-1749592"></a>

## boost::spirit::karma::detail::counting_sink::~counting_sink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 121 · function

```
boost::spirit::karma::detail::counting_sink::~counting_sink()
```

AST · строки 121–126

```
123 Если (prev_count)
124   Вызывает prev_count->update_count(count-initial_count)
125 Вызывает sink.chain_counting(prev_count)
```

<a id="sym-1749593"></a>

## boost::spirit::karma::detail::counting_sink::output

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 128 · function

```
void boost::spirit::karma::detail::counting_sink::output()
```

AST · строки 128–131

```
130 Операция — ++count
```

<a id="sym-1749594"></a>

## boost::spirit::karma::detail::counting_sink::get_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 132 · function

```
std::size_t boost::spirit::karma::detail::counting_sink::get_count() const
```

AST · строки 132–132

```
132 Возвращает count
```

<a id="sym-1749595"></a>

## boost::spirit::karma::detail::counting_sink::update_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 135 · function

```
void boost::spirit::karma::detail::counting_sink::update_count(std::size_t c)
```

AST · строки 135–138

```
137 Обновляет count операцией += с c
```

<a id="sym-1749596"></a>

## boost::spirit::karma::detail::counting_policy::counting_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 152 · function

```
boost::spirit::karma::detail::counting_policy::counting_policy()
```

AST · строки 152–152

```
152 Инициализирует — : count(NULL)
152 Пустое тело функции.
```

<a id="sym-1749597"></a>

## boost::spirit::karma::detail::counting_policy::counting_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 153 · function

```
boost::spirit::karma::detail::counting_policy::counting_policy(counting_policy const & rhs)
```

AST · строки 153–153

```
153 Инициализирует — : count(rhs.count)
153 Пустое тело функции.
```

<a id="sym-1749598"></a>

## boost::spirit::karma::detail::counting_policy::chain_counting

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 156 · function

```
counting_sink<OutputIterator> * boost::spirit::karma::detail::counting_policy::chain_counting(counting_sink<OutputIterator> * count_data)
```

AST · строки 156–162

```
159 Объявляет — counting_sink<OutputIterator>* prev_count = count;
160 Записывает в count значение count_data
161 Возвращает prev_count
```

<a id="sym-1749599"></a>

## boost::spirit::karma::detail::counting_policy::output

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 165 · function

```
void boost::spirit::karma::detail::counting_policy::output(T const &)
```

AST · строки 165–170

```
168 Если (NULL != count)
169   Вызывает count->output()
```

<a id="sym-1749600"></a>

## boost::spirit::karma::detail::no_counting_policy::no_counting_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 178 · function

```
boost::spirit::karma::detail::no_counting_policy::no_counting_policy()
```

AST · строки 178–178

```
178 Пустое тело функции.
```

<a id="sym-1749601"></a>

## boost::spirit::karma::detail::no_counting_policy::no_counting_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 179 · function

```
boost::spirit::karma::detail::no_counting_policy::no_counting_policy(no_counting_policy const &)
```

AST · строки 179–179

```
179 Пустое тело функции.
```

<a id="sym-1749602"></a>

## boost::spirit::karma::detail::no_counting_policy::output

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 182 · function

```
void boost::spirit::karma::detail::no_counting_policy::output(T const &)
```

AST · строки 182–182

```
182 Пустое тело функции.
```

<a id="sym-1749603"></a>

## boost::spirit::karma::detail::buffer_sink::buffer_sink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 201 · function

```
boost::spirit::karma::detail::buffer_sink::buffer_sink()
```

AST · строки 201–202

```
202 Инициализирует — : width(0)
202 Пустое тело функции.
```

<a id="sym-1749604"></a>

## boost::spirit::karma::detail::buffer_sink::~buffer_sink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 204 · function

```
boost::spirit::karma::detail::buffer_sink::~buffer_sink()
```

Передаёт управление tidy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 204–207

```
206 Вызывает tidy()
```

<a id="sym-1749605"></a>

## boost::spirit::karma::detail::buffer_sink::enable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 209 · function

```
void boost::spirit::karma::detail::buffer_sink::enable(std::size_t width_)
```

AST · строки 209–214

```
211 Вызывает tidy()
212 Записывает в width значение (width_ == std::size_t(-1)) ? 0 : width_
213 Вызывает buffer.reserve(width)
```

<a id="sym-1749606"></a>

## boost::spirit::karma::detail::buffer_sink::tidy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 216 · function

```
void boost::spirit::karma::detail::buffer_sink::tidy()
```

AST · строки 216–220

```
218 Вызывает buffer.clear()
219 Записывает в width значение 0
```

<a id="sym-1749607"></a>

## boost::spirit::karma::detail::buffer_sink::output

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 223 · function

```
void boost::spirit::karma::detail::buffer_sink::output(T const & value)
```

AST · строки 223–227

```
225 Вызывает BOOST_STATIC_ASSERT(sizeof(T) <= sizeof(buffer_char_type))
226 Вызывает buffer.push_back(value)
```

<a id="sym-1749608"></a>

## boost::spirit::karma::detail::buffer_sink::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 230 · function

```
bool boost::spirit::karma::detail::buffer_sink::copy(OutputIterator_ & sink,std::size_t maxwidth) const
```

AST · строки 230–247

```
232 Ветка препроцессора — #if defined(BOOST_MSVC)
233   Операция — #pragma warning(push)
234   Операция — #pragma warning(disable: 4267)
236 Объявляет — typename std::basic_string<buffer_char_type>::const_iterator end = buffer.begin() + (std::min)(buffer.size(), maxwidth);
239 Ветка препроцессора — #if defined(BOOST_MSVC)
240   Операция — #pragma warning(disable: 4244) // conversion from 'x' to 'y', possible loss of data
242 Вызывает std::copy(buffer.begin(), end, sink)
243 Ветка препроцессора — #if defined(BOOST_MSVC)
244   Операция — #pragma warning(pop)
246 Возвращает true
```

<a id="sym-1749609"></a>

## boost::spirit::karma::detail::buffer_sink::copy_rest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 249 · function

```
bool boost::spirit::karma::detail::buffer_sink::copy_rest(RestIterator & sink,std::size_t start_at) const
```

AST · строки 249–266

```
251 Ветка препроцессора — #if defined(BOOST_MSVC)
252   Операция — #pragma warning(push)
253   Операция — #pragma warning(disable: 4267)
255 Объявляет — typename std::basic_string<buffer_char_type>::const_iterator begin = buffer.begin() + (std::min)(buffer.size(), start_at);
258 Ветка препроцессора — #if defined(BOOST_MSVC)
259   Операция — #pragma warning(disable: 4244) // conversion from 'x' to 'y', possible loss of data
261 Вызывает std::copy(begin, buffer.end(), sink)
262 Ветка препроцессора — #if defined(BOOST_MSVC)
263   Операция — #pragma warning(pop)
265 Возвращает true
```

<a id="sym-1749610"></a>

## boost::spirit::karma::detail::buffer_sink::buffer_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 268 · function

```
std::size_t boost::spirit::karma::detail::buffer_sink::buffer_size() const
```

Возвращает результат buffer.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–271

```
270 Возвращает buffer.size()
```

<a id="sym-1749611"></a>

## boost::spirit::karma::detail::buffering_policy::buffering_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 282 · function

```
boost::spirit::karma::detail::buffering_policy::buffering_policy()
```

AST · строки 282–282

```
282 Инициализирует — : buffer(NULL)
282 Пустое тело функции.
```

<a id="sym-1749612"></a>

## boost::spirit::karma::detail::buffering_policy::buffering_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 283 · function

```
boost::spirit::karma::detail::buffering_policy::buffering_policy(buffering_policy const & rhs)
```

AST · строки 283–283

```
283 Инициализирует — : buffer(rhs.buffer)
283 Пустое тело функции.
```

<a id="sym-1749613"></a>

## boost::spirit::karma::detail::buffering_policy::chain_buffering

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 286 · function

```
buffer_sink * boost::spirit::karma::detail::buffering_policy::chain_buffering(buffer_sink * buffer_data)
```

AST · строки 286–291

```
288 Объявляет — buffer_sink* prev_buffer = buffer;
289 Записывает в buffer значение buffer_data
290 Возвращает prev_buffer
```

<a id="sym-1749614"></a>

## boost::spirit::karma::detail::buffering_policy::output

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 294 · function

```
bool boost::spirit::karma::detail::buffering_policy::output(T const & value)
```

AST · строки 294–302

```
297 Если (NULL != buffer)
298   Вызывает buffer->output(value)
299   Возвращает false
301 Возвращает true
```

<a id="sym-1749615"></a>

## boost::spirit::karma::detail::buffering_policy::has_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 304 · function

```
bool boost::spirit::karma::detail::buffering_policy::has_buffer() const
```

Результат определяет оператор != для левого операнда NULL и правого операнда buffer.

AST · строки 304–304

```
304 Возвращает NULL != buffer
```

<a id="sym-1749616"></a>

## boost::spirit::karma::detail::no_buffering_policy::no_buffering_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 312 · function

```
boost::spirit::karma::detail::no_buffering_policy::no_buffering_policy()
```

AST · строки 312–312

```
312 Пустое тело функции.
```

<a id="sym-1749617"></a>

## boost::spirit::karma::detail::no_buffering_policy::no_buffering_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 313 · function

```
boost::spirit::karma::detail::no_buffering_policy::no_buffering_policy(no_buffering_policy const &)
```

AST · строки 313–313

```
313 Пустое тело функции.
```

<a id="sym-1749618"></a>

## boost::spirit::karma::detail::no_buffering_policy::output

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 316 · function

```
bool boost::spirit::karma::detail::no_buffering_policy::output(T const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 316–319

```
318 Возвращает true
```

<a id="sym-1749619"></a>

## boost::spirit::karma::detail::no_buffering_policy::has_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 321 · function

```
bool boost::spirit::karma::detail::no_buffering_policy::has_buffer() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 321–321

```
321 Возвращает false
```

<a id="sym-1749620"></a>

## boost::spirit::karma::detail::output_iterator_base::output_iterator_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 341 · function

```
boost::spirit::karma::detail::output_iterator_base::output_iterator_base()
```

AST · строки 341–341

```
341 Пустое тело функции.
```

<a id="sym-1749621"></a>

## boost::spirit::karma::detail::output_iterator_base::output_iterator_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 342 · function

```
boost::spirit::karma::detail::output_iterator_base::output_iterator_base(output_iterator_base const & rhs)
```

AST · строки 342–344

```
343 Инициализирует — : buffering_policy(rhs), counting_policy(rhs), tracking_policy(rhs)
344 Пустое тело функции.
```

<a id="sym-1749622"></a>

## boost::spirit::karma::detail::output_iterator_base::output

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 347 · function

```
bool boost::spirit::karma::detail::output_iterator_base::output(T const & value)
```

AST · строки 347–352

```
349 Вызывает this->counting_policy::output(value)
350 Вызывает this->tracking_policy::output(value)
351 Возвращает this->buffering_policy::output(value)
```

<a id="sym-1749623"></a>

## boost::spirit::karma::detail::disabling_output_iterator::disabling_output_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 362 · function

```
boost::spirit::karma::detail::disabling_output_iterator::disabling_output_iterator()
```

AST · строки 362–362

```
362 Инициализирует — : do_output(true)
362 Пустое тело функции.
```

<a id="sym-1749624"></a>

## boost::spirit::karma::detail::disabling_output_iterator::disabling_output_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 363 · function

```
boost::spirit::karma::detail::disabling_output_iterator::disabling_output_iterator(disabling_output_iterator const & rhs)
```

AST · строки 363–366

```
364 Инициализирует — : buffering_policy(rhs), counting_policy(rhs), tracking_policy(rhs) , do_output(rhs.do_output)
366 Пустое тело функции.
```

<a id="sym-1749625"></a>

## boost::spirit::karma::detail::disabling_output_iterator::output

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 369 · function

```
bool boost::spirit::karma::detail::disabling_output_iterator::output(T const & value)
```

AST · строки 369–377

```
371 Если (!do_output)
372   Возвращает false
374 Вызывает this->counting_policy::output(value)
375 Вызывает this->tracking_policy::output(value)
376 Возвращает this->buffering_policy::output(value)
```

<a id="sym-1749626"></a>

## boost::spirit::karma::detail::output_iterator::output_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 444 · function

```
boost::spirit::karma::detail::output_iterator::output_iterator(OutputIterator & sink_)
```

AST · строки 444–446

```
445 Инициализирует — : sink(&sink_)
446 Пустое тело функции.
```

<a id="sym-1749627"></a>

## boost::spirit::karma::detail::output_iterator::output_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 447 · function

```
boost::spirit::karma::detail::output_iterator::output_iterator(output_iterator const & rhs)
```

AST · строки 447–449

```
448 Инициализирует — : base_iterator(rhs), sink(rhs.sink)
449 Пустое тело функции.
```

<a id="sym-1749628"></a>

## boost::spirit::karma::detail::output_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 451 · function

```
output_iterator & boost::spirit::karma::detail::output_iterator::operator *()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 451–451

```
451 Возвращает *this
```

<a id="sym-1749629"></a>

## boost::spirit::karma::detail::output_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 452 · function

```
output_iterator & boost::spirit::karma::detail::output_iterator::operator ++()
```

Границы Ctags · строки 452–457

```
454 Если (!this->base_iterator::has_buffer())
455   Операция — ++(*sink)
456 Возвращает *this
```

<a id="sym-1749630"></a>

## boost::spirit::karma::detail::output_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 458 · function

```
output_iterator boost::spirit::karma::detail::output_iterator::operator ++(int)
```

AST · строки 458–466

```
460 Если (!this->base_iterator::has_buffer())
461   Объявляет — output_iterator t(*this);
462   Операция — ++(*sink)
463   Возвращает t
465 Возвращает *this
```

<a id="sym-1749631"></a>

## boost::spirit::karma::detail::output_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 474 · function

```
void boost::spirit::karma::detail::output_iterator::operator =(T const & value)
```

AST · строки 474–478

```
476 Если (this->base_iterator::output(value))
477   Записывает в *(*sink) значение value
```

<a id="sym-1749632"></a>

## boost::spirit::karma::detail::output_iterator::good

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 484 · function

```
bool boost::spirit::karma::detail::output_iterator::good() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 484–484

```
484 Возвращает true
```

<a id="sym-1749633"></a>

## boost::spirit::karma::detail::output_iterator::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 487 · function

```
OutputIterator & boost::spirit::karma::detail::output_iterator::base()
```

Границы Ctags · строки 487–487

```
487 Возвращает *sink
```

<a id="sym-1749634"></a>

## boost::spirit::karma::detail::output_iterator::output_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 508 · function

```
boost::spirit::karma::detail::output_iterator::output_iterator(base_iterator_type & sink)
```

AST · строки 508–509

```
509 Инициализирует — : base_type(sink)
509 Пустое тело функции.
```

<a id="sym-1749635"></a>

## boost::spirit::karma::detail::output_iterator::get_ostream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 511 · function

```
ostream_type & boost::spirit::karma::detail::output_iterator::get_ostream()
```

Границы Ctags · строки 511–511

```
511 Возвращает (*this->sink).get_ostream()
```

<a id="sym-1749636"></a>

## boost::spirit::karma::detail::output_iterator::get_ostream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 512 · function

```
ostream_type const & boost::spirit::karma::detail::output_iterator::get_ostream() const
```

Границы Ctags · строки 512–512

```
512 Возвращает (*this->sink).get_ostream()
```

<a id="sym-1749637"></a>

## boost::spirit::karma::detail::output_iterator::good

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 515 · function

```
bool boost::spirit::karma::detail::output_iterator::good() const
```

AST · строки 515–515

```
515 Возвращает (*this->sink).get_ostream().good()
```

<a id="sym-1749638"></a>

## boost::spirit::karma::detail::enable_counting::enable_counting

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 525 · function

```
boost::spirit::karma::detail::enable_counting::enable_counting(OutputIterator & sink_,std::size_t count=0)
```

AST · строки 525–526

```
526 Инициализирует — : count_data(sink_, count)
526 Пустое тело функции.
```

<a id="sym-1749639"></a>

## boost::spirit::karma::detail::enable_counting::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 529 · function

```
std::size_t boost::spirit::karma::detail::enable_counting::count() const
```

Возвращает результат count_data.get_count без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 529–532

```
531 Возвращает count_data.get_count()
```

<a id="sym-1749640"></a>

## boost::spirit::karma::detail::disable_counting::disable_counting

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 541 · function

```
boost::spirit::karma::detail::disable_counting::disable_counting(OutputIterator & sink_)
```

AST · строки 541–542

```
542 Инициализирует — : count_data(sink_, 0, false)
542 Пустое тело функции.
```

<a id="sym-1749641"></a>

## boost::spirit::karma::detail::enable_buffering::enable_buffering

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 555 · function

```
boost::spirit::karma::detail::enable_buffering::enable_buffering(OutputIterator & sink_,std::size_t width=std::size_t (-1))
```

AST · строки 555–562

```
557 Инициализирует — : sink(sink_), prev_buffer(NULL), enabled(false)
559 Вызывает buffer_data.enable(width)
560 Записывает в prev_buffer значение sink.chain_buffering(&buffer_data)
561 Записывает в enabled значение true
```

<a id="sym-1749642"></a>

## boost::spirit::karma::detail::enable_buffering::~enable_buffering

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 563 · function

```
boost::spirit::karma::detail::enable_buffering::~enable_buffering()
```

Передаёт управление disable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 563–566

```
565 Вызывает disable()
```

<a id="sym-1749643"></a>

## boost::spirit::karma::detail::enable_buffering::disable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 569 · function

```
void boost::spirit::karma::detail::enable_buffering::disable()
```

AST · строки 569–575

```
571 Если (enabled)
572   Вызывает BOOST_VERIFY(&buffer_data == sink.chain_buffering(prev_buffer))
573   Записывает в enabled значение false
```

<a id="sym-1749644"></a>

## boost::spirit::karma::detail::enable_buffering::buffer_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 578 · function

```
bool boost::spirit::karma::detail::enable_buffering::buffer_copy(std::size_t maxwidth=std::size_t (-1),bool disable_=true)
```

AST · строки 578–584

```
581 Если (disable_)
582   Вызывает disable()
583 Возвращает buffer_data.copy(sink, maxwidth) && sink.good()
```

<a id="sym-1749645"></a>

## boost::spirit::karma::detail::enable_buffering::buffer_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 587 · function

```
std::size_t boost::spirit::karma::detail::enable_buffering::buffer_size() const
```

Возвращает результат buffer_data.buffer_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 587–590

```
589 Возвращает buffer_data.buffer_size()
```

<a id="sym-1749646"></a>

## boost::spirit::karma::detail::enable_buffering::buffer_copy_rest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 594 · function

```
bool boost::spirit::karma::detail::enable_buffering::buffer_copy_rest(RestIterator & sink,std::size_t start_at=0) const
```

Возвращает результат buffer_data.copy_rest с аргументами sink, start_at. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 594–597

```
596 Возвращает buffer_data.copy_rest(sink, start_at)
```

<a id="sym-1749647"></a>

## boost::spirit::karma::detail::enable_buffering::buffer_copy_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 601 · function

```
bool boost::spirit::karma::detail::enable_buffering::buffer_copy_to(OutputIterator_ & sink,std::size_t maxwidth=std::size_t (-1)) const
```

Возвращает результат buffer_data.copy с аргументами sink, maxwidth. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 601–605

```
604 Возвращает buffer_data.copy(sink, maxwidth)
```

<a id="sym-1749648"></a>

## boost::spirit::karma::detail::disable_output::disable_output

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 620 · function

```
boost::spirit::karma::detail::disable_output::disable_output(OutputIterator & sink_)
```

AST · строки 620–624

```
621 Инициализирует — : sink(sink_), prev_do_output(sink.do_output)
623 Записывает в sink.do_output значение false
```

<a id="sym-1749649"></a>

## boost::spirit::karma::detail::disable_output::~disable_output

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 625 · function

```
boost::spirit::karma::detail::disable_output::~disable_output()
```

Выполняет присваивание sink.do_output из prev_do_output. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 625–628

```
627 Записывает в sink.do_output значение prev_do_output
```

<a id="sym-1749650"></a>

## boost::spirit::karma::detail::sink_is_good

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 636 · function

```
bool boost::spirit::karma::detail::sink_is_good(Sink const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 636–639

```
638 Возвращает true
```

<a id="sym-1749651"></a>

## boost::spirit::karma::detail::sink_is_good

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/output_iterator.hpp, строка 642 · function

```
bool boost::spirit::karma::detail::sink_is_good(output_iterator<OutputIterator,Derived> const & sink)
```

Возвращает результат sink.good без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 642–645

```
644 Возвращает sink.good()
```

<a id="sym-1749652"></a>

## boost::spirit::karma::detail::pass_container_base::pass_container_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/pass_container.hpp, строка 266 · function

```
boost::spirit::karma::detail::pass_container_base::pass_container_base(Iterator begin,Iterator end)
```

AST · строки 266–268

```
267 Инициализирует — : iter(begin), end(end)
268 Пустое тело функции.
```

<a id="sym-1749653"></a>

## boost::spirit::karma::detail::pass_container_base::pass_container_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/pass_container.hpp, строка 281 · function

```
boost::spirit::karma::detail::pass_container_base::pass_container_base(Iterator & begin,Iterator & end)
```

AST · строки 281–283

```
282 Инициализирует — : iter(begin), end(end)
283 Пустое тело функции.
```

<a id="sym-1749654"></a>

## boost::spirit::karma::detail::pass_container::pass_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/pass_container.hpp, строка 299 · function

```
boost::spirit::karma::detail::pass_container::pass_container(F const & f,Iterator begin,Iterator end)
```

AST · строки 299–302

```
300 Инициализирует — : base_type(begin, end) , f(f)
302 Пустое тело функции.
```

<a id="sym-1749655"></a>

## boost::spirit::karma::detail::pass_container::is_at_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/pass_container.hpp, строка 304 · function

```
bool boost::spirit::karma::detail::pass_container::is_at_end() const
```

Возвращает результат traits::compare с аргументами this->iter, this->end. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 304–307

```
306 Возвращает traits::compare(this->iter, this->end)
```

<a id="sym-1749656"></a>

## boost::spirit::karma::detail::pass_container::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/pass_container.hpp, строка 309 · function

```
void boost::spirit::karma::detail::pass_container::next()
```

Передаёт управление traits::next с аргументами this->iter. Сам вызов записан как отдельная инструкция.

AST · строки 309–312

```
311 Вызывает traits::next(this->iter)
```

<a id="sym-1749657"></a>

## boost::spirit::karma::detail::pass_container::dispatch_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/pass_container.hpp, строка 317 · function

```
bool boost::spirit::karma::detail::pass_container::dispatch_container(Component const & component,mpl::false_) const
```

AST · строки 317–329

```
320 Если (!is_at_end() && !f(component, traits::deref(this->iter)))
323   Вызывает traits::next(this->iter)
324   Возвращает false
328 Возвращает true
```

<a id="sym-1749658"></a>

## boost::spirit::karma::detail::pass_container::dispatch_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/pass_container.hpp, строка 335 · function

```
bool boost::spirit::karma::detail::pass_container::dispatch_container(Component const & component,mpl::true_) const
```

AST · строки 335–338

```
337 Возвращает f(component, make_iterator_range(this->iter, this->end))
```

<a id="sym-1749659"></a>

## boost::spirit::karma::detail::pass_container::dispatch_attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/pass_container.hpp, строка 344 · function

```
bool boost::spirit::karma::detail::pass_container::dispatch_attribute(Component const & component,mpl::false_) const
```

Возвращает результат f с аргументами component, unused. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 344–347

```
346 Возвращает f(component, unused)
```

<a id="sym-1749660"></a>

## boost::spirit::karma::detail::pass_container::dispatch_attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/pass_container.hpp, строка 351 · function

```
bool boost::spirit::karma::detail::pass_container::dispatch_attribute(Component const & component,mpl::true_) const
```

AST · строки 351–368

```
353 Операция — typedef typename traits::container_value<Attr>::type value_type;
354 Операция — typedef typename traits::attribute_of<Component, context_type>::type lhs_attribute;
361 Операция — typedef mpl::and_< traits::handles_container<Component, Attr, context_type> , traits::pass_through_container< Attr, value_type, lhs_attribute, Sequence, karma::domain> > predicate;
367 Возвращает dispatch_container(component, predicate())
```

<a id="sym-1749661"></a>

## boost::spirit::karma::detail::pass_container::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/pass_container.hpp, строка 373 · function

```
bool boost::spirit::karma::detail::pass_container::operator ()(Component const & component) const
```

AST · строки 373–384

```
379 Операция — typedef traits::not_is_unused< typename traits::attribute_of<Component, context_type>::type > predicate;
383 Возвращает dispatch_attribute(component, predicate())
```

<a id="sym-1749662"></a>

## boost::spirit::karma::detail::string_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/string_compare.hpp, строка 19 · function

```
bool boost::spirit::karma::detail::string_compare(Char const * attr,Char const * lit)
```

AST · строки 19–34

```
21 Объявляет — Char ch_attr = *attr;
22 Объявляет — Char ch_lit = *lit;
24 Цикл с условием — while (!!ch_lit && !!ch_attr)
26   Если (ch_attr != ch_lit)
27     Возвращает false
29   Записывает в ch_attr значение *++attr
30   Записывает в ch_lit значение *++lit
33 Возвращает !ch_lit && !ch_attr
```

<a id="sym-1749663"></a>

## boost::spirit::karma::detail::string_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/string_compare.hpp, строка 37 · function

```
bool boost::spirit::karma::detail::string_compare(Char const * attr,Char const * lit,unused_type,unused_type)
```

Возвращает результат string_compare с аргументами attr, lit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает string_compare(attr, lit)
```

<a id="sym-1749664"></a>

## boost::spirit::karma::detail::string_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/string_compare.hpp, строка 43 · function

```
bool boost::spirit::karma::detail::string_compare(unused_type,Char const *,unused_type,unused_type)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–46

```
45 Возвращает true
```

<a id="sym-1749665"></a>

## boost::spirit::karma::detail::string_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/string_compare.hpp, строка 49 · function

```
bool boost::spirit::karma::detail::string_compare(Char const * attr,Char const * lit,CharEncoding,Tag)
```

AST · строки 49–64

```
51 Объявляет — Char ch_attr = *attr;
52 Объявляет — Char ch_lit = spirit::char_class::convert<CharEncoding>::to(Tag(), *lit);
54 Цикл с условием — while (!!ch_lit && !!ch_attr)
56   Если (ch_attr != ch_lit)
57     Возвращает false
59   Записывает в ch_attr значение *++attr
60   Записывает в ch_lit значение spirit::char_class::convert<CharEncoding>::to(Tag(), *++lit)
63 Возвращает !ch_lit && !ch_attr
```

<a id="sym-1749666"></a>

## boost::spirit::karma::detail::string_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/string_compare.hpp, строка 67 · function

```
bool boost::spirit::karma::detail::string_compare(unused_type,Char const *,CharEncoding,Tag)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 67–70

```
69 Возвращает true
```

<a id="sym-1749667"></a>

## boost::spirit::karma::detail::pass_through_filter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/string_generate.hpp, строка 25 · function

```
Char boost::spirit::karma::detail::pass_through_filter::operator ()(Char ch) const
```

AST · строки 25–28

```
27 Возвращает ch
```

<a id="sym-1749668"></a>

## boost::spirit::karma::detail::encoding_filter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/string_generate.hpp, строка 35 · function

```
Char boost::spirit::karma::detail::encoding_filter::operator ()(Char ch) const
```

AST · строки 35–38

```
37 Возвращает spirit::char_class::convert<CharEncoding>::to(Tag(), ch)
```

<a id="sym-1749669"></a>

## boost::spirit::karma::detail::string_generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/string_generate.hpp, строка 44 · function

```
bool boost::spirit::karma::detail::string_generate(OutputIterator & sink,Char const * str,Filter filter)
```

AST · строки 44–53

```
47 Цикл — for (Char ch = *str; ch != 0; ch = *++str)
49   Записывает в *sink значение filter(ch)
50   Операция — ++sink
52 Возвращает detail::sink_is_good(sink)
```

<a id="sym-1749670"></a>

## boost::spirit::karma::detail::string_generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/string_generate.hpp, строка 56 · function

```
bool boost::spirit::karma::detail::string_generate(OutputIterator & sink,Container const & c,Filter filter)
```

AST · строки 56–69

```
59 Операция — typedef typename traits::container_iterator<Container const>::type iterator;
62 Объявляет — const iterator end = boost::end(c);
63 Цикл — for (iterator it = boost::begin(c); it != end; ++it)
65   Записывает в *sink значение filter(*it)
66   Операция — ++sink
68 Возвращает detail::sink_is_good(sink)
```

<a id="sym-1749671"></a>

## boost::spirit::karma::detail::string_generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/string_generate.hpp, строка 74 · function

```
bool boost::spirit::karma::detail::string_generate(OutputIterator & sink,Char const * str)
```

AST · строки 74–77

```
76 Возвращает string_generate(sink, str, pass_through_filter())
```

<a id="sym-1749672"></a>

## boost::spirit::karma::detail::string_generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/string_generate.hpp, строка 80 · function

```
bool boost::spirit::karma::detail::string_generate(OutputIterator & sink,Container const & c)
```

AST · строки 80–84

```
83 Возвращает string_generate(sink, c, pass_through_filter())
```

<a id="sym-1749673"></a>

## boost::spirit::karma::detail::string_generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/string_generate.hpp, строка 91 · function

```
bool boost::spirit::karma::detail::string_generate(OutputIterator & sink,Char const * str,CharEncoding,Tag)
```

AST · строки 91–96

```
95 Возвращает string_generate(sink, str, encoding_filter<CharEncoding, Tag>())
```

<a id="sym-1749674"></a>

## boost::spirit::karma::detail::string_generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/string_generate.hpp, строка 101 · function

```
bool boost::spirit::karma::detail::string_generate(OutputIterator & sink,Container const & c,CharEncoding,Tag)
```

AST · строки 101–106

```
105 Возвращает string_generate(sink, c, encoding_filter<CharEncoding, Tag>())
```

<a id="sym-1749675"></a>

## boost::spirit::karma::detail::string_generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/string_generate.hpp, строка 110 · function

```
bool boost::spirit::karma::detail::string_generate(OutputIterator & sink,Char const * str,unused_type,unused_type)
```

Возвращает результат string_generate с аргументами sink, str. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–115

```
114 Возвращает string_generate(sink, str)
```

<a id="sym-1749676"></a>

## boost::spirit::karma::detail::string_generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/string_generate.hpp, строка 118 · function

```
bool boost::spirit::karma::detail::string_generate(OutputIterator & sink,Container const & c,unused_type,unused_type)
```

Возвращает результат string_generate с аргументами sink, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–123

```
122 Возвращает string_generate(sink, c)
```

<a id="sym-1749677"></a>

## boost::spirit::karma::detail::unused_delimiter::unused_delimiter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/unused_delimiter.hpp, строка 24 · function

```
boost::spirit::karma::detail::unused_delimiter::unused_delimiter(Delimiter const & delim)
```

AST · строки 24–25

```
25 Инициализирует — : delimiter(delim)
25 Пустое тело функции.
```

<a id="sym-1749678"></a>

## boost::spirit::karma::detail::get_delimiter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/unused_delimiter.hpp, строка 38 · function

```
Delimiter const & boost::spirit::karma::detail::get_delimiter(unused_delimiter<Delimiter> const & u,Default const &)
```

AST · строки 38–41

```
40 Возвращает u.delimiter
```

<a id="sym-1749679"></a>

## boost::spirit::karma::detail::get_delimiter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/detail/unused_delimiter.hpp, строка 47 · function

```
Default const & boost::spirit::karma::detail::get_delimiter(Delimiter const &,Default const & d)
```

AST · строки 47–50

```
49 Возвращает d
```

<a id="sym-1749680"></a>

## boost::spirit::karma::as_directive::as_directive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/as.hpp, строка 84 · function

```
boost::spirit::karma::as_directive::as_directive(Subject const & subject)
```

AST · строки 84–85

```
85 Инициализирует — : subject(subject)
85 Пустое тело функции.
```

<a id="sym-1749681"></a>

## boost::spirit::karma::as_directive::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/as.hpp, строка 95 · function

```
bool boost::spirit::karma::as_directive::generate(OutputIterator & sink,Context & ctx,Delimiter const & d,Attribute const & attr) const
```

AST · строки 95–103

```
98 Если (!traits::valid_as<T>(attr))
99   Возвращает false
101 Возвращает subject.generate(sink, ctx, d, traits::as<T>(attr)) && karma::delimit_out(sink, d)
```

<a id="sym-1749682"></a>

## boost::spirit::karma::as_directive::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/as.hpp, строка 106 · function

```
info boost::spirit::karma::as_directive::what(Context & context) const
```

AST · строки 106–109

```
108 Возвращает info("as", subject.what(context))
```

<a id="sym-1749683"></a>

## boost::spirit::karma::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/as.hpp, строка 121 · function

```
result_type boost::spirit::karma::make_directive::operator ()(unused_type,Subject const & subject,unused_type) const
```

Возвращает результат result_type с аргументами subject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–125

```
124 Возвращает result_type(subject)
```

<a id="sym-1749684"></a>

## boost::spirit::karma::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/as.hpp, строка 132 · function

```
result_type boost::spirit::karma::make_directive::operator ()(unused_type,Subject const & subject,unused_type) const
```

Возвращает результат result_type с аргументами subject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–136

```
135 Возвращает result_type(subject)
```

<a id="sym-1749685"></a>

## boost::spirit::karma::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/as.hpp, строка 143 · function

```
result_type boost::spirit::karma::make_directive::operator ()(unused_type,Subject const & subject,unused_type) const
```

Возвращает результат result_type с аргументами subject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–147

```
146 Возвращает result_type(subject)
```

<a id="sym-1749686"></a>

## boost::spirit::karma::buffer_directive::buffer_directive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/buffer.hpp, строка 55 · function

```
boost::spirit::karma::buffer_directive::buffer_directive(Subject const & subject)
```

AST · строки 55–56

```
56 Инициализирует — : subject(subject)
56 Пустое тело функции.
```

<a id="sym-1749687"></a>

## boost::spirit::karma::buffer_directive::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/buffer.hpp, строка 65 · function

```
bool boost::spirit::karma::buffer_directive::generate(OutputIterator & sink,Context & ctx,Delimiter const & d,Attribute const & attr) const
```

AST · строки 65–79

```
70 Объявляет — detail::enable_buffering<OutputIterator> buffering(sink);
71 Объявляет — bool r = false;
73 Объявляет — detail::disable_counting<OutputIterator> nocounting(sink);
74 Записывает в r значение subject.generate(sink, ctx, d, attr)
76 Если (r)
77   Вызывает buffering.buffer_copy()
78 Возвращает r
```

<a id="sym-1749688"></a>

## boost::spirit::karma::buffer_directive::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/buffer.hpp, строка 82 · function

```
info boost::spirit::karma::buffer_directive::what(Context & context) const
```

AST · строки 82–85

```
84 Возвращает info("buffer", subject.what(context))
```

<a id="sym-1749689"></a>

## boost::spirit::karma::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/buffer.hpp, строка 97 · function

```
result_type boost::spirit::karma::make_directive::operator ()(unused_type,Subject const & subject,unused_type) const
```

Возвращает результат result_type с аргументами subject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–101

```
100 Возвращает result_type(subject)
```

<a id="sym-1749690"></a>

## boost::spirit::karma::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/buffer.hpp, строка 109 · function

```
result_type boost::spirit::karma::make_directive::operator ()(unused_type,buffer_directive<Subject> const & subject,unused_type) const
```

AST · строки 109–113

```
112 Возвращает subject
```

<a id="sym-1749691"></a>

## boost::spirit::karma::detail::center_generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/center_alignment.hpp, строка 91 · function

```
bool boost::spirit::karma::detail::center_generate(OutputIterator & sink,Context & ctx,Delimiter const & d,Attribute const & attr,Embedded const & e,unsigned int const width,Padding const & p)
```

AST · строки 91–126

```
95 Ветка препроцессора — #if BOOST_WORKAROUND(BOOST_MSVC, BOOST_TESTED_AT(1600))
96   Операция — (void)e
99 Объявляет — detail::enable_buffering<OutputIterator> buffering(sink, width);
100 Объявляет — bool r = false;
104 Объявляет — detail::disable_counting<OutputIterator> nocounting(sink);
105 Записывает в r значение e.generate(sink, ctx, d, attr)
108 Вызывает buffering.disable()
111 Объявляет — detail::enable_counting<OutputIterator> counting(sink);
113 Объявляет — std::size_t const pre = width - (buffering.buffer_size() + width)/2;
114 Цикл с условием — while (r && counting.count() < pre)
115   Записывает в r значение p.generate(sink, ctx, unused, unused)
117 Если (r)
119   Вызывает buffering.buffer_copy()
122   Цикл с условием — while (r && counting.count() < width)
123     Записывает в r значение p.generate(sink, ctx, unused, unused)
125 Возвращает r
```

<a id="sym-1749692"></a>

## boost::spirit::karma::simple_center_alignment::simple_center_alignment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/center_alignment.hpp, строка 150 · function

```
boost::spirit::karma::simple_center_alignment::simple_center_alignment(Subject const & subject,Width width=Width ())
```

AST · строки 150–151

```
151 Инициализирует — : subject(subject), width(width)
151 Пустое тело функции.
```

<a id="sym-1749693"></a>

## boost::spirit::karma::simple_center_alignment::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/center_alignment.hpp, строка 155 · function

```
bool boost::spirit::karma::simple_center_alignment::generate(OutputIterator & sink,Context & ctx,Delimiter const & d,Attribute const & attr) const
```

AST · строки 155–160

```
158 Возвращает detail::center_generate(sink, ctx, d, attr, subject, width, compile<karma::domain>(' '))
```

<a id="sym-1749694"></a>

## boost::spirit::karma::simple_center_alignment::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/center_alignment.hpp, строка 163 · function

```
info boost::spirit::karma::simple_center_alignment::what(Context & context) const
```

AST · строки 163–166

```
165 Возвращает info("center", subject.what(context))
```

<a id="sym-1749695"></a>

## boost::spirit::karma::padding_center_alignment::padding_center_alignment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/center_alignment.hpp, строка 196 · function

```
boost::spirit::karma::padding_center_alignment::padding_center_alignment(Subject const & subject,Padding const & padding,Width width=Width ())
```

AST · строки 196–198

```
198 Инициализирует — : subject(subject), padding(padding), width(width)
198 Пустое тело функции.
```

<a id="sym-1749696"></a>

## boost::spirit::karma::padding_center_alignment::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/center_alignment.hpp, строка 202 · function

```
bool boost::spirit::karma::padding_center_alignment::generate(OutputIterator & sink,Context & ctx,Delimiter const & d,Attribute const & attr) const
```

Возвращает результат detail::center_generate с аргументами sink, ctx, d, attr, subject, width, padding. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–207

```
205 Возвращает detail::center_generate(sink, ctx, d, attr, subject, width, padding)
```

<a id="sym-1749697"></a>

## boost::spirit::karma::padding_center_alignment::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/center_alignment.hpp, строка 210 · function

```
info boost::spirit::karma::padding_center_alignment::what(Context & context) const
```

AST · строки 210–213

```
212 Возвращает info("center", subject.what(context))
```

<a id="sym-1749698"></a>

## boost::spirit::karma::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/center_alignment.hpp, строка 229 · function

```
result_type boost::spirit::karma::make_directive::operator ()(unused_type,Subject const & subject,unused_type) const
```

Возвращает результат result_type с аргументами subject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–233

```
232 Возвращает result_type(subject)
```

<a id="sym-1749699"></a>

## boost::spirit::karma::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/center_alignment.hpp, строка 246 · function

```
result_type boost::spirit::karma::make_directive::operator ()(Terminal const & term,Subject const & subject,unused_type) const
```

AST · строки 246–250

```
249 Возвращает result_type(subject, fusion::at_c<0>(term.args))
```

<a id="sym-1749700"></a>

## boost::spirit::karma::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/center_alignment.hpp, строка 272 · function

```
result_type boost::spirit::karma::make_directive::operator ()(Terminal const & term,Subject const & subject,Modifiers const & modifiers) const
```

AST · строки 272–277

```
275 Возвращает result_type(subject , compile<karma::domain>(fusion::at_c<0>(term.args), modifiers))
```

<a id="sym-1749701"></a>

## boost::spirit::karma::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/center_alignment.hpp, строка 294 · function

```
result_type boost::spirit::karma::make_directive::operator ()(Terminal const & term,Subject const & subject,Modifiers const & modifiers) const
```

AST · строки 294–300

```
297 Возвращает result_type(subject , compile<karma::domain>(fusion::at_c<1>(term.args), modifiers) , fusion::at_c<0>(term.args))
```

<a id="sym-1749702"></a>

## boost::spirit::karma::detail::columns_delimiter::columns_delimiter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/columns.hpp, строка 80 · function

```
boost::spirit::karma::detail::columns_delimiter::columns_delimiter(Delimiter const & delim,ColumnDelimiter const & cdelim,unsigned int const numcols)
```

AST · строки 80–83

```
82 Инициализирует — : delimiter(delim), column_delimiter(cdelim) , numcolumns(numcols), count(0)
83 Пустое тело функции.
```

<a id="sym-1749703"></a>

## boost::spirit::karma::detail::columns_delimiter::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/columns.hpp, строка 87 · function

```
bool boost::spirit::karma::detail::columns_delimiter::generate(OutputIterator & sink,Context &,Delimiter_ const &,Attribute const &) const
```

AST · строки 87–99

```
91 Если (!karma::delimit_out(sink, delimiter))
92   Возвращает false
96 Если ((++count % numcolumns) == 0)
97   Возвращает karma::delimit_out(sink, column_delimiter)
98 Возвращает true
```

<a id="sym-1749704"></a>

## boost::spirit::karma::detail::columns_delimiter::delimit_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/columns.hpp, строка 104 · function

```
bool boost::spirit::karma::detail::columns_delimiter::delimit_out(OutputIterator & sink) const
```

AST · строки 104–109

```
106 Если (count % numcolumns)
107   Возвращает karma::delimit_out(sink, column_delimiter)
108 Возвращает true
```

<a id="sym-1749705"></a>

## boost::spirit::karma::columns_generator::columns_generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/columns.hpp, строка 140 · function

```
boost::spirit::karma::columns_generator::columns_generator(Subject const & subject,NumColumns const & cols,ColumnsDelimiter const & cdelimiter)
```

AST · строки 140–146

```
142 Инициализирует — : subject(subject), numcolumns(cols), column_delimiter(cdelimiter)
145 Вызывает BOOST_ASSERT(numcolumns > 0)
```

<a id="sym-1749706"></a>

## boost::spirit::karma::columns_generator::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/columns.hpp, строка 150 · function

```
bool boost::spirit::karma::columns_generator::generate(OutputIterator & sink,Context & ctx,Delimiter const & delimiter,Attribute const & attr) const
```

AST · строки 150–162

```
156 Операция — typedef detail::columns_delimiter< Delimiter, ColumnsDelimiter > columns_delimiter_type;
160 Объявляет — columns_delimiter_type d(delimiter, column_delimiter, numcolumns);
161 Возвращает subject.generate(sink, ctx, d, attr) && d.delimit_out(sink)
```

<a id="sym-1749707"></a>

## boost::spirit::karma::columns_generator::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/columns.hpp, строка 165 · function

```
info boost::spirit::karma::columns_generator::what(Context & context) const
```

AST · строки 165–168

```
167 Возвращает info("columns", subject.what(context))
```

<a id="sym-1749708"></a>

## boost::spirit::karma::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/columns.hpp, строка 190 · function

```
result_type boost::spirit::karma::make_directive::operator ()(unused_type,Subject const & subject,unused_type) const
```

AST · строки 190–198

```
193 Ветка препроцессора — #if defined(BOOST_SPIRIT_NO_PREDEFINED_TERMINALS)
194   Объявляет — eol_type const eol = eol_type();
196 Возвращает result_type(subject, detail::default_columns() , compile<karma::domain>(eol))
```

<a id="sym-1749709"></a>

## boost::spirit::karma::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/columns.hpp, строка 216 · function

```
result_type boost::spirit::karma::make_directive::operator ()(Terminal const & term,Subject const & subject,unused_type) const
```

AST · строки 216–224

```
219 Ветка препроцессора — #if defined(BOOST_SPIRIT_NO_PREDEFINED_TERMINALS)
220   Объявляет — eol_type const eol = eol_type();
222 Возвращает result_type(subject, fusion::at_c<0>(term.args) , compile<karma::domain>(eol))
```

<a id="sym-1749710"></a>

## boost::spirit::karma::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/columns.hpp, строка 247 · function

```
result_type boost::spirit::karma::make_directive::operator ()(Terminal const & term,Subject const & subject,unused_type) const
```

AST · строки 247–252

```
250 Возвращает result_type(subject, detail::default_columns() , compile<karma::domain>(fusion::at_c<0>(term.args)))
```

<a id="sym-1749711"></a>

## boost::spirit::karma::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/columns.hpp, строка 270 · function

```
result_type boost::spirit::karma::make_directive::operator ()(Terminal const & term,Subject const & subject,unused_type) const
```

AST · строки 270–275

```
273 Возвращает result_type (subject, fusion::at_c<0>(term.args) , compile<karma::domain>(fusion::at_c<1>(term.args)))
```

<a id="sym-1749712"></a>

## boost::spirit::karma::redelimit_generator::redelimit_generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/delimit.hpp, строка 73 · function

```
boost::spirit::karma::redelimit_generator::redelimit_generator(Subject const & subject)
```

AST · строки 73–74

```
74 Инициализирует — : subject(subject)
74 Пустое тело функции.
```

<a id="sym-1749713"></a>

## boost::spirit::karma::redelimit_generator::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/delimit.hpp, строка 78 · function

```
bool boost::spirit::karma::redelimit_generator::generate(OutputIterator & sink,Context & ctx,Delimiter const & d,Attribute const & attr) const
```

AST · строки 78–88

```
86 Возвращает subject.generate(sink, ctx , detail::get_delimiter(d, compile<karma::domain>(' ')), attr)
```

<a id="sym-1749714"></a>

## boost::spirit::karma::redelimit_generator::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/delimit.hpp, строка 91 · function

```
info boost::spirit::karma::redelimit_generator::what(Context & context) const
```

AST · строки 91–94

```
93 Возвращает info("delimit", subject.what(context))
```

<a id="sym-1749715"></a>

## boost::spirit::karma::delimit_generator::delimit_generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/delimit.hpp, строка 116 · function

```
boost::spirit::karma::delimit_generator::delimit_generator(Subject const & subject,Delimiter const & delimiter)
```

AST · строки 116–117

```
117 Инициализирует — : subject(subject), delimiter(delimiter)
117 Пустое тело функции.
```

<a id="sym-1749716"></a>

## boost::spirit::karma::delimit_generator::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/delimit.hpp, строка 121 · function

```
bool boost::spirit::karma::delimit_generator::generate(OutputIterator & sink,Context & ctx,Delimiter_ const &,Attribute const & attr) const
```

Возвращает результат subject.generate с аргументами sink, ctx, delimiter, attr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–128

```
127 Возвращает subject.generate(sink, ctx, delimiter, attr)
```

<a id="sym-1749717"></a>

## boost::spirit::karma::delimit_generator::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/delimit.hpp, строка 131 · function

```
info boost::spirit::karma::delimit_generator::what(Context & context) const
```

AST · строки 131–134

```
133 Возвращает info("delimit", subject.what(context))
```

<a id="sym-1749718"></a>

## boost::spirit::karma::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/delimit.hpp, строка 147 · function

```
result_type boost::spirit::karma::make_directive::operator ()(unused_type,Subject const & subject,unused_type) const
```

Возвращает результат result_type с аргументами subject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–151

```
150 Возвращает result_type(subject)
```

<a id="sym-1749719"></a>

## boost::spirit::karma::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/delimit.hpp, строка 166 · function

```
result_type boost::spirit::karma::make_directive::operator ()(Terminal const & term,Subject const & subject,unused_type) const
```

AST · строки 166–171

```
169 Возвращает result_type(subject , compile<karma::domain>(fusion::at_c<0>(term.args)))
```

<a id="sym-1749720"></a>

## boost::spirit::karma::detail::duplicate_sequence_attribute::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/duplicate.hpp, строка 94 · function

```
type boost::spirit::karma::detail::duplicate_sequence_attribute::call(T const & t)
```

AST · строки 94–98

```
96 Возвращает fusion::make_cons(boost::cref(t) , duplicate_sequence_attribute<Attribute, T, N-1>::call(t))
```

<a id="sym-1749721"></a>

## boost::spirit::karma::detail::duplicate_sequence_attribute::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/duplicate.hpp, строка 107 · function

```
type boost::spirit::karma::detail::duplicate_sequence_attribute::call(T const & t)
```

AST · строки 107–110

```
109 Возвращает fusion::make_cons(boost::cref(t))
```

<a id="sym-1749722"></a>

## boost::spirit::karma::detail::duplicate_attribute::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/duplicate.hpp, строка 125 · function

```
type boost::spirit::karma::detail::duplicate_attribute::call(T const & t)
```

AST · строки 125–129

```
127 Возвращает fusion::as_vector( duplicate_sequence_attribute<Attribute, T, N>::call(t))
```

<a id="sym-1749723"></a>

## boost::spirit::karma::detail::duplicate_attribute::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/duplicate.hpp, строка 137 · function

```
type boost::spirit::karma::detail::duplicate_attribute::call(T const &)
```

AST · строки 137–140

```
139 Возвращает unused
```

<a id="sym-1749724"></a>

## boost::spirit::karma::detail::duplicate_attribute::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/duplicate.hpp, строка 148 · function

```
type boost::spirit::karma::detail::duplicate_attribute::call(T const & t)
```

AST · строки 148–151

```
150 Возвращает t
```

<a id="sym-1749725"></a>

## boost::spirit::karma::duplicate_attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/duplicate.hpp, строка 157 · function

```
detail::duplicate_attribute<Attribute,T>::type boost::spirit::karma::duplicate_attribute(T const & t)
```

AST · строки 157–160

```
159 Возвращает detail::duplicate_attribute<Attribute, T>::call(t)
```

<a id="sym-1749726"></a>

## boost::spirit::karma::duplicate_directive::duplicate_directive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/duplicate.hpp, строка 172 · function

```
boost::spirit::karma::duplicate_directive::duplicate_directive(Subject const & subject)
```

AST · строки 172–173

```
173 Инициализирует — : subject(subject)
173 Пустое тело функции.
```

<a id="sym-1749727"></a>

## boost::spirit::karma::duplicate_directive::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/duplicate.hpp, строка 182 · function

```
bool boost::spirit::karma::duplicate_directive::generate(OutputIterator & sink,Context & ctx,Delimiter const & d,Attribute const & attr) const
```

AST · строки 182–189

```
185 Операция — typedef typename traits::attribute_of<Subject, Context>::type subject_attr_type;
187 Возвращает subject.generate(sink, ctx, d , duplicate_attribute<subject_attr_type>(attr))
```

<a id="sym-1749728"></a>

## boost::spirit::karma::duplicate_directive::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/duplicate.hpp, строка 192 · function

```
info boost::spirit::karma::duplicate_directive::what(Context & context) const
```

AST · строки 192–195

```
194 Возвращает info("duplicate", subject.what(context))
```

<a id="sym-1749729"></a>

## boost::spirit::karma::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/duplicate.hpp, строка 207 · function

```
result_type boost::spirit::karma::make_directive::operator ()(unused_type,Subject const & subject,unused_type) const
```

Возвращает результат result_type с аргументами subject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 207–211

```
210 Возвращает result_type(subject)
```

<a id="sym-1749730"></a>

## boost::spirit::karma::detail::left_align_generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/left_alignment.hpp, строка 91 · function

```
bool boost::spirit::karma::detail::left_align_generate(OutputIterator & sink,Context & ctx,Delimiter const & d,Attribute const & attr,Embedded const & e,unsigned int const width,Padding const & p)
```

AST · строки 91–109

```
95 Ветка препроцессора — #if BOOST_WORKAROUND(BOOST_MSVC, BOOST_TESTED_AT(1600))
96   Операция — (void)e
99 Объявляет — detail::enable_counting<OutputIterator> counting(sink);
102 Объявляет — bool r = e.generate(sink, ctx, d, attr);
105 Цикл с условием — while(r && counting.count() < width)
106   Записывает в r значение p.generate(sink, ctx, unused, unused)
108 Возвращает r
```

<a id="sym-1749731"></a>

## boost::spirit::karma::simple_left_alignment::simple_left_alignment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/left_alignment.hpp, строка 133 · function

```
boost::spirit::karma::simple_left_alignment::simple_left_alignment(Subject const & subject,Width width=Width ())
```

AST · строки 133–134

```
134 Инициализирует — : subject(subject), width(width)
134 Пустое тело функции.
```

<a id="sym-1749732"></a>

## boost::spirit::karma::simple_left_alignment::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/left_alignment.hpp, строка 138 · function

```
bool boost::spirit::karma::simple_left_alignment::generate(OutputIterator & sink,Context & ctx,Delimiter const & d,Attribute const & attr) const
```

AST · строки 138–143

```
141 Возвращает detail::left_align_generate(sink, ctx, d, attr, subject, width, compile<karma::domain>(' '))
```

<a id="sym-1749733"></a>

## boost::spirit::karma::simple_left_alignment::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/left_alignment.hpp, строка 146 · function

```
info boost::spirit::karma::simple_left_alignment::what(Context & context) const
```

AST · строки 146–149

```
148 Возвращает info("left_align", subject.what(context))
```

<a id="sym-1749734"></a>

## boost::spirit::karma::padding_left_alignment::padding_left_alignment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/left_alignment.hpp, строка 179 · function

```
boost::spirit::karma::padding_left_alignment::padding_left_alignment(Subject const & subject,Padding const & padding,Width width=Width ())
```

AST · строки 179–181

```
181 Инициализирует — : subject(subject), padding(padding), width(width)
181 Пустое тело функции.
```

<a id="sym-1749735"></a>

## boost::spirit::karma::padding_left_alignment::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/left_alignment.hpp, строка 185 · function

```
bool boost::spirit::karma::padding_left_alignment::generate(OutputIterator & sink,Context & ctx,Delimiter const & d,Attribute const & attr) const
```

Возвращает результат detail::left_align_generate с аргументами sink, ctx, d, attr, subject, width, padding. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–190

```
188 Возвращает detail::left_align_generate(sink, ctx, d, attr, subject, width, padding)
```

<a id="sym-1749736"></a>

## boost::spirit::karma::padding_left_alignment::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/left_alignment.hpp, строка 193 · function

```
info boost::spirit::karma::padding_left_alignment::what(Context & context) const
```

AST · строки 193–196

```
195 Возвращает info("left_align", subject.what(context))
```

<a id="sym-1749737"></a>

## boost::spirit::karma::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/left_alignment.hpp, строка 212 · function

```
result_type boost::spirit::karma::make_directive::operator ()(unused_type,Subject const & subject,unused_type) const
```

Возвращает результат result_type с аргументами subject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–216

```
215 Возвращает result_type(subject)
```

<a id="sym-1749738"></a>

## boost::spirit::karma::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/left_alignment.hpp, строка 229 · function

```
result_type boost::spirit::karma::make_directive::operator ()(Terminal const & term,Subject const & subject,unused_type) const
```

AST · строки 229–233

```
232 Возвращает result_type(subject, fusion::at_c<0>(term.args))
```

<a id="sym-1749739"></a>

## boost::spirit::karma::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/left_alignment.hpp, строка 255 · function

```
result_type boost::spirit::karma::make_directive::operator ()(Terminal const & term,Subject const & subject,Modifiers const & modifiers) const
```

AST · строки 255–260

```
258 Возвращает result_type(subject , compile<karma::domain>(fusion::at_c<0>(term.args), modifiers))
```

<a id="sym-1749740"></a>

## boost::spirit::karma::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/left_alignment.hpp, строка 277 · function

```
result_type boost::spirit::karma::make_directive::operator ()(Terminal const & term,Subject const & subject,Modifiers const & modifiers) const
```

AST · строки 277–283

```
280 Возвращает result_type(subject , compile<karma::domain>(fusion::at_c<1>(term.args), modifiers) , fusion::at_c<0>(term.args))
```

<a id="sym-1749741"></a>

## boost::spirit::karma::detail::buffer_copy_rest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/maxwidth.hpp, строка 83 · function

```
bool boost::spirit::karma::detail::buffer_copy_rest(detail::enable_buffering<OutputIterator> & buff,std::size_t start_at,RestIterator & dest)
```

Возвращает результат buff.buffer_copy_rest с аргументами dest, start_at. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–87

```
86 Возвращает buff.buffer_copy_rest(dest, start_at)
```

<a id="sym-1749742"></a>

## boost::spirit::karma::detail::buffer_copy_rest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/maxwidth.hpp, строка 90 · function

```
bool boost::spirit::karma::detail::buffer_copy_rest(detail::enable_buffering<OutputIterator> &,std::size_t,unused_type)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 90–94

```
93 Возвращает true
```

<a id="sym-1749743"></a>

## boost::spirit::karma::detail::maxwidth_generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/maxwidth.hpp, строка 103 · function

```
bool boost::spirit::karma::detail::maxwidth_generate(OutputIterator & sink,Context & ctx,Delimiter const & d,Attribute const & attr,Embedded const & e,unsigned int const maxwidth,Rest & restdest)
```

AST · строки 103–125

```
107 Ветка препроцессора — #if BOOST_WORKAROUND(BOOST_MSVC, BOOST_TESTED_AT(1600))
108   Операция — (void)e
112 Объявляет — detail::enable_buffering<OutputIterator> buffering(sink);
117 Объявляет — bool r = false;
119 Объявляет — detail::disable_counting<OutputIterator> nocounting(sink);
120 Записывает в r значение e.generate(sink, ctx, d, attr)
123 Возвращает r && buffering.buffer_copy(maxwidth) && buffer_copy_rest(buffering, maxwidth, restdest)
```

<a id="sym-1749744"></a>

## boost::spirit::karma::maxwidth_width::maxwidth_width

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/maxwidth.hpp, строка 152 · function

```
boost::spirit::karma::maxwidth_width::maxwidth_width(Subject const & subject,Width const & w=Width (),Rest const & r=Rest ())
```

AST · строки 152–154

```
154 Инициализирует — : subject(subject), width(w), rest(r)
154 Пустое тело функции.
```

<a id="sym-1749745"></a>

## boost::spirit::karma::maxwidth_width::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/maxwidth.hpp, строка 158 · function

```
bool boost::spirit::karma::maxwidth_width::generate(OutputIterator & sink,Context & ctx,Delimiter const & d,Attribute const & attr) const
```

Возвращает результат detail::maxwidth_generate с аргументами sink, ctx, d, attr, subject , width, rest. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–163

```
161 Возвращает detail::maxwidth_generate(sink, ctx, d, attr, subject , width, rest)
```

<a id="sym-1749746"></a>

## boost::spirit::karma::maxwidth_width::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/maxwidth.hpp, строка 166 · function

```
info boost::spirit::karma::maxwidth_width::what(Context & context) const
```

AST · строки 166–169

```
168 Возвращает info("maxwidth", subject.what(context))
```

<a id="sym-1749747"></a>

## boost::spirit::karma::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/maxwidth.hpp, строка 185 · function

```
result_type boost::spirit::karma::make_directive::operator ()(unused_type,Subject const & subject,unused_type) const
```

Возвращает результат result_type с аргументами subject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–189

```
188 Возвращает result_type(subject)
```

<a id="sym-1749748"></a>

## boost::spirit::karma::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/maxwidth.hpp, строка 201 · function

```
result_type boost::spirit::karma::make_directive::operator ()(Terminal const & term,Subject const & subject,unused_type) const
```

AST · строки 201–205

```
204 Возвращает result_type(subject, fusion::at_c<0>(term.args), unused)
```

<a id="sym-1749749"></a>

## boost::spirit::karma::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/maxwidth.hpp, строка 218 · function

```
result_type boost::spirit::karma::make_directive::operator ()(Terminal const & term,Subject const & subject,unused_type) const
```

AST · строки 218–223

```
221 Возвращает result_type(subject, fusion::at_c<0>(term.args) , fusion::at_c<1>(term.args))
```

<a id="sym-1749750"></a>

## boost::spirit::karma::no_delimit_generator::no_delimit_generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/no_delimit.hpp, строка 58 · function

```
boost::spirit::karma::no_delimit_generator::no_delimit_generator(Subject const & subject)
```

AST · строки 58–59

```
59 Инициализирует — : subject(subject)
59 Пустое тело функции.
```

<a id="sym-1749751"></a>

## boost::spirit::karma::no_delimit_generator::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/no_delimit.hpp, строка 63 · function

```
bool boost::spirit::karma::no_delimit_generator::generate(OutputIterator & sink,Context & ctx,Delimiter const & d,Attribute const & attr) const
```

AST · строки 63–73

```
69 Операция — typedef detail::unused_delimiter<Delimiter> unused_delimiter;
72 Возвращает subject.generate(sink, ctx, unused_delimiter(d), attr)
```

<a id="sym-1749752"></a>

## boost::spirit::karma::no_delimit_generator::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/no_delimit.hpp, строка 76 · function

```
info boost::spirit::karma::no_delimit_generator::what(Context & context) const
```

AST · строки 76–79

```
78 Возвращает info("no_delimit", subject.what(context))
```

<a id="sym-1749753"></a>

## boost::spirit::karma::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/no_delimit.hpp, строка 93 · function

```
result_type boost::spirit::karma::make_directive::operator ()(unused_type,Subject const & subject,unused_type) const
```

Возвращает результат result_type с аргументами subject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает result_type(subject)
```

<a id="sym-1749754"></a>

## boost::spirit::karma::omit_directive::omit_directive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/omit.hpp, строка 60 · function

```
boost::spirit::karma::omit_directive::omit_directive(Subject const & subject)
```

AST · строки 60–61

```
61 Инициализирует — : subject(subject)
61 Пустое тело функции.
```

<a id="sym-1749755"></a>

## boost::spirit::karma::omit_directive::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/omit.hpp, строка 70 · function

```
bool boost::spirit::karma::omit_directive::generate(OutputIterator & sink,Context & ctx,Delimiter const & d,Attribute const & attr) const
```

AST · строки 70–91

```
77 Ветка препроцессора — #if defined(_MSC_VER) && _MSC_VER < 1900
78   Операция — # pragma warning(push)
79   Операция — # pragma warning(disable: 4127) // conditional expression is constant
82 Если (Execute)
83   Ветка препроцессора — #if defined(_MSC_VER) && _MSC_VER < 1900
84     Операция — # pragma warning(pop)
87   Объявляет — detail::disable_output<OutputIterator> disable(sink);
88   Возвращает subject.generate(sink, ctx, d, attr)
90 Возвращает true
```

<a id="sym-1749756"></a>

## boost::spirit::karma::omit_directive::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/omit.hpp, строка 94 · function

```
info boost::spirit::karma::omit_directive::what(Context & context) const
```

AST · строки 94–97

```
96 Возвращает info(Execute ? "omit" : "skip", subject.what(context))
```

<a id="sym-1749757"></a>

## boost::spirit::karma::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/omit.hpp, строка 109 · function

```
result_type boost::spirit::karma::make_directive::operator ()(unused_type,Subject const & subject,unused_type) const
```

Возвращает результат result_type с аргументами subject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–113

```
112 Возвращает result_type(subject)
```

<a id="sym-1749758"></a>

## boost::spirit::karma::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/omit.hpp, строка 120 · function

```
result_type boost::spirit::karma::make_directive::operator ()(unused_type,Subject const & subject,unused_type) const
```

Возвращает результат result_type с аргументами subject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–124

```
123 Возвращает result_type(subject)
```

<a id="sym-1749759"></a>

## boost::spirit::karma::exact_iterator::exact_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/repeat.hpp, строка 88 · function

```
boost::spirit::karma::exact_iterator::exact_iterator(T const exact)
```

AST · строки 88–89

```
89 Инициализирует — : exact(exact)
89 Пустое тело функции.
```

<a id="sym-1749760"></a>

## boost::spirit::karma::exact_iterator::start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/repeat.hpp, строка 92 · function

```
T boost::spirit::karma::exact_iterator::start() const
```

AST · строки 92–92

```
92 Возвращает 0
```

<a id="sym-1749761"></a>

## boost::spirit::karma::exact_iterator::got_max

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/repeat.hpp, строка 93 · function

```
bool boost::spirit::karma::exact_iterator::got_max(T i) const
```

Результат определяет оператор >= для левого операнда i и правого операнда exact.

AST · строки 93–93

```
93 Возвращает i >= exact
```

<a id="sym-1749762"></a>

## boost::spirit::karma::exact_iterator::got_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/repeat.hpp, строка 94 · function

```
bool boost::spirit::karma::exact_iterator::got_min(T i) const
```

Результат определяет оператор >= для левого операнда i и правого операнда exact.

AST · строки 94–94

```
94 Возвращает i >= exact
```

<a id="sym-1749763"></a>

## boost::spirit::karma::finite_iterator::finite_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/repeat.hpp, строка 103 · function

```
boost::spirit::karma::finite_iterator::finite_iterator(T const min,T const max)
```

AST · строки 103–105

```
104 Инициализирует — : min BOOST_PREVENT_MACRO_SUBSTITUTION (min) , max BOOST_PREVENT_MACRO_SUBSTITUTION (max)
105 Пустое тело функции.
```

<a id="sym-1749764"></a>

## boost::spirit::karma::finite_iterator::start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/repeat.hpp, строка 108 · function

```
T boost::spirit::karma::finite_iterator::start() const
```

AST · строки 108–108

```
108 Возвращает 0
```

<a id="sym-1749765"></a>

## boost::spirit::karma::finite_iterator::got_max

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/repeat.hpp, строка 109 · function

```
bool boost::spirit::karma::finite_iterator::got_max(T i) const
```

Результат определяет оператор >= для левого операнда i и правого операнда max.

AST · строки 109–109

```
109 Возвращает i >= max
```

<a id="sym-1749766"></a>

## boost::spirit::karma::finite_iterator::got_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/repeat.hpp, строка 110 · function

```
bool boost::spirit::karma::finite_iterator::got_min(T i) const
```

Результат определяет оператор >= для левого операнда i и правого операнда min.

AST · строки 110–110

```
110 Возвращает i >= min
```

<a id="sym-1749767"></a>

## boost::spirit::karma::infinite_iterator::infinite_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/repeat.hpp, строка 120 · function

```
boost::spirit::karma::infinite_iterator::infinite_iterator(T const min)
```

AST · строки 120–121

```
121 Инициализирует — : min BOOST_PREVENT_MACRO_SUBSTITUTION (min)
121 Пустое тело функции.
```

<a id="sym-1749768"></a>

## boost::spirit::karma::infinite_iterator::start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/repeat.hpp, строка 124 · function

```
T boost::spirit::karma::infinite_iterator::start() const
```

AST · строки 124–124

```
124 Возвращает 0
```

<a id="sym-1749769"></a>

## boost::spirit::karma::infinite_iterator::got_max

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/repeat.hpp, строка 125 · function

```
bool boost::spirit::karma::infinite_iterator::got_max(T) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 125–125

```
125 Возвращает false
```

<a id="sym-1749770"></a>

## boost::spirit::karma::infinite_iterator::got_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/repeat.hpp, строка 126 · function

```
bool boost::spirit::karma::infinite_iterator::got_min(T i) const
```

Результат определяет оператор >= для левого операнда i и правого операнда min.

AST · строки 126–126

```
126 Возвращает i >= min
```

<a id="sym-1749771"></a>

## boost::spirit::karma::base_repeat_generator::generate_subject

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/repeat.hpp, строка 143 · function

```
bool boost::spirit::karma::base_repeat_generator::generate_subject(F f,Attribute const &,mpl::false_) const
```

AST · строки 143–156

```
147 Цикл с условием — while (!f.is_at_end())
149   Объявляет — bool r = !f(subject);
150   Если (r)
151     Возвращает true
152   Если (!f.is_at_end())
153     Вызывает f.next()
155 Возвращает false
```

<a id="sym-1749772"></a>

## boost::spirit::karma::base_repeat_generator::generate_subject

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/repeat.hpp, строка 159 · function

```
bool boost::spirit::karma::base_repeat_generator::generate_subject(F f,Attribute const &,mpl::true_) const
```

AST · строки 159–162

```
161 Возвращает !f(subject)
```

<a id="sym-1749773"></a>

## boost::spirit::karma::base_repeat_generator::generate_subject

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/repeat.hpp, строка 168 · function

```
bool boost::spirit::karma::base_repeat_generator::generate_subject(F f,unused_type,mpl::false_) const
```

AST · строки 168–171

```
170 Возвращает !f(subject)
```

<a id="sym-1749774"></a>

## boost::spirit::karma::base_repeat_generator::base_repeat_generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/repeat.hpp, строка 188 · function

```
boost::spirit::karma::base_repeat_generator::base_repeat_generator(Subject const & subject,LoopIter const & iter)
```

AST · строки 188–189

```
189 Инициализирует — : subject(subject), iter(iter)
189 Пустое тело функции.
```

<a id="sym-1749775"></a>

## boost::spirit::karma::base_repeat_generator::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/repeat.hpp, строка 193 · function

```
bool boost::spirit::karma::base_repeat_generator::generate(OutputIterator & sink,Context & ctx,Delimiter const & d,Attribute const & attr) const
```

AST · строки 193–240

```
196 Операция — typedef detail::fail_function< OutputIterator, Context, Delimiter > fail_function;
200 Операция — typedef typename traits::container_iterator< typename add_const<Attribute>::type >::type iterator_type;
204 Операция — typedef typename traits::make_indirect_iterator<iterator_type>::type indirect_iterator_type;
208 Операция — typedef detail::pass_container< fail_function, Attribute, indirect_iterator_type, mpl::false_> pass_container;
212 Объявляет — iterator_type it = traits::begin(attr);
213 Объявляет — iterator_type end = traits::end(attr);
215 Объявляет — pass_container pass(fail_function(sink, ctx, d), indirect_iterator_type(it), indirect_iterator_type(end));
219 Объявляет — typename LoopIter::type i = iter.start();
220 Цикл — for (/**/; !pass.is_at_end() && !iter.got_min(i); ++i)
222   Если (!generate_subject(pass, attr, Strict()))
226     Возвращает false
230 Если (pass.is_at_end() && !iter.got_min(i))
231   Возвращает false
234 Цикл — for (/**/; !pass.is_at_end() && !iter.got_max(i); ++i)
236   Если (!generate_subject(pass, attr, Strict()))
237     Выходит из ближайшего цикла или switch — break;
239 Возвращает detail::sink_is_good(sink)
```

<a id="sym-1749776"></a>

## boost::spirit::karma::base_repeat_generator::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/repeat.hpp, строка 243 · function

```
info boost::spirit::karma::base_repeat_generator::what(Context & context) const
```

AST · строки 243–246

```
245 Возвращает info("repeat", subject.what(context))
```

<a id="sym-1749777"></a>

## boost::spirit::karma::repeat_generator::repeat_generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/repeat.hpp, строка 262 · function

```
boost::spirit::karma::repeat_generator::repeat_generator(Subject const & subject,LoopIter const & iter)
```

AST · строки 262–263

```
263 Инициализирует — : base_repeat_generator_(subject, iter)
263 Пустое тело функции.
```

<a id="sym-1749778"></a>

## boost::spirit::karma::strict_repeat_generator::strict_repeat_generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/repeat.hpp, строка 276 · function

```
boost::spirit::karma::strict_repeat_generator::strict_repeat_generator(Subject const & subject,LoopIter const & iter)
```

AST · строки 276–277

```
277 Инициализирует — : base_repeat_generator_(subject, iter)
277 Пустое тело функции.
```

<a id="sym-1749779"></a>

## boost::spirit::karma::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/repeat.hpp, строка 291 · function

```
result_type boost::spirit::karma::make_directive::operator ()(unused_type,Subject const & subject,unused_type) const
```

Возвращает результат result_type с аргументами subject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–295

```
294 Возвращает result_type(subject)
```

<a id="sym-1749780"></a>

## boost::spirit::karma::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/repeat.hpp, строка 311 · function

```
result_type boost::spirit::karma::make_directive::operator ()(Terminal const & term,Subject const & subject,unused_type) const
```

AST · строки 311–315

```
314 Возвращает result_type(subject, fusion::at_c<0>(term.args))
```

<a id="sym-1749781"></a>

## boost::spirit::karma::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/repeat.hpp, строка 331 · function

```
result_type boost::spirit::karma::make_directive::operator ()(Terminal const & term,Subject const & subject,unused_type) const
```

AST · строки 331–340

```
334 Возвращает result_type(subject, iterator_type( fusion::at_c<0>(term.args) , fusion::at_c<1>(term.args) ) )
```

<a id="sym-1749782"></a>

## boost::spirit::karma::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/repeat.hpp, строка 357 · function

```
result_type boost::spirit::karma::make_directive::operator ()(Terminal const & term,Subject const & subject,unused_type) const
```

AST · строки 357–361

```
360 Возвращает result_type(subject, fusion::at_c<0>(term.args))
```

<a id="sym-1749783"></a>

## boost::spirit::karma::detail::right_align_generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/right_alignment.hpp, строка 91 · function

```
bool boost::spirit::karma::detail::right_align_generate(OutputIterator & sink,Context & ctx,Delimiter const & d,Attribute const & attr,Embedded const & e,unsigned int const width,Padding const & p)
```

AST · строки 91–119

```
95 Ветка препроцессора — #if BOOST_WORKAROUND(BOOST_MSVC, BOOST_TESTED_AT(1600))
96   Операция — (void)e
99 Объявляет — detail::enable_buffering<OutputIterator> buffering(sink, width);
100 Объявляет — bool r = false;
104 Объявляет — detail::disable_counting<OutputIterator> nocounting(sink);
105 Записывает в r значение e.generate(sink, ctx, d, attr)
108 Вызывает buffering.disable()
111 Объявляет — detail::enable_counting<OutputIterator> counting(sink, buffering.buffer_size());
112 Цикл с условием — while(r && counting.count() < width)
113   Записывает в r значение p.generate(sink, ctx, unused, unused)
116 Если (r)
117   Вызывает buffering.buffer_copy()
118 Возвращает r
```

<a id="sym-1749784"></a>

## boost::spirit::karma::simple_right_alignment::simple_right_alignment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/right_alignment.hpp, строка 143 · function

```
boost::spirit::karma::simple_right_alignment::simple_right_alignment(Subject const & subject,Width width=Width ())
```

AST · строки 143–144

```
144 Инициализирует — : subject(subject), width(width)
144 Пустое тело функции.
```

<a id="sym-1749785"></a>

## boost::spirit::karma::simple_right_alignment::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/right_alignment.hpp, строка 148 · function

```
bool boost::spirit::karma::simple_right_alignment::generate(OutputIterator & sink,Context & ctx,Delimiter const & d,Attribute const & attr) const
```

AST · строки 148–153

```
151 Возвращает detail::right_align_generate(sink, ctx, d, attr, subject, width, compile<karma::domain>(' '))
```

<a id="sym-1749786"></a>

## boost::spirit::karma::simple_right_alignment::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/right_alignment.hpp, строка 156 · function

```
info boost::spirit::karma::simple_right_alignment::what(Context & context) const
```

AST · строки 156–159

```
158 Возвращает info("right_align", subject.what(context))
```

<a id="sym-1749787"></a>

## boost::spirit::karma::padding_right_alignment::padding_right_alignment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/right_alignment.hpp, строка 189 · function

```
boost::spirit::karma::padding_right_alignment::padding_right_alignment(Subject const & subject,Padding const & padding,Width width=Width ())
```

AST · строки 189–191

```
191 Инициализирует — : subject(subject), padding(padding), width(width)
191 Пустое тело функции.
```

<a id="sym-1749788"></a>

## boost::spirit::karma::padding_right_alignment::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/right_alignment.hpp, строка 195 · function

```
bool boost::spirit::karma::padding_right_alignment::generate(OutputIterator & sink,Context & ctx,Delimiter const & d,Attribute const & attr) const
```

Возвращает результат detail::right_align_generate с аргументами sink, ctx, d, attr, subject, width, padding. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–200

```
198 Возвращает detail::right_align_generate(sink, ctx, d, attr, subject, width, padding)
```

<a id="sym-1749789"></a>

## boost::spirit::karma::padding_right_alignment::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/right_alignment.hpp, строка 203 · function

```
info boost::spirit::karma::padding_right_alignment::what(Context & context) const
```

AST · строки 203–206

```
205 Возвращает info("right_align", subject.what(context))
```

<a id="sym-1749790"></a>

## boost::spirit::karma::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/right_alignment.hpp, строка 222 · function

```
result_type boost::spirit::karma::make_directive::operator ()(unused_type,Subject const & subject,unused_type) const
```

Возвращает результат result_type с аргументами subject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–226

```
225 Возвращает result_type(subject)
```

<a id="sym-1749791"></a>

## boost::spirit::karma::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/right_alignment.hpp, строка 239 · function

```
result_type boost::spirit::karma::make_directive::operator ()(Terminal const & term,Subject const & subject,unused_type) const
```

AST · строки 239–243

```
242 Возвращает result_type(subject, fusion::at_c<0>(term.args))
```

<a id="sym-1749792"></a>

## boost::spirit::karma::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/right_alignment.hpp, строка 265 · function

```
result_type boost::spirit::karma::make_directive::operator ()(Terminal const & term,Subject const & subject,Modifiers const & modifiers) const
```

AST · строки 265–270

```
268 Возвращает result_type(subject , compile<karma::domain>(fusion::at_c<0>(term.args), modifiers))
```

<a id="sym-1749793"></a>

## boost::spirit::karma::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/right_alignment.hpp, строка 287 · function

```
result_type boost::spirit::karma::make_directive::operator ()(Terminal const & term,Subject const & subject,Modifiers const & modifiers) const
```

AST · строки 287–293

```
290 Возвращает result_type(subject , compile<karma::domain>(fusion::at_c<1>(term.args), modifiers) , fusion::at_c<0>(term.args))
```

<a id="sym-1749794"></a>

## boost::spirit::compound_modifier::compound_modifier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/strict_relaxed.hpp, строка 48 · function

```
boost::spirit::compound_modifier::compound_modifier()
```

AST · строки 48–49

```
49 Инициализирует — : Current()
49 Пустое тело функции.
```

<a id="sym-1749795"></a>

## boost::spirit::compound_modifier::compound_modifier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/strict_relaxed.hpp, строка 51 · function

```
boost::spirit::compound_modifier::compound_modifier(Current const & current,tag::strict const &)
```

AST · строки 51–52

```
52 Инициализирует — : Current(current)
52 Пустое тело функции.
```

<a id="sym-1749796"></a>

## boost::spirit::compound_modifier::compound_modifier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/strict_relaxed.hpp, строка 60 · function

```
boost::spirit::compound_modifier::compound_modifier()
```

AST · строки 60–61

```
61 Инициализирует — : Current()
61 Пустое тело функции.
```

<a id="sym-1749797"></a>

## boost::spirit::compound_modifier::compound_modifier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/strict_relaxed.hpp, строка 63 · function

```
boost::spirit::compound_modifier::compound_modifier(Current const & current,tag::relaxed const &)
```

AST · строки 63–64

```
64 Инициализирует — : Current(current)
64 Пустое тело функции.
```

<a id="sym-1749798"></a>

## boost::spirit::compound_modifier::compound_modifier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/upper_lower_case.hpp, строка 58 · function

```
boost::spirit::compound_modifier::compound_modifier()
```

AST · строки 58–59

```
59 Инициализирует — : Current()
59 Пустое тело функции.
```

<a id="sym-1749799"></a>

## boost::spirit::compound_modifier::compound_modifier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/upper_lower_case.hpp, строка 61 · function

```
boost::spirit::compound_modifier::compound_modifier(Current const & current,tag::char_code<tag::upper,CharEncoding> const &)
```

AST · строки 61–63

```
63 Инициализирует — : Current(current)
63 Пустое тело функции.
```

<a id="sym-1749800"></a>

## boost::spirit::compound_modifier::compound_modifier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/upper_lower_case.hpp, строка 76 · function

```
boost::spirit::compound_modifier::compound_modifier()
```

AST · строки 76–77

```
77 Инициализирует — : Current()
77 Пустое тело функции.
```

<a id="sym-1749801"></a>

## boost::spirit::compound_modifier::compound_modifier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/upper_lower_case.hpp, строка 79 · function

```
boost::spirit::compound_modifier::compound_modifier(Current const & current,tag::char_code<tag::lower,CharEncoding> const &)
```

AST · строки 79–81

```
81 Инициализирует — : Current(current)
81 Пустое тело функции.
```

<a id="sym-1749802"></a>

## boost::spirit::karma::verbatim_generator::verbatim_generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/verbatim.hpp, строка 58 · function

```
boost::spirit::karma::verbatim_generator::verbatim_generator(Subject const & subject)
```

AST · строки 58–59

```
59 Инициализирует — : subject(subject)
59 Пустое тело функции.
```

<a id="sym-1749803"></a>

## boost::spirit::karma::verbatim_generator::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/verbatim.hpp, строка 63 · function

```
bool boost::spirit::karma::verbatim_generator::generate(OutputIterator & sink,Context & ctx,Delimiter const & d,Attribute const & attr) const
```

AST · строки 63–73

```
69 Операция — typedef detail::unused_delimiter<Delimiter> unused_delimiter;
71 Возвращает subject.generate(sink, ctx, unused_delimiter(d), attr) && karma::delimit_out(sink, d)
```

<a id="sym-1749804"></a>

## boost::spirit::karma::verbatim_generator::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/verbatim.hpp, строка 76 · function

```
info boost::spirit::karma::verbatim_generator::what(Context & context) const
```

AST · строки 76–79

```
78 Возвращает info("verbatim", subject.what(context))
```

<a id="sym-1749805"></a>

## boost::spirit::karma::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/directive/verbatim.hpp, строка 91 · function

```
result_type boost::spirit::karma::make_directive::operator ()(unused_type,Subject const & subject,unused_type) const
```

Возвращает результат result_type с аргументами subject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает result_type(subject)
```

<a id="sym-1749806"></a>

## boost::spirit::karma::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/generate.hpp, строка 22 · function

```
bool boost::spirit::karma::generate(OutputIterator & sink,Expr const & expr)
```

AST · строки 22–27

```
26 Возвращает detail::generate_impl<Expr>::call(sink, expr)
```

<a id="sym-1749807"></a>

## boost::spirit::karma::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/generate.hpp, строка 31 · function

```
bool boost::spirit::karma::generate(OutputIterator const & sink_,Expr const & expr)
```

AST · строки 31–37

```
35 Объявляет — OutputIterator sink = sink_;
36 Возвращает karma::generate(sink, expr)
```

<a id="sym-1749808"></a>

## boost::spirit::karma::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/generate.hpp, строка 58 · function

```
bool boost::spirit::karma::generate(detail::output_iterator<OutputIterator,Properties> & sink,Expr const & expr,Attr const & attr)
```

AST · строки 58–70

```
66 Вызывает BOOST_SPIRIT_ASSERT_MATCH(karma::domain, Expr)
68 Объявляет — typename detail::make_context<Attr>::type context(attr);
69 Возвращает compile<karma::domain>(expr).generate(sink, context, unused, attr)
```

<a id="sym-1749809"></a>

## boost::spirit::karma::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/generate.hpp, строка 74 · function

```
bool boost::spirit::karma::generate(OutputIterator & sink_,Expr const & expr,Attr const & attr)
```

AST · строки 74–92

```
82 Вызывает BOOST_SPIRIT_ASSERT_MATCH(karma::domain, Expr)
84 Операция — typedef traits::properties_of< typename result_of::compile<karma::domain, Expr>::type > properties;
89 Объявляет — detail::output_iterator<OutputIterator , mpl::int_<properties::value> > sink(sink_);
91 Возвращает karma::generate(sink, expr, attr)
```

<a id="sym-1749810"></a>

## boost::spirit::karma::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/generate.hpp, строка 96 · function

```
bool boost::spirit::karma::generate(OutputIterator const & sink_,Expr const & expr,Attr const & attr)
```

AST · строки 96–103

```
101 Объявляет — OutputIterator sink = sink_;
102 Возвращает karma::generate(sink, expr, attr)
```

<a id="sym-1749811"></a>

## boost::spirit::karma::generate_delimited

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/generate.hpp, строка 108 · function

```
bool boost::spirit::karma::generate_delimited(OutputIterator & sink,Expr const & expr,Delimiter const & delimiter,BOOST_SCOPED_ENUM (delimit_flag)pre_delimit=delimit_flag::dont_predelimit)
```

AST · строки 108–117

```
115 Возвращает detail::generate_delimited_impl<Expr>::call( sink, expr, delimiter, pre_delimit)
```

<a id="sym-1749812"></a>

## boost::spirit::karma::generate_delimited

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/generate.hpp, строка 121 · function

```
bool boost::spirit::karma::generate_delimited(OutputIterator const & sink_,Expr const & expr,Delimiter const & delimiter,BOOST_SCOPED_ENUM (delimit_flag)pre_delimit=delimit_flag::dont_predelimit)
```

AST · строки 121–130

```
128 Объявляет — OutputIterator sink = sink_;
129 Возвращает karma::generate_delimited(sink, expr, delimiter, pre_delimit)
```

<a id="sym-1749813"></a>

## boost::spirit::karma::generate_delimited

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/generate.hpp, строка 136 · function

```
bool boost::spirit::karma::generate_delimited(detail::output_iterator<OutputIterator,Properties> & sink,Expr const & expr,Delimiter const & delimiter,BOOST_SCOPED_ENUM (delimit_flag)pre_delimit,Attribute const & attr)
```

AST · строки 136–162

```
147 Вызывает BOOST_SPIRIT_ASSERT_MATCH(karma::domain, Expr)
148 Вызывает BOOST_SPIRIT_ASSERT_MATCH(karma::domain, Delimiter)
150 Объявляет — typename result_of::compile<karma::domain, Delimiter>::type const delimiter_ = compile<karma::domain>(delimiter);
153 Если (pre_delimit == delimit_flag::predelimit && !karma::delimit_out(sink, delimiter_))
156   Возвращает false
159 Объявляет — typename detail::make_context<Attribute>::type context(attr);
160 Возвращает compile<karma::domain>(expr). generate(sink, context, delimiter_, attr)
```

<a id="sym-1749814"></a>

## boost::spirit::karma::generate_delimited

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/generate.hpp, строка 167 · function

```
bool boost::spirit::karma::generate_delimited(OutputIterator & sink_,Expr const & expr,Delimiter const & delimiter,BOOST_SCOPED_ENUM (delimit_flag)pre_delimit,Attribute const & attr)
```

AST · строки 167–186

```
174 Операция — typedef traits::properties_of< typename result_of::compile<karma::domain, Expr>::type > properties;
177 Операция — typedef traits::properties_of< typename result_of::compile<karma::domain, Delimiter>::type > delimiter_properties;
182 Объявляет — detail::output_iterator<OutputIterator , mpl::int_<properties::value | delimiter_properties::value> > sink(sink_);
185 Возвращает karma::generate_delimited(sink, expr, delimiter, pre_delimit, attr)
```

<a id="sym-1749815"></a>

## boost::spirit::karma::generate_delimited

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/generate.hpp, строка 191 · function

```
bool boost::spirit::karma::generate_delimited(OutputIterator const & sink_,Expr const & expr,Delimiter const & delimiter,BOOST_SCOPED_ENUM (delimit_flag)pre_delimit,Attribute const & attr)
```

AST · строки 191–200

```
198 Объявляет — OutputIterator sink = sink_;
199 Возвращает karma::generate_delimited(sink, expr, delimiter, pre_delimit, attr)
```

<a id="sym-1749816"></a>

## boost::spirit::karma::generate_delimited

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/generate.hpp, строка 206 · function

```
bool boost::spirit::karma::generate_delimited(OutputIterator & sink,Expr const & expr,Delimiter const & delimiter,Attribute const & attr)
```

Возвращает результат karma::generate_delimited с аргументами sink, expr, delimiter , delimit_flag::dont_predelimit, attr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–214

```
212 Возвращает karma::generate_delimited(sink, expr, delimiter , delimit_flag::dont_predelimit, attr)
```

<a id="sym-1749817"></a>

## boost::spirit::karma::generate_delimited

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/generate.hpp, строка 219 · function

```
bool boost::spirit::karma::generate_delimited(OutputIterator const & sink_,Expr const & expr,Delimiter const & delimiter,Attribute const & attr)
```

AST · строки 219–228

```
225 Объявляет — OutputIterator sink = sink_;
226 Возвращает karma::generate_delimited(sink, expr, delimiter , delimit_flag::dont_predelimit, attr)
```

<a id="sym-1749818"></a>

## boost::spirit::karma::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/generate_attr.hpp, строка 43 · function

```
bool boost::spirit::karma::generate(detail::output_iterator<OutputIterator,Properties> & sink,Expr const & expr,BOOST_PP_ENUM_BINARY_PARAMS (N,A,const & attr))
```

AST · строки 43–59

```
51 Вызывает BOOST_SPIRIT_ASSERT_MATCH(karma::domain, Expr)
53 Операция — typedef fusion::vector< BOOST_PP_ENUM(N, BOOST_SPIRIT_KARMA_ATTRIBUTE_REFERENCE, A) > vector_type;
57 Объявляет — vector_type attr (BOOST_PP_ENUM_PARAMS(N, attr));
58 Возвращает compile<karma::domain>(expr).generate(sink, unused, unused, attr)
```

<a id="sym-1749819"></a>

## boost::spirit::karma::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/generate_attr.hpp, строка 64 · function

```
bool boost::spirit::karma::generate(OutputIterator & sink_,Expr const & expr,BOOST_PP_ENUM_BINARY_PARAMS (N,A,const & attr))
```

AST · строки 64–77

```
69 Операция — typedef traits::properties_of< typename result_of::compile<karma::domain, Expr>::type > properties;
74 Объявляет — detail::output_iterator<OutputIterator , mpl::int_<properties::value> > sink(sink_);
76 Возвращает karma::generate(sink, expr, BOOST_PP_ENUM_PARAMS(N, attr))
```

<a id="sym-1749820"></a>

## boost::spirit::karma::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/generate_attr.hpp, строка 82 · function

```
bool boost::spirit::karma::generate(OutputIterator const & sink_,Expr const & expr,BOOST_PP_ENUM_BINARY_PARAMS (N,A,const & attr))
```

AST · строки 82–89

```
87 Объявляет — OutputIterator sink = sink_;
88 Возвращает karma::generate(sink, expr, BOOST_PP_ENUM_PARAMS(N, attr))
```

<a id="sym-1749821"></a>

## boost::spirit::karma::generate_delimited

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/generate_attr.hpp, строка 95 · function

```
bool boost::spirit::karma::generate_delimited(detail::output_iterator<OutputIterator,Properties> & sink,Expr const & expr,Delimiter const & delimiter,BOOST_SCOPED_ENUM (delimit_flag)pre_delimit,BOOST_PP_ENUM_BINARY_PARAMS (N,A,const & attr))
```

AST · строки 95–125

```
106 Вызывает BOOST_SPIRIT_ASSERT_MATCH(karma::domain, Expr)
107 Вызывает BOOST_SPIRIT_ASSERT_MATCH(karma::domain, Delimiter)
109 Объявляет — typename result_of::compile<karma::domain, Delimiter>::type const delimiter_ = compile<karma::domain>(delimiter);
112 Если (pre_delimit == delimit_flag::predelimit && !karma::delimit_out(sink, delimiter_))
115   Возвращает false
118 Операция — typedef fusion::vector< BOOST_PP_ENUM(N, BOOST_SPIRIT_KARMA_ATTRIBUTE_REFERENCE, A) > vector_type;
122 Объявляет — vector_type attr (BOOST_PP_ENUM_PARAMS(N, attr));
123 Возвращает compile<karma::domain>(expr). generate(sink, unused, delimiter_, attr)
```

<a id="sym-1749822"></a>

## boost::spirit::karma::generate_delimited

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/generate_attr.hpp, строка 130 · function

```
bool boost::spirit::karma::generate_delimited(OutputIterator & sink_,Expr const & expr,Delimiter const & delimiter,BOOST_SCOPED_ENUM (delimit_flag)pre_delimit,BOOST_PP_ENUM_BINARY_PARAMS (N,A,const & attr))
```

AST · строки 130–150

```
137 Операция — typedef traits::properties_of< typename result_of::compile<karma::domain, Expr>::type > properties;
140 Операция — typedef traits::properties_of< typename result_of::compile<karma::domain, Delimiter>::type > delimiter_properties;
145 Объявляет — detail::output_iterator<OutputIterator , mpl::int_<properties::value | delimiter_properties::value> > sink(sink_);
148 Возвращает karma::generate_delimited(sink, expr, delimiter, pre_delimit , BOOST_PP_ENUM_PARAMS(N, attr))
```

<a id="sym-1749823"></a>

## boost::spirit::karma::generate_delimited

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/generate_attr.hpp, строка 155 · function

```
bool boost::spirit::karma::generate_delimited(OutputIterator const & sink_,Expr const & expr,Delimiter const & delimiter,BOOST_SCOPED_ENUM (delimit_flag)pre_delimit,BOOST_PP_ENUM_BINARY_PARAMS (N,A,const & attr))
```

AST · строки 155–165

```
162 Объявляет — OutputIterator sink = sink_;
163 Возвращает karma::generate_delimited(sink, expr, delimiter, pre_delimit , BOOST_PP_ENUM_PARAMS(N, attr))
```

<a id="sym-1749824"></a>

## boost::spirit::karma::generate_delimited

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/generate_attr.hpp, строка 171 · function

```
bool boost::spirit::karma::generate_delimited(OutputIterator & sink_,Expr const & expr,Delimiter const & delimiter,BOOST_PP_ENUM_BINARY_PARAMS (N,A,const & attr))
```

AST · строки 171–190

```
177 Операция — typedef traits::properties_of< typename result_of::compile<karma::domain, Expr>::type > properties;
180 Операция — typedef traits::properties_of< typename result_of::compile<karma::domain, Delimiter>::type > delimiter_properties;
185 Объявляет — detail::output_iterator<OutputIterator , mpl::int_<properties::value | delimiter_properties::value> > sink(sink_);
188 Возвращает karma::generate_delimited(sink, expr, delimiter , delimit_flag::dont_predelimit, BOOST_PP_ENUM_PARAMS(N, attr))
```

<a id="sym-1749825"></a>

## boost::spirit::karma::generate_delimited

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/generate_attr.hpp, строка 195 · function

```
bool boost::spirit::karma::generate_delimited(OutputIterator const & sink_,Expr const & expr,Delimiter const & delimiter,BOOST_PP_ENUM_BINARY_PARAMS (N,A,const & attr))
```

AST · строки 195–204

```
201 Объявляет — OutputIterator sink = sink_;
202 Возвращает karma::generate_delimited(sink, expr, delimiter , delimit_flag::dont_predelimit, BOOST_PP_ENUM_PARAMS(N, attr))
```

<a id="sym-1749826"></a>

## boost::spirit::karma::generator::derived

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/generator.hpp, строка 61 · function

```
Derived const & boost::spirit::karma::generator::derived() const
```

Границы Ctags · строки 61–64

```
63 Возвращает *static_cast<Derived const*>(this)
```

<a id="sym-1749827"></a>

## boost::spirit::karma::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/meta_compiler.hpp, строка 38 · function

```
T_ & boost::spirit::karma::make_primitive::operator ()(T_ & val,unused_type) const
```

Границы Ctags · строки 38–41

```
40 Возвращает val
```

<a id="sym-1749828"></a>

## boost::spirit::karma::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/meta_compiler.hpp, строка 44 · function

```
T_ const & boost::spirit::karma::make_primitive::operator ()(T_ const & val,unused_type) const
```

Границы Ctags · строки 44–47

```
46 Возвращает val
```

<a id="sym-1749829"></a>

## boost::spirit::karma::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/meta_compiler.hpp, строка 59 · function

```
result_type boost::spirit::karma::make_directive::operator ()(unused_type,Body const & body,unused_type) const
```

AST · строки 59–62

```
61 Возвращает body
```

<a id="sym-1749830"></a>

## boost::spirit::make_component::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/meta_compiler.hpp, строка 84 · function

```
result<make_component (Elements,Modifiers)>::type boost::spirit::make_component::operator ()(Elements const & elements,Modifiers const & modifiers) const
```

Внешние ветви препроцессора по исходному тексту

```
#if !defined(BOOST_SPIRIT_KARMA_META_COMPILER_JANUARY_13_2009_1011AM)
```

AST · строки 84–88

```
86 Операция — typedef typename remove_const<typename Elements::car_type>::type term;
87 Возвращает karma::make_primitive<term, Modifiers>()(elements.car, modifiers)
```

<a id="sym-1749831"></a>

## boost::spirit::make_component::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/meta_compiler.hpp, строка 109 · function

```
result<make_component (Elements,Modifiers)>::type boost::spirit::make_component::operator ()(Elements const & elements,Modifiers const & modifiers) const
```

Внешние ветви препроцессора по исходному тексту

```
#if !defined(BOOST_SPIRIT_KARMA_META_COMPILER_JANUARY_13_2009_1011AM)
```

AST · строки 109–113

```
111 Возвращает karma::make_composite<Tag, Elements, Modifiers>()( elements, modifiers)
```

<a id="sym-1749832"></a>

## boost::spirit::make_component::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/meta_compiler.hpp, строка 137 · function

```
result<make_component (Elements,Modifiers)>::type boost::spirit::make_component::operator ()(Elements const & elements,Modifiers const & modifiers) const
```

Внешние ветви препроцессора по исходному тексту

```
#if !defined(BOOST_SPIRIT_KARMA_META_COMPILER_JANUARY_13_2009_1011AM)
```

AST · строки 137–143

```
139 Возвращает karma::make_composite< typename remove_const<typename Elements::car_type>::type, typename Elements::cdr_type, Modifiers>()(elements.cdr, modifiers)
```

<a id="sym-1749833"></a>

## boost::spirit::make_component::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/meta_compiler.hpp, строка 167 · function

```
result<make_component (Elements,Modifiers)>::type boost::spirit::make_component::operator ()(Elements const & elements,Modifiers const & modifiers) const
```

Внешние ветви препроцессора по исходному тексту

```
#if !defined(BOOST_SPIRIT_KARMA_META_COMPILER_JANUARY_13_2009_1011AM)
```

AST · строки 167–173

```
169 Возвращает karma::make_directive< typename remove_const<typename Elements::car_type>::type, typename remove_const<typename Elements::cdr_type::car_type>::type, Modifiers>()(elements.car, elements.cdr.car, modifiers)
```

<a id="sym-1749834"></a>

## boost::spirit::karma::debug_handler::debug_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/nonterminal/debug_handler.hpp, строка 33 · function

```
boost::spirit::karma::debug_handler::debug_handler(function_type subject,F f,std::string const & rule_name)
```

AST · строки 33–37

```
34 Инициализирует — : subject(subject) , f(f) , rule_name(rule_name)
37 Пустое тело функции.
```

<a id="sym-1749835"></a>

## boost::spirit::karma::debug_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/nonterminal/debug_handler.hpp, строка 39 · function

```
bool boost::spirit::karma::debug_handler::operator ()(output_iterator & sink,Context & context,Delimiter const & delim) const
```

AST · строки 39–59

```
42 Объявляет — buffer_type buffer(sink);
43 Объявляет — bool r = false;
45 Вызывает f (sink, context, pre_generate, rule_name, buffer)
47 Объявляет — detail::disable_counting<output_iterator> nocount(sink);
48 Записывает в r значение subject(sink, context, delim)
51 Если (r)
53   Вызывает f (sink, context, successful_generate, rule_name, buffer)
54   Вызывает buffer.buffer_copy()
55   Возвращает true
57 Вызывает f (sink, context, failed_generate, rule_name, buffer)
58 Возвращает false
```

<a id="sym-1749836"></a>

## boost::spirit::karma::debug

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/nonterminal/debug_handler.hpp, строка 68 · function

```
void boost::spirit::karma::debug(rule<OutputIterator,T1,T2,T3,T4> & r,F f)
```

AST · строки 68–81

```
70 Операция — typedef rule<OutputIterator, T1, T2, T3, T4> rule_type;
72 Операция — typedef debug_handler< OutputIterator , typename rule_type::context_type , typename rule_type::delimiter_type , typename rule_type::properties , F> debug_handler;
80 Записывает в r.f значение debug_handler(r.f, f, r.name())
```

<a id="sym-1749837"></a>

## boost::spirit::karma::debug

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/nonterminal/debug_handler.hpp, строка 101 · function

```
void boost::spirit::karma::debug(rule<OutputIterator,T1,T2,T3,T4> & r)
```

AST · строки 101–116

```
103 Операция — typedef rule<OutputIterator, T1, T2, T3, T4> rule_type;
105 Операция — typedef debug_handler< OutputIterator , typename rule_type::context_type , typename rule_type::delimiter_type , typename rule_type::properties , simple_trace> debug_handler;
113 Операция — typedef typename karma::detail::get_simple_trace<OutputIterator>::type trace;
115 Записывает в r.f значение debug_handler(r.f, trace(), r.name())
```

<a id="sym-1749838"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/nonterminal/detail/fcall.hpp, строка 36 · function

```
lazy_enable_if_c<(params_size==N),proto::terminal<spirit::karma::parameterized_nonterminal<parameterized_subject_type,fusion::vector<BOOST_PP_ENUM_PARAMS (N,A)>>>>::type operator ()(BOOST_PP_ENUM_BINARY_PARAMS (N,A,const & f)) const
```

AST · строки 36–48

```
38 Операция — typedef fusion::vector<BOOST_PP_ENUM_PARAMS(N, A)> vector_type;
39 Операция — typedef spirit::karma::parameterized_nonterminal< parameterized_subject_type, vector_type> parameterized_type;
41 Операция — typedef typename proto::terminal<parameterized_type>::type result_type;
43 Возвращает result_type::make( parameterized_type( this->get_parameterized_subject() , fusion::make_vector(BOOST_PP_ENUM_PARAMS(N, f))) )
```

<a id="sym-1749839"></a>

## boost::spirit::karma::detail::generator_binder::generator_binder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/nonterminal/detail/generator_binder.hpp, строка 24 · function

```
boost::spirit::karma::detail::generator_binder::generator_binder(Generator const & g)
```

AST · строки 24–25

```
25 Инициализирует — : g(g)
25 Пустое тело функции.
```

<a id="sym-1749840"></a>

## boost::spirit::karma::detail::generator_binder::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/nonterminal/detail/generator_binder.hpp, строка 28 · function

```
bool boost::spirit::karma::detail::generator_binder::call(OutputIterator & sink,Context & context,Delimiter const & delim,mpl::true_) const
```

Возвращает результат g.generate с аргументами sink, context, delim, unused. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–34

```
33 Возвращает g.generate(sink, context, delim, unused)
```

<a id="sym-1749841"></a>

## boost::spirit::karma::detail::generator_binder::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/nonterminal/detail/generator_binder.hpp, строка 37 · function

```
bool boost::spirit::karma::detail::generator_binder::call(OutputIterator & sink,Context & context,Delimiter const & delim,mpl::false_) const
```

AST · строки 37–44

```
42 Возвращает g.generate(sink, context, delim , fusion::at_c<0>(context.attributes))
```

<a id="sym-1749842"></a>

## boost::spirit::karma::detail::generator_binder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/nonterminal/detail/generator_binder.hpp, строка 47 · function

```
bool boost::spirit::karma::detail::generator_binder::operator ()(OutputIterator & sink,Context & context,Delimiter const & delim) const
```

AST · строки 47–53

```
51 Операция — typedef typename traits::has_semantic_action<Generator>::type auto_rule;
52 Возвращает call(sink, context, delim, auto_rule())
```

<a id="sym-1749843"></a>

## boost::spirit::karma::detail::generator_binder::generator_binder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/nonterminal/detail/generator_binder.hpp, строка 62 · function

```
boost::spirit::karma::detail::generator_binder::generator_binder(Generator const & g)
```

AST · строки 62–63

```
63 Инициализирует — : g(g)
63 Пустое тело функции.
```

<a id="sym-1749844"></a>

## boost::spirit::karma::detail::generator_binder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/nonterminal/detail/generator_binder.hpp, строка 66 · function

```
bool boost::spirit::karma::detail::generator_binder::operator ()(OutputIterator & sink,Context & context,Delimiter const & delim) const
```

AST · строки 66–72

```
70 Возвращает g.generate(sink, context, delim , fusion::at_c<0>(context.attributes))
```

<a id="sym-1749845"></a>

## boost::spirit::karma::detail::bind_generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/nonterminal/detail/generator_binder.hpp, строка 79 · function

```
generator_binder<Generator,Auto> boost::spirit::karma::detail::bind_generator(Generator const & g)
```

AST · строки 79–82

```
81 Возвращает generator_binder<Generator, Auto>(g)
```

<a id="sym-1749846"></a>

## boost::spirit::karma::parameterized_nonterminal::parameterized_nonterminal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/nonterminal/detail/parameterized.hpp, строка 32 · function

```
boost::spirit::karma::parameterized_nonterminal::parameterized_nonterminal(Subject const & subject,Params const & params)
```

AST · строки 32–35

```
33 Инициализирует — : ref(subject), params(params)
34 Пустое тело функции.
```

<a id="sym-1749847"></a>

## boost::spirit::karma::parameterized_nonterminal::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/nonterminal/detail/parameterized.hpp, строка 44 · function

```
bool boost::spirit::karma::parameterized_nonterminal::generate(OutputIterator & sink,Context & context,Delimiter const & delim,Attribute const & attr) const
```

AST · строки 44–50

```
49 Возвращает ref.get().generate(sink, context, delim, attr, params)
```

<a id="sym-1749848"></a>

## boost::spirit::karma::parameterized_nonterminal::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/nonterminal/detail/parameterized.hpp, строка 53 · function

```
info boost::spirit::karma::parameterized_nonterminal::what(Context & context) const
```

AST · строки 53–57

```
56 Возвращает ref.get().what(context)
```

<a id="sym-1749849"></a>

## boost::spirit::karma::grammar::grammar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/nonterminal/grammar.hpp, строка 64 · function

```
boost::spirit::karma::grammar::grammar(start_type const & start,std::string const & name_="unnamed-grammar")
```

AST · строки 64–68

```
66 Инициализирует — : proto::extends<terminal, base_type>(terminal::make(reference_(start))) , name_(name_)
68 Пустое тело функции.
```

<a id="sym-1749850"></a>

## boost::spirit::karma::grammar::grammar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/nonterminal/grammar.hpp, строка 74 · function

```
boost::spirit::karma::grammar::grammar(rule<Iterator_,T1_,T2_,T3_,T4_> const &,std::string const &="unnamed-grammar")
```

AST · строки 74–83

```
80 Вызывает BOOST_SPIRIT_ASSERT_MSG( (is_same<start_type, rule<Iterator_, T1_, T2_, T3_, T4_> >::value) , incompatible_start_rule, (rule<Iterator_, T1_, T2_, T3_, T4_>))
```

<a id="sym-1749851"></a>

## boost::spirit::karma::grammar::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/nonterminal/grammar.hpp, строка 85 · function

```
std::string boost::spirit::karma::grammar::name() const
```

AST · строки 85–88

```
87 Возвращает name_
```

<a id="sym-1749852"></a>

## boost::spirit::karma::grammar::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/nonterminal/grammar.hpp, строка 90 · function

```
void boost::spirit::karma::grammar::name(std::string const & str)
```

Выполняет присваивание name_ из str. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 90–93

```
92 Записывает в name_ значение str
```

<a id="sym-1749853"></a>

## boost::spirit::karma::grammar::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/nonterminal/grammar.hpp, строка 96 · function

```
bool boost::spirit::karma::grammar::generate(output_iterator & sink,Context & context,Delimiter const & delim,Attribute const & attr) const
```

AST · строки 96–101

```
99 Возвращает this->proto_base().child0.generate( sink, context, delim, attr)
```

<a id="sym-1749854"></a>

## boost::spirit::karma::grammar::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/nonterminal/grammar.hpp, строка 104 · function

```
info boost::spirit::karma::grammar::what(Context &) const
```

Возвращает результат info с аргументами name_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает info(name_)
```

<a id="sym-1749855"></a>

## boost::spirit::karma::grammar::get_parameterized_subject

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/nonterminal/grammar.hpp, строка 110 · function

```
start_type const & boost::spirit::karma::grammar::get_parameterized_subject() const
```

Границы Ctags · строки 110–111

```
111 Возвращает this->proto_base().child0.ref.get()
```

<a id="sym-1749856"></a>

## boost::spirit::karma::rule::rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/nonterminal/rule.hpp, строка 172 · function

```
boost::spirit::karma::rule::rule(std::string const & name_="unnamed-rule")
```

AST · строки 172–176

```
173 Инициализирует — : base_type(terminal::make(reference_(*this))) , name_(name_)
175 Пустое тело функции.
```

<a id="sym-1749857"></a>

## boost::spirit::karma::rule::rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/nonterminal/rule.hpp, строка 178 · function

```
boost::spirit::karma::rule::rule(rule const & rhs)
```

AST · строки 178–183

```
179 Инициализирует — : base_type(terminal::make(reference_(*this))) , name_(rhs.name_) , f(rhs.f)
182 Пустое тело функции.
```

<a id="sym-1749858"></a>

## boost::spirit::karma::rule::define

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/nonterminal/rule.hpp, строка 186 · function

```
void boost::spirit::karma::rule::define(rule &,Expr const &,mpl::false_)
```

Передаёт управление BOOST_SPIRIT_ASSERT_MATCH с аргументами karma::domain, Expr. Сам вызов записан как отдельная инструкция.

AST · строки 186–192

```
191 Вызывает BOOST_SPIRIT_ASSERT_MATCH(karma::domain, Expr)
```

<a id="sym-1749859"></a>

## boost::spirit::karma::rule::define

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/nonterminal/rule.hpp, строка 195 · function

```
void boost::spirit::karma::rule::define(rule & lhs,Expr const & expr,mpl::true_)
```

AST · строки 195–199

```
197 Записывает в lhs.f значение detail::bind_generator<Auto>( compile<karma::domain>(expr, encoding_modifier_type()))
```

<a id="sym-1749860"></a>

## boost::spirit::karma::rule::rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/nonterminal/rule.hpp, строка 202 · function

```
boost::spirit::karma::rule::rule(Expr const & expr,std::string const & name_="unnamed-rule")
```

AST · строки 202–207

```
203 Инициализирует — : base_type(terminal::make(reference_(*this))) , name_(name_)
206 Вызывает define<mpl::false_>(*this, expr, traits::matches<karma::domain, Expr>())
```

<a id="sym-1749861"></a>

## boost::spirit::karma::rule::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/nonterminal/rule.hpp, строка 209 · function

```
rule & boost::spirit::karma::rule::operator =(rule const & rhs)
```

Границы Ctags · строки 209–220

```
215 Вызывает BOOST_ASSERT(rhs.f && "Did you mean rhs.alias() instead of rhs?")
217 Записывает в f значение rhs.f
218 Записывает в name_ значение rhs.name_
219 Возвращает *this
```

<a id="sym-1749862"></a>

## boost::spirit::karma::rule::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/nonterminal/rule.hpp, строка 222 · function

```
std::string const & boost::spirit::karma::rule::name() const
```

Границы Ctags · строки 222–225

```
224 Возвращает name_
```

<a id="sym-1749863"></a>

## boost::spirit::karma::rule::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/nonterminal/rule.hpp, строка 227 · function

```
void boost::spirit::karma::rule::name(std::string const & str)
```

Выполняет присваивание name_ из str. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 227–230

```
229 Записывает в name_ значение str
```

<a id="sym-1749864"></a>

## boost::spirit::karma::rule::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/nonterminal/rule.hpp, строка 233 · function

```
rule & boost::spirit::karma::rule::operator =(Expr const & expr)
```

Границы Ctags · строки 233–237

```
235 Вызывает define<mpl::false_>(*this, expr, traits::matches<karma::domain, Expr>())
236 Возвращает *this
```

<a id="sym-1749865"></a>

## boost::spirit::karma::operator %=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/nonterminal/rule.hpp, строка 243 · function

```
rule & boost::spirit::karma::operator %=(rule & r,Expr const & expr)
```

Границы Ctags · строки 243–247

```
245 Вызывает define<mpl::true_>(r, expr, traits::matches<karma::domain, Expr>())
246 Возвращает r
```

<a id="sym-1749866"></a>

## boost::spirit::karma::operator %=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/nonterminal/rule.hpp, строка 252 · function

```
rule & boost::spirit::karma::operator %=(rule & r,Expr & expr)
```

Границы Ctags · строки 252–255

```
254 Возвращает r %= static_cast<Expr const&>(expr)
```

<a id="sym-1749867"></a>

## boost::spirit::karma::operator %=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/nonterminal/rule.hpp, строка 259 · function

```
rule & boost::spirit::karma::operator %=(rule & r,Expr && expr)
```

Границы Ctags · строки 259–263

```
261 Вызывает define<mpl::true_>(r, expr, traits::matches<karma::domain, Expr>())
262 Возвращает r
```

<a id="sym-1749868"></a>

## boost::spirit::karma::rule::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/nonterminal/rule.hpp, строка 288 · function

```
bool boost::spirit::karma::rule::generate(output_iterator & sink,Context &,Delimiter const & delim,Attribute const & attr) const
```

AST · строки 288–319

```
291 Если (f)
294   Операция — typedef traits::transform_attribute< Attribute const, attr_type, domain> transform;
298   Объявляет — typename transform::type attr_ = transform::pre(attr);
303   Объявляет — context_type context(attr_);
309   Если (f(sink, context, delim))
312     Если (is_same<delimiter_type, unused_type>::value)
313       Вызывает karma::delimit_out(sink, delim)
315     Возвращает true
318 Возвращает false
```

<a id="sym-1749869"></a>

## boost::spirit::karma::rule::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/nonterminal/rule.hpp, строка 323 · function

```
bool boost::spirit::karma::rule::generate(output_iterator & sink,Context & caller_context,Delimiter const & delim,Attribute const & attr,Params const & params) const
```

AST · строки 323–355

```
327 Если (f)
330   Операция — typedef traits::transform_attribute< Attribute const, attr_type, domain> transform;
334   Объявляет — typename transform::type attr_ = transform::pre(attr);
339   Объявляет — context_type context(attr_, params, caller_context);
345   Если (f(sink, context, delim))
348     Если (is_same<delimiter_type, unused_type>::value)
349       Вызывает karma::delimit_out(sink, delim)
351     Возвращает true
354 Возвращает false
```

<a id="sym-1749870"></a>

## boost::spirit::karma::rule::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/nonterminal/rule.hpp, строка 358 · function

```
info boost::spirit::karma::rule::what(Context &) const
```

Возвращает результат info с аргументами name_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 358–361

```
360 Возвращает info(name_)
```

<a id="sym-1749871"></a>

## boost::spirit::karma::rule::alias

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/nonterminal/rule.hpp, строка 363 · function

```
reference_ boost::spirit::karma::rule::alias() const
```

Возвращает результат reference_ с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 363–366

```
365 Возвращает reference_(*this)
```

<a id="sym-1749872"></a>

## boost::spirit::karma::rule::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/nonterminal/rule.hpp, строка 368 · function

```
proto::terminal<this_type>::type boost::spirit::karma::rule::copy() const
```

AST · строки 368–372

```
370 Объявляет — typename proto::terminal<this_type>::type result = {*this};
371 Возвращает result
```

<a id="sym-1749873"></a>

## boost::spirit::karma::rule::get_parameterized_subject

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/nonterminal/rule.hpp, строка 375 · function

```
rule const & boost::spirit::karma::rule::get_parameterized_subject() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 375–375

```
375 Возвращает *this
```

<a id="sym-1749874"></a>

## boost::spirit::karma::operator %=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/nonterminal/rule.hpp, строка 386 · function

```
rule<OutputIterator_,T1_,T2_,T3_,T4_> & boost::spirit::karma::operator %=(rule<OutputIterator_,T1_,T2_,T3_,T4_> & r,Expr const & expr)
```

Границы Ctags · строки 386–401

```
392 Вызывает BOOST_SPIRIT_ASSERT_MATCH(karma::domain, Expr)
394 Операция — typedef typename rule<OutputIterator_, T1_, T2_, T3_, T4_>::encoding_modifier_type encoding_modifier_type;
398 Записывает в r.f значение detail::bind_generator<mpl::true_>( compile<karma::domain>(expr, encoding_modifier_type()))
400 Возвращает r
```

<a id="sym-1749875"></a>

## boost::spirit::karma::operator %=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/nonterminal/rule.hpp, строка 406 · function

```
rule<OutputIterator_,T1_,T2_,T3_,T4_> & boost::spirit::karma::operator %=(rule<OutputIterator_,T1_,T2_,T3_,T4_> & r,Expr & expr)
```

Границы Ctags · строки 406–410

```
409 Возвращает r %= static_cast<Expr const&>(expr)
```

<a id="sym-1749876"></a>

## boost::spirit::karma::simple_trace::get_indent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/nonterminal/simple_trace.hpp, строка 38 · function

```
int & boost::spirit::karma::simple_trace::get_indent() const
```

Границы Ctags · строки 38–42

```
40 Объявляет — static int indent = 0;
41 Возвращает indent
```

<a id="sym-1749877"></a>

## boost::spirit::karma::simple_trace::print_indent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/nonterminal/simple_trace.hpp, строка 44 · function

```
void boost::spirit::karma::simple_trace::print_indent() const
```

AST · строки 44–50

```
46 Объявляет — int n = get_indent();
47 Обновляет n операцией *= с BOOST_SPIRIT_DEBUG_INDENT
48 Цикл — for (int i = 0; i != n; ++i)
49   Операция — BOOST_SPIRIT_DEBUG_OUT << ' '
```

<a id="sym-1749878"></a>

## boost::spirit::karma::simple_trace::print_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/nonterminal/simple_trace.hpp, строка 53 · function

```
void boost::spirit::karma::simple_trace::print_some(char const * tag,Buffer const & buffer) const
```

AST · строки 53–62

```
55 Вызывает print_indent()
56 Операция — BOOST_SPIRIT_DEBUG_OUT << '<' << tag << '>' << std::flush
58 Объявляет — std::ostreambuf_iterator<char> out(BOOST_SPIRIT_DEBUG_OUT);
59 Вызывает buffer.buffer_copy_to(out, BOOST_SPIRIT_DEBUG_PRINT_SOME)
61 Операция — BOOST_SPIRIT_DEBUG_OUT << "</" << tag << '>' << std::endl
```

<a id="sym-1749879"></a>

## boost::spirit::karma::simple_trace::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/nonterminal/simple_trace.hpp, строка 66 · function

```
void boost::spirit::karma::simple_trace::operator ()(OutputIterator &,Context const & context,State state,std::string const & rule_name,Buffer const & buffer) const
```

AST · строки 66–130

```
71 Выбор ветви — switch (state)
73   Ветка pre_generate
74     Вызывает print_indent()
75     Операция — ++get_indent()
76     Операция — BOOST_SPIRIT_DEBUG_OUT << '<' << rule_name << '>' << std::endl
78     Вызывает print_indent()
79     Операция — ++get_indent()
80     Операция — BOOST_SPIRIT_DEBUG_OUT << "<try>" << std::endl
80     Операция — ;
81     Вызывает print_indent()
82     Операция — BOOST_SPIRIT_DEBUG_OUT << "<attributes>"
83     Вызывает traits::print_attribute( BOOST_SPIRIT_DEBUG_OUT, context.attributes )
87     Операция — BOOST_SPIRIT_DEBUG_OUT << "</attributes>" << std::endl
88     Если (!fusion::empty(context.locals))
90       Вызывает print_indent()
91       Операция — BOOST_SPIRIT_DEBUG_OUT << "<locals>" << context.locals << "</locals>" << std::endl
95     Операция — --get_indent()
96     Вызывает print_indent()
97     Операция — BOOST_SPIRIT_DEBUG_OUT << "</try>" << std::endl
97     Операция — ;
98     Выходит из ближайшего цикла или switch — break;
100   Ветка successful_generate
101     Вызывает print_indent()
102     Операция — ++get_indent()
103     Операция — BOOST_SPIRIT_DEBUG_OUT << "<success>" << std::endl
104     Вызывает print_some("result", buffer)
105     Если (!fusion::empty(context.locals))
107       Вызывает print_indent()
108       Операция — BOOST_SPIRIT_DEBUG_OUT << "<locals>" << context.locals << "</locals>" << std::endl
112     Операция — --get_indent()
113     Вызывает print_indent()
114     Операция — BOOST_SPIRIT_DEBUG_OUT << "</success>" << std::endl
115     Операция — --get_indent()
116     Вызывает print_indent()
117     Операция — BOOST_SPIRIT_DEBUG_OUT << "</" << rule_name << '>' << std::endl
119     Выходит из ближайшего цикла или switch — break;
121   Ветка failed_generate
122     Вызывает print_indent()
123     Операция — BOOST_SPIRIT_DEBUG_OUT << "<fail/>" << std::endl
124     Операция — --get_indent()
125     Вызывает print_indent()
126     Операция — BOOST_SPIRIT_DEBUG_OUT << "</" << rule_name << '>' << std::endl
128     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1749880"></a>

## boost::spirit::karma::bool_generator::bool_generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/bool.hpp, строка 51 · function

```
boost::spirit::karma::bool_generator::bool_generator()
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-1749881"></a>

## boost::spirit::karma::bool_generator::bool_generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/bool.hpp, строка 52 · function

```
boost::spirit::karma::bool_generator::bool_generator(Policies const & data)
```

AST · строки 52–53

```
53 Инициализирует — : spirit::terminal<tag_type>(data)
53 Пустое тело функции.
```

<a id="sym-1749882"></a>

## boost::spirit::karma::any_bool_generator::any_bool_generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/bool.hpp, строка 138 · function

```
boost::spirit::karma::any_bool_generator::any_bool_generator(Policies const & p=Policies ())
```

AST · строки 138–139

```
139 Инициализирует — : p_(p)
139 Пустое тело функции.
```

<a id="sym-1749883"></a>

## boost::spirit::karma::any_bool_generator::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/bool.hpp, строка 153 · function

```
bool boost::spirit::karma::any_bool_generator::generate(OutputIterator & sink,Context & context,Delimiter const & d,Attribute const & attr) const
```

AST · строки 153–162

```
156 Если (!traits::has_optional_value(attr))
157   Возвращает false
159 Возвращает bool_inserter<T, Policies, CharEncoding, Tag>::call( sink, traits::extract_from<T>(attr, context), p_) && delimit_out(sink, d)
```

<a id="sym-1749884"></a>

## boost::spirit::karma::any_bool_generator::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/bool.hpp, строка 168 · function

```
bool boost::spirit::karma::any_bool_generator::generate(OutputIterator &,Context &,Delimiter const &,unused_type)
```

AST с фрагментами · строки 168–176

```
174 Вызывает BOOST_SPIRIT_ASSERT_FAIL(OutputIterator, bool_not_usable_without_attribute, ())
175 Возвращает false
```

<a id="sym-1749885"></a>

## boost::spirit::karma::any_bool_generator::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/bool.hpp, строка 179 · function

```
info boost::spirit::karma::any_bool_generator::what(Context const &)
```

Возвращает результат info с аргументами "bool". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает info("bool")
```

<a id="sym-1749886"></a>

## boost::spirit::karma::literal_bool_generator::literal_bool_generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/bool.hpp, строка 205 · function

```
boost::spirit::karma::literal_bool_generator::literal_bool_generator(typename add_const<T>::type n,Policies const & p=Policies ())
```

AST · строки 205–207

```
207 Инициализирует — : n_(n), p_(p)
207 Пустое тело функции.
```

<a id="sym-1749887"></a>

## boost::spirit::karma::literal_bool_generator::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/bool.hpp, строка 214 · function

```
bool boost::spirit::karma::literal_bool_generator::generate(OutputIterator & sink,Context & context,Delimiter const & d,Attribute const & attr) const
```

AST · строки 214–225

```
217 Операция — typedef typename attribute<Context>::type attribute_type;
218 Если (!traits::has_optional_value(attr) || bool(n_) != bool(traits::extract_from<attribute_type>(attr, context)))
221   Возвращает false
223 Возвращает bool_inserter<T, Policies, CharEncoding, Tag>:: call(sink, n_, p_) && delimit_out(sink, d)
```

<a id="sym-1749888"></a>

## boost::spirit::karma::literal_bool_generator::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/bool.hpp, строка 230 · function

```
bool boost::spirit::karma::literal_bool_generator::generate(OutputIterator & sink,Context &,Delimiter const & d,unused_type) const
```

AST · строки 230–235

```
233 Возвращает bool_inserter<T, Policies, CharEncoding, Tag>:: call(sink, n_) && delimit_out(sink, d)
```

<a id="sym-1749889"></a>

## boost::spirit::karma::literal_bool_generator::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/bool.hpp, строка 238 · function

```
info boost::spirit::karma::literal_bool_generator::what(Context const &)
```

Возвращает результат info с аргументами "bool". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–241

```
240 Возвращает info("bool")
```

<a id="sym-1749890"></a>

## boost::spirit::karma::detail::make_bool::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/bool.hpp, строка 270 · function

```
result_type boost::spirit::karma::detail::make_bool::operator ()(Terminal const & term,unused_type) const
```

AST · строки 270–275

```
272 Операция — typedef tag::stateful_tag<Policies, tag::bool_, T> tag_type;
273 Объявляет — using spirit::detail::get_stateful_data;
274 Возвращает result_type(get_stateful_data<tag_type>::call(term))
```

<a id="sym-1749891"></a>

## boost::spirit::karma::detail::make_bool_literal::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/bool.hpp, строка 294 · function

```
result_type boost::spirit::karma::detail::make_bool_literal::operator ()(unused_type,unused_type) const
```

Возвращает результат result_type с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 294–297

```
296 Возвращает result_type(b)
```

<a id="sym-1749892"></a>

## boost::spirit::karma::detail::make_bool_direct::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/bool.hpp, строка 341 · function

```
result_type boost::spirit::karma::detail::make_bool_direct::operator ()(Terminal const & term,unused_type) const
```

AST · строки 341–347

```
343 Операция — typedef tag::stateful_tag<Policies, tag::bool_, T> tag_type;
344 Объявляет — using spirit::detail::get_stateful_data;
345 Возвращает result_type(fusion::at_c<0>(term.args) , get_stateful_data<tag_type>::call(term.term))
```

<a id="sym-1749893"></a>

## boost::spirit::karma::detail::basic_bool_literal::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/bool.hpp, строка 385 · function

```
result_type boost::spirit::karma::detail::basic_bool_literal::operator ()(T_ i,unused_type) const
```

Возвращает результат result_type с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 385–388

```
387 Возвращает result_type(i)
```

<a id="sym-1749894"></a>

## boost::spirit::karma::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/bool.hpp, строка 417 · function

```
result_type boost::spirit::karma::make_primitive::operator ()(Terminal const & term,unused_type) const
```

AST · строки 417–420

```
419 Возвращает result_type(fusion::at_c<0>(term.args))
```

<a id="sym-1749895"></a>

## boost::spirit::karma::bool_policies::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/bool_policies.hpp, строка 73 · function

```
bool boost::spirit::karma::bool_policies::call(OutputIterator & sink,T n,Policies const & p)
```

Возвращает результат Inserter::call_n с аргументами sink, n, p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает Inserter::call_n(sink, n, p)
```

<a id="sym-1749896"></a>

## boost::spirit::karma::bool_policies::generate_true

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/bool_policies.hpp, строка 91 · function

```
bool boost::spirit::karma::bool_policies::generate_true(OutputIterator & sink,T)
```

AST · строки 91–94

```
93 Возвращает string_inserter<CharEncoding, Tag>::call(sink, "true")
```

<a id="sym-1749897"></a>

## boost::spirit::karma::bool_policies::generate_false

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/bool_policies.hpp, строка 109 · function

```
bool boost::spirit::karma::bool_policies::generate_false(OutputIterator & sink,T)
```

AST · строки 109–112

```
111 Возвращает string_inserter<CharEncoding, Tag>::call(sink, "false")
```

<a id="sym-1749898"></a>

## boost::spirit::karma::bool_inserter::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/bool_utils.hpp, строка 40 · function

```
bool boost::spirit::karma::bool_inserter::call(OutputIterator & sink,U b,Policies const & p=Policies ())
```

AST · строки 40–46

```
42 Ветка препроцессора — #if BOOST_WORKAROUND(BOOST_MSVC, BOOST_TESTED_AT(1600))
43   Операция — (void)p
45 Возвращает p.template call<bool_inserter>(sink, T(b), p)
```

<a id="sym-1749899"></a>

## boost::spirit::karma::bool_inserter::call_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/bool_utils.hpp, строка 53 · function

```
bool boost::spirit::karma::bool_inserter::call_n(OutputIterator & sink,U b,Policies const & p)
```

AST · строки 53–61

```
55 Ветка препроцессора — #if BOOST_WORKAROUND(BOOST_MSVC, BOOST_TESTED_AT(1600))
56   Операция — (void)p
58 Если (b)
59   Возвращает p.template generate_true<CharEncoding, Tag>(sink, b)
60 Возвращает p.template generate_false<CharEncoding, Tag>(sink, b)
```

<a id="sym-1749900"></a>

## boost::spirit::traits::absolute_value::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 57 · function

```
T boost::spirit::traits::absolute_value::call(T n)
```

AST · строки 57–62

```
60 Объявляет — using namespace std;
61 Возвращает fabs(n)
```

<a id="sym-1749901"></a>

## boost::spirit::traits::BOOST_SPIRIT_ABSOLUTE_VALUE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 97 · prototype

```
boost::spirit::traits::BOOST_SPIRIT_ABSOLUTE_VALUE(signed char,unsigned char)
```

[Одноимённые определения макроса](macros.md#macro-138)

<a id="sym-1749902"></a>

## boost::spirit::traits::BOOST_SPIRIT_ABSOLUTE_VALUE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 98 · prototype

```
boost::spirit::traits::BOOST_SPIRIT_ABSOLUTE_VALUE(char,unsigned char)
```

[Одноимённые определения макроса](macros.md#macro-138)

<a id="sym-1749903"></a>

## boost::spirit::traits::BOOST_SPIRIT_ABSOLUTE_VALUE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 99 · prototype

```
boost::spirit::traits::BOOST_SPIRIT_ABSOLUTE_VALUE(short,unsigned short)
```

[Одноимённые определения макроса](macros.md#macro-138)

<a id="sym-1749904"></a>

## boost::spirit::traits::BOOST_SPIRIT_ABSOLUTE_VALUE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 100 · prototype

```
boost::spirit::traits::BOOST_SPIRIT_ABSOLUTE_VALUE(int,unsigned int)
```

[Одноимённые определения макроса](macros.md#macro-138)

<a id="sym-1749905"></a>

## boost::spirit::traits::BOOST_SPIRIT_ABSOLUTE_VALUE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 101 · prototype

```
boost::spirit::traits::BOOST_SPIRIT_ABSOLUTE_VALUE(long,unsigned long)
```

[Одноимённые определения макроса](macros.md#macro-138)

<a id="sym-1749906"></a>

## boost::spirit::traits::BOOST_SPIRIT_ABSOLUTE_VALUE_UNSIGNED

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 102 · prototype

```
boost::spirit::traits::BOOST_SPIRIT_ABSOLUTE_VALUE_UNSIGNED(unsigned char)
```

[Одноимённые определения макроса](macros.md#macro-139)

<a id="sym-1749907"></a>

## boost::spirit::traits::BOOST_SPIRIT_ABSOLUTE_VALUE_UNSIGNED

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 103 · prototype

```
boost::spirit::traits::BOOST_SPIRIT_ABSOLUTE_VALUE_UNSIGNED(unsigned short)
```

[Одноимённые определения макроса](macros.md#macro-139)

<a id="sym-1749908"></a>

## boost::spirit::traits::BOOST_SPIRIT_ABSOLUTE_VALUE_UNSIGNED

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 104 · prototype

```
boost::spirit::traits::BOOST_SPIRIT_ABSOLUTE_VALUE_UNSIGNED(unsigned int)
```

[Одноимённые определения макроса](macros.md#macro-139)

<a id="sym-1749909"></a>

## boost::spirit::traits::BOOST_SPIRIT_ABSOLUTE_VALUE_UNSIGNED

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 105 · prototype

```
boost::spirit::traits::BOOST_SPIRIT_ABSOLUTE_VALUE_UNSIGNED(unsigned long)
```

[Одноимённые определения макроса](macros.md#macro-139)

<a id="sym-1749910"></a>

## boost::spirit::traits::BOOST_SPIRIT_ABSOLUTE_VALUE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 107 · prototype

```
boost::spirit::traits::BOOST_SPIRIT_ABSOLUTE_VALUE(boost::long_long_type,boost::ulong_long_type)
```

[Одноимённые определения макроса](macros.md#macro-138)

<a id="sym-1749911"></a>

## boost::spirit::traits::BOOST_SPIRIT_ABSOLUTE_VALUE_UNSIGNED

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 108 · prototype

```
boost::spirit::traits::BOOST_SPIRIT_ABSOLUTE_VALUE_UNSIGNED(boost::ulong_long_type)
```

[Одноимённые определения макроса](macros.md#macro-139)

<a id="sym-1749912"></a>

## boost::spirit::traits::absolute_value::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 121 · function

```
type boost::spirit::traits::absolute_value::call(float n)
```

AST · строки 121–124

```
123 Возвращает (std::fabs)(n)
```

<a id="sym-1749913"></a>

## boost::spirit::traits::absolute_value::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 131 · function

```
type boost::spirit::traits::absolute_value::call(double n)
```

AST · строки 131–134

```
133 Возвращает (std::fabs)(n)
```

<a id="sym-1749914"></a>

## boost::spirit::traits::absolute_value::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 141 · function

```
type boost::spirit::traits::absolute_value::call(long double n)
```

AST · строки 141–144

```
143 Возвращает (std::fabs)(n)
```

<a id="sym-1749915"></a>

## boost::spirit::traits::absolute_value::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 152 · function

```
type boost::spirit::traits::absolute_value::call(T * p)
```

Возвращает результат std::size_t с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает std::size_t(p)
```

<a id="sym-1749916"></a>

## boost::spirit::traits::get_absolute_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 160 · function

```
absolute_value<T>::type boost::spirit::traits::get_absolute_value(T n)
```

AST · строки 160–163

```
162 Возвращает absolute_value<T>::call(n)
```

<a id="sym-1749917"></a>

## boost::spirit::traits::is_negative::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 169 · function

```
bool boost::spirit::traits::is_negative::call(T n)
```

AST · строки 169–172

```
171 Возвращает (n < 0) ? true : false
```

<a id="sym-1749918"></a>

## boost::spirit::traits::is_negative::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 178 · function

```
bool boost::spirit::traits::is_negative::call(float n)
```

AST · строки 178–181

```
180 Возвращает (core::signbit)(n) ? true : false
```

<a id="sym-1749919"></a>

## boost::spirit::traits::is_negative::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 187 · function

```
bool boost::spirit::traits::is_negative::call(double n)
```

AST · строки 187–190

```
189 Возвращает (core::signbit)(n) ? true : false
```

<a id="sym-1749920"></a>

## boost::spirit::traits::is_negative::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 196 · function

```
bool boost::spirit::traits::is_negative::call(long double n)
```

AST · строки 196–199

```
198 Возвращает (core::signbit)(n) ? true : false
```

<a id="sym-1749921"></a>

## boost::spirit::traits::test_negative

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 203 · function

```
bool boost::spirit::traits::test_negative(T n)
```

AST · строки 203–206

```
205 Возвращает is_negative<T>::call(n)
```

<a id="sym-1749922"></a>

## boost::spirit::traits::is_zero::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 212 · function

```
bool boost::spirit::traits::is_zero::call(T n)
```

AST · строки 212–215

```
214 Возвращает (n == 0) ? true : false
```

<a id="sym-1749923"></a>

## boost::spirit::traits::is_zero::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 221 · function

```
bool boost::spirit::traits::is_zero::call(float n)
```

AST · строки 221–224

```
223 Возвращает (core::fpclassify)(n) == core::fp_zero
```

<a id="sym-1749924"></a>

## boost::spirit::traits::is_zero::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 230 · function

```
bool boost::spirit::traits::is_zero::call(double n)
```

AST · строки 230–233

```
232 Возвращает (core::fpclassify)(n) == core::fp_zero
```

<a id="sym-1749925"></a>

## boost::spirit::traits::is_zero::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 239 · function

```
bool boost::spirit::traits::is_zero::call(long double n)
```

AST · строки 239–242

```
241 Возвращает (core::fpclassify)(n) == core::fp_zero
```

<a id="sym-1749926"></a>

## boost::spirit::traits::test_zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 246 · function

```
bool boost::spirit::traits::test_zero(T n)
```

AST · строки 246–249

```
248 Возвращает is_zero<T>::call(n)
```

<a id="sym-1749927"></a>

## boost::spirit::traits::is_nan::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 255 · function

```
bool boost::spirit::traits::is_nan::call(T n)
```

AST · строки 255–259

```
258 Возвращает (n != n) ? true : false
```

<a id="sym-1749928"></a>

## boost::spirit::traits::is_nan::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 265 · function

```
bool boost::spirit::traits::is_nan::call(float n)
```

AST · строки 265–268

```
267 Возвращает (core::fpclassify)(n) == core::fp_nan
```

<a id="sym-1749929"></a>

## boost::spirit::traits::is_nan::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 274 · function

```
bool boost::spirit::traits::is_nan::call(double n)
```

AST · строки 274–277

```
276 Возвращает (core::fpclassify)(n) == core::fp_nan
```

<a id="sym-1749930"></a>

## boost::spirit::traits::is_nan::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 283 · function

```
bool boost::spirit::traits::is_nan::call(long double n)
```

AST · строки 283–286

```
285 Возвращает (core::fpclassify)(n) == core::fp_nan
```

<a id="sym-1749931"></a>

## boost::spirit::traits::test_nan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 290 · function

```
bool boost::spirit::traits::test_nan(T n)
```

AST · строки 290–293

```
292 Возвращает is_nan<T>::call(n)
```

<a id="sym-1749932"></a>

## boost::spirit::traits::is_infinite::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 299 · function

```
bool boost::spirit::traits::is_infinite::call(T n)
```

AST · строки 299–303

```
301 Возвращает std::numeric_limits<T>::has_infinity && n == std::numeric_limits<T>::infinity()
```

<a id="sym-1749933"></a>

## boost::spirit::traits::is_infinite::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 309 · function

```
bool boost::spirit::traits::is_infinite::call(float n)
```

AST · строки 309–312

```
311 Возвращает (core::fpclassify)(n) == core::fp_infinite
```

<a id="sym-1749934"></a>

## boost::spirit::traits::is_infinite::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 318 · function

```
bool boost::spirit::traits::is_infinite::call(double n)
```

AST · строки 318–321

```
320 Возвращает (core::fpclassify)(n) == core::fp_infinite
```

<a id="sym-1749935"></a>

## boost::spirit::traits::is_infinite::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 327 · function

```
bool boost::spirit::traits::is_infinite::call(long double n)
```

AST · строки 327–330

```
329 Возвращает (core::fpclassify)(n) == core::fp_infinite
```

<a id="sym-1749936"></a>

## boost::spirit::traits::test_infinite

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 334 · function

```
bool boost::spirit::traits::test_infinite(T n)
```

AST · строки 334–337

```
336 Возвращает is_infinite<T>::call(n)
```

<a id="sym-1749937"></a>

## boost::spirit::traits::cast_to_long::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 342 · function

```
long boost::spirit::traits::cast_to_long::call(float n,mpl::false_)
```

AST · строки 342–345

```
344 Возвращает static_cast<long>(std::floor(n))
```

<a id="sym-1749938"></a>

## boost::spirit::traits::cast_to_long::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 347 · function

```
long boost::spirit::traits::cast_to_long::call(double n,mpl::false_)
```

AST · строки 347–350

```
349 Возвращает static_cast<long>(std::floor(n))
```

<a id="sym-1749939"></a>

## boost::spirit::traits::cast_to_long::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 352 · function

```
long boost::spirit::traits::cast_to_long::call(long double n,mpl::false_)
```

AST · строки 352–355

```
354 Возвращает static_cast<long>(std::floor(n))
```

<a id="sym-1749940"></a>

## boost::spirit::traits::cast_to_long::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 358 · function

```
long boost::spirit::traits::cast_to_long::call(T n,mpl::false_)
```

AST · строки 358–364

```
362 Объявляет — using namespace std;
363 Возвращает lround(floor(n))
```

<a id="sym-1749941"></a>

## boost::spirit::traits::cast_to_long::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 367 · function

```
long boost::spirit::traits::cast_to_long::call(T n,mpl::true_)
```

AST · строки 367–370

```
369 Возвращает static_cast<long>(n)
```

<a id="sym-1749942"></a>

## boost::spirit::traits::cast_to_long::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 373 · function

```
long boost::spirit::traits::cast_to_long::call(T n)
```

AST · строки 373–376

```
375 Возвращает call(n, mpl::bool_<is_integral<T>::value>())
```

<a id="sym-1749943"></a>

## boost::spirit::traits::truncate_to_long::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 382 · function

```
long boost::spirit::traits::truncate_to_long::call(float n,mpl::false_)
```

AST · строки 382–386

```
384 Возвращает test_negative(n) ? static_cast<long>(std::ceil(n)) : static_cast<long>(std::floor(n))
```

<a id="sym-1749944"></a>

## boost::spirit::traits::truncate_to_long::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 388 · function

```
long boost::spirit::traits::truncate_to_long::call(double n,mpl::false_)
```

AST · строки 388–392

```
390 Возвращает test_negative(n) ? static_cast<long>(std::ceil(n)) : static_cast<long>(std::floor(n))
```

<a id="sym-1749945"></a>

## boost::spirit::traits::truncate_to_long::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 394 · function

```
long boost::spirit::traits::truncate_to_long::call(long double n,mpl::false_)
```

AST · строки 394–398

```
396 Возвращает test_negative(n) ? static_cast<long>(std::ceil(n)) : static_cast<long>(std::floor(n))
```

<a id="sym-1749946"></a>

## boost::spirit::traits::truncate_to_long::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 401 · function

```
long boost::spirit::traits::truncate_to_long::call(T n,mpl::false_)
```

AST · строки 401–406

```
404 Объявляет — using namespace std;
405 Возвращает ltrunc(n)
```

<a id="sym-1749947"></a>

## boost::spirit::traits::truncate_to_long::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 409 · function

```
long boost::spirit::traits::truncate_to_long::call(T n,mpl::true_)
```

AST · строки 409–412

```
411 Возвращает static_cast<long>(n)
```

<a id="sym-1749948"></a>

## boost::spirit::traits::truncate_to_long::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 415 · function

```
long boost::spirit::traits::truncate_to_long::call(T n)
```

AST · строки 415–418

```
417 Возвращает call(n, mpl::bool_<is_integral<T>::value>())
```

<a id="sym-1749949"></a>

## boost::spirit::traits::detail::convert_digit::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 436 · function

```
int boost::spirit::traits::detail::convert_digit::call(unsigned n)
```

AST · строки 436–443

```
438 Если (n <= 9)
439   Возвращает n + '0'
441 Объявляет — using spirit::char_class::convert;
442 Возвращает convert<CharEncoding>::to(Tag(), n - 10 + 'a')
```

<a id="sym-1749950"></a>

## boost::spirit::traits::detail::convert_digit::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 449 · function

```
int boost::spirit::traits::detail::convert_digit::call(unsigned n)
```

AST · строки 449–454

```
451 Если (n <= 9)
452   Возвращает n + '0'
453 Возвращает n - 10 + 'a'
```

<a id="sym-1749951"></a>

## boost::spirit::traits::detail::convert_digit::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 460 · function

```
int boost::spirit::traits::detail::convert_digit::call(unsigned n)
```

AST · строки 460–463

```
462 Возвращает n + '0'
```

<a id="sym-1749952"></a>

## boost::spirit::traits::divide::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 477 · function

```
T boost::spirit::traits::divide::call(T & n,mpl::true_)
```

AST · строки 477–480

```
479 Возвращает n / Radix
```

<a id="sym-1749953"></a>

## boost::spirit::traits::divide::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 483 · function

```
T boost::spirit::traits::divide::call(T & n,mpl::false_)
```

AST · строки 483–488

```
486 Объявляет — using namespace std;
487 Возвращает floor(n / Radix)
```

<a id="sym-1749954"></a>

## boost::spirit::traits::divide::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 491 · function

```
T boost::spirit::traits::divide::call(T & n,T const &,int)
```

AST · строки 491–494

```
493 Возвращает call(n, mpl::bool_<is_integral<T>::value>())
```

<a id="sym-1749955"></a>

## boost::spirit::traits::divide::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 497 · function

```
T boost::spirit::traits::divide::call(T & n)
```

AST · строки 497–500

```
499 Возвращает call(n, mpl::bool_<is_integral<T>::value>())
```

<a id="sym-1749956"></a>

## boost::spirit::traits::divide::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 508 · function

```
T boost::spirit::traits::divide::call(T & n,T,int,mpl::true_)
```

AST · строки 508–511

```
510 Возвращает n / 10
```

<a id="sym-1749957"></a>

## boost::spirit::traits::divide::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 514 · function

```
T boost::spirit::traits::divide::call(T,T & num,int exp,mpl::false_)
```

AST · строки 514–519

```
517 Объявляет — using namespace std;
518 Возвращает floor(num / spirit::traits::pow10<T>(exp))
```

<a id="sym-1749958"></a>

## boost::spirit::traits::divide::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 522 · function

```
T boost::spirit::traits::divide::call(T & n,T & num,int exp)
```

AST · строки 522–525

```
524 Возвращает call(n, num, exp, mpl::bool_<is_integral<T>::value>())
```

<a id="sym-1749959"></a>

## boost::spirit::traits::divide::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 528 · function

```
T boost::spirit::traits::divide::call(T & n)
```

AST · строки 528–531

```
530 Возвращает call(n, n, 1, mpl::bool_<is_integral<T>::value>())
```

<a id="sym-1749960"></a>

## boost::spirit::traits::remainder::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 539 · function

```
long boost::spirit::traits::remainder::call(T n,mpl::true_)
```

AST · строки 539–544

```
543 Возвращает static_cast<long>(n % Radix)
```

<a id="sym-1749961"></a>

## boost::spirit::traits::remainder::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 547 · function

```
long boost::spirit::traits::remainder::call(T n,mpl::false_)
```

AST · строки 547–552

```
550 Объявляет — using namespace std;
551 Возвращает cast_to_long::call(fmod(n, T(Radix)))
```

<a id="sym-1749962"></a>

## boost::spirit::traits::remainder::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 555 · function

```
long boost::spirit::traits::remainder::call(T n)
```

AST · строки 555–558

```
557 Возвращает call(n, mpl::bool_<is_integral<T>::value>())
```

<a id="sym-1749963"></a>

## boost::spirit::karma::int_inserter::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 598 · function

```
bool boost::spirit::karma::int_inserter::call(OutputIterator & sink,T n,T & num,int exp)
```

AST · строки 598–619

```
601 Объявляет — int ch = radix_type::call(remainder_type::call(n));
602 Записывает в n значение divide_type::call(n, num, ++exp)
604 Вызывает BOOST_PP_REPEAT( BOOST_KARMA_NUMERICS_LOOP_UNROLL, BOOST_KARMA_NUMERICS_INNER_LOOP_PREFIX, _)
608 Если (!traits::test_zero(n))
609   Вызывает call(sink, n, num, exp)
611 Вызывает BOOST_PP_REPEAT( BOOST_KARMA_NUMERICS_LOOP_UNROLL, BOOST_KARMA_NUMERICS_INNER_LOOP_SUFFIX, BOOST_PP_DEC(BOOST_KARMA_NUMERICS_LOOP_UNROLL))
616 Записывает в *sink значение char(ch)
617 Операция — ++sink
618 Возвращает true
```

<a id="sym-1749964"></a>

## boost::spirit::karma::int_inserter::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 624 · function

```
bool boost::spirit::karma::int_inserter::call(OutputIterator & sink,T n)
```

Возвращает результат call с аргументами sink, n, n, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 624–627

```
626 Возвращает call(sink, n, n, 0)
```

<a id="sym-1749965"></a>

## boost::spirit::karma::int_inserter::max_long

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 639 · function

```
biggest_long_type boost::spirit::karma::int_inserter::max_long()
```

AST · строки 639–642

```
641 Возвращает (std::numeric_limits<biggest_long_type>::max)()
```

<a id="sym-1749966"></a>

## boost::spirit::karma::int_inserter::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 651 · function

```
bool boost::spirit::karma::int_inserter::call(OutputIterator & sink,long double n)
```

AST · строки 651–659

```
653 Если (std::fabs(n) < max_long())
655   Объявляет — biggest_long_type l((biggest_long_type)n);
656   Возвращает call(sink, l, l, 0)
658 Возвращает call(sink, n, n, 0)
```

<a id="sym-1749967"></a>

## boost::spirit::karma::int_inserter::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 662 · function

```
bool boost::spirit::karma::int_inserter::call(OutputIterator & sink,double n)
```

AST · строки 662–670

```
664 Если (std::fabs(n) < max_long())
666   Объявляет — biggest_long_type l((biggest_long_type)n);
667   Возвращает call(sink, l, l, 0)
669 Возвращает call(sink, n, n, 0)
```

<a id="sym-1749968"></a>

## boost::spirit::karma::int_inserter::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 673 · function

```
bool boost::spirit::karma::int_inserter::call(OutputIterator & sink,float n)
```

AST · строки 673–681

```
675 Если (std::fabs(n) < max_long())
677   Объявляет — biggest_long_type l((biggest_long_type)n);
678   Возвращает call(sink, l, l, 0)
680 Возвращает call(sink, n, n, 0)
```

<a id="sym-1749969"></a>

## boost::spirit::karma::uint_inserter::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 703 · function

```
bool boost::spirit::karma::uint_inserter::call(OutputIterator & sink,T const & n)
```

AST · строки 703–708

```
705 Операция — typedef typename traits::absolute_value<T>::type type;
706 Объявляет — type un = type(n);
707 Возвращает base_type::call(sink, un, un, 0)
```

<a id="sym-1749970"></a>

## boost::spirit::karma::sign_inserter::call_noforce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 723 · function

```
bool boost::spirit::karma::sign_inserter::call_noforce(OutputIterator & sink,bool is_zero,bool is_negative,bool sign_if_zero)
```

AST · строки 723–732

```
727 Если (is_negative || (is_zero && sign_if_zero))
728   Записывает в *sink значение '-'
729   Операция — ++sink
731 Возвращает true
```

<a id="sym-1749971"></a>

## boost::spirit::karma::sign_inserter::call_force

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 736 · function

```
bool boost::spirit::karma::sign_inserter::call_force(OutputIterator & sink,bool is_zero,bool is_negative,bool sign_if_zero)
```

AST · строки 736–747

```
740 Если (!is_zero || sign_if_zero)
741   Записывает в *sink значение is_negative ? '-' : '+'
742 Иначе
743   Записывает в *sink значение ' '
745 Операция — ++sink
746 Возвращает true
```

<a id="sym-1749972"></a>

## boost::spirit::karma::sign_inserter::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 751 · function

```
bool boost::spirit::karma::sign_inserter::call(OutputIterator & sink,bool is_zero,bool is_negative,bool forcesign,bool sign_if_zero=false)
```

AST · строки 751–757

```
754 Возвращает forcesign ? call_force(sink, is_zero, is_negative, sign_if_zero) : call_noforce(sink, is_zero, is_negative, sign_if_zero)
```

<a id="sym-1749973"></a>

## boost::spirit::karma::char_inserter::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 768 · function

```
bool boost::spirit::karma::char_inserter::call(OutputIterator & sink,Char c)
```

AST · строки 768–771

```
770 Возвращает detail::generate_to(sink, c, CharEncoding(), Tag())
```

<a id="sym-1749974"></a>

## boost::spirit::karma::string_inserter::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/numeric_utils.hpp, строка 778 · function

```
bool boost::spirit::karma::string_inserter::call(OutputIterator & sink,String str)
```

AST · строки 778–781

```
780 Возвращает detail::string_generate(sink, str, CharEncoding(), Tag())
```

<a id="sym-1749975"></a>

## boost::spirit::karma::real_inserter::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/real_utils.hpp, строка 45 · function

```
bool boost::spirit::karma::real_inserter::call(OutputIterator & sink,U n,Policies const & p=Policies ())
```

AST · строки 45–56

```
47 Если (traits::test_nan(n))
48   Возвращает p.template nan<CharEncoding, Tag>( sink, n, p.force_sign(n))
51 Иначе
51   Если (traits::test_infinite(n))
52     Возвращает p.template inf<CharEncoding, Tag>( sink, n, p.force_sign(n))
55 Возвращает p.template call<real_inserter>(sink, n, p)
```

<a id="sym-1749976"></a>

## boost::spirit::karma::real_inserter::call_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/detail/real_utils.hpp, строка 69 · function

```
bool boost::spirit::karma::real_inserter::call_n(OutputIterator & sink,U n,Policies const & p)
```

AST · строки 69–199

```
72 Объявляет — bool force_sign = p.force_sign(n);
73 Объявляет — bool sign_val = false;
74 Объявляет — int flags = p.floatfield(n);
75 Если (traits::test_negative(n))
77   Записывает в n значение -n
78   Записывает в sign_val значение true
85 Объявляет — unsigned precision = p.precision(n);
88 Объявляет — using namespace std;
90 Объявляет — bool precexp_offset = false;
91 Объявляет — U dim = 0;
92 Если (0 == (Policies::fmtflags::fixed & flags) && !traits::test_zero(n))
94   Записывает в dim значение log10(n)
95   Если (dim > 0)
96     Обновляет n операцией /= с spirit::traits::pow10<U>(traits::truncate_to_long::call(dim))
97   Иначе
97     Если (n < 1.)
98       Объявляет — long exp = traits::truncate_to_long::call(-dim);
100       Записывает в dim значение static_cast<U>(-exp)
103       Если (exp > std::numeric_limits<U>::max_exponent10)
105         Обновляет n операцией *= с spirit::traits::pow10<U>(std::numeric_limits<U>::max_exponent10)
106         Обновляет n операцией *= с spirit::traits::pow10<U>(exp - std::numeric_limits<U>::max_exponent10)
108       Иначе
109         Обновляет n операцией *= с spirit::traits::pow10<U>(exp)
111       Если (n < 1.)
113         Обновляет n операцией *= с 10.
114         Операция — --dim
115         Записывает в precexp_offset значение true
121 Объявляет — U integer_part;
122 Объявляет — U precexp = spirit::traits::pow10<U>(precision);
123 Объявляет — U fractional_part = modf(n, &integer_part);
125 Если (precexp_offset)
127   Записывает в fractional_part значение floor((fractional_part * precexp + U(0.5)) * U(10.)) / U(10.)
130 Иначе
132   Записывает в fractional_part значение floor(fractional_part * precexp + U(0.5))
135 Если (fractional_part >= precexp)
137   Записывает в fractional_part значение floor(fractional_part - precexp)
138   Обновляет integer_part операцией += с 1
139   Если (integer_part >= 10. && 0 == (Policies::fmtflags::fixed & flags))
141     Обновляет integer_part операцией /= с 10.
142     Операция — ++dim
148 Объявляет — U long_int_part = floor(integer_part);
149 Объявляет — U long_frac_part = fractional_part;
150 Объявляет — unsigned prec = precision;
151 Если (!p.trailing_zeros(n))
153   Объявляет — U frac_part_floor = long_frac_part;
154   Если (0 != long_frac_part)
156     Цикл с условием — while (0 != prec && 0 == traits::remainder<10>::call(long_frac_part))
159       Записывает в long_frac_part значение traits::divide<10>::call(long_frac_part)
160       Операция — --prec
163   Иначе
166     Записывает в prec значение 0
169   Если (precision != prec)
171     Записывает в long_frac_part значение frac_part_floor / spirit::traits::pow10<U>(precision-prec)
177 Если ((force_sign || sign_val) && traits::test_zero(long_int_part) && traits::test_zero(long_frac_part))
181   Записывает в sign_val значение false
182   Записывает в force_sign значение false
186 Объявляет — bool r = p.integer_part(sink, long_int_part, sign_val, force_sign);
189 Записывает в r значение r && p.dot(sink, long_frac_part, precision)
192 Записывает в r значение r && p.fraction_part(sink, long_frac_part, prec, precision)
194 Если (r && 0 == (Policies::fmtflags::fixed & flags))
195   Возвращает p.template exponent<CharEncoding, Tag>(sink, traits::truncate_to_long::call(dim))
198 Возвращает r
```

<a id="sym-1749977"></a>

## boost::spirit::karma::any_int_generator::insert_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/int.hpp, строка 208 · function

```
bool boost::spirit::karma::any_int_generator::insert_int(OutputIterator & sink,Attribute const & attr)
```

AST · строки 208–214

```
210 Возвращает sign_inserter::call(sink, traits::test_zero(attr) , traits::test_negative(attr), force_sign) && int_inserter<Radix, CharEncoding, Tag>::call(sink , traits::get_absolute_value(attr))
```

<a id="sym-1749978"></a>

## boost::spirit::karma::any_int_generator::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/int.hpp, строка 235 · function

```
bool boost::spirit::karma::any_int_generator::generate(OutputIterator & sink,Context & context,Delimiter const & d,Attribute const & attr)
```

AST · строки 235–243

```
238 Если (!traits::has_optional_value(attr))
239   Возвращает false
241 Возвращает insert_int(sink, traits::extract_from<T>(attr, context)) && delimit_out(sink, d)
```

<a id="sym-1749979"></a>

## boost::spirit::karma::any_int_generator::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/int.hpp, строка 249 · function

```
bool boost::spirit::karma::any_int_generator::generate(OutputIterator &,Context &,Delimiter const &,unused_type)
```

AST с фрагментами · строки 249–257

```
255 Вызывает BOOST_SPIRIT_ASSERT_FAIL(OutputIterator, int_not_usable_without_attribute, ())
256 Возвращает false
```

<a id="sym-1749980"></a>

## boost::spirit::karma::any_int_generator::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/int.hpp, строка 260 · function

```
info boost::spirit::karma::any_int_generator::what(Context const &)
```

Возвращает результат info с аргументами "integer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–263

```
262 Возвращает info("integer")
```

<a id="sym-1749981"></a>

## boost::spirit::karma::literal_int_generator::insert_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/int.hpp, строка 279 · function

```
bool boost::spirit::karma::literal_int_generator::insert_int(OutputIterator & sink,Attribute const & attr)
```

AST · строки 279–285

```
281 Возвращает sign_inserter::call(sink, traits::test_zero(attr) , traits::test_negative(attr), force_sign) && int_inserter<Radix, CharEncoding, Tag>::call(sink , traits::get_absolute_value(attr))
```

<a id="sym-1749982"></a>

## boost::spirit::karma::literal_int_generator::literal_int_generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/int.hpp, строка 293 · function

```
boost::spirit::karma::literal_int_generator::literal_int_generator(typename add_const<T>::type n)
```

AST · строки 293–294

```
294 Инициализирует — : n_(n)
294 Пустое тело функции.
```

<a id="sym-1749983"></a>

## boost::spirit::karma::literal_int_generator::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/int.hpp, строка 309 · function

```
bool boost::spirit::karma::literal_int_generator::generate(OutputIterator & sink,Context & context,Delimiter const & d,Attribute const & attr) const
```

AST · строки 309–319

```
312 Операция — typedef typename attribute<Context>::type attribute_type;
313 Если (!traits::has_optional_value(attr) || n_ != traits::extract_from<attribute_type>(attr, context))
316   Возвращает false
318 Возвращает insert_int(sink, n_) && delimit_out(sink, d)
```

<a id="sym-1749984"></a>

## boost::spirit::karma::literal_int_generator::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/int.hpp, строка 324 · function

```
bool boost::spirit::karma::literal_int_generator::generate(OutputIterator & sink,Context &,Delimiter const & d,unused_type) const
```

AST · строки 324–328

```
327 Возвращает insert_int(sink, n_) && delimit_out(sink, d)
```

<a id="sym-1749985"></a>

## boost::spirit::karma::literal_int_generator::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/int.hpp, строка 331 · function

```
info boost::spirit::karma::literal_int_generator::what(Context const &)
```

Возвращает результат info с аргументами "integer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 331–334

```
333 Возвращает info("integer")
```

<a id="sym-1749986"></a>

## boost::spirit::karma::detail::make_int::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/int.hpp, строка 362 · function

```
result_type boost::spirit::karma::detail::make_int::operator ()(unused_type,unused_type) const
```

Возвращает результат result_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 362–365

```
364 Возвращает result_type()
```

<a id="sym-1749987"></a>

## boost::spirit::karma::detail::make_int_direct::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/int.hpp, строка 414 · function

```
result_type boost::spirit::karma::detail::make_int_direct::operator ()(Terminal const & term,unused_type) const
```

AST · строки 414–417

```
416 Возвращает result_type(fusion::at_c<0>(term.args))
```

<a id="sym-1749988"></a>

## boost::spirit::karma::detail::basic_int_literal::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/int.hpp, строка 472 · function

```
result_type boost::spirit::karma::detail::basic_int_literal::operator ()(T_ i,unused_type) const
```

Возвращает результат result_type с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 472–475

```
474 Возвращает result_type(i)
```

<a id="sym-1749989"></a>

## boost::spirit::karma::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/int.hpp, строка 518 · function

```
result_type boost::spirit::karma::make_primitive::operator ()(Terminal const & term,unused_type) const
```

AST · строки 518–521

```
520 Возвращает result_type(fusion::at_c<0>(term.args))
```

<a id="sym-1749990"></a>

## boost::spirit::karma::real_generator::real_generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/real.hpp, строка 56 · function

```
boost::spirit::karma::real_generator::real_generator()
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-1749991"></a>

## boost::spirit::karma::real_generator::real_generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/real.hpp, строка 57 · function

```
boost::spirit::karma::real_generator::real_generator(Policies const & p)
```

AST · строки 57–58

```
58 Инициализирует — : spirit::terminal<tag_type>(p)
58 Пустое тело функции.
```

<a id="sym-1749992"></a>

## boost::spirit::karma::any_real_generator::any_real_generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/real.hpp, строка 179 · function

```
boost::spirit::karma::any_real_generator::any_real_generator(Policies const & policies=Policies ())
```

AST · строки 179–180

```
180 Инициализирует — : p_(policies)
180 Пустое тело функции.
```

<a id="sym-1749993"></a>

## boost::spirit::karma::any_real_generator::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/real.hpp, строка 185 · function

```
bool boost::spirit::karma::any_real_generator::generate(OutputIterator & sink,Context & context,Delimiter const & d,Attribute const & attr) const
```

AST · строки 185–194

```
188 Если (!traits::has_optional_value(attr))
189   Возвращает false
191 Операция — typedef real_inserter<T, Policies, CharEncoding, Tag> inserter_type;
192 Возвращает inserter_type::call(sink, traits::extract_from<T>(attr, context), p_) && karma::delimit_out(sink, d)
```

<a id="sym-1749994"></a>

## boost::spirit::karma::any_real_generator::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/real.hpp, строка 199 · function

```
bool boost::spirit::karma::any_real_generator::generate(OutputIterator &,Context &,Delimiter const &,unused_type)
```

AST с фрагментами · строки 199–208

```
206 Вызывает BOOST_SPIRIT_ASSERT_FAIL(OutputIterator, real_not_usable_without_attribute, ())
207 Возвращает false
```

<a id="sym-1749995"></a>

## boost::spirit::karma::any_real_generator::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/real.hpp, строка 211 · function

```
info boost::spirit::karma::any_real_generator::what(Context const &)
```

Возвращает результат info с аргументами "real". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–214

```
213 Возвращает info("real")
```

<a id="sym-1749996"></a>

## boost::spirit::karma::literal_real_generator::literal_real_generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/real.hpp, строка 237 · function

```
boost::spirit::karma::literal_real_generator::literal_real_generator(typename add_const<T>::type n,Policies const & policies=Policies ())
```

AST · строки 237–239

```
239 Инициализирует — : n_(n), p_(policies)
239 Пустое тело функции.
```

<a id="sym-1749997"></a>

## boost::spirit::karma::literal_real_generator::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/real.hpp, строка 246 · function

```
bool boost::spirit::karma::literal_real_generator::generate(OutputIterator & sink,Context & context,Delimiter const & d,Attribute const & attr) const
```

AST · строки 246–259

```
249 Операция — typedef typename attribute<Context>::type attribute_type;
250 Если (!traits::has_optional_value(attr) || n_ != traits::extract_from<attribute_type>(attr, context))
253   Возвращает false
256 Операция — typedef real_inserter<T, Policies, CharEncoding, Tag> inserter_type;
257 Возвращает inserter_type::call(sink, n_, p_) && karma::delimit_out(sink, d)
```

<a id="sym-1749998"></a>

## boost::spirit::karma::literal_real_generator::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/real.hpp, строка 264 · function

```
bool boost::spirit::karma::literal_real_generator::generate(OutputIterator & sink,Context &,Delimiter const & d,unused_type) const
```

AST · строки 264–270

```
267 Операция — typedef real_inserter<T, Policies, CharEncoding, Tag> inserter_type;
268 Возвращает inserter_type::call(sink, n_, p_) && karma::delimit_out(sink, d)
```

<a id="sym-1749999"></a>

## boost::spirit::karma::literal_real_generator::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/real.hpp, строка 273 · function

```
info boost::spirit::karma::literal_real_generator::what(Context const &)
```

Возвращает результат info с аргументами "real". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–276

```
275 Возвращает info("real")
```

<a id="sym-1750000"></a>

## boost::spirit::karma::detail::make_real::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/real.hpp, строка 304 · function

```
result_type boost::spirit::karma::detail::make_real::operator ()(Terminal const & term,unused_type) const
```

AST · строки 304–309

```
306 Операция — typedef tag::stateful_tag<Policies, tag::double_, T> tag_type;
307 Объявляет — using spirit::detail::get_stateful_data;
308 Возвращает result_type(get_stateful_data<tag_type>::call(term))
```

