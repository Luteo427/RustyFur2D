# Записи 1703001–1704000

[По модулям](README.md) · [Предыдущий том](symbols-1703.md) · [Следующий том](symbols-1705.md)

<a id="sym-1703001"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 719 · function

```
void boost::multiprecision::backends::eval_add(mpfi_float_backend<D1> & result,const mpfi_float_backend<D2> & o)
```

AST · строки 719–722

```
721 Вызывает mpfi_add(result.data(), result.data(), o.data())
```

<a id="sym-1703002"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 724 · function

```
void boost::multiprecision::backends::eval_subtract(mpfi_float_backend<D1> & result,const mpfi_float_backend<D2> & o)
```

AST · строки 724–727

```
726 Вызывает mpfi_sub(result.data(), result.data(), o.data())
```

<a id="sym-1703003"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 729 · function

```
void boost::multiprecision::backends::eval_multiply(mpfi_float_backend<D1> & result,const mpfi_float_backend<D2> & o)
```

AST · строки 729–735

```
731 Если ((void*)&result == (void*)&o)
732   Вызывает mpfi_sqr(result.data(), o.data())
733 Иначе
734   Вызывает mpfi_mul(result.data(), result.data(), o.data())
```

<a id="sym-1703004"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 737 · function

```
void boost::multiprecision::backends::eval_divide(mpfi_float_backend<D1> & result,const mpfi_float_backend<D2> & o)
```

AST · строки 737–740

```
739 Вызывает mpfi_div(result.data(), result.data(), o.data())
```

<a id="sym-1703005"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 742 · function

```
void boost::multiprecision::backends::eval_add(mpfi_float_backend<digits10> & result,unsigned long i)
```

AST · строки 742–745

```
744 Вызывает mpfi_add_ui(result.data(), result.data(), i)
```

<a id="sym-1703006"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 747 · function

```
void boost::multiprecision::backends::eval_subtract(mpfi_float_backend<digits10> & result,unsigned long i)
```

AST · строки 747–750

```
749 Вызывает mpfi_sub_ui(result.data(), result.data(), i)
```

<a id="sym-1703007"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 752 · function

```
void boost::multiprecision::backends::eval_multiply(mpfi_float_backend<digits10> & result,unsigned long i)
```

AST · строки 752–755

```
754 Вызывает mpfi_mul_ui(result.data(), result.data(), i)
```

<a id="sym-1703008"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 757 · function

```
void boost::multiprecision::backends::eval_divide(mpfi_float_backend<digits10> & result,unsigned long i)
```

AST · строки 757–760

```
759 Вызывает mpfi_div_ui(result.data(), result.data(), i)
```

<a id="sym-1703009"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 762 · function

```
void boost::multiprecision::backends::eval_add(mpfi_float_backend<digits10> & result,long i)
```

AST · строки 762–768

```
764 Если (i > 0)
765   Вызывает mpfi_add_ui(result.data(), result.data(), i)
766 Иначе
767   Вызывает mpfi_sub_ui(result.data(), result.data(), boost::multiprecision::detail::unsigned_abs(i))
```

<a id="sym-1703010"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 770 · function

```
void boost::multiprecision::backends::eval_subtract(mpfi_float_backend<digits10> & result,long i)
```

AST · строки 770–776

```
772 Если (i > 0)
773   Вызывает mpfi_sub_ui(result.data(), result.data(), i)
774 Иначе
775   Вызывает mpfi_add_ui(result.data(), result.data(), boost::multiprecision::detail::unsigned_abs(i))
```

<a id="sym-1703011"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 778 · function

```
void boost::multiprecision::backends::eval_multiply(mpfi_float_backend<digits10> & result,long i)
```

AST · строки 778–783

```
780 Вызывает mpfi_mul_ui(result.data(), result.data(), boost::multiprecision::detail::unsigned_abs(i))
781 Если (i < 0)
782   Вызывает mpfi_neg(result.data(), result.data())
```

<a id="sym-1703012"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 785 · function

```
void boost::multiprecision::backends::eval_divide(mpfi_float_backend<digits10> & result,long i)
```

AST · строки 785–790

```
787 Вызывает mpfi_div_ui(result.data(), result.data(), boost::multiprecision::detail::unsigned_abs(i))
788 Если (i < 0)
789   Вызывает mpfi_neg(result.data(), result.data())
```

<a id="sym-1703013"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 795 · function

```
void boost::multiprecision::backends::eval_add(mpfi_float_backend<D1> & a,const mpfi_float_backend<D2> & x,const mpfi_float_backend<D3> & y)
```

AST · строки 795–798

```
797 Вызывает mpfi_add(a.data(), x.data(), y.data())
```

<a id="sym-1703014"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 800 · function

```
void boost::multiprecision::backends::eval_add(mpfi_float_backend<D1> & a,const mpfi_float_backend<D2> & x,unsigned long y)
```

AST · строки 800–803

```
802 Вызывает mpfi_add_ui(a.data(), x.data(), y)
```

<a id="sym-1703015"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 805 · function

```
void boost::multiprecision::backends::eval_add(mpfi_float_backend<D1> & a,const mpfi_float_backend<D2> & x,long y)
```

AST · строки 805–811

```
807 Если (y < 0)
808   Вызывает mpfi_sub_ui(a.data(), x.data(), boost::multiprecision::detail::unsigned_abs(y))
809 Иначе
810   Вызывает mpfi_add_ui(a.data(), x.data(), y)
```

<a id="sym-1703016"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 813 · function

```
void boost::multiprecision::backends::eval_add(mpfi_float_backend<D1> & a,unsigned long x,const mpfi_float_backend<D2> & y)
```

AST · строки 813–816

```
815 Вызывает mpfi_add_ui(a.data(), y.data(), x)
```

<a id="sym-1703017"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 818 · function

```
void boost::multiprecision::backends::eval_add(mpfi_float_backend<D1> & a,long x,const mpfi_float_backend<D2> & y)
```

AST · строки 818–827

```
820 Если (x < 0)
822   Вызывает mpfi_ui_sub(a.data(), boost::multiprecision::detail::unsigned_abs(x), y.data())
823   Вызывает mpfi_neg(a.data(), a.data())
825 Иначе
826   Вызывает mpfi_add_ui(a.data(), y.data(), x)
```

<a id="sym-1703018"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 829 · function

```
void boost::multiprecision::backends::eval_subtract(mpfi_float_backend<D1> & a,const mpfi_float_backend<D2> & x,const mpfi_float_backend<D3> & y)
```

AST · строки 829–832

```
831 Вызывает mpfi_sub(a.data(), x.data(), y.data())
```

<a id="sym-1703019"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 834 · function

```
void boost::multiprecision::backends::eval_subtract(mpfi_float_backend<D1> & a,const mpfi_float_backend<D2> & x,unsigned long y)
```

AST · строки 834–837

```
836 Вызывает mpfi_sub_ui(a.data(), x.data(), y)
```

<a id="sym-1703020"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 839 · function

```
void boost::multiprecision::backends::eval_subtract(mpfi_float_backend<D1> & a,const mpfi_float_backend<D2> & x,long y)
```

AST · строки 839–845

```
841 Если (y < 0)
842   Вызывает mpfi_add_ui(a.data(), x.data(), boost::multiprecision::detail::unsigned_abs(y))
843 Иначе
844   Вызывает mpfi_sub_ui(a.data(), x.data(), y)
```

<a id="sym-1703021"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 847 · function

```
void boost::multiprecision::backends::eval_subtract(mpfi_float_backend<D1> & a,unsigned long x,const mpfi_float_backend<D2> & y)
```

AST · строки 847–850

```
849 Вызывает mpfi_ui_sub(a.data(), x, y.data())
```

<a id="sym-1703022"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 852 · function

```
void boost::multiprecision::backends::eval_subtract(mpfi_float_backend<D1> & a,long x,const mpfi_float_backend<D2> & y)
```

AST · строки 852–861

```
854 Если (x < 0)
856   Вызывает mpfi_add_ui(a.data(), y.data(), boost::multiprecision::detail::unsigned_abs(x))
857   Вызывает mpfi_neg(a.data(), a.data())
859 Иначе
860   Вызывает mpfi_ui_sub(a.data(), x, y.data())
```

<a id="sym-1703023"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 864 · function

```
void boost::multiprecision::backends::eval_multiply(mpfi_float_backend<D1> & a,const mpfi_float_backend<D2> & x,const mpfi_float_backend<D3> & y)
```

AST · строки 864–870

```
866 Если ((void*)&x == (void*)&y)
867   Вызывает mpfi_sqr(a.data(), x.data())
868 Иначе
869   Вызывает mpfi_mul(a.data(), x.data(), y.data())
```

<a id="sym-1703024"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 872 · function

```
void boost::multiprecision::backends::eval_multiply(mpfi_float_backend<D1> & a,const mpfi_float_backend<D2> & x,unsigned long y)
```

AST · строки 872–875

```
874 Вызывает mpfi_mul_ui(a.data(), x.data(), y)
```

<a id="sym-1703025"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 877 · function

```
void boost::multiprecision::backends::eval_multiply(mpfi_float_backend<D1> & a,const mpfi_float_backend<D2> & x,long y)
```

AST · строки 877–886

```
879 Если (y < 0)
881   Вызывает mpfi_mul_ui(a.data(), x.data(), boost::multiprecision::detail::unsigned_abs(y))
882   Вызывает a.negate()
884 Иначе
885   Вызывает mpfi_mul_ui(a.data(), x.data(), y)
```

<a id="sym-1703026"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 888 · function

```
void boost::multiprecision::backends::eval_multiply(mpfi_float_backend<D1> & a,unsigned long x,const mpfi_float_backend<D2> & y)
```

AST · строки 888–891

```
890 Вызывает mpfi_mul_ui(a.data(), y.data(), x)
```

<a id="sym-1703027"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 893 · function

```
void boost::multiprecision::backends::eval_multiply(mpfi_float_backend<D1> & a,long x,const mpfi_float_backend<D2> & y)
```

AST · строки 893–902

```
895 Если (x < 0)
897   Вызывает mpfi_mul_ui(a.data(), y.data(), boost::multiprecision::detail::unsigned_abs(x))
898   Вызывает mpfi_neg(a.data(), a.data())
900 Иначе
901   Вызывает mpfi_mul_ui(a.data(), y.data(), x)
```

<a id="sym-1703028"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 905 · function

```
void boost::multiprecision::backends::eval_divide(mpfi_float_backend<D1> & a,const mpfi_float_backend<D2> & x,const mpfi_float_backend<D3> & y)
```

AST · строки 905–908

```
907 Вызывает mpfi_div(a.data(), x.data(), y.data())
```

<a id="sym-1703029"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 910 · function

```
void boost::multiprecision::backends::eval_divide(mpfi_float_backend<D1> & a,const mpfi_float_backend<D2> & x,unsigned long y)
```

AST · строки 910–913

```
912 Вызывает mpfi_div_ui(a.data(), x.data(), y)
```

<a id="sym-1703030"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 915 · function

```
void boost::multiprecision::backends::eval_divide(mpfi_float_backend<D1> & a,const mpfi_float_backend<D2> & x,long y)
```

AST · строки 915–924

```
917 Если (y < 0)
919   Вызывает mpfi_div_ui(a.data(), x.data(), boost::multiprecision::detail::unsigned_abs(y))
920   Вызывает a.negate()
922 Иначе
923   Вызывает mpfi_div_ui(a.data(), x.data(), y)
```

<a id="sym-1703031"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 926 · function

```
void boost::multiprecision::backends::eval_divide(mpfi_float_backend<D1> & a,unsigned long x,const mpfi_float_backend<D2> & y)
```

AST · строки 926–929

```
928 Вызывает mpfi_ui_div(a.data(), x, y.data())
```

<a id="sym-1703032"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 931 · function

```
void boost::multiprecision::backends::eval_divide(mpfi_float_backend<D1> & a,long x,const mpfi_float_backend<D2> & y)
```

AST · строки 931–940

```
933 Если (x < 0)
935   Вызывает mpfi_ui_div(a.data(), boost::multiprecision::detail::unsigned_abs(x), y.data())
936   Вызывает mpfi_neg(a.data(), a.data())
938 Иначе
939   Вызывает mpfi_ui_div(a.data(), x, y.data())
```

<a id="sym-1703033"></a>

## boost::multiprecision::backends::eval_is_zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 943 · function

```
bool boost::multiprecision::backends::eval_is_zero(const mpfi_float_backend<digits10> & val)
```

AST · строки 943–946

```
945 Возвращает 0 != mpfi_is_zero(val.data())
```

<a id="sym-1703034"></a>

## boost::multiprecision::backends::eval_get_sign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 948 · function

```
int boost::multiprecision::backends::eval_get_sign(const mpfi_float_backend<digits10> & val)
```

AST · строки 948–951

```
950 Возвращает detail::mpfi_sgn(val.data())
```

<a id="sym-1703035"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 954 · function

```
void boost::multiprecision::backends::eval_convert_to(unsigned long * result,const mpfi_float_backend<digits10> & val)
```

AST · строки 954–959

```
956 Объявляет — mpfr_float_backend<digits10> t;
957 Вызывает mpfi_mid(t.data(), val.data())
958 Вызывает eval_convert_to(result, t)
```

<a id="sym-1703036"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 961 · function

```
void boost::multiprecision::backends::eval_convert_to(long * result,const mpfi_float_backend<digits10> & val)
```

AST · строки 961–966

```
963 Объявляет — mpfr_float_backend<digits10> t;
964 Вызывает mpfi_mid(t.data(), val.data())
965 Вызывает eval_convert_to(result, t)
```

<a id="sym-1703037"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 969 · function

```
void boost::multiprecision::backends::eval_convert_to(unsigned long long * result,const mpfi_float_backend<digits10> & val)
```

AST · строки 969–974

```
971 Объявляет — mpfr_float_backend<digits10> t;
972 Вызывает mpfi_mid(t.data(), val.data())
973 Вызывает eval_convert_to(result, t)
```

<a id="sym-1703038"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 976 · function

```
void boost::multiprecision::backends::eval_convert_to(long long * result,const mpfi_float_backend<digits10> & val)
```

AST · строки 976–981

```
978 Объявляет — mpfr_float_backend<digits10> t;
979 Вызывает mpfi_mid(t.data(), val.data())
980 Вызывает eval_convert_to(result, t)
```

<a id="sym-1703039"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 985 · function

```
void boost::multiprecision::backends::eval_convert_to(uint128_type * result,const mpfi_float_backend<digits10> & val)
```

AST · строки 985–990

```
987 Объявляет — mpfr_float_backend<digits10> t;
988 Вызывает mpfi_mid(t.data(), val.data())
989 Вызывает eval_convert_to(result, t)
```

<a id="sym-1703040"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 992 · function

```
void boost::multiprecision::backends::eval_convert_to(int128_type * result,const mpfi_float_backend<digits10> & val)
```

AST · строки 992–997

```
994 Объявляет — mpfr_float_backend<digits10> t;
995 Вызывает mpfi_mid(t.data(), val.data())
996 Вызывает eval_convert_to(result, t)
```

<a id="sym-1703041"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1000 · function

```
void boost::multiprecision::backends::eval_convert_to(double * result,const mpfi_float_backend<digits10> & val)
```

AST · строки 1000–1003

```
1002 Записывает в *result значение mpfi_get_d(val.data())
```

<a id="sym-1703042"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1005 · function

```
void boost::multiprecision::backends::eval_convert_to(long double * result,const mpfi_float_backend<digits10> & val)
```

AST · строки 1005–1010

```
1007 Объявляет — mpfr_float_backend<digits10> t;
1008 Вызывает mpfi_mid(t.data(), val.data())
1009 Вызывает eval_convert_to(result, t)
```

<a id="sym-1703043"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1013 · function

```
void boost::multiprecision::backends::eval_convert_to(float128_type * result,const mpfi_float_backend<digits10> & val)
```

AST · строки 1013–1018

```
1015 Объявляет — mpfr_float_backend<digits10> t;
1016 Вызывает mpfi_mid(t.data(), val.data())
1017 Вызывает eval_convert_to(result, t)
```

<a id="sym-1703044"></a>

## boost::multiprecision::backends::assign_components_set_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1021 · function

```
void boost::multiprecision::backends::assign_components_set_precision(mpfi_float_backend<0> & result,const mpfr_float_backend<0,AllocationType> & a,const mpfr_float_backend<0,AllocationType> & b)
```

AST · строки 1021–1028

```
1023 Если (result.thread_default_variable_precision_options() >= variable_precision_options::preserve_component_precision)
1025   Объявляет — unsigned long prec = (std::max)(mpfr_get_prec(a.data()), mpfr_get_prec(b.data()));
1026   Вызывает mpfi_set_prec(result.data(), prec)
```

<a id="sym-1703045"></a>

## boost::multiprecision::backends::assign_components_set_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1030 · function

```
void boost::multiprecision::backends::assign_components_set_precision(mpfi_float_backend<0> & result,const mpfr_float_backend<D2,AllocationType> & a,const mpfr_float_backend<D2,AllocationType> & b)
```

AST · строки 1030–1037

```
1032 Если (result.thread_default_variable_precision_options() >= variable_precision_options::preserve_related_precision)
1034   Объявляет — unsigned long prec = (std::max)(mpfr_get_prec(a.data()), mpfr_get_prec(b.data()));
1035   Вызывает mpfi_set_prec(result.data(), prec)
```

<a id="sym-1703046"></a>

## boost::multiprecision::backends::assign_components_set_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1039 · function

```
void boost::multiprecision::backends::assign_components_set_precision(mpfi_float_backend<D1> &,const mpfr_float_backend<D2,AllocationType> &,const mpfr_float_backend<D2,AllocationType> &)
```

AST · строки 1039–1041

```
1040 Пустое тело функции.
```

<a id="sym-1703047"></a>

## boost::multiprecision::backends::assign_components

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1045 · function

```
void boost::multiprecision::backends::assign_components(mpfi_float_backend<D1> & result,const mpfr_float_backend<D2,AllocationType> & a,const mpfr_float_backend<D2,AllocationType> & b)
```

AST · строки 1045–1070

```
1051 Вызывает assign_components_set_precision(result, a, b)
1053 Объявляет — using default_ops::eval_fpclassify;
1054 Если (eval_fpclassify(a) == static_cast<int>(FP_NAN))
1056   Вызывает mpfi_set_fr(result.data(), a.data())
1058 Иначе
1058   Если (eval_fpclassify(b) == static_cast<int>(FP_NAN))
1060     Вызывает mpfi_set_fr(result.data(), b.data())
1062   Иначе
1064     Если (a.compare(b) > 0)
1066       Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error("Attempt to create interval with invalid range (start is greater than end)."))
1068     Вызывает mpfi_interv_fr(result.data(), a.data(), b.data())
```

<a id="sym-1703048"></a>

## boost::multiprecision::backends::assign_components

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1074 · function

```
boost::multiprecision::backends::assign_components(mpfi_float_backend<Digits10> & result,const V & a,const V & b)
```

AST · строки 1074–1078

```
1076 Объявляет — number<mpfr_float_backend<Digits10, allocate_dynamic>, et_on> x(a), y(b);
1077 Вызывает assign_components(result, x.backend(), y.backend())
```

<a id="sym-1703049"></a>

## boost::multiprecision::backends::eval_sqrt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1084 · function

```
void boost::multiprecision::backends::eval_sqrt(mpfi_float_backend<Digits10> & result,const mpfi_float_backend<Digits10> & val)
```

AST · строки 1084–1087

```
1086 Вызывает mpfi_sqrt(result.data(), val.data())
```

<a id="sym-1703050"></a>

## boost::multiprecision::backends::eval_abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1090 · function

```
void boost::multiprecision::backends::eval_abs(mpfi_float_backend<Digits10> & result,const mpfi_float_backend<Digits10> & val)
```

AST · строки 1090–1093

```
1092 Вызывает mpfi_abs(result.data(), val.data())
```

<a id="sym-1703051"></a>

## boost::multiprecision::backends::eval_fabs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1096 · function

```
void boost::multiprecision::backends::eval_fabs(mpfi_float_backend<Digits10> & result,const mpfi_float_backend<Digits10> & val)
```

AST · строки 1096–1099

```
1098 Вызывает mpfi_abs(result.data(), val.data())
```

<a id="sym-1703052"></a>

## boost::multiprecision::backends::eval_ceil

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1101 · function

```
void boost::multiprecision::backends::eval_ceil(mpfi_float_backend<Digits10> & result,const mpfi_float_backend<Digits10> & val)
```

AST · строки 1101–1113

```
1103 Объявляет — mpfr_float_backend<Digits10> a, b;
1104 Вызывает mpfr_set(a.data(), val.left_data(), GMP_RNDN)
1105 Вызывает mpfr_set(b.data(), val.right_data(), GMP_RNDN)
1106 Вызывает eval_ceil(a, a)
1107 Вызывает eval_ceil(b, b)
1108 Если (a.compare(b) != 0)
1110   Вызывает BOOST_MP_THROW_EXCEPTION(interval_error("Attempt to take the ceil of a value that straddles an integer boundary."))
1112 Вызывает mpfi_set_fr(result.data(), a.data())
```

<a id="sym-1703053"></a>

## boost::multiprecision::backends::eval_floor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1115 · function

```
void boost::multiprecision::backends::eval_floor(mpfi_float_backend<Digits10> & result,const mpfi_float_backend<Digits10> & val)
```

AST · строки 1115–1127

```
1117 Объявляет — mpfr_float_backend<Digits10> a, b;
1118 Вызывает mpfr_set(a.data(), val.left_data(), GMP_RNDN)
1119 Вызывает mpfr_set(b.data(), val.right_data(), GMP_RNDN)
1120 Вызывает eval_floor(a, a)
1121 Вызывает eval_floor(b, b)
1122 Если (a.compare(b) != 0)
1124   Вызывает BOOST_MP_THROW_EXCEPTION(interval_error("Attempt to take the floor of a value that straddles an integer boundary."))
1126 Вызывает mpfi_set_fr(result.data(), a.data())
```

<a id="sym-1703054"></a>

## boost::multiprecision::backends::eval_ldexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1129 · function

```
void boost::multiprecision::backends::eval_ldexp(mpfi_float_backend<Digits10> & result,const mpfi_float_backend<Digits10> & val,long e)
```

AST · строки 1129–1137

```
1131 Если (e > 0)
1132   Вызывает mpfi_mul_2exp(result.data(), val.data(), e)
1133 Иначе
1133   Если (e < 0)
1134     Вызывает mpfi_div_2exp(result.data(), val.data(), -e)
1135   Иначе
1136     Записывает в result значение val
```

<a id="sym-1703055"></a>

## boost::multiprecision::backends::eval_frexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1139 · function

```
void boost::multiprecision::backends::eval_frexp(mpfi_float_backend<Digits10> & result,const mpfi_float_backend<Digits10> & val,int * e)
```

AST · строки 1139–1145

```
1141 Объявляет — mpfr_float_backend<Digits10> t, rt;
1142 Вызывает mpfi_mid(t.data(), val.data())
1143 Вызывает eval_frexp(rt, t, e)
1144 Вызывает eval_ldexp(result, val, -*e)
```

<a id="sym-1703056"></a>

## boost::multiprecision::backends::eval_frexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1147 · function

```
void boost::multiprecision::backends::eval_frexp(mpfi_float_backend<Digits10> & result,const mpfi_float_backend<Digits10> & val,long * e)
```

AST · строки 1147–1153

```
1149 Объявляет — mpfr_float_backend<Digits10> t, rt;
1150 Вызывает mpfi_mid(t.data(), val.data())
1151 Вызывает eval_frexp(rt, t, e)
1152 Вызывает eval_ldexp(result, val, -*e)
```

<a id="sym-1703057"></a>

## boost::multiprecision::backends::eval_fpclassify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1156 · function

```
int boost::multiprecision::backends::eval_fpclassify(const mpfi_float_backend<Digits10> & val)
```

AST · строки 1156–1159

```
1158 Возвращает mpfi_inf_p(val.data()) ? FP_INFINITE : mpfi_nan_p(val.data()) ? FP_NAN : mpfi_is_zero(val.data()) ? FP_ZERO : FP_NORMAL
```

<a id="sym-1703058"></a>

## boost::multiprecision::backends::eval_pow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1162 · function

```
void boost::multiprecision::backends::eval_pow(mpfi_float_backend<Digits10> & result,const mpfi_float_backend<Digits10> & b,const mpfi_float_backend<Digits10> & e)
```

AST с фрагментами · строки 1162–1220

```
1164 Операция — using ui_type = typename boost::multiprecision::detail::canonical<unsigned, mpfi_float_backend<Digits10> >::type;
1165 Объявляет — using default_ops::eval_get_sign;
1166 Объявляет — int s = eval_get_sign(b);
1167 Если (s == 0)
1169   Если (eval_get_sign(e) == 0)
1171     Записывает в result значение ui_type(1)
1173   Иначе
1175     Записывает в result значение ui_type(0)
1177   Завершает вызов без значения
1179 Если (s < 0)
1181   Если (eval_get_sign(e) < 0)
1183     Объявляет — mpfi_float_backend<Digits10> t1, t2;
1184     Записывает в t1 значение e
1185     Вызывает t1.negate()
1186     Вызывает eval_pow(t2, b, t1)
1187     Записывает в t1 значение ui_type(1)
1188     Вызывает eval_divide(result, t1, t2)
1189     Завершает вызов без значения
1191   Объявляет — typename boost::multiprecision::detail::canonical<std::uintmax_t, mpfi_float_backend<Digits10> >::type an;
1192   Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
1193     Защищённый блок — try
1195       Операция — #endif
1196       Объявляет — using default_ops::eval_convert_to;
1197       Вызывает eval_convert_to(&an, e)
1198       Если (e.compare(an) == 0)
1200         Объявляет — mpfi_float_backend<Digits10> pb(b);
1201         Вызывает pb.negate()
1202         Вызывает eval_pow(result, pb, e)
1203         Если (an & 1u)
1204           Вызывает result.negate()
1205         Завершает вызов без значения
1207       Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
1209       Обработчик исключения — catch (const std::exception&)
1214   Записывает в result значение std::numeric_limits<number<mpfi_float_backend<Digits10>, et_on> >::quiet_NaN().backend()
1215   Завершает вызов без значения
1217 Вызывает mpfi_log(result.data(), b.data())
1218 Вызывает mpfi_mul(result.data(), result.data(), e.data())
1219 Вызывает mpfi_exp(result.data(), result.data())
```

<a id="sym-1703059"></a>

## boost::multiprecision::backends::eval_exp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1223 · function

```
void boost::multiprecision::backends::eval_exp(mpfi_float_backend<Digits10> & result,const mpfi_float_backend<Digits10> & arg)
```

AST · строки 1223–1226

```
1225 Вызывает mpfi_exp(result.data(), arg.data())
```

<a id="sym-1703060"></a>

## boost::multiprecision::backends::eval_exp2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1229 · function

```
void boost::multiprecision::backends::eval_exp2(mpfi_float_backend<Digits10> & result,const mpfi_float_backend<Digits10> & arg)
```

AST · строки 1229–1232

```
1231 Вызывает mpfi_exp2(result.data(), arg.data())
```

<a id="sym-1703061"></a>

## boost::multiprecision::backends::eval_log

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1235 · function

```
void boost::multiprecision::backends::eval_log(mpfi_float_backend<Digits10> & result,const mpfi_float_backend<Digits10> & arg)
```

AST · строки 1235–1238

```
1237 Вызывает mpfi_log(result.data(), arg.data())
```

<a id="sym-1703062"></a>

## boost::multiprecision::backends::eval_log10

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1241 · function

```
void boost::multiprecision::backends::eval_log10(mpfi_float_backend<Digits10> & result,const mpfi_float_backend<Digits10> & arg)
```

AST · строки 1241–1244

```
1243 Вызывает mpfi_log10(result.data(), arg.data())
```

<a id="sym-1703063"></a>

## boost::multiprecision::backends::eval_sin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1247 · function

```
void boost::multiprecision::backends::eval_sin(mpfi_float_backend<Digits10> & result,const mpfi_float_backend<Digits10> & arg)
```

AST · строки 1247–1250

```
1249 Вызывает mpfi_sin(result.data(), arg.data())
```

<a id="sym-1703064"></a>

## boost::multiprecision::backends::eval_cos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1253 · function

```
void boost::multiprecision::backends::eval_cos(mpfi_float_backend<Digits10> & result,const mpfi_float_backend<Digits10> & arg)
```

AST · строки 1253–1256

```
1255 Вызывает mpfi_cos(result.data(), arg.data())
```

<a id="sym-1703065"></a>

## boost::multiprecision::backends::eval_tan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1259 · function

```
void boost::multiprecision::backends::eval_tan(mpfi_float_backend<Digits10> & result,const mpfi_float_backend<Digits10> & arg)
```

AST · строки 1259–1262

```
1261 Вызывает mpfi_tan(result.data(), arg.data())
```

<a id="sym-1703066"></a>

## boost::multiprecision::backends::eval_asin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1265 · function

```
void boost::multiprecision::backends::eval_asin(mpfi_float_backend<Digits10> & result,const mpfi_float_backend<Digits10> & arg)
```

AST · строки 1265–1268

```
1267 Вызывает mpfi_asin(result.data(), arg.data())
```

<a id="sym-1703067"></a>

## boost::multiprecision::backends::eval_acos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1271 · function

```
void boost::multiprecision::backends::eval_acos(mpfi_float_backend<Digits10> & result,const mpfi_float_backend<Digits10> & arg)
```

AST · строки 1271–1274

```
1273 Вызывает mpfi_acos(result.data(), arg.data())
```

<a id="sym-1703068"></a>

## boost::multiprecision::backends::eval_atan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1277 · function

```
void boost::multiprecision::backends::eval_atan(mpfi_float_backend<Digits10> & result,const mpfi_float_backend<Digits10> & arg)
```

AST · строки 1277–1280

```
1279 Вызывает mpfi_atan(result.data(), arg.data())
```

<a id="sym-1703069"></a>

## boost::multiprecision::backends::eval_atan2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1283 · function

```
void boost::multiprecision::backends::eval_atan2(mpfi_float_backend<Digits10> & result,const mpfi_float_backend<Digits10> & arg1,const mpfi_float_backend<Digits10> & arg2)
```

AST · строки 1283–1286

```
1285 Вызывает mpfi_atan2(result.data(), arg1.data(), arg2.data())
```

<a id="sym-1703070"></a>

## boost::multiprecision::backends::eval_sinh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1289 · function

```
void boost::multiprecision::backends::eval_sinh(mpfi_float_backend<Digits10> & result,const mpfi_float_backend<Digits10> & arg)
```

AST · строки 1289–1292

```
1291 Вызывает mpfi_sinh(result.data(), arg.data())
```

<a id="sym-1703071"></a>

## boost::multiprecision::backends::eval_cosh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1295 · function

```
void boost::multiprecision::backends::eval_cosh(mpfi_float_backend<Digits10> & result,const mpfi_float_backend<Digits10> & arg)
```

AST · строки 1295–1298

```
1297 Вызывает mpfi_cosh(result.data(), arg.data())
```

<a id="sym-1703072"></a>

## boost::multiprecision::backends::eval_tanh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1301 · function

```
void boost::multiprecision::backends::eval_tanh(mpfi_float_backend<Digits10> & result,const mpfi_float_backend<Digits10> & arg)
```

AST · строки 1301–1304

```
1303 Вызывает mpfi_tanh(result.data(), arg.data())
```

<a id="sym-1703073"></a>

## boost::multiprecision::backends::eval_log2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1307 · function

```
void boost::multiprecision::backends::eval_log2(mpfi_float_backend<Digits10> & result,const mpfi_float_backend<Digits10> & arg)
```

AST · строки 1307–1310

```
1309 Вызывает mpfi_log2(result.data(), arg.data())
```

<a id="sym-1703074"></a>

## boost::multiprecision::backends::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1313 · function

```
std::size_t boost::multiprecision::backends::hash_value(const mpfi_float_backend<Digits10> & val)
```

AST · строки 1313–1330

```
1315 Объявляет — std::size_t result = 0;
1316 Объявляет — std::size_t len = val.left_data()[0]._mpfr_prec / mp_bits_per_limb;
1317 Если (val.left_data()[0]._mpfr_prec % mp_bits_per_limb)
1318   Операция — ++len
1319 Цикл — for (std::size_t i = 0; i < len; ++i)
1320   Вызывает boost::multiprecision::detail::hash_combine(result, val.left_data()[0]._mpfr_d[i])
1321 Вызывает boost::multiprecision::detail::hash_combine(result, val.left_data()[0]._mpfr_exp, val.left_data()[0]._mpfr_sign)
1323 Записывает в len значение val.right_data()[0]._mpfr_prec / mp_bits_per_limb
1324 Если (val.right_data()[0]._mpfr_prec % mp_bits_per_limb)
1325   Операция — ++len
1326 Цикл — for (std::size_t i = 0; i < len; ++i)
1327   Вызывает boost::multiprecision::detail::hash_combine(result, val.right_data()[0]._mpfr_d[i])
1328 Вызывает boost::multiprecision::detail::hash_combine(result, val.right_data()[0]._mpfr_exp, val.right_data()[0]._mpfr_sign)
1329 Возвращает result
```

<a id="sym-1703075"></a>

## boost::multiprecision::backends::generic_interconvert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1333 · function

```
void boost::multiprecision::backends::generic_interconvert(To & to,const mpfi_float_backend<D> & from,const std::integral_constant<int,number_kind_integer> & to_type,const std::integral_constant<int,number_kind_floating_point> & from_type)
```

AST · строки 1333–1340

```
1335 Объявляет — using boost::multiprecision::detail::generic_interconvert;
1336 Объявляет — boost::multiprecision::detail::scoped_precision_options<number<mpfr_float_backend<D>>> scoped(from);
1337 Объявляет — mpfr_float_backend<D> t;
1338 Вызывает mpfi_mid(t.data(), from.data())
1339 Вызывает generic_interconvert(to, t, to_type, from_type)
```

<a id="sym-1703076"></a>

## boost::multiprecision::backends::generic_interconvert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1343 · function

```
void boost::multiprecision::backends::generic_interconvert(To & to,const mpfi_float_backend<D> & from,const std::integral_constant<int,number_kind_rational> & to_type,const std::integral_constant<int,number_kind_floating_point> & from_type)
```

AST · строки 1343–1350

```
1345 Объявляет — using boost::multiprecision::detail::generic_interconvert;
1346 Объявляет — boost::multiprecision::detail::scoped_precision_options<number<mpfr_float_backend<D>>> scoped(from);
1347 Объявляет — mpfr_float_backend<D> t;
1348 Вызывает mpfi_mid(t.data(), from.data())
1349 Вызывает generic_interconvert(to, t, to_type, from_type)
```

<a id="sym-1703077"></a>

## boost::multiprecision::backends::generic_interconvert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1353 · function

```
void boost::multiprecision::backends::generic_interconvert(To & to,const mpfi_float_backend<D> & from,const std::integral_constant<int,number_kind_floating_point> & to_type,const std::integral_constant<int,number_kind_floating_point> & from_type)
```

AST · строки 1353–1360

```
1355 Объявляет — using boost::multiprecision::detail::generic_interconvert;
1356 Объявляет — boost::multiprecision::detail::scoped_precision_options<number<mpfr_float_backend<D>>> scoped(from);
1357 Объявляет — mpfr_float_backend<D> t;
1358 Вызывает mpfi_mid(t.data(), from.data())
1359 Вызывает generic_interconvert(to, t, to_type, from_type)
```

<a id="sym-1703078"></a>

## boost::multiprecision::lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1375 · function

```
number<mpfr_float_backend<Digits10>,ExpressionTemplates> boost::multiprecision::lower(const number<mpfi_float_backend<Digits10>,ExpressionTemplates> & val)
```

AST · строки 1375–1381

```
1377 Объявляет — boost::multiprecision::detail::scoped_precision_options<number<mpfr_float_backend<Digits10>, ExpressionTemplates> > precision_guard(val);
1378 Объявляет — number<mpfr_float_backend<Digits10> > result;
1379 Вызывает mpfr_set(result.backend().data(), val.backend().left_data(), GMP_RNDN)
1380 Возвращает result
```

<a id="sym-1703079"></a>

## boost::multiprecision::upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1384 · function

```
number<mpfr_float_backend<Digits10>,ExpressionTemplates> boost::multiprecision::upper(const number<mpfi_float_backend<Digits10>,ExpressionTemplates> & val)
```

AST · строки 1384–1390

```
1386 Объявляет — boost::multiprecision::detail::scoped_precision_options<number<mpfr_float_backend<Digits10>, ExpressionTemplates> > precision_guard(val);
1387 Объявляет — number<mpfr_float_backend<Digits10> > result;
1388 Вызывает mpfr_set(result.backend().data(), val.backend().right_data(), GMP_RNDN)
1389 Возвращает result
```

<a id="sym-1703080"></a>

## boost::multiprecision::median

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1393 · function

```
number<mpfr_float_backend<Digits10>,ExpressionTemplates> boost::multiprecision::median(const number<mpfi_float_backend<Digits10>,ExpressionTemplates> & val)
```

AST · строки 1393–1399

```
1395 Объявляет — boost::multiprecision::detail::scoped_precision_options<number<mpfr_float_backend<Digits10>, ExpressionTemplates> > precision_guard(val);
1396 Объявляет — number<mpfr_float_backend<Digits10> > result;
1397 Вызывает mpfi_mid(result.backend().data(), val.backend().data())
1398 Возвращает result
```

<a id="sym-1703081"></a>

## boost::multiprecision::width

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1402 · function

```
number<mpfr_float_backend<Digits10>,ExpressionTemplates> boost::multiprecision::width(const number<mpfi_float_backend<Digits10>,ExpressionTemplates> & val)
```

AST · строки 1402–1408

```
1404 Объявляет — boost::multiprecision::detail::scoped_precision_options<number<mpfr_float_backend<Digits10>, ExpressionTemplates> > precision_guard(val);
1405 Объявляет — number<mpfr_float_backend<Digits10> > result;
1406 Вызывает mpfi_diam_abs(result.backend().data(), val.backend().data())
1407 Возвращает result
```

<a id="sym-1703082"></a>

## boost::multiprecision::intersect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1411 · function

```
number<mpfi_float_backend<Digits10>,ExpressionTemplates> boost::multiprecision::intersect(const number<mpfi_float_backend<Digits10>,ExpressionTemplates> & a,const number<mpfi_float_backend<Digits10>,ExpressionTemplates> & b)
```

AST · строки 1411–1417

```
1413 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<mpfi_float_backend<Digits10>, ExpressionTemplates> > precision_guard(a, b);
1414 Объявляет — number<mpfi_float_backend<Digits10>, ExpressionTemplates> result;
1415 Вызывает mpfi_intersect(result.backend().data(), a.backend().data(), b.backend().data())
1416 Возвращает result
```

<a id="sym-1703083"></a>

## boost::multiprecision::hull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1420 · function

```
number<mpfi_float_backend<Digits10>,ExpressionTemplates> boost::multiprecision::hull(const number<mpfi_float_backend<Digits10>,ExpressionTemplates> & a,const number<mpfi_float_backend<Digits10>,ExpressionTemplates> & b)
```

AST · строки 1420–1426

```
1422 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<mpfi_float_backend<Digits10>, ExpressionTemplates> > precision_guard(a, b);
1423 Объявляет — number<mpfi_float_backend<Digits10>, ExpressionTemplates> result;
1424 Вызывает mpfi_union(result.backend().data(), a.backend().data(), b.backend().data())
1425 Возвращает result
```

<a id="sym-1703084"></a>

## boost::multiprecision::overlap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1429 · function

```
bool boost::multiprecision::overlap(const number<mpfi_float_backend<Digits10>,ExpressionTemplates> & a,const number<mpfi_float_backend<Digits10>,ExpressionTemplates> & b)
```

AST · строки 1429–1433

```
1431 Возвращает (lower(a) <= lower(b) && lower(b) <= upper(a)) || (lower(b) <= lower(a) && lower(a) <= upper(b))
```

<a id="sym-1703085"></a>

## boost::multiprecision::in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1436 · function

```
bool boost::multiprecision::in(const number<mpfr_float_backend<Digits10>,ExpressionTemplates1> & a,const number<mpfi_float_backend<Digits10>,ExpressionTemplates2> & b)
```

AST · строки 1436–1439

```
1438 Возвращает mpfi_is_inside_fr(a.backend().data(), b.backend().data()) != 0
```

<a id="sym-1703086"></a>

## boost::multiprecision::zero_in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1442 · function

```
bool boost::multiprecision::zero_in(const number<mpfi_float_backend<Digits10>,ExpressionTemplates> & a)
```

AST · строки 1442–1445

```
1444 Возвращает mpfi_has_zero(a.backend().data()) != 0
```

<a id="sym-1703087"></a>

## boost::multiprecision::subset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1448 · function

```
bool boost::multiprecision::subset(const number<mpfi_float_backend<Digits10>,ExpressionTemplates> & a,const number<mpfi_float_backend<Digits10>,ExpressionTemplates> & b)
```

AST · строки 1448–1451

```
1450 Возвращает mpfi_is_inside(a.backend().data(), b.backend().data()) != 0
```

<a id="sym-1703088"></a>

## boost::multiprecision::proper_subset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1454 · function

```
bool boost::multiprecision::proper_subset(const number<mpfi_float_backend<Digits10>,ExpressionTemplates> & a,const number<mpfi_float_backend<Digits10>,ExpressionTemplates> & b)
```

AST · строки 1454–1457

```
1456 Возвращает mpfi_is_strictly_inside(a.backend().data(), b.backend().data()) != 0
```

<a id="sym-1703089"></a>

## boost::multiprecision::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1460 · function

```
bool boost::multiprecision::empty(const number<mpfi_float_backend<Digits10>,ExpressionTemplates> & a)
```

AST · строки 1460–1463

```
1462 Возвращает mpfi_is_empty(a.backend().data()) != 0
```

<a id="sym-1703090"></a>

## boost::multiprecision::singleton

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1466 · function

```
bool boost::multiprecision::singleton(const number<mpfi_float_backend<Digits10>,ExpressionTemplates> & a)
```

AST · строки 1466–1469

```
1468 Возвращает mpfr_cmp(a.backend().left_data(), a.backend().right_data()) == 0
```

<a id="sym-1703091"></a>

## boost::multiprecision::lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1475 · function

```
number<debug_adaptor<mpfr_float_backend<Digits10>>,ExpressionTemplates> boost::multiprecision::lower(const number<debug_adaptor<mpfi_float_backend<Digits10>>,ExpressionTemplates> & val)
```

AST · строки 1475–1481

```
1477 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<debug_adaptor<mpfr_float_backend<Digits10> >, ExpressionTemplates> > precision_guard(val);
1478 Объявляет — number<debug_adaptor<mpfr_float_backend<Digits10> > > result;
1479 Вызывает mpfr_set(result.backend().value().data(), val.backend().value().left_data(), GMP_RNDN)
1480 Возвращает result
```

<a id="sym-1703092"></a>

## boost::multiprecision::upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1484 · function

```
number<debug_adaptor<mpfr_float_backend<Digits10>>,ExpressionTemplates> boost::multiprecision::upper(const number<debug_adaptor<mpfi_float_backend<Digits10>>,ExpressionTemplates> & val)
```

AST · строки 1484–1490

```
1486 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<debug_adaptor<mpfr_float_backend<Digits10> >, ExpressionTemplates> > precision_guard(val);
1487 Объявляет — number<debug_adaptor<mpfr_float_backend<Digits10> > > result;
1488 Вызывает mpfr_set(result.backend().value().data(), val.backend().value().right_data(), GMP_RNDN)
1489 Возвращает result
```

<a id="sym-1703093"></a>

## boost::multiprecision::median

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1493 · function

```
number<debug_adaptor<mpfr_float_backend<Digits10>>,ExpressionTemplates> boost::multiprecision::median(const number<debug_adaptor<mpfi_float_backend<Digits10>>,ExpressionTemplates> & val)
```

AST · строки 1493–1499

```
1495 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<debug_adaptor<mpfr_float_backend<Digits10> >, ExpressionTemplates> > precision_guard(val);
1496 Объявляет — number<debug_adaptor<mpfr_float_backend<Digits10> > > result;
1497 Вызывает mpfi_mid(result.backend().value().data(), val.backend().value().data())
1498 Возвращает result
```

<a id="sym-1703094"></a>

## boost::multiprecision::width

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1502 · function

```
number<debug_adaptor<mpfr_float_backend<Digits10>>,ExpressionTemplates> boost::multiprecision::width(const number<debug_adaptor<mpfi_float_backend<Digits10>>,ExpressionTemplates> & val)
```

AST · строки 1502–1508

```
1504 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<debug_adaptor<mpfr_float_backend<Digits10> >, ExpressionTemplates> > precision_guard(val);
1505 Объявляет — number<debug_adaptor<mpfr_float_backend<Digits10> > > result;
1506 Вызывает mpfi_diam_abs(result.backend().value().data(), val.backend().value().data())
1507 Возвращает result
```

<a id="sym-1703095"></a>

## boost::multiprecision::intersect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1511 · function

```
number<debug_adaptor<mpfi_float_backend<Digits10>>,ExpressionTemplates> boost::multiprecision::intersect(const number<debug_adaptor<mpfi_float_backend<Digits10>>,ExpressionTemplates> & a,const number<debug_adaptor<mpfi_float_backend<Digits10>>,ExpressionTemplates> & b)
```

AST · строки 1511–1517

```
1513 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<debug_adaptor<mpfi_float_backend<Digits10> >, ExpressionTemplates> > precision_guard(a, b);
1514 Объявляет — number<debug_adaptor<mpfi_float_backend<Digits10> >, ExpressionTemplates> result;
1515 Вызывает mpfi_intersect(result.backend().value().data(), a.backend().value().data(), b.backend().value().data())
1516 Возвращает result
```

<a id="sym-1703096"></a>

## boost::multiprecision::hull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1520 · function

```
number<debug_adaptor<mpfi_float_backend<Digits10>>,ExpressionTemplates> boost::multiprecision::hull(const number<debug_adaptor<mpfi_float_backend<Digits10>>,ExpressionTemplates> & a,const number<debug_adaptor<mpfi_float_backend<Digits10>>,ExpressionTemplates> & b)
```

AST · строки 1520–1526

```
1522 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<debug_adaptor<mpfi_float_backend<Digits10> >, ExpressionTemplates> > precision_guard(a, b);
1523 Объявляет — number<debug_adaptor<mpfi_float_backend<Digits10> >, ExpressionTemplates> result;
1524 Вызывает mpfi_union(result.backend().value().data(), a.backend().value().data(), b.backend().value().data())
1525 Возвращает result
```

<a id="sym-1703097"></a>

## boost::multiprecision::overlap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1529 · function

```
bool boost::multiprecision::overlap(const number<debug_adaptor<mpfi_float_backend<Digits10>>,ExpressionTemplates> & a,const number<debug_adaptor<mpfi_float_backend<Digits10>>,ExpressionTemplates> & b)
```

AST · строки 1529–1533

```
1531 Возвращает (lower(a) <= lower(b) && lower(b) <= upper(a)) || (lower(b) <= lower(a) && lower(a) <= upper(b))
```

<a id="sym-1703098"></a>

## boost::multiprecision::in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1536 · function

```
bool boost::multiprecision::in(const number<debug_adaptor<mpfr_float_backend<Digits10>>,ExpressionTemplates1> & a,const number<debug_adaptor<mpfi_float_backend<Digits10>>,ExpressionTemplates2> & b)
```

AST · строки 1536–1539

```
1538 Возвращает mpfi_is_inside_fr(a.backend().value().data(), b.backend().value().data()) != 0
```

<a id="sym-1703099"></a>

## boost::multiprecision::zero_in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1542 · function

```
bool boost::multiprecision::zero_in(const number<debug_adaptor<mpfi_float_backend<Digits10>>,ExpressionTemplates> & a)
```

AST · строки 1542–1545

```
1544 Возвращает mpfi_has_zero(a.backend().value().data()) != 0
```

<a id="sym-1703100"></a>

## boost::multiprecision::subset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1548 · function

```
bool boost::multiprecision::subset(const number<debug_adaptor<mpfi_float_backend<Digits10>>,ExpressionTemplates> & a,const number<debug_adaptor<mpfi_float_backend<Digits10>>,ExpressionTemplates> & b)
```

AST · строки 1548–1551

```
1550 Возвращает mpfi_is_inside(a.backend().value().data(), b.backend().value().data()) != 0
```

<a id="sym-1703101"></a>

## boost::multiprecision::proper_subset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1554 · function

```
bool boost::multiprecision::proper_subset(const number<debug_adaptor<mpfi_float_backend<Digits10>>,ExpressionTemplates> & a,const number<debug_adaptor<mpfi_float_backend<Digits10>>,ExpressionTemplates> & b)
```

AST · строки 1554–1557

```
1556 Возвращает mpfi_is_strictly_inside(a.backend().value().data(), b.backend().value().data()) != 0
```

<a id="sym-1703102"></a>

## boost::multiprecision::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1560 · function

```
bool boost::multiprecision::empty(const number<debug_adaptor<mpfi_float_backend<Digits10>>,ExpressionTemplates> & a)
```

AST · строки 1560–1563

```
1562 Возвращает mpfi_is_empty(a.backend().value().data()) != 0
```

<a id="sym-1703103"></a>

## boost::multiprecision::singleton

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1566 · function

```
bool boost::multiprecision::singleton(const number<debug_adaptor<mpfi_float_backend<Digits10>>,ExpressionTemplates> & a)
```

AST · строки 1566–1569

```
1568 Возвращает mpfr_cmp(a.backend().value().left_data(), a.backend().value().right_data()) == 0
```

<a id="sym-1703104"></a>

## boost::multiprecision::lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1574 · function

```
number<logged_adaptor<mpfr_float_backend<Digits10>>,ExpressionTemplates> boost::multiprecision::lower(const number<logged_adaptor<mpfi_float_backend<Digits10>>,ExpressionTemplates> & val)
```

AST · строки 1574–1580

```
1576 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<logged_adaptor<mpfr_float_backend<Digits10> >, ExpressionTemplates> > precision_guard(val);
1577 Объявляет — number<logged_adaptor<mpfr_float_backend<Digits10> > > result;
1578 Вызывает mpfr_set(result.backend().value().data(), val.backend().value().left_data(), GMP_RNDN)
1579 Возвращает result
```

<a id="sym-1703105"></a>

## boost::multiprecision::upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1583 · function

```
number<logged_adaptor<mpfr_float_backend<Digits10>>,ExpressionTemplates> boost::multiprecision::upper(const number<logged_adaptor<mpfi_float_backend<Digits10>>,ExpressionTemplates> & val)
```

AST · строки 1583–1589

```
1585 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<logged_adaptor<mpfr_float_backend<Digits10> >, ExpressionTemplates> > precision_guard(val);
1586 Объявляет — number<logged_adaptor<mpfr_float_backend<Digits10> > > result;
1587 Вызывает mpfr_set(result.backend().value().data(), val.backend().value().right_data(), GMP_RNDN)
1588 Возвращает result
```

<a id="sym-1703106"></a>

## boost::multiprecision::median

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1592 · function

```
number<logged_adaptor<mpfr_float_backend<Digits10>>,ExpressionTemplates> boost::multiprecision::median(const number<logged_adaptor<mpfi_float_backend<Digits10>>,ExpressionTemplates> & val)
```

AST · строки 1592–1598

```
1594 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<logged_adaptor<mpfr_float_backend<Digits10> >, ExpressionTemplates> > precision_guard(val);
1595 Объявляет — number<logged_adaptor<mpfr_float_backend<Digits10> > > result;
1596 Вызывает mpfi_mid(result.backend().value().data(), val.backend().value().data())
1597 Возвращает result
```

<a id="sym-1703107"></a>

## boost::multiprecision::width

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1601 · function

```
number<logged_adaptor<mpfr_float_backend<Digits10>>,ExpressionTemplates> boost::multiprecision::width(const number<logged_adaptor<mpfi_float_backend<Digits10>>,ExpressionTemplates> & val)
```

AST · строки 1601–1607

```
1603 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<logged_adaptor<mpfr_float_backend<Digits10> >, ExpressionTemplates> > precision_guard(val);
1604 Объявляет — number<logged_adaptor<mpfr_float_backend<Digits10> > > result;
1605 Вызывает mpfi_diam_abs(result.backend().value().data(), val.backend().value().data())
1606 Возвращает result
```

<a id="sym-1703108"></a>

## boost::multiprecision::intersect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1610 · function

```
number<logged_adaptor<mpfi_float_backend<Digits10>>,ExpressionTemplates> boost::multiprecision::intersect(const number<logged_adaptor<mpfi_float_backend<Digits10>>,ExpressionTemplates> & a,const number<logged_adaptor<mpfi_float_backend<Digits10>>,ExpressionTemplates> & b)
```

AST · строки 1610–1616

```
1612 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<logged_adaptor<mpfi_float_backend<Digits10> >, ExpressionTemplates> > precision_guard(a, b);
1613 Объявляет — number<logged_adaptor<mpfi_float_backend<Digits10> >, ExpressionTemplates> result;
1614 Вызывает mpfi_intersect(result.backend().value().data(), a.backend().value().data(), b.backend().value().data())
1615 Возвращает result
```

<a id="sym-1703109"></a>

## boost::multiprecision::hull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1619 · function

```
number<logged_adaptor<mpfi_float_backend<Digits10>>,ExpressionTemplates> boost::multiprecision::hull(const number<logged_adaptor<mpfi_float_backend<Digits10>>,ExpressionTemplates> & a,const number<logged_adaptor<mpfi_float_backend<Digits10>>,ExpressionTemplates> & b)
```

AST · строки 1619–1625

```
1621 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<logged_adaptor<mpfi_float_backend<Digits10> >, ExpressionTemplates> > precision_guard(a, b);
1622 Объявляет — number<logged_adaptor<mpfi_float_backend<Digits10> >, ExpressionTemplates> result;
1623 Вызывает mpfi_union(result.backend().value().data(), a.backend().value().data(), b.backend().value().data())
1624 Возвращает result
```

<a id="sym-1703110"></a>

## boost::multiprecision::overlap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1628 · function

```
bool boost::multiprecision::overlap(const number<logged_adaptor<mpfi_float_backend<Digits10>>,ExpressionTemplates> & a,const number<logged_adaptor<mpfi_float_backend<Digits10>>,ExpressionTemplates> & b)
```

AST · строки 1628–1632

```
1630 Возвращает (lower(a) <= lower(b) && lower(b) <= upper(a)) || (lower(b) <= lower(a) && lower(a) <= upper(b))
```

<a id="sym-1703111"></a>

## boost::multiprecision::in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1635 · function

```
bool boost::multiprecision::in(const number<logged_adaptor<mpfr_float_backend<Digits10>>,ExpressionTemplates1> & a,const number<logged_adaptor<mpfi_float_backend<Digits10>>,ExpressionTemplates2> & b)
```

AST · строки 1635–1638

```
1637 Возвращает mpfi_is_inside_fr(a.backend().value().data(), b.backend().value().data()) != 0
```

<a id="sym-1703112"></a>

## boost::multiprecision::zero_in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1641 · function

```
bool boost::multiprecision::zero_in(const number<logged_adaptor<mpfi_float_backend<Digits10>>,ExpressionTemplates> & a)
```

AST · строки 1641–1644

```
1643 Возвращает mpfi_has_zero(a.backend().value().data()) != 0
```

<a id="sym-1703113"></a>

## boost::multiprecision::subset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1647 · function

```
bool boost::multiprecision::subset(const number<logged_adaptor<mpfi_float_backend<Digits10>>,ExpressionTemplates> & a,const number<logged_adaptor<mpfi_float_backend<Digits10>>,ExpressionTemplates> & b)
```

AST · строки 1647–1650

```
1649 Возвращает mpfi_is_inside(a.backend().value().data(), b.backend().value().data()) != 0
```

<a id="sym-1703114"></a>

## boost::multiprecision::proper_subset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1653 · function

```
bool boost::multiprecision::proper_subset(const number<logged_adaptor<mpfi_float_backend<Digits10>>,ExpressionTemplates> & a,const number<logged_adaptor<mpfi_float_backend<Digits10>>,ExpressionTemplates> & b)
```

AST · строки 1653–1656

```
1655 Возвращает mpfi_is_strictly_inside(a.backend().value().data(), b.backend().value().data()) != 0
```

<a id="sym-1703115"></a>

## boost::multiprecision::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1659 · function

```
bool boost::multiprecision::empty(const number<logged_adaptor<mpfi_float_backend<Digits10>>,ExpressionTemplates> & a)
```

AST · строки 1659–1662

```
1661 Возвращает mpfi_is_empty(a.backend().value().data()) != 0
```

<a id="sym-1703116"></a>

## boost::multiprecision::singleton

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1665 · function

```
bool boost::multiprecision::singleton(const number<logged_adaptor<mpfi_float_backend<Digits10>>,ExpressionTemplates> & a)
```

AST · строки 1665–1668

```
1667 Возвращает mpfr_cmp(a.backend().value().left_data(), a.backend().value().right_data()) == 0
```

<a id="sym-1703117"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1682 · function

```
boost::multiprecision::number<boost::multiprecision::mpfi_float_backend<Digits10>,ExpressionTemplates> asinh boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::mpfi_float_backend<Digits10>,ExpressionTemplates> & arg)
```

AST · строки 1682–1689

```
1684 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<mpfi_float_backend<Digits10>, ExpressionTemplates> > precision_guard(arg);
1686 Объявляет — boost::multiprecision::number<boost::multiprecision::mpfi_float_backend<Digits10>, ExpressionTemplates> result;
1687 Вызывает mpfi_asinh(result.backend().data(), arg.backend().data())
1688 Возвращает result
```

<a id="sym-1703118"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1691 · function

```
boost::multiprecision::number<boost::multiprecision::mpfi_float_backend<Digits10>,ExpressionTemplates> acosh boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::mpfi_float_backend<Digits10>,ExpressionTemplates> & arg)
```

AST · строки 1691–1698

```
1693 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<mpfi_float_backend<Digits10>, ExpressionTemplates> > precision_guard(arg);
1695 Объявляет — boost::multiprecision::number<boost::multiprecision::mpfi_float_backend<Digits10>, ExpressionTemplates> result;
1696 Вызывает mpfi_acosh(result.backend().data(), arg.backend().data())
1697 Возвращает result
```

<a id="sym-1703119"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1700 · function

```
boost::multiprecision::number<boost::multiprecision::mpfi_float_backend<Digits10>,ExpressionTemplates> atanh boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::mpfi_float_backend<Digits10>,ExpressionTemplates> & arg)
```

AST · строки 1700–1707

```
1702 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<mpfi_float_backend<Digits10>, ExpressionTemplates> > precision_guard(arg);
1704 Объявляет — boost::multiprecision::number<boost::multiprecision::mpfi_float_backend<Digits10>, ExpressionTemplates> result;
1705 Вызывает mpfi_atanh(result.backend().data(), arg.backend().data())
1706 Возвращает result
```

<a id="sym-1703120"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1709 · function

```
boost::multiprecision::number<boost::multiprecision::mpfi_float_backend<Digits10>,ExpressionTemplates> cbrt boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::mpfi_float_backend<Digits10>,ExpressionTemplates> & arg)
```

AST · строки 1709–1716

```
1711 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<mpfi_float_backend<Digits10>, ExpressionTemplates> > precision_guard(arg);
1713 Объявляет — boost::multiprecision::number<boost::multiprecision::mpfi_float_backend<Digits10>, ExpressionTemplates> result;
1714 Вызывает mpfi_cbrt(result.backend().data(), arg.backend().data())
1715 Возвращает result
```

<a id="sym-1703121"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1718 · function

```
boost::multiprecision::number<boost::multiprecision::mpfi_float_backend<Digits10>,ExpressionTemplates> expm1 boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::mpfi_float_backend<Digits10>,ExpressionTemplates> & arg)
```

AST · строки 1718–1725

```
1720 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<mpfi_float_backend<Digits10>, ExpressionTemplates> > precision_guard(arg);
1722 Объявляет — boost::multiprecision::number<boost::multiprecision::mpfi_float_backend<Digits10>, ExpressionTemplates> result;
1723 Вызывает mpfi_expm1(result.backend().data(), arg.backend().data())
1724 Возвращает result
```

<a id="sym-1703122"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1727 · function

```
boost::multiprecision::number<boost::multiprecision::mpfi_float_backend<Digits10>,ExpressionTemplates> log1p boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::mpfi_float_backend<Digits10>,ExpressionTemplates> & arg)
```

AST · строки 1727–1734

```
1729 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<mpfi_float_backend<Digits10>, ExpressionTemplates> > precision_guard(arg);
1731 Объявляет — boost::multiprecision::number<boost::multiprecision::mpfi_float_backend<Digits10>, ExpressionTemplates> result;
1732 Вызывает mpfi_log1p(result.backend().data(), arg.backend().data())
1733 Возвращает result
```

<a id="sym-1703123"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1740 · function

```
boost::multiprecision::number<boost::multiprecision::backends::debug_adaptor<boost::multiprecision::mpfi_float_backend<Digits10>>,ExpressionTemplates> asinh boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::backends::debug_adaptor<boost::multiprecision::mpfi_float_backend<Digits10>>,ExpressionTemplates> & arg)
```

AST · строки 1740–1747

```
1742 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<boost::multiprecision::backends::debug_adaptor<mpfi_float_backend<Digits10> >, ExpressionTemplates> > precision_guard(arg);
1744 Объявляет — boost::multiprecision::number<boost::multiprecision::backends::debug_adaptor<boost::multiprecision::mpfi_float_backend<Digits10> >, ExpressionTemplates> result;
1745 Вызывает mpfi_asinh(result.backend().value().data(), arg.backend().value().data())
1746 Возвращает result
```

<a id="sym-1703124"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1749 · function

```
boost::multiprecision::number<boost::multiprecision::backends::debug_adaptor<boost::multiprecision::mpfi_float_backend<Digits10>>,ExpressionTemplates> acosh boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::backends::debug_adaptor<boost::multiprecision::mpfi_float_backend<Digits10>>,ExpressionTemplates> & arg)
```

AST · строки 1749–1756

```
1751 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<boost::multiprecision::backends::debug_adaptor<mpfi_float_backend<Digits10> >, ExpressionTemplates> > precision_guard(arg);
1753 Объявляет — boost::multiprecision::number<boost::multiprecision::backends::debug_adaptor<boost::multiprecision::mpfi_float_backend<Digits10> >, ExpressionTemplates> result;
1754 Вызывает mpfi_acosh(result.backend().value().data(), arg.backend().value().data())
1755 Возвращает result
```

<a id="sym-1703125"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1758 · function

```
boost::multiprecision::number<boost::multiprecision::backends::debug_adaptor<boost::multiprecision::mpfi_float_backend<Digits10>>,ExpressionTemplates> atanh boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::backends::debug_adaptor<boost::multiprecision::mpfi_float_backend<Digits10>>,ExpressionTemplates> & arg)
```

AST · строки 1758–1765

```
1760 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<boost::multiprecision::backends::debug_adaptor<mpfi_float_backend<Digits10> >, ExpressionTemplates> > precision_guard(arg);
1762 Объявляет — boost::multiprecision::number<boost::multiprecision::backends::debug_adaptor<boost::multiprecision::mpfi_float_backend<Digits10> >, ExpressionTemplates> result;
1763 Вызывает mpfi_atanh(result.backend().value().data(), arg.backend().value().data())
1764 Возвращает result
```

<a id="sym-1703126"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1767 · function

```
boost::multiprecision::number<boost::multiprecision::backends::debug_adaptor<boost::multiprecision::mpfi_float_backend<Digits10>>,ExpressionTemplates> cbrt boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::backends::debug_adaptor<boost::multiprecision::mpfi_float_backend<Digits10>>,ExpressionTemplates> & arg)
```

AST · строки 1767–1774

```
1769 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<boost::multiprecision::backends::debug_adaptor<mpfi_float_backend<Digits10> >, ExpressionTemplates> > precision_guard(arg);
1771 Объявляет — boost::multiprecision::number<boost::multiprecision::backends::debug_adaptor<boost::multiprecision::mpfi_float_backend<Digits10> >, ExpressionTemplates> result;
1772 Вызывает mpfi_cbrt(result.backend().value().data(), arg.backend().value().data())
1773 Возвращает result
```

<a id="sym-1703127"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1776 · function

```
boost::multiprecision::number<boost::multiprecision::backends::debug_adaptor<boost::multiprecision::mpfi_float_backend<Digits10>>,ExpressionTemplates> expm1 boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::backends::debug_adaptor<boost::multiprecision::mpfi_float_backend<Digits10>>,ExpressionTemplates> & arg)
```

AST · строки 1776–1783

```
1778 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<boost::multiprecision::backends::debug_adaptor<mpfi_float_backend<Digits10> >, ExpressionTemplates> > precision_guard(arg);
1780 Объявляет — boost::multiprecision::number<boost::multiprecision::backends::debug_adaptor<boost::multiprecision::mpfi_float_backend<Digits10> >, ExpressionTemplates> result;
1781 Вызывает mpfi_expm1(result.backend().value().data(), arg.backend().value().data())
1782 Возвращает result
```

<a id="sym-1703128"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1785 · function

```
boost::multiprecision::number<boost::multiprecision::backends::debug_adaptor<boost::multiprecision::mpfi_float_backend<Digits10>>,ExpressionTemplates> log1p boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::backends::debug_adaptor<boost::multiprecision::mpfi_float_backend<Digits10>>,ExpressionTemplates> & arg)
```

AST · строки 1785–1792

```
1787 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<boost::multiprecision::backends::debug_adaptor<mpfi_float_backend<Digits10> >, ExpressionTemplates> > precision_guard(arg);
1789 Объявляет — boost::multiprecision::number<boost::multiprecision::backends::debug_adaptor<boost::multiprecision::mpfi_float_backend<Digits10> >, ExpressionTemplates> result;
1790 Вызывает mpfi_log1p(result.backend().value().data(), arg.backend().value().data())
1791 Возвращает result
```

<a id="sym-1703129"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1798 · function

```
boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfi_float_backend<Digits10>>,ExpressionTemplates> asinh boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfi_float_backend<Digits10>>,ExpressionTemplates> & arg)
```

AST · строки 1798–1805

```
1800 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<boost::multiprecision::backends::logged_adaptor<mpfi_float_backend<Digits10> >, ExpressionTemplates> > precision_guard(arg);
1802 Объявляет — boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfi_float_backend<Digits10> >, ExpressionTemplates> result;
1803 Вызывает mpfi_asinh(result.backend().value().data(), arg.backend().value().data())
1804 Возвращает result
```

<a id="sym-1703130"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1807 · function

```
boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfi_float_backend<Digits10>>,ExpressionTemplates> acosh boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfi_float_backend<Digits10>>,ExpressionTemplates> & arg)
```

AST · строки 1807–1814

```
1809 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<boost::multiprecision::backends::logged_adaptor<mpfi_float_backend<Digits10> >, ExpressionTemplates> > precision_guard(arg);
1811 Объявляет — boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfi_float_backend<Digits10> >, ExpressionTemplates> result;
1812 Вызывает mpfi_acosh(result.backend().value().data(), arg.backend().value().data())
1813 Возвращает result
```

<a id="sym-1703131"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1816 · function

```
boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfi_float_backend<Digits10>>,ExpressionTemplates> atanh boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfi_float_backend<Digits10>>,ExpressionTemplates> & arg)
```

AST · строки 1816–1823

```
1818 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<boost::multiprecision::backends::logged_adaptor<mpfi_float_backend<Digits10> >, ExpressionTemplates> > precision_guard(arg);
1820 Объявляет — boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfi_float_backend<Digits10> >, ExpressionTemplates> result;
1821 Вызывает mpfi_atanh(result.backend().value().data(), arg.backend().value().data())
1822 Возвращает result
```

<a id="sym-1703132"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1825 · function

```
boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfi_float_backend<Digits10>>,ExpressionTemplates> cbrt boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfi_float_backend<Digits10>>,ExpressionTemplates> & arg)
```

AST · строки 1825–1832

```
1827 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<boost::multiprecision::backends::logged_adaptor<mpfi_float_backend<Digits10> >, ExpressionTemplates> > precision_guard(arg);
1829 Объявляет — boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfi_float_backend<Digits10> >, ExpressionTemplates> result;
1830 Вызывает mpfi_cbrt(result.backend().value().data(), arg.backend().value().data())
1831 Возвращает result
```

<a id="sym-1703133"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1834 · function

```
boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfi_float_backend<Digits10>>,ExpressionTemplates> expm1 boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfi_float_backend<Digits10>>,ExpressionTemplates> & arg)
```

AST · строки 1834–1841

```
1836 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<boost::multiprecision::backends::logged_adaptor<mpfi_float_backend<Digits10> >, ExpressionTemplates> > precision_guard(arg);
1838 Объявляет — boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfi_float_backend<Digits10> >, ExpressionTemplates> result;
1839 Вызывает mpfi_expm1(result.backend().value().data(), arg.backend().value().data())
1840 Возвращает result
```

<a id="sym-1703134"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1843 · function

```
boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfi_float_backend<Digits10>>,ExpressionTemplates> log1p boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfi_float_backend<Digits10>>,ExpressionTemplates> & arg)
```

AST · строки 1843–1850

```
1845 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<boost::multiprecision::backends::logged_adaptor<mpfi_float_backend<Digits10> >, ExpressionTemplates> > precision_guard(arg);
1847 Объявляет — boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfi_float_backend<Digits10> >, ExpressionTemplates> result;
1848 Вызывает mpfi_log1p(result.backend().value().data(), arg.backend().value().data())
1849 Возвращает result
```

<a id="sym-1703135"></a>

## boost::math::tools::set_output_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1858 · function

```
void boost::math::tools::set_output_precision(const boost::multiprecision::mpfi_float & val,std::ostream & os)
```

AST · строки 1858–1861

```
1860 Операция — os << std::setprecision(val.precision())
```

<a id="sym-1703136"></a>

## boost::math::tools::digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1864 · function

```
int boost::math::tools::digits()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_MP_MPFI_HPP
```

Границы Ctags · строки 1864–1870

```
1869 Возвращает multiprecision::detail::digits10_2_2(boost::multiprecision::mpfi_float::thread_default_precision())
```

<a id="sym-1703137"></a>

## boost::math::tools::digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1872 · function

```
int boost::math::tools::digits()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_MP_MPFI_HPP
```

Границы Ctags · строки 1872–1878

```
1877 Возвращает multiprecision::detail::digits10_2_2(boost::multiprecision::mpfi_float::thread_default_precision())
```

<a id="sym-1703138"></a>

## boost::math::tools::max_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1882 · function

```
boost::multiprecision::mpfi_float boost::math::tools::max_value()
```

AST · строки 1882–1888

```
1884 Объявляет — boost::multiprecision::mpfi_float result(0.5);
1885 Вызывает mpfi_mul_2exp(result.backend().data(), result.backend().data(), mpfr_get_emax())
1887 Возвращает result
```

<a id="sym-1703139"></a>

## boost::math::tools::min_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1892 · function

```
boost::multiprecision::mpfi_float boost::math::tools::min_value()
```

AST · строки 1892–1898

```
1894 Объявляет — boost::multiprecision::mpfi_float result(0.5);
1895 Вызывает mpfi_div_2exp(result.backend().data(), result.backend().data(), -mpfr_get_emin())
1897 Возвращает result
```

<a id="sym-1703140"></a>

## boost::math::tools::max_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1902 · function

```
boost::multiprecision::number<boost::multiprecision::mpfi_float_backend<0>,boost::multiprecision::et_off> boost::math::tools::max_value()
```

AST · строки 1902–1908

```
1904 Объявляет — boost::multiprecision::number<boost::multiprecision::mpfi_float_backend<0>, boost::multiprecision::et_off> result(0.5);
1905 Вызывает mpfi_mul_2exp(result.backend().data(), result.backend().data(), mpfr_get_emax())
1907 Возвращает result
```

<a id="sym-1703141"></a>

## boost::math::tools::min_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1912 · function

```
boost::multiprecision::number<boost::multiprecision::mpfi_float_backend<0>,boost::multiprecision::et_off> boost::math::tools::min_value()
```

AST · строки 1912–1918

```
1914 Объявляет — boost::multiprecision::number<boost::multiprecision::mpfi_float_backend<0>, boost::multiprecision::et_off> result(0.5);
1915 Вызывает mpfi_div_2exp(result.backend().data(), result.backend().data(), -mpfr_get_emin())
1917 Возвращает result
```

<a id="sym-1703142"></a>

## boost::math::tools::digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1925 · function

```
int boost::math::tools::digits()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_MP_MPFI_HPP
```

Границы Ctags · строки 1925–1931

```
1930 Возвращает multiprecision::detail::digits10_2_2(logged_type1::thread_default_precision())
```

<a id="sym-1703143"></a>

## boost::math::tools::digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1933 · function

```
int boost::math::tools::digits()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_MP_MPFI_HPP
```

Границы Ctags · строки 1933–1939

```
1938 Возвращает multiprecision::detail::digits10_2_2(logged_type1::thread_default_precision())
```

<a id="sym-1703144"></a>

## boost::math::tools::max_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1943 · function

```
logged_type1 boost::math::tools::max_value()
```

AST · строки 1943–1949

```
1945 Объявляет — logged_type1 result(0.5);
1946 Вызывает mpfi_mul_2exp(result.backend().value().data(), result.backend().value().data(), mpfr_get_emax())
1948 Возвращает result
```

<a id="sym-1703145"></a>

## boost::math::tools::min_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1953 · function

```
logged_type1 boost::math::tools::min_value()
```

AST · строки 1953–1959

```
1955 Объявляет — logged_type1 result(0.5);
1956 Вызывает mpfi_div_2exp(result.backend().value().data(), result.backend().value().data(), -mpfr_get_emin())
1958 Возвращает result
```

<a id="sym-1703146"></a>

## boost::math::tools::max_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1963 · function

```
logged_type2 boost::math::tools::max_value()
```

AST · строки 1963–1969

```
1965 Объявляет — logged_type2 result(0.5);
1966 Вызывает mpfi_mul_2exp(result.backend().value().data(), result.backend().value().data(), mpfr_get_emax())
1968 Возвращает result
```

<a id="sym-1703147"></a>

## boost::math::tools::min_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1973 · function

```
logged_type2 boost::math::tools::min_value()
```

AST · строки 1973–1979

```
1975 Объявляет — logged_type2 result(0.5);
1976 Вызывает mpfi_div_2exp(result.backend().value().data(), result.backend().value().data(), -mpfr_get_emin())
1978 Возвращает result
```

<a id="sym-1703148"></a>

## boost::math::tools::digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1985 · function

```
int boost::math::tools::digits()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_MP_MPFI_HPP
```

Границы Ctags · строки 1985–1991

```
1990 Возвращает multiprecision::detail::digits10_2_2(debug_type1::default_precision())
```

<a id="sym-1703149"></a>

## boost::math::tools::digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 1993 · function

```
int boost::math::tools::digits()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_MP_MPFI_HPP
```

Границы Ctags · строки 1993–1999

```
1998 Возвращает multiprecision::detail::digits10_2_2(debug_type1::default_precision())
```

<a id="sym-1703150"></a>

## boost::math::tools::max_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 2003 · function

```
debug_type1 boost::math::tools::max_value()
```

AST · строки 2003–2010

```
2005 Объявляет — debug_type1 result(0.5);
2006 Вызывает mpfi_mul_2exp(result.backend().value().data(), result.backend().value().data(), mpfr_get_emax())
2008 Вызывает result.backend().update_view()
2009 Возвращает result
```

<a id="sym-1703151"></a>

## boost::math::tools::min_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 2014 · function

```
debug_type1 boost::math::tools::min_value()
```

AST · строки 2014–2021

```
2016 Объявляет — debug_type1 result(0.5);
2017 Вызывает mpfi_div_2exp(result.backend().value().data(), result.backend().value().data(), -mpfr_get_emin())
2019 Вызывает result.backend().update_view()
2020 Возвращает result
```

<a id="sym-1703152"></a>

## boost::math::tools::max_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 2025 · function

```
debug_type2 boost::math::tools::max_value()
```

AST · строки 2025–2032

```
2027 Объявляет — debug_type2 result(0.5);
2028 Вызывает mpfi_mul_2exp(result.backend().value().data(), result.backend().value().data(), mpfr_get_emax())
2030 Вызывает result.backend().update_view()
2031 Возвращает result
```

<a id="sym-1703153"></a>

## boost::math::tools::min_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 2036 · function

```
debug_type2 boost::math::tools::min_value()
```

AST · строки 2036–2043

```
2038 Объявляет — debug_type2 result(0.5);
2039 Вызывает mpfi_div_2exp(result.backend().value().data(), result.backend().value().data(), -mpfr_get_emin())
2041 Вызывает result.backend().update_view()
2042 Возвращает result
```

<a id="sym-1703154"></a>

## boost::math::constants::detail::constant_pi::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 2063 · function

```
const result_type & boost::math::constants::detail::constant_pi::get(const std::integral_constant<int,N> &)
```

Границы Ctags · строки 2063–2068

```
2066 Объявляет — static result_type result{get(std::integral_constant<int, 0>())};
2067 Возвращает result
```

<a id="sym-1703155"></a>

## boost::math::constants::detail::constant_pi::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 2069 · function

```
result_type boost::math::constants::detail::constant_pi::get(const std::integral_constant<int,0> &)
```

AST · строки 2069–2074

```
2071 Объявляет — result_type result;
2072 Вызывает mpfi_const_pi(result.backend().data())
2073 Возвращает result
```

<a id="sym-1703156"></a>

## boost::math::constants::detail::constant_ln_two::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 2081 · function

```
const result_type & boost::math::constants::detail::constant_ln_two::get(const std::integral_constant<int,N> &)
```

Границы Ctags · строки 2081–2086

```
2084 Объявляет — static result_type result{get(std::integral_constant<int, 0>())};
2085 Возвращает result
```

<a id="sym-1703157"></a>

## boost::math::constants::detail::constant_ln_two::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 2087 · function

```
result_type boost::math::constants::detail::constant_ln_two::get(const std::integral_constant<int,0> &)
```

AST · строки 2087–2092

```
2089 Объявляет — result_type result;
2090 Вызывает mpfi_const_log2(result.backend().data())
2091 Возвращает result
```

<a id="sym-1703158"></a>

## boost::math::constants::detail::constant_euler::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 2099 · function

```
const result_type & boost::math::constants::detail::constant_euler::get(const std::integral_constant<int,N> &)
```

Границы Ctags · строки 2099–2104

```
2102 Объявляет — static result_type result{get(std::integral_constant<int, 0>())};
2103 Возвращает result
```

<a id="sym-1703159"></a>

## boost::math::constants::detail::constant_euler::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 2105 · function

```
result_type boost::math::constants::detail::constant_euler::get(const std::integral_constant<int,0> &)
```

AST · строки 2105–2110

```
2107 Объявляет — result_type result;
2108 Вызывает mpfi_const_euler(result.backend().data())
2109 Возвращает result
```

<a id="sym-1703160"></a>

## boost::math::constants::detail::constant_catalan::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 2117 · function

```
const result_type & boost::math::constants::detail::constant_catalan::get(const std::integral_constant<int,N> &)
```

Границы Ctags · строки 2117–2122

```
2120 Объявляет — static result_type result{get(std::integral_constant<int, 0>())};
2121 Возвращает result
```

<a id="sym-1703161"></a>

## boost::math::constants::detail::constant_catalan::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 2123 · function

```
result_type boost::math::constants::detail::constant_catalan::get(const std::integral_constant<int,0> &)
```

AST · строки 2123–2128

```
2125 Объявляет — result_type result;
2126 Вызывает mpfi_const_catalan(result.backend().data())
2127 Возвращает result
```

<a id="sym-1703162"></a>

## boost::math::constants::detail::constant_pi::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 2138 · function

```
const result_type & boost::math::constants::detail::constant_pi::get(const std::integral_constant<int,N> &)
```

Границы Ctags · строки 2138–2143

```
2141 Объявляет — static result_type result{get(std::integral_constant<int, 0>())};
2142 Возвращает result
```

<a id="sym-1703163"></a>

## boost::math::constants::detail::constant_pi::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 2144 · function

```
result_type boost::math::constants::detail::constant_pi::get(const std::integral_constant<int,0> &)
```

AST · строки 2144–2150

```
2146 Объявляет — result_type result;
2147 Вызывает mpfi_const_pi(result.backend().value().data())
2148 Вызывает result.backend().update_view()
2149 Возвращает result
```

<a id="sym-1703164"></a>

## boost::math::constants::detail::constant_ln_two::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 2157 · function

```
const result_type & boost::math::constants::detail::constant_ln_two::get(const std::integral_constant<int,N> &)
```

Границы Ctags · строки 2157–2162

```
2160 Объявляет — static result_type result{get(std::integral_constant<int, 0>())};
2161 Возвращает result
```

<a id="sym-1703165"></a>

## boost::math::constants::detail::constant_ln_two::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 2163 · function

```
result_type boost::math::constants::detail::constant_ln_two::get(const std::integral_constant<int,0> &)
```

AST · строки 2163–2169

```
2165 Объявляет — result_type result;
2166 Вызывает mpfi_const_log2(result.backend().value().data())
2167 Вызывает result.backend().update_view()
2168 Возвращает result
```

<a id="sym-1703166"></a>

## boost::math::constants::detail::constant_euler::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 2176 · function

```
const result_type & boost::math::constants::detail::constant_euler::get(const std::integral_constant<int,N> &)
```

Границы Ctags · строки 2176–2181

```
2179 Объявляет — static result_type result{get(std::integral_constant<int, 0>())};
2180 Возвращает result
```

<a id="sym-1703167"></a>

## boost::math::constants::detail::constant_euler::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 2182 · function

```
result_type boost::math::constants::detail::constant_euler::get(const std::integral_constant<int,0> &)
```

AST · строки 2182–2188

```
2184 Объявляет — result_type result;
2185 Вызывает mpfi_const_euler(result.backend().value().data())
2186 Вызывает result.backend().update_view()
2187 Возвращает result
```

<a id="sym-1703168"></a>

## boost::math::constants::detail::constant_catalan::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 2195 · function

```
const result_type & boost::math::constants::detail::constant_catalan::get(const std::integral_constant<int,N> &)
```

Границы Ctags · строки 2195–2200

```
2198 Объявляет — static result_type result{get(std::integral_constant<int, 0>())};
2199 Возвращает result
```

<a id="sym-1703169"></a>

## boost::math::constants::detail::constant_catalan::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 2201 · function

```
result_type boost::math::constants::detail::constant_catalan::get(const std::integral_constant<int,0> &)
```

AST · строки 2201–2207

```
2203 Объявляет — result_type result;
2204 Вызывает mpfi_const_catalan(result.backend().value().data())
2205 Вызывает result.backend().update_view()
2206 Возвращает result
```

<a id="sym-1703170"></a>

## boost::math::constants::detail::constant_pi::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 2217 · function

```
const result_type & boost::math::constants::detail::constant_pi::get(const std::integral_constant<int,N> &)
```

Границы Ctags · строки 2217–2222

```
2220 Объявляет — static result_type result{get(std::integral_constant<int, 0>())};
2221 Возвращает result
```

<a id="sym-1703171"></a>

## boost::math::constants::detail::constant_pi::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 2223 · function

```
result_type boost::math::constants::detail::constant_pi::get(const std::integral_constant<int,0> &)
```

AST · строки 2223–2228

```
2225 Объявляет — result_type result;
2226 Вызывает mpfi_const_pi(result.backend().value().data())
2227 Возвращает result
```

<a id="sym-1703172"></a>

## boost::math::constants::detail::constant_ln_two::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 2235 · function

```
const result_type & boost::math::constants::detail::constant_ln_two::get(const std::integral_constant<int,N> &)
```

Границы Ctags · строки 2235–2240

```
2238 Объявляет — static result_type result{get(std::integral_constant<int, 0>())};
2239 Возвращает result
```

<a id="sym-1703173"></a>

## boost::math::constants::detail::constant_ln_two::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 2241 · function

```
result_type boost::math::constants::detail::constant_ln_two::get(const std::integral_constant<int,0> &)
```

AST · строки 2241–2246

```
2243 Объявляет — result_type result;
2244 Вызывает mpfi_const_log2(result.backend().value().data())
2245 Возвращает result
```

<a id="sym-1703174"></a>

## boost::math::constants::detail::constant_euler::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 2253 · function

```
const result_type & boost::math::constants::detail::constant_euler::get(const std::integral_constant<int,N> &)
```

Границы Ctags · строки 2253–2258

```
2256 Объявляет — static result_type result{get(std::integral_constant<int, 0>())};
2257 Возвращает result
```

<a id="sym-1703175"></a>

## boost::math::constants::detail::constant_euler::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 2259 · function

```
result_type boost::math::constants::detail::constant_euler::get(const std::integral_constant<int,0> &)
```

AST · строки 2259–2264

```
2261 Объявляет — result_type result;
2262 Вызывает mpfi_const_euler(result.backend().value().data())
2263 Возвращает result
```

<a id="sym-1703176"></a>

## boost::math::constants::detail::constant_catalan::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 2271 · function

```
const result_type & boost::math::constants::detail::constant_catalan::get(const std::integral_constant<int,N> &)
```

Границы Ctags · строки 2271–2276

```
2274 Объявляет — static result_type result{get(std::integral_constant<int, 0>())};
2275 Возвращает result
```

<a id="sym-1703177"></a>

## boost::math::constants::detail::constant_catalan::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 2277 · function

```
result_type boost::math::constants::detail::constant_catalan::get(const std::integral_constant<int,0> &)
```

AST · строки 2277–2282

```
2279 Объявляет — result_type result;
2280 Вызывает mpfi_const_catalan(result.backend().value().data())
2281 Возвращает result
```

<a id="sym-1703178"></a>

## std::numeric_limits::get_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 2299 · function

```
number_type std::numeric_limits::get_min()
```

AST · строки 2299–2304

```
2301 Объявляет — number_type value(0.5);
2302 Вызывает mpfi_div_2exp(value.backend().data(), value.backend().data(), -mpfr_get_emin())
2303 Возвращает value
```

<a id="sym-1703179"></a>

## std::numeric_limits::get_max

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 2305 · function

```
number_type std::numeric_limits::get_max()
```

AST · строки 2305–2310

```
2307 Объявляет — number_type value(0.5);
2308 Вызывает mpfi_mul_2exp(value.backend().data(), value.backend().data(), mpfr_get_emax())
2309 Возвращает value
```

<a id="sym-1703180"></a>

## std::numeric_limits::get_epsilon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 2311 · function

```
number_type std::numeric_limits::get_epsilon()
```

AST · строки 2311–2316

```
2313 Объявляет — number_type value(1);
2314 Вызывает mpfi_div_2exp(value.backend().data(), value.backend().data(), std::numeric_limits<number_type>::digits - 1)
2315 Возвращает value
```

<a id="sym-1703181"></a>

## std::numeric_limits::get_infinity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 2317 · function

```
number_type std::numeric_limits::get_infinity()
```

AST · строки 2317–2324

```
2319 Объявляет — number_type value;
2320 Объявляет — boost::multiprecision::mpfr_float_backend<Digits10> t;
2321 Вызывает mpfr_set_inf(t.data(), 1)
2322 Вызывает mpfi_set_fr(value.backend().data(), t.data())
2323 Возвращает value
```

<a id="sym-1703182"></a>

## std::numeric_limits::get_quiet_NaN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 2325 · function

```
number_type std::numeric_limits::get_quiet_NaN()
```

AST · строки 2325–2332

```
2327 Объявляет — number_type value;
2328 Объявляет — boost::multiprecision::mpfr_float_backend<Digits10> t;
2329 Вызывает mpfr_set_nan(t.data())
2330 Вызывает mpfi_set_fr(value.backend().data(), t.data())
2331 Возвращает value
```

<a id="sym-1703183"></a>

## std::numeric_limits::number_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 2336 · function

```
std::numeric_limits::number_type(min)
```

AST · строки 2336–2340

```
2338 Объявляет — static number_type value{get_min()};
2339 Возвращает value
```

<a id="sym-1703184"></a>

## std::numeric_limits::number_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 2341 · function

```
std::numeric_limits::number_type(max)
```

AST · строки 2341–2345

```
2343 Объявляет — static number_type value{get_max()};
2344 Возвращает value
```

<a id="sym-1703185"></a>

## std::numeric_limits::lowest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 2346 · function

```
number_type std::numeric_limits::lowest()
```

AST · строки 2346–2349

```
2348 Возвращает -(max)()
```

<a id="sym-1703186"></a>

## std::numeric_limits::epsilon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 2358 · function

```
number_type std::numeric_limits::epsilon()
```

AST · строки 2358–2362

```
2360 Объявляет — static number_type value{get_epsilon()};
2361 Возвращает value
```

<a id="sym-1703187"></a>

## std::numeric_limits::round_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 2364 · function

```
number_type std::numeric_limits::round_error()
```

AST · строки 2364–2367

```
2366 Возвращает 0.5
```

<a id="sym-1703188"></a>

## std::numeric_limits::infinity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 2384 · function

```
number_type std::numeric_limits::infinity()
```

AST · строки 2384–2388

```
2386 Объявляет — static number_type value{get_infinity()};
2387 Возвращает value
```

<a id="sym-1703189"></a>

## std::numeric_limits::quiet_NaN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 2389 · function

```
number_type std::numeric_limits::quiet_NaN()
```

AST · строки 2389–2393

```
2391 Объявляет — static number_type value{get_quiet_NaN()};
2392 Возвращает value
```

<a id="sym-1703190"></a>

## std::numeric_limits::signaling_NaN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 2394 · function

```
number_type std::numeric_limits::signaling_NaN()
```

Возвращает результат number_type с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2394–2397

```
2396 Возвращает number_type(0)
```

<a id="sym-1703191"></a>

## std::numeric_limits::denorm_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 2398 · function

```
number_type std::numeric_limits::denorm_min()
```

AST · строки 2398–2398

```
2398 Возвращает (min)()
```

<a id="sym-1703192"></a>

## std::numeric_limits::number_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 2466 · function

```
std::numeric_limits::number_type(min)
```

Возвращает результат number_type с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2466–2466

```
2466 Возвращает number_type(0)
```

<a id="sym-1703193"></a>

## std::numeric_limits::number_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 2467 · function

```
std::numeric_limits::number_type(max)
```

Возвращает результат number_type с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2467–2467

```
2467 Возвращает number_type(0)
```

<a id="sym-1703194"></a>

## std::numeric_limits::lowest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 2468 · function

```
number_type std::numeric_limits::lowest()
```

Возвращает результат number_type с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2468–2468

```
2468 Возвращает number_type(0)
```

<a id="sym-1703195"></a>

## std::numeric_limits::epsilon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 2476 · function

```
number_type std::numeric_limits::epsilon()
```

Возвращает результат number_type с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2476–2476

```
2476 Возвращает number_type(0)
```

<a id="sym-1703196"></a>

## std::numeric_limits::round_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 2477 · function

```
number_type std::numeric_limits::round_error()
```

Возвращает результат number_type с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2477–2477

```
2477 Возвращает number_type(0)
```

<a id="sym-1703197"></a>

## std::numeric_limits::infinity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 2494 · function

```
number_type std::numeric_limits::infinity()
```

Возвращает результат number_type с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2494–2494

```
2494 Возвращает number_type(0)
```

<a id="sym-1703198"></a>

## std::numeric_limits::quiet_NaN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 2495 · function

```
number_type std::numeric_limits::quiet_NaN()
```

Возвращает результат number_type с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2495–2495

```
2495 Возвращает number_type(0)
```

<a id="sym-1703199"></a>

## std::numeric_limits::signaling_NaN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 2496 · function

```
number_type std::numeric_limits::signaling_NaN()
```

Возвращает результат number_type с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2496–2496

```
2496 Возвращает number_type(0)
```

<a id="sym-1703200"></a>

## std::numeric_limits::denorm_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 2497 · function

```
number_type std::numeric_limits::denorm_min()
```

Возвращает результат number_type с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2497–2497

```
2497 Возвращает number_type(0)
```

<a id="sym-1703201"></a>

## boost::multiprecision::backends::detail::mpfr_cleanup::initializer::initializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 61 · function

```
boost::multiprecision::backends::detail::mpfr_cleanup::initializer::initializer()
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-1703202"></a>

## boost::multiprecision::backends::detail::mpfr_cleanup::initializer::~initializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 62 · function

```
boost::multiprecision::backends::detail::mpfr_cleanup::initializer::~initializer()
```

Передаёт управление mpfr_free_cache без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 62–62

```
62 Вызывает mpfr_free_cache()
```

<a id="sym-1703203"></a>

## boost::multiprecision::backends::detail::mpfr_cleanup::initializer::force_instantiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 63 · function

```
void boost::multiprecision::backends::detail::mpfr_cleanup::initializer::force_instantiate() const
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-1703204"></a>

## boost::multiprecision::backends::detail::mpfr_cleanup::thread_initializer::thread_initializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 68 · function

```
boost::multiprecision::backends::detail::mpfr_cleanup::thread_initializer::thread_initializer()
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-1703205"></a>

## boost::multiprecision::backends::detail::mpfr_cleanup::thread_initializer::~thread_initializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 69 · function

```
boost::multiprecision::backends::detail::mpfr_cleanup::thread_initializer::~thread_initializer()
```

Передаёт управление mpfr_free_cache2 с аргументами MPFR_FREE_LOCAL_CACHE. Сам вызов записан как отдельная инструкция.

AST · строки 69–69

```
69 Вызывает mpfr_free_cache2(MPFR_FREE_LOCAL_CACHE)
```

<a id="sym-1703206"></a>

## boost::multiprecision::backends::detail::mpfr_cleanup::thread_initializer::force_instantiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 70 · function

```
void boost::multiprecision::backends::detail::mpfr_cleanup::thread_initializer::force_instantiate() const
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-1703207"></a>

## boost::multiprecision::backends::detail::mpfr_cleanup::force_instantiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 74 · function

```
void boost::multiprecision::backends::detail::mpfr_cleanup::force_instantiate()
```

AST с фрагментами · строки 74–81

```
76 Ветка препроцессора — #if MPFR_VERSION_MAJOR >= 4
77   Объявляет — static const BOOST_MP_THREAD_LOCAL thread_initializer thread_init;
78   Вызывает thread_init.force_instantiate()
80 Вызывает init.force_instantiate()
```

<a id="sym-1703208"></a>

## boost::multiprecision::backends::detail::mpfr_copy_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 87 · function

```
void boost::multiprecision::backends::detail::mpfr_copy_precision(mpfr_t dest,const mpfr_t src)
```

AST · строки 87–93

```
89 Объявляет — mpfr_prec_t p_dest = mpfr_get_prec(dest);
90 Объявляет — mpfr_prec_t p_src = mpfr_get_prec(src);
91 Если (p_dest != p_src)
92   Вызывает mpfr_set_prec(dest, p_src)
```

<a id="sym-1703209"></a>

## boost::multiprecision::backends::detail::mpfr_copy_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 94 · function

```
void boost::multiprecision::backends::detail::mpfr_copy_precision(mpfr_t dest,const mpfr_t src1,const mpfr_t src2)
```

AST · строки 94–103

```
96 Объявляет — mpfr_prec_t p_dest = mpfr_get_prec(dest);
97 Объявляет — mpfr_prec_t p_src1 = mpfr_get_prec(src1);
98 Объявляет — mpfr_prec_t p_src2 = mpfr_get_prec(src2);
99 Если (p_src2 > p_src1)
100   Записывает в p_src1 значение p_src2
101 Если (p_dest != p_src1)
102   Вызывает mpfr_set_prec(dest, p_src1)
```

<a id="sym-1703210"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::mpfr_float_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 121 · function

```
boost::multiprecision::backends::detail::mpfr_float_imp::mpfr_float_imp()
```

AST · строки 121–125

```
123 Вызывает mpfr_init2(m_data, static_cast<mpfr_prec_t>(multiprecision::detail::digits10_2_2(digits10 ? digits10 : static_cast<unsigned>(get_default_precision()))))
124 Вызывает mpfr_set_ui(m_data, 0u, GMP_RNDN)
```

<a id="sym-1703211"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::mpfr_float_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 126 · function

```
boost::multiprecision::backends::detail::mpfr_float_imp::mpfr_float_imp(unsigned digits2)
```

AST · строки 126–130

```
128 Вызывает mpfr_init2(m_data, digits2)
129 Вызывает mpfr_set_ui(m_data, 0u, GMP_RNDN)
```

<a id="sym-1703212"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::mpfr_float_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 132 · function

```
boost::multiprecision::backends::detail::mpfr_float_imp::mpfr_float_imp(const mpfr_float_imp & o)
```

AST · строки 132–137

```
134 Вызывает mpfr_init2(m_data, preserve_source_precision() ? mpfr_get_prec(o.data()) : static_cast<mpfr_prec_t>(boost::multiprecision::detail::digits10_2_2(get_default_precision())))
135 Если (o.m_data[0]._mpfr_d)
136   Вызывает mpfr_set(m_data, o.m_data, GMP_RNDN)
```

<a id="sym-1703213"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::mpfr_float_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 139 · function

```
boost::multiprecision::backends::detail::mpfr_float_imp::mpfr_float_imp(mpfr_float_imp && o)
```

AST · строки 139–154

```
141 Объявляет — mpfr_prec_t binary_default_precision = static_cast<mpfr_prec_t>(boost::multiprecision::detail::digits10_2_2(get_default_precision()));
142 Если ((this->get_default_options() != variable_precision_options::preserve_target_precision) || (mpfr_get_prec(o.data()) == binary_default_precision))
144   Записывает в m_data[0] значение o.m_data[0]
145   Записывает в o.m_data[0]._mpfr_d значение nullptr
147 Иначе
150   Вызывает mpfr_init2(m_data, binary_default_precision)
151   Если (o.m_data[0]._mpfr_d)
152     Вызывает mpfr_set(m_data, o.m_data, GMP_RNDN)
```

<a id="sym-1703214"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 155 · function

```
mpfr_float_imp & boost::multiprecision::backends::detail::mpfr_float_imp::operator =(const mpfr_float_imp & o)
```

Границы Ctags · строки 155–170

```
157 Если ((o.m_data[0]._mpfr_d) && (this != &o))
159   Если (m_data[0]._mpfr_d == nullptr)
161     Вызывает mpfr_init2(m_data, preserve_source_precision() ? static_cast<mpfr_prec_t>(mpfr_get_prec(o.m_data)) : static_cast<mpfr_prec_t>(boost::multiprecision::detail::digits10_2_2(get_default_precision())))
163   Иначе
163     Если (preserve_source_precision() && (mpfr_get_prec(o.data()) != mpfr_get_prec(data())))
165       Вызывает mpfr_set_prec(m_data, mpfr_get_prec(o.m_data))
167   Вызывает mpfr_set(m_data, o.m_data, GMP_RNDN)
169 Возвращает *this
```

<a id="sym-1703215"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 172 · function

```
mpfr_float_imp & boost::multiprecision::backends::detail::mpfr_float_imp::operator =(mpfr_float_imp && o)
```

Границы Ctags · строки 172–179

```
174 Если ((this->get_default_options() != variable_precision_options::preserve_target_precision) || (mpfr_get_prec(o.data()) == mpfr_get_prec(data())))
175   Вызывает mpfr_swap(m_data, o.m_data)
176 Иначе
177   Записывает в *this значение static_cast<const mpfr_float_imp&>(o)
178 Возвращает *this
```

<a id="sym-1703216"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 182 · function

```
mpfr_float_imp & boost::multiprecision::backends::detail::mpfr_float_imp::operator =(unsigned long long i)
```

Границы Ctags · строки 182–188

```
184 Если (m_data[0]._mpfr_d == nullptr)
185   Вызывает mpfr_init2(m_data, multiprecision::detail::digits10_2_2(digits10 ? digits10 : static_cast<unsigned>(get_default_precision())))
186 Вызывает mpfr_set_uj(m_data, i, GMP_RNDN)
187 Возвращает *this
```

<a id="sym-1703217"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 189 · function

```
mpfr_float_imp & boost::multiprecision::backends::detail::mpfr_float_imp::operator =(long long i)
```

Границы Ctags · строки 189–195

```
191 Если (m_data[0]._mpfr_d == nullptr)
192   Вызывает mpfr_init2(m_data, multiprecision::detail::digits10_2_2(digits10 ? digits10 : static_cast<unsigned>(get_default_precision())))
193 Вызывает mpfr_set_sj(m_data, i, GMP_RNDN)
194 Возвращает *this
```

<a id="sym-1703218"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 197 · function

```
mpfr_float_imp & boost::multiprecision::backends::detail::mpfr_float_imp::operator =(unsigned long long i)
```

Границы Ctags · строки 197–217

```
199 Если (m_data[0]._mpfr_d == nullptr)
200   Вызывает mpfr_init2(m_data, multiprecision::detail::digits10_2_2(digits10 ? digits10 : static_cast<unsigned>(get_default_precision())))
201 Объявляет — unsigned long long mask = ((((1uLL << (std::numeric_limits<unsigned long>::digits - 1)) - 1) << 1) | 1uLL);
202 Объявляет — unsigned shift = 0;
203 Объявляет — mpfr_t t;
204 Вызывает mpfr_init2(t, (std::max)(static_cast<mpfr_prec_t>(std::numeric_limits<unsigned long long>::digits), static_cast<mpfr_prec_t>(mpfr_get_prec(m_data))))
205 Вызывает mpfr_set_ui(m_data, 0, GMP_RNDN)
206 Цикл с условием — while (i)
208   Вызывает mpfr_set_ui(t, static_cast<unsigned long>(i & mask), GMP_RNDN)
209   Если (shift)
210     Вызывает mpfr_mul_2exp(t, t, shift, GMP_RNDN)
211   Вызывает mpfr_add(m_data, m_data, t, GMP_RNDN)
212   Обновляет shift операцией += с std::numeric_limits<unsigned long>::digits
213   Обновляет i операцией >>= с std::numeric_limits<unsigned long>::digits
215 Вызывает mpfr_clear(t)
216 Возвращает *this
```

<a id="sym-1703219"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 218 · function

```
mpfr_float_imp & boost::multiprecision::backends::detail::mpfr_float_imp::operator =(long long i)
```

Границы Ctags · строки 218–227

```
220 Если (m_data[0]._mpfr_d == nullptr)
221   Вызывает mpfr_init2(m_data, multiprecision::detail::digits10_2_2(digits10 ? digits10 : static_cast<unsigned>(get_default_precision())))
222 Объявляет — bool neg = i < 0;
223 Записывает в *this значение boost::multiprecision::detail::unsigned_abs(i)
224 Если (neg)
225   Вызывает mpfr_neg(m_data, m_data, GMP_RNDN)
226 Возвращает *this
```

<a id="sym-1703220"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 231 · function

```
mpfr_float_imp & boost::multiprecision::backends::detail::mpfr_float_imp::operator =(uint128_type i)
```

Границы Ctags · строки 231–251

```
233 Если (m_data[0]._mpfr_d == nullptr)
234   Вызывает mpfr_init2(m_data, multiprecision::detail::digits10_2_2(digits10 ? digits10 : static_cast<unsigned>(get_default_precision())))
235 Объявляет — unsigned long long mask = ((((1uLL << (std::numeric_limits<unsigned long>::digits - 1)) - 1) << 1) | 1uLL);
236 Объявляет — unsigned shift = 0;
237 Объявляет — mpfr_t t;
238 Вызывает mpfr_init2(t, (std::max)(static_cast<mpfr_prec_t>(std::numeric_limits<unsigned long long>::digits), static_cast<mpfr_prec_t>(mpfr_get_prec(m_data))))
239 Вызывает mpfr_set_ui(m_data, 0, GMP_RNDN)
240 Цикл с условием — while (i)
242   Вызывает mpfr_set_ui(t, static_cast<unsigned long>(i & mask), GMP_RNDN)
243   Если (shift)
244     Вызывает mpfr_mul_2exp(t, t, shift, GMP_RNDN)
245   Вызывает mpfr_add(m_data, m_data, t, GMP_RNDN)
246   Обновляет shift операцией += с std::numeric_limits<unsigned long>::digits
247   Обновляет i операцией >>= с std::numeric_limits<unsigned long>::digits
249 Вызывает mpfr_clear(t)
250 Возвращает *this
```

<a id="sym-1703221"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 252 · function

```
mpfr_float_imp & boost::multiprecision::backends::detail::mpfr_float_imp::operator =(int128_type i)
```

Границы Ctags · строки 252–261

```
254 Если (m_data[0]._mpfr_d == nullptr)
255   Вызывает mpfr_init2(m_data, multiprecision::detail::digits10_2_2(digits10 ? digits10 : static_cast<unsigned>(get_default_precision())))
256 Объявляет — bool neg = i < 0;
257 Записывает в *this значение boost::multiprecision::detail::unsigned_abs(i)
258 Если (neg)
259   Вызывает mpfr_neg(m_data, m_data, GMP_RNDN)
260 Возвращает *this
```

<a id="sym-1703222"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 263 · function

```
mpfr_float_imp & boost::multiprecision::backends::detail::mpfr_float_imp::operator =(unsigned long i)
```

Границы Ctags · строки 263–269

```
265 Если (m_data[0]._mpfr_d == nullptr)
266   Вызывает mpfr_init2(m_data, multiprecision::detail::digits10_2_2(digits10 ? digits10 : static_cast<unsigned>(get_default_precision())))
267 Вызывает mpfr_set_ui(m_data, i, GMP_RNDN)
268 Возвращает *this
```

<a id="sym-1703223"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 270 · function

```
mpfr_float_imp & boost::multiprecision::backends::detail::mpfr_float_imp::operator =(long i)
```

Границы Ctags · строки 270–276

```
272 Если (m_data[0]._mpfr_d == nullptr)
273   Вызывает mpfr_init2(m_data, multiprecision::detail::digits10_2_2(digits10 ? digits10 : static_cast<unsigned>(get_default_precision())))
274 Вызывает mpfr_set_si(m_data, i, GMP_RNDN)
275 Возвращает *this
```

<a id="sym-1703224"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 277 · function

```
mpfr_float_imp & boost::multiprecision::backends::detail::mpfr_float_imp::operator =(double d)
```

Границы Ctags · строки 277–283

```
279 Если (m_data[0]._mpfr_d == nullptr)
280   Вызывает mpfr_init2(m_data, static_cast<mpfr_prec_t>(multiprecision::detail::digits10_2_2(digits10 ? digits10 : static_cast<unsigned>(get_default_precision()))))
281 Вызывает mpfr_set_d(m_data, d, GMP_RNDN)
282 Возвращает *this
```

<a id="sym-1703225"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 284 · function

```
mpfr_float_imp & boost::multiprecision::backends::detail::mpfr_float_imp::operator =(long double a)
```

Границы Ctags · строки 284–290

```
286 Если (m_data[0]._mpfr_d == nullptr)
287   Вызывает mpfr_init2(m_data, multiprecision::detail::digits10_2_2(digits10 ? digits10 : static_cast<unsigned>(get_default_precision())))
288 Вызывает mpfr_set_ld(m_data, a, GMP_RNDN)
289 Возвращает *this
```

<a id="sym-1703226"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 292 · function

```
mpfr_float_imp & boost::multiprecision::backends::detail::mpfr_float_imp::operator =(float128_type a)
```

Границы Ctags с фрагментами · строки 292–347

```
294 Объявляет — BOOST_MP_FLOAT128_USING if (m_data[0]._mpfr_d == nullptr)
296 Вызывает mpfr_init2(m_data, multiprecision::detail::digits10_2_2(digits10 ? digits10 : static_cast<unsigned>(get_default_precision())))
298 Если (a == 0)
300   Вызывает mpfr_set_si(m_data, 0, GMP_RNDN)
301   Возвращает *this
304 Если (a == 1)
306   Вызывает mpfr_set_si(m_data, 1, GMP_RNDN)
307   Возвращает *this
310 Если (BOOST_MP_ISINF(a))
312   Вызывает mpfr_set_inf(m_data, a < 0 ? -1 : 1)
313   Возвращает *this
315 Если (BOOST_MP_ISNAN(a))
317   Вызывает mpfr_set_nan(m_data)
318   Возвращает *this
321 Объявляет — int e;
322 Объявляет — float128_type f, term;
323 Вызывает mpfr_set_ui(m_data, 0u, GMP_RNDN)
325 Записывает в f значение frexp(a, &e)
327 Объявляет — constexpr const int shift = std::numeric_limits<int>::digits - 1;
329 Цикл с условием — while (f)
332   Записывает в f значение ldexp(f, shift)
333   Записывает в term значение floor(f)
334   Обновляет e операцией -= с shift
335   Вызывает mpfr_mul_2exp(m_data, m_data, shift, GMP_RNDN)
336   Если (term > 0)
337     Вызывает mpfr_add_ui(m_data, m_data, static_cast<unsigned>(term), GMP_RNDN)
338   Иначе
339     Вызывает mpfr_sub_ui(m_data, m_data, static_cast<unsigned>(-term), GMP_RNDN)
340   Обновляет f операцией -= с term
342 Если (e > 0)
343   Вызывает mpfr_mul_2exp(m_data, m_data, e, GMP_RNDN)
344 Иначе
344   Если (e < 0)
345     Вызывает mpfr_div_2exp(m_data, m_data, -e, GMP_RNDN)
346 Возвращает *this
```

<a id="sym-1703227"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 349 · function

```
mpfr_float_imp & boost::multiprecision::backends::detail::mpfr_float_imp::operator =(const char * s)
```

Границы Ctags · строки 349–358

```
351 Если (m_data[0]._mpfr_d == nullptr)
352   Вызывает mpfr_init2(m_data, static_cast<mpfr_prec_t>(multiprecision::detail::digits10_2_2(digits10 ? digits10 : static_cast<unsigned>(get_default_precision()))))
353 Если (mpfr_set_str(m_data, s, 10, GMP_RNDN) != 0)
355   Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error(std::string("Unable to parse string \"") + s + std::string("\"as a valid floating point number.")))
357 Возвращает *this
```

<a id="sym-1703228"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 359 · function

```
void boost::multiprecision::backends::detail::mpfr_float_imp::swap(mpfr_float_imp & o)
```

Передаёт управление mpfr_swap с аргументами m_data, o.m_data. Сам вызов записан как отдельная инструкция.

AST · строки 359–362

```
361 Вызывает mpfr_swap(m_data, o.m_data)
```

<a id="sym-1703229"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 363 · function

```
std::string boost::multiprecision::backends::detail::mpfr_float_imp::str(std::streamsize digits,std::ios_base::fmtflags f) const
```

AST · строки 363–490

```
365 Вызывает BOOST_MP_ASSERT(m_data[0]._mpfr_d)
367 Объявляет — bool scientific = (f & std::ios_base::scientific) == std::ios_base::scientific;
368 Объявляет — bool fixed = (f & std::ios_base::fixed) == std::ios_base::fixed;
370 Объявляет — std::streamsize org_digits(digits);
372 Если (scientific && digits)
373   Операция — ++digits
375 Объявляет — std::string result;
376 Объявляет — mp_exp_t e;
377 Если (mpfr_inf_p(m_data))
379   Если (mpfr_sgn(m_data) < 0)
380     Записывает в result значение "-inf"
381   Иначе
381     Если (f & std::ios_base::showpos)
382       Записывает в result значение "+inf"
383     Иначе
384       Записывает в result значение "inf"
385   Возвращает result
387 Если (mpfr_nan_p(m_data))
389   Записывает в result значение "nan"
390   Возвращает result
392 Если (mpfr_zero_p(m_data))
394   Записывает в e значение 0
395   Если (mpfr_signbit(m_data))
396     Записывает в result значение "-0"
397   Иначе
398     Записывает в result значение "0"
400 Иначе
400   Если (fixed)
403     Объявляет — char* ps = mpfr_get_str(nullptr, &e, 10, static_cast<std::size_t>(digits), m_data, GMP_RNDN);
404     Операция — --e
405     Вызывает mpfr_free_str(ps)
406     Обновляет digits операцией += с e + 1
407     Если (digits == 0)
411       Записывает в ps значение mpfr_get_str(nullptr, &e, 10, 0, m_data, GMP_RNDN)
412       Операция — --e
413       Объявляет — unsigned offset = *ps == '-' ? 1 : 0;
414       Если (ps[offset] > '5')
416         Операция — ++e
417         Записывает в ps[offset] значение '1'
418         Записывает в ps[offset + 1] значение 0
420       Иначе
420         Если (ps[offset] == '5')
422           Объявляет — unsigned i = offset + 1;
423           Объявляет — bool round_up = false;
424           Цикл с условием — while (ps[i] != 0)
426             Если (ps[i] != '0')
428               Записывает в round_up значение true
429               Выходит из ближайшего цикла или switch — break;
431             Операция — ++i
433           Если (round_up)
435             Операция — ++e
436             Записывает в ps[offset] значение '1'
437             Записывает в ps[offset + 1] значение 0
439           Иначе
441             Записывает в ps[offset] значение '0'
442             Записывает в ps[offset + 1] значение 0
445         Иначе
447           Записывает в ps[offset] значение '0'
448           Записывает в ps[offset + 1] значение 0
451     Иначе
451       Если (digits > 0)
453         Объявляет — mp_exp_t old_e = e;
454         Записывает в ps значение mpfr_get_str(nullptr, &e, 10, static_cast<std::size_t>(digits), m_data, GMP_RNDN)
455         Операция — --e
456         Если (old_e > e)
462           Вызывает mpfr_free_str(ps)
463           Обновляет digits операцией -= с old_e - e
464           Записывает в ps значение mpfr_get_str(nullptr, &e, 10, static_cast<std::size_t>(digits), m_data, GMP_RNDN)
465           Операция — --e
468       Иначе
470         Записывает в ps значение mpfr_get_str(nullptr, &e, 10, 1, m_data, GMP_RNDN)
471         Операция — --e
472         Объявляет — unsigned offset = *ps == '-' ? 1 : 0;
473         Записывает в ps[offset] значение '0'
474         Записывает в ps[offset + 1] значение 0
476     Записывает в result значение ps ? ps : "0"
477     Если (ps)
478       Вызывает mpfr_free_str(ps)
480   Иначе
482     Объявляет — char* ps = mpfr_get_str(nullptr, &e, 10, static_cast<std::size_t>(digits), m_data, GMP_RNDN);
483     Операция — --e
484     Записывает в result значение ps ? ps : "0"
485     Если (ps)
486       Вызывает mpfr_free_str(ps)
488 Вызывает boost::multiprecision::detail::format_float_string(result, e, org_digits, f, 0 != mpfr_zero_p(m_data))
489 Возвращает result
```

<a id="sym-1703230"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::~mpfr_float_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 491 · function

```
boost::multiprecision::backends::detail::mpfr_float_imp::~mpfr_float_imp()
```

AST · строки 491–496

```
493 Если (m_data[0]._mpfr_d)
494   Вызывает mpfr_clear(m_data)
495 Вызывает detail::mpfr_cleanup<true>::force_instantiate()
```

<a id="sym-1703231"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 497 · function

```
void boost::multiprecision::backends::detail::mpfr_float_imp::negate()
```

AST · строки 497–501

```
499 Вызывает BOOST_MP_ASSERT(m_data[0]._mpfr_d)
500 Вызывает mpfr_neg(m_data, m_data, GMP_RNDN)
```

<a id="sym-1703232"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 503 · function

```
int boost::multiprecision::backends::detail::mpfr_float_imp::compare(const mpfr_float_backend<digits10,AllocationType> & o) const
```

AST · строки 503–507

```
505 Вызывает BOOST_MP_ASSERT(m_data[0]._mpfr_d && o.m_data[0]._mpfr_d)
506 Возвращает mpfr_cmp(m_data, o.m_data)
```

<a id="sym-1703233"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 508 · function

```
int boost::multiprecision::backends::detail::mpfr_float_imp::compare(long i) const
```

AST · строки 508–512

```
510 Вызывает BOOST_MP_ASSERT(m_data[0]._mpfr_d)
511 Возвращает mpfr_cmp_si(m_data, i)
```

<a id="sym-1703234"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 513 · function

```
int boost::multiprecision::backends::detail::mpfr_float_imp::compare(double i) const
```

AST · строки 513–517

```
515 Вызывает BOOST_MP_ASSERT(m_data[0]._mpfr_d)
516 Возвращает mpfr_cmp_d(m_data, i)
```

<a id="sym-1703235"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 518 · function

```
int boost::multiprecision::backends::detail::mpfr_float_imp::compare(long double i) const
```

AST · строки 518–522

```
520 Вызывает BOOST_MP_ASSERT(m_data[0]._mpfr_d)
521 Возвращает mpfr_cmp_ld(m_data, i)
```

<a id="sym-1703236"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 523 · function

```
int boost::multiprecision::backends::detail::mpfr_float_imp::compare(unsigned long i) const
```

AST · строки 523–527

```
525 Вызывает BOOST_MP_ASSERT(m_data[0]._mpfr_d)
526 Возвращает mpfr_cmp_ui(m_data, i)
```

<a id="sym-1703237"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 529 · function

```
int boost::multiprecision::backends::detail::mpfr_float_imp::compare(V v) const
```

AST · строки 529–534

```
531 Объявляет — mpfr_float_backend<digits10, allocate_dynamic> d(0uL, mpfr_get_prec(m_data));
532 Записывает в d значение v
533 Возвращает compare(d)
```

<a id="sym-1703238"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 535 · function

```
mpfr_t & boost::multiprecision::backends::detail::mpfr_float_imp::data()
```

Границы Ctags · строки 535–539

```
537 Вызывает BOOST_MP_ASSERT(m_data[0]._mpfr_d)
538 Возвращает m_data
```

<a id="sym-1703239"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 540 · function

```
const mpfr_t & boost::multiprecision::backends::detail::mpfr_float_imp::data() const
```

Границы Ctags · строки 540–544

```
542 Вызывает BOOST_MP_ASSERT(m_data[0]._mpfr_d)
543 Возвращает m_data
```

<a id="sym-1703240"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::get_global_default_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 548 · function

```
boost::multiprecision::detail::precision_type & boost::multiprecision::backends::detail::mpfr_float_imp::get_global_default_precision()
```

Границы Ctags · строки 548–552

```
550 Объявляет — static boost::multiprecision::detail::precision_type val(BOOST_MULTIPRECISION_MPFR_DEFAULT_PRECISION);
551 Возвращает val
```

<a id="sym-1703241"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::get_default_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 553 · function

```
unsigned & boost::multiprecision::backends::detail::mpfr_float_imp::get_default_precision()
```

Границы Ctags · строки 553–557

```
555 Объявляет — static BOOST_MP_THREAD_LOCAL unsigned val(get_global_default_precision());
556 Возвращает val
```

<a id="sym-1703242"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::get_global_default_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 559 · function

```
std::atomic<variable_precision_options> & boost::multiprecision::backends::detail::mpfr_float_imp::get_global_default_options()
```

Границы Ctags · строки 559–563

```
561 Объявляет — static std::atomic<variable_precision_options> val{variable_precision_options::preserve_related_precision};
562 Возвращает val
```

<a id="sym-1703243"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::get_global_default_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 565 · function

```
variable_precision_options & boost::multiprecision::backends::detail::mpfr_float_imp::get_global_default_options()
```

Границы Ctags · строки 565–569

```
567 Объявляет — static variable_precision_options val{variable_precision_options::preserve_related_precision};
568 Возвращает val
```

<a id="sym-1703244"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::get_default_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 571 · function

```
variable_precision_options & boost::multiprecision::backends::detail::mpfr_float_imp::get_default_options()
```

Границы Ctags с фрагментами · строки 571–575

```
573 Объявляет — static BOOST_MP_THREAD_LOCAL variable_precision_options val(get_global_default_options());
574 Возвращает val
```

<a id="sym-1703245"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::preserve_source_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 576 · function

```
bool boost::multiprecision::backends::detail::mpfr_float_imp::preserve_source_precision()
```

AST · строки 576–579

```
578 Возвращает get_default_options() >= variable_precision_options::preserve_source_precision
```

<a id="sym-1703246"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::~mpfr_float_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 603 · function

```
boost::multiprecision::backends::detail::mpfr_float_imp::~mpfr_float_imp()
```

AST · строки 603–606

```
605 Вызывает detail::mpfr_cleanup<true>::force_instantiate()
```

<a id="sym-1703247"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::mpfr_float_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 607 · function

```
boost::multiprecision::backends::detail::mpfr_float_imp::mpfr_float_imp()
```

AST · строки 607–612

```
609 Вызывает mpfr_custom_init(m_buffer, digits2)
610 Вызывает mpfr_custom_init_set(m_data, MPFR_NAN_KIND, 0, digits2, m_buffer)
611 Вызывает mpfr_set_ui(m_data, 0u, GMP_RNDN)
```

<a id="sym-1703248"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::mpfr_float_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 614 · function

```
boost::multiprecision::backends::detail::mpfr_float_imp::mpfr_float_imp(const mpfr_float_imp & o)
```

AST · строки 614–619

```
616 Вызывает mpfr_custom_init(m_buffer, digits2)
617 Вызывает mpfr_custom_init_set(m_data, MPFR_NAN_KIND, 0, digits2, m_buffer)
618 Вызывает mpfr_set(m_data, o.m_data, GMP_RNDN)
```

<a id="sym-1703249"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 620 · function

```
mpfr_float_imp & boost::multiprecision::backends::detail::mpfr_float_imp::operator =(const mpfr_float_imp & o)
```

Границы Ctags · строки 620–624

```
622 Вызывает mpfr_set(m_data, o.m_data, GMP_RNDN)
623 Возвращает *this
```

<a id="sym-1703250"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 627 · function

```
mpfr_float_imp & boost::multiprecision::backends::detail::mpfr_float_imp::operator =(unsigned long long i)
```

Границы Ctags · строки 627–631

```
629 Вызывает mpfr_set_uj(m_data, i, GMP_RNDN)
630 Возвращает *this
```

<a id="sym-1703251"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 632 · function

```
mpfr_float_imp & boost::multiprecision::backends::detail::mpfr_float_imp::operator =(long long i)
```

Границы Ctags · строки 632–636

```
634 Вызывает mpfr_set_sj(m_data, i, GMP_RNDN)
635 Возвращает *this
```

<a id="sym-1703252"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 638 · function

```
mpfr_float_imp & boost::multiprecision::backends::detail::mpfr_float_imp::operator =(unsigned long long i)
```

Границы Ctags · строки 638–657

```
640 Объявляет — unsigned long long mask = ((((1uLL << (std::numeric_limits<unsigned long>::digits - 1)) - 1) << 1) | 1uL);
641 Объявляет — unsigned shift = 0;
642 Объявляет — mpfr_t t;
643 Объявляет — mp_limb_t t_limbs[limb_count];
644 Вызывает mpfr_custom_init(t_limbs, digits2)
645 Вызывает mpfr_custom_init_set(t, MPFR_NAN_KIND, 0, digits2, t_limbs)
646 Вызывает mpfr_set_ui(m_data, 0, GMP_RNDN)
647 Цикл с условием — while (i)
649   Вызывает mpfr_set_ui(t, static_cast<unsigned long>(i & mask), GMP_RNDN)
650   Если (shift)
651     Вызывает mpfr_mul_2exp(t, t, shift, GMP_RNDN)
652   Вызывает mpfr_add(m_data, m_data, t, GMP_RNDN)
653   Обновляет shift операцией += с std::numeric_limits<unsigned long>::digits
654   Обновляет i операцией >>= с std::numeric_limits<unsigned long>::digits
656 Возвращает *this
```

<a id="sym-1703253"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 658 · function

```
mpfr_float_imp & boost::multiprecision::backends::detail::mpfr_float_imp::operator =(long long i)
```

Границы Ctags · строки 658–665

```
660 Объявляет — bool neg = i < 0;
661 Записывает в *this значение boost::multiprecision::detail::unsigned_abs(i)
662 Если (neg)
663   Вызывает mpfr_neg(m_data, m_data, GMP_RNDN)
664 Возвращает *this
```

<a id="sym-1703254"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 669 · function

```
mpfr_float_imp & boost::multiprecision::backends::detail::mpfr_float_imp::operator =(uint128_type i)
```

Границы Ctags · строки 669–688

```
671 Объявляет — unsigned long long mask = ((((1uLL << (std::numeric_limits<unsigned long>::digits - 1)) - 1) << 1) | 1uL);
672 Объявляет — unsigned shift = 0;
673 Объявляет — mpfr_t t;
674 Объявляет — mp_limb_t t_limbs[limb_count];
675 Вызывает mpfr_custom_init(t_limbs, digits2)
676 Вызывает mpfr_custom_init_set(t, MPFR_NAN_KIND, 0, digits2, t_limbs)
677 Вызывает mpfr_set_ui(m_data, 0, GMP_RNDN)
678 Цикл с условием — while (i)
680   Вызывает mpfr_set_ui(t, static_cast<unsigned long>(i & mask), GMP_RNDN)
681   Если (shift)
682     Вызывает mpfr_mul_2exp(t, t, shift, GMP_RNDN)
683   Вызывает mpfr_add(m_data, m_data, t, GMP_RNDN)
684   Обновляет shift операцией += с std::numeric_limits<unsigned long>::digits
685   Обновляет i операцией >>= с std::numeric_limits<unsigned long>::digits
687 Возвращает *this
```

<a id="sym-1703255"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 689 · function

```
mpfr_float_imp & boost::multiprecision::backends::detail::mpfr_float_imp::operator =(int128_type i)
```

Границы Ctags · строки 689–696

```
691 Объявляет — bool neg = i < 0;
692 Записывает в *this значение boost::multiprecision::detail::unsigned_abs(i)
693 Если (neg)
694   Вызывает mpfr_neg(m_data, m_data, GMP_RNDN)
695 Возвращает *this
```

<a id="sym-1703256"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 698 · function

```
mpfr_float_imp & boost::multiprecision::backends::detail::mpfr_float_imp::operator =(unsigned long i)
```

Границы Ctags · строки 698–702

```
700 Вызывает mpfr_set_ui(m_data, i, GMP_RNDN)
701 Возвращает *this
```

<a id="sym-1703257"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 703 · function

```
mpfr_float_imp & boost::multiprecision::backends::detail::mpfr_float_imp::operator =(long i)
```

Границы Ctags · строки 703–707

```
705 Вызывает mpfr_set_si(m_data, i, GMP_RNDN)
706 Возвращает *this
```

<a id="sym-1703258"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 708 · function

```
mpfr_float_imp & boost::multiprecision::backends::detail::mpfr_float_imp::operator =(double d)
```

Границы Ctags · строки 708–712

```
710 Вызывает mpfr_set_d(m_data, d, GMP_RNDN)
711 Возвращает *this
```

<a id="sym-1703259"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 713 · function

```
mpfr_float_imp & boost::multiprecision::backends::detail::mpfr_float_imp::operator =(long double a)
```

Границы Ctags · строки 713–717

```
715 Вызывает mpfr_set_ld(m_data, a, GMP_RNDN)
716 Возвращает *this
```

<a id="sym-1703260"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 719 · function

```
mpfr_float_imp & boost::multiprecision::backends::detail::mpfr_float_imp::operator =(float128_type a)
```

Границы Ctags с фрагментами · строки 719–771

```
721 Объявляет — BOOST_MP_FLOAT128_USING if (a == 0)
724 Вызывает mpfr_set_si(m_data, 0, GMP_RNDN)
725 Возвращает *this
728 Если (a == 1)
730   Вызывает mpfr_set_si(m_data, 1, GMP_RNDN)
731   Возвращает *this
734 Если (BOOST_MP_ISINF(a))
736   Вызывает mpfr_set_inf(m_data, a < 0 ? -1 : 1)
737   Возвращает *this
739 Если (BOOST_MP_ISNAN(a))
741   Вызывает mpfr_set_nan(m_data)
742   Возвращает *this
745 Объявляет — int e;
746 Объявляет — float128_type f, term;
747 Вызывает mpfr_set_ui(m_data, 0u, GMP_RNDN)
749 Записывает в f значение frexp(a, &e)
751 Объявляет — constexpr const int shift = std::numeric_limits<int>::digits - 1;
753 Цикл с условием — while (f)
756   Записывает в f значение ldexp(f, shift)
757   Записывает в term значение floor(f)
758   Обновляет e операцией -= с shift
759   Вызывает mpfr_mul_2exp(m_data, m_data, shift, GMP_RNDN)
760   Если (term > 0)
761     Вызывает mpfr_add_ui(m_data, m_data, static_cast<unsigned>(term), GMP_RNDN)
762   Иначе
763     Вызывает mpfr_sub_ui(m_data, m_data, static_cast<unsigned>(-term), GMP_RNDN)
764   Обновляет f операцией -= с term
766 Если (e > 0)
767   Вызывает mpfr_mul_2exp(m_data, m_data, e, GMP_RNDN)
768 Иначе
768   Если (e < 0)
769     Вызывает mpfr_div_2exp(m_data, m_data, -e, GMP_RNDN)
770 Возвращает *this
```

<a id="sym-1703261"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 773 · function

```
mpfr_float_imp & boost::multiprecision::backends::detail::mpfr_float_imp::operator =(const char * s)
```

Границы Ctags · строки 773–780

```
775 Если (mpfr_set_str(m_data, s, 10, GMP_RNDN) != 0)
777   Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error(std::string("Unable to parse string \"") + s + std::string("\"as a valid floating point number.")))
779 Возвращает *this
```

<a id="sym-1703262"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 781 · function

```
void boost::multiprecision::backends::detail::mpfr_float_imp::swap(mpfr_float_imp & o)
```

AST · строки 781–787

```
784 Объявляет — mpfr_float_imp t(*this);
785 Записывает в *this значение o
786 Записывает в o значение t
```

<a id="sym-1703263"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 788 · function

```
std::string boost::multiprecision::backends::detail::mpfr_float_imp::str(std::streamsize digits,std::ios_base::fmtflags f) const
```

AST · строки 788–896

```
790 Вызывает BOOST_MP_ASSERT(m_data[0]._mpfr_d)
792 Объявляет — bool scientific = (f & std::ios_base::scientific) == std::ios_base::scientific;
793 Объявляет — bool fixed = (f & std::ios_base::fixed) == std::ios_base::fixed;
795 Объявляет — std::streamsize org_digits(digits);
797 Если (scientific && digits)
798   Операция — ++digits
800 Объявляет — std::string result;
801 Объявляет — mp_exp_t e;
802 Если (mpfr_inf_p(m_data))
804   Если (mpfr_sgn(m_data) < 0)
805     Записывает в result значение "-inf"
806   Иначе
806     Если (f & std::ios_base::showpos)
807       Записывает в result значение "+inf"
808     Иначе
809       Записывает в result значение "inf"
810   Возвращает result
812 Если (mpfr_nan_p(m_data))
814   Записывает в result значение "nan"
815   Возвращает result
817 Если (mpfr_zero_p(m_data))
819   Записывает в e значение 0
820   Записывает в result значение "0"
822 Иначе
824   Объявляет — char* ps = mpfr_get_str(nullptr, &e, 10, static_cast<std::size_t>(digits), m_data, GMP_RNDN);
825   Операция — --e
826   Если (fixed && e != -1)
829     Вызывает mpfr_free_str(ps)
830     Обновляет digits операцией += с e + 1
831     Если (digits == 0)
835       Записывает в ps значение mpfr_get_str(nullptr, &e, 10, 0, m_data, GMP_RNDN)
836       Операция — --e
837       Объявляет — unsigned offset = *ps == '-' ? 1 : 0;
838       Если (ps[offset] > '5')
840         Операция — ++e
841         Записывает в ps[offset] значение '1'
842         Записывает в ps[offset + 1] значение 0
844       Иначе
844         Если (ps[offset] == '5')
846           Объявляет — unsigned i = offset + 1;
847           Объявляет — bool round_up = false;
848           Цикл с условием — while (ps[i] != 0)
850             Если (ps[i] != '0')
852               Записывает в round_up значение true
853               Выходит из ближайшего цикла или switch — break;
856             Операция — ++i
858           Если (round_up)
860             Операция — ++e
861             Записывает в ps[offset] значение '1'
862             Записывает в ps[offset + 1] значение 0
864           Иначе
866             Записывает в ps[offset] значение '0'
867             Записывает в ps[offset + 1] значение 0
870         Иначе
872           Записывает в ps[offset] значение '0'
873           Записывает в ps[offset + 1] значение 0
876     Иначе
876       Если (digits > 0)
878         Записывает в ps значение mpfr_get_str(nullptr, &e, 10, static_cast<std::size_t>(digits), m_data, GMP_RNDN)
879         Операция — --e
881       Иначе
883         Записывает в ps значение mpfr_get_str(nullptr, &e, 10, 1, m_data, GMP_RNDN)
884         Операция — --e
885         Объявляет — unsigned offset = *ps == '-' ? 1 : 0;
886         Записывает в ps[offset] значение '0'
887         Записывает в ps[offset + 1] значение 0
890   Записывает в result значение ps ? ps : "0"
891   Если (ps)
892     Вызывает mpfr_free_str(ps)
894 Вызывает boost::multiprecision::detail::format_float_string(result, e, org_digits, f, 0 != mpfr_zero_p(m_data))
895 Возвращает result
```

<a id="sym-1703264"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 897 · function

```
void boost::multiprecision::backends::detail::mpfr_float_imp::negate()
```

Передаёт управление mpfr_neg с аргументами m_data, m_data, GMP_RNDN. Сам вызов записан как отдельная инструкция.

AST · строки 897–900

```
899 Вызывает mpfr_neg(m_data, m_data, GMP_RNDN)
```

<a id="sym-1703265"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 902 · function

```
int boost::multiprecision::backends::detail::mpfr_float_imp::compare(const mpfr_float_backend<digits10,AllocationType> & o) const
```

Возвращает результат mpfr_cmp с аргументами m_data, o.m_data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 902–905

```
904 Возвращает mpfr_cmp(m_data, o.m_data)
```

<a id="sym-1703266"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 906 · function

```
int boost::multiprecision::backends::detail::mpfr_float_imp::compare(long i) const
```

Возвращает результат mpfr_cmp_si с аргументами m_data, i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 906–909

```
908 Возвращает mpfr_cmp_si(m_data, i)
```

<a id="sym-1703267"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 910 · function

```
int boost::multiprecision::backends::detail::mpfr_float_imp::compare(unsigned long i) const
```

Возвращает результат mpfr_cmp_ui с аргументами m_data, i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 910–913

```
912 Возвращает mpfr_cmp_ui(m_data, i)
```

<a id="sym-1703268"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 914 · function

```
int boost::multiprecision::backends::detail::mpfr_float_imp::compare(double i) const
```

Возвращает результат mpfr_cmp_d с аргументами m_data, i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 914–917

```
916 Возвращает mpfr_cmp_d(m_data, i)
```

<a id="sym-1703269"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 918 · function

```
int boost::multiprecision::backends::detail::mpfr_float_imp::compare(long double i) const
```

Возвращает результат mpfr_cmp_ld с аргументами m_data, i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 918–921

```
920 Возвращает mpfr_cmp_ld(m_data, i)
```

<a id="sym-1703270"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 923 · function

```
int boost::multiprecision::backends::detail::mpfr_float_imp::compare(V v) const
```

AST · строки 923–928

```
925 Объявляет — mpfr_float_backend<digits10, allocate_stack> d;
926 Записывает в d значение v
927 Возвращает compare(d)
```

<a id="sym-1703271"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 929 · function

```
mpfr_t & boost::multiprecision::backends::detail::mpfr_float_imp::data()
```

Границы Ctags · строки 929–932

```
931 Возвращает m_data
```

<a id="sym-1703272"></a>

## boost::multiprecision::backends::detail::mpfr_float_imp::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 933 · function

```
const mpfr_t & boost::multiprecision::backends::detail::mpfr_float_imp::data() const
```

Границы Ctags · строки 933–936

```
935 Возвращает m_data
```

<a id="sym-1703273"></a>

## boost::multiprecision::backends::mpfr_float_backend::mpfr_float_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 952 · function

```
boost::multiprecision::backends::mpfr_float_backend::mpfr_float_backend()
```

AST · строки 952–952

```
952 Инициализирует — : detail::mpfr_float_imp<digits10, AllocationType>()
952 Пустое тело функции.
```

<a id="sym-1703274"></a>

## boost::multiprecision::backends::mpfr_float_backend::mpfr_float_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 953 · function

```
boost::multiprecision::backends::mpfr_float_backend::mpfr_float_backend(const mpfr_float_backend & o)
```

AST · строки 953–953

```
953 Инициализирует — : detail::mpfr_float_imp<digits10, AllocationType>(o)
953 Пустое тело функции.
```

<a id="sym-1703275"></a>

## boost::multiprecision::backends::mpfr_float_backend::mpfr_float_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 955 · function

```
boost::multiprecision::backends::mpfr_float_backend::mpfr_float_backend(mpfr_float_backend && o)
```

AST · строки 955–956

```
955 Инициализирует — : detail::mpfr_float_imp<digits10, AllocationType>(static_cast<detail::mpfr_float_imp<digits10, AllocationType>&&>(o))
956 Пустое тело функции.
```

<a id="sym-1703276"></a>

## boost::multiprecision::backends::mpfr_float_backend::mpfr_float_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 958 · function

```
boost::multiprecision::backends::mpfr_float_backend::mpfr_float_backend(const mpfr_float_backend<D,AT> & val,typename std::enable_if<D<=digits10>::type * =nullptr)
```

AST · строки 958–962

```
959 Инициализирует — : detail::mpfr_float_imp<digits10, AllocationType>()
961 Вызывает mpfr_set(this->m_data, val.data(), GMP_RNDN)
```

<a id="sym-1703277"></a>

## boost::multiprecision::backends::mpfr_float_backend::mpfr_float_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 964 · function

```
boost::multiprecision::backends::mpfr_float_backend::mpfr_float_backend(const mpfr_float_backend<D,AT> & val,typename std::enable_if<!(D<=digits10)>::type * =nullptr)
```

AST · строки 964–968

```
965 Инициализирует — : detail::mpfr_float_imp<digits10, AllocationType>()
967 Вызывает mpfr_set(this->m_data, val.data(), GMP_RNDN)
```

<a id="sym-1703278"></a>

## boost::multiprecision::backends::mpfr_float_backend::mpfr_float_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 970 · function

```
boost::multiprecision::backends::mpfr_float_backend::mpfr_float_backend(const gmp_float<D> & val,typename std::enable_if<D<=digits10>::type * =nullptr)
```

AST · строки 970–974

```
971 Инициализирует — : detail::mpfr_float_imp<digits10, AllocationType>()
973 Вызывает mpfr_set_f(this->m_data, val.data(), GMP_RNDN)
```

<a id="sym-1703279"></a>

## boost::multiprecision::backends::mpfr_float_backend::mpfr_float_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 976 · function

```
boost::multiprecision::backends::mpfr_float_backend::mpfr_float_backend(const gmp_float<D> & val,typename std::enable_if<!(D<=digits10)>::type * =nullptr)
```

AST · строки 976–980

```
977 Инициализирует — : detail::mpfr_float_imp<digits10, AllocationType>()
979 Вызывает mpfr_set_f(this->m_data, val.data(), GMP_RNDN)
```

<a id="sym-1703280"></a>

## boost::multiprecision::backends::mpfr_float_backend::mpfr_float_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 981 · function

```
boost::multiprecision::backends::mpfr_float_backend::mpfr_float_backend(const gmp_int & val)
```

AST · строки 981–985

```
982 Инициализирует — : detail::mpfr_float_imp<digits10, AllocationType>()
984 Вызывает mpfr_set_z(this->m_data, val.data(), GMP_RNDN)
```

<a id="sym-1703281"></a>

## boost::multiprecision::backends::mpfr_float_backend::mpfr_float_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 986 · function

```
boost::multiprecision::backends::mpfr_float_backend::mpfr_float_backend(const gmp_rational & val)
```

AST · строки 986–990

```
987 Инициализирует — : detail::mpfr_float_imp<digits10, AllocationType>()
989 Вызывает mpfr_set_q(this->m_data, val.data(), GMP_RNDN)
```

<a id="sym-1703282"></a>

## boost::multiprecision::backends::mpfr_float_backend::mpfr_float_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 991 · function

```
boost::multiprecision::backends::mpfr_float_backend::mpfr_float_backend(const mpfr_t val)
```

AST · строки 991–995

```
992 Инициализирует — : detail::mpfr_float_imp<digits10, AllocationType>()
994 Вызывает mpfr_set(this->m_data, val, GMP_RNDN)
```

<a id="sym-1703283"></a>

## boost::multiprecision::backends::mpfr_float_backend::mpfr_float_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 996 · function

```
boost::multiprecision::backends::mpfr_float_backend::mpfr_float_backend(const mpf_t val)
```

AST · строки 996–1000

```
997 Инициализирует — : detail::mpfr_float_imp<digits10, AllocationType>()
999 Вызывает mpfr_set_f(this->m_data, val, GMP_RNDN)
```

<a id="sym-1703284"></a>

## boost::multiprecision::backends::mpfr_float_backend::mpfr_float_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1001 · function

```
boost::multiprecision::backends::mpfr_float_backend::mpfr_float_backend(const mpz_t val)
```

AST · строки 1001–1005

```
1002 Инициализирует — : detail::mpfr_float_imp<digits10, AllocationType>()
1004 Вызывает mpfr_set_z(this->m_data, val, GMP_RNDN)
```

<a id="sym-1703285"></a>

## boost::multiprecision::backends::mpfr_float_backend::mpfr_float_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1006 · function

```
boost::multiprecision::backends::mpfr_float_backend::mpfr_float_backend(const mpq_t val)
```

AST · строки 1006–1010

```
1007 Инициализирует — : detail::mpfr_float_imp<digits10, AllocationType>()
1009 Вызывает mpfr_set_q(this->m_data, val, GMP_RNDN)
```

<a id="sym-1703286"></a>

## boost::multiprecision::backends::mpfr_float_backend::mpfr_float_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1013 · function

```
boost::multiprecision::backends::mpfr_float_backend::mpfr_float_backend(const V & o,unsigned)
```

AST · строки 1013–1016

```
1015 Записывает в *this значение o
```

<a id="sym-1703287"></a>

## boost::multiprecision::backends::mpfr_float_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1017 · function

```
mpfr_float_backend & boost::multiprecision::backends::mpfr_float_backend::operator =(const mpfr_float_backend & o)
```

Границы Ctags · строки 1017–1021

```
1019 Записывает в *static_cast<detail::mpfr_float_imp<digits10, AllocationType>*>(this) значение static_cast<detail::mpfr_float_imp<digits10, AllocationType> const&>(o)
1020 Возвращает *this
```

<a id="sym-1703288"></a>

## boost::multiprecision::backends::mpfr_float_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1023 · function

```
mpfr_float_backend & boost::multiprecision::backends::mpfr_float_backend::operator =(mpfr_float_backend && o)
```

Границы Ctags · строки 1023–1027

```
1025 Записывает в *static_cast<detail::mpfr_float_imp<digits10, AllocationType>*>(this) значение static_cast<detail::mpfr_float_imp<digits10, AllocationType>&&>(o)
1026 Возвращает *this
```

<a id="sym-1703289"></a>

## boost::multiprecision::backends::mpfr_float_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1029 · function

```
std::enable_if<std::is_assignable<detail::mpfr_float_imp<digits10,AllocationType>,V>::value,mpfr_float_backend &>::type boost::multiprecision::backends::mpfr_float_backend::operator =(const V & v)
```

AST · строки 1029–1033

```
1031 Записывает в *static_cast<detail::mpfr_float_imp<digits10, AllocationType>*>(this) значение v
1032 Возвращает *this
```

<a id="sym-1703290"></a>

## boost::multiprecision::backends::mpfr_float_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1034 · function

```
mpfr_float_backend & boost::multiprecision::backends::mpfr_float_backend::operator =(const mpfr_t val)
```

Границы Ctags · строки 1034–1040

```
1036 Если (this->m_data[0]._mpfr_d == nullptr)
1037   Вызывает mpfr_init2(this->m_data, multiprecision::detail::digits10_2_2(digits10))
1038 Вызывает mpfr_set(this->m_data, val, GMP_RNDN)
1039 Возвращает *this
```

<a id="sym-1703291"></a>

## boost::multiprecision::backends::mpfr_float_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1041 · function

```
mpfr_float_backend & boost::multiprecision::backends::mpfr_float_backend::operator =(const mpf_t val)
```

Границы Ctags · строки 1041–1047

```
1043 Если (this->m_data[0]._mpfr_d == nullptr)
1044   Вызывает mpfr_init2(this->m_data, multiprecision::detail::digits10_2_2(digits10))
1045 Вызывает mpfr_set_f(this->m_data, val, GMP_RNDN)
1046 Возвращает *this
```

<a id="sym-1703292"></a>

## boost::multiprecision::backends::mpfr_float_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1048 · function

```
mpfr_float_backend & boost::multiprecision::backends::mpfr_float_backend::operator =(const mpz_t val)
```

Границы Ctags · строки 1048–1054

```
1050 Если (this->m_data[0]._mpfr_d == nullptr)
1051   Вызывает mpfr_init2(this->m_data, multiprecision::detail::digits10_2_2(digits10))
1052 Вызывает mpfr_set_z(this->m_data, val, GMP_RNDN)
1053 Возвращает *this
```

<a id="sym-1703293"></a>

## boost::multiprecision::backends::mpfr_float_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1055 · function

```
mpfr_float_backend & boost::multiprecision::backends::mpfr_float_backend::operator =(const mpq_t val)
```

Границы Ctags · строки 1055–1061

```
1057 Если (this->m_data[0]._mpfr_d == nullptr)
1058   Вызывает mpfr_init2(this->m_data, multiprecision::detail::digits10_2_2(digits10))
1059 Вызывает mpfr_set_q(this->m_data, val, GMP_RNDN)
1060 Возвращает *this
```

<a id="sym-1703294"></a>

## boost::multiprecision::backends::mpfr_float_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1064 · function

```
mpfr_float_backend & boost::multiprecision::backends::mpfr_float_backend::operator =(const mpfr_float_backend<D,AT> & val)
```

Границы Ctags · строки 1064–1070

```
1066 Если (this->m_data[0]._mpfr_d == nullptr)
1067   Вызывает mpfr_init2(this->m_data, multiprecision::detail::digits10_2_2(digits10))
1068 Вызывает mpfr_set(this->m_data, val.data(), GMP_RNDN)
1069 Возвращает *this
```

<a id="sym-1703295"></a>

## boost::multiprecision::backends::mpfr_float_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1072 · function

```
mpfr_float_backend & boost::multiprecision::backends::mpfr_float_backend::operator =(const gmp_float<D> & val)
```

Границы Ctags · строки 1072–1078

```
1074 Если (this->m_data[0]._mpfr_d == nullptr)
1075   Вызывает mpfr_init2(this->m_data, multiprecision::detail::digits10_2_2(digits10))
1076 Вызывает mpfr_set_f(this->m_data, val.data(), GMP_RNDN)
1077 Возвращает *this
```

<a id="sym-1703296"></a>

## boost::multiprecision::backends::mpfr_float_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1079 · function

```
mpfr_float_backend & boost::multiprecision::backends::mpfr_float_backend::operator =(const gmp_int & val)
```

Границы Ctags · строки 1079–1085

```
1081 Если (this->m_data[0]._mpfr_d == nullptr)
1082   Вызывает mpfr_init2(this->m_data, multiprecision::detail::digits10_2_2(digits10))
1083 Вызывает mpfr_set_z(this->m_data, val.data(), GMP_RNDN)
1084 Возвращает *this
```

<a id="sym-1703297"></a>

## boost::multiprecision::backends::mpfr_float_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1086 · function

```
mpfr_float_backend & boost::multiprecision::backends::mpfr_float_backend::operator =(const gmp_rational & val)
```

Границы Ctags · строки 1086–1092

```
1088 Если (this->m_data[0]._mpfr_d == nullptr)
1089   Вызывает mpfr_init2(this->m_data, multiprecision::detail::digits10_2_2(digits10))
1090 Вызывает mpfr_set_q(this->m_data, val.data(), GMP_RNDN)
1091 Возвращает *this
```

<a id="sym-1703298"></a>

## boost::multiprecision::backends::mpfr_float_backend::mpfr_float_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1098 · function

```
boost::multiprecision::backends::mpfr_float_backend::mpfr_float_backend()
```

AST · строки 1098–1098

```
1098 Инициализирует — : detail::mpfr_float_imp<0, allocate_dynamic>()
1098 Пустое тело функции.
```

<a id="sym-1703299"></a>

## boost::multiprecision::backends::mpfr_float_backend::mpfr_float_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1099 · function

```
boost::multiprecision::backends::mpfr_float_backend::mpfr_float_backend(const mpfr_t val)
```

AST · строки 1099–1103

```
1100 Инициализирует — : detail::mpfr_float_imp<0, allocate_dynamic>(preserve_all_precision() ? static_cast<unsigned>(mpfr_get_prec(val)) : static_cast<unsigned>(boost::multiprecision::detail::digits10_2_2(get_default_precision())))
1102 Вызывает mpfr_set(this->m_data, val, GMP_RNDN)
```

<a id="sym-1703300"></a>

## boost::multiprecision::backends::mpfr_float_backend::mpfr_float_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1104 · function

```
boost::multiprecision::backends::mpfr_float_backend::mpfr_float_backend(const mpf_t val)
```

AST · строки 1104–1108

```
1105 Инициализирует — : detail::mpfr_float_imp<0, allocate_dynamic>(preserve_all_precision() ? static_cast<unsigned>(mpf_get_prec(val)) : static_cast<unsigned>(boost::multiprecision::detail::digits10_2_2(get_default_precision())))
1107 Вызывает mpfr_set_f(this->m_data, val, GMP_RNDN)
```

<a id="sym-1703301"></a>

## boost::multiprecision::backends::mpfr_float_backend::mpfr_float_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1109 · function

```
boost::multiprecision::backends::mpfr_float_backend::mpfr_float_backend(const mpz_t val)
```

AST · строки 1109–1113

```
1110 Инициализирует — : detail::mpfr_float_imp<0, allocate_dynamic>()
1112 Вызывает mpfr_set_z(this->m_data, val, GMP_RNDN)
```

<a id="sym-1703302"></a>

## boost::multiprecision::backends::mpfr_float_backend::mpfr_float_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1114 · function

```
boost::multiprecision::backends::mpfr_float_backend::mpfr_float_backend(const mpq_t val)
```

AST · строки 1114–1118

```
1115 Инициализирует — : detail::mpfr_float_imp<0, allocate_dynamic>()
1117 Вызывает mpfr_set_q(this->m_data, val, GMP_RNDN)
```

<a id="sym-1703303"></a>

## boost::multiprecision::backends::mpfr_float_backend::mpfr_float_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1119 · function

```
boost::multiprecision::backends::mpfr_float_backend::mpfr_float_backend(const mpfr_float_backend & o)
```

AST · строки 1119–1119

```
1119 Инициализирует — : detail::mpfr_float_imp<0, allocate_dynamic>(o)
1119 Пустое тело функции.
```

<a id="sym-1703304"></a>

## boost::multiprecision::backends::mpfr_float_backend::mpfr_float_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1121 · function

```
boost::multiprecision::backends::mpfr_float_backend::mpfr_float_backend(mpfr_float_backend && o)
```

AST · строки 1121–1122

```
1121 Инициализирует — : detail::mpfr_float_imp<0, allocate_dynamic>(static_cast<detail::mpfr_float_imp<0, allocate_dynamic>&&>(o))
1122 Пустое тело функции.
```

<a id="sym-1703305"></a>

## boost::multiprecision::backends::mpfr_float_backend::mpfr_float_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1124 · function

```
boost::multiprecision::backends::mpfr_float_backend::mpfr_float_backend(const V & o,unsigned digits10)
```

AST · строки 1124–1128

```
1125 Инициализирует — : detail::mpfr_float_imp<0, allocate_dynamic>(static_cast<unsigned>(multiprecision::detail::digits10_2_2(digits10)))
1127 Записывает в *this значение o
```

<a id="sym-1703306"></a>

## boost::multiprecision::backends::mpfr_float_backend::mpfr_float_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1130 · function

```
boost::multiprecision::backends::mpfr_float_backend::mpfr_float_backend(const std::string_view & o,unsigned digits10)
```

AST · строки 1130–1135

```
1131 Инициализирует — : detail::mpfr_float_imp<0, allocate_dynamic>(static_cast<unsigned>(multiprecision::detail::digits10_2_2(digits10)))
1133 Объявляет — std::string s(o);
1134 Записывает в *this значение s.c_str()
```

<a id="sym-1703307"></a>

## boost::multiprecision::backends::mpfr_float_backend::mpfr_float_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1138 · function

```
boost::multiprecision::backends::mpfr_float_backend::mpfr_float_backend(const gmp_float<D> & val,unsigned digits10)
```

AST · строки 1138–1142

```
1139 Инициализирует — : detail::mpfr_float_imp<0, allocate_dynamic>(static_cast<unsigned>(multiprecision::detail::digits10_2_2(digits10)))
1141 Вызывает mpfr_set_f(this->m_data, val.data(), GMP_RNDN)
```

<a id="sym-1703308"></a>

## boost::multiprecision::backends::mpfr_float_backend::mpfr_float_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1144 · function

```
boost::multiprecision::backends::mpfr_float_backend::mpfr_float_backend(const mpfr_float_backend<D> & val,unsigned digits10)
```

AST · строки 1144–1148

```
1145 Инициализирует — : detail::mpfr_float_imp<0, allocate_dynamic>(static_cast<unsigned>(multiprecision::detail::digits10_2_2(digits10)))
1147 Вызывает mpfr_set(this->m_data, val.data(), GMP_RNDN)
```

<a id="sym-1703309"></a>

## boost::multiprecision::backends::mpfr_float_backend::mpfr_float_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1150 · function

```
boost::multiprecision::backends::mpfr_float_backend::mpfr_float_backend(const mpfr_float_backend<D> & val)
```

AST · строки 1150–1154

```
1151 Инициализирует — : detail::mpfr_float_imp<0, allocate_dynamic>(preserve_related_precision() ? static_cast<unsigned>(mpfr_get_prec(val.data())) : static_cast<unsigned>(boost::multiprecision::detail::digits10_2_2(get_default_precision())))
1153 Вызывает mpfr_set(this->m_data, val.data(), GMP_RNDN)
```

<a id="sym-1703310"></a>

## boost::multiprecision::backends::mpfr_float_backend::mpfr_float_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1156 · function

```
boost::multiprecision::backends::mpfr_float_backend::mpfr_float_backend(const gmp_float<D> & val)
```

AST · строки 1156–1160

```
1157 Инициализирует — : detail::mpfr_float_imp<0, allocate_dynamic>(preserve_all_precision() ? static_cast<unsigned>(mpf_get_prec(val.data())) : static_cast<unsigned>(boost::multiprecision::detail::digits10_2_2(get_default_precision())))
1159 Вызывает mpfr_set_f(this->m_data, val.data(), GMP_RNDN)
```

<a id="sym-1703311"></a>

## boost::multiprecision::backends::mpfr_float_backend::mpfr_float_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1161 · function

```
boost::multiprecision::backends::mpfr_float_backend::mpfr_float_backend(const gmp_int & val)
```

AST · строки 1161–1165

```
1162 Инициализирует — : detail::mpfr_float_imp<0, allocate_dynamic>(preserve_all_precision() ? static_cast<unsigned>(used_gmp_int_bits(val)) : static_cast<unsigned>(boost::multiprecision::detail::digits10_2_2(thread_default_precision())))
1164 Вызывает mpfr_set_z(this->m_data, val.data(), GMP_RNDN)
```

<a id="sym-1703312"></a>

## boost::multiprecision::backends::mpfr_float_backend::mpfr_float_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1166 · function

```
boost::multiprecision::backends::mpfr_float_backend::mpfr_float_backend(const gmp_rational & val)
```

AST · строки 1166–1170

```
1167 Инициализирует — : detail::mpfr_float_imp<0, allocate_dynamic>(preserve_all_precision() ? static_cast<unsigned>(used_gmp_rational_bits(val)) : static_cast<unsigned>(boost::multiprecision::detail::digits10_2_2(thread_default_precision())))
1169 Вызывает mpfr_set_q(this->m_data, val.data(), GMP_RNDN)
```

<a id="sym-1703313"></a>

## boost::multiprecision::backends::mpfr_float_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1172 · prototype

```
mpfr_float_backend & boost::multiprecision::backends::mpfr_float_backend::operator =(const mpfr_float_backend & o)
```

[Разбор связанной реализации](symbols-1704.md#sym-1703287)

<a id="sym-1703314"></a>

## boost::multiprecision::backends::mpfr_float_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1174 · prototype

```
mpfr_float_backend & boost::multiprecision::backends::mpfr_float_backend::operator =(mpfr_float_backend && o)
```

[Разбор связанной реализации](symbols-1704.md#sym-1703288)

Комментарий исходника

```
rvalue assign
```

<a id="sym-1703315"></a>

## boost::multiprecision::backends::mpfr_float_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1177 · function

```
std::enable_if<std::is_assignable<detail::mpfr_float_imp<0,allocate_dynamic>,V>::value,mpfr_float_backend &>::type boost::multiprecision::backends::mpfr_float_backend::operator =(const V & v)
```

AST с фрагментами · строки 1177–1200

```
1179 Объявляет — constexpr unsigned d10 = std::is_floating_point<V>::value ? std::numeric_limits<V>::digits10 : std::numeric_limits<V>::digits10 ? 1 + std::numeric_limits<V>::digits10 : 1 + boost::multiprecision::detail::digits2_2_10(std::numeric_limits<V>::digits);
1184 Если (thread_default_variable_precision_options() >= variable_precision_options::preserve_all_precision)
1186   Вложенное определение — BOOST_IF_CONSTEXPR(std::is_floating_point<V>::value)
1191   Операция — else { if(precision() < d10) this->precision(d10)
```

<a id="sym-1703316"></a>

## boost::multiprecision::backends::mpfr_float_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1201 · function

```
mpfr_float_backend & boost::multiprecision::backends::mpfr_float_backend::operator =(const mpfr_t val)
```

Границы Ctags · строки 1201–1209

```
1203 Если (this->m_data[0]._mpfr_d == nullptr)
1204   Вызывает mpfr_init2(this->m_data, preserve_all_precision() ? static_cast<mpfr_prec_t>(mpfr_get_prec(val)) : static_cast<mpfr_prec_t>(boost::multiprecision::detail::digits10_2_2(get_default_precision())))
1205 Иначе
1205   Если (preserve_all_precision())
1206     Вызывает mpfr_set_prec(this->m_data, mpfr_get_prec(val))
1207 Вызывает mpfr_set(this->m_data, val, GMP_RNDN)
1208 Возвращает *this
```

<a id="sym-1703317"></a>

## boost::multiprecision::backends::mpfr_float_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1210 · function

```
mpfr_float_backend & boost::multiprecision::backends::mpfr_float_backend::operator =(const mpf_t val)
```

Границы Ctags · строки 1210–1218

```
1212 Если (this->m_data[0]._mpfr_d == nullptr)
1213   Вызывает mpfr_init2(this->m_data, preserve_all_precision() ? static_cast<mpfr_prec_t>(mpf_get_prec(val)) : static_cast<mpfr_prec_t>(boost::multiprecision::detail::digits10_2_2(get_default_precision())))
1214 Иначе
1214   Если (preserve_all_precision())
1215     Вызывает mpfr_set_prec(this->m_data, static_cast<mpfr_prec_t>(mpf_get_prec(val)))
1216 Вызывает mpfr_set_f(this->m_data, val, GMP_RNDN)
1217 Возвращает *this
```

<a id="sym-1703318"></a>

## boost::multiprecision::backends::mpfr_float_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1219 · function

```
mpfr_float_backend & boost::multiprecision::backends::mpfr_float_backend::operator =(const mpz_t val)
```

Границы Ctags · строки 1219–1225

```
1221 Если (this->m_data[0]._mpfr_d == nullptr)
1222   Вызывает mpfr_init2(this->m_data, static_cast<mpfr_prec_t>(multiprecision::detail::digits10_2_2(get_default_precision())))
1223 Вызывает mpfr_set_z(this->m_data, val, GMP_RNDN)
1224 Возвращает *this
```

<a id="sym-1703319"></a>

## boost::multiprecision::backends::mpfr_float_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1226 · function

```
mpfr_float_backend & boost::multiprecision::backends::mpfr_float_backend::operator =(const mpq_t val)
```

Границы Ctags · строки 1226–1232

```
1228 Если (this->m_data[0]._mpfr_d == nullptr)
1229   Вызывает mpfr_init2(this->m_data, static_cast<mpfr_prec_t>(multiprecision::detail::digits10_2_2(get_default_precision())))
1230 Вызывает mpfr_set_q(this->m_data, val, GMP_RNDN)
1231 Возвращает *this
```

<a id="sym-1703320"></a>

## boost::multiprecision::backends::mpfr_float_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1234 · function

```
mpfr_float_backend & boost::multiprecision::backends::mpfr_float_backend::operator =(const mpfr_float_backend<D> & val)
```

Границы Ctags · строки 1234–1242

```
1236 Если (this->m_data[0]._mpfr_d == nullptr)
1237   Вызывает mpfr_init2(this->m_data, preserve_related_precision() ? static_cast<mpfr_prec_t>(mpfr_get_prec(val.data())) : boost::multiprecision::detail::digits10_2_2(get_default_precision()))
1238 Иначе
1238   Если (preserve_related_precision())
1239     Вызывает mpfr_set_prec(this->m_data, mpfr_get_prec(val.data()))
1240 Вызывает mpfr_set(this->m_data, val.data(), GMP_RNDN)
1241 Возвращает *this
```

<a id="sym-1703321"></a>

## boost::multiprecision::backends::mpfr_float_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1244 · function

```
mpfr_float_backend & boost::multiprecision::backends::mpfr_float_backend::operator =(const gmp_float<D> & val)
```

Границы Ctags · строки 1244–1252

```
1246 Если (this->m_data[0]._mpfr_d == nullptr)
1247   Вызывает mpfr_init2(this->m_data, preserve_all_precision() ? static_cast<mpfr_prec_t>(mpf_get_prec(val.data())) : boost::multiprecision::detail::digits10_2_2(get_default_precision()))
1248 Иначе
1248   Если (preserve_all_precision())
1249     Вызывает mpfr_set_prec(this->m_data, static_cast<mpfr_prec_t>(mpf_get_prec(val.data())))
1250 Вызывает mpfr_set_f(this->m_data, val.data(), GMP_RNDN)
1251 Возвращает *this
```

<a id="sym-1703322"></a>

## boost::multiprecision::backends::mpfr_float_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1253 · function

```
mpfr_float_backend & boost::multiprecision::backends::mpfr_float_backend::operator =(const gmp_int & val)
```

Границы Ctags · строки 1253–1277

```
1255 Если (this->m_data[0]._mpfr_d == nullptr)
1257   Объявляет — unsigned requested_precision = this->thread_default_precision();
1258   Если (thread_default_variable_precision_options() >= variable_precision_options::preserve_all_precision)
1260     Объявляет — unsigned d2 = static_cast<unsigned>(used_gmp_int_bits(val));
1261     Объявляет — unsigned d10 = static_cast<unsigned>(1ULL + multiprecision::detail::digits2_2_10(d2));
1262     Если (d10 > requested_precision)
1263       Записывает в requested_precision значение d10
1265   Вызывает mpfr_init2(this->m_data, static_cast<mpfr_prec_t>(multiprecision::detail::digits10_2_2(requested_precision)))
1267 Иначе
1267   Если (thread_default_variable_precision_options() >= variable_precision_options::preserve_all_precision)
1269     Объявляет — unsigned requested_precision = this->thread_default_precision();
1270     Объявляет — unsigned d2 = static_cast<unsigned>(used_gmp_int_bits(val));
1271     Объявляет — unsigned d10 = static_cast<unsigned>(1ULL + multiprecision::detail::digits2_2_10(d2));
1272     Если (d10 > requested_precision)
1273       Вызывает this->precision(d10)
1275 Вызывает mpfr_set_z(this->m_data, val.data(), GMP_RNDN)
1276 Возвращает *this
```

<a id="sym-1703323"></a>

## boost::multiprecision::backends::mpfr_float_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1278 · function

```
mpfr_float_backend & boost::multiprecision::backends::mpfr_float_backend::operator =(const gmp_rational & val)
```

Границы Ctags · строки 1278–1300

```
1280 Если (this->m_data[0]._mpfr_d == nullptr)
1282   Объявляет — unsigned requested_precision = this->get_default_precision();
1283   Если (thread_default_variable_precision_options() >= variable_precision_options::preserve_all_precision)
1285     Объявляет — unsigned d10 = static_cast<unsigned>(1u + multiprecision::detail::digits2_2_10(used_gmp_rational_bits(val)));
1286     Если (d10 > requested_precision)
1287       Записывает в requested_precision значение d10
1289   Вызывает mpfr_init2(this->m_data, static_cast<mpfr_prec_t>(multiprecision::detail::digits10_2_2(requested_precision)))
1291 Иначе
1291   Если (thread_default_variable_precision_options() >= variable_precision_options::preserve_all_precision)
1293     Объявляет — unsigned requested_precision = this->get_default_precision();
1294     Объявляет — unsigned d10 = static_cast<unsigned>(1u + multiprecision::detail::digits2_2_10(used_gmp_rational_bits(val)));
1295     Если (d10 > requested_precision)
1296       Вызывает this->precision(d10)
1298 Вызывает mpfr_set_q(this->m_data, val.data(), GMP_RNDN)
1299 Возвращает *this
```

<a id="sym-1703324"></a>

## boost::multiprecision::backends::mpfr_float_backend::default_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1301 · function

```
unsigned boost::multiprecision::backends::mpfr_float_backend::default_precision()
```

Возвращает результат get_global_default_precision без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1301–1304

```
1303 Возвращает get_global_default_precision()
```

<a id="sym-1703325"></a>

## boost::multiprecision::backends::mpfr_float_backend::default_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1305 · function

```
void boost::multiprecision::backends::mpfr_float_backend::default_precision(unsigned v)
```

AST · строки 1305–1308

```
1307 Записывает в get_global_default_precision() значение v
```

<a id="sym-1703326"></a>

## boost::multiprecision::backends::mpfr_float_backend::thread_default_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1309 · function

```
unsigned boost::multiprecision::backends::mpfr_float_backend::thread_default_precision()
```

Возвращает результат get_default_precision без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1309–1312

```
1311 Возвращает get_default_precision()
```

<a id="sym-1703327"></a>

## boost::multiprecision::backends::mpfr_float_backend::thread_default_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1313 · function

```
void boost::multiprecision::backends::mpfr_float_backend::thread_default_precision(unsigned v)
```

AST · строки 1313–1316

```
1315 Записывает в get_default_precision() значение v
```

<a id="sym-1703328"></a>

## boost::multiprecision::backends::mpfr_float_backend::precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1317 · function

```
unsigned boost::multiprecision::backends::mpfr_float_backend::precision() const
```

AST · строки 1317–1320

```
1319 Возвращает static_cast<unsigned>(multiprecision::detail::digits2_2_10(static_cast<unsigned long>(mpfr_get_prec(this->m_data))))
```

<a id="sym-1703329"></a>

## boost::multiprecision::backends::mpfr_float_backend::precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1321 · function

```
void boost::multiprecision::backends::mpfr_float_backend::precision(unsigned digits10)
```

AST · строки 1321–1324

```
1323 Вызывает mpfr_prec_round(this->m_data, static_cast<mpfr_prec_t>(multiprecision::detail::digits10_2_2((digits10))), GMP_RNDN)
```

<a id="sym-1703330"></a>

## boost::multiprecision::backends::mpfr_float_backend::default_variable_precision_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1328 · function

```
variable_precision_options boost::multiprecision::backends::mpfr_float_backend::default_variable_precision_options()
```

Возвращает результат get_global_default_options без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1328–1331

```
1330 Возвращает get_global_default_options()
```

<a id="sym-1703331"></a>

## boost::multiprecision::backends::mpfr_float_backend::thread_default_variable_precision_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1332 · function

```
variable_precision_options boost::multiprecision::backends::mpfr_float_backend::thread_default_variable_precision_options()
```

Возвращает результат get_default_options без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1332–1335

```
1334 Возвращает get_default_options()
```

<a id="sym-1703332"></a>

## boost::multiprecision::backends::mpfr_float_backend::default_variable_precision_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1336 · function

```
void boost::multiprecision::backends::mpfr_float_backend::default_variable_precision_options(variable_precision_options opts)
```

AST · строки 1336–1339

```
1338 Записывает в get_global_default_options() значение opts
```

<a id="sym-1703333"></a>

## boost::multiprecision::backends::mpfr_float_backend::thread_default_variable_precision_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1340 · function

```
void boost::multiprecision::backends::mpfr_float_backend::thread_default_variable_precision_options(variable_precision_options opts)
```

AST · строки 1340–1343

```
1342 Записывает в get_default_options() значение opts
```

<a id="sym-1703334"></a>

## boost::multiprecision::backends::mpfr_float_backend::preserve_source_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1344 · function

```
bool boost::multiprecision::backends::mpfr_float_backend::preserve_source_precision()
```

AST · строки 1344–1347

```
1346 Возвращает get_default_options() >= variable_precision_options::preserve_source_precision
```

<a id="sym-1703335"></a>

## boost::multiprecision::backends::mpfr_float_backend::preserve_related_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1348 · function

```
bool boost::multiprecision::backends::mpfr_float_backend::preserve_related_precision()
```

AST · строки 1348–1351

```
1350 Возвращает get_default_options() >= variable_precision_options::preserve_related_precision
```

<a id="sym-1703336"></a>

## boost::multiprecision::backends::mpfr_float_backend::preserve_all_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1352 · function

```
bool boost::multiprecision::backends::mpfr_float_backend::preserve_all_precision()
```

AST · строки 1352–1355

```
1354 Возвращает get_default_options() >= variable_precision_options::preserve_all_precision
```

<a id="sym-1703337"></a>

## boost::multiprecision::backends::eval_eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1359 · function

```
std::enable_if<boost::multiprecision::detail::is_arithmetic<T>::value,bool>::type boost::multiprecision::backends::eval_eq(const mpfr_float_backend<digits10,AllocationType> & a,const T & b)
```

AST · строки 1359–1362

```
1361 Возвращает a.compare(b) == 0
```

<a id="sym-1703338"></a>

## boost::multiprecision::backends::eval_lt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1364 · function

```
std::enable_if<boost::multiprecision::detail::is_arithmetic<T>::value,bool>::type boost::multiprecision::backends::eval_lt(const mpfr_float_backend<digits10,AllocationType> & a,const T & b)
```

AST · строки 1364–1367

```
1366 Возвращает a.compare(b) < 0
```

<a id="sym-1703339"></a>

## boost::multiprecision::backends::eval_gt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1369 · function

```
std::enable_if<boost::multiprecision::detail::is_arithmetic<T>::value,bool>::type boost::multiprecision::backends::eval_gt(const mpfr_float_backend<digits10,AllocationType> & a,const T & b)
```

AST · строки 1369–1372

```
1371 Возвращает a.compare(b) > 0
```

<a id="sym-1703340"></a>

## boost::multiprecision::backends::eval_eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1375 · function

```
bool boost::multiprecision::backends::eval_eq(const mpfr_float_backend<digits10,AllocationType> & a,const mpfr_float_backend<digits10,AllocationType> & b)
```

AST · строки 1375–1378

```
1377 Возвращает mpfr_equal_p(a.data(), b.data())
```

<a id="sym-1703341"></a>

## boost::multiprecision::backends::eval_lt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1380 · function

```
bool boost::multiprecision::backends::eval_lt(const mpfr_float_backend<digits10,AllocationType> & a,const mpfr_float_backend<digits10,AllocationType> & b)
```

AST · строки 1380–1383

```
1382 Возвращает mpfr_less_p(a.data(), b.data())
```

<a id="sym-1703342"></a>

## boost::multiprecision::backends::eval_gt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1385 · function

```
bool boost::multiprecision::backends::eval_gt(const mpfr_float_backend<digits10,AllocationType> & a,const mpfr_float_backend<digits10,AllocationType> & b)
```

AST · строки 1385–1388

```
1387 Возвращает mpfr_greater_p(a.data(), b.data())
```

<a id="sym-1703343"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1391 · function

```
void boost::multiprecision::backends::eval_add(mpfr_float_backend<D1,A1> & result,const mpfr_float_backend<D2,A2> & o)
```

AST · строки 1391–1394

```
1393 Вызывает mpfr_add(result.data(), result.data(), o.data(), GMP_RNDN)
```

<a id="sym-1703344"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1396 · function

```
void boost::multiprecision::backends::eval_subtract(mpfr_float_backend<D1,A1> & result,const mpfr_float_backend<D2,A2> & o)
```

AST · строки 1396–1399

```
1398 Вызывает mpfr_sub(result.data(), result.data(), o.data(), GMP_RNDN)
```

<a id="sym-1703345"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1401 · function

```
void boost::multiprecision::backends::eval_multiply(mpfr_float_backend<D1,A1> & result,const mpfr_float_backend<D2,A2> & o)
```

AST · строки 1401–1407

```
1403 Если ((void*)&o == (void*)&result)
1404   Вызывает mpfr_sqr(result.data(), o.data(), GMP_RNDN)
1405 Иначе
1406   Вызывает mpfr_mul(result.data(), result.data(), o.data(), GMP_RNDN)
```

<a id="sym-1703346"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1409 · function

```
void boost::multiprecision::backends::eval_divide(mpfr_float_backend<D1,A1> & result,const mpfr_float_backend<D2,A2> & o)
```

AST · строки 1409–1412

```
1411 Вызывает mpfr_div(result.data(), result.data(), o.data(), GMP_RNDN)
```

<a id="sym-1703347"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1414 · function

```
void boost::multiprecision::backends::eval_add(mpfr_float_backend<digits10,AllocationType> & result,unsigned long i)
```

AST · строки 1414–1417

```
1416 Вызывает mpfr_add_ui(result.data(), result.data(), i, GMP_RNDN)
```

<a id="sym-1703348"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1419 · function

```
void boost::multiprecision::backends::eval_subtract(mpfr_float_backend<digits10,AllocationType> & result,unsigned long i)
```

AST · строки 1419–1422

```
1421 Вызывает mpfr_sub_ui(result.data(), result.data(), i, GMP_RNDN)
```

<a id="sym-1703349"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1424 · function

```
void boost::multiprecision::backends::eval_multiply(mpfr_float_backend<digits10,AllocationType> & result,unsigned long i)
```

AST · строки 1424–1427

```
1426 Вызывает mpfr_mul_ui(result.data(), result.data(), i, GMP_RNDN)
```

<a id="sym-1703350"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1429 · function

```
void boost::multiprecision::backends::eval_divide(mpfr_float_backend<digits10,AllocationType> & result,unsigned long i)
```

AST · строки 1429–1432

```
1431 Вызывает mpfr_div_ui(result.data(), result.data(), i, GMP_RNDN)
```

<a id="sym-1703351"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1434 · function

```
void boost::multiprecision::backends::eval_add(mpfr_float_backend<digits10,AllocationType> & result,long i)
```

AST · строки 1434–1440

```
1436 Если (i > 0)
1437   Вызывает mpfr_add_ui(result.data(), result.data(), i, GMP_RNDN)
1438 Иначе
1439   Вызывает mpfr_sub_ui(result.data(), result.data(), boost::multiprecision::detail::unsigned_abs(i), GMP_RNDN)
```

<a id="sym-1703352"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1442 · function

```
void boost::multiprecision::backends::eval_subtract(mpfr_float_backend<digits10,AllocationType> & result,long i)
```

AST · строки 1442–1448

```
1444 Если (i > 0)
1445   Вызывает mpfr_sub_ui(result.data(), result.data(), static_cast<typename std::make_unsigned<long>::type>(i), GMP_RNDN)
1446 Иначе
1447   Вызывает mpfr_add_ui(result.data(), result.data(), boost::multiprecision::detail::unsigned_abs(i), GMP_RNDN)
```

<a id="sym-1703353"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1450 · function

```
void boost::multiprecision::backends::eval_multiply(mpfr_float_backend<digits10,AllocationType> & result,long i)
```

AST · строки 1450–1455

```
1452 Вызывает mpfr_mul_ui(result.data(), result.data(), boost::multiprecision::detail::unsigned_abs(i), GMP_RNDN)
1453 Если (i < 0)
1454   Вызывает mpfr_neg(result.data(), result.data(), GMP_RNDN)
```

<a id="sym-1703354"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1457 · function

```
void boost::multiprecision::backends::eval_divide(mpfr_float_backend<digits10,AllocationType> & result,long i)
```

AST · строки 1457–1462

```
1459 Вызывает mpfr_div_ui(result.data(), result.data(), boost::multiprecision::detail::unsigned_abs(i), GMP_RNDN)
1460 Если (i < 0)
1461   Вызывает mpfr_neg(result.data(), result.data(), GMP_RNDN)
```

<a id="sym-1703355"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1467 · function

```
void boost::multiprecision::backends::eval_add(mpfr_float_backend<D1,A1> & a,const mpfr_float_backend<D2,A2> & x,const mpfr_float_backend<D3,A3> & y)
```

AST · строки 1467–1470

```
1469 Вызывает mpfr_add(a.data(), x.data(), y.data(), GMP_RNDN)
```

<a id="sym-1703356"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1472 · function

```
void boost::multiprecision::backends::eval_add(mpfr_float_backend<D1,A1> & a,const mpfr_float_backend<D2,A2> & x,unsigned long y)
```

AST · строки 1472–1475

```
1474 Вызывает mpfr_add_ui(a.data(), x.data(), y, GMP_RNDN)
```

<a id="sym-1703357"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1477 · function

```
void boost::multiprecision::backends::eval_add(mpfr_float_backend<D1,A1> & a,const mpfr_float_backend<D2,A2> & x,long y)
```

AST · строки 1477–1483

```
1479 Если (y < 0)
1480   Вызывает mpfr_sub_ui(a.data(), x.data(), boost::multiprecision::detail::unsigned_abs(y), GMP_RNDN)
1481 Иначе
1482   Вызывает mpfr_add_ui(a.data(), x.data(), y, GMP_RNDN)
```

<a id="sym-1703358"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1485 · function

```
void boost::multiprecision::backends::eval_add(mpfr_float_backend<D1,A1> & a,unsigned long x,const mpfr_float_backend<D2,A2> & y)
```

AST · строки 1485–1488

```
1487 Вызывает mpfr_add_ui(a.data(), y.data(), x, GMP_RNDN)
```

<a id="sym-1703359"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1490 · function

```
void boost::multiprecision::backends::eval_add(mpfr_float_backend<D1,A1> & a,long x,const mpfr_float_backend<D2,A2> & y)
```

AST · строки 1490–1499

```
1492 Если (x < 0)
1494   Вызывает mpfr_ui_sub(a.data(), boost::multiprecision::detail::unsigned_abs(x), y.data(), GMP_RNDN)
1495   Вызывает mpfr_neg(a.data(), a.data(), GMP_RNDN)
1497 Иначе
1498   Вызывает mpfr_add_ui(a.data(), y.data(), x, GMP_RNDN)
```

<a id="sym-1703360"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1501 · function

```
void boost::multiprecision::backends::eval_subtract(mpfr_float_backend<D1,A1> & a,const mpfr_float_backend<D2,A2> & x,const mpfr_float_backend<D3,A3> & y)
```

AST · строки 1501–1504

```
1503 Вызывает mpfr_sub(a.data(), x.data(), y.data(), GMP_RNDN)
```

<a id="sym-1703361"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1506 · function

```
void boost::multiprecision::backends::eval_subtract(mpfr_float_backend<D1,A1> & a,const mpfr_float_backend<D2,A2> & x,unsigned long y)
```

AST · строки 1506–1509

```
1508 Вызывает mpfr_sub_ui(a.data(), x.data(), y, GMP_RNDN)
```

<a id="sym-1703362"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1511 · function

```
void boost::multiprecision::backends::eval_subtract(mpfr_float_backend<D1,A1> & a,const mpfr_float_backend<D2,A2> & x,long y)
```

AST · строки 1511–1517

```
1513 Если (y < 0)
1514   Вызывает mpfr_add_ui(a.data(), x.data(), boost::multiprecision::detail::unsigned_abs(y), GMP_RNDN)
1515 Иначе
1516   Вызывает mpfr_sub_ui(a.data(), x.data(), static_cast<typename std::make_unsigned<long>::type>(y), GMP_RNDN)
```

<a id="sym-1703363"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1519 · function

```
void boost::multiprecision::backends::eval_subtract(mpfr_float_backend<D1,A1> & a,unsigned long x,const mpfr_float_backend<D2,A2> & y)
```

AST · строки 1519–1522

```
1521 Вызывает mpfr_ui_sub(a.data(), x, y.data(), GMP_RNDN)
```

<a id="sym-1703364"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1524 · function

```
void boost::multiprecision::backends::eval_subtract(mpfr_float_backend<D1,A1> & a,long x,const mpfr_float_backend<D2,A2> & y)
```

AST · строки 1524–1533

```
1526 Если (x < 0)
1528   Вызывает mpfr_add_ui(a.data(), y.data(), boost::multiprecision::detail::unsigned_abs(x), GMP_RNDN)
1529   Вызывает mpfr_neg(a.data(), a.data(), GMP_RNDN)
1531 Иначе
1532   Вызывает mpfr_ui_sub(a.data(), x, y.data(), GMP_RNDN)
```

<a id="sym-1703365"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1536 · function

```
void boost::multiprecision::backends::eval_multiply(mpfr_float_backend<D1,A1> & a,const mpfr_float_backend<D2,A2> & x,const mpfr_float_backend<D3,A3> & y)
```

AST · строки 1536–1542

```
1538 Если ((void*)&x == (void*)&y)
1539   Вызывает mpfr_sqr(a.data(), x.data(), GMP_RNDN)
1540 Иначе
1541   Вызывает mpfr_mul(a.data(), x.data(), y.data(), GMP_RNDN)
```

<a id="sym-1703366"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1544 · function

```
void boost::multiprecision::backends::eval_multiply(mpfr_float_backend<D1,A1> & a,const mpfr_float_backend<D2,A2> & x,unsigned long y)
```

AST · строки 1544–1547

```
1546 Вызывает mpfr_mul_ui(a.data(), x.data(), y, GMP_RNDN)
```

<a id="sym-1703367"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1549 · function

```
void boost::multiprecision::backends::eval_multiply(mpfr_float_backend<D1,A1> & a,const mpfr_float_backend<D2,A2> & x,long y)
```

AST · строки 1549–1558

```
1551 Если (y < 0)
1553   Вызывает mpfr_mul_ui(a.data(), x.data(), boost::multiprecision::detail::unsigned_abs(y), GMP_RNDN)
1554   Вызывает a.negate()
1556 Иначе
1557   Вызывает mpfr_mul_ui(a.data(), x.data(), y, GMP_RNDN)
```

<a id="sym-1703368"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1560 · function

```
void boost::multiprecision::backends::eval_multiply(mpfr_float_backend<D1,A1> & a,unsigned long x,const mpfr_float_backend<D2,A2> & y)
```

AST · строки 1560–1563

```
1562 Вызывает mpfr_mul_ui(a.data(), y.data(), x, GMP_RNDN)
```

<a id="sym-1703369"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1565 · function

```
void boost::multiprecision::backends::eval_multiply(mpfr_float_backend<D1,A1> & a,long x,const mpfr_float_backend<D2,A2> & y)
```

AST · строки 1565–1574

```
1567 Если (x < 0)
1569   Вызывает mpfr_mul_ui(a.data(), y.data(), boost::multiprecision::detail::unsigned_abs(x), GMP_RNDN)
1570   Вызывает mpfr_neg(a.data(), a.data(), GMP_RNDN)
1572 Иначе
1573   Вызывает mpfr_mul_ui(a.data(), y.data(), x, GMP_RNDN)
```

<a id="sym-1703370"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1577 · function

```
void boost::multiprecision::backends::eval_divide(mpfr_float_backend<D1,A1> & a,const mpfr_float_backend<D2,A2> & x,const mpfr_float_backend<D3,A3> & y)
```

AST · строки 1577–1580

```
1579 Вызывает mpfr_div(a.data(), x.data(), y.data(), GMP_RNDN)
```

<a id="sym-1703371"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1582 · function

```
void boost::multiprecision::backends::eval_divide(mpfr_float_backend<D1,A1> & a,const mpfr_float_backend<D2,A2> & x,unsigned long y)
```

AST · строки 1582–1585

```
1584 Вызывает mpfr_div_ui(a.data(), x.data(), y, GMP_RNDN)
```

<a id="sym-1703372"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1587 · function

```
void boost::multiprecision::backends::eval_divide(mpfr_float_backend<D1,A1> & a,const mpfr_float_backend<D2,A2> & x,long y)
```

AST · строки 1587–1596

```
1589 Если (y < 0)
1591   Вызывает mpfr_div_ui(a.data(), x.data(), boost::multiprecision::detail::unsigned_abs(y), GMP_RNDN)
1592   Вызывает a.negate()
1594 Иначе
1595   Вызывает mpfr_div_ui(a.data(), x.data(), y, GMP_RNDN)
```

<a id="sym-1703373"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1598 · function

```
void boost::multiprecision::backends::eval_divide(mpfr_float_backend<D1,A1> & a,unsigned long x,const mpfr_float_backend<D2,A2> & y)
```

AST · строки 1598–1601

```
1600 Вызывает mpfr_ui_div(a.data(), x, y.data(), GMP_RNDN)
```

<a id="sym-1703374"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1603 · function

```
void boost::multiprecision::backends::eval_divide(mpfr_float_backend<D1,A1> & a,long x,const mpfr_float_backend<D2,A2> & y)
```

AST · строки 1603–1612

```
1605 Если (x < 0)
1607   Вызывает mpfr_ui_div(a.data(), boost::multiprecision::detail::unsigned_abs(x), y.data(), GMP_RNDN)
1608   Вызывает mpfr_neg(a.data(), a.data(), GMP_RNDN)
1610 Иначе
1611   Вызывает mpfr_ui_div(a.data(), x, y.data(), GMP_RNDN)
```

<a id="sym-1703375"></a>

## boost::multiprecision::backends::eval_is_zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1615 · function

```
bool boost::multiprecision::backends::eval_is_zero(const mpfr_float_backend<digits10,AllocationType> & val)
```

AST · строки 1615–1618

```
1617 Возвращает 0 != mpfr_zero_p(val.data())
```

<a id="sym-1703376"></a>

## boost::multiprecision::backends::eval_get_sign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1620 · function

```
int boost::multiprecision::backends::eval_get_sign(const mpfr_float_backend<digits10,AllocationType> & val)
```

AST · строки 1620–1623

```
1622 Возвращает mpfr_sgn(val.data())
```

<a id="sym-1703377"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1626 · function

```
void boost::multiprecision::backends::eval_convert_to(unsigned long * result,const mpfr_float_backend<digits10,AllocationType> & val)
```

AST · строки 1626–1633

```
1628 Если (mpfr_nan_p(val.data()))
1630   Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error("Could not convert NaN to integer."))
1632 Записывает в *result значение mpfr_get_ui(val.data(), GMP_RNDZ)
```

<a id="sym-1703378"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1635 · function

```
void boost::multiprecision::backends::eval_convert_to(long * result,const mpfr_float_backend<digits10,AllocationType> & val)
```

AST · строки 1635–1642

```
1637 Если (mpfr_nan_p(val.data()))
1639   Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error("Could not convert NaN to integer."))
1641 Записывает в *result значение mpfr_get_si(val.data(), GMP_RNDZ)
```

<a id="sym-1703379"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1645 · function

```
void boost::multiprecision::backends::eval_convert_to(unsigned long long * result,const mpfr_float_backend<digits10,AllocationType> & val)
```

AST · строки 1645–1652

```
1647 Если (mpfr_nan_p(val.data()))
1649   Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error("Could not convert NaN to integer."))
1651 Записывает в *result значение mpfr_get_uj(val.data(), GMP_RNDZ)
```

<a id="sym-1703380"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1654 · function

```
void boost::multiprecision::backends::eval_convert_to(long long * result,const mpfr_float_backend<digits10,AllocationType> & val)
```

AST · строки 1654–1661

```
1656 Если (mpfr_nan_p(val.data()))
1658   Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error("Could not convert NaN to integer."))
1660 Записывает в *result значение mpfr_get_sj(val.data(), GMP_RNDZ)
```

<a id="sym-1703381"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1664 · function

```
void boost::multiprecision::backends::eval_convert_to(float * result,const mpfr_float_backend<digits10,AllocationType> & val)
```

AST · строки 1664–1667

```
1666 Записывает в *result значение mpfr_get_flt(val.data(), GMP_RNDN)
```

<a id="sym-1703382"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1669 · function

```
void boost::multiprecision::backends::eval_convert_to(double * result,const mpfr_float_backend<digits10,AllocationType> & val)
```

AST · строки 1669–1672

```
1671 Записывает в *result значение mpfr_get_d(val.data(), GMP_RNDN)
```

<a id="sym-1703383"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1674 · function

```
void boost::multiprecision::backends::eval_convert_to(long double * result,const mpfr_float_backend<digits10,AllocationType> & val)
```

AST · строки 1674–1677

```
1676 Записывает в *result значение mpfr_get_ld(val.data(), GMP_RNDN)
```

<a id="sym-1703384"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1681 · function

```
void boost::multiprecision::backends::eval_convert_to(int128_type * result,const mpfr_float_backend<digits10,AllocationType> & val)
```

AST · строки 1681–1686

```
1683 Объявляет — gmp_int i;
1684 Вызывает mpfr_get_z(i.data(), val.data(), GMP_RNDN)
1685 Вызывает eval_convert_to(result, i)
```

<a id="sym-1703385"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1688 · function

```
void boost::multiprecision::backends::eval_convert_to(uint128_type * result,const mpfr_float_backend<digits10,AllocationType> & val)
```

AST · строки 1688–1693

```
1690 Объявляет — gmp_int i;
1691 Вызывает mpfr_get_z(i.data(), val.data(), GMP_RNDN)
1692 Вызывает eval_convert_to(result, i)
```

<a id="sym-1703386"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1697 · function

```
void boost::multiprecision::backends::eval_convert_to(float128_type * result,const mpfr_float_backend<digits10,AllocationType> & val)
```

AST · строки 1697–1700

```
1699 Записывает в *result значение float128_procs::strtoflt128(val.str(0, std::ios_base::scientific).c_str(), nullptr)
```

<a id="sym-1703387"></a>

## boost::multiprecision::backends::eval_sqrt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1707 · function

```
void boost::multiprecision::backends::eval_sqrt(mpfr_float_backend<Digits10,AllocateType> & result,const mpfr_float_backend<Digits10,AllocateType> & val)
```

AST · строки 1707–1710

```
1709 Вызывает mpfr_sqrt(result.data(), val.data(), GMP_RNDN)
```

<a id="sym-1703388"></a>

## boost::multiprecision::backends::eval_abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1713 · function

```
void boost::multiprecision::backends::eval_abs(mpfr_float_backend<Digits10,AllocateType> & result,const mpfr_float_backend<Digits10,AllocateType> & val)
```

AST · строки 1713–1716

```
1715 Вызывает mpfr_abs(result.data(), val.data(), GMP_RNDN)
```

<a id="sym-1703389"></a>

## boost::multiprecision::backends::eval_fabs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1719 · function

```
void boost::multiprecision::backends::eval_fabs(mpfr_float_backend<Digits10,AllocateType> & result,const mpfr_float_backend<Digits10,AllocateType> & val)
```

AST · строки 1719–1722

```
1721 Вызывает mpfr_abs(result.data(), val.data(), GMP_RNDN)
```

<a id="sym-1703390"></a>

## boost::multiprecision::backends::eval_ceil

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1724 · function

```
void boost::multiprecision::backends::eval_ceil(mpfr_float_backend<Digits10,AllocateType> & result,const mpfr_float_backend<Digits10,AllocateType> & val)
```

AST · строки 1724–1727

```
1726 Вызывает mpfr_ceil(result.data(), val.data())
```

<a id="sym-1703391"></a>

## boost::multiprecision::backends::eval_floor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1729 · function

```
void boost::multiprecision::backends::eval_floor(mpfr_float_backend<Digits10,AllocateType> & result,const mpfr_float_backend<Digits10,AllocateType> & val)
```

AST · строки 1729–1732

```
1731 Вызывает mpfr_floor(result.data(), val.data())
```

<a id="sym-1703392"></a>

## boost::multiprecision::backends::eval_trunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1734 · function

```
void boost::multiprecision::backends::eval_trunc(mpfr_float_backend<Digits10,AllocateType> & result,const mpfr_float_backend<Digits10,AllocateType> & val)
```

AST · строки 1734–1737

```
1736 Вызывает mpfr_trunc(result.data(), val.data())
```

<a id="sym-1703393"></a>

## boost::multiprecision::backends::eval_ldexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1739 · function

```
void boost::multiprecision::backends::eval_ldexp(mpfr_float_backend<Digits10,AllocateType> & result,const mpfr_float_backend<Digits10,AllocateType> & val,long e)
```

AST · строки 1739–1749

```
1741 Операция — using local_uint_type = typename boost::multiprecision::detail::make_unsigned<long>::type;
1743 Если (e > 0)
1744   Вызывает mpfr_mul_2exp(result.data(), val.data(), static_cast<local_uint_type>(e), GMP_RNDN)
1745 Иначе
1745   Если (e < 0)
1746     Вызывает mpfr_div_2exp(result.data(), val.data(), static_cast<local_uint_type>(-e), GMP_RNDN)
1747   Иначе
1748     Записывает в result значение val
```

<a id="sym-1703394"></a>

## boost::multiprecision::backends::eval_frexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1751 · function

```
void boost::multiprecision::backends::eval_frexp(mpfr_float_backend<Digits10,AllocateType> & result,const mpfr_float_backend<Digits10,AllocateType> & val,int * e)
```

AST · строки 1751–1765

```
1753 Если (mpfr_zero_p(val.data()))
1755   Записывает в *e значение 0
1756   Записывает в result значение val
1757   Завершает вызов без значения
1759 Объявляет — mp_exp_t v = mpfr_get_exp(val.data());
1760 Записывает в *e значение static_cast<int>(v)
1761 Если (v)
1762   Вызывает eval_ldexp(result, val, -v)
1763 Иначе
1764   Записывает в result значение val
```

<a id="sym-1703395"></a>

## boost::multiprecision::backends::eval_frexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1767 · function

```
void boost::multiprecision::backends::eval_frexp(mpfr_float_backend<Digits10,AllocateType> & result,const mpfr_float_backend<Digits10,AllocateType> & val,long * e)
```

AST · строки 1767–1781

```
1769 Если (mpfr_zero_p(val.data()))
1771   Записывает в *e значение 0
1772   Записывает в result значение val
1773   Завершает вызов без значения
1775 Объявляет — mp_exp_t v = mpfr_get_exp(val.data());
1776 Записывает в *e значение v
1777 Если (v)
1778   Вызывает eval_ldexp(result, val, -v)
1779 Иначе
1780   Записывает в result значение val
```

<a id="sym-1703396"></a>

## boost::multiprecision::backends::eval_fpclassify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1784 · function

```
int boost::multiprecision::backends::eval_fpclassify(const mpfr_float_backend<Digits10,AllocateType> & val)
```

AST · строки 1784–1787

```
1786 Возвращает mpfr_inf_p(val.data()) ? FP_INFINITE : mpfr_nan_p(val.data()) ? FP_NAN : mpfr_zero_p(val.data()) ? FP_ZERO : FP_NORMAL
```

<a id="sym-1703397"></a>

## boost::multiprecision::backends::eval_pow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1790 · function

```
void boost::multiprecision::backends::eval_pow(mpfr_float_backend<Digits10,AllocateType> & result,const mpfr_float_backend<Digits10,AllocateType> & b,const mpfr_float_backend<Digits10,AllocateType> & e)
```

AST · строки 1790–1798

```
1792 Если (mpfr_zero_p(b.data()) && mpfr_integer_p(e.data()) && (mpfr_signbit(e.data()) == 0) && mpfr_fits_ulong_p(e.data(), GMP_RNDN) && (mpfr_get_ui(e.data(), GMP_RNDN) & 1))
1794   Вызывает mpfr_set(result.data(), b.data(), GMP_RNDN)
1796 Иначе
1797   Вызывает mpfr_pow(result.data(), b.data(), e.data(), GMP_RNDN)
```

<a id="sym-1703398"></a>

## boost::multiprecision::backends::eval_pow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1813 · function

```
boost::multiprecision::backends::eval_pow(mpfr_float_backend<Digits10,AllocateType> & result,const mpfr_float_backend<Digits10,AllocateType> & b,const Integer & e)
```

AST · строки 1813–1816

```
1815 Вызывает mpfr_pow_si(result.data(), b.data(), e, GMP_RNDN)
```

<a id="sym-1703399"></a>

## boost::multiprecision::backends::eval_pow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1820 · function

```
std::enable_if<boost::multiprecision::detail::is_unsigned<Integer>::value && (BOOST_MP_ENABLE_IF_WORKAROUND (sizeof (Integer)<=sizeof (long)))>::type boost::multiprecision::backends::eval_pow(mpfr_float_backend<Digits10,AllocateType> & result,const mpfr_float_backend<Digits10,AllocateType> & b,const Integer & e)
```

AST · строки 1820–1823

```
1822 Вызывает mpfr_pow_ui(result.data(), b.data(), e, GMP_RNDN)
```

<a id="sym-1703400"></a>

## boost::multiprecision::backends::eval_exp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1828 · function

```
void boost::multiprecision::backends::eval_exp(mpfr_float_backend<Digits10,AllocateType> & result,const mpfr_float_backend<Digits10,AllocateType> & arg)
```

AST · строки 1828–1831

```
1830 Вызывает mpfr_exp(result.data(), arg.data(), GMP_RNDN)
```

<a id="sym-1703401"></a>

## boost::multiprecision::backends::eval_exp2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1834 · function

```
void boost::multiprecision::backends::eval_exp2(mpfr_float_backend<Digits10,AllocateType> & result,const mpfr_float_backend<Digits10,AllocateType> & arg)
```

AST · строки 1834–1837

```
1836 Вызывает mpfr_exp2(result.data(), arg.data(), GMP_RNDN)
```

<a id="sym-1703402"></a>

## boost::multiprecision::backends::eval_log

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1840 · function

```
void boost::multiprecision::backends::eval_log(mpfr_float_backend<Digits10,AllocateType> & result,const mpfr_float_backend<Digits10,AllocateType> & arg)
```

AST · строки 1840–1843

```
1842 Вызывает mpfr_log(result.data(), arg.data(), GMP_RNDN)
```

<a id="sym-1703403"></a>

## boost::multiprecision::backends::eval_log10

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1846 · function

```
void boost::multiprecision::backends::eval_log10(mpfr_float_backend<Digits10,AllocateType> & result,const mpfr_float_backend<Digits10,AllocateType> & arg)
```

AST · строки 1846–1849

```
1848 Вызывает mpfr_log10(result.data(), arg.data(), GMP_RNDN)
```

<a id="sym-1703404"></a>

## boost::multiprecision::backends::eval_sin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1852 · function

```
void boost::multiprecision::backends::eval_sin(mpfr_float_backend<Digits10,AllocateType> & result,const mpfr_float_backend<Digits10,AllocateType> & arg)
```

AST · строки 1852–1855

```
1854 Вызывает mpfr_sin(result.data(), arg.data(), GMP_RNDN)
```

<a id="sym-1703405"></a>

## boost::multiprecision::backends::eval_cos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1858 · function

```
void boost::multiprecision::backends::eval_cos(mpfr_float_backend<Digits10,AllocateType> & result,const mpfr_float_backend<Digits10,AllocateType> & arg)
```

AST · строки 1858–1861

```
1860 Вызывает mpfr_cos(result.data(), arg.data(), GMP_RNDN)
```

<a id="sym-1703406"></a>

## boost::multiprecision::backends::eval_tan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1864 · function

```
void boost::multiprecision::backends::eval_tan(mpfr_float_backend<Digits10,AllocateType> & result,const mpfr_float_backend<Digits10,AllocateType> & arg)
```

AST · строки 1864–1867

```
1866 Вызывает mpfr_tan(result.data(), arg.data(), GMP_RNDN)
```

<a id="sym-1703407"></a>

## boost::multiprecision::backends::eval_asin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1870 · function

```
void boost::multiprecision::backends::eval_asin(mpfr_float_backend<Digits10,AllocateType> & result,const mpfr_float_backend<Digits10,AllocateType> & arg)
```

AST · строки 1870–1873

```
1872 Вызывает mpfr_asin(result.data(), arg.data(), GMP_RNDN)
```

<a id="sym-1703408"></a>

## boost::multiprecision::backends::eval_acos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1876 · function

```
void boost::multiprecision::backends::eval_acos(mpfr_float_backend<Digits10,AllocateType> & result,const mpfr_float_backend<Digits10,AllocateType> & arg)
```

AST · строки 1876–1879

```
1878 Вызывает mpfr_acos(result.data(), arg.data(), GMP_RNDN)
```

<a id="sym-1703409"></a>

## boost::multiprecision::backends::eval_atan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1882 · function

```
void boost::multiprecision::backends::eval_atan(mpfr_float_backend<Digits10,AllocateType> & result,const mpfr_float_backend<Digits10,AllocateType> & arg)
```

AST · строки 1882–1885

```
1884 Вызывает mpfr_atan(result.data(), arg.data(), GMP_RNDN)
```

<a id="sym-1703410"></a>

## boost::multiprecision::backends::eval_atan2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1888 · function

```
void boost::multiprecision::backends::eval_atan2(mpfr_float_backend<Digits10,AllocateType> & result,const mpfr_float_backend<Digits10,AllocateType> & arg1,const mpfr_float_backend<Digits10,AllocateType> & arg2)
```

AST · строки 1888–1891

```
1890 Вызывает mpfr_atan2(result.data(), arg1.data(), arg2.data(), GMP_RNDN)
```

<a id="sym-1703411"></a>

## boost::multiprecision::backends::eval_sinh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1894 · function

```
void boost::multiprecision::backends::eval_sinh(mpfr_float_backend<Digits10,AllocateType> & result,const mpfr_float_backend<Digits10,AllocateType> & arg)
```

AST · строки 1894–1897

```
1896 Вызывает mpfr_sinh(result.data(), arg.data(), GMP_RNDN)
```

<a id="sym-1703412"></a>

## boost::multiprecision::backends::eval_cosh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1900 · function

```
void boost::multiprecision::backends::eval_cosh(mpfr_float_backend<Digits10,AllocateType> & result,const mpfr_float_backend<Digits10,AllocateType> & arg)
```

AST · строки 1900–1903

```
1902 Вызывает mpfr_cosh(result.data(), arg.data(), GMP_RNDN)
```

<a id="sym-1703413"></a>

## boost::multiprecision::backends::eval_tanh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1906 · function

```
void boost::multiprecision::backends::eval_tanh(mpfr_float_backend<Digits10,AllocateType> & result,const mpfr_float_backend<Digits10,AllocateType> & arg)
```

AST · строки 1906–1909

```
1908 Вызывает mpfr_tanh(result.data(), arg.data(), GMP_RNDN)
```

<a id="sym-1703414"></a>

## boost::multiprecision::backends::eval_log2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1912 · function

```
void boost::multiprecision::backends::eval_log2(mpfr_float_backend<Digits10,AllocateType> & result,const mpfr_float_backend<Digits10,AllocateType> & arg)
```

AST · строки 1912–1915

```
1914 Вызывает mpfr_log2(result.data(), arg.data(), GMP_RNDN)
```

<a id="sym-1703415"></a>

## boost::multiprecision::backends::eval_modf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1918 · function

```
void boost::multiprecision::backends::eval_modf(mpfr_float_backend<Digits10,AllocateType> & result,const mpfr_float_backend<Digits10,AllocateType> & arg,mpfr_float_backend<Digits10,AllocateType> * pipart)
```

AST · строки 1918–1929

```
1920 Если (pipart == nullptr)
1922   Объявляет — mpfr_float_backend<Digits10, AllocateType> ipart;
1923   Вызывает mpfr_modf(ipart.data(), result.data(), arg.data(), GMP_RNDN)
1925 Иначе
1927   Вызывает mpfr_modf(pipart->data(), result.data(), arg.data(), GMP_RNDN)
```

<a id="sym-1703416"></a>

## boost::multiprecision::backends::eval_remainder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1931 · function

```
void boost::multiprecision::backends::eval_remainder(mpfr_float_backend<Digits10,AllocateType> & result,const mpfr_float_backend<Digits10,AllocateType> & a,const mpfr_float_backend<Digits10,AllocateType> & b)
```

AST · строки 1931–1934

```
1933 Вызывает mpfr_remainder(result.data(), a.data(), b.data(), GMP_RNDN)
```

<a id="sym-1703417"></a>

## boost::multiprecision::backends::eval_remquo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1936 · function

```
void boost::multiprecision::backends::eval_remquo(mpfr_float_backend<Digits10,AllocateType> & result,const mpfr_float_backend<Digits10,AllocateType> & a,const mpfr_float_backend<Digits10,AllocateType> & b,int * pi)
```

AST · строки 1936–1942

```
1938 Объявляет — long l;
1939 Вызывает mpfr_remquo(result.data(), &l, a.data(), b.data(), GMP_RNDN)
1940 Если (pi)
1941   Записывает в *pi значение static_cast<int>(l)
```

<a id="sym-1703418"></a>

## boost::multiprecision::backends::eval_fmod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1945 · function

```
void boost::multiprecision::backends::eval_fmod(mpfr_float_backend<Digits10,AllocateType> & result,const mpfr_float_backend<Digits10,AllocateType> & a,const mpfr_float_backend<Digits10,AllocateType> & b)
```

AST · строки 1945–1948

```
1947 Вызывает mpfr_fmod(result.data(), a.data(), b.data(), GMP_RNDN)
```

<a id="sym-1703419"></a>

## boost::multiprecision::backends::eval_multiply_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1951 · function

```
void boost::multiprecision::backends::eval_multiply_add(mpfr_float_backend<Digits10,AllocateType> & result,const mpfr_float_backend<Digits10,AllocateType> & a,const mpfr_float_backend<Digits10,AllocateType> & b)
```

AST · строки 1951–1954

```
1953 Вызывает mpfr_fma(result.data(), a.data(), b.data(), result.data(), GMP_RNDN)
```

<a id="sym-1703420"></a>

## boost::multiprecision::backends::eval_multiply_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1957 · function

```
void boost::multiprecision::backends::eval_multiply_add(mpfr_float_backend<Digits10,AllocateType> & result,const mpfr_float_backend<Digits10,AllocateType> & a,const mpfr_float_backend<Digits10,AllocateType> & b,const mpfr_float_backend<Digits10,AllocateType> & c)
```

AST · строки 1957–1960

```
1959 Вызывает mpfr_fma(result.data(), a.data(), b.data(), c.data(), GMP_RNDN)
```

<a id="sym-1703421"></a>

## boost::multiprecision::backends::eval_multiply_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1963 · function

```
void boost::multiprecision::backends::eval_multiply_subtract(mpfr_float_backend<Digits10,AllocateType> & result,const mpfr_float_backend<Digits10,AllocateType> & a,const mpfr_float_backend<Digits10,AllocateType> & b)
```

AST · строки 1963–1967

```
1965 Вызывает mpfr_fms(result.data(), a.data(), b.data(), result.data(), GMP_RNDN)
1966 Вызывает result.negate()
```

<a id="sym-1703422"></a>

## boost::multiprecision::backends::eval_multiply_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1970 · function

```
void boost::multiprecision::backends::eval_multiply_subtract(mpfr_float_backend<Digits10,AllocateType> & result,const mpfr_float_backend<Digits10,AllocateType> & a,const mpfr_float_backend<Digits10,AllocateType> & b,const mpfr_float_backend<Digits10,AllocateType> & c)
```

AST · строки 1970–1973

```
1972 Вызывает mpfr_fms(result.data(), a.data(), b.data(), c.data(), GMP_RNDN)
```

<a id="sym-1703423"></a>

## boost::multiprecision::backends::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1976 · function

```
int eval_signbit boost::multiprecision::backends::BOOST_PREVENT_MACRO_SUBSTITUTION(const mpfr_float_backend<Digits10,AllocateType> & arg)
```

AST · строки 1976–1979

```
1978 Возвращает (arg.data()[0]._mpfr_sign < 0) ? 1 : 0
```

<a id="sym-1703424"></a>

## boost::multiprecision::backends::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 1982 · function

```
std::size_t boost::multiprecision::backends::hash_value(const mpfr_float_backend<Digits10,AllocateType> & val)
```

AST · строки 1982–1992

```
1984 Объявляет — std::size_t result = 0;
1985 Объявляет — std::size_t len = val.data()[0]._mpfr_prec / mp_bits_per_limb;
1986 Если (val.data()[0]._mpfr_prec % mp_bits_per_limb)
1987   Операция — ++len
1988 Цикл — for (std::size_t i = 0; i < len; ++i)
1989   Вызывает boost::multiprecision::detail::hash_combine(result, val.data()[0]._mpfr_d[i])
1990 Вызывает boost::multiprecision::detail::hash_combine(result, val.data()[0]._mpfr_exp, val.data()[0]._mpfr_sign)
1991 Возвращает result
```

<a id="sym-1703425"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2010 · function

```
boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> copysign boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> & a,const boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> & b)
```

AST · строки 2010–2013

```
2012 Возвращает (boost::multiprecision::signbit)(a) != (boost::multiprecision::signbit)(b) ? boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates>(-a) : a
```

<a id="sym-1703426"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2016 · function

```
boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> copysign boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & a,const boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & b)
```

AST · строки 2016–2019

```
2018 Возвращает (boost::multiprecision::signbit)(a) != (boost::multiprecision::signbit)(b) ? boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType> >, ExpressionTemplates>(-a) : a
```

<a id="sym-1703427"></a>

## boost::math::tools::digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2033 · prototype

```
int boost::math::tools::digits()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1703.md#sym-1702517) · [вариант 2](symbols-1703.md#sym-1702518) · [вариант 3](symbols-1703.md#sym-1702523) · [вариант 4](symbols-1703.md#sym-1702524) · [вариант 5](symbols-1704.md#sym-1703136) · [вариант 6](symbols-1704.md#sym-1703137) · [вариант 7](symbols-1704.md#sym-1703142) · [вариант 8](symbols-1704.md#sym-1703143) · [вариант 9](symbols-1704.md#sym-1703148) · [вариант 10](symbols-1704.md#sym-1703149) · [вариант 11](symbols-1704.md#sym-1703431) · [вариант 12](symbols-1704.md#sym-1703432) · [вариант 13](symbols-1704.md#sym-1703437) · [вариант 14](symbols-1704.md#sym-1703438) · [вариант 15](symbols-1704.md#sym-1703443) · [вариант 16](symbols-1704.md#sym-1703444)

<a id="sym-1703428"></a>

## boost::math::tools::max_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2036 · prototype

```
T boost::math::tools::max_value()
```

Реализация для этой записи пока не установлена.

<a id="sym-1703429"></a>

## boost::math::tools::min_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2039 · prototype

```
T boost::math::tools::min_value()
```

Реализация для этой записи пока не установлена.

<a id="sym-1703430"></a>

## boost::math::tools::set_output_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2043 · function

```
void boost::math::tools::set_output_precision(const boost::multiprecision::mpfr_float & val,std::ostream & os)
```

AST · строки 2043–2046

```
2045 Операция — os << std::setprecision(static_cast<int>(val.precision()))
```

<a id="sym-1703431"></a>

## boost::math::tools::digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2049 · function

```
int boost::math::tools::digits()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_MP_MPFR_HPP
```

Границы Ctags · строки 2049–2055

```
2054 Возвращает static_cast<int>(multiprecision::detail::digits10_2_2(boost::multiprecision::mpfr_float::thread_default_precision()))
```

<a id="sym-1703432"></a>

## boost::math::tools::digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2057 · function

```
int boost::math::tools::digits()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_MP_MPFR_HPP
```

Границы Ctags · строки 2057–2063

```
2062 Возвращает static_cast<int>(multiprecision::detail::digits10_2_2(boost::multiprecision::mpfr_float::thread_default_precision()))
```

<a id="sym-1703433"></a>

## boost::math::tools::max_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2067 · function

```
boost::multiprecision::mpfr_float boost::math::tools::max_value()
```

AST · строки 2067–2073

```
2069 Объявляет — boost::multiprecision::mpfr_float result(0.5);
2070 Вызывает mpfr_mul_2exp(result.backend().data(), result.backend().data(), static_cast<typename std::make_unsigned<mpfr_exp_t>::type>(mpfr_get_emax()), GMP_RNDN)
2071 Вызывает BOOST_MP_ASSERT(mpfr_number_p(result.backend().data()))
2072 Возвращает result
```

<a id="sym-1703434"></a>

## boost::math::tools::min_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2077 · function

```
boost::multiprecision::mpfr_float boost::math::tools::min_value()
```

AST · строки 2077–2083

```
2079 Объявляет — boost::multiprecision::mpfr_float result(0.5);
2080 Вызывает mpfr_div_2exp(result.backend().data(), result.backend().data(), static_cast<typename std::make_unsigned<mpfr_exp_t>::type>(-mpfr_get_emin()), GMP_RNDN)
2081 Вызывает BOOST_MP_ASSERT(mpfr_number_p(result.backend().data()))
2082 Возвращает result
```

<a id="sym-1703435"></a>

## boost::math::tools::max_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2087 · function

```
boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<0>,boost::multiprecision::et_off> boost::math::tools::max_value()
```

AST · строки 2087–2093

```
2089 Объявляет — boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<0>, boost::multiprecision::et_off> result(0.5);
2090 Вызывает mpfr_mul_2exp(result.backend().data(), result.backend().data(), static_cast<typename std::make_unsigned<mpfr_exp_t>::type>(mpfr_get_emax()), GMP_RNDN)
2091 Вызывает BOOST_MP_ASSERT(mpfr_number_p(result.backend().data()))
2092 Возвращает result
```

<a id="sym-1703436"></a>

## boost::math::tools::min_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2097 · function

```
boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<0>,boost::multiprecision::et_off> boost::math::tools::min_value()
```

AST · строки 2097–2103

```
2099 Объявляет — boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<0>, boost::multiprecision::et_off> result(0.5);
2100 Вызывает mpfr_div_2exp(result.backend().data(), result.backend().data(), static_cast<typename std::make_unsigned<mpfr_exp_t>::type>(-mpfr_get_emin()), GMP_RNDN)
2101 Вызывает BOOST_MP_ASSERT(mpfr_number_p(result.backend().data()))
2102 Возвращает result
```

<a id="sym-1703437"></a>

## boost::math::tools::digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2108 · function

```
int boost::math::tools::digits()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_MP_MPFR_HPP
```

Границы Ctags · строки 2108–2114

```
2113 Возвращает static_cast<int>(multiprecision::detail::digits10_2_2(boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float::backend_type> >::thread_default_precision()))
```

<a id="sym-1703438"></a>

## boost::math::tools::digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2116 · function

```
int boost::math::tools::digits()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_MP_MPFR_HPP
```

Границы Ctags · строки 2116–2122

```
2121 Возвращает static_cast<int>(multiprecision::detail::digits10_2_2(boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float::backend_type> >::thread_default_precision()))
```

<a id="sym-1703439"></a>

## boost::math::tools::max_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2126 · function

```
boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float::backend_type>> boost::math::tools::max_value()
```

AST · строки 2126–2129

```
2128 Возвращает max_value<boost::multiprecision::mpfr_float>().backend()
```

<a id="sym-1703440"></a>

## boost::math::tools::min_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2133 · function

```
boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float::backend_type>> boost::math::tools::min_value()
```

AST · строки 2133–2136

```
2135 Возвращает min_value<boost::multiprecision::mpfr_float>().backend()
```

<a id="sym-1703441"></a>

## boost::math::tools::max_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2140 · function

```
boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<0>>,boost::multiprecision::et_off> boost::math::tools::max_value()
```

AST · строки 2140–2143

```
2142 Возвращает max_value<boost::multiprecision::mpfr_float>().backend()
```

<a id="sym-1703442"></a>

## boost::math::tools::min_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2147 · function

```
boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<0>>,boost::multiprecision::et_off> boost::math::tools::min_value()
```

AST · строки 2147–2150

```
2149 Возвращает min_value<boost::multiprecision::mpfr_float>().backend()
```

<a id="sym-1703443"></a>

## boost::math::tools::digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2156 · function

```
int boost::math::tools::digits()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_MP_MPFR_HPP
```

Границы Ctags · строки 2156–2162

```
2161 Возвращает static_cast<int>(multiprecision::detail::digits10_2_2(boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float::backend_type> >::default_precision()))
```

<a id="sym-1703444"></a>

## boost::math::tools::digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2164 · function

```
int boost::math::tools::digits()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_MP_MPFR_HPP
```

Границы Ctags · строки 2164–2170

```
2169 Возвращает static_cast<int>(multiprecision::detail::digits10_2_2(boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float::backend_type> >::default_precision()))
```

<a id="sym-1703445"></a>

## boost::math::tools::max_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2174 · function

```
boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float::backend_type>> boost::math::tools::max_value()
```

AST · строки 2174–2177

```
2176 Возвращает max_value<boost::multiprecision::mpfr_float>().backend()
```

<a id="sym-1703446"></a>

## boost::math::tools::min_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2181 · function

```
boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float::backend_type>> boost::math::tools::min_value()
```

AST · строки 2181–2184

```
2183 Возвращает min_value<boost::multiprecision::mpfr_float>().backend()
```

<a id="sym-1703447"></a>

## boost::math::tools::max_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2188 · function

```
boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<0>>,boost::multiprecision::et_off> boost::math::tools::max_value()
```

AST · строки 2188–2191

```
2190 Возвращает max_value<boost::multiprecision::mpfr_float>().backend()
```

<a id="sym-1703448"></a>

## boost::math::tools::min_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2195 · function

```
boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<0>>,boost::multiprecision::et_off> boost::math::tools::min_value()
```

AST · строки 2195–2198

```
2197 Возвращает min_value<boost::multiprecision::mpfr_float>().backend()
```

<a id="sym-1703449"></a>

## boost::math::constants::detail::constant_pi::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2218 · function

```
const result_type & boost::math::constants::detail::constant_pi::get(const std::integral_constant<int,N> &)
```

Границы Ctags · строки 2218–2223

```
2221 Объявляет — static result_type result{get(std::integral_constant<int, 0>())};
2222 Возвращает result
```

<a id="sym-1703450"></a>

## boost::math::constants::detail::constant_pi::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2224 · function

```
const result_type boost::math::constants::detail::constant_pi::get(const std::integral_constant<int,0> &)
```

AST · строки 2224–2229

```
2226 Объявляет — result_type result;
2227 Вызывает mpfr_const_pi(result.backend().data(), GMP_RNDN)
2228 Возвращает result
```

<a id="sym-1703451"></a>

## boost::math::constants::detail::constant_ln_two::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2236 · function

```
const result_type & boost::math::constants::detail::constant_ln_two::get(const std::integral_constant<int,N> &)
```

Границы Ctags · строки 2236–2241

```
2239 Объявляет — static result_type result{get(std::integral_constant<int, 0>())};
2240 Возвращает result
```

<a id="sym-1703452"></a>

## boost::math::constants::detail::constant_ln_two::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2242 · function

```
const result_type boost::math::constants::detail::constant_ln_two::get(const std::integral_constant<int,0> &)
```

AST · строки 2242–2247

```
2244 Объявляет — result_type result;
2245 Вызывает mpfr_const_log2(result.backend().data(), GMP_RNDN)
2246 Возвращает result
```

<a id="sym-1703453"></a>

## boost::math::constants::detail::constant_euler::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2254 · function

```
const result_type & boost::math::constants::detail::constant_euler::get(const std::integral_constant<int,N> &)
```

Границы Ctags · строки 2254–2259

```
2257 Объявляет — static result_type result{get(std::integral_constant<int, 0>())};
2258 Возвращает result
```

<a id="sym-1703454"></a>

## boost::math::constants::detail::constant_euler::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2260 · function

```
const result_type boost::math::constants::detail::constant_euler::get(const std::integral_constant<int,0> &)
```

AST · строки 2260–2265

```
2262 Объявляет — result_type result;
2263 Вызывает mpfr_const_euler(result.backend().data(), GMP_RNDN)
2264 Возвращает result
```

<a id="sym-1703455"></a>

## boost::math::constants::detail::constant_catalan::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2272 · function

```
const result_type & boost::math::constants::detail::constant_catalan::get(const std::integral_constant<int,N> &)
```

Границы Ctags · строки 2272–2277

```
2275 Объявляет — static result_type result{get(std::integral_constant<int, 0>())};
2276 Возвращает result
```

<a id="sym-1703456"></a>

## boost::math::constants::detail::constant_catalan::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2278 · function

```
const result_type boost::math::constants::detail::constant_catalan::get(const std::integral_constant<int,0> &)
```

AST · строки 2278–2283

```
2280 Объявляет — result_type result;
2281 Вызывает mpfr_const_catalan(result.backend().data(), GMP_RNDN)
2282 Возвращает result
```

<a id="sym-1703457"></a>

## boost::math::constants::detail::constant_pi::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2293 · function

```
const result_type & boost::math::constants::detail::constant_pi::get(const std::integral_constant<int,N> &)
```

Границы Ctags · строки 2293–2298

```
2296 Объявляет — static result_type result{get(std::integral_constant<int, 0>())};
2297 Возвращает result
```

<a id="sym-1703458"></a>

## boost::math::constants::detail::constant_pi::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2299 · function

```
const result_type boost::math::constants::detail::constant_pi::get(const std::integral_constant<int,0> &)
```

AST · строки 2299–2305

```
2301 Объявляет — result_type result;
2302 Вызывает mpfr_const_pi(result.backend().value().data(), GMP_RNDN)
2303 Вызывает result.backend().update_view()
2304 Возвращает result
```

<a id="sym-1703459"></a>

## boost::math::constants::detail::constant_ln_two::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2312 · function

```
const result_type & boost::math::constants::detail::constant_ln_two::get(const std::integral_constant<int,N> &)
```

Границы Ctags · строки 2312–2317

```
2315 Объявляет — static result_type result{get(std::integral_constant<int, 0>())};
2316 Возвращает result
```

<a id="sym-1703460"></a>

## boost::math::constants::detail::constant_ln_two::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2318 · function

```
const result_type boost::math::constants::detail::constant_ln_two::get(const std::integral_constant<int,0> &)
```

AST · строки 2318–2324

```
2320 Объявляет — result_type result;
2321 Вызывает mpfr_const_log2(result.backend().value().data(), GMP_RNDN)
2322 Вызывает result.backend().update_view()
2323 Возвращает result
```

<a id="sym-1703461"></a>

## boost::math::constants::detail::constant_euler::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2331 · function

```
const result_type & boost::math::constants::detail::constant_euler::get(const std::integral_constant<int,N> &)
```

Границы Ctags · строки 2331–2336

```
2334 Объявляет — static result_type result{get(std::integral_constant<int, 0>())};
2335 Возвращает result
```

<a id="sym-1703462"></a>

## boost::math::constants::detail::constant_euler::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2337 · function

```
const result_type boost::math::constants::detail::constant_euler::get(const std::integral_constant<int,0> &)
```

AST · строки 2337–2343

```
2339 Объявляет — result_type result;
2340 Вызывает mpfr_const_euler(result.backend().value().data(), GMP_RNDN)
2341 Вызывает result.backend().update_view()
2342 Возвращает result
```

<a id="sym-1703463"></a>

## boost::math::constants::detail::constant_catalan::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2350 · function

```
const result_type & boost::math::constants::detail::constant_catalan::get(const std::integral_constant<int,N> &)
```

Границы Ctags · строки 2350–2355

```
2353 Объявляет — static result_type result{get(std::integral_constant<int, 0>())};
2354 Возвращает result
```

<a id="sym-1703464"></a>

## boost::math::constants::detail::constant_catalan::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2356 · function

```
const result_type boost::math::constants::detail::constant_catalan::get(const std::integral_constant<int,0> &)
```

AST · строки 2356–2362

```
2358 Объявляет — result_type result;
2359 Вызывает mpfr_const_catalan(result.backend().value().data(), GMP_RNDN)
2360 Вызывает result.backend().update_view()
2361 Возвращает result
```

<a id="sym-1703465"></a>

## boost::math::constants::detail::constant_pi::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2373 · function

```
const result_type & boost::math::constants::detail::constant_pi::get(const std::integral_constant<int,N> &)
```

Границы Ctags · строки 2373–2378

```
2376 Объявляет — static result_type result{get(std::integral_constant<int, 0>())};
2377 Возвращает result
```

<a id="sym-1703466"></a>

## boost::math::constants::detail::constant_pi::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2379 · function

```
const result_type boost::math::constants::detail::constant_pi::get(const std::integral_constant<int,0> &)
```

AST · строки 2379–2384

```
2381 Объявляет — result_type result;
2382 Вызывает mpfr_const_pi(result.backend().value().data(), GMP_RNDN)
2383 Возвращает result
```

<a id="sym-1703467"></a>

## boost::math::constants::detail::constant_ln_two::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2391 · function

```
const result_type & boost::math::constants::detail::constant_ln_two::get(const std::integral_constant<int,N> &)
```

Границы Ctags · строки 2391–2396

```
2394 Объявляет — static result_type result{get(std::integral_constant<int, 0>())};
2395 Возвращает result
```

<a id="sym-1703468"></a>

## boost::math::constants::detail::constant_ln_two::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2397 · function

```
const result_type boost::math::constants::detail::constant_ln_two::get(const std::integral_constant<int,0> &)
```

AST · строки 2397–2402

```
2399 Объявляет — result_type result;
2400 Вызывает mpfr_const_log2(result.backend().value().data(), GMP_RNDN)
2401 Возвращает result
```

<a id="sym-1703469"></a>

## boost::math::constants::detail::constant_euler::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2409 · function

```
const result_type & boost::math::constants::detail::constant_euler::get(const std::integral_constant<int,N> &)
```

Границы Ctags · строки 2409–2414

```
2412 Объявляет — static result_type result{get(std::integral_constant<int, 0>())};
2413 Возвращает result
```

<a id="sym-1703470"></a>

## boost::math::constants::detail::constant_euler::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2415 · function

```
const result_type boost::math::constants::detail::constant_euler::get(const std::integral_constant<int,0> &)
```

AST · строки 2415–2420

```
2417 Объявляет — result_type result;
2418 Вызывает mpfr_const_euler(result.backend().value().data(), GMP_RNDN)
2419 Возвращает result
```

<a id="sym-1703471"></a>

## boost::math::constants::detail::constant_catalan::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2427 · function

```
const result_type & boost::math::constants::detail::constant_catalan::get(const std::integral_constant<int,N> &)
```

Границы Ctags · строки 2427–2432

```
2430 Объявляет — static result_type result{get(std::integral_constant<int, 0>())};
2431 Возвращает result
```

<a id="sym-1703472"></a>

## boost::math::constants::detail::constant_catalan::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2433 · function

```
const result_type boost::math::constants::detail::constant_catalan::get(const std::integral_constant<int,0> &)
```

AST · строки 2433–2438

```
2435 Объявляет — result_type result;
2436 Вызывает mpfr_const_catalan(result.backend().value().data(), GMP_RNDN)
2437 Возвращает result
```

<a id="sym-1703473"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2450 · function

```
boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> asinh boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> & arg)
```

AST · строки 2450–2457

```
2452 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates> > precision_guard(arg);
2454 Объявляет — boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates> result;
2455 Вызывает mpfr_asinh(result.backend().data(), arg.backend().data(), GMP_RNDN)
2456 Возвращает result
```

<a id="sym-1703474"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2459 · function

```
boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> acosh boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> & arg)
```

AST · строки 2459–2466

```
2461 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates> > precision_guard(arg);
2463 Объявляет — boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates> result;
2464 Вызывает mpfr_acosh(result.backend().data(), arg.backend().data(), GMP_RNDN)
2465 Возвращает result
```

<a id="sym-1703475"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2468 · function

```
boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> atanh boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> & arg)
```

AST · строки 2468–2475

```
2470 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates> > precision_guard(arg);
2472 Объявляет — boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates> result;
2473 Вызывает mpfr_atanh(result.backend().data(), arg.backend().data(), GMP_RNDN)
2474 Возвращает result
```

<a id="sym-1703476"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2477 · function

```
boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> cbrt boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> & arg)
```

AST · строки 2477–2484

```
2479 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates> > precision_guard(arg);
2481 Объявляет — boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates> result;
2482 Вызывает mpfr_cbrt(result.backend().data(), arg.backend().data(), GMP_RNDN)
2483 Возвращает result
```

<a id="sym-1703477"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2486 · function

```
boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> erf boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> & arg)
```

AST · строки 2486–2493

```
2488 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates> > precision_guard(arg);
2490 Объявляет — boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates> result;
2491 Вызывает mpfr_erf(result.backend().data(), arg.backend().data(), GMP_RNDN)
2492 Возвращает result
```

<a id="sym-1703478"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2495 · function

```
boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> erfc boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> & arg)
```

AST · строки 2495–2502

```
2497 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates> > precision_guard(arg);
2499 Объявляет — boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates> result;
2500 Вызывает mpfr_erfc(result.backend().data(), arg.backend().data(), GMP_RNDN)
2501 Возвращает result
```

<a id="sym-1703479"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2504 · function

```
boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> expm1 boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> & arg)
```

AST · строки 2504–2511

```
2506 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates> > precision_guard(arg);
2508 Объявляет — boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates> result;
2509 Вызывает mpfr_expm1(result.backend().data(), arg.backend().data(), GMP_RNDN)
2510 Возвращает result
```

<a id="sym-1703480"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2513 · function

```
boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> lgamma boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> & arg)
```

AST · строки 2513–2520

```
2515 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates> > precision_guard(arg);
2517 Объявляет — boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates> result;
2518 Вызывает mpfr_lngamma(result.backend().data(), arg.backend().data(), GMP_RNDN)
2519 Возвращает result
```

<a id="sym-1703481"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2522 · function

```
boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> tgamma boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> & arg)
```

AST · строки 2522–2529

```
2524 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates> > precision_guard(arg);
2526 Объявляет — boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates> result;
2527 Вызывает mpfr_gamma(result.backend().data(), arg.backend().data(), GMP_RNDN)
2528 Возвращает result
```

<a id="sym-1703482"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2531 · function

```
boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> log1p boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> & arg)
```

AST · строки 2531–2538

```
2533 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates> > precision_guard(arg);
2535 Объявляет — boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates> result;
2536 Вызывает mpfr_log1p(result.backend().data(), arg.backend().data(), GMP_RNDN)
2537 Возвращает result
```

<a id="sym-1703483"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2544 · function

```
boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> asinh boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg)
```

AST · строки 2544–2552

```
2546 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType> >, ExpressionTemplates> > precision_guard(arg);
2548 Объявляет — boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType> >, ExpressionTemplates> result;
2549 Вызывает mpfr_asinh(result.backend().value().data(), arg.backend().value().data(), GMP_RNDN)
2550 Вызывает result.backend().update_view()
2551 Возвращает result
```

<a id="sym-1703484"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2554 · function

```
boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> acosh boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg)
```

AST · строки 2554–2562

```
2556 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType> >, ExpressionTemplates> > precision_guard(arg);
2558 Объявляет — boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType> >, ExpressionTemplates> result;
2559 Вызывает mpfr_acosh(result.backend().value().data(), arg.backend().value().data(), GMP_RNDN)
2560 Вызывает result.backend().update_view()
2561 Возвращает result
```

<a id="sym-1703485"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2564 · function

```
boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> atanh boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg)
```

AST · строки 2564–2572

```
2566 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType> >, ExpressionTemplates> > precision_guard(arg);
2568 Объявляет — boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType> >, ExpressionTemplates> result;
2569 Вызывает mpfr_atanh(result.backend().value().data(), arg.backend().value().data(), GMP_RNDN)
2570 Вызывает result.backend().update_view()
2571 Возвращает result
```

<a id="sym-1703486"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2574 · function

```
boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> cbrt boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg)
```

AST · строки 2574–2582

```
2576 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType> >, ExpressionTemplates> > precision_guard(arg);
2578 Объявляет — boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType> >, ExpressionTemplates> result;
2579 Вызывает mpfr_cbrt(result.backend().value().data(), arg.backend().value().data(), GMP_RNDN)
2580 Вызывает result.backend().update_view()
2581 Возвращает result
```

<a id="sym-1703487"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2584 · function

```
boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> erf boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg)
```

AST · строки 2584–2592

```
2586 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType> >, ExpressionTemplates> > precision_guard(arg);
2588 Объявляет — boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType> >, ExpressionTemplates> result;
2589 Вызывает mpfr_erf(result.backend().value().data(), arg.backend().value().data(), GMP_RNDN)
2590 Вызывает result.backend().update_view()
2591 Возвращает result
```

<a id="sym-1703488"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2594 · function

```
boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> erfc boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg)
```

AST · строки 2594–2602

```
2596 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType> >, ExpressionTemplates> > precision_guard(arg);
2598 Объявляет — boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType> >, ExpressionTemplates> result;
2599 Вызывает mpfr_erfc(result.backend().value().data(), arg.backend().value().data(), GMP_RNDN)
2600 Вызывает result.backend().update_view()
2601 Возвращает result
```

<a id="sym-1703489"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2604 · function

```
boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> expm1 boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg)
```

AST · строки 2604–2612

```
2606 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType> >, ExpressionTemplates> > precision_guard(arg);
2608 Объявляет — boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType> >, ExpressionTemplates> result;
2609 Вызывает mpfr_expm1(result.backend().value().data(), arg.backend().value().data(), GMP_RNDN)
2610 Вызывает result.backend().update_view()
2611 Возвращает result
```

<a id="sym-1703490"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2614 · function

```
boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> lgamma boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg)
```

AST · строки 2614–2622

```
2616 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType> >, ExpressionTemplates> > precision_guard(arg);
2618 Объявляет — boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType> >, ExpressionTemplates> result;
2619 Вызывает mpfr_lngamma(result.backend().value().data(), arg.backend().value().data(), GMP_RNDN)
2620 Вызывает result.backend().update_view()
2621 Возвращает result
```

<a id="sym-1703491"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2624 · function

```
boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> tgamma boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg)
```

AST · строки 2624–2632

```
2626 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType> >, ExpressionTemplates> > precision_guard(arg);
2628 Объявляет — boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType> >, ExpressionTemplates> result;
2629 Вызывает mpfr_gamma(result.backend().value().data(), arg.backend().value().data(), GMP_RNDN)
2630 Вызывает result.backend().update_view()
2631 Возвращает result
```

<a id="sym-1703492"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2634 · function

```
boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> log1p boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg)
```

AST · строки 2634–2642

```
2636 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType> >, ExpressionTemplates> > precision_guard(arg);
2638 Объявляет — boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType> >, ExpressionTemplates> result;
2639 Вызывает mpfr_log1p(result.backend().value().data(), arg.backend().value().data(), GMP_RNDN)
2640 Вызывает result.backend().update_view()
2641 Возвращает result
```

<a id="sym-1703493"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2648 · function

```
boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> asinh boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg)
```

AST · строки 2648–2655

```
2650 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType> >, ExpressionTemplates> > precision_guard(arg);
2652 Объявляет — boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType> >, ExpressionTemplates> result;
2653 Вызывает mpfr_asinh(result.backend().value().data(), arg.backend().value().data(), GMP_RNDN)
2654 Возвращает result
```

<a id="sym-1703494"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2657 · function

```
boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> acosh boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg)
```

AST · строки 2657–2664

```
2659 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType> >, ExpressionTemplates> > precision_guard(arg);
2661 Объявляет — boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType> >, ExpressionTemplates> result;
2662 Вызывает mpfr_acosh(result.backend().value().data(), arg.backend().value().data(), GMP_RNDN)
2663 Возвращает result
```

<a id="sym-1703495"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2666 · function

```
boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> atanh boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg)
```

AST · строки 2666–2673

```
2668 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType> >, ExpressionTemplates> > precision_guard(arg);
2670 Объявляет — boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType> >, ExpressionTemplates> result;
2671 Вызывает mpfr_atanh(result.backend().value().data(), arg.backend().value().data(), GMP_RNDN)
2672 Возвращает result
```

<a id="sym-1703496"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2675 · function

```
boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> cbrt boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg)
```

AST · строки 2675–2682

```
2677 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType> >, ExpressionTemplates> > precision_guard(arg);
2679 Объявляет — boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType> >, ExpressionTemplates> result;
2680 Вызывает mpfr_cbrt(result.backend().value().data(), arg.backend().value().data(), GMP_RNDN)
2681 Возвращает result
```

<a id="sym-1703497"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2684 · function

```
boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> erf boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg)
```

AST · строки 2684–2691

```
2686 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType> >, ExpressionTemplates> > precision_guard(arg);
2688 Объявляет — boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType> >, ExpressionTemplates> result;
2689 Вызывает mpfr_erf(result.backend().value().data(), arg.backend().value().data(), GMP_RNDN)
2690 Возвращает result
```

<a id="sym-1703498"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2693 · function

```
boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> erfc boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg)
```

AST · строки 2693–2700

```
2695 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType> >, ExpressionTemplates> > precision_guard(arg);
2697 Объявляет — boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType> >, ExpressionTemplates> result;
2698 Вызывает mpfr_erfc(result.backend().value().data(), arg.backend().value().data(), GMP_RNDN)
2699 Возвращает result
```

<a id="sym-1703499"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2702 · function

```
boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> expm1 boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg)
```

AST · строки 2702–2709

```
2704 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType> >, ExpressionTemplates> > precision_guard(arg);
2706 Объявляет — boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType> >, ExpressionTemplates> result;
2707 Вызывает mpfr_expm1(result.backend().value().data(), arg.backend().value().data(), GMP_RNDN)
2708 Возвращает result
```

<a id="sym-1703500"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2711 · function

```
boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> lgamma boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg)
```

AST · строки 2711–2718

```
2713 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType> >, ExpressionTemplates> > precision_guard(arg);
2715 Объявляет — boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType> >, ExpressionTemplates> result;
2716 Вызывает mpfr_lngamma(result.backend().value().data(), arg.backend().value().data(), GMP_RNDN)
2717 Возвращает result
```

<a id="sym-1703501"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2720 · function

```
boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> tgamma boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg)
```

AST · строки 2720–2727

```
2722 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType> >, ExpressionTemplates> > precision_guard(arg);
2724 Объявляет — boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType> >, ExpressionTemplates> result;
2725 Вызывает mpfr_gamma(result.backend().value().data(), arg.backend().value().data(), GMP_RNDN)
2726 Возвращает result
```

<a id="sym-1703502"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2729 · function

```
boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> log1p boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg)
```

AST · строки 2729–2736

```
2731 Объявляет — boost::multiprecision::detail::scoped_default_precision<number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType> >, ExpressionTemplates> > precision_guard(arg);
2733 Объявляет — boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType> >, ExpressionTemplates> result;
2734 Вызывает mpfr_log1p(result.backend().value().data(), arg.backend().value().data(), GMP_RNDN)
2735 Возвращает result
```

<a id="sym-1703503"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2745 · function

```
boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> asinh boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> & arg,const Policy &)
```

AST · строки 2745–2756

```
2747 Объявляет — boost::multiprecision::detail::scoped_default_precision<boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates> > precision_guard(arg);
2749 Объявляет — boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates> result;
2750 Вызывает mpfr_asinh(result.backend().data(), arg.backend().data(), GMP_RNDN)
2751 Если (mpfr_inf_p(result.backend().data()))
2752   Возвращает policies::raise_overflow_error<boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates> >("asinh<%1%>(%1%)", nullptr, Policy())
2753 Если (mpfr_nan_p(result.backend().data()))
2754   Возвращает policies::raise_evaluation_error("asinh<%1%>(%1%)", "Unknown error, result is a NaN", result, Policy())
2755 Возвращает result
```

<a id="sym-1703504"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2758 · function

```
boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> asinh boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> & arg)
```

AST · строки 2758–2761

```
2760 Возвращает asinh(arg, policies::policy<>())
```

<a id="sym-1703505"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2764 · function

```
boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> acosh boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> & arg,const Policy &)
```

AST · строки 2764–2775

```
2766 Объявляет — boost::multiprecision::detail::scoped_default_precision<boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates> > precision_guard(arg);
2768 Объявляет — boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates> result;
2769 Вызывает mpfr_acosh(result.backend().data(), arg.backend().data(), GMP_RNDN)
2770 Если (mpfr_inf_p(result.backend().data()))
2771   Возвращает policies::raise_overflow_error<boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates> >("acosh<%1%>(%1%)", nullptr, Policy())
2772 Если (mpfr_nan_p(result.backend().data()))
2773   Возвращает policies::raise_evaluation_error("acosh<%1%>(%1%)", "Unknown error, result is a NaN", result, Policy())
2774 Возвращает result
```

<a id="sym-1703506"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2777 · function

```
boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> acosh boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> & arg)
```

AST · строки 2777–2780

```
2779 Возвращает acosh(arg, policies::policy<>())
```

<a id="sym-1703507"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2783 · function

```
boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> atanh boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> & arg,const Policy &)
```

AST · строки 2783–2794

```
2785 Объявляет — boost::multiprecision::detail::scoped_default_precision<boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates> > precision_guard(arg);
2787 Объявляет — boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates> result;
2788 Вызывает mpfr_atanh(result.backend().data(), arg.backend().data(), GMP_RNDN)
2789 Если (mpfr_inf_p(result.backend().data()))
2790   Возвращает policies::raise_overflow_error<boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates> >("atanh<%1%>(%1%)", nullptr, Policy())
2791 Если (mpfr_nan_p(result.backend().data()))
2792   Возвращает policies::raise_evaluation_error("atanh<%1%>(%1%)", "Unknown error, result is a NaN", result, Policy())
2793 Возвращает result
```

<a id="sym-1703508"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2796 · function

```
boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> atanh boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> & arg)
```

AST · строки 2796–2799

```
2798 Возвращает atanh(arg, policies::policy<>())
```

<a id="sym-1703509"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2802 · function

```
boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> cbrt boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> & arg,const Policy &)
```

AST · строки 2802–2815

```
2804 Объявляет — boost::multiprecision::detail::scoped_default_precision<boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates> > precision_guard(arg);
2806 Объявляет — boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates> result;
2807 Если (mpfr_nan_p(arg.backend().data()))
2808   Возвращает policies::raise_domain_error("cbrt<%1%>(%1%)", "Input is a NaN", result, Policy())
2809 Вызывает mpfr_cbrt(result.backend().data(), arg.backend().data(), GMP_RNDN)
2810 Если (mpfr_inf_p(result.backend().data()))
2811   Возвращает policies::raise_overflow_error<boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates> >("cbrt<%1%>(%1%)", nullptr, Policy())
2812 Если (mpfr_nan_p(result.backend().data()))
2813   Возвращает policies::raise_evaluation_error("cbrt<%1%>(%1%)", "Unknown error, result is a NaN", result, Policy())
2814 Возвращает result
```

<a id="sym-1703510"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2817 · function

```
boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> cbrt boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> & arg)
```

AST · строки 2817–2820

```
2819 Возвращает cbrt(arg, policies::policy<>())
```

<a id="sym-1703511"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2823 · function

```
boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> erf boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> & arg,const Policy & pol)
```

AST · строки 2823–2836

```
2825 Объявляет — boost::multiprecision::detail::scoped_default_precision<boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates> > precision_guard(arg);
2827 Объявляет — boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates> result;
2828 Если (mpfr_nan_p(arg.backend().data()))
2829   Возвращает policies::raise_domain_error("erf<%1%>(%1%)", "Input is a NaN", result, pol)
2830 Вызывает mpfr_erf(result.backend().data(), arg.backend().data(), GMP_RNDN)
2831 Если (mpfr_inf_p(result.backend().data()))
2832   Возвращает policies::raise_overflow_error<boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates> >("erf<%1%>(%1%)", nullptr, pol)
2833 Если (mpfr_nan_p(result.backend().data()))
2834   Возвращает policies::raise_evaluation_error("erf<%1%>(%1%)", "Unknown error, result is a NaN", result, pol)
2835 Возвращает result
```

<a id="sym-1703512"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2838 · function

```
boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> erf boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> & arg)
```

AST · строки 2838–2841

```
2840 Возвращает erf(arg, policies::policy<>())
```

<a id="sym-1703513"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2844 · function

```
boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> erfc boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> & arg,const Policy & pol)
```

AST · строки 2844–2857

```
2846 Объявляет — boost::multiprecision::detail::scoped_default_precision<boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates> > precision_guard(arg);
2848 Объявляет — boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates> result;
2849 Если (mpfr_nan_p(arg.backend().data()))
2850   Возвращает policies::raise_domain_error("erf<%1%>(%1%)", "Input is a NaN", result, pol)
2851 Вызывает mpfr_erfc(result.backend().data(), arg.backend().data(), GMP_RNDN)
2852 Если (mpfr_inf_p(result.backend().data()))
2853   Возвращает policies::raise_overflow_error<boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates> >("erfc<%1%>(%1%)", nullptr, pol)
2854 Если (mpfr_nan_p(result.backend().data()))
2855   Возвращает policies::raise_evaluation_error("erfc<%1%>(%1%)", "Unknown error, result is a NaN", result, pol)
2856 Возвращает result
```

<a id="sym-1703514"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2859 · function

```
boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> erfc boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> & arg)
```

AST · строки 2859–2862

```
2861 Возвращает erfc(arg, policies::policy<>())
```

<a id="sym-1703515"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2865 · function

```
boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> expm1 boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> & arg,const Policy & pol)
```

AST · строки 2865–2878

```
2867 Объявляет — boost::multiprecision::detail::scoped_default_precision<boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates> > precision_guard(arg);
2869 Объявляет — boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates> result;
2870 Если (mpfr_nan_p(arg.backend().data()))
2871   Возвращает policies::raise_domain_error("erf<%1%>(%1%)", "Input is a NaN", result, pol)
2872 Вызывает mpfr_expm1(result.backend().data(), arg.backend().data(), GMP_RNDN)
2873 Если (mpfr_inf_p(result.backend().data()))
2874   Возвращает policies::raise_overflow_error<boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates> >("expm1<%1%>(%1%)", nullptr, pol)
2875 Если (mpfr_nan_p(result.backend().data()))
2876   Возвращает policies::raise_evaluation_error("expm1<%1%>(%1%)", "Unknown error, result is a NaN", result, pol)
2877 Возвращает result
```

<a id="sym-1703516"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2880 · function

```
boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> expm1 boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> & arg)
```

AST · строки 2880–2883

```
2882 Возвращает expm1(arg, policies::policy<>())
```

<a id="sym-1703517"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2887 · function

```
boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> lgamma boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> arg,int * sign,const Policy & pol)
```

AST · строки 2887–2927

```
2889 Объявляет — boost::multiprecision::detail::scoped_default_precision<boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates> > precision_guard(arg);
2890 Операция — (void)precision_guard
2892 Объявляет — boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates> result;
2893 Если (arg > 0)
2895   Вызывает mpfr_lngamma(result.backend().data(), arg.backend().data(), GMP_RNDN)
2896   Если (sign)
2897     Записывает в *sign значение 1
2899 Иначе
2901   Если (floor(arg) == arg)
2902     Возвращает policies::raise_pole_error<boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates> >( "lgamma<%1%>", "Evaluation of lgamma at a negative integer %1%.", arg, pol)
2905   Объявляет — boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates> t = detail::sinpx(arg);
2906   Записывает в arg значение -arg
2907   Если (t < 0)
2909     Записывает в t значение -t
2911   Записывает в result значение boost::multiprecision::log(boost::math::constants::pi<boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates> >()) - lgamma(arg, 0, pol) - boost::multiprecision::log(t)
2912   Если (sign)
2914     Объявляет — boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates> phase = 1 - arg;
2915     Записывает в phase значение floor(phase) / 2
2916     Если (floor(phase) == phase)
2917       Записывает в *sign значение -1
2918     Иначе
2919       Записывает в *sign значение 1
2922 Если (mpfr_inf_p(result.backend().data()))
2923   Возвращает policies::raise_overflow_error<boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates> >("lgamma<%1%>(%1%)", nullptr, pol)
2924 Если (mpfr_nan_p(result.backend().data()))
2925   Возвращает policies::raise_evaluation_error("lgamma<%1%>(%1%)", "Unknown error, result is a NaN", result, pol)
2926 Возвращает result
```

<a id="sym-1703518"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2929 · function

```
boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> lgamma boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> & arg,int * sign)
```

AST · строки 2929–2932

```
2931 Возвращает lgamma(arg, sign, policies::policy<>())
```

<a id="sym-1703519"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2934 · function

```
boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> lgamma boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> & arg,const Policy & pol)
```

Возвращает результат lgamma с аргументами arg, 0, pol. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2934–2937

```
2936 Возвращает lgamma(arg, 0, pol)
```

<a id="sym-1703520"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2939 · function

```
boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> lgamma boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> & arg)
```

AST · строки 2939–2942

```
2941 Возвращает lgamma(arg, 0, policies::policy<>())
```

<a id="sym-1703521"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2946 · function

```
boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> & arg,const Policy & pol)
```

AST · строки 2946–2957

```
2948 Объявляет — boost::multiprecision::detail::scoped_default_precision<boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates> > precision_guard(arg);
2950 Объявляет — boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates> result;
2951 Вызывает mpfr_gamma(result.backend().data(), arg.backend().data(), GMP_RNDN)
2952 Если (mpfr_inf_p(result.backend().data()))
2953   Возвращает policies::raise_overflow_error<boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates> >("tgamma<%1%>(%1%)", nullptr, pol)
2954 Если (mpfr_nan_p(result.backend().data()))
2955   Возвращает policies::raise_evaluation_error("tgamma<%1%>(%1%)", "Unknown error, result is a NaN", result, pol)
2956 Возвращает result
```

<a id="sym-1703522"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2959 · function

```
boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> tgamma boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> & arg)
```

AST · строки 2959–2962

```
2961 Возвращает tgamma(arg, policies::policy<>())
```

<a id="sym-1703523"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2965 · function

```
boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> log1p boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> & arg,const Policy & pol)
```

AST · строки 2965–2976

```
2967 Объявляет — boost::multiprecision::detail::scoped_default_precision<boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates> > precision_guard(arg);
2969 Объявляет — boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates> result;
2970 Вызывает mpfr_log1p(result.backend().data(), arg.backend().data(), GMP_RNDN)
2971 Если (mpfr_inf_p(result.backend().data()))
2972   Возвращает (arg == -1 ? -1 : 1) * policies::raise_overflow_error<boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates> >("log1p<%1%>(%1%)", nullptr, pol)
2973 Если (mpfr_nan_p(result.backend().data()))
2974   Возвращает policies::raise_evaluation_error("log1p<%1%>(%1%)", "Unknown error, result is a NaN", result, pol)
2975 Возвращает result
```

<a id="sym-1703524"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2978 · function

```
boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> log1p boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> & arg)
```

AST · строки 2978–2981

```
2980 Возвращает log1p(arg, policies::policy<>())
```

<a id="sym-1703525"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2984 · function

```
boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> rsqrt boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> & arg,const Policy & pol)
```

AST · строки 2984–2995

```
2986 Объявляет — boost::multiprecision::detail::scoped_default_precision<boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates> > precision_guard(arg);
2988 Объявляет — boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates> result;
2989 Вызывает mpfr_rec_sqrt(result.backend().data(), arg.backend().data(), GMP_RNDN)
2990 Если (mpfr_inf_p(result.backend().data()))
2991   Возвращает policies::raise_overflow_error<boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates> >("rsqrt<%1%>(%1%)", nullptr, pol)
2992 Если (mpfr_nan_p(result.backend().data()))
2993   Возвращает policies::raise_evaluation_error("rsqrt<%1%>(%1%)", "Negative argument, result is a NaN", result, pol)
2994 Возвращает result
```

<a id="sym-1703526"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 2997 · function

```
boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> rsqrt boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>,ExpressionTemplates> & arg)
```

AST · строки 2997–3000

```
2999 Возвращает rsqrt(arg, policies::policy<>())
```

<a id="sym-1703527"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3006 · function

```
boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> asinh boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg,const Policy & pol)
```

AST · строки 3006–3009

```
3008 Возвращает asinh(boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates>(arg.backend().value()), pol).backend()
```

<a id="sym-1703528"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3011 · function

```
boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> asinh boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg)
```

AST · строки 3011–3014

```
3013 Возвращает asinh(arg, policies::policy<>())
```

<a id="sym-1703529"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3017 · function

```
boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> acosh boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg,const Policy & pol)
```

AST · строки 3017–3020

```
3019 Возвращает acosh(boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates>(arg.backend().value()), pol).backend()
```

<a id="sym-1703530"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3022 · function

```
boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> acosh boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg)
```

AST · строки 3022–3025

```
3024 Возвращает acosh(arg, policies::policy<>())
```

<a id="sym-1703531"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3028 · function

```
boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> atanh boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg,const Policy & pol)
```

AST · строки 3028–3031

```
3030 Возвращает atanh(boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates>(arg.backend().value()), pol).backend()
```

<a id="sym-1703532"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3033 · function

```
boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> atanh boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg)
```

AST · строки 3033–3036

```
3035 Возвращает atanh(arg, policies::policy<>())
```

<a id="sym-1703533"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3039 · function

```
boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> cbrt boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg,const Policy & pol)
```

AST · строки 3039–3042

```
3041 Возвращает cbrt(boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates>(arg.backend().value()), pol).backend()
```

<a id="sym-1703534"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3044 · function

```
boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> cbrt boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg)
```

AST · строки 3044–3047

```
3046 Возвращает cbrt(arg, policies::policy<>())
```

<a id="sym-1703535"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3050 · function

```
boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> erf boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg,const Policy & pol)
```

AST · строки 3050–3053

```
3052 Возвращает erf(boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates>(arg.backend().value()), pol).backend()
```

<a id="sym-1703536"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3055 · function

```
boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> erf boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg)
```

AST · строки 3055–3058

```
3057 Возвращает erf(arg, policies::policy<>())
```

<a id="sym-1703537"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3061 · function

```
boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> erfc boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg,const Policy & pol)
```

AST · строки 3061–3064

```
3063 Возвращает erfc(boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates>(arg.backend().value()), pol).backend()
```

<a id="sym-1703538"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3066 · function

```
boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> erfc boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg)
```

AST · строки 3066–3069

```
3068 Возвращает erfc(arg, policies::policy<>())
```

<a id="sym-1703539"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3072 · function

```
boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> expm1 boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg,const Policy & pol)
```

AST · строки 3072–3075

```
3074 Возвращает expm1(boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates>(arg.backend().value()), pol).backend()
```

<a id="sym-1703540"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3077 · function

```
boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> exm1 boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg)
```

AST · строки 3077–3080

```
3079 Возвращает expm1(arg, policies::policy<>())
```

<a id="sym-1703541"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3083 · function

```
boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> lgamma boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> arg,int * sign,const Policy & pol)
```

AST · строки 3083–3086

```
3085 Возвращает lgamma(boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates>(arg.backend().value()), sign, pol).backend()
```

<a id="sym-1703542"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3088 · function

```
boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> lgamma boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg,int * sign)
```

AST · строки 3088–3091

```
3090 Возвращает lgamma(arg, sign, policies::policy<>())
```

<a id="sym-1703543"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3093 · function

```
boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> lgamma boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg,const Policy & pol)
```

Возвращает результат lgamma с аргументами arg, 0, pol. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3093–3096

```
3095 Возвращает lgamma(arg, 0, pol)
```

<a id="sym-1703544"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3098 · function

```
boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> lgamma boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg)
```

AST · строки 3098–3101

```
3100 Возвращает lgamma(arg, 0, policies::policy<>())
```

<a id="sym-1703545"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3104 · function

```
boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg,const Policy & pol)
```

AST · строки 3104–3107

```
3106 Возвращает tgamma(boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates>(arg.backend().value()), pol).backend()
```

<a id="sym-1703546"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3109 · function

```
boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> tgamma boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg)
```

AST · строки 3109–3112

```
3111 Возвращает tgamma(arg, policies::policy<>())
```

<a id="sym-1703547"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3115 · function

```
boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> log1p boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg,const Policy & pol)
```

AST · строки 3115–3118

```
3117 Возвращает log1p(boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates>(arg.backend().value()), pol).backend()
```

<a id="sym-1703548"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3120 · function

```
boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> log1p boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg)
```

AST · строки 3120–3123

```
3122 Возвращает log1p(arg, policies::policy<>())
```

<a id="sym-1703549"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3126 · function

```
boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> rsqrt boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg,const Policy & pol)
```

AST · строки 3126–3129

```
3128 Возвращает rsqrt(boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates>(arg.backend().value()), pol).backend()
```

<a id="sym-1703550"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3131 · function

```
boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> rsqrt boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg)
```

AST · строки 3131–3134

```
3133 Возвращает rsqrt(arg, policies::policy<>())
```

<a id="sym-1703551"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3140 · function

```
boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> asinh boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg,const Policy & pol)
```

AST · строки 3140–3143

```
3142 Возвращает asinh(boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates>(arg.backend().value()), pol).backend()
```

<a id="sym-1703552"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3145 · function

```
boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> asinh boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg)
```

AST · строки 3145–3148

```
3147 Возвращает asinh(arg, policies::policy<>())
```

<a id="sym-1703553"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3151 · function

```
boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> acosh boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg,const Policy & pol)
```

AST · строки 3151–3154

```
3153 Возвращает acosh(boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates>(arg.backend().value()), pol).backend()
```

<a id="sym-1703554"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3156 · function

```
boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> acosh boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg)
```

AST · строки 3156–3159

```
3158 Возвращает acosh(arg, policies::policy<>())
```

<a id="sym-1703555"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3162 · function

```
boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> atanh boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg,const Policy & pol)
```

AST · строки 3162–3165

```
3164 Возвращает atanh(boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates>(arg.backend().value()), pol).backend()
```

<a id="sym-1703556"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3167 · function

```
boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> atanh boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg)
```

AST · строки 3167–3170

```
3169 Возвращает atanh(arg, policies::policy<>())
```

<a id="sym-1703557"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3173 · function

```
boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> cbrt boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg,const Policy & pol)
```

AST · строки 3173–3176

```
3175 Возвращает cbrt(boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates>(arg.backend().value()), pol).backend()
```

<a id="sym-1703558"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3178 · function

```
boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> cbrt boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg)
```

AST · строки 3178–3181

```
3180 Возвращает cbrt(arg, policies::policy<>())
```

<a id="sym-1703559"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3184 · function

```
boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> erf boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg,const Policy & pol)
```

AST · строки 3184–3187

```
3186 Возвращает erf(boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates>(arg.backend().value()), pol).backend()
```

<a id="sym-1703560"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3189 · function

```
boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> erf boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg)
```

AST · строки 3189–3192

```
3191 Возвращает erf(arg, policies::policy<>())
```

<a id="sym-1703561"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3195 · function

```
boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> erfc boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg,const Policy & pol)
```

AST · строки 3195–3198

```
3197 Возвращает erfc(boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates>(arg.backend().value()), pol).backend()
```

<a id="sym-1703562"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3200 · function

```
boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> erfc boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg)
```

AST · строки 3200–3203

```
3202 Возвращает erfc(arg, policies::policy<>())
```

<a id="sym-1703563"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3206 · function

```
boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> expm1 boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg,const Policy & pol)
```

AST · строки 3206–3209

```
3208 Возвращает expm1(boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates>(arg.backend().value()), pol).backend()
```

<a id="sym-1703564"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3211 · function

```
boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> exm1 boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg)
```

AST · строки 3211–3214

```
3213 Возвращает expm1(arg, policies::policy<>())
```

<a id="sym-1703565"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3217 · function

```
boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> lgamma boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> arg,int * sign,const Policy & pol)
```

AST · строки 3217–3220

```
3219 Возвращает lgamma(boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates>(arg.backend().value()), sign, pol).backend()
```

<a id="sym-1703566"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3222 · function

```
boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> lgamma boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg,int * sign)
```

AST · строки 3222–3225

```
3224 Возвращает lgamma(arg, sign, policies::policy<>())
```

<a id="sym-1703567"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3227 · function

```
boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> lgamma boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg,const Policy & pol)
```

Возвращает результат lgamma с аргументами arg, 0, pol. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3227–3230

```
3229 Возвращает lgamma(arg, 0, pol)
```

<a id="sym-1703568"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3232 · function

```
boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> lgamma boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg)
```

AST · строки 3232–3235

```
3234 Возвращает lgamma(arg, 0, policies::policy<>())
```

<a id="sym-1703569"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3238 · function

```
boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg,const Policy & pol)
```

AST · строки 3238–3241

```
3240 Возвращает tgamma(boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates>(arg.backend().value()), pol).backend()
```

<a id="sym-1703570"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3243 · function

```
boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> tgamma boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg)
```

AST · строки 3243–3246

```
3245 Возвращает tgamma(arg, policies::policy<>())
```

<a id="sym-1703571"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3249 · function

```
boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> log1p boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg,const Policy & pol)
```

AST · строки 3249–3252

```
3251 Возвращает log1p(boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates>(arg.backend().value()), pol).backend()
```

<a id="sym-1703572"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3254 · function

```
boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> log1p boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg)
```

AST · строки 3254–3257

```
3256 Возвращает log1p(arg, policies::policy<>())
```

<a id="sym-1703573"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3260 · function

```
boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> rsqrt boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg,const Policy & pol)
```

AST · строки 3260–3263

```
3262 Возвращает rsqrt(boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<Digits10, AllocateType>, ExpressionTemplates>(arg.backend().value()), pol).backend()
```

<a id="sym-1703574"></a>

## boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3265 · function

```
boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> rsqrt boost::math::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::backends::logged_adaptor<boost::multiprecision::mpfr_float_backend<Digits10,AllocateType>>,ExpressionTemplates> & arg)
```

AST · строки 3265–3268

```
3267 Возвращает rsqrt(arg, policies::policy<>())
```

<a id="sym-1703575"></a>

## Eigen::NumTraitsImp::epsilon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3298 · function

```
Real Eigen::NumTraitsImp::epsilon()
```

AST · строки 3298–3307

```
3300 Ветка препроцессора — #ifdef BOOST_MP_MATH_AVAILABLE
3301   Возвращает boost::math::tools::epsilon< boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<0, AllocateType>, ExpressionTemplates>>()
3302   Ветка препроцессора — #else
3303     Объявляет — self_type result{1};
3304     Вызывает mpfr_div_2exp(result.backend().data(), result.backend().data(), std::numeric_limits<self_type>::digits - 1, GMP_RNDN)
3305     Возвращает result
```

<a id="sym-1703576"></a>

## Eigen::NumTraitsImp::dummy_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3308 · function

```
Real Eigen::NumTraitsImp::dummy_precision()
```

AST · строки 3308–3311

```
3310 Возвращает 1000 * epsilon()
```

<a id="sym-1703577"></a>

## Eigen::NumTraitsImp::highest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3312 · function

```
Real Eigen::NumTraitsImp::highest()
```

AST · строки 3312–3321

```
3314 Ветка препроцессора — #ifdef BOOST_MP_MATH_AVAILABLE
3315   Возвращает boost::math::tools::max_value<boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<0, AllocateType>, ExpressionTemplates>>()
3316   Ветка препроцессора — #else
3317     Объявляет — self_type value(0.5);
3318     Вызывает mpfr_mul_2exp(value.backend().data(), value.backend().data(), mpfr_get_emax(), GMP_RNDN)
3319     Возвращает value
```

<a id="sym-1703578"></a>

## Eigen::NumTraitsImp::lowest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3322 · function

```
Real Eigen::NumTraitsImp::lowest()
```

AST · строки 3322–3329

```
3324 Ветка препроцессора — #ifdef BOOST_MP_MATH_AVAILABLE
3325   Возвращает boost::math::tools::min_value<boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<0, AllocateType>, ExpressionTemplates>>()
3326   Ветка препроцессора — #else
3327     Возвращает -(highest)()
```

<a id="sym-1703579"></a>

## Eigen::NumTraitsImp::digits10

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3330 · function

```
int Eigen::NumTraitsImp::digits10()
```

Возвращает результат Real::thread_default_precision без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3330–3333

```
3332 Возвращает Real::thread_default_precision()
```

<a id="sym-1703580"></a>

## Eigen::NumTraitsImp::digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3334 · function

```
int Eigen::NumTraitsImp::digits()
```

AST · строки 3334–3337

```
3336 Возвращает boost::math::tools::digits<Real>()
```

<a id="sym-1703581"></a>

## Eigen::NumTraitsImp::min_exponent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3338 · function

```
int Eigen::NumTraitsImp::min_exponent()
```

AST · строки 3338–3341

```
3340 Возвращает static_cast<int>(mpfr_get_emin())
```

<a id="sym-1703582"></a>

## Eigen::NumTraitsImp::max_exponent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3342 · function

```
int Eigen::NumTraitsImp::max_exponent()
```

AST · строки 3342–3345

```
3344 Возвращает static_cast<int>(mpfr_get_emax())
```

<a id="sym-1703583"></a>

## Eigen::NumTraitsImp::infinity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3346 · function

```
Real Eigen::NumTraitsImp::infinity()
```

AST · строки 3346–3349

```
3348 Возвращает std::numeric_limits<boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<50, AllocateType>, ExpressionTemplates>>::infinity()
```

<a id="sym-1703584"></a>

## Eigen::NumTraitsImp::quiet_NaN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3350 · function

```
Real Eigen::NumTraitsImp::quiet_NaN()
```

AST · строки 3350–3353

```
3352 Возвращает std::numeric_limits<boost::multiprecision::number<boost::multiprecision::mpfr_float_backend<50, AllocateType>, ExpressionTemplates>>::quiet_NaN()
```

<a id="sym-1703585"></a>

## std::numeric_limits::get_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3368 · function

```
number_type std::numeric_limits::get_min()
```

AST · строки 3368–3373

```
3370 Объявляет — number_type result{0.5};
3371 Вызывает mpfr_div_2exp(result.backend().data(), result.backend().data(), -mpfr_get_emin(), GMP_RNDN)
3372 Возвращает result
```

<a id="sym-1703586"></a>

## std::numeric_limits::get_max

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3374 · function

```
number_type std::numeric_limits::get_max()
```

AST · строки 3374–3379

```
3376 Объявляет — number_type result{0.5};
3377 Вызывает mpfr_mul_2exp(result.backend().data(), result.backend().data(), mpfr_get_emax(), GMP_RNDN)
3378 Возвращает result
```

<a id="sym-1703587"></a>

## std::numeric_limits::get_eps

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3380 · function

```
number_type std::numeric_limits::get_eps()
```

AST · строки 3380–3385

```
3382 Объявляет — number_type result{1};
3383 Вызывает mpfr_div_2exp(result.backend().data(), result.backend().data(), std::numeric_limits<number_type>::digits - 1, GMP_RNDN)
3384 Возвращает result
```

<a id="sym-1703588"></a>

## std::numeric_limits::number_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3389 · function

```
std::numeric_limits::number_type(min)
```

AST · строки 3389–3393

```
3391 Объявляет — static number_type value{get_min()};
3392 Возвращает value
```

<a id="sym-1703589"></a>

## std::numeric_limits::number_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3394 · function

```
std::numeric_limits::number_type(max)
```

AST · строки 3394–3398

```
3396 Объявляет — static number_type value{get_max()};
3397 Возвращает value
```

<a id="sym-1703590"></a>

## std::numeric_limits::lowest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3399 · function

```
number_type std::numeric_limits::lowest()
```

AST · строки 3399–3402

```
3401 Возвращает -(max)()
```

<a id="sym-1703591"></a>

## std::numeric_limits::epsilon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3411 · function

```
number_type std::numeric_limits::epsilon()
```

AST · строки 3411–3415

```
3413 Объявляет — static number_type value{get_eps()};
3414 Возвращает value
```

<a id="sym-1703592"></a>

## std::numeric_limits::round_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3417 · function

```
number_type std::numeric_limits::round_error()
```

AST · строки 3417–3421

```
3420 Возвращает 0.5
```

<a id="sym-1703593"></a>

## std::numeric_limits::infinity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3438 · function

```
number_type std::numeric_limits::infinity()
```

AST · строки 3438–3443

```
3440 Объявляет — number_type value;
3441 Вызывает mpfr_set_inf(value.backend().data(), 1)
3442 Возвращает value
```

<a id="sym-1703594"></a>

## std::numeric_limits::quiet_NaN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3444 · function

```
number_type std::numeric_limits::quiet_NaN()
```

AST · строки 3444–3449

```
3446 Объявляет — number_type value;
3447 Вызывает mpfr_set_nan(value.backend().data())
3448 Возвращает value
```

<a id="sym-1703595"></a>

## std::numeric_limits::signaling_NaN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3450 · function

```
number_type std::numeric_limits::signaling_NaN()
```

Возвращает результат number_type с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3450–3453

```
3452 Возвращает number_type(0)
```

<a id="sym-1703596"></a>

## std::numeric_limits::denorm_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3454 · function

```
number_type std::numeric_limits::denorm_min()
```

AST · строки 3454–3454

```
3454 Возвращает (min)()
```

<a id="sym-1703597"></a>

## std::numeric_limits::number_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3522 · function

```
std::numeric_limits::number_type(min)
```

AST · строки 3522–3527

```
3524 Объявляет — number_type value(0.5);
3525 Вызывает mpfr_div_2exp(value.backend().data(), value.backend().data(), -mpfr_get_emin(), GMP_RNDN)
3526 Возвращает value
```

<a id="sym-1703598"></a>

## std::numeric_limits::number_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3528 · function

```
std::numeric_limits::number_type(max)
```

AST · строки 3528–3533

```
3530 Объявляет — number_type value(0.5);
3531 Вызывает mpfr_mul_2exp(value.backend().data(), value.backend().data(), mpfr_get_emax(), GMP_RNDN)
3532 Возвращает value
```

<a id="sym-1703599"></a>

## std::numeric_limits::lowest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3534 · function

```
number_type std::numeric_limits::lowest()
```

AST · строки 3534–3537

```
3536 Возвращает -(max)()
```

<a id="sym-1703600"></a>

## std::numeric_limits::epsilon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3545 · function

```
number_type std::numeric_limits::epsilon()
```

AST · строки 3545–3550

```
3547 Объявляет — number_type value(1);
3548 Вызывает mpfr_div_2exp(value.backend().data(), value.backend().data(), boost::multiprecision::detail::digits10_2_2(number_type::thread_default_precision()) - 1, GMP_RNDN)
3549 Возвращает value
```

<a id="sym-1703601"></a>

## std::numeric_limits::round_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3551 · function

```
number_type std::numeric_limits::round_error()
```

AST · строки 3551–3554

```
3553 Возвращает 0.5
```

<a id="sym-1703602"></a>

## std::numeric_limits::infinity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3571 · function

```
number_type std::numeric_limits::infinity()
```

AST · строки 3571–3576

```
3573 Объявляет — number_type value;
3574 Вызывает mpfr_set_inf(value.backend().data(), 1)
3575 Возвращает value
```

<a id="sym-1703603"></a>

## std::numeric_limits::quiet_NaN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3577 · function

```
number_type std::numeric_limits::quiet_NaN()
```

AST · строки 3577–3582

```
3579 Объявляет — number_type value;
3580 Вызывает mpfr_set_nan(value.backend().data())
3581 Возвращает value
```

<a id="sym-1703604"></a>

## std::numeric_limits::signaling_NaN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3583 · function

```
number_type std::numeric_limits::signaling_NaN()
```

Возвращает результат number_type с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3583–3583

```
3583 Возвращает number_type(0)
```

<a id="sym-1703605"></a>

## std::numeric_limits::denorm_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfr.hpp, строка 3584 · function

```
number_type std::numeric_limits::denorm_min()
```

AST · строки 3584–3584

```
3584 Возвращает (min)()
```

<a id="sym-1703606"></a>

## boost::multiprecision::number::number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 53 · function

```
BOOST_MP_FORCEINLINE  boost::multiprecision::number::number()
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-1703607"></a>

## boost::multiprecision::number::number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 54 · prototype

```
BOOST_MP_FORCEINLINE  boost::multiprecision::number::number(const number & e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1703608"></a>

## boost::multiprecision::number::number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 56 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::number::number(const V & v,typename std::enable_if<(boost::multiprecision::detail::is_convertible_arithmetic<V,Backend>::value||std::is_same<std::string,V>::value||std::is_convertible<V,const char * >::value)&&!std::is_convertible<typename detail::canonical<V,Backend>::type,Backend>::value &&!detail::is_restricted_conversion<typename detail::canonical<V,Backend>::type,Backend>::value>::type * =nullptr)
```

AST · строки 56–65

```
64 Записывает в m_backend значение canonical_value(v)
```

<a id="sym-1703609"></a>

## boost::multiprecision::number::number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 67 · function

```
BOOST_MP_FORCEINLINE  boost::multiprecision::number::number(const V & v,typename std::enable_if<std::is_convertible<typename detail::canonical<V,Backend>::type,Backend>::value &&!detail::is_restricted_conversion<typename detail::canonical<V,Backend>::type,Backend>::value>::type * =nullptr)
```

Границы Ctags · строки 67–73

```
73 Пустое тело функции.
```

<a id="sym-1703610"></a>

## boost::multiprecision::number::number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 75 · function

```
BOOST_MP_FORCEINLINE  boost::multiprecision::number::number(const V & v,U digits10,typename std::enable_if<(boost::multiprecision::detail::is_convertible_arithmetic<V,Backend>::value||std::is_same<std::string,V>::value||std::is_convertible<V,const char * >::value)&&!detail::is_restricted_conversion<typename detail::canonical<V,Backend>::type,Backend>::value && (boost::multiprecision::number_category<Backend>::value!=boost::multiprecision::number_kind_complex)&& (boost::multiprecision::number_category<Backend>::value!=boost::multiprecision::number_kind_rational)&& std::is_same<self_type,value_type>::value && std::is_integral<U>::value && (std::numeric_limits<U>::digits<=std::numeric_limits<unsigned>::digits)&& std::is_constructible<Backend,typename detail::canonical<V,Backend>::type const &,unsigned>::value>::type * =nullptr)
```

AST · строки 75–88

```
88 Пустое тело функции.
```

<a id="sym-1703611"></a>

## boost::multiprecision::number::number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 97 · function

```
BOOST_MP_FORCEINLINE  boost::multiprecision::number::number(const V & v,typename std::enable_if<std::is_enum<V>::value && std::is_convertible<V,int>::value &&!std::is_convertible<typename detail::canonical<V,Backend>::type,Backend>::value &&!detail::is_restricted_conversion<typename detail::canonical<V,Backend>::type,Backend>::value>::type * =nullptr)
```

AST · строки 97–100

```
99 Инициализирует — : number(static_cast<typename std::underlying_type<V>::type>(v))
100 Пустое тело функции.
```

<a id="sym-1703612"></a>

## boost::multiprecision::number::number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 109 · function

```
BOOST_MP_FORCEINLINE  boost::multiprecision::number::number(const V & v,typename std::enable_if<std::is_enum<V>::value &&!std::is_convertible<V,int>::value &&!std::is_convertible<typename detail::canonical<V,Backend>::type,Backend>::value &&!detail::is_restricted_conversion<typename detail::canonical<V,Backend>::type,Backend>::value>::type * =nullptr)
```

AST · строки 109–112

```
111 Инициализирует — : number(static_cast<typename std::underlying_type<V>::type>(v))
112 Пустое тело функции.
```

<a id="sym-1703613"></a>

## boost::multiprecision::number::number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 115 · function

```
BOOST_MP_FORCEINLINE  boost::multiprecision::number::number(const number & e,U digits10,typename std::enable_if<std::is_constructible<Backend,const Backend &,unsigned>::value && std::is_integral<U>::value && (std::numeric_limits<U>::digits<=std::numeric_limits<unsigned>::digits)>::type * =nullptr)
```

Границы Ctags · строки 115–117

```
117 Пустое тело функции.
```

<a id="sym-1703614"></a>

## boost::multiprecision::number::number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 119 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::number::number(const V & v,typename std::enable_if<(boost::multiprecision::detail::is_arithmetic<V>::value||std::is_same<std::string,V>::value||std::is_convertible<V,const char * >::value)&&!detail::is_explicitly_convertible<typename detail::canonical<V,Backend>::type,Backend>::value && detail::is_restricted_conversion<typename detail::canonical<V,Backend>::type,Backend>::value>::type * =nullptr)
```

AST · строки 119–124

```
123 Записывает в m_backend значение canonical_value(v)
```

<a id="sym-1703615"></a>

## boost::multiprecision::number::number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 126 · function

```
BOOST_MP_FORCEINLINE  boost::multiprecision::number::number(const V & v,typename std::enable_if<detail::is_explicitly_convertible<typename detail::canonical<V,Backend>::type,Backend>::value && (detail::is_restricted_conversion<typename detail::canonical<V,Backend>::type,Backend>::value||!std::is_convertible<typename detail::canonical<V,Backend>::type,Backend>::value)>::type * =nullptr)
```

AST · строки 126–129

```
129 Инициализирует — : m_backend(canonical_value(v))
129 Пустое тело функции.
```

<a id="sym-1703616"></a>

## boost::multiprecision::number::number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 131 · function

```
BOOST_MP_FORCEINLINE  boost::multiprecision::number::number(const V & v,unsigned digits10,typename std::enable_if<(boost::multiprecision::detail::is_arithmetic<V>::value||std::is_same<std::string,V>::value||std::is_convertible<V,const char * >::value)&& detail::is_restricted_conversion<typename detail::canonical<V,Backend>::type,Backend>::value && (boost::multiprecision::number_category<Backend>::value!=boost::multiprecision::number_kind_complex)&& (boost::multiprecision::number_category<Backend>::value!=boost::multiprecision::number_kind_rational)>::type * =nullptr)
```

AST · строки 131–132

```
132 Инициализирует — : m_backend(canonical_value(v), digits10)
132 Пустое тело функции.
```

<a id="sym-1703617"></a>

## boost::multiprecision::number::number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 135 · function

```
BOOST_MP_FORCEINLINE  boost::multiprecision::number::number(const number<Backend,ET> & val)
```

Границы Ctags · строки 135–136

```
136 Пустое тело функции.
```

<a id="sym-1703618"></a>

## boost::multiprecision::number::number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 139 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::number::number(const number<Other,ET> & val,typename std::enable_if<(std::is_convertible<Other,Backend>::value &&!detail::is_restricted_conversion<Other,Backend>::value)>::type * =nullptr)
```

Границы Ctags · строки 139–142

```
142 Пустое тело функции.
```

<a id="sym-1703619"></a>

## boost::multiprecision::number::number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 145 · function

```
BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::number::number(const number<Other,ET> & val,typename std::enable_if<(!detail::is_explicitly_convertible<Other,Backend>::value)>::type * =nullptr)
```

AST · строки 145–165

```
151 Объявляет — detail::scoped_default_precision<number<Backend, ExpressionTemplates> > precision_guard_1(val);
152 Объявляет — detail::scoped_default_precision<number<Other, ET> > precision_guard_2(val);
153 Объявляет — using detail::generic_interconvert;
154 Вложенное определение — BOOST_MP_CONSTEXPR_IF_VARIABLE_PRECISION(number)
164 Вызывает generic_interconvert(backend(), val.backend(), number_category<Backend>(), number_category<Other>())
```

<a id="sym-1703620"></a>

## boost::multiprecision::number::number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 167 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::number::number(const number<Other,ET> & val,typename std::enable_if<(detail::is_explicitly_convertible<Other,Backend>::value && (detail::is_restricted_conversion<Other,Backend>::value||!std::is_convertible<Other,Backend>::value))>::type * =nullptr)
```

AST · строки 167–169

```
169 Инициализирует — : m_backend(val.backend())
169 Пустое тело функции.
```

<a id="sym-1703621"></a>

## boost::multiprecision::number::number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 172 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::number::number(const V & v1,const U & v2,typename std::enable_if<(std::is_convertible<V,value_type>::value && std::is_convertible<U,value_type>::value &&!std::is_same<value_type,self_type>::value && std::is_constructible<Backend,typename detail::canonical<typename std::remove_cv<typename std::remove_reference<decltype(detail::evaluate_if_expression (std::declval<const V &> ())) >::type>::type,Backend>::type const &,typename detail::canonical<typename std::remove_cv<typename std::remove_reference<decltype(detail::evaluate_if_expression (std::declval<const U &> ())) >::type>::type,Backend>::type const &>::value &&!boost::multiprecision::detail::is_variable_precision<Backend>::value)>::type * =nullptr)
```

Границы Ctags · строки 172–181

```
180 Пустое тело функции.
```

<a id="sym-1703622"></a>

## boost::multiprecision::number::number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 183 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::number::number(V && v1,const U & v2,typename std::enable_if<(std::is_convertible<V,value_type>::value && std::is_convertible<U,value_type>::value &&!std::is_same<value_type,self_type>::value && std::is_constructible<Backend,typename detail::canonical<typename std::remove_cv<typename std::remove_reference<decltype(detail::evaluate_if_expression (std::declval<const V &> ())) >::type>::type,Backend>::type const &,typename detail::canonical<typename std::remove_cv<typename std::remove_reference<decltype(detail::evaluate_if_expression (std::declval<const U &> ())) >::type>::type,Backend>::type const &>::value &&!boost::multiprecision::detail::is_variable_precision<Backend>::value)>::type * =nullptr)
```

Границы Ctags · строки 183–192

```
191 Пустое тело функции.
```

<a id="sym-1703623"></a>

## boost::multiprecision::number::number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 194 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::number::number(const V & v1,U && v2,typename std::enable_if<(std::is_convertible<V,value_type>::value && std::is_convertible<U,value_type>::value &&!std::is_same<value_type,self_type>::value && std::is_constructible<Backend,typename detail::canonical<typename std::remove_cv<typename std::remove_reference<decltype(detail::evaluate_if_expression (std::declval<const V &> ())) >::type>::type,Backend>::type const &,typename detail::canonical<typename std::remove_cv<typename std::remove_reference<decltype(detail::evaluate_if_expression (std::declval<const U &> ())) >::type>::type,Backend>::type const &>::value &&!boost::multiprecision::detail::is_variable_precision<Backend>::value)>::type * =nullptr)
```

Границы Ctags · строки 194–203

```
202 Пустое тело функции.
```

<a id="sym-1703624"></a>

## boost::multiprecision::number::number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 205 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::number::number(V && v1,U && v2,typename std::enable_if<(std::is_convertible<V,value_type>::value && std::is_convertible<U,value_type>::value &&!std::is_same<value_type,self_type>::value && std::is_constructible<Backend,typename detail::canonical<typename std::remove_cv<typename std::remove_reference<decltype(detail::evaluate_if_expression (std::declval<const V &> ())) >::type>::type,Backend>::type const &,typename detail::canonical<typename std::remove_cv<typename std::remove_reference<decltype(detail::evaluate_if_expression (std::declval<const U &> ())) >::type>::type,Backend>::type const &>::value &&!boost::multiprecision::detail::is_variable_precision<Backend>::value)>::type * =nullptr)
```

Границы Ctags · строки 205–214

```
213 Пустое тело функции.
```

<a id="sym-1703625"></a>

## boost::multiprecision::number::number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 216 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::number::number(const V & v1,const U & v2,typename std::enable_if<(std::is_convertible<V,value_type>::value && std::is_convertible<U,value_type>::value &&!std::is_same<value_type,self_type>::value && (!std::is_constructible<Backend,typename detail::canonical<typename std::remove_cv<typename std::remove_reference<decltype(detail::evaluate_if_expression (std::declval<const V &> ())) >::type>::type,Backend>::type const &,typename detail::canonical<typename std::remove_cv<typename std::remove_reference<decltype(detail::evaluate_if_expression (std::declval<const U &> ())) >::type>::type,Backend>::type const &>::value||boost::multiprecision::detail::is_variable_precision<Backend>::value))>::type * =nullptr)
```

AST · строки 216–231

```
224 Объявляет — using default_ops::assign_components;
226 Объявляет — boost::multiprecision::detail::scoped_precision_options<value_type> scoped_opts(*this);
228 Объявляет — detail::scoped_default_precision<self_type> precision_guard(v1, v2, *this);
229 Объявляет — detail::scoped_default_precision<value_type> component_precision_guard(v1, v2, *this);
230 Вызывает assign_components(m_backend, canonical_value(detail::evaluate_if_expression(v1)), canonical_value(detail::evaluate_if_expression(v2)))
```

<a id="sym-1703626"></a>

## boost::multiprecision::number::number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 233 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::number::number(const V & v1,const U & v2,typename std::enable_if<(std::is_constructible<value_type,V>::value||std::is_convertible<V,std::string>::value)&& (std::is_constructible<value_type,U>::value||std::is_convertible<U,std::string>::value)&&!std::is_same<value_type,self_type>::value &&!std::is_same<V,self_type>::value &&!(std::is_convertible<V,value_type>::value && std::is_convertible<U,value_type>::value)>::type * =nullptr)
```

AST · строки 233–244

```
237 Объявляет — using default_ops::assign_components;
239 Объявляет — boost::multiprecision::detail::scoped_precision_options<value_type> scoped_opts(*this);
241 Объявляет — detail::scoped_default_precision<self_type> precision_guard(v1, v2, *this);
242 Объявляет — detail::scoped_default_precision<value_type> component_precision_guard(v1, v2, *this);
243 Вызывает assign_components(m_backend, canonical_value(detail::evaluate_if_expression(v1)), canonical_value(detail::evaluate_if_expression(v2)))
```

<a id="sym-1703627"></a>

## boost::multiprecision::number::number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 250 · function

```
BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::number::number(const std::basic_string_view<char,Traits> & view)
```

AST · строки 250–254

```
252 Объявляет — using default_ops::assign_from_string_view;
253 Вызывает assign_from_string_view(this->backend(), view)
```

<a id="sym-1703628"></a>

## boost::multiprecision::number::number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 256 · function

```
BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::number::number(const std::basic_string_view<char,Traits> & view_x,const std::basic_string_view<char,Traits> & view_y)
```

AST · строки 256–260

```
258 Объявляет — using default_ops::assign_from_string_view;
259 Вызывает assign_from_string_view(this->backend(), view_x, view_y)
```

<a id="sym-1703629"></a>

## boost::multiprecision::number::number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 262 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::number::number(const std::basic_string_view<char,Traits> & v,unsigned digits10)
```

AST · строки 262–263

```
263 Инициализирует — : m_backend(canonical_value(v), digits10)
263 Пустое тело функции.
```

<a id="sym-1703630"></a>

## boost::multiprecision::number::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 265 · function

```
BOOST_MP_CXX14_CONSTEXPR number & boost::multiprecision::number::assign(const std::basic_string_view<char,Traits> & view)
```

Границы Ctags · строки 265–270

```
267 Объявляет — using default_ops::assign_from_string_view;
268 Вызывает assign_from_string_view(this->backend(), view)
269 Возвращает *this
```

<a id="sym-1703631"></a>

## boost::multiprecision::number::number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 274 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::number::number(const V & v1,const U & v2,unsigned digits10,typename std::enable_if<(std::is_convertible<V,value_type>::value && std::is_convertible<U,value_type>::value &&!std::is_same<value_type,self_type>::value)>::type * =nullptr)
```

Границы Ctags · строки 274–277

```
277 Пустое тело функции.
```

<a id="sym-1703632"></a>

## boost::multiprecision::number::number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 279 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::number::number(const V & v1,const U & v2,unsigned digits10,typename std::enable_if<((std::is_constructible<value_type,V>::value||std::is_convertible<V,std::string>::value)&& (std::is_constructible<value_type,U>::value||std::is_convertible<U,std::string>::value)&&!std::is_same<value_type,self_type>::value)&&!(std::is_convertible<V,value_type>::value && std::is_convertible<U,value_type>::value)>::type * =nullptr)
```

Границы Ctags · строки 279–281

```
281 Пустое тело функции.
```

<a id="sym-1703633"></a>

## boost::multiprecision::number::number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 284 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::number::number(const number<Other,ET> & v1,const number<Other,ET> & v2,typename std::enable_if<std::is_convertible<Other,Backend>::value && (!std::is_constructible<Backend,typename detail::canonical<typename std::remove_cv<typename std::remove_reference<decltype(detail::evaluate_if_expression (std::declval<const number<Other,ET> &> ())) >::type>::type,Backend>::type const &,typename detail::canonical<typename std::remove_cv<typename std::remove_reference<decltype(detail::evaluate_if_expression (std::declval<const number<Other,ET> &> ())) >::type>::type,Backend>::type const &>::value||boost::multiprecision::detail::is_variable_precision<Backend>::value)>::type * =nullptr)
```

AST · строки 284–294

```
291 Объявляет — using default_ops::assign_components;
292 Объявляет — detail::scoped_default_precision<number<Backend, ExpressionTemplates> > precision_guard(v1, v2);
293 Вызывает assign_components(m_backend, v1.backend(), v2.backend())
```

<a id="sym-1703634"></a>

## boost::multiprecision::number::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 297 · function

```
boost::multiprecision::number::operator =(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & e)
```

Границы Ctags с фрагментами · строки 297–321

```
299 Операция — using tag_type = std::integral_constant<bool, is_equivalent_number_type<number, typename detail::expression<tag, Arg1, Arg2, Arg3, Arg4>::result_type>::value>;
300 Объявляет — detail::scoped_default_precision<number<Backend, ExpressionTemplates> > precision_guard(e);
310 Вложенное определение — BOOST_IF_CONSTEXPR (std::is_same<self_type, typename detail::expression<tag, Arg1, Arg2, Arg3, Arg4>::result_type>::value)
319 Вызывает do_assign(e, tag_type())
320 Возвращает *this
```

<a id="sym-1703635"></a>

## boost::multiprecision::number::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 323 · function

```
BOOST_MP_CXX14_CONSTEXPR number & boost::multiprecision::number::assign(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & e)
```

Границы Ctags · строки 323–352

```
325 Операция — using tag_type = std::integral_constant<bool, is_equivalent_number_type<number, typename detail::expression<tag, Arg1, Arg2, Arg3, Arg4>::result_type>::value>;
336 Вложенное определение — BOOST_IF_CONSTEXPR(std::is_same<self_type, typename detail::expression<tag, Arg1, Arg2, Arg3, Arg4>::result_type>::value)
350 Вызывает do_assign(e, tag_type())
351 Возвращает *this
```

<a id="sym-1703636"></a>

## boost::multiprecision::number::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 353 · function

```
BOOST_MP_CXX14_CONSTEXPR number & boost::multiprecision::number::assign(const value_type & a,const value_type & b)
```

Границы Ctags · строки 353–357

```
355 Вызывает assign_components(backend(), a.backend(), b.backend())
356 Возвращает *this
```

<a id="sym-1703637"></a>

## boost::multiprecision::number::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 360 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<(std::is_convertible<V,value_type>::value && std::is_convertible<U,value_type>::value &&!std::is_same<value_type,self_type>::value),number &>::type boost::multiprecision::number::assign(const V & v1,const U & v2,unsigned Digits)
```

AST · строки 360–365

```
362 Объявляет — self_type r(v1, v2, Digits);
363 Объявляет — boost::multiprecision::detail::scoped_source_precision<self_type> scope;
364 Возвращает *this = r
```

<a id="sym-1703638"></a>

## boost::multiprecision::number::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 366 · function

```
BOOST_MP_CXX14_CONSTEXPR number & boost::multiprecision::number::assign(const value_type & a,const value_type & b,unsigned Digits)
```

Границы Ctags · строки 366–372

```
368 Вызывает this->precision(Digits)
369 Объявляет — boost::multiprecision::detail::scoped_target_precision<self_type> scoped;
370 Вызывает assign_components(backend(), canonical_value(detail::evaluate_if_expression(a)), canonical_value(detail::evaluate_if_expression(b)))
371 Возвращает *this
```

<a id="sym-1703639"></a>

## boost::multiprecision::number::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 374 · prototype

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR number & boost::multiprecision::number::operator =(const number & e)
```

Явное объявление · строки 374–374

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1703640"></a>

## boost::multiprecision::number::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 379 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<std::is_convertible<V,self_type>::value,number<Backend,ExpressionTemplates> &>::type boost::multiprecision::number::operator =(const V & v)
```

AST · строки 379–384

```
382 Записывает в m_backend значение canonical_value(v)
383 Возвращает *this
```

<a id="sym-1703641"></a>

## boost::multiprecision::number::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 386 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR number<Backend,ExpressionTemplates> & boost::multiprecision::number::assign(const V & v)
```

Границы Ctags · строки 386–391

```
389 Записывает в m_backend значение canonical_value(v)
390 Возвращает *this
```

<a id="sym-1703642"></a>

## boost::multiprecision::number::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 393 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR number<Backend,ExpressionTemplates> & boost::multiprecision::number::assign(const V & v,const U & digits10_or_component)
```

Границы Ctags · строки 393–400

```
396 Объявляет — number t(v, digits10_or_component);
397 Объявляет — boost::multiprecision::detail::scoped_source_precision<self_type> scope;
398 Вызывает static_cast<void>(scope)
399 Возвращает *this = t
```

<a id="sym-1703643"></a>

## boost::multiprecision::number::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 403 · function

```
boost::multiprecision::number::assign(const number<Other,ET> & v)
```

AST с фрагментами · строки 403–428

```
408 Объявляет — using detail::generic_interconvert;
409 Объявляет — detail::scoped_default_precision<number<Backend, ExpressionTemplates> > precision_guard(*this, v);
410 Объявляет — detail::scoped_default_precision<number<Other, ET> > precision_guard2(*this, v);
420 Вызывает BOOST_MP_CONSTEXPR_IF_VARIABLE_PRECISION(number)
421 Если (precision_guard.precision() != boost::multiprecision::detail::current_precision_of<self_type>(*this))
423   Объявляет — number t(v);
424   Возвращает *this = std::move(t)
426 Вызывает generic_interconvert(backend(), v.backend(), number_category<Backend>(), number_category<Other>())
427 Возвращает *this
```

<a id="sym-1703644"></a>

## boost::multiprecision::number::number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 431 · function

```
BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::number::number(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & e,typename std::enable_if<std::is_convertible<typename detail::expression<tag,Arg1,Arg2,Arg3,Arg4>::result_type,self_type>::value>::type * =nullptr)
```

AST · строки 431–437

```
436 Записывает в *this значение e
```

<a id="sym-1703645"></a>

## boost::multiprecision::number::number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 439 · function

```
BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::number::number(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & e,typename std::enable_if<!std::is_convertible<typename detail::expression<tag,Arg1,Arg2,Arg3,Arg4>::result_type,self_type>::value && boost::multiprecision::detail::is_explicitly_convertible<typename detail::expression<tag,Arg1,Arg2,Arg3,Arg4>::result_type,self_type>::value>::type * =nullptr)
```

Передаёт управление assign с аргументами e. Сам вызов записан как отдельная инструкция.

AST · строки 439–446

```
445 Вызывает assign(e)
```

<a id="sym-1703646"></a>

## boost::multiprecision::number::number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 449 · prototype

```
BOOST_MP_FORCEINLINE  boost::multiprecision::number::number(number && r)
```

Комментарий исходника

```
rvalues:
```

<a id="sym-1703647"></a>

## boost::multiprecision::number::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 451 · prototype

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR number & boost::multiprecision::number::operator =(number && r)
```

Явное объявление · строки 451–451

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1703648"></a>

## boost::multiprecision::number::number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 454 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::number::number(number<Other,ET> && val,typename std::enable_if<(std::is_convertible<Other,Backend>::value &&!detail::is_restricted_conversion<Other,Backend>::value)>::type * =nullptr)
```

Границы Ctags · строки 454–457

```
457 Пустое тело функции.
```

<a id="sym-1703649"></a>

## boost::multiprecision::number::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 460 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<(std::is_convertible<Other,Backend>::value &&!detail::is_restricted_conversion<Other,Backend>::value),number &>::type boost::multiprecision::number::operator =(number<Other,ET> && val)
```

AST · строки 460–465

```
463 Записывает в m_backend значение std::move(val).backend()
464 Возвращает *this
```

<a id="sym-1703650"></a>

## boost::multiprecision::number::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 467 · function

```
BOOST_MP_CXX14_CONSTEXPR number & boost::multiprecision::number::operator +=(const self_type & val)
```

Границы Ctags с фрагментами · строки 467–487

```
469 Объявляет — detail::scoped_default_precision<number<Backend, ExpressionTemplates> > precision_guard(*this, val);
479 Вызывает BOOST_MP_CONSTEXPR_IF_VARIABLE_PRECISION(number)
480 Если (precision_guard.precision() != boost::multiprecision::detail::current_precision_of<self_type>(*this))
482   Объявляет — number t(*this + val);
483   Возвращает *this = std::move(t)
485 Вызывает do_add(detail::expression<detail::terminal, self_type>(val), detail::terminal())
486 Возвращает *this
```

<a id="sym-1703651"></a>

## boost::multiprecision::number::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 490 · function

```
boost::multiprecision::number::operator +=(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & e)
```

Границы Ctags · строки 490–505

```
492 Объявляет — detail::scoped_default_precision<number<Backend, ExpressionTemplates> > precision_guard(*this, e);
495 Если ((contains_self(e) && !is_self(e)))
497   Объявляет — self_type temp(e);
498   Вызывает do_add(detail::expression<detail::terminal, self_type>(temp), detail::terminal())
500 Иначе
502   Вызывает do_add(e, tag())
504 Возвращает *this
```

<a id="sym-1703652"></a>

## boost::multiprecision::number::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 508 · function

```
BOOST_MP_CXX14_CONSTEXPR number & boost::multiprecision::number::operator +=(const detail::expression<detail::multiply_immediates,Arg1,Arg2,Arg3,Arg4> & e)
```

Границы Ctags с фрагментами · строки 508–535

```
510 Объявляет — detail::scoped_default_precision<number<Backend, ExpressionTemplates> > precision_guard(*this, e);
520 Вложенное определение — BOOST_IF_CONSTEXPR(std::is_same<self_type, typename detail::expression<detail::multiply_immediates, Arg1, Arg2, Arg3, Arg4>::result_type>::value)
532 Объявляет — using default_ops::eval_multiply_add;
533 Вызывает eval_multiply_add(m_backend, canonical_value(e.left_ref()), canonical_value(e.right_ref()))
534 Возвращает *this
```

<a id="sym-1703653"></a>

## boost::multiprecision::number::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 539 · function

```
std::enable_if<std::is_convertible<V,self_type>::value,number<Backend,ExpressionTemplates> &>::type BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::number::operator +=(const V & v)
```

AST с фрагментами · строки 539–561

```
541 Объявляет — detail::scoped_default_precision<number<Backend, ExpressionTemplates> > precision_guard(*this, v);
551 Вызывает BOOST_MP_CONSTEXPR_IF_VARIABLE_PRECISION(number)
552 Если (precision_guard.precision() != boost::multiprecision::detail::current_precision_of<self_type>(*this))
554   Объявляет — number t(*this + v);
555   Возвращает *this = std::move(t)
558 Объявляет — using default_ops::eval_add;
559 Вызывает eval_add(m_backend, canonical_value(v))
560 Возвращает *this
```

<a id="sym-1703654"></a>

## boost::multiprecision::number::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 563 · function

```
BOOST_MP_CXX14_CONSTEXPR number & boost::multiprecision::number::operator -=(const self_type & val)
```

Границы Ctags с фрагментами · строки 563–583

```
565 Объявляет — detail::scoped_default_precision<number<Backend, ExpressionTemplates> > precision_guard(*this, val);
575 Вызывает BOOST_MP_CONSTEXPR_IF_VARIABLE_PRECISION(number)
576 Если (precision_guard.precision() != boost::multiprecision::detail::current_precision_of<self_type>(*this))
578   Объявляет — number t(*this - val);
579   Возвращает *this = std::move(t)
581 Вызывает do_subtract(detail::expression<detail::terminal, self_type>(val), detail::terminal())
582 Возвращает *this
```

<a id="sym-1703655"></a>

## boost::multiprecision::number::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 586 · function

```
boost::multiprecision::number::operator -=(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & e)
```

Границы Ctags с фрагментами · строки 586–600

```
588 Объявляет — detail::scoped_default_precision<number<Backend, ExpressionTemplates> > precision_guard(*this, e);
590 Если (contains_self(e))
592   Объявляет — self_type temp(e);
593   Вызывает do_subtract(detail::expression<detail::terminal, self_type>(temp), detail::terminal())
595 Иначе
597   Фрагмент с неоднозначным синтаксисом — do_subtract(e, typename detail::expression<tag, Arg1, Arg2, Arg3, Arg4>::tag_type())
597   Операция — ;
599 Возвращает *this
```

<a id="sym-1703656"></a>

## boost::multiprecision::number::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 604 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<std::is_convertible<V,self_type>::value,number<Backend,ExpressionTemplates> &>::type boost::multiprecision::number::operator -=(const V & v)
```

AST с фрагментами · строки 604–626

```
606 Объявляет — detail::scoped_default_precision<number<Backend, ExpressionTemplates> > precision_guard(*this, v);
616 Вызывает BOOST_MP_CONSTEXPR_IF_VARIABLE_PRECISION(number)
617 Если (precision_guard.precision() != boost::multiprecision::detail::current_precision_of<self_type>(*this))
619   Объявляет — number t(*this - v);
620   Возвращает *this = std::move(t)
623 Объявляет — using default_ops::eval_subtract;
624 Вызывает eval_subtract(m_backend, canonical_value(v))
625 Возвращает *this
```

<a id="sym-1703657"></a>

## boost::multiprecision::number::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 629 · function

```
BOOST_MP_CXX14_CONSTEXPR number & boost::multiprecision::number::operator -=(const detail::expression<detail::multiply_immediates,Arg1,Arg2,Arg3,Arg4> & e)
```

Границы Ctags с фрагментами · строки 629–656

```
631 Объявляет — detail::scoped_default_precision<number<Backend, ExpressionTemplates> > precision_guard(*this, e);
641 Вложенное определение — BOOST_IF_CONSTEXPR(std::is_same<self_type, typename detail::expression<detail::multiply_immediates, Arg1, Arg2, Arg3, Arg4>::result_type>::value)
653 Объявляет — using default_ops::eval_multiply_subtract;
654 Вызывает eval_multiply_subtract(m_backend, canonical_value(e.left_ref()), canonical_value(e.right_ref()))
655 Возвращает *this
```

<a id="sym-1703658"></a>

## boost::multiprecision::number::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 658 · function

```
BOOST_MP_CXX14_CONSTEXPR number & boost::multiprecision::number::operator *=(const self_type & e)
```

Границы Ctags с фрагментами · строки 658–678

```
660 Объявляет — detail::scoped_default_precision<number<Backend, ExpressionTemplates> > precision_guard(*this, e);
670 Вызывает BOOST_MP_CONSTEXPR_IF_VARIABLE_PRECISION(number)
671 Если (precision_guard.precision() != boost::multiprecision::detail::current_precision_of<self_type>(*this))
673   Объявляет — number t(*this * e);
674   Возвращает *this = std::move(t)
676 Вызывает do_multiplies(detail::expression<detail::terminal, self_type>(e), detail::terminal())
677 Возвращает *this
```

<a id="sym-1703659"></a>

## boost::multiprecision::number::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 681 · function

```
boost::multiprecision::number::operator *=(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & e)
```

Границы Ctags с фрагментами · строки 681–696

```
683 Объявляет — detail::scoped_default_precision<number<Backend, ExpressionTemplates> > precision_guard(*this, e);
686 Если ((contains_self(e) && !is_self(e)))
688   Объявляет — self_type temp(e);
689   Вызывает do_multiplies(detail::expression<detail::terminal, self_type>(temp), detail::terminal())
691 Иначе
693   Фрагмент с неоднозначным синтаксисом — do_multiplies(e, typename detail::expression<tag, Arg1, Arg2, Arg3, Arg4>::tag_type())
693   Операция — ;
695 Возвращает *this
```

<a id="sym-1703660"></a>

## boost::multiprecision::number::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 700 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<std::is_convertible<V,self_type>::value,number<Backend,ExpressionTemplates> &>::type boost::multiprecision::number::operator *=(const V & v)
```

AST с фрагментами · строки 700–722

```
702 Объявляет — detail::scoped_default_precision<number<Backend, ExpressionTemplates> > precision_guard(*this, v);
712 Вызывает BOOST_MP_CONSTEXPR_IF_VARIABLE_PRECISION(number)
713 Если (precision_guard.precision() != boost::multiprecision::detail::current_precision_of<self_type>(*this))
715   Объявляет — number t(*this * v);
716   Возвращает *this = std::move(t)
719 Объявляет — using default_ops::eval_multiply;
720 Вызывает eval_multiply(m_backend, canonical_value(v))
721 Возвращает *this
```

<a id="sym-1703661"></a>

## boost::multiprecision::number::operator %=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 724 · function

```
BOOST_MP_CXX14_CONSTEXPR number & boost::multiprecision::number::operator %=(const self_type & e)
```

Границы Ctags с фрагментами · строки 724–745

```
726 Операция — static_assert(number_category<Backend>::value == number_kind_integer, "The modulus operation is only valid for integer types");
727 Объявляет — detail::scoped_default_precision<number<Backend, ExpressionTemplates> > precision_guard(*this, e);
737 Вызывает BOOST_MP_CONSTEXPR_IF_VARIABLE_PRECISION(number)
738 Если (precision_guard.precision() != boost::multiprecision::detail::current_precision_of<self_type>(*this))
740   Объявляет — number t(*this % e);
741   Возвращает *this = std::move(t)
743 Вызывает do_modulus(detail::expression<detail::terminal, self_type>(e), detail::terminal())
744 Возвращает *this
```

<a id="sym-1703662"></a>

## boost::multiprecision::number::operator %=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 747 · function

```
boost::multiprecision::number::operator %=(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & e)
```

Границы Ctags с фрагментами · строки 747–762

```
749 Операция — static_assert(number_category<Backend>::value == number_kind_integer, "The modulus operation is only valid for integer types");
750 Объявляет — detail::scoped_default_precision<number<Backend, ExpressionTemplates> > precision_guard(*this, e);
752 Если (contains_self(e))
754   Объявляет — self_type temp(e);
755   Вызывает do_modulus(detail::expression<detail::terminal, self_type>(temp), detail::terminal())
757 Иначе
759   Фрагмент с неоднозначным синтаксисом — do_modulus(e, typename detail::expression<tag, Arg1, Arg2, Arg3, Arg4>::tag_type())
759   Операция — ;
761 Возвращает *this
```

<a id="sym-1703663"></a>

## boost::multiprecision::number::operator %=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 765 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<std::is_convertible<V,self_type>::value,number<Backend,ExpressionTemplates> &>::type boost::multiprecision::number::operator %=(const V & v)
```

AST · строки 765–771

```
767 Операция — static_assert(number_category<Backend>::value == number_kind_integer, "The modulus operation is only valid for integer types");
768 Объявляет — using default_ops::eval_modulus;
769 Вызывает eval_modulus(m_backend, canonical_value(v))
770 Возвращает *this
```

<a id="sym-1703664"></a>

## boost::multiprecision::number::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 781 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR number & boost::multiprecision::number::operator ++()
```

Границы Ctags · строки 781–786

```
783 Объявляет — using default_ops::eval_increment;
784 Вызывает eval_increment(m_backend)
785 Возвращает *this
```

<a id="sym-1703665"></a>

## boost::multiprecision::number::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 788 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR number & boost::multiprecision::number::operator --()
```

Границы Ctags · строки 788–793

```
790 Объявляет — using default_ops::eval_decrement;
791 Вызывает eval_decrement(m_backend)
792 Возвращает *this
```

<a id="sym-1703666"></a>

## boost::multiprecision::number::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 795 · function

```
BOOST_MP_CXX14_CONSTEXPR number boost::multiprecision::number::operator ++(int)
```

AST · строки 795–801

```
797 Объявляет — using default_ops::eval_increment;
798 Объявляет — self_type temp(*this);
799 Вызывает eval_increment(m_backend)
800 Возвращает temp
```

<a id="sym-1703667"></a>

## boost::multiprecision::number::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 803 · function

```
BOOST_MP_CXX14_CONSTEXPR number boost::multiprecision::number::operator --(int)
```

AST · строки 803–809

```
805 Объявляет — using default_ops::eval_decrement;
806 Объявляет — self_type temp(*this);
807 Вызывает eval_decrement(m_backend)
808 Возвращает temp
```

<a id="sym-1703668"></a>

## boost::multiprecision::number::operator <<=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 812 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<boost::multiprecision::detail::is_integral<V>::value,number &>::type boost::multiprecision::number::operator <<=(V val)
```

Границы Ctags с фрагментами · строки 812–818

```
814 Операция — static_assert(number_category<Backend>::value == number_kind_integer, "The left-shift operation is only valid for integer types");
815 Вызывает detail::check_shift_range(val, std::integral_constant<bool, (sizeof(V) > sizeof(std::size_t))>(), std::integral_constant<bool, boost::multiprecision::detail::is_signed<V>::value && boost::multiprecision::detail::is_integral<V>::value > ())
816 Вызывает eval_left_shift(m_backend, static_cast<std::size_t>(canonical_value(val)))
817 Возвращает *this
```

<a id="sym-1703669"></a>

## boost::multiprecision::number::operator >>=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 821 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<boost::multiprecision::detail::is_integral<V>::value,number &>::type boost::multiprecision::number::operator >>=(V val)
```

Границы Ctags с фрагментами · строки 821–827

```
823 Операция — static_assert(number_category<Backend>::value == number_kind_integer, "The right-shift operation is only valid for integer types");
824 Вызывает detail::check_shift_range(val, std::integral_constant<bool, (sizeof(V) > sizeof(std::size_t))>(), std::integral_constant<bool, boost::multiprecision::detail::is_signed<V>::value && boost::multiprecision::detail::is_integral<V>::value>())
825 Вызывает eval_right_shift(m_backend, static_cast<std::size_t>(canonical_value(val)))
826 Возвращает *this
```

<a id="sym-1703670"></a>

## boost::multiprecision::number::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 829 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR number & boost::multiprecision::number::operator /=(const self_type & e)
```

Границы Ctags с фрагментами · строки 829–849

```
831 Объявляет — detail::scoped_default_precision<number<Backend, ExpressionTemplates> > precision_guard(*this, e);
841 Вызывает BOOST_MP_CONSTEXPR_IF_VARIABLE_PRECISION(number)
842 Если (precision_guard.precision() != boost::multiprecision::detail::current_precision_of<self_type>(*this))
844   Объявляет — number t(*this / e);
845   Возвращает *this = std::move(t)
847 Вызывает do_divide(detail::expression<detail::terminal, self_type>(e), detail::terminal())
848 Возвращает *this
```

<a id="sym-1703671"></a>

## boost::multiprecision::number::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 852 · function

```
boost::multiprecision::number::operator /=(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & e)
```

Границы Ctags с фрагментами · строки 852–866

```
854 Объявляет — detail::scoped_default_precision<number<Backend, ExpressionTemplates> > precision_guard(*this, e);
856 Если (contains_self(e))
858   Объявляет — self_type temp(e);
859   Вызывает do_divide(detail::expression<detail::terminal, self_type>(temp), detail::terminal())
861 Иначе
863   Фрагмент с неоднозначным синтаксисом — do_divide(e, typename detail::expression<tag, Arg1, Arg2, Arg3, Arg4>::tag_type())
863   Операция — ;
865 Возвращает *this
```

<a id="sym-1703672"></a>

## boost::multiprecision::number::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 870 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<std::is_convertible<V,self_type>::value,number<Backend,ExpressionTemplates> &>::type boost::multiprecision::number::operator /=(const V & v)
```

AST с фрагментами · строки 870–892

```
872 Объявляет — detail::scoped_default_precision<number<Backend, ExpressionTemplates> > precision_guard(*this, v);
882 Вызывает BOOST_MP_CONSTEXPR_IF_VARIABLE_PRECISION(number)
883 Если (precision_guard.precision() != boost::multiprecision::detail::current_precision_of<self_type>(*this))
885   Объявляет — number t(*this / v);
886   Возвращает *this = std::move(t)
889 Объявляет — using default_ops::eval_divide;
890 Вызывает eval_divide(m_backend, canonical_value(v))
891 Возвращает *this
```

<a id="sym-1703673"></a>

## boost::multiprecision::number::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 894 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR number & boost::multiprecision::number::operator &=(const self_type & e)
```

Границы Ctags · строки 894–899

```
896 Операция — static_assert(number_category<Backend>::value == number_kind_integer, "The bitwise & operation is only valid for integer types");
897 Вызывает do_bitwise_and(detail::expression<detail::terminal, self_type>(e), detail::terminal())
898 Возвращает *this
```

<a id="sym-1703674"></a>

## boost::multiprecision::number::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 902 · function

```
boost::multiprecision::number::operator &=(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & e)
```

Границы Ctags с фрагментами · строки 902–917

```
904 Операция — static_assert(number_category<Backend>::value == number_kind_integer, "The bitwise & operation is only valid for integer types");
907 Если (contains_self(e) && !is_self(e))
909   Объявляет — self_type temp(e);
910   Вызывает do_bitwise_and(detail::expression<detail::terminal, self_type>(temp), detail::terminal())
912 Иначе
914   Фрагмент с неоднозначным синтаксисом — do_bitwise_and(e, typename detail::expression<tag, Arg1, Arg2, Arg3, Arg4>::tag_type())
914   Операция — ;
916 Возвращает *this
```

<a id="sym-1703675"></a>

## boost::multiprecision::number::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 921 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<std::is_convertible<V,self_type>::value,number<Backend,ExpressionTemplates> &>::type boost::multiprecision::number::operator &=(const V & v)
```

AST · строки 921–927

```
923 Операция — static_assert(number_category<Backend>::value == number_kind_integer, "The bitwise & operation is only valid for integer types");
924 Объявляет — using default_ops::eval_bitwise_and;
925 Вызывает eval_bitwise_and(m_backend, canonical_value(v))
926 Возвращает *this
```

<a id="sym-1703676"></a>

## boost::multiprecision::number::operator |=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 929 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR number & boost::multiprecision::number::operator |=(const self_type & e)
```

Границы Ctags · строки 929–934

```
931 Операция — static_assert(number_category<Backend>::value == number_kind_integer, "The bitwise | operation is only valid for integer types");
932 Вызывает do_bitwise_or(detail::expression<detail::terminal, self_type>(e), detail::terminal())
933 Возвращает *this
```

<a id="sym-1703677"></a>

## boost::multiprecision::number::operator |=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 937 · function

```
boost::multiprecision::number::operator |=(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & e)
```

Границы Ctags с фрагментами · строки 937–952

```
939 Операция — static_assert(number_category<Backend>::value == number_kind_integer, "The bitwise | operation is only valid for integer types");
942 Если (contains_self(e) && !is_self(e))
944   Объявляет — self_type temp(e);
945   Вызывает do_bitwise_or(detail::expression<detail::terminal, self_type>(temp), detail::terminal())
947 Иначе
949   Фрагмент с неоднозначным синтаксисом — do_bitwise_or(e, typename detail::expression<tag, Arg1, Arg2, Arg3, Arg4>::tag_type())
949   Операция — ;
951 Возвращает *this
```

<a id="sym-1703678"></a>

## boost::multiprecision::number::operator |=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 956 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<std::is_convertible<V,self_type>::value,number<Backend,ExpressionTemplates> &>::type boost::multiprecision::number::operator |=(const V & v)
```

AST · строки 956–962

```
958 Операция — static_assert(number_category<Backend>::value == number_kind_integer, "The bitwise | operation is only valid for integer types");
959 Объявляет — using default_ops::eval_bitwise_or;
960 Вызывает eval_bitwise_or(m_backend, canonical_value(v))
961 Возвращает *this
```

<a id="sym-1703679"></a>

## boost::multiprecision::number::operator ^=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 964 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR number & boost::multiprecision::number::operator ^=(const self_type & e)
```

Границы Ctags · строки 964–969

```
966 Операция — static_assert(number_category<Backend>::value == number_kind_integer, "The bitwise ^ operation is only valid for integer types");
967 Вызывает do_bitwise_xor(detail::expression<detail::terminal, self_type>(e), detail::terminal())
968 Возвращает *this
```

<a id="sym-1703680"></a>

## boost::multiprecision::number::operator ^=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 972 · function

```
boost::multiprecision::number::operator ^=(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & e)
```

Границы Ctags с фрагментами · строки 972–985

```
974 Операция — static_assert(number_category<Backend>::value == number_kind_integer, "The bitwise ^ operation is only valid for integer types");
975 Если (contains_self(e))
977   Объявляет — self_type temp(e);
978   Вызывает do_bitwise_xor(detail::expression<detail::terminal, self_type>(temp), detail::terminal())
980 Иначе
982   Фрагмент с неоднозначным синтаксисом — do_bitwise_xor(e, typename detail::expression<tag, Arg1, Arg2, Arg3, Arg4>::tag_type())
982   Операция — ;
984 Возвращает *this
```

<a id="sym-1703681"></a>

## boost::multiprecision::number::operator ^=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 989 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<std::is_convertible<V,self_type>::value,number<Backend,ExpressionTemplates> &>::type boost::multiprecision::number::operator ^=(const V & v)
```

AST · строки 989–995

```
991 Операция — static_assert(number_category<Backend>::value == number_kind_integer, "The bitwise ^ operation is only valid for integer types");
992 Объявляет — using default_ops::eval_bitwise_xor;
993 Вызывает eval_bitwise_xor(m_backend, canonical_value(v))
994 Возвращает *this
```

<a id="sym-1703682"></a>

## boost::multiprecision::number::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 999 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::swap(self_type & other)
```

AST · строки 999–1002

```
1001 Вызывает m_backend.swap(other.backend())
```

<a id="sym-1703683"></a>

## boost::multiprecision::number::is_zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1006 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR bool boost::multiprecision::number::is_zero() const
```

AST · строки 1006–1010

```
1008 Объявляет — using default_ops::eval_is_zero;
1009 Возвращает eval_is_zero(m_backend)
```

<a id="sym-1703684"></a>

## boost::multiprecision::number::sign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1011 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR int boost::multiprecision::number::sign() const
```

AST · строки 1011–1015

```
1013 Объявляет — using default_ops::eval_get_sign;
1014 Возвращает eval_get_sign(m_backend)
```

<a id="sym-1703685"></a>

## boost::multiprecision::number::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1019 · function

```
std::string boost::multiprecision::number::str(std::streamsize digits=0,std::ios_base::fmtflags f=std::ios_base::fmtflags (0)) const
```

Возвращает результат m_backend.str с аргументами digits, f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1019–1022

```
1021 Возвращает m_backend.str(digits, f)
```

<a id="sym-1703686"></a>

## boost::multiprecision::number::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1026 · function

```
void boost::multiprecision::number::serialize(Archive & ar,const unsigned int)
```

AST · строки 1026–1029

```
1028 Операция — ar& boost::make_nvp("backend", m_backend)
```

<a id="sym-1703687"></a>

## boost::multiprecision::number::convert_to_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1034 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::convert_to_imp(T * result) const
```

AST · строки 1034–1038

```
1036 Объявляет — using default_ops::eval_convert_to;
1037 Вызывает eval_convert_to(result, m_backend)
```

<a id="sym-1703688"></a>

## boost::multiprecision::number::convert_to_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1040 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::convert_to_imp(number<B2,ET> * result) const
```

Передаёт управление result->assign с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 1040–1043

```
1042 Вызывает result->assign(*this)
```

<a id="sym-1703689"></a>

## boost::multiprecision::number::convert_to_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1044 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::convert_to_imp(std::string * result) const
```

AST · строки 1044–1047

```
1046 Записывает в *result значение this->str()
```

<a id="sym-1703690"></a>

## boost::multiprecision::number::convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1051 · function

```
BOOST_MP_CXX14_CONSTEXPR T boost::multiprecision::number::convert_to() const
```

AST · строки 1051–1056

```
1053 Объявляет — T result = T();
1054 Вызывает convert_to_imp(&result)
1055 Возвращает result
```

<a id="sym-1703691"></a>

## boost::multiprecision::number::operator T

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1065 · function

```
BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::number::operator T() const
```

Границы Ctags · строки 1065–1068

```
1067 Возвращает this->template convert_to<T>()
```

<a id="sym-1703692"></a>

## boost::multiprecision::number::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1069 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::number::operator bool() const
```

Границы Ctags · строки 1069–1072

```
1071 Возвращает !is_zero()
```

<a id="sym-1703693"></a>

## boost::multiprecision::number::default_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1076 · function

```
BOOST_MP_CXX14_CONSTEXPR unsigned boost::multiprecision::number::default_precision()
```

Возвращает результат Backend::default_precision без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1076–1079

```
1078 Возвращает Backend::default_precision()
```

<a id="sym-1703694"></a>

## boost::multiprecision::number::default_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1080 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::default_precision(unsigned digits10)
```

AST · строки 1080–1084

```
1082 Вызывает Backend::default_precision(digits10)
1083 Вызывает Backend::thread_default_precision(digits10)
```

<a id="sym-1703695"></a>

## boost::multiprecision::number::thread_default_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1085 · function

```
BOOST_MP_CXX14_CONSTEXPR unsigned boost::multiprecision::number::thread_default_precision()
```

Возвращает результат Backend::thread_default_precision без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1085–1088

```
1087 Возвращает Backend::thread_default_precision()
```

<a id="sym-1703696"></a>

## boost::multiprecision::number::thread_default_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1089 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::thread_default_precision(unsigned digits10)
```

Передаёт управление Backend::thread_default_precision с аргументами digits10. Сам вызов записан как отдельная инструкция.

AST · строки 1089–1092

```
1091 Вызывает Backend::thread_default_precision(digits10)
```

<a id="sym-1703697"></a>

## boost::multiprecision::number::precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1093 · function

```
BOOST_MP_CXX14_CONSTEXPR unsigned boost::multiprecision::number::precision() const
```

Возвращает результат m_backend.precision без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1093–1096

```
1095 Возвращает m_backend.precision()
```

<a id="sym-1703698"></a>

## boost::multiprecision::number::precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1097 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::precision(unsigned digits10)
```

Передаёт управление m_backend.precision с аргументами digits10. Сам вызов записан как отдельная инструкция.

AST · строки 1097–1100

```
1099 Вызывает m_backend.precision(digits10)
```

<a id="sym-1703699"></a>

## boost::multiprecision::number::default_variable_precision_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1104 · function

```
variable_precision_options boost::multiprecision::number::default_variable_precision_options()
```

Возвращает результат Backend::default_variable_precision_options без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1104–1107

```
1106 Возвращает Backend::default_variable_precision_options()
```

<a id="sym-1703700"></a>

## boost::multiprecision::number::thread_default_variable_precision_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1108 · function

```
variable_precision_options boost::multiprecision::number::thread_default_variable_precision_options()
```

Возвращает результат Backend::thread_default_variable_precision_options без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1108–1111

```
1110 Возвращает Backend::thread_default_variable_precision_options()
```

<a id="sym-1703701"></a>

## boost::multiprecision::number::default_variable_precision_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1112 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::default_variable_precision_options(variable_precision_options opts)
```

AST · строки 1112–1116

```
1114 Вызывает Backend::default_variable_precision_options(opts)
1115 Вызывает Backend::thread_default_variable_precision_options(opts)
```

<a id="sym-1703702"></a>

## boost::multiprecision::number::thread_default_variable_precision_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1117 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::thread_default_variable_precision_options(variable_precision_options opts)
```

Передаёт управление Backend::thread_default_variable_precision_options с аргументами opts. Сам вызов записан как отдельная инструкция.

AST · строки 1117–1120

```
1119 Вызывает Backend::thread_default_variable_precision_options(opts)
```

<a id="sym-1703703"></a>

## boost::multiprecision::number::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1124 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR int boost::multiprecision::number::compare(const number<Backend,ExpressionTemplates> & o) const
```

Возвращает результат m_backend.compare с аргументами o.m_backend. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1124–1128

```
1127 Возвращает m_backend.compare(o.m_backend)
```

<a id="sym-1703704"></a>

## boost::multiprecision::number::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1130 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<boost::multiprecision::detail::is_arithmetic<V>::value && (number_category<Backend>::value!=number_kind_complex),int>::type boost::multiprecision::number::compare(const V & o) const
```

Границы Ctags · строки 1130–1136

```
1132 Объявляет — using default_ops::eval_get_sign;
1133 Если (o == 0)
1134   Возвращает eval_get_sign(m_backend)
1135 Возвращает m_backend.compare(canonical_value(o))
```

<a id="sym-1703705"></a>

## boost::multiprecision::number::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1138 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<boost::multiprecision::detail::is_arithmetic<V>::value && (number_category<Backend>::value==number_kind_complex),int>::type boost::multiprecision::number::compare(const V & o) const
```

Границы Ctags · строки 1138–1142

```
1140 Объявляет — using default_ops::eval_get_sign;
1141 Возвращает m_backend.compare(canonical_value(o))
```

<a id="sym-1703706"></a>

## boost::multiprecision::number::backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1146 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR Backend & boost::multiprecision::number::backend()
```

Границы Ctags · строки 1146–1149

```
1148 Возвращает m_backend
```

<a id="sym-1703707"></a>

## boost::multiprecision::number::backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1150 · function

```
BOOST_MP_FORCEINLINE const Backend & boost::multiprecision::number::backend() const
```

Границы Ctags · строки 1150–1150

```
1150 Возвращает m_backend
```

<a id="sym-1703708"></a>

## boost::multiprecision::number::backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1151 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR Backend && boost::multiprecision::number::backend()
```

Границы Ctags · строки 1151–1151

```
1151 Возвращает static_cast<Backend&&>(m_backend)
```

<a id="sym-1703709"></a>

## boost::multiprecision::number::backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1152 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR Backend const && boost::multiprecision::number::backend() const
```

Границы Ctags · строки 1152–1152

```
1152 Возвращает static_cast<Backend const&&>(m_backend)
```

<a id="sym-1703710"></a>

## boost::multiprecision::number::real

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1157 · function

```
BOOST_MP_CXX14_CONSTEXPR typename scalar_result_from_possible_complex<number<Backend,ExpressionTemplates>>::type boost::multiprecision::number::real() const
```

AST · строки 1157–1164

```
1159 Объявляет — using default_ops::eval_real;
1160 Объявляет — detail::scoped_default_precision<typename scalar_result_from_possible_complex<multiprecision::number<Backend, ExpressionTemplates> >::type> precision_guard(*this);
1161 Объявляет — typename scalar_result_from_possible_complex<multiprecision::number<Backend, ExpressionTemplates> >::type result;
1162 Вызывает eval_real(result.backend(), backend())
1163 Возвращает result
```

<a id="sym-1703711"></a>

## boost::multiprecision::number::imag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1166 · function

```
BOOST_MP_CXX14_CONSTEXPR typename scalar_result_from_possible_complex<number<Backend,ExpressionTemplates>>::type boost::multiprecision::number::imag() const
```

AST · строки 1166–1173

```
1168 Объявляет — using default_ops::eval_imag;
1169 Объявляет — detail::scoped_default_precision<typename scalar_result_from_possible_complex<multiprecision::number<Backend, ExpressionTemplates> >::type> precision_guard(*this);
1170 Объявляет — typename scalar_result_from_possible_complex<multiprecision::number<Backend, ExpressionTemplates> >::type result;
1171 Вызывает eval_imag(result.backend(), backend())
1172 Возвращает result
```

<a id="sym-1703712"></a>

## boost::multiprecision::number::real

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1175 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<std::is_convertible<T,self_type>::value,self_type &>::type boost::multiprecision::number::real(const T & val)
```

Границы Ctags · строки 1175–1180

```
1177 Объявляет — using default_ops::eval_set_real;
1178 Вызывает eval_set_real(backend(), canonical_value(val))
1179 Возвращает *this
```

<a id="sym-1703713"></a>

## boost::multiprecision::number::imag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1182 · function

```
boost::multiprecision::number::imag(const T & val)
```

Границы Ctags · строки 1182–1187

```
1184 Объявляет — using default_ops::eval_set_imag;
1185 Вызывает eval_set_imag(backend(), canonical_value(val))
1186 Возвращает *this
```

<a id="sym-1703714"></a>

## boost::multiprecision::number::do_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1192 · function

```
boost::multiprecision::number::do_assign(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & e,const std::integral_constant<bool,false> &)
```

AST · строки 1192–1199

```
1196 Операция — using temp_type = typename detail::expression<tag, Arg1, Arg2, Arg3, Arg4>::result_type;
1197 Объявляет — temp_type t(e);
1198 Записывает в *this значение std::move(t)
```

<a id="sym-1703715"></a>

## boost::multiprecision::number::do_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1202 · function

```
boost::multiprecision::number::do_assign(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & e,const std::integral_constant<bool,false> &)
```

AST · строки 1202–1209

```
1206 Операция — using temp_type = typename detail::expression<tag, Arg1, Arg2, Arg3, Arg4>::result_type;
1207 Объявляет — temp_type t(e);
1208 Вызывает this->assign(t)
```

<a id="sym-1703716"></a>

## boost::multiprecision::number::do_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1212 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_assign(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & e,const std::integral_constant<bool,true> &)
```

AST · строки 1212–1215

```
1214 Вызывает do_assign(e, tag())
```

<a id="sym-1703717"></a>

## boost::multiprecision::number::do_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1218 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_assign(const Exp & e,const detail::add_immediates &)
```

AST · строки 1218–1223

```
1220 Объявляет — using default_ops::eval_add;
1221 Вызывает boost::multiprecision::detail::maybe_promote_precision(this)
1222 Вызывает eval_add(m_backend, canonical_value(e.left().value()), canonical_value(e.right().value()))
```

<a id="sym-1703718"></a>

## boost::multiprecision::number::do_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1225 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_assign(const Exp & e,const detail::subtract_immediates &)
```

AST · строки 1225–1230

```
1227 Объявляет — using default_ops::eval_subtract;
1228 Вызывает boost::multiprecision::detail::maybe_promote_precision(this)
1229 Вызывает eval_subtract(m_backend, canonical_value(e.left().value()), canonical_value(e.right().value()))
```

<a id="sym-1703719"></a>

## boost::multiprecision::number::do_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1232 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_assign(const Exp & e,const detail::multiply_immediates &)
```

AST · строки 1232–1237

```
1234 Объявляет — using default_ops::eval_multiply;
1235 Вызывает boost::multiprecision::detail::maybe_promote_precision(this)
1236 Вызывает eval_multiply(m_backend, canonical_value(e.left().value()), canonical_value(e.right().value()))
```

<a id="sym-1703720"></a>

## boost::multiprecision::number::do_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1239 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_assign(const Exp & e,const detail::multiply_add &)
```

AST · строки 1239–1244

```
1241 Объявляет — using default_ops::eval_multiply_add;
1242 Вызывает boost::multiprecision::detail::maybe_promote_precision(this)
1243 Вызывает eval_multiply_add(m_backend, canonical_value(e.left().value()), canonical_value(e.middle().value()), canonical_value(e.right().value()))
```

<a id="sym-1703721"></a>

## boost::multiprecision::number::do_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1246 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_assign(const Exp & e,const detail::multiply_subtract &)
```

AST · строки 1246–1251

```
1248 Объявляет — using default_ops::eval_multiply_subtract;
1249 Вызывает boost::multiprecision::detail::maybe_promote_precision(this)
1250 Вызывает eval_multiply_subtract(m_backend, canonical_value(e.left().value()), canonical_value(e.middle().value()), canonical_value(e.right().value()))
```

<a id="sym-1703722"></a>

## boost::multiprecision::number::do_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1254 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_assign(const Exp & e,const detail::divide_immediates &)
```

AST · строки 1254–1259

```
1256 Объявляет — using default_ops::eval_divide;
1257 Вызывает boost::multiprecision::detail::maybe_promote_precision(this)
1258 Вызывает eval_divide(m_backend, canonical_value(e.left().value()), canonical_value(e.right().value()))
```

<a id="sym-1703723"></a>

## boost::multiprecision::number::do_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1262 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_assign(const Exp & e,const detail::negate &)
```

AST с фрагментами · строки 1262–1267

```
1264 Операция — using left_type = typename Exp::left_type;
1265 Вызывает do_assign(e.left(), typename left_type::tag_type())
1266 Вызывает m_backend.negate()
```

<a id="sym-1703724"></a>

## boost::multiprecision::number::do_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1269 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_assign(const Exp & e,const detail::plus &)
```

AST с фрагментами · строки 1269–1305

```
1271 Операция — using left_type = typename Exp::left_type ;
1272 Операция — using right_type = typename Exp::right_type;
1274 Объявляет — constexpr int const left_depth = left_type::depth;
1275 Объявляет — constexpr int const right_depth = right_type::depth;
1277 Объявляет — bool bl = contains_self(e.left());
1278 Объявляет — bool br = contains_self(e.right());
1280 Если (bl && br)
1282   Объявляет — self_type temp(e);
1283   Вызывает temp.m_backend.swap(this->m_backend)
1285 Иначе
1285   Если (bl && is_self(e.left()))
1288     Вызывает do_add(e.right(), typename right_type::tag_type())
1290   Иначе
1290     Если (br && is_self(e.right()))
1293       Вызывает do_add(e.left(), typename left_type::tag_type())
1295     Иначе
1295       Если (!br && (bl || (left_depth >= right_depth)))
1297         Вызывает do_assign(e.left(), typename left_type::tag_type())
1298         Вызывает do_add(e.right(), typename right_type::tag_type())
1300       Иначе
1302         Вызывает do_assign(e.right(), typename right_type::tag_type())
1303         Вызывает do_add(e.left(), typename left_type::tag_type())
```

<a id="sym-1703725"></a>

## boost::multiprecision::number::do_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1307 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_assign(const Exp & e,const detail::minus &)
```

AST с фрагментами · строки 1307–1345

```
1309 Операция — using left_type = typename Exp::left_type ;
1310 Операция — using right_type = typename Exp::right_type;
1312 Объявляет — constexpr int const left_depth = left_type::depth;
1313 Объявляет — constexpr int const right_depth = right_type::depth;
1315 Объявляет — bool bl = contains_self(e.left());
1316 Объявляет — bool br = contains_self(e.right());
1318 Если (bl && br)
1320   Объявляет — self_type temp(e);
1321   Вызывает temp.m_backend.swap(this->m_backend)
1323 Иначе
1323   Если (bl && is_self(e.left()))
1326     Вызывает do_subtract(e.right(), typename right_type::tag_type())
1328   Иначе
1328     Если (br && is_self(e.right()))
1331       Вызывает do_subtract(e.left(), typename left_type::tag_type())
1332       Вызывает m_backend.negate()
1334     Иначе
1334       Если (!br && (bl || (left_depth >= right_depth)))
1336         Вызывает do_assign(e.left(), typename left_type::tag_type())
1337         Вызывает do_subtract(e.right(), typename right_type::tag_type())
1339       Иначе
1341         Вызывает do_assign(e.right(), typename right_type::tag_type())
1342         Вызывает do_subtract(e.left(), typename left_type::tag_type())
1343         Вызывает m_backend.negate()
```

<a id="sym-1703726"></a>

## boost::multiprecision::number::do_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1347 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_assign(const Exp & e,const detail::multiplies &)
```

AST с фрагментами · строки 1347–1383

```
1349 Операция — using left_type = typename Exp::left_type ;
1350 Операция — using right_type = typename Exp::right_type;
1352 Объявляет — constexpr int const left_depth = left_type::depth;
1353 Объявляет — constexpr int const right_depth = right_type::depth;
1355 Объявляет — bool bl = contains_self(e.left());
1356 Объявляет — bool br = contains_self(e.right());
1358 Если (bl && br)
1360   Объявляет — self_type temp(e);
1361   Вызывает temp.m_backend.swap(this->m_backend)
1363 Иначе
1363   Если (bl && is_self(e.left()))
1366     Вызывает do_multiplies(e.right(), typename right_type::tag_type())
1368   Иначе
1368     Если (br && is_self(e.right()))
1371       Вызывает do_multiplies(e.left(), typename left_type::tag_type())
1373     Иначе
1373       Если (!br && (bl || (left_depth >= right_depth)))
1375         Вызывает do_assign(e.left(), typename left_type::tag_type())
1376         Вызывает do_multiplies(e.right(), typename right_type::tag_type())
1378       Иначе
1380         Вызывает do_assign(e.right(), typename right_type::tag_type())
1381         Вызывает do_multiplies(e.left(), typename left_type::tag_type())
```

<a id="sym-1703727"></a>

## boost::multiprecision::number::do_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1385 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_assign(const Exp & e,const detail::divides &)
```

AST с фрагментами · строки 1385–1408

```
1387 Операция — using left_type = typename Exp::left_type ;
1388 Операция — using right_type = typename Exp::right_type;
1390 Объявляет — bool bl = contains_self(e.left());
1391 Объявляет — bool br = contains_self(e.right());
1393 Если (bl && is_self(e.left()))
1396   Вызывает do_divide(e.right(), typename right_type::tag_type())
1398 Иначе
1398   Если (br)
1400     Объявляет — self_type temp(e);
1401     Вызывает temp.m_backend.swap(this->m_backend)
1403   Иначе
1405     Вызывает do_assign(e.left(), typename left_type::tag_type())
1406     Вызывает do_divide(e.right(), typename right_type::tag_type())
```

<a id="sym-1703728"></a>

## boost::multiprecision::number::do_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1410 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_assign(const Exp & e,const detail::modulus &)
```

AST с фрагментами · строки 1410–1438

```
1415 Операция — static_assert(number_category<Backend>::value == number_kind_integer, "The modulus operation is only valid for integer types");
1417 Операция — using left_type = typename Exp::left_type ;
1418 Операция — using right_type = typename Exp::right_type;
1420 Объявляет — bool bl = contains_self(e.left());
1421 Объявляет — bool br = contains_self(e.right());
1423 Если (bl && is_self(e.left()))
1426   Вызывает do_modulus(e.right(), typename right_type::tag_type())
1428 Иначе
1428   Если (br)
1430     Объявляет — self_type temp(e);
1431     Вызывает temp.m_backend.swap(this->m_backend)
1433   Иначе
1435     Вызывает do_assign(e.left(), typename left_type::tag_type())
1436     Вызывает do_modulus(e.right(), typename right_type::tag_type())
```

<a id="sym-1703729"></a>

## boost::multiprecision::number::do_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1440 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_assign(const Exp & e,const detail::modulus_immediates &)
```

AST · строки 1440–1446

```
1442 Операция — static_assert(number_category<Backend>::value == number_kind_integer, "The modulus operation is only valid for integer types");
1443 Объявляет — using default_ops::eval_modulus;
1444 Вызывает boost::multiprecision::detail::maybe_promote_precision(this)
1445 Вызывает eval_modulus(m_backend, canonical_value(e.left().value()), canonical_value(e.right().value()))
```

<a id="sym-1703730"></a>

## boost::multiprecision::number::do_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1449 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_assign(const Exp & e,const detail::bitwise_and &)
```

AST с фрагментами · строки 1449–1484

```
1454 Операция — static_assert(number_category<Backend>::value == number_kind_integer, "Bitwise operations are only valid for integer types");
1456 Операция — using left_type = typename Exp::left_type ;
1457 Операция — using right_type = typename Exp::right_type;
1459 Объявляет — constexpr int const left_depth = left_type::depth;
1460 Объявляет — constexpr int const right_depth = right_type::depth;
1462 Объявляет — bool bl = contains_self(e.left());
1463 Объявляет — bool br = contains_self(e.right());
1465 Если (bl && is_self(e.left()))
1468   Вызывает do_bitwise_and(e.right(), typename right_type::tag_type())
1470 Иначе
1470   Если (br && is_self(e.right()))
1472     Вызывает do_bitwise_and(e.left(), typename left_type::tag_type())
1474   Иначе
1474     Если (!br && (bl || (left_depth >= right_depth)))
1476       Вызывает do_assign(e.left(), typename left_type::tag_type())
1477       Вызывает do_bitwise_and(e.right(), typename right_type::tag_type())
1479     Иначе
1481       Вызывает do_assign(e.right(), typename right_type::tag_type())
1482       Вызывает do_bitwise_and(e.left(), typename left_type::tag_type())
```

<a id="sym-1703731"></a>

## boost::multiprecision::number::do_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1486 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_assign(const Exp & e,const detail::bitwise_and_immediates &)
```

AST · строки 1486–1491

```
1488 Операция — static_assert(number_category<Backend>::value == number_kind_integer, "Bitwise operations are only valid for integer types");
1489 Объявляет — using default_ops::eval_bitwise_and;
1490 Вызывает eval_bitwise_and(m_backend, canonical_value(e.left().value()), canonical_value(e.right().value()))
```

<a id="sym-1703732"></a>

## boost::multiprecision::number::do_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1494 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_assign(const Exp & e,const detail::bitwise_or &)
```

AST с фрагментами · строки 1494–1529

```
1499 Операция — static_assert(number_category<Backend>::value == number_kind_integer, "Bitwise operations are only valid for integer types");
1501 Операция — using left_type = typename Exp::left_type ;
1502 Операция — using right_type = typename Exp::right_type;
1504 Объявляет — constexpr int const left_depth = left_type::depth;
1505 Объявляет — constexpr int const right_depth = right_type::depth;
1507 Объявляет — bool bl = contains_self(e.left());
1508 Объявляет — bool br = contains_self(e.right());
1510 Если (bl && is_self(e.left()))
1513   Вызывает do_bitwise_or(e.right(), typename right_type::tag_type())
1515 Иначе
1515   Если (br && is_self(e.right()))
1517     Вызывает do_bitwise_or(e.left(), typename left_type::tag_type())
1519   Иначе
1519     Если (!br && (bl || (left_depth >= right_depth)))
1521       Вызывает do_assign(e.left(), typename left_type::tag_type())
1522       Вызывает do_bitwise_or(e.right(), typename right_type::tag_type())
1524     Иначе
1526       Вызывает do_assign(e.right(), typename right_type::tag_type())
1527       Вызывает do_bitwise_or(e.left(), typename left_type::tag_type())
```

<a id="sym-1703733"></a>

## boost::multiprecision::number::do_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1531 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_assign(const Exp & e,const detail::bitwise_or_immediates &)
```

AST · строки 1531–1536

```
1533 Операция — static_assert(number_category<Backend>::value == number_kind_integer, "Bitwise operations are only valid for integer types");
1534 Объявляет — using default_ops::eval_bitwise_or;
1535 Вызывает eval_bitwise_or(m_backend, canonical_value(e.left().value()), canonical_value(e.right().value()))
```

<a id="sym-1703734"></a>

## boost::multiprecision::number::do_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1539 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_assign(const Exp & e,const detail::bitwise_xor &)
```

AST с фрагментами · строки 1539–1574

```
1544 Операция — static_assert(number_category<Backend>::value == number_kind_integer, "Bitwise operations are only valid for integer types");
1546 Операция — using left_type = typename Exp::left_type ;
1547 Операция — using right_type = typename Exp::right_type;
1549 Объявляет — constexpr int const left_depth = left_type::depth;
1550 Объявляет — constexpr int const right_depth = right_type::depth;
1552 Объявляет — bool bl = contains_self(e.left());
1553 Объявляет — bool br = contains_self(e.right());
1555 Если (bl && is_self(e.left()))
1558   Вызывает do_bitwise_xor(e.right(), typename right_type::tag_type())
1560 Иначе
1560   Если (br && is_self(e.right()))
1562     Вызывает do_bitwise_xor(e.left(), typename left_type::tag_type())
1564   Иначе
1564     Если (!br && (bl || (left_depth >= right_depth)))
1566       Вызывает do_assign(e.left(), typename left_type::tag_type())
1567       Вызывает do_bitwise_xor(e.right(), typename right_type::tag_type())
1569     Иначе
1571       Вызывает do_assign(e.right(), typename right_type::tag_type())
1572       Вызывает do_bitwise_xor(e.left(), typename left_type::tag_type())
```

<a id="sym-1703735"></a>

## boost::multiprecision::number::do_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1576 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_assign(const Exp & e,const detail::bitwise_xor_immediates &)
```

AST · строки 1576–1581

```
1578 Операция — static_assert(number_category<Backend>::value == number_kind_integer, "Bitwise operations are only valid for integer types");
1579 Объявляет — using default_ops::eval_bitwise_xor;
1580 Вызывает eval_bitwise_xor(m_backend, canonical_value(e.left().value()), canonical_value(e.right().value()))
```

<a id="sym-1703736"></a>

## boost::multiprecision::number::do_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1583 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_assign(const Exp & e,const detail::terminal &)
```

AST · строки 1583–1589

```
1585 Если (!is_self(e))
1587   Записывает в m_backend значение canonical_value(e.value())
```

<a id="sym-1703737"></a>

## boost::multiprecision::number::do_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1591 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_assign(const Exp & e,const detail::function &)
```

AST · строки 1591–1596

```
1593 Операция — using tag_type = typename Exp::arity;
1594 Вызывает boost::multiprecision::detail::maybe_promote_precision(this)
1595 Вызывает do_assign_function(e, tag_type())
```

<a id="sym-1703738"></a>

## boost::multiprecision::number::do_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1598 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_assign(const Exp & e,const detail::shift_left &)
```

AST · строки 1598–1609

```
1601 Операция — using left_type = typename Exp::left_type ;
1602 Операция — using right_type = typename Exp::right_type ;
1603 Операция — using right_arity = typename right_type::arity;
1604 Операция — static_assert(right_arity::value == 0, "The left shift operator requires an integer value for the shift operand.");
1605 Операция — using right_value_type = typename right_type::result_type;
1606 Операция — static_assert(boost::multiprecision::detail::is_integral<right_value_type>::value, "The left shift operator requires an integer value for the shift operand.");
1607 Операция — using tag_type = typename left_type::tag_type;
1608 Вызывает do_assign_left_shift(e.left(), canonical_value(e.right().value()), tag_type())
```

<a id="sym-1703739"></a>

## boost::multiprecision::number::do_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1612 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_assign(const Exp & e,const detail::shift_right &)
```

AST · строки 1612–1623

```
1615 Операция — using left_type = typename Exp::left_type ;
1616 Операция — using right_type = typename Exp::right_type ;
1617 Операция — using right_arity = typename right_type::arity;
1618 Операция — static_assert(right_arity::value == 0, "The left shift operator requires an integer value for the shift operand.");
1619 Операция — using right_value_type = typename right_type::result_type;
1620 Операция — static_assert(boost::multiprecision::detail::is_integral<right_value_type>::value, "The left shift operator requires an integer value for the shift operand.");
1621 Операция — using tag_type = typename left_type::tag_type;
1622 Вызывает do_assign_right_shift(e.left(), canonical_value(e.right().value()), tag_type())
```

<a id="sym-1703740"></a>

## boost::multiprecision::number::do_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1626 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_assign(const Exp & e,const detail::bitwise_complement &)
```

AST · строки 1626–1632

```
1628 Операция — static_assert(number_category<Backend>::value == number_kind_integer, "The bitwise ~ operation is only valid for integer types");
1629 Объявляет — using default_ops::eval_complement;
1630 Объявляет — self_type temp(e.left());
1631 Вызывает eval_complement(m_backend, temp.backend())
```

<a id="sym-1703741"></a>

## boost::multiprecision::number::do_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1635 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_assign(const Exp & e,const detail::complement_immediates &)
```

AST · строки 1635–1640

```
1637 Операция — static_assert(number_category<Backend>::value == number_kind_integer, "The bitwise ~ operation is only valid for integer types");
1638 Объявляет — using default_ops::eval_complement;
1639 Вызывает eval_complement(m_backend, canonical_value(e.left().value()))
```

<a id="sym-1703742"></a>

## boost::multiprecision::number::do_assign_right_shift

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1643 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_assign_right_shift(const Exp & e,const Val & val,const detail::terminal &)
```

AST с фрагментами · строки 1643–1649

```
1645 Операция — static_assert(number_category<Backend>::value == number_kind_integer, "The right shift operation is only valid for integer types");
1646 Объявляет — using default_ops::eval_right_shift;
1647 Вызывает detail::check_shift_range(val, std::integral_constant<bool, (sizeof(Val) > sizeof(std::size_t))>(), std::integral_constant<bool, boost::multiprecision::detail::is_signed<Val>::value&& boost::multiprecision::detail::is_integral<Val>::value>())
1648 Вызывает eval_right_shift(m_backend, canonical_value(e.value()), static_cast<std::size_t>(val))
```

<a id="sym-1703743"></a>

## boost::multiprecision::number::do_assign_left_shift

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1652 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_assign_left_shift(const Exp & e,const Val & val,const detail::terminal &)
```

AST с фрагментами · строки 1652–1658

```
1654 Операция — static_assert(number_category<Backend>::value == number_kind_integer, "The left shift operation is only valid for integer types");
1655 Объявляет — using default_ops::eval_left_shift;
1656 Вызывает detail::check_shift_range(val, std::integral_constant<bool, (sizeof(Val) > sizeof(std::size_t))>(), std::integral_constant<bool, boost::multiprecision::detail::is_signed<Val>::value&& boost::multiprecision::detail::is_integral<Val>::value>())
1657 Вызывает eval_left_shift(m_backend, canonical_value(e.value()), static_cast<std::size_t>(val))
```

<a id="sym-1703744"></a>

## boost::multiprecision::number::do_assign_right_shift

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1661 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_assign_right_shift(const Exp & e,const Val & val,const Tag &)
```

AST с фрагментами · строки 1661–1668

```
1663 Операция — static_assert(number_category<Backend>::value == number_kind_integer, "The right shift operation is only valid for integer types");
1664 Объявляет — using default_ops::eval_right_shift;
1665 Объявляет — self_type temp(e);
1666 Вызывает detail::check_shift_range(val, std::integral_constant<bool, (sizeof(Val) > sizeof(std::size_t))>(), std::integral_constant<bool, boost::multiprecision::detail::is_signed<Val>::value&& boost::multiprecision::detail::is_integral<Val>::value>())
1667 Вызывает eval_right_shift(m_backend, temp.backend(), static_cast<std::size_t>(val))
```

<a id="sym-1703745"></a>

## boost::multiprecision::number::do_assign_left_shift

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1671 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_assign_left_shift(const Exp & e,const Val & val,const Tag &)
```

AST с фрагментами · строки 1671–1678

```
1673 Операция — static_assert(number_category<Backend>::value == number_kind_integer, "The left shift operation is only valid for integer types");
1674 Объявляет — using default_ops::eval_left_shift;
1675 Объявляет — self_type temp(e);
1676 Вызывает detail::check_shift_range(val, std::integral_constant<bool, (sizeof(Val) > sizeof(std::size_t))>(), std::integral_constant<bool, boost::multiprecision::detail::is_signed<Val>::value&& boost::multiprecision::detail::is_integral<Val>::value>())
1677 Вызывает eval_left_shift(m_backend, temp.backend(), static_cast<std::size_t>(val))
```

<a id="sym-1703746"></a>

## boost::multiprecision::number::do_assign_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1681 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_assign_function(const Exp & e,const std::integral_constant<int,1> &)
```

AST · строки 1681–1684

```
1683 Вызывает e.left().value()(&m_backend)
```

<a id="sym-1703747"></a>

## boost::multiprecision::number::do_assign_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1686 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_assign_function(const Exp & e,const std::integral_constant<int,2> &)
```

AST · строки 1686–1691

```
1688 Операция — using right_type = typename Exp::right_type ;
1689 Операция — using tag_type = typename right_type::tag_type;
1690 Вызывает do_assign_function_1(e.left().value(), e.right_ref(), tag_type())
```

<a id="sym-1703748"></a>

## boost::multiprecision::number::do_assign_function_1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1693 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_assign_function_1(const F & f,const Exp & val,const detail::terminal &)
```

AST · строки 1693–1696

```
1695 Вызывает f(m_backend, function_arg_value(val))
```

<a id="sym-1703749"></a>

## boost::multiprecision::number::do_assign_function_1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1698 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_assign_function_1(const F & f,const Exp & val,const Tag &)
```

AST · строки 1698–1702

```
1700 Объявляет — typename Exp::result_type t(val);
1701 Вызывает f(m_backend, t.backend())
```

<a id="sym-1703750"></a>

## boost::multiprecision::number::do_assign_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1704 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_assign_function(const Exp & e,const std::integral_constant<int,3> &)
```

AST · строки 1704–1711

```
1706 Операция — using middle_type = typename Exp::middle_type ;
1707 Операция — using tag_type = typename middle_type::tag_type;
1708 Операция — using end_type = typename Exp::right_type ;
1709 Операция — using end_tag = typename end_type::tag_type ;
1710 Вызывает do_assign_function_2(e.left().value(), e.middle_ref(), e.right_ref(), tag_type(), end_tag())
```

<a id="sym-1703751"></a>

## boost::multiprecision::number::do_assign_function_2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1713 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_assign_function_2(const F & f,const Exp1 & val1,const Exp2 & val2,const detail::terminal &,const detail::terminal &)
```

AST · строки 1713–1716

```
1715 Вызывает f(m_backend, function_arg_value(val1), function_arg_value(val2))
```

<a id="sym-1703752"></a>

## boost::multiprecision::number::do_assign_function_2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1718 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_assign_function_2(const F & f,const Exp1 & val1,const Exp2 & val2,const Tag1 &,const detail::terminal &)
```

AST · строки 1718–1722

```
1720 Объявляет — typename Exp1::result_type temp1(val1);
1721 Вызывает f(m_backend, std::move(temp1.backend()), function_arg_value(val2))
```

<a id="sym-1703753"></a>

## boost::multiprecision::number::do_assign_function_2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1724 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_assign_function_2(const F & f,const Exp1 & val1,const Exp2 & val2,const detail::terminal &,const Tag2 &)
```

AST · строки 1724–1728

```
1726 Объявляет — typename Exp2::result_type temp2(val2);
1727 Вызывает f(m_backend, function_arg_value(val1), std::move(temp2.backend()))
```

<a id="sym-1703754"></a>

## boost::multiprecision::number::do_assign_function_2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1730 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_assign_function_2(const F & f,const Exp1 & val1,const Exp2 & val2,const Tag1 &,const Tag2 &)
```

AST · строки 1730–1735

```
1732 Объявляет — typename Exp1::result_type temp1(val1);
1733 Объявляет — typename Exp2::result_type temp2(val2);
1734 Вызывает f(m_backend, std::move(temp1.backend()), std::move(temp2.backend()))
```

<a id="sym-1703755"></a>

## boost::multiprecision::number::do_assign_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1738 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_assign_function(const Exp & e,const std::integral_constant<int,4> &)
```

AST · строки 1738–1747

```
1740 Операция — using left_type = typename Exp::left_middle_type ;
1741 Операция — using left_tag_type = typename left_type::tag_type ;
1742 Операция — using middle_type = typename Exp::right_middle_type;
1743 Операция — using middle_tag_type = typename middle_type::tag_type ;
1744 Операция — using right_type = typename Exp::right_type ;
1745 Операция — using right_tag_type = typename right_type::tag_type ;
1746 Вызывает do_assign_function_3a(e.left().value(), e.left_middle_ref(), e.right_middle_ref(), e.right_ref(), left_tag_type(), middle_tag_type(), right_tag_type())
```

<a id="sym-1703756"></a>

## boost::multiprecision::number::do_assign_function_3a

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1750 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_assign_function_3a(const F & f,const Exp1 & val1,const Exp2 & val2,const Exp3 & val3,const detail::terminal &,const Tag2 & t2,const Tag3 & t3)
```

Передаёт управление do_assign_function_3b с аргументами f, val1, val2, val3, t2, t3. Сам вызов записан как отдельная инструкция.

AST · строки 1750–1753

```
1752 Вызывает do_assign_function_3b(f, val1, val2, val3, t2, t3)
```

<a id="sym-1703757"></a>

## boost::multiprecision::number::do_assign_function_3a

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1755 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_assign_function_3a(const F & f,const Exp1 & val1,const Exp2 & val2,const Exp3 & val3,const Tag1 &,const Tag2 & t2,const Tag3 & t3)
```

AST · строки 1755–1759

```
1757 Объявляет — typename Exp1::result_type t(val1);
1758 Вызывает do_assign_function_3b(f, std::move(t), val2, val3, t2, t3)
```

<a id="sym-1703758"></a>

## boost::multiprecision::number::do_assign_function_3b

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1761 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_assign_function_3b(const F & f,const Exp1 & val1,const Exp2 & val2,const Exp3 & val3,const detail::terminal &,const Tag3 & t3)
```

Передаёт управление do_assign_function_3c с аргументами f, val1, val2, val3, t3. Сам вызов записан как отдельная инструкция.

AST · строки 1761–1764

```
1763 Вызывает do_assign_function_3c(f, val1, val2, val3, t3)
```

<a id="sym-1703759"></a>

## boost::multiprecision::number::do_assign_function_3b

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1766 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_assign_function_3b(const F & f,const Exp1 & val1,const Exp2 & val2,const Exp3 & val3,const Tag2 &,const Tag3 & t3)
```

AST · строки 1766–1770

```
1768 Объявляет — typename Exp2::result_type t(val2);
1769 Вызывает do_assign_function_3c(f, val1, std::move(t), val3, t3)
```

<a id="sym-1703760"></a>

## boost::multiprecision::number::do_assign_function_3c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1772 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_assign_function_3c(const F & f,const Exp1 & val1,const Exp2 & val2,const Exp3 & val3,const detail::terminal &)
```

AST · строки 1772–1775

```
1774 Вызывает f(m_backend, function_arg_value(val1), function_arg_value(val2), function_arg_value(val3))
```

<a id="sym-1703761"></a>

## boost::multiprecision::number::do_assign_function_3c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1777 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_assign_function_3c(const F & f,const Exp1 & val1,const Exp2 & val2,const Exp3 & val3,const Tag3 &)
```

AST · строки 1777–1781

```
1779 Объявляет — typename Exp3::result_type t(val3);
1780 Вызывает do_assign_function_3c(f, val1, val2, std::move(t), detail::terminal())
```

<a id="sym-1703762"></a>

## boost::multiprecision::number::do_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1784 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_add(const Exp & e,const detail::terminal &)
```

AST · строки 1784–1789

```
1786 Объявляет — using default_ops::eval_add;
1787 Вызывает boost::multiprecision::detail::maybe_promote_precision(this)
1788 Вызывает eval_add(m_backend, canonical_value(e.value()))
```

<a id="sym-1703763"></a>

## boost::multiprecision::number::do_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1792 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_add(const Exp & e,const detail::negate &)
```

AST с фрагментами · строки 1792–1797

```
1794 Операция — using left_type = typename Exp::left_type;
1795 Вызывает boost::multiprecision::detail::maybe_promote_precision(this)
1796 Вызывает do_subtract(e.left(), typename left_type::tag_type())
```

<a id="sym-1703764"></a>

## boost::multiprecision::number::do_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1800 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_add(const Exp & e,const detail::plus &)
```

AST с фрагментами · строки 1800–1806

```
1802 Операция — using left_type = typename Exp::left_type ;
1803 Операция — using right_type = typename Exp::right_type;
1804 Вызывает do_add(e.left(), typename left_type::tag_type())
1805 Вызывает do_add(e.right(), typename right_type::tag_type())
```

<a id="sym-1703765"></a>

## boost::multiprecision::number::do_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1809 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_add(const Exp & e,const detail::minus &)
```

AST с фрагментами · строки 1809–1815

```
1811 Операция — using left_type = typename Exp::left_type ;
1812 Операция — using right_type = typename Exp::right_type;
1813 Вызывает do_add(e.left(), typename left_type::tag_type())
1814 Вызывает do_subtract(e.right(), typename right_type::tag_type())
```

<a id="sym-1703766"></a>

## boost::multiprecision::number::do_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1818 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_add(const Exp & e,const unknown &)
```

AST · строки 1818–1822

```
1820 Объявляет — self_type temp(e);
1821 Вызывает do_add(detail::expression<detail::terminal, self_type>(temp), detail::terminal())
```

<a id="sym-1703767"></a>

## boost::multiprecision::number::do_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1825 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_add(const Exp & e,const detail::add_immediates &)
```

AST · строки 1825–1831

```
1827 Объявляет — using default_ops::eval_add;
1828 Вызывает boost::multiprecision::detail::maybe_promote_precision(this)
1829 Вызывает eval_add(m_backend, canonical_value(e.left().value()))
1830 Вызывает eval_add(m_backend, canonical_value(e.right().value()))
```

<a id="sym-1703768"></a>

## boost::multiprecision::number::do_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1833 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_add(const Exp & e,const detail::subtract_immediates &)
```

AST · строки 1833–1840

```
1835 Объявляет — using default_ops::eval_add;
1836 Объявляет — using default_ops::eval_subtract;
1837 Вызывает boost::multiprecision::detail::maybe_promote_precision(this)
1838 Вызывает eval_add(m_backend, canonical_value(e.left().value()))
1839 Вызывает eval_subtract(m_backend, canonical_value(e.right().value()))
```

<a id="sym-1703769"></a>

## boost::multiprecision::number::do_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1842 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_subtract(const Exp & e,const detail::terminal &)
```

AST · строки 1842–1847

```
1844 Объявляет — using default_ops::eval_subtract;
1845 Вызывает boost::multiprecision::detail::maybe_promote_precision(this)
1846 Вызывает eval_subtract(m_backend, canonical_value(e.value()))
```

<a id="sym-1703770"></a>

## boost::multiprecision::number::do_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1850 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_subtract(const Exp & e,const detail::negate &)
```

AST с фрагментами · строки 1850–1854

```
1852 Операция — using left_type = typename Exp::left_type;
1853 Вызывает do_add(e.left(), typename left_type::tag_type())
```

<a id="sym-1703771"></a>

## boost::multiprecision::number::do_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1857 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_subtract(const Exp & e,const detail::plus &)
```

AST с фрагментами · строки 1857–1863

```
1859 Операция — using left_type = typename Exp::left_type ;
1860 Операция — using right_type = typename Exp::right_type;
1861 Вызывает do_subtract(e.left(), typename left_type::tag_type())
1862 Вызывает do_subtract(e.right(), typename right_type::tag_type())
```

<a id="sym-1703772"></a>

## boost::multiprecision::number::do_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1866 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_subtract(const Exp & e,const detail::minus &)
```

AST с фрагментами · строки 1866–1872

```
1868 Операция — using left_type = typename Exp::left_type ;
1869 Операция — using right_type = typename Exp::right_type;
1870 Вызывает do_subtract(e.left(), typename left_type::tag_type())
1871 Вызывает do_add(e.right(), typename right_type::tag_type())
```

<a id="sym-1703773"></a>

## boost::multiprecision::number::do_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1874 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_subtract(const Exp & e,const detail::add_immediates &)
```

AST · строки 1874–1880

```
1876 Объявляет — using default_ops::eval_subtract;
1877 Вызывает boost::multiprecision::detail::maybe_promote_precision(this)
1878 Вызывает eval_subtract(m_backend, canonical_value(e.left().value()))
1879 Вызывает eval_subtract(m_backend, canonical_value(e.right().value()))
```

<a id="sym-1703774"></a>

## boost::multiprecision::number::do_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1882 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_subtract(const Exp & e,const detail::subtract_immediates &)
```

AST · строки 1882–1888

```
1884 Объявляет — using default_ops::eval_add;
1885 Объявляет — using default_ops::eval_subtract;
1886 Вызывает eval_subtract(m_backend, canonical_value(e.left().value()))
1887 Вызывает eval_add(m_backend, canonical_value(e.right().value()))
```

<a id="sym-1703775"></a>

## boost::multiprecision::number::do_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1890 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_subtract(const Exp & e,const unknown &)
```

AST · строки 1890–1894

```
1892 Объявляет — self_type temp(e);
1893 Вызывает do_subtract(detail::expression<detail::terminal, self_type>(temp), detail::terminal())
```

<a id="sym-1703776"></a>

## boost::multiprecision::number::do_multiplies

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1897 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_multiplies(const Exp & e,const detail::terminal &)
```

AST · строки 1897–1902

```
1899 Объявляет — using default_ops::eval_multiply;
1900 Вызывает boost::multiprecision::detail::maybe_promote_precision(this)
1901 Вызывает eval_multiply(m_backend, canonical_value(e.value()))
```

<a id="sym-1703777"></a>

## boost::multiprecision::number::do_multiplies

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1905 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_multiplies(const Exp & e,const detail::negate &)
```

AST с фрагментами · строки 1905–1910

```
1907 Операция — using left_type = typename Exp::left_type;
1908 Вызывает do_multiplies(e.left(), typename left_type::tag_type())
1909 Вызывает m_backend.negate()
```

<a id="sym-1703778"></a>

## boost::multiprecision::number::do_multiplies

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1913 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_multiplies(const Exp & e,const detail::multiplies &)
```

AST с фрагментами · строки 1913–1919

```
1915 Операция — using left_type = typename Exp::left_type ;
1916 Операция — using right_type = typename Exp::right_type;
1917 Вызывает do_multiplies(e.left(), typename left_type::tag_type())
1918 Вызывает do_multiplies(e.right(), typename right_type::tag_type())
```

<a id="sym-1703779"></a>

## boost::multiprecision::number::do_multiplies

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1926 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!(boost::multiprecision::number_category<self_type>::value==boost::multiprecision::number_kind_integer||sizeof (Exp)==1)>::type boost::multiprecision::number::do_multiplies(const Exp & e,const detail::divides &)
```

AST с фрагментами · строки 1926–1932

```
1928 Операция — using left_type = typename Exp::left_type ;
1929 Операция — using right_type = typename Exp::right_type;
1930 Вызывает do_multiplies(e.left(), typename left_type::tag_type())
1931 Вызывает do_divide(e.right(), typename right_type::tag_type())
```

<a id="sym-1703780"></a>

## boost::multiprecision::number::do_multiplies

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1935 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_multiplies(const Exp & e,const detail::multiply_immediates &)
```

AST · строки 1935–1941

```
1937 Объявляет — using default_ops::eval_multiply;
1938 Вызывает boost::multiprecision::detail::maybe_promote_precision(this)
1939 Вызывает eval_multiply(m_backend, canonical_value(e.left().value()))
1940 Вызывает eval_multiply(m_backend, canonical_value(e.right().value()))
```

<a id="sym-1703781"></a>

## boost::multiprecision::number::do_multiplies

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1948 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!(boost::multiprecision::number_category<self_type>::value==boost::multiprecision::number_kind_integer||sizeof (Exp)==1)>::type boost::multiprecision::number::do_multiplies(const Exp & e,const detail::divide_immediates &)
```

AST · строки 1948–1955

```
1950 Объявляет — using default_ops::eval_divide;
1951 Объявляет — using default_ops::eval_multiply;
1952 Вызывает boost::multiprecision::detail::maybe_promote_precision(this)
1953 Вызывает eval_multiply(m_backend, canonical_value(e.left().value()))
1954 Вызывает eval_divide(m_backend, canonical_value(e.right().value()))
```

<a id="sym-1703782"></a>

## boost::multiprecision::number::do_multiplies

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1957 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_multiplies(const Exp & e,const unknown &)
```

AST · строки 1957–1963

```
1959 Объявляет — using default_ops::eval_multiply;
1960 Вызывает boost::multiprecision::detail::maybe_promote_precision(this)
1961 Объявляет — self_type temp(e);
1962 Вызывает eval_multiply(m_backend, temp.m_backend)
```

<a id="sym-1703783"></a>

## boost::multiprecision::number::do_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1966 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_divide(const Exp & e,const detail::terminal &)
```

AST · строки 1966–1971

```
1968 Объявляет — using default_ops::eval_divide;
1969 Вызывает boost::multiprecision::detail::maybe_promote_precision(this)
1970 Вызывает eval_divide(m_backend, canonical_value(e.value()))
```

<a id="sym-1703784"></a>

## boost::multiprecision::number::do_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1974 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_divide(const Exp & e,const detail::negate &)
```

AST с фрагментами · строки 1974–1979

```
1976 Операция — using left_type = typename Exp::left_type;
1977 Вызывает do_divide(e.left(), typename left_type::tag_type())
1978 Вызывает m_backend.negate()
```

<a id="sym-1703785"></a>

## boost::multiprecision::number::do_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1986 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!(boost::multiprecision::number_category<self_type>::value==boost::multiprecision::number_kind_integer||sizeof (Exp)==1)>::type boost::multiprecision::number::do_divide(const Exp & e,const detail::multiplies &)
```

AST с фрагментами · строки 1986–1992

```
1988 Операция — using left_type = typename Exp::left_type ;
1989 Операция — using right_type = typename Exp::right_type;
1990 Вызывает do_divide(e.left(), typename left_type::tag_type())
1991 Вызывает do_divide(e.right(), typename right_type::tag_type())
```

<a id="sym-1703786"></a>

## boost::multiprecision::number::do_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 1999 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!(boost::multiprecision::number_category<self_type>::value==boost::multiprecision::number_kind_integer||sizeof (Exp)==1)>::type boost::multiprecision::number::do_divide(const Exp & e,const detail::divides &)
```

AST с фрагментами · строки 1999–2005

```
2001 Операция — using left_type = typename Exp::left_type ;
2002 Операция — using right_type = typename Exp::right_type;
2003 Вызывает do_divide(e.left(), typename left_type::tag_type())
2004 Вызывает do_multiplies(e.right(), typename right_type::tag_type())
```

<a id="sym-1703787"></a>

## boost::multiprecision::number::do_divides

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 2012 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!(boost::multiprecision::number_category<self_type>::value==boost::multiprecision::number_kind_integer||sizeof (Exp)==1)>::type boost::multiprecision::number::do_divides(const Exp & e,const detail::multiply_immediates &)
```

AST · строки 2012–2018

```
2014 Объявляет — using default_ops::eval_divide;
2015 Вызывает boost::multiprecision::detail::maybe_promote_precision(this)
2016 Вызывает eval_divide(m_backend, canonical_value(e.left().value()))
2017 Вызывает eval_divide(m_backend, canonical_value(e.right().value()))
```

<a id="sym-1703788"></a>

## boost::multiprecision::number::do_divides

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 2025 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!(boost::multiprecision::number_category<self_type>::value==boost::multiprecision::number_kind_integer||sizeof (Exp)==1)>::type boost::multiprecision::number::do_divides(const Exp & e,const detail::divide_immediates &)
```

AST · строки 2025–2032

```
2027 Объявляет — using default_ops::eval_divide;
2028 Объявляет — using default_ops::eval_multiply;
2029 Вызывает boost::multiprecision::detail::maybe_promote_precision(this)
2030 Вызывает eval_divide(m_backend, canonical_value(e.left().value()))
2031 Вызывает mutiply(m_backend, canonical_value(e.right().value()))
```

<a id="sym-1703789"></a>

## boost::multiprecision::number::do_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 2035 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_divide(const Exp & e,const unknown &)
```

AST · строки 2035–2041

```
2037 Объявляет — using default_ops::eval_multiply;
2038 Вызывает boost::multiprecision::detail::maybe_promote_precision(this)
2039 Объявляет — self_type temp(e);
2040 Вызывает eval_divide(m_backend, temp.m_backend)
```

<a id="sym-1703790"></a>

## boost::multiprecision::number::do_modulus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 2044 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_modulus(const Exp & e,const detail::terminal &)
```

AST · строки 2044–2050

```
2046 Операция — static_assert(number_category<Backend>::value == number_kind_integer, "The modulus operation is only valid for integer types");
2047 Объявляет — using default_ops::eval_modulus;
2048 Вызывает boost::multiprecision::detail::maybe_promote_precision(this)
2049 Вызывает eval_modulus(m_backend, canonical_value(e.value()))
```

<a id="sym-1703791"></a>

## boost::multiprecision::number::do_modulus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 2053 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_modulus(const Exp & e,const Unknown &)
```

AST · строки 2053–2060

```
2055 Операция — static_assert(number_category<Backend>::value == number_kind_integer, "The modulus operation is only valid for integer types");
2056 Объявляет — using default_ops::eval_modulus;
2057 Вызывает boost::multiprecision::detail::maybe_promote_precision(this)
2058 Объявляет — self_type temp(e);
2059 Вызывает eval_modulus(m_backend, canonical_value(temp))
```

<a id="sym-1703792"></a>

## boost::multiprecision::number::do_bitwise_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 2063 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_bitwise_and(const Exp & e,const detail::terminal &)
```

AST · строки 2063–2068

```
2065 Операция — static_assert(number_category<Backend>::value == number_kind_integer, "The bitwise & operation is only valid for integer types");
2066 Объявляет — using default_ops::eval_bitwise_and;
2067 Вызывает eval_bitwise_and(m_backend, canonical_value(e.value()))
```

<a id="sym-1703793"></a>

## boost::multiprecision::number::do_bitwise_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 2070 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_bitwise_and(const Exp & e,const detail::bitwise_and &)
```

AST с фрагментами · строки 2070–2077

```
2072 Операция — static_assert(number_category<Backend>::value == number_kind_integer, "The bitwise & operation is only valid for integer types");
2073 Операция — using left_type = typename Exp::left_type ;
2074 Операция — using right_type = typename Exp::right_type;
2075 Вызывает do_bitwise_and(e.left(), typename left_type::tag_type())
2076 Вызывает do_bitwise_and(e.right(), typename right_type::tag_type())
```

<a id="sym-1703794"></a>

## boost::multiprecision::number::do_bitwise_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 2079 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_bitwise_and(const Exp & e,const unknown &)
```

AST · строки 2079–2085

```
2081 Операция — static_assert(number_category<Backend>::value == number_kind_integer, "The bitwise & operation is only valid for integer types");
2082 Объявляет — using default_ops::eval_bitwise_and;
2083 Объявляет — self_type temp(e);
2084 Вызывает eval_bitwise_and(m_backend, temp.m_backend)
```

<a id="sym-1703795"></a>

## boost::multiprecision::number::do_bitwise_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 2088 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_bitwise_or(const Exp & e,const detail::terminal &)
```

AST · строки 2088–2093

```
2090 Операция — static_assert(number_category<Backend>::value == number_kind_integer, "The bitwise | operation is only valid for integer types");
2091 Объявляет — using default_ops::eval_bitwise_or;
2092 Вызывает eval_bitwise_or(m_backend, canonical_value(e.value()))
```

<a id="sym-1703796"></a>

## boost::multiprecision::number::do_bitwise_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 2095 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_bitwise_or(const Exp & e,const detail::bitwise_or &)
```

AST с фрагментами · строки 2095–2102

```
2097 Операция — static_assert(number_category<Backend>::value == number_kind_integer, "The bitwise | operation is only valid for integer types");
2098 Операция — using left_type = typename Exp::left_type ;
2099 Операция — using right_type = typename Exp::right_type;
2100 Вызывает do_bitwise_or(e.left(), typename left_type::tag_type())
2101 Вызывает do_bitwise_or(e.right(), typename right_type::tag_type())
```

<a id="sym-1703797"></a>

## boost::multiprecision::number::do_bitwise_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 2104 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_bitwise_or(const Exp & e,const unknown &)
```

AST · строки 2104–2110

```
2106 Операция — static_assert(number_category<Backend>::value == number_kind_integer, "The bitwise | operation is only valid for integer types");
2107 Объявляет — using default_ops::eval_bitwise_or;
2108 Объявляет — self_type temp(e);
2109 Вызывает eval_bitwise_or(m_backend, temp.m_backend)
```

<a id="sym-1703798"></a>

## boost::multiprecision::number::do_bitwise_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 2113 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_bitwise_xor(const Exp & e,const detail::terminal &)
```

AST · строки 2113–2118

```
2115 Операция — static_assert(number_category<Backend>::value == number_kind_integer, "The bitwise ^ operation is only valid for integer types");
2116 Объявляет — using default_ops::eval_bitwise_xor;
2117 Вызывает eval_bitwise_xor(m_backend, canonical_value(e.value()))
```

<a id="sym-1703799"></a>

## boost::multiprecision::number::do_bitwise_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 2120 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_bitwise_xor(const Exp & e,const detail::bitwise_xor &)
```

AST с фрагментами · строки 2120–2127

```
2122 Операция — static_assert(number_category<Backend>::value == number_kind_integer, "The bitwise ^ operation is only valid for integer types");
2123 Операция — using left_type = typename Exp::left_type ;
2124 Операция — using right_type = typename Exp::right_type;
2125 Вызывает do_bitwise_xor(e.left(), typename left_type::tag_type())
2126 Вызывает do_bitwise_xor(e.right(), typename right_type::tag_type())
```

<a id="sym-1703800"></a>

## boost::multiprecision::number::do_bitwise_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 2129 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::number::do_bitwise_xor(const Exp & e,const unknown &)
```

AST · строки 2129–2135

```
2131 Операция — static_assert(number_category<Backend>::value == number_kind_integer, "The bitwise ^ operation is only valid for integer types");
2132 Объявляет — using default_ops::eval_bitwise_xor;
2133 Объявляет — self_type temp(e);
2134 Вызывает eval_bitwise_xor(m_backend, temp.m_backend)
```

<a id="sym-1703801"></a>

## boost::multiprecision::number::contains_self

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 2139 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR bool boost::multiprecision::number::contains_self(const Exp & e) const
```

AST с фрагментами · строки 2139–2142

```
2141 Возвращает contains_self(e, typename Exp::arity())
```

<a id="sym-1703802"></a>

## boost::multiprecision::number::contains_self

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 2144 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR bool boost::multiprecision::number::contains_self(const Exp & e,std::integral_constant<int,0> const &) const
```

AST · строки 2144–2147

```
2146 Возвращает is_realy_self(e.value())
```

<a id="sym-1703803"></a>

## boost::multiprecision::number::contains_self

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 2149 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR bool boost::multiprecision::number::contains_self(const Exp & e,std::integral_constant<int,1> const &) const
```

AST с фрагментами · строки 2149–2153

```
2151 Операция — using child_type = typename Exp::left_type;
2152 Возвращает contains_self(e.left(), typename child_type::arity())
```

<a id="sym-1703804"></a>

## boost::multiprecision::number::contains_self

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 2155 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR bool boost::multiprecision::number::contains_self(const Exp & e,std::integral_constant<int,2> const &) const
```

AST с фрагментами · строки 2155–2160

```
2157 Операция — using child0_type = typename Exp::left_type ;
2158 Операция — using child1_type = typename Exp::right_type;
2159 Возвращает contains_self(e.left(), typename child0_type::arity()) || contains_self(e.right(), typename child1_type::arity())
```

<a id="sym-1703805"></a>

## boost::multiprecision::number::contains_self

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 2162 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR bool boost::multiprecision::number::contains_self(const Exp & e,std::integral_constant<int,3> const &) const
```

AST с фрагментами · строки 2162–2168

```
2164 Операция — using child0_type = typename Exp::left_type ;
2165 Операция — using child1_type = typename Exp::middle_type;
2166 Операция — using child2_type = typename Exp::right_type ;
2167 Возвращает contains_self(e.left(), typename child0_type::arity()) || contains_self(e.middle(), typename child1_type::arity()) || contains_self(e.right(), typename child2_type::arity())
```

<a id="sym-1703806"></a>

## boost::multiprecision::number::contains_self

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 2170 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR bool boost::multiprecision::number::contains_self(const Exp & e,std::integral_constant<int,4> const &) const
```

AST с фрагментами · строки 2170–2177

```
2172 Операция — using child0_type = typename Exp::left_type;
2173 Операция — using child1_type = typename Exp::left_middle_type;
2174 Операция — using child2_type = typename Exp::right_middle_type;
2175 Операция — using child3_type = typename Exp::right_type;
2176 Возвращает contains_self(e.left(), typename child0_type::arity()) || contains_self(e.left_middle(), typename child1_type::arity()) || contains_self(e.right_middle(), typename child2_type::arity()) || contains_self(e.right(), typename child3_type::arity())
```

<a id="sym-1703807"></a>

## boost::multiprecision::number::is_self

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 2181 · function

```
BOOST_MP_FORCEINLINE bool boost::multiprecision::number::is_self(const Exp & e) const
```

AST с фрагментами · строки 2181–2184

```
2183 Возвращает is_self(e, typename Exp::arity())
```

<a id="sym-1703808"></a>

## boost::multiprecision::number::is_self

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 2186 · function

```
BOOST_MP_FORCEINLINE bool boost::multiprecision::number::is_self(const Exp & e,std::integral_constant<int,0> const &) const
```

AST · строки 2186–2189

```
2188 Возвращает is_realy_self(e.value())
```

<a id="sym-1703809"></a>

## boost::multiprecision::number::is_self

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 2191 · function

```
BOOST_MP_FORCEINLINE bool boost::multiprecision::number::is_self(const Exp &,std::integral_constant<int,v> const &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2191–2194

```
2193 Возвращает false
```

<a id="sym-1703810"></a>

## boost::multiprecision::number::is_realy_self

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 2197 · function

```
BOOST_MP_FORCEINLINE bool boost::multiprecision::number::is_realy_self(const Val &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2197–2197

```
2197 Возвращает false
```

<a id="sym-1703811"></a>

## boost::multiprecision::number::is_realy_self

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 2198 · function

```
BOOST_MP_FORCEINLINE bool boost::multiprecision::number::is_realy_self(const self_type & v) const
```

AST · строки 2198–2198

```
2198 Возвращает &v == this
```

<a id="sym-1703812"></a>

## boost::multiprecision::number::function_arg_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 2200 · function

```
BOOST_MP_FORCEINLINE const Backend & boost::multiprecision::number::function_arg_value(const self_type & v)
```

Возвращает результат v.backend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2200–2200

```
2200 Возвращает v.backend()
```

<a id="sym-1703813"></a>

## boost::multiprecision::number::function_arg_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 2202 · function

```
BOOST_MP_FORCEINLINE const Other & boost::multiprecision::number::function_arg_value(const number<Other,ET2> & v)
```

Возвращает результат v.backend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2202–2202

```
2202 Возвращает v.backend()
```

<a id="sym-1703814"></a>

## boost::multiprecision::number::function_arg_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 2204 · function

```
BOOST_MP_FORCEINLINE const V & boost::multiprecision::number::function_arg_value(const V & v)
```

Границы Ctags · строки 2204–2204

```
2204 Возвращает v
```

<a id="sym-1703815"></a>

## boost::multiprecision::number::function_arg_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 2206 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR const A1 & boost::multiprecision::number::function_arg_value(const detail::expression<detail::terminal,A1,A2,A3,A4> & exp)
```

Возвращает результат exp.value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2206–2206

```
2206 Возвращает exp.value()
```

<a id="sym-1703816"></a>

## boost::multiprecision::number::function_arg_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 2208 · function

```
BOOST_MP_FORCEINLINE const Backend & boost::multiprecision::number::function_arg_value(const detail::expression<detail::terminal,number<Backend>,A2,A3,A4> & exp)
```

Границы Ctags · строки 2208–2208

```
2208 Возвращает exp.value().backend()
```

<a id="sym-1703817"></a>

## boost::multiprecision::number::canonical_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 2216 · function

```
BOOST_MP_FORCEINLINE const Backend & boost::multiprecision::number::canonical_value(const self_type & v)
```

Границы Ctags · строки 2216–2216

```
2216 Возвращает v.m_backend
```

<a id="sym-1703818"></a>

## boost::multiprecision::number::canonical_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 2218 · function

```
BOOST_MP_FORCEINLINE const B2 & boost::multiprecision::number::canonical_value(const number<B2,ET> & v)
```

Возвращает результат v.backend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2218–2218

```
2218 Возвращает v.backend()
```

<a id="sym-1703819"></a>

## boost::multiprecision::number::canonical_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 2220 · function

```
BOOST_MP_FORCEINLINE B2 && boost::multiprecision::number::canonical_value(number<B2,ET> && v)
```

Границы Ctags · строки 2220–2220

```
2220 Возвращает static_cast<number<B2, ET>&&>(v).backend()
```

<a id="sym-1703820"></a>

## boost::multiprecision::number::canonical_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 2223 · function

```
boost::multiprecision::number::canonical_value(const V & v)
```

AST · строки 2223–2223

```
2223 Возвращает static_cast<typename detail::canonical<V, Backend>::type>(v)
```

<a id="sym-1703821"></a>

## boost::multiprecision::number::canonical_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 2226 · function

```
boost::multiprecision::number::canonical_value(const V & v)
```

AST · строки 2226–2226

```
2226 Возвращает v
```

<a id="sym-1703822"></a>

## boost::multiprecision::number::canonical_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 2227 · function

```
BOOST_MP_FORCEINLINE typename detail::canonical<std::string,Backend>::type boost::multiprecision::number::canonical_value(const std::string & v)
```

Возвращает результат v.c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2227–2227

```
2227 Возвращает v.c_str()
```

<a id="sym-1703823"></a>

## boost::multiprecision::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 2231 · function

```
std::ostream & boost::multiprecision::operator <<(std::ostream & os,const number<Backend,ExpressionTemplates> & r)
```

Границы Ctags · строки 2231–2245

```
2233 Объявляет — std::streamsize d = os.precision();
2234 Объявляет — std::string s = r.str(d, os.flags());
2235 Объявляет — std::streamsize ss = os.width();
2236 Если (ss > static_cast<std::streamsize>(s.size()))
2238   Объявляет — char fill = os.fill();
2239   Если ((os.flags() & std::ios_base::left) == std::ios_base::left)
2240     Вызывает s.append(static_cast<std::string::size_type>(ss - static_cast<std::streamsize>(s.size())), fill)
2241   Иначе
2242     Вызывает s.insert(static_cast<std::string::size_type>(0), static_cast<std::string::size_type>(ss - static_cast<std::streamsize>(s.size())), fill)
2244 Возвращает os << s
```

<a id="sym-1703824"></a>

## boost::multiprecision::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 2248 · function

```
std::string boost::multiprecision::to_string(const number<Backend,ExpressionTemplates> & val)
```

Возвращает результат val.str с аргументами 6, std::ios_base::fixed|std::ios_base::showpoint. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2248–2251

```
2250 Возвращает val.str(6, std::ios_base::fixed|std::ios_base::showpoint)
```

<a id="sym-1703825"></a>

## boost::multiprecision::detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 2256 · function

```
std::ostream & boost::multiprecision::detail::operator <<(std::ostream & os,const expression<tag,A1,A2,A3,A4> & r)
```

Границы Ctags · строки 2256–2261

```
2258 Операция — using value_type = typename expression<tag, A1, A2, A3, A4>::result_type;
2259 Объявляет — value_type temp(r);
2260 Возвращает os << temp
```

<a id="sym-1703826"></a>

## boost::multiprecision::detail::read_string_while

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 2271 · function

```
std::string boost::multiprecision::detail::read_string_while(std::istream & is,std::string const & permitted_chars)
```

AST · строки 2271–2303

```
2273 Объявляет — std::ios_base::iostate state = std::ios_base::goodbit;
2274 Объявляет — const std::istream::sentry sentry_check(is);
2275 Объявляет — std::string result;
2277 Если (sentry_check)
2279   Объявляет — int c = is.rdbuf()->sgetc();
2281   Цикл — for (;; c = is.rdbuf()->snextc())
2282     Если (std::istream::traits_type::eq_int_type(std::istream::traits_type::eof(), c))
2284       Обновляет state операцией |= с std::ios_base::eofbit
2285       Выходит из ближайшего цикла или switch — break;
2287     Иначе
2287       Если (permitted_chars.find_first_of(std::istream::traits_type::to_char_type(c)) == std::string::npos)
2291         Выходит из ближайшего цикла или switch — break;
2293       Иначе
2295         Вызывает result.append(1, std::istream::traits_type::to_char_type(c))
2299 Если (!result.size())
2300   Обновляет state операцией |= с std::ios_base::failbit
2301 Вызывает is.setstate(state)
2302 Возвращает result
```

<a id="sym-1703827"></a>

## boost::multiprecision::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 2308 · function

```
std::istream & boost::multiprecision::operator >>(std::istream & is,number<Backend,ExpressionTemplates> & r)
```

Границы Ctags с фрагментами · строки 2308–2355

```
2310 Объявляет — bool hex_format = (is.flags() & std::ios_base::hex) == std::ios_base::hex;
2311 Объявляет — bool oct_format = (is.flags() & std::ios_base::oct) == std::ios_base::oct;
2312 Объявляет — std::string s;
2313 Выбор ветви — switch (boost::multiprecision::number_category<number<Backend, ExpressionTemplates> >::value)
2315   Ветка boost::multiprecision::number_kind_integer
2316     Если (oct_format)
2317       Записывает в s значение detail::read_string_while(is, "+-01234567")
2318     Иначе
2318       Если (hex_format)
2319         Записывает в s значение detail::read_string_while(is, "+-xXabcdefABCDEF0123456789")
2320       Иначе
2321         Записывает в s значение detail::read_string_while(is, "+-0123456789")
2322     Выходит из ближайшего цикла или switch — break;
2323   Ветка boost::multiprecision::number_kind_rational
2324     Если (oct_format)
2325       Записывает в s значение detail::read_string_while(is, "+-01234567/")
2326     Иначе
2326       Если (hex_format)
2327         Записывает в s значение detail::read_string_while(is, "+-xXabcdefABCDEF0123456789/")
2328       Иначе
2329         Записывает в s значение detail::read_string_while(is, "+-0123456789/")
2330     Выходит из ближайшего цикла или switch — break;
2331   Ветка boost::multiprecision::number_kind_floating_point
2332     Обновляет BOOST_IF_CONSTEXPR(std::is_same<number<Backend, ExpressionTemplates>, typename number<Backend, ExpressionTemplates>::value_type>::value) операцией s = с detail::read_string_while(is, "+-eE.0123456789infINFnanNANinfinityINFINITY")
2334   Объявляет — else // Interval: s = detail::read_string_while(is, "+-eE.0123456789infINFnanNANinfinityINFINITY{,}");
2337   Выходит из ближайшего цикла или switch — break;
2338   Ветка boost::multiprecision::number_kind_complex
2339     Записывает в s значение detail::read_string_while(is, "+-eE.0123456789infINFnanNANinfinityINFINITY,()")
2340     Выходит из ближайшего цикла или switch — break;
2341   Ветка default
2342     Операция — is >> s
2344 Если (s.size())
2346   Если (hex_format && (number_category<Backend>::value == number_kind_integer) && ((s[0] != '0') || (s[1] != 'x')))
2347     Вызывает s.insert(s.find_first_not_of("+-"), "0x")
2348   Если (oct_format && (number_category<Backend>::value == number_kind_integer) && (s[0] != '0'))
2349     Вызывает s.insert(s.find_first_not_of("+-"), "0")
2350   Вызывает r.assign(s)
2352 Иначе
2352   Если (!is.fail())
2353     Вызывает is.setstate(std::istream::failbit)
2354 Возвращает is
```

<a id="sym-1703828"></a>

## boost::multiprecision::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 2358 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::swap(number<Backend,ExpressionTemplates> & a,number<Backend,ExpressionTemplates> & b)
```

Передаёт управление a.swap с аргументами b. Сам вызов записан как отдельная инструкция.

AST · строки 2358–2362

```
2361 Вызывает a.swap(b)
```

<a id="sym-1703829"></a>

## boost::multiprecision::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 2367 · function

```
BOOST_MP_CXX14_CONSTEXPR std::size_t boost::multiprecision::hash_value(const number<Backend,ExpressionTemplates> & val)
```

Границы Ctags · строки 2367–2370

```
2369 Возвращает hash_value(val.backend())
```

<a id="sym-1703830"></a>

## boost::multiprecision::detail::istream_peek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 2374 · function

```
BOOST_MP_FORCEINLINE bool boost::multiprecision::detail::istream_peek(std::istream & is,char & c,bool have_hex)
```

AST · строки 2374–2379

```
2376 Объявляет — int i = is.peek();
2377 Записывает в c значение static_cast<char>(i)
2378 Возвращает (EOF != i) && (c == 'x' || c == 'X' || c == '-' || c == '+' || (c >= '0' && c <= '9') || (have_hex && (c >= 'a' && c <= 'f')) || (have_hex && (c >= 'A' && c <= 'F')))
```

<a id="sym-1703831"></a>

## boost::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 2389 · function

```
std::istream & boost::operator >>(std::istream & is,rational<multiprecision::number<Backend,ExpressionTemplates>> & r)
```

Границы Ctags · строки 2389–2431

```
2391 Объявляет — std::string s1;
2392 Объявляет — multiprecision::number<Backend, ExpressionTemplates> v1, v2;
2393 Объявляет — char c;
2394 Объявляет — bool have_hex = false;
2395 Объявляет — bool hex_format = (is.flags() & std::ios_base::hex) == std::ios_base::hex;
2396 Объявляет — bool oct_format = (is.flags() & std::ios_base::oct) == std::ios_base::oct;
2398 Цикл с условием — while (multiprecision::detail::istream_peek(is, c, have_hex))
2400   Если (c == 'x' || c == 'X')
2401     Записывает в have_hex значение true
2402   Вызывает s1.append(1, c)
2403   Вызывает is.get()
2405 Если (hex_format && ((s1[0] != '0') || (s1[1] != 'x')))
2406   Вызывает s1.insert(static_cast<std::string::size_type>(0), "0x")
2407 Если (oct_format && (s1[0] != '0'))
2408   Вызывает s1.insert(static_cast<std::string::size_type>(0), "0")
2409 Вызывает v1.assign(s1)
2410 Вызывает s1.erase()
2411 Если (c == '/')
2413   Вызывает is.get()
2414   Цикл с условием — while (multiprecision::detail::istream_peek(is, c, have_hex))
2416     Если (c == 'x' || c == 'X')
2417       Записывает в have_hex значение true
2418     Вызывает s1.append(1, c)
2419     Вызывает is.get()
2421   Если (hex_format && ((s1[0] != '0') || (s1[1] != 'x')))
2422     Вызывает s1.insert(static_cast<std::string::size_type>(0), "0x")
2423   Если (oct_format && (s1[0] != '0'))
2424     Вызывает s1.insert(static_cast<std::string::size_type>(0), "0")
2425   Вызывает v2.assign(s1)
2427 Иначе
2428   Записывает в v2 значение 1
2429 Вызывает r.assign(v1, v2)
2430 Возвращает is
```

<a id="sym-1703832"></a>

## boost::numerator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 2434 · function

```
BOOST_MP_CXX14_CONSTEXPR multiprecision::number<T,ExpressionTemplates> boost::numerator(const rational<multiprecision::number<T,ExpressionTemplates>> & a)
```

Возвращает результат a.numerator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2434–2437

```
2436 Возвращает a.numerator()
```

<a id="sym-1703833"></a>

## boost::denominator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 2440 · function

```
BOOST_MP_CXX14_CONSTEXPR multiprecision::number<T,ExpressionTemplates> boost::denominator(const rational<multiprecision::number<T,ExpressionTemplates>> & a)
```

Возвращает результат a.denominator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2440–2443

```
2442 Возвращает a.denominator()
```

<a id="sym-1703834"></a>

## boost::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 2446 · function

```
BOOST_MP_CXX14_CONSTEXPR std::size_t boost::hash_value(const rational<multiprecision::number<T,ExpressionTemplates>> & val)
```

Границы Ctags · строки 2446–2451

```
2448 Объявляет — std::size_t result = hash_value(val.numerator());
2449 Вызывает boost::multiprecision::detail::hash_combine(result, hash_value(val.denominator()))
2450 Возвращает result
```

<a id="sym-1703835"></a>

## std::hash::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 2474 · function

```
BOOST_MP_CXX14_CONSTEXPR std::size_t std::hash::operator ()(const boost::multiprecision::number<Backend,ExpressionTemplates> & val) const
```

Возвращает результат hash_value с аргументами val. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2474–2474

```
2474 Возвращает hash_value(val)
```

<a id="sym-1703836"></a>

## std::hash::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/number.hpp, строка 2479 · function

```
BOOST_MP_CXX14_CONSTEXPR std::size_t std::hash::operator ()(const boost::rational<boost::multiprecision::number<Backend,ExpressionTemplates>> & val) const
```

Границы Ctags · строки 2479–2484

```
2481 Объявляет — std::size_t result = hash_value(val.numerator());
2482 Вызывает boost::multiprecision::detail::hash_combine(result, hash_value(val.denominator()))
2483 Возвращает result
```

<a id="sym-1703837"></a>

## boost::multiprecision::backends::rational_adaptor::get_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 35 · function

```
Backend boost::multiprecision::backends::rational_adaptor::get_one()
```

AST · строки 35–40

```
37 Объявляет — Backend t;
38 Записывает в t значение static_cast<ui_type>(1)
39 Возвращает t
```

<a id="sym-1703838"></a>

## boost::multiprecision::backends::rational_adaptor::get_zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 41 · function

```
Backend boost::multiprecision::backends::rational_adaptor::get_zero()
```

AST · строки 41–46

```
43 Объявляет — Backend t;
44 Записывает в t значение static_cast<ui_type>(0)
45 Возвращает t
```

<a id="sym-1703839"></a>

## boost::multiprecision::backends::rational_adaptor::one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 48 · function

```
const Backend & boost::multiprecision::backends::rational_adaptor::one()
```

Границы Ctags · строки 48–52

```
50 Объявляет — static const Backend result(get_one());
51 Возвращает result
```

<a id="sym-1703840"></a>

## boost::multiprecision::backends::rational_adaptor::zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 53 · function

```
const Backend & boost::multiprecision::backends::rational_adaptor::zero()
```

Границы Ctags · строки 53–57

```
55 Объявляет — static const Backend result(get_zero());
56 Возвращает result
```

<a id="sym-1703841"></a>

## boost::multiprecision::backends::rational_adaptor::normalize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 59 · function

```
void boost::multiprecision::backends::rational_adaptor::normalize()
```

AST · строки 59–87

```
61 Объявляет — using default_ops::eval_gcd;
62 Объявляет — using default_ops::eval_eq;
63 Объявляет — using default_ops::eval_divide;
64 Объявляет — using default_ops::eval_get_sign;
66 Объявляет — int s = eval_get_sign(m_denom);
68 Если (s == 0)
70   Вызывает BOOST_MP_THROW_EXCEPTION(std::overflow_error("Integer division by zero"))
72 Иначе
72   Если (s < 0)
74     Вызывает m_num.negate()
75     Вызывает m_denom.negate()
78 Объявляет — Backend g, t;
79 Вызывает eval_gcd(g, m_num, m_denom)
80 Если (!eval_eq(g, one()))
82   Вызывает eval_divide(t, m_num, g)
83   Вызывает m_num.swap(t)
84   Вызывает eval_divide(t, m_denom, g)
85   Записывает в m_denom значение std::move(t)
```

<a id="sym-1703842"></a>

## boost::multiprecision::backends::rational_adaptor::rational_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 90 · function

```
boost::multiprecision::backends::rational_adaptor::rational_adaptor()
```

AST · строки 90–91

```
91 Инициализирует — : m_num(zero()), m_denom(one())
91 Пустое тело функции.
```

<a id="sym-1703843"></a>

## boost::multiprecision::backends::rational_adaptor::rational_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 93 · function

```
boost::multiprecision::backends::rational_adaptor::rational_adaptor(const rational_adaptor & o)
```

AST · строки 93–93

```
93 Инициализирует — : m_num(o.m_num), m_denom(o.m_denom)
93 Пустое тело функции.
```

<a id="sym-1703844"></a>

## boost::multiprecision::backends::rational_adaptor::rational_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 94 · prototype

```
boost::multiprecision::backends::rational_adaptor::rational_adaptor(rational_adaptor && o)
```

Явное объявление · строки 94–94

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1703845"></a>

## boost::multiprecision::backends::rational_adaptor::rational_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 102 · function

```
boost::multiprecision::backends::rational_adaptor::rational_adaptor(const Arithmetic & val,typename std::enable_if<std::is_constructible<Backend,Arithmetic>::value &&!std::is_floating_point<Arithmetic>::value>::type const * =nullptr)
```

AST · строки 102–103

```
103 Инициализирует — : m_num(val), m_denom(one())
103 Пустое тело функции.
```

<a id="sym-1703846"></a>

## boost::multiprecision::backends::rational_adaptor::rational_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 109 · function

```
boost::multiprecision::backends::rational_adaptor::rational_adaptor(const T & a,const U & b,typename std::enable_if<std::is_constructible<Backend,T const &>::value && std::is_constructible<Backend,U const &>::value>::type const * =nullptr)
```

AST · строки 109–113

```
110 Инициализирует — : m_num(a), m_denom(b)
112 Вызывает normalize()
```

<a id="sym-1703847"></a>

## boost::multiprecision::backends::rational_adaptor::rational_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 115 · function

```
boost::multiprecision::backends::rational_adaptor::rational_adaptor(T && a,const U & b,typename std::enable_if<std::is_constructible<Backend,T>::value && std::is_constructible<Backend,U>::value>::type const * =nullptr)
```

AST · строки 115–119

```
116 Инициализирует — : m_num(static_cast<T&&>(a)), m_denom(b)
118 Вызывает normalize()
```

<a id="sym-1703848"></a>

## boost::multiprecision::backends::rational_adaptor::rational_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 121 · function

```
boost::multiprecision::backends::rational_adaptor::rational_adaptor(T && a,U && b,typename std::enable_if<std::is_constructible<Backend,T>::value && std::is_constructible<Backend,U>::value>::type const * =nullptr)
```

AST · строки 121–125

```
122 Инициализирует — : m_num(static_cast<T&&>(a)), m_denom(static_cast<U&&>(b))
124 Вызывает normalize()
```

<a id="sym-1703849"></a>

## boost::multiprecision::backends::rational_adaptor::rational_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 127 · function

```
boost::multiprecision::backends::rational_adaptor::rational_adaptor(const T & a,U && b,typename std::enable_if<std::is_constructible<Backend,T>::value && std::is_constructible<Backend,U>::value>::type const * =nullptr)
```

AST · строки 127–131

```
128 Инициализирует — : m_num(a), m_denom(static_cast<U&&>(b))
130 Вызывает normalize()
```

<a id="sym-1703850"></a>

## boost::multiprecision::backends::rational_adaptor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 137 · prototype

```
rational_adaptor & boost::multiprecision::backends::rational_adaptor::operator =(const rational_adaptor & o)
```

Явное объявление · строки 137–137

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1703851"></a>

## boost::multiprecision::backends::rational_adaptor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 138 · prototype

```
rational_adaptor & boost::multiprecision::backends::rational_adaptor::operator =(rational_adaptor && o)
```

Явное объявление · строки 138–138

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1703852"></a>

## boost::multiprecision::backends::rational_adaptor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 140 · function

```
std::enable_if<!std::is_floating_point<Arithmetic>::value,rational_adaptor &>::type boost::multiprecision::backends::rational_adaptor::operator =(const Arithmetic & i)
```

AST · строки 140–145

```
142 Записывает в m_num значение i
143 Записывает в m_denom значение one()
144 Возвращает *this
```

<a id="sym-1703853"></a>

## boost::multiprecision::backends::rational_adaptor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 146 · function

```
rational_adaptor & boost::multiprecision::backends::rational_adaptor::operator =(const char * s)
```

Границы Ctags · строки 146–193

```
148 Объявляет — using default_ops::eval_eq;
150 Объявляет — std::string s1;
151 Объявляет — multiprecision::number<Backend> v1, v2;
152 Объявляет — char c;
153 Объявляет — bool have_hex = false;
154 Объявляет — const char* p = s;
156 Цикл с условием — while ((0 != (c = *s)) && (c == 'x' || c == 'X' || c == '-' || c == '+' || (c >= '0' && c <= '9') || (have_hex && (c >= 'a' && c <= 'f')) || (have_hex && (c >= 'A' && c <= 'F'))))
158   Если (c == 'x' || c == 'X')
159     Записывает в have_hex значение true
160   Вызывает s1.append(1, c)
161   Операция — ++s
163 Вызывает v1.assign(s1)
164 Вызывает s1.erase()
165 Если (c == '/')
167   Операция — ++s
168   Цикл с условием — while ((0 != (c = *s)) && (c == 'x' || c == 'X' || c == '-' || c == '+' || (c >= '0' && c <= '9') || (have_hex && (c >= 'a' && c <= 'f')) || (have_hex && (c >= 'A' && c <= 'F'))))
170     Если (c == 'x' || c == 'X')
171       Записывает в have_hex значение true
172     Вызывает s1.append(1, c)
173     Операция — ++s
175   Вызывает v2.assign(s1)
177 Иначе
178   Записывает в v2 значение 1
179 Если (*s)
181   Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error(std::string("Could not parse the string \"") + p + std::string("\" as a valid rational number.")))
183 Объявляет — multiprecision::number<Backend> gcd;
184 Вызывает eval_gcd(gcd.backend(), v1.backend(), v2.backend())
185 Если (!eval_eq(gcd.backend(), one()))
187   Обновляет v1 операцией /= с gcd
188   Обновляет v2 операцией /= с gcd
190 Записывает в num() значение std::move(std::move(v1).backend())
191 Записывает в denom() значение std::move(std::move(v2).backend())
192 Возвращает *this
```

<a id="sym-1703854"></a>

## boost::multiprecision::backends::rational_adaptor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 195 · function

```
std::enable_if<std::is_floating_point<Float>::value,rational_adaptor &>::type boost::multiprecision::backends::rational_adaptor::operator =(Float i)
```

AST с фрагментами · строки 195–229

```
197 Объявляет — using default_ops::eval_eq;
198 Объявляет — BOOST_MP_FLOAT128_USING using std::floor;
198 Объявляет — using std::frexp;
198 Объявляет — using std::ldexp;
200 Объявляет — int e;
201 Объявляет — Float f = frexp(i, &e);
202 Ветка препроцессора — #ifdef BOOST_HAS_FLOAT128
203   Записывает в f значение ldexp(f, std::is_same<float128_type, Float>::value ? 113 : std::numeric_limits<Float>::digits)
204   Обновляет e операцией -= с std::is_same<float128_type, Float>::value ? 113 : std::numeric_limits<Float>::digits
205   Ветка препроцессора — #else
206     Записывает в f значение ldexp(f, std::numeric_limits<Float>::digits)
207     Обновляет e операцией -= с std::numeric_limits<Float>::digits
209 Объявляет — number<Backend> num(f);
210 Объявляет — number<Backend> denom(1u);
211 Если (e > 0)
213   Обновляет num операцией <<= с e
215 Иначе
215   Если (e < 0)
217     Обновляет denom операцией <<= с -e
219 Объявляет — number<Backend> gcd;
220 Вызывает eval_gcd(gcd.backend(), num.backend(), denom.backend())
221 Если (!eval_eq(gcd.backend(), one()))
223   Обновляет num операцией /= с gcd
224   Обновляет denom операцией /= с gcd
226 Записывает в this->num() значение std::move(std::move(num).backend())
227 Записывает в this->denom() значение std::move(std::move(denom).backend())
228 Возвращает *this
```

<a id="sym-1703855"></a>

## boost::multiprecision::backends::rational_adaptor::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 231 · function

```
void boost::multiprecision::backends::rational_adaptor::swap(rational_adaptor & o)
```

AST · строки 231–235

```
233 Вызывает m_num.swap(o.m_num)
234 Вызывает m_denom.swap(o.m_denom)
```

<a id="sym-1703856"></a>

## boost::multiprecision::backends::rational_adaptor::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 236 · function

```
std::string boost::multiprecision::backends::rational_adaptor::str(std::streamsize digits,std::ios_base::fmtflags f) const
```

AST · строки 236–249

```
238 Объявляет — using default_ops::eval_eq;
242 Объявляет — std::string result = num().str(digits, f);
243 Если (!eval_eq(denom(), one()))
245   Вызывает result.append(1, '/')
246   Вызывает result.append(denom().str(digits, f))
248 Возвращает result
```

<a id="sym-1703857"></a>

## boost::multiprecision::backends::rational_adaptor::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 250 · function

```
void boost::multiprecision::backends::rational_adaptor::negate()
```

Передаёт управление m_num.negate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 250–253

```
252 Вызывает m_num.negate()
```

<a id="sym-1703858"></a>

## boost::multiprecision::backends::rational_adaptor::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 254 · function

```
int boost::multiprecision::backends::rational_adaptor::compare(const rational_adaptor & o) const
```

AST · строки 254–291

```
256 Объявляет — std::ptrdiff_t s1 = eval_get_sign(*this);
257 Объявляет — std::ptrdiff_t s2 = eval_get_sign(o);
258 Если (s1 != s2)
260   Возвращает s1 < s2 ? -1 : 1
262 Иначе
262   Если (s1 == 0)
263     Возвращает 0
265 Объявляет — bool neg = false;
266 Если (s1 >= 0)
268   Записывает в s1 значение eval_msb(num()) + eval_msb(o.denom())
269   Записывает в s2 значение eval_msb(o.num()) + eval_msb(denom())
271 Иначе
273   Объявляет — Backend t(num());
274   Вызывает t.negate()
275   Записывает в s1 значение eval_msb(t) + eval_msb(o.denom())
276   Записывает в t значение o.num()
277   Вызывает t.negate()
278   Записывает в s2 значение eval_msb(t) + eval_msb(denom())
279   Записывает в neg значение true
281 Обновляет s1 операцией -= с s2
282 Если (s1 < -1)
283   Возвращает neg ? 1 : -1
284 Иначе
284   Если (s1 > 1)
285     Возвращает neg ? -1 : 1
287 Объявляет — Backend t1, t2;
288 Вызывает eval_multiply(t1, num(), o.denom())
289 Вызывает eval_multiply(t2, o.num(), denom())
290 Возвращает t1.compare(t2)
```

<a id="sym-1703859"></a>

## boost::multiprecision::backends::rational_adaptor::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 296 · function

```
std::enable_if<boost::multiprecision::detail::is_arithmetic<A>::value,int>::type boost::multiprecision::backends::rational_adaptor::compare(A i) const
```

AST · строки 296–301

```
298 Объявляет — rational_adaptor t;
299 Записывает в t значение i
300 Возвращает compare(t)
```

<a id="sym-1703860"></a>

## boost::multiprecision::backends::rational_adaptor::num

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 303 · function

```
Backend & boost::multiprecision::backends::rational_adaptor::num()
```

Границы Ctags · строки 303–303

```
303 Возвращает m_num
```

<a id="sym-1703861"></a>

## boost::multiprecision::backends::rational_adaptor::num

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 304 · function

```
const Backend & boost::multiprecision::backends::rational_adaptor::num() const
```

Границы Ctags · строки 304–304

```
304 Возвращает m_num
```

<a id="sym-1703862"></a>

## boost::multiprecision::backends::rational_adaptor::denom

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 305 · function

```
Backend & boost::multiprecision::backends::rational_adaptor::denom()
```

Границы Ctags · строки 305–305

```
305 Возвращает m_denom
```

<a id="sym-1703863"></a>

## boost::multiprecision::backends::rational_adaptor::denom

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 306 · function

```
const Backend & boost::multiprecision::backends::rational_adaptor::denom() const
```

Границы Ctags · строки 306–306

```
306 Возвращает m_denom
```

<a id="sym-1703864"></a>

## boost::multiprecision::backends::rational_adaptor::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 310 · function

```
void boost::multiprecision::backends::rational_adaptor::serialize(Archive & ar,const std::integral_constant<bool,true> &)
```

AST · строки 310–316

```
313 Объявляет — number<Backend> n(num()), d(denom());
314 Операция — ar& boost::make_nvp("numerator", n)
315 Операция — ar& boost::make_nvp("denominator", d)
```

<a id="sym-1703865"></a>

## boost::multiprecision::backends::rational_adaptor::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 318 · function

```
void boost::multiprecision::backends::rational_adaptor::serialize(Archive & ar,const std::integral_constant<bool,false> &)
```

AST · строки 318–326

```
321 Объявляет — number<Backend> n, d;
322 Операция — ar& boost::make_nvp("numerator", n)
323 Операция — ar& boost::make_nvp("denominator", d)
324 Записывает в num() значение n.backend()
325 Записывает в denom() значение d.backend()
```

<a id="sym-1703866"></a>

## boost::multiprecision::backends::rational_adaptor::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 328 · function

```
void boost::multiprecision::backends::rational_adaptor::serialize(Archive & ar,const unsigned int)
```

AST · строки 328–333

```
330 Операция — using tag = typename Archive::is_saving;
331 Операция — using saving_tag = std::integral_constant<bool, tag::value>;
332 Вызывает serialize(ar, saving_tag())
```

<a id="sym-1703867"></a>

## boost::multiprecision::backends::is_minus_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 345 · function

```
std::enable_if<std::numeric_limits<T>::is_specialized &&!std::numeric_limits<T>::is_signed,bool>::type boost::multiprecision::backends::is_minus_one(const T &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 345–348

```
347 Возвращает false
```

<a id="sym-1703868"></a>

## boost::multiprecision::backends::is_minus_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 351 · function

```
std::enable_if<!std::numeric_limits<T>::is_specialized||std::numeric_limits<T>::is_signed,bool>::type boost::multiprecision::backends::is_minus_one(const T & val)
```

Результат определяет оператор == для левого операнда val и правого операнда -1.

AST · строки 351–354

```
353 Возвращает val == -1
```

<a id="sym-1703869"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 360 · function

```
void boost::multiprecision::backends::eval_add(rational_adaptor<Backend> & a,const rational_adaptor<Backend> & b)
```

Передаёт управление eval_add_subtract_imp с аргументами a, a, b, true. Сам вызов записан как отдельная инструкция.

AST · строки 360–363

```
362 Вызывает eval_add_subtract_imp(a, a, b, true)
```

<a id="sym-1703870"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 365 · function

```
void boost::multiprecision::backends::eval_subtract(rational_adaptor<Backend> & a,const rational_adaptor<Backend> & b)
```

Передаёт управление eval_add_subtract_imp с аргументами a, a, b, false. Сам вызов записан как отдельная инструкция.

AST · строки 365–368

```
367 Вызывает eval_add_subtract_imp(a, a, b, false)
```

<a id="sym-1703871"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 371 · function

```
void boost::multiprecision::backends::eval_multiply(rational_adaptor<Backend> & a,const rational_adaptor<Backend> & b)
```

AST · строки 371–374

```
373 Вызывает eval_multiply_imp(a, a, b.num(), b.denom())
```

<a id="sym-1703872"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 377 · function

```
void boost::multiprecision::backends::eval_divide(rational_adaptor<Backend> & a,const rational_adaptor<Backend> & b)
```

AST · строки 377–383

```
379 Объявляет — using default_ops::eval_divide;
380 Объявляет — rational_adaptor<Backend> t;
381 Вызывает eval_divide(t, a, b)
382 Записывает в a значение std::move(t)
```

<a id="sym-1703873"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 388 · function

```
std::enable_if<number_category<R>::value==number_kind_floating_point>::type boost::multiprecision::backends::eval_convert_to(R * result,const rational_adaptor<IntBackend> & backend)
```

AST · строки 388–394

```
393 Вызывает ::boost::multiprecision::detail::generic_convert_rational_to_float(*result, backend)
```

<a id="sym-1703874"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 397 · function

```
std::enable_if<(number_category<R>::value!=number_kind_integer)&& (number_category<R>::value!=number_kind_floating_point)&&!std::is_enum<R>::value>::type boost::multiprecision::backends::eval_convert_to(R * result,const rational_adaptor<IntBackend> & backend)
```

AST · строки 397–404

```
399 Объявляет — using default_ops::eval_convert_to;
400 Объявляет — R d;
401 Вызывает eval_convert_to(result, backend.num())
402 Вызывает eval_convert_to(&d, backend.denom())
403 Обновляет *result операцией /= с d
```

<a id="sym-1703875"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 407 · function

```
std::enable_if<number_category<R>::value==number_kind_integer>::type boost::multiprecision::backends::eval_convert_to(R * result,const rational_adaptor<Backend> & backend)
```

AST · строки 407–414

```
409 Объявляет — using default_ops::eval_divide;
410 Объявляет — using default_ops::eval_convert_to;
411 Объявляет — Backend t;
412 Вызывает eval_divide(t, backend.num(), backend.denom())
413 Вызывает eval_convert_to(result, t)
```

<a id="sym-1703876"></a>

## boost::multiprecision::backends::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 420 · function

```
std::size_t boost::multiprecision::backends::hash_value(const rational_adaptor<Backend> & arg)
```

AST · строки 420–426

```
422 Объявляет — std::size_t result = hash_value(arg.num());
423 Объявляет — std::size_t result2 = hash_value(arg.denom());
424 Вызывает boost::multiprecision::detail::hash_combine(result, result2)
425 Возвращает result
```

<a id="sym-1703877"></a>

## boost::multiprecision::backends::assign_components

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 431 · function

```
void boost::multiprecision::backends::assign_components(rational_adaptor<Backend> & result,Backend const & a,Backend const & b)
```

AST · строки 431–460

```
433 Объявляет — using default_ops::eval_gcd;
434 Объявляет — using default_ops::eval_divide;
435 Объявляет — using default_ops::eval_eq;
436 Объявляет — using default_ops::eval_is_zero;
437 Объявляет — using default_ops::eval_get_sign;
439 Если (eval_is_zero(b))
441   Вызывает BOOST_MP_THROW_EXCEPTION(std::overflow_error("Integer division by zero"))
443 Объявляет — Backend g;
444 Вызывает eval_gcd(g, a, b)
445 Если (eval_eq(g, rational_adaptor<Backend>::one()))
447   Записывает в result.num() значение a
448   Записывает в result.denom() значение b
450 Иначе
452   Вызывает eval_divide(result.num(), a, g)
453   Вызывает eval_divide(result.denom(), b, g)
455 Если (eval_get_sign(result.denom()) < 0)
457   Вызывает result.num().negate()
458   Вызывает result.denom().negate()
```

<a id="sym-1703878"></a>

## boost::multiprecision::backends::assign_components

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 465 · function

```
void boost::multiprecision::backends::assign_components(rational_adaptor<Backend> & result,const Arithmetic1 & a,typename std::enable_if<std::is_arithmetic<Arithmetic1>::value && std::is_arithmetic<Arithmetic2>::value,const Arithmetic2 &>::type b)
```

AST · строки 465–493

```
467 Объявляет — using default_ops::eval_gcd;
468 Объявляет — using default_ops::eval_divide;
469 Объявляет — using default_ops::eval_eq;
471 Если (b == 0)
473   Вызывает BOOST_MP_THROW_EXCEPTION(std::overflow_error("Integer division by zero"))
476 Объявляет — Backend g;
477 Записывает в result.num() значение a
478 Вызывает eval_gcd(g, result.num(), b)
479 Если (eval_eq(g, rational_adaptor<Backend>::one()))
481   Записывает в result.denom() значение b
483 Иначе
485   Вызывает eval_divide(result.num(), g)
486   Вызывает eval_divide(result.denom(), b, g)
488 Если (eval_get_sign(result.denom()) < 0)
490   Вызывает result.num().negate()
491   Вызывает result.denom().negate()
```

<a id="sym-1703879"></a>

## boost::multiprecision::backends::assign_components

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 495 · function

```
void boost::multiprecision::backends::assign_components(rational_adaptor<Backend> & result,const Arithmetic1 & a,typename std::enable_if<!std::is_arithmetic<Arithmetic1>::value||!std::is_arithmetic<Arithmetic2>::value,const Arithmetic2 &>::type b)
```

AST · строки 495–521

```
497 Объявляет — using default_ops::eval_gcd;
498 Объявляет — using default_ops::eval_divide;
499 Объявляет — using default_ops::eval_eq;
501 Объявляет — Backend g;
502 Записывает в result.num() значение a
503 Записывает в result.denom() значение b
505 Если (eval_get_sign(result.denom()) == 0)
507   Вызывает BOOST_MP_THROW_EXCEPTION(std::overflow_error("Integer division by zero"))
510 Вызывает eval_gcd(g, result.num(), result.denom())
511 Если (!eval_eq(g, rational_adaptor<Backend>::one()))
513   Вызывает eval_divide(result.num(), g)
514   Вызывает eval_divide(result.denom(), g)
516 Если (eval_get_sign(result.denom()) < 0)
518   Вызывает result.num().negate()
519   Вызывает result.denom().negate()
```

<a id="sym-1703880"></a>

## boost::multiprecision::backends::eval_is_zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 526 · function

```
bool boost::multiprecision::backends::eval_is_zero(const rational_adaptor<Backend> & arg)
```

AST · строки 526–530

```
528 Объявляет — using default_ops::eval_is_zero;
529 Возвращает eval_is_zero(arg.num())
```

<a id="sym-1703881"></a>

## boost::multiprecision::backends::eval_get_sign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 533 · function

```
int boost::multiprecision::backends::eval_get_sign(const rational_adaptor<Backend> & arg)
```

AST · строки 533–537

```
535 Объявляет — using default_ops::eval_get_sign;
536 Возвращает eval_get_sign(arg.num())
```

<a id="sym-1703882"></a>

## boost::multiprecision::backends::eval_eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 540 · function

```
bool boost::multiprecision::backends::eval_eq(const rational_adaptor<Backend> & a,const rational_adaptor<Backend> & b)
```

AST · строки 540–544

```
542 Объявляет — using default_ops::eval_eq;
543 Возвращает eval_eq(a.num(), b.num()) && eval_eq(a.denom(), b.denom())
```

<a id="sym-1703883"></a>

## boost::multiprecision::backends::eval_eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 548 · function

```
std::enable_if<std::is_convertible<Arithmetic,Backend>::value && std::is_integral<Arithmetic>::value,bool>::type boost::multiprecision::backends::eval_eq(const rational_adaptor<Backend> & a,Arithmetic b)
```

AST · строки 548–552

```
550 Объявляет — using default_ops::eval_eq;
551 Возвращает eval_eq(a.denom(), rational_adaptor<Backend>::one()) && eval_eq(a.num(), b)
```

<a id="sym-1703884"></a>

## boost::multiprecision::backends::eval_eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 556 · function

```
std::enable_if<std::is_convertible<Arithmetic,Backend>::value && std::is_integral<Arithmetic>::value,bool>::type boost::multiprecision::backends::eval_eq(Arithmetic b,const rational_adaptor<Backend> & a)
```

AST · строки 556–560

```
558 Объявляет — using default_ops::eval_eq;
559 Возвращает eval_eq(a.denom(), rational_adaptor<Backend>::one()) && eval_eq(a.num(), b)
```

<a id="sym-1703885"></a>

## boost::multiprecision::backends::eval_add_subtract_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 566 · function

```
void boost::multiprecision::backends::eval_add_subtract_imp(rational_adaptor<Backend> & result,const Arithmetic & arg,bool isaddition)
```

AST · строки 566–594

```
568 Объявляет — using default_ops::eval_multiply;
569 Объявляет — using default_ops::eval_divide;
570 Объявляет — using default_ops::eval_add;
571 Объявляет — using default_ops::eval_gcd;
572 Объявляет — Backend t;
573 Вызывает eval_multiply(t, result.denom(), arg)
574 Если (isaddition)
575   Вызывает eval_add(result.num(), t)
576 Иначе
577   Вызывает eval_subtract(result.num(), t)
```

<a id="sym-1703886"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 598 · function

```
std::enable_if<std::is_convertible<Arithmetic,Backend>::value && (std::is_integral<Arithmetic>::value||std::is_same<Arithmetic,Backend>::value)>::type boost::multiprecision::backends::eval_add(rational_adaptor<Backend> & result,const Arithmetic & arg)
```

Передаёт управление eval_add_subtract_imp с аргументами result, arg, true. Сам вызов записан как отдельная инструкция.

AST · строки 598–601

```
600 Вызывает eval_add_subtract_imp(result, arg, true)
```

<a id="sym-1703887"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 605 · function

```
std::enable_if<std::is_convertible<Arithmetic,Backend>::value && (std::is_integral<Arithmetic>::value||std::is_same<Arithmetic,Backend>::value)>::type boost::multiprecision::backends::eval_subtract(rational_adaptor<Backend> & result,const Arithmetic & arg)
```

Передаёт управление eval_add_subtract_imp с аргументами result, arg, false. Сам вызов записан как отдельная инструкция.

AST · строки 605–608

```
607 Вызывает eval_add_subtract_imp(result, arg, false)
```

<a id="sym-1703888"></a>

## boost::multiprecision::backends::eval_add_subtract_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 611 · function

```
void boost::multiprecision::backends::eval_add_subtract_imp(rational_adaptor<Backend> & result,const rational_adaptor<Backend> & a,const rational_adaptor<Backend> & b,bool isaddition)
```

AST · строки 611–696

```
613 Объявляет — using default_ops::eval_eq;
614 Объявляет — using default_ops::eval_multiply;
615 Объявляет — using default_ops::eval_divide;
616 Объявляет — using default_ops::eval_add;
617 Объявляет — using default_ops::eval_subtract;
632 Объявляет — Backend gcd, t1, t2, t3, t4;
636 Вызывает eval_gcd(gcd, a.denom(), b.denom())
640 Если (!eval_eq(gcd, rational_adaptor<Backend>::one()))
645   Вызывает eval_divide(t1, b.denom(), gcd)
646   Вызывает eval_divide(t2, a.denom(), gcd)
650   Вызывает eval_multiply(t3, a.num(), t1)
651   Вызывает eval_multiply(t4, b.num(), t2)
655   Если (isaddition)
656     Вызывает eval_add(t3, t4)
657   Иначе
658     Вызывает eval_subtract(t3, t4)
662   Вызывает eval_gcd(t4, t3, gcd)
663   Если (eval_eq(t4, rational_adaptor<Backend>::one()))
665     Записывает в result.num() значение t3
666     Вызывает eval_multiply(result.denom(), t1, a.denom())
668   Иначе
677     Вызывает eval_divide(result.num(), t3, t4)
678     Вызывает eval_divide(t3, gcd, t4)
679     Вызывает eval_multiply(t4, t1, t2)
680     Вызывает eval_multiply(result.denom(), t4, t3)
683 Иначе
688   Вызывает eval_multiply(t1, a.num(), b.denom())
689   Вызывает eval_multiply(t2, a.denom(), b.num())
690   Если (isaddition)
691     Вызывает eval_add(result.num(), t1, t2)
692   Иначе
693     Вызывает eval_subtract(result.num(), t1, t2)
694   Вызывает eval_multiply(result.denom(), a.denom(), b.denom())
```

<a id="sym-1703889"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 700 · function

```
void boost::multiprecision::backends::eval_add(rational_adaptor<Backend> & result,const rational_adaptor<Backend> & a,const rational_adaptor<Backend> & b)
```

Передаёт управление eval_add_subtract_imp с аргументами result, a, b, true. Сам вызов записан как отдельная инструкция.

AST · строки 700–703

```
702 Вызывает eval_add_subtract_imp(result, a, b, true)
```

<a id="sym-1703890"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 705 · function

```
void boost::multiprecision::backends::eval_subtract(rational_adaptor<Backend> & result,const rational_adaptor<Backend> & a,const rational_adaptor<Backend> & b)
```

Передаёт управление eval_add_subtract_imp с аргументами result, a, b, false. Сам вызов записан как отдельная инструкция.

AST · строки 705–708

```
707 Вызывает eval_add_subtract_imp(result, a, b, false)
```

<a id="sym-1703891"></a>

## boost::multiprecision::backends::eval_add_subtract_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 711 · function

```
void boost::multiprecision::backends::eval_add_subtract_imp(rational_adaptor<Backend> & result,const rational_adaptor<Backend> & a,const Arithmetic & b,bool isaddition)
```

AST с фрагментами · строки 711–741

```
713 Объявляет — using default_ops::eval_add;
714 Объявляет — using default_ops::eval_subtract;
715 Объявляет — using default_ops::eval_multiply;
717 Если (&result == &a)
718   Возвращает eval_add_subtract_imp(result, b, isaddition)
720 Вызывает eval_multiply(result.num(), a.denom(), b)
721 Если (isaddition)
722   Вызывает eval_add(result.num(), a.num())
723 Иначе
724   Вызывает BOOST_IF_CONSTEXPR(std::numeric_limits<Backend>::is_signed == false)
726 Объявляет — Backend t;
727 Вызывает eval_subtract(t, a.num(), result.num())
728 Записывает в result.num() значение std::move(t)
730 Операция — else { eval_subtract(result.num(), a.num())
733 Вызывает result.negate()
```

<a id="sym-1703892"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 744 · function

```
std::enable_if<std::is_convertible<Arithmetic,Backend>::value && (std::is_integral<Arithmetic>::value||std::is_same<Arithmetic,Backend>::value)>::type boost::multiprecision::backends::eval_add(rational_adaptor<Backend> & result,const rational_adaptor<Backend> & a,const Arithmetic & b)
```

Передаёт управление eval_add_subtract_imp с аргументами result, a, b, true. Сам вызов записан как отдельная инструкция.

AST · строки 744–747

```
746 Вызывает eval_add_subtract_imp(result, a, b, true)
```

<a id="sym-1703893"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 750 · function

```
std::enable_if<std::is_convertible<Arithmetic,Backend>::value && (std::is_integral<Arithmetic>::value||std::is_same<Arithmetic,Backend>::value)>::type boost::multiprecision::backends::eval_subtract(rational_adaptor<Backend> & result,const rational_adaptor<Backend> & a,const Arithmetic & b)
```

Передаёт управление eval_add_subtract_imp с аргументами result, a, b, false. Сам вызов записан как отдельная инструкция.

AST · строки 750–753

```
752 Вызывает eval_add_subtract_imp(result, a, b, false)
```

<a id="sym-1703894"></a>

## boost::multiprecision::backends::eval_multiply_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 759 · function

```
void boost::multiprecision::backends::eval_multiply_imp(rational_adaptor<Backend> & result,const rational_adaptor<Backend> & a,const Backend & b_num,const Backend & b_denom)
```

AST · строки 759–812

```
761 Объявляет — using default_ops::eval_multiply;
762 Объявляет — using default_ops::eval_divide;
763 Объявляет — using default_ops::eval_gcd;
764 Объявляет — using default_ops::eval_get_sign;
765 Объявляет — using default_ops::eval_eq;
767 Объявляет — Backend gcd_left, gcd_right, t1, t2;
768 Вызывает eval_gcd(gcd_left, a.num(), b_denom)
769 Вызывает eval_gcd(gcd_right, b_num, a.denom())
773 Объявляет — bool b_left = eval_eq(gcd_left, rational_adaptor<Backend>::one());
774 Объявляет — bool b_right = eval_eq(gcd_right, rational_adaptor<Backend>::one());
776 Если (b_left && b_right)
778   Вызывает eval_multiply(result.num(), a.num(), b_num)
779   Вызывает eval_multiply(result.denom(), a.denom(), b_denom)
781 Иначе
781   Если (b_left)
783     Вызывает eval_divide(t2, b_num, gcd_right)
784     Вызывает eval_multiply(result.num(), a.num(), t2)
785     Вызывает eval_divide(t1, a.denom(), gcd_right)
786     Вызывает eval_multiply(result.denom(), t1, b_denom)
788   Иначе
788     Если (b_right)
790       Вызывает eval_divide(t1, a.num(), gcd_left)
791       Вызывает eval_multiply(result.num(), t1, b_num)
792       Вызывает eval_divide(t2, b_denom, gcd_left)
793       Вызывает eval_multiply(result.denom(), a.denom(), t2)
795     Иначе
797       Вызывает eval_divide(t1, a.num(), gcd_left)
798       Вызывает eval_divide(t2, b_num, gcd_right)
799       Вызывает eval_multiply(result.num(), t1, t2)
800       Вызывает eval_divide(t1, a.denom(), gcd_right)
801       Вызывает eval_divide(t2, b_denom, gcd_left)
802       Вызывает eval_multiply(result.denom(), t1, t2)
807 Если (eval_get_sign(b_denom) < 0)
809   Вызывает result.num().negate()
810   Вызывает result.denom().negate()
```

<a id="sym-1703895"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 815 · function

```
void boost::multiprecision::backends::eval_multiply(rational_adaptor<Backend> & result,const rational_adaptor<Backend> & a,const rational_adaptor<Backend> & b)
```

AST · строки 815–827

```
817 Объявляет — using default_ops::eval_multiply;
819 Если (&a == &b)
822   Вызывает eval_multiply(result.num(), a.num(), b.num())
823   Вызывает eval_multiply(result.denom(), a.denom(), b.denom())
824   Завершает вызов без значения
826 Вызывает eval_multiply_imp(result, a, b.num(), b.denom())
```

<a id="sym-1703896"></a>

## boost::multiprecision::backends::eval_multiply_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 830 · function

```
void boost::multiprecision::backends::eval_multiply_imp(Backend & result_num,Backend & result_denom,Arithmetic arg)
```

AST · строки 830–863

```
832 Если (arg == 0)
834   Записывает в result_num значение rational_adaptor<Backend>::zero()
835   Записывает в result_denom значение rational_adaptor<Backend>::one()
836   Завершает вызов без значения
838 Иначе
838   Если (arg == 1)
839     Завершает вызов без значения
841 Объявляет — using default_ops::eval_multiply;
842 Объявляет — using default_ops::eval_divide;
843 Объявляет — using default_ops::eval_gcd;
844 Объявляет — using default_ops::eval_convert_to;
846 Объявляет — Backend gcd, t;
847 Объявляет — Arithmetic integer_gcd;
848 Вызывает eval_gcd(gcd, result_denom, arg)
849 Вызывает eval_convert_to(&integer_gcd, gcd)
850 Обновляет arg операцией /= с integer_gcd
851 Если (boost::multiprecision::detail::unsigned_abs(arg) > 1)
853   Вызывает eval_multiply(t, result_num, arg)
854   Записывает в result_num значение std::move(t)
856 Иначе
856   Если (is_minus_one(arg))
857     Вызывает result_num.negate()
858 Если (integer_gcd > 1)
860   Вызывает eval_divide(t, result_denom, integer_gcd)
861   Записывает в result_denom значение std::move(t)
```

<a id="sym-1703897"></a>

## boost::multiprecision::backends::eval_multiply_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 865 · function

```
void boost::multiprecision::backends::eval_multiply_imp(Backend & result_num,Backend & result_denom,Backend arg)
```

AST · строки 865–908

```
867 Объявляет — using default_ops::eval_multiply;
868 Объявляет — using default_ops::eval_divide;
869 Объявляет — using default_ops::eval_gcd;
870 Объявляет — using default_ops::eval_convert_to;
871 Объявляет — using default_ops::eval_is_zero;
872 Объявляет — using default_ops::eval_eq;
873 Объявляет — using default_ops::eval_get_sign;
875 Если (eval_is_zero(arg))
877   Записывает в result_num значение rational_adaptor<Backend>::zero()
878   Записывает в result_denom значение rational_adaptor<Backend>::one()
879   Завершает вызов без значения
881 Иначе
881   Если (eval_eq(arg, rational_adaptor<Backend>::one()))
882     Завершает вызов без значения
884 Объявляет — Backend gcd, t;
885 Вызывает eval_gcd(gcd, result_denom, arg)
886 Если (!eval_eq(gcd, rational_adaptor<Backend>::one()))
888   Вызывает eval_divide(t, arg, gcd)
889   Записывает в arg значение t
891 Иначе
892   Записывает в t значение arg
893 Если (eval_get_sign(arg) < 0)
894   Вызывает t.negate()
896 Если (!eval_eq(t, rational_adaptor<Backend>::one()))
898   Вызывает eval_multiply(t, result_num, arg)
899   Записывает в result_num значение std::move(t)
901 Иначе
901   Если (eval_get_sign(arg) < 0)
902     Вызывает result_num.negate()
903 Если (!eval_eq(gcd, rational_adaptor<Backend>::one()))
905   Вызывает eval_divide(t, result_denom, gcd)
906   Записывает в result_denom значение std::move(t)
```

<a id="sym-1703898"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 912 · function

```
std::enable_if<std::is_convertible<Arithmetic,Backend>::value && (std::is_integral<Arithmetic>::value||std::is_same<Arithmetic,Backend>::value)>::type boost::multiprecision::backends::eval_multiply(rational_adaptor<Backend> & result,const Arithmetic & arg)
```

AST · строки 912–915

```
914 Вызывает eval_multiply_imp(result.num(), result.denom(), arg)
```

<a id="sym-1703899"></a>

## boost::multiprecision::backends::eval_multiply_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 919 · function

```
std::enable_if<std::is_convertible<Arithmetic,Backend>::value && std::is_integral<Arithmetic>::value>::type boost::multiprecision::backends::eval_multiply_imp(rational_adaptor<Backend> & result,const Backend & a_num,const Backend & a_denom,Arithmetic b)
```

AST · строки 919–957

```
921 Если (b == 0)
923   Записывает в result.num() значение rational_adaptor<Backend>::zero()
924   Записывает в result.denom() значение rational_adaptor<Backend>::one()
925   Завершает вызов без значения
927 Иначе
927   Если (b == 1)
929     Записывает в result.num() значение a_num
930     Записывает в result.denom() значение a_denom
931     Завершает вызов без значения
934 Объявляет — using default_ops::eval_multiply;
935 Объявляет — using default_ops::eval_divide;
936 Объявляет — using default_ops::eval_gcd;
937 Объявляет — using default_ops::eval_convert_to;
939 Объявляет — Backend gcd;
940 Объявляет — Arithmetic integer_gcd;
941 Вызывает eval_gcd(gcd, a_denom, b)
942 Вызывает eval_convert_to(&integer_gcd, gcd)
943 Обновляет b операцией /= с integer_gcd
944 Если (boost::multiprecision::detail::unsigned_abs(b) > 1)
945   Вызывает eval_multiply(result.num(), a_num, b)
946 Иначе
946   Если (is_minus_one(b))
948     Записывает в result.num() значение a_num
949     Вызывает result.num().negate()
951   Иначе
952     Записывает в result.num() значение a_num
953 Если (integer_gcd > 1)
954   Вызывает eval_divide(result.denom(), a_denom, integer_gcd)
955 Иначе
956   Записывает в result.denom() значение a_denom
```

<a id="sym-1703900"></a>

## boost::multiprecision::backends::eval_multiply_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 959 · function

```
void boost::multiprecision::backends::eval_multiply_imp(rational_adaptor<Backend> & result,const Backend & a_num,const Backend & a_denom,const Backend & b)
```

AST · строки 959–964

```
961 Записывает в result.num() значение a_num
962 Записывает в result.denom() значение a_denom
963 Вызывает eval_multiply_imp(result.num(), result.denom(), b)
```

<a id="sym-1703901"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 968 · function

```
std::enable_if<std::is_convertible<Arithmetic,Backend>::value && (std::is_integral<Arithmetic>::value||std::is_same<Arithmetic,Backend>::value)>::type boost::multiprecision::backends::eval_multiply(rational_adaptor<Backend> & result,const rational_adaptor<Backend> & a,const Arithmetic & b)
```

AST · строки 968–974

```
970 Если (&result == &a)
971   Возвращает eval_multiply(result, b)
973 Вызывает eval_multiply_imp(result, a.num(), a.denom(), b)
```

<a id="sym-1703902"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 978 · function

```
std::enable_if<std::is_convertible<Arithmetic,Backend>::value && (std::is_integral<Arithmetic>::value||std::is_same<Arithmetic,Backend>::value)>::type boost::multiprecision::backends::eval_multiply(rational_adaptor<Backend> & result,const Arithmetic & b,const rational_adaptor<Backend> & a)
```

Возвращает результат eval_multiply с аргументами result, a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 978–981

```
980 Возвращает eval_multiply(result, a, b)
```

<a id="sym-1703903"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 987 · function

```
void boost::multiprecision::backends::eval_divide(rational_adaptor<Backend> & result,const rational_adaptor<Backend> & a,const rational_adaptor<Backend> & b)
```

AST · строки 987–1009

```
989 Объявляет — using default_ops::eval_multiply;
990 Объявляет — using default_ops::eval_get_sign;
992 Если (eval_get_sign(b.num()) == 0)
994   Вызывает BOOST_MP_THROW_EXCEPTION(std::overflow_error("Integer division by zero"))
995   Завершает вызов без значения
997 Если (&a == &b)
1000   Записывает в result.num() значение result.denom() = rational_adaptor<Backend>::one()
1001   Завершает вызов без значения
1003 Если (&result == &b)
1005   Объявляет — rational_adaptor<Backend> t(b);
1006   Возвращает eval_divide(result, a, t)
1008 Вызывает eval_multiply_imp(result, a, b.denom(), b.num())
```

<a id="sym-1703904"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 1013 · function

```
std::enable_if<std::is_convertible<Arithmetic,Backend>::value && (std::is_integral<Arithmetic>::value||std::is_same<Arithmetic,Backend>::value)>::type boost::multiprecision::backends::eval_divide(rational_adaptor<Backend> & result,const Arithmetic & b,const rational_adaptor<Backend> & a)
```

AST · строки 1013–1035

```
1015 Объявляет — using default_ops::eval_get_sign;
1017 Если (eval_get_sign(a.num()) == 0)
1019   Вызывает BOOST_MP_THROW_EXCEPTION(std::overflow_error("Integer division by zero"))
1020   Завершает вызов без значения
1022 Если (&a == &result)
1024   Вызывает eval_multiply_imp(result.denom(), result.num(), b)
1025   Вызывает result.num().swap(result.denom())
1027 Иначе
1028   Вызывает eval_multiply_imp(result, a.denom(), a.num(), b)
1030 Если (eval_get_sign(result.denom()) < 0)
1032   Вызывает result.num().negate()
1033   Вызывает result.denom().negate()
```

<a id="sym-1703905"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 1039 · function

```
std::enable_if<std::is_convertible<Arithmetic,Backend>::value && std::is_integral<Arithmetic>::value>::type boost::multiprecision::backends::eval_divide(rational_adaptor<Backend> & result,Arithmetic arg)
```

AST · строки 1039–1081

```
1041 Если (arg == 0)
1043   Вызывает BOOST_MP_THROW_EXCEPTION(std::overflow_error("Integer division by zero"))
1044   Завершает вызов без значения
1046 Иначе
1046   Если (arg == 1)
1047     Завершает вызов без значения
1048   Иначе
1048     Если (is_minus_one(arg))
1050       Вызывает result.negate()
1051       Завершает вызов без значения
1053 Если (eval_get_sign(result) == 0)
1055   Завершает вызов без значения
1059 Объявляет — using default_ops::eval_multiply;
1060 Объявляет — using default_ops::eval_gcd;
1061 Объявляет — using default_ops::eval_convert_to;
1062 Объявляет — using default_ops::eval_divide;
1064 Объявляет — Backend gcd, t;
1065 Объявляет — Arithmetic integer_gcd;
1066 Вызывает eval_gcd(gcd, result.num(), arg)
1067 Вызывает eval_convert_to(&integer_gcd, gcd)
1068 Обновляет arg операцией /= с integer_gcd
1070 Вызывает eval_multiply(t, result.denom(), boost::multiprecision::detail::unsigned_abs(arg))
1071 Записывает в result.denom() значение std::move(t)
1072 Если (arg < 0)
1074   Вызывает result.num().negate()
1076 Если (integer_gcd > 1)
1078   Вызывает eval_divide(t, result.num(), integer_gcd)
1079   Записывает в result.num() значение std::move(t)
```

<a id="sym-1703906"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 1083 · function

```
void boost::multiprecision::backends::eval_divide(rational_adaptor<Backend> & result,const rational_adaptor<Backend> & a,Backend arg)
```

AST · строки 1083–1134

```
1085 Объявляет — using default_ops::eval_multiply;
1086 Объявляет — using default_ops::eval_gcd;
1087 Объявляет — using default_ops::eval_convert_to;
1088 Объявляет — using default_ops::eval_divide;
1089 Объявляет — using default_ops::eval_is_zero;
1090 Объявляет — using default_ops::eval_eq;
1091 Объявляет — using default_ops::eval_get_sign;
1093 Если (eval_is_zero(arg))
1095   Вызывает BOOST_MP_THROW_EXCEPTION(std::overflow_error("Integer division by zero"))
1096   Завершает вызов без значения
1098 Иначе
1098   Если (eval_eq(a, rational_adaptor<Backend>::one()) || (eval_get_sign(a) == 0))
1100     Если (&result != &a)
1101       Записывает в result значение a
1102     Записывает в result.denom() значение arg
1103     Завершает вызов без значения
1106 Объявляет — Backend gcd, u_arg, t;
1107 Вызывает eval_gcd(gcd, a.num(), arg)
1108 Объявляет — bool has_unit_gcd = eval_eq(gcd, rational_adaptor<Backend>::one());
1109 Если (!has_unit_gcd)
1111   Вызывает eval_divide(u_arg, arg, gcd)
1112   Записывает в arg значение u_arg
1114 Иначе
1115   Записывает в u_arg значение arg
1116 Если (eval_get_sign(u_arg) < 0)
1117   Вызывает u_arg.negate()
1119 Вызывает eval_multiply(t, a.denom(), u_arg)
1120 Записывает в result.denom() значение std::move(t)
1122 Если (!has_unit_gcd)
1124   Вызывает eval_divide(t, a.num(), gcd)
1125   Записывает в result.num() значение std::move(t)
1127 Иначе
1127   Если (&result != &a)
1128     Записывает в result.num() значение a.num()
1130 Если (eval_get_sign(arg) < 0)
1132   Вызывает result.num().negate()
```

<a id="sym-1703907"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 1136 · function

```
void boost::multiprecision::backends::eval_divide(rational_adaptor<Backend> & result,const Backend & arg)
```

Передаёт управление eval_divide с аргументами result, result, arg. Сам вызов записан как отдельная инструкция.

AST · строки 1136–1139

```
1138 Вызывает eval_divide(result, result, arg)
```

<a id="sym-1703908"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 1143 · function

```
std::enable_if<std::is_convertible<Arithmetic,Backend>::value && std::is_integral<Arithmetic>::value>::type boost::multiprecision::backends::eval_divide(rational_adaptor<Backend> & result,const rational_adaptor<Backend> & a,Arithmetic arg)
```

AST · строки 1143–1192

```
1145 Если (&result == &a)
1146   Возвращает eval_divide(result, arg)
1147 Если (arg == 0)
1149   Вызывает BOOST_MP_THROW_EXCEPTION(std::overflow_error("Integer division by zero"))
1150   Завершает вызов без значения
1152 Иначе
1152   Если (arg == 1)
1154     Записывает в result значение a
1155     Завершает вызов без значения
1157   Иначе
1157     Если (is_minus_one(arg))
1159       Записывает в result значение a
1160       Вызывает result.num().negate()
1161       Завершает вызов без значения
1164 Если (eval_get_sign(a) == 0)
1166   Записывает в result значение a
1167   Завершает вызов без значения
1170 Объявляет — using default_ops::eval_multiply;
1171 Объявляет — using default_ops::eval_divide;
1172 Объявляет — using default_ops::eval_gcd;
1173 Объявляет — using default_ops::eval_convert_to;
1175 Объявляет — Backend gcd;
1176 Объявляет — Arithmetic integer_gcd;
1177 Вызывает eval_gcd(gcd, a.num(), arg)
1178 Вызывает eval_convert_to(&integer_gcd, gcd)
1179 Обновляет arg операцией /= с integer_gcd
1180 Вызывает eval_multiply(result.denom(), a.denom(), boost::multiprecision::detail::unsigned_abs(arg))
1182 Если (integer_gcd > 1)
1184   Вызывает eval_divide(result.num(), a.num(), integer_gcd)
1186 Иначе
1187   Записывает в result.num() значение a.num()
1188 Если (arg < 0)
1190   Вызывает result.num().negate()
```

<a id="sym-1703909"></a>

## boost::multiprecision::backends::eval_increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 1198 · function

```
void boost::multiprecision::backends::eval_increment(rational_adaptor<Backend> & arg)
```

AST · строки 1198–1202

```
1200 Объявляет — using default_ops::eval_add;
1201 Вызывает eval_add(arg.num(), arg.denom())
```

<a id="sym-1703910"></a>

## boost::multiprecision::backends::eval_decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 1204 · function

```
void boost::multiprecision::backends::eval_decrement(rational_adaptor<Backend> & arg)
```

AST · строки 1204–1208

```
1206 Объявляет — using default_ops::eval_subtract;
1207 Вызывает eval_subtract(arg.num(), arg.denom())
```

<a id="sym-1703911"></a>

## boost::multiprecision::backends::eval_abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 1214 · function

```
void boost::multiprecision::backends::eval_abs(rational_adaptor<Backend> & result,const rational_adaptor<Backend> & arg)
```

AST · строки 1214–1219

```
1216 Объявляет — using default_ops::eval_abs;
1217 Вызывает eval_abs(result.num(), arg.num())
1218 Записывает в result.denom() значение arg.denom()
```

<a id="sym-1703912"></a>

## boost::multiprecision::numerator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 1243 · function

```
number<IntBackend,ET> boost::multiprecision::numerator(const number<rational_adaptor<IntBackend>,ET> & val)
```

AST · строки 1243–1246

```
1245 Возвращает val.backend().num()
```

<a id="sym-1703913"></a>

## boost::multiprecision::denominator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 1248 · function

```
number<IntBackend,ET> boost::multiprecision::denominator(const number<rational_adaptor<IntBackend>,ET> & val)
```

AST · строки 1248–1251

```
1250 Возвращает val.backend().denom()
```

<a id="sym-1703914"></a>

## std::numeric_limits::number_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 1271 · function

```
std::numeric_limits::number_type(min)
```

AST · строки 1271–1271

```
1271 Возвращает (base_type::min)()
```

<a id="sym-1703915"></a>

## std::numeric_limits::number_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 1272 · function

```
std::numeric_limits::number_type(max)
```

AST · строки 1272–1272

```
1272 Возвращает (base_type::max)()
```

<a id="sym-1703916"></a>

## std::numeric_limits::lowest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 1273 · function

```
number_type std::numeric_limits::lowest()
```

AST · строки 1273–1273

```
1273 Возвращает -(max)()
```

<a id="sym-1703917"></a>

## std::numeric_limits::epsilon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 1274 · function

```
number_type std::numeric_limits::epsilon()
```

Возвращает результат base_type::epsilon без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1274–1274

```
1274 Возвращает base_type::epsilon()
```

<a id="sym-1703918"></a>

## std::numeric_limits::round_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 1275 · function

```
number_type std::numeric_limits::round_error()
```

AST · строки 1275–1275

```
1275 Возвращает epsilon() / 2
```

<a id="sym-1703919"></a>

## std::numeric_limits::infinity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 1276 · function

```
number_type std::numeric_limits::infinity()
```

Возвращает результат base_type::infinity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1276–1276

```
1276 Возвращает base_type::infinity()
```

<a id="sym-1703920"></a>

## std::numeric_limits::quiet_NaN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 1277 · function

```
number_type std::numeric_limits::quiet_NaN()
```

Возвращает результат base_type::quiet_NaN без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1277–1277

```
1277 Возвращает base_type::quiet_NaN()
```

<a id="sym-1703921"></a>

## std::numeric_limits::signaling_NaN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 1278 · function

```
number_type std::numeric_limits::signaling_NaN()
```

Возвращает результат base_type::signaling_NaN без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1278–1278

```
1278 Возвращает base_type::signaling_NaN()
```

<a id="sym-1703922"></a>

## std::numeric_limits::denorm_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/rational_adaptor.hpp, строка 1279 · function

```
number_type std::numeric_limits::denorm_min()
```

Возвращает результат base_type::denorm_min без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1279–1279

```
1279 Возвращает base_type::denorm_min()
```

<a id="sym-1703923"></a>

## boost::multiprecision::backends::detail::check_tommath_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 38 · function

```
void boost::multiprecision::backends::detail::check_tommath_result(ErrType v)
```

AST · строки 38–44

```
40 Если (v != MP_OKAY)
42   Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error(mp_error_to_string(v)))
```

<a id="sym-1703924"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 48 · prototype

```
void boost::multiprecision::backends::eval_multiply(tommath_int & t,const tommath_int & o)
```

[Разбор связанной реализации](symbols-1704.md#sym-1703954)

<a id="sym-1703925"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 49 · prototype

```
void boost::multiprecision::backends::eval_add(tommath_int & t,const tommath_int & o)
```

[Разбор связанной реализации](symbols-1704.md#sym-1703952)

<a id="sym-1703926"></a>

## boost::multiprecision::backends::tommath_int::tommath_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 57 · function

```
boost::multiprecision::backends::tommath_int::tommath_int()
```

AST · строки 57–60

```
59 Вызывает detail::check_tommath_result(mp_init(&m_data))
```

<a id="sym-1703927"></a>

## boost::multiprecision::backends::tommath_int::tommath_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 61 · function

```
boost::multiprecision::backends::tommath_int::tommath_int(const tommath_int & o)
```

AST · строки 61–64

```
63 Вызывает detail::check_tommath_result(mp_init_copy(&m_data, const_cast< ::mp_int*>(&o.m_data)))
```

<a id="sym-1703928"></a>

## boost::multiprecision::backends::tommath_int::tommath_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 66 · function

```
boost::multiprecision::backends::tommath_int::tommath_int(tommath_int && o)
```

AST · строки 66–70

```
68 Записывает в m_data значение o.m_data
69 Записывает в o.m_data.dp значение 0
```

<a id="sym-1703929"></a>

## boost::multiprecision::backends::tommath_int::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 71 · function

```
tommath_int & boost::multiprecision::backends::tommath_int::operator =(tommath_int && o)
```

Границы Ctags · строки 71–75

```
73 Вызывает mp_exch(&m_data, &o.m_data)
74 Возвращает *this
```

<a id="sym-1703930"></a>

## boost::multiprecision::backends::tommath_int::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 76 · function

```
tommath_int & boost::multiprecision::backends::tommath_int::operator =(const tommath_int & o)
```

Границы Ctags · строки 76–83

```
78 Если (m_data.dp == nullptr)
79   Вызывает detail::check_tommath_result(mp_init(&m_data))
80 Если (o.m_data.dp)
81   Вызывает detail::check_tommath_result(mp_copy(const_cast< ::mp_int*>(&o.m_data), &m_data))
82 Возвращает *this
```

<a id="sym-1703931"></a>

## boost::multiprecision::backends::tommath_int::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 86 · function

```
tommath_int & boost::multiprecision::backends::tommath_int::operator =(unsigned long long i)
```

Границы Ctags · строки 86–106

```
88 Если (m_data.dp == nullptr)
89   Вызывает detail::check_tommath_result(mp_init(&m_data))
90 Объявляет — unsigned long long mask = ((1uLL << 32) - 1);
91 Объявляет — unsigned shift = 0;
92 Объявляет — ::mp_int t;
93 Вызывает detail::check_tommath_result(mp_init(&t))
94 Вызывает mp_zero(&m_data)
95 Цикл с условием — while (i)
97   Вызывает detail::check_tommath_result(mp_set_int(&t, static_cast<unsigned>(i & mask)))
98   Если (shift)
99     Вызывает detail::check_tommath_result(mp_mul_2d(&t, shift, &t))
100   Вызывает detail::check_tommath_result((mp_add(&m_data, &t, &m_data)))
101   Обновляет shift операцией += с 32
102   Обновляет i операцией >>= с 32
104 Вызывает mp_clear(&t)
105 Возвращает *this
```

<a id="sym-1703932"></a>

## boost::multiprecision::backends::tommath_int::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 109 · function

```
tommath_int & boost::multiprecision::backends::tommath_int::operator =(unsigned long long i)
```

Границы Ctags · строки 109–134

```
111 Если (m_data.dp == nullptr)
112   Вызывает detail::check_tommath_result(mp_init(&m_data))
113 Если (sizeof(unsigned long long) * CHAR_BIT == 64)
115   Вызывает mp_set_u64(&m_data, i)
116   Возвращает *this
118 Объявляет — unsigned long long mask = ((1uLL << 64) - 1);
119 Объявляет — unsigned shift = 0;
120 Объявляет — ::mp_int t;
121 Вызывает detail::check_tommath_result(mp_init(&t))
122 Вызывает mp_zero(&m_data)
123 Цикл с условием — while (i)
125   Вызывает detail::check_tommath_result(mp_set_u64(&t, static_cast<std::uint64_t>(i & mask)))
126   Если (shift)
127     Вызывает detail::check_tommath_result(mp_mul_2d(&t, shift, &t))
128   Вызывает detail::check_tommath_result((mp_add(&m_data, &t, &m_data)))
129   Обновляет shift операцией += с 64
130   Обновляет i операцией >>= с 64
132 Вызывает mp_clear(&t)
133 Возвращает *this
```

<a id="sym-1703933"></a>

## boost::multiprecision::backends::tommath_int::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 136 · function

```
tommath_int & boost::multiprecision::backends::tommath_int::operator =(unsigned long long i)
```

Границы Ctags · строки 136–142

```
138 Если (m_data.dp == nullptr)
139   Вызывает detail::check_tommath_result(mp_init(&m_data))
140 Вызывает mp_set_u64(&m_data, i)
141 Возвращает *this
```

<a id="sym-1703934"></a>

## boost::multiprecision::backends::tommath_int::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 144 · function

```
tommath_int & boost::multiprecision::backends::tommath_int::operator =(long long i)
```

Границы Ctags · строки 144–153

```
146 Если (m_data.dp == nullptr)
147   Вызывает detail::check_tommath_result(mp_init(&m_data))
148 Объявляет — bool neg = i < 0;
149 Записывает в *this значение boost::multiprecision::detail::unsigned_abs(i)
150 Если (neg)
151   Вызывает detail::check_tommath_result(mp_neg(&m_data, &m_data))
152 Возвращает *this
```

<a id="sym-1703935"></a>

## boost::multiprecision::backends::tommath_int::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 156 · function

```
tommath_int & boost::multiprecision::backends::tommath_int::operator =(uint128_type i)
```

Границы Ctags · строки 156–181

```
158 Если (m_data.dp == nullptr)
159   Вызывает detail::check_tommath_result(mp_init(&m_data))
161 Объявляет — int128_type mask = ((static_cast<uint128_type>(1u) << 64) - 1);
162 Объявляет — unsigned shift = 0;
163 Объявляет — ::mp_int t;
164 Вызывает detail::check_tommath_result(mp_init(&t))
165 Вызывает mp_zero(&m_data)
166 Цикл с условием — while (i)
168   Ветка препроцессора — #ifndef mp_get_u32
169     Вызывает detail::check_tommath_result(mp_set_long_long(&t, static_cast<std::uint64_t>(i & mask)))
170     Ветка препроцессора — #else
171       Вызывает mp_set_u64(&t, static_cast<std::uint64_t>(i & mask))
173   Если (shift)
174     Вызывает detail::check_tommath_result(mp_mul_2d(&t, shift, &t))
175   Вызывает detail::check_tommath_result((mp_add(&m_data, &t, &m_data)))
176   Обновляет shift операцией += с 64
177   Обновляет i операцией >>= с 64
179 Вызывает mp_clear(&t)
180 Возвращает *this
```

<a id="sym-1703936"></a>

## boost::multiprecision::backends::tommath_int::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 182 · function

```
tommath_int & boost::multiprecision::backends::tommath_int::operator =(int128_type i)
```

Границы Ctags · строки 182–191

```
184 Если (m_data.dp == nullptr)
185   Вызывает detail::check_tommath_result(mp_init(&m_data))
186 Объявляет — bool neg = i < 0;
187 Записывает в *this значение boost::multiprecision::detail::unsigned_abs(i)
188 Если (neg)
189   Вызывает detail::check_tommath_result(mp_neg(&m_data, &m_data))
190 Возвращает *this
```

<a id="sym-1703937"></a>

## boost::multiprecision::backends::tommath_int::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 198 · function

```
tommath_int & boost::multiprecision::backends::tommath_int::operator =(std::uint32_t i)
```

Границы Ctags · строки 198–208

```
200 Если (m_data.dp == nullptr)
201   Вызывает detail::check_tommath_result(mp_init(&m_data))
202 Ветка препроцессора — #ifndef mp_get_u32
203   Вызывает detail::check_tommath_result((mp_set_int(&m_data, i)))
204   Ветка препроцессора — #else
205     Вызывает mp_set_u32(&m_data, i)
207 Возвращает *this
```

<a id="sym-1703938"></a>

## boost::multiprecision::backends::tommath_int::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 209 · function

```
tommath_int & boost::multiprecision::backends::tommath_int::operator =(std::int32_t i)
```

Границы Ctags · строки 209–218

```
211 Если (m_data.dp == nullptr)
212   Вызывает detail::check_tommath_result(mp_init(&m_data))
213 Объявляет — bool neg = i < 0;
214 Записывает в *this значение boost::multiprecision::detail::unsigned_abs(i)
215 Если (neg)
216   Вызывает detail::check_tommath_result(mp_neg(&m_data, &m_data))
217 Возвращает *this
```

<a id="sym-1703939"></a>

## boost::multiprecision::backends::tommath_int::assign_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 220 · function

```
tommath_int & boost::multiprecision::backends::tommath_int::assign_float(F a)
```

Границы Ctags с фрагментами · строки 220–306

```
222 Объявляет — BOOST_MP_FLOAT128_USING using std::floor;
222 Объявляет — using std::frexp;
222 Объявляет — using std::ldexp;
224 Если (m_data.dp == nullptr)
225   Вызывает detail::check_tommath_result(mp_init(&m_data))
227 Если (a == 0)
229   Ветка препроцессора — #ifndef mp_get_u32
230     Вызывает detail::check_tommath_result(mp_set_int(&m_data, 0))
231     Ветка препроцессора — #else
232       Вызывает mp_set_i32(&m_data, 0)
234   Возвращает *this
237 Если (a == 1)
239   Ветка препроцессора — #ifndef mp_get_u32
240     Вызывает detail::check_tommath_result(mp_set_int(&m_data, 1))
241     Ветка препроцессора — #else
242       Вызывает mp_set_i32(&m_data, 1)
244   Возвращает *this
247 Вызывает BOOST_MP_ASSERT(!BOOST_MP_ISINF(a))
248 Вызывает BOOST_MP_ASSERT(!BOOST_MP_ISNAN(a))
250 Объявляет — int e;
251 Объявляет — F f, term;
252 Ветка препроцессора — #ifndef mp_get_u32
253   Вызывает detail::check_tommath_result(mp_set_int(&m_data, 0u))
254   Ветка препроцессора — #else
255     Вызывает mp_set_i32(&m_data, 0)
257 Объявляет — ::mp_int t;
258 Вызывает detail::check_tommath_result(mp_init(&t))
260 Записывает в f значение frexp(a, &e)
262 Ветка препроцессора — #ifdef MP_DIGIT_BIT
263   Объявляет — constexpr const int shift = std::numeric_limits<int>::digits - 1;
264   Операция — using part_type = int ;
265   Ветка препроцессора — #else
266     Объявляет — constexpr const int shift = std::numeric_limits<std::int64_t>::digits - 1;
267     Операция — using part_type = std::int64_t;
270 Цикл с условием — while (f)
273   Записывает в f значение ldexp(f, shift)
274   Записывает в term значение floor(f)
275   Обновляет e операцией -= с shift
276   Вызывает detail::check_tommath_result(mp_mul_2d(&m_data, shift, &m_data))
277   Если (term > 0)
279     Ветка препроцессора — #ifndef mp_get_u64
280       Вызывает detail::check_tommath_result(mp_set_int(&t, static_cast<part_type>(term)))
281       Ветка препроцессора — #else
282         Вызывает mp_set_i64(&t, static_cast<part_type>(term))
284     Вызывает detail::check_tommath_result(mp_add(&m_data, &t, &m_data))
286   Иначе
288     Ветка препроцессора — #ifndef mp_get_u64
289       Вызывает detail::check_tommath_result(mp_set_int(&t, static_cast<part_type>(-term)))
290       Ветка препроцессора — #else
291         Вызывает mp_set_i64(&t, static_cast<part_type>(-term))
293     Вызывает detail::check_tommath_result(mp_sub(&m_data, &t, &m_data))
295   Обновляет f операцией -= с term
297 Если (e > 0)
298   Вызывает detail::check_tommath_result(mp_mul_2d(&m_data, e, &m_data))
299 Иначе
299   Если (e < 0)
301     Объявляет — tommath_int t2;
302     Вызывает detail::check_tommath_result(mp_div_2d(&m_data, -e, &m_data, &t2.data()))
304 Вызывает mp_clear(&t)
305 Возвращает *this
```

<a id="sym-1703940"></a>

## boost::multiprecision::backends::tommath_int::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 307 · function

```
tommath_int & boost::multiprecision::backends::tommath_int::operator =(long double a)
```

Возвращает результат assign_float с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 307–310

```
309 Возвращает assign_float(a)
```

<a id="sym-1703941"></a>

## boost::multiprecision::backends::tommath_int::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 312 · function

```
tommath_int & boost::multiprecision::backends::tommath_int::operator =(float128_type a)
```

Возвращает результат assign_float с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 312–315

```
314 Возвращает assign_float(a)
```

<a id="sym-1703942"></a>

## boost::multiprecision::backends::tommath_int::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 317 · function

```
tommath_int & boost::multiprecision::backends::tommath_int::operator =(const char * s)
```

Границы Ctags · строки 317–428

```
322 Если (m_data.dp == nullptr)
323   Вызывает detail::check_tommath_result(mp_init(&m_data))
324 Объявляет — std::size_t n = s ? std::strlen(s) : 0;
325 Записывает в *this значение static_cast<std::uint32_t>(0u)
326 Объявляет — unsigned radix = 10;
327 Объявляет — bool isneg = false;
328 Если (n && (*s == '-'))
330   Операция — --n
331   Операция — ++s
332   Записывает в isneg значение true
334 Если (n && (*s == '0'))
336   Если ((n > 1) && ((s[1] == 'x') || (s[1] == 'X')))
338     Записывает в radix значение 16
339     Обновляет s операцией += с 2
340     Обновляет n операцией -= с 2
342   Иначе
344     Записывает в radix значение 8
345     Обновляет n операцией -= с 1
348 Если (n)
350   Если (radix == 8 || radix == 16)
352     Объявляет — unsigned shift = radix == 8 ? 3 : 4;
353     Ветка препроцессора — #ifndef MP_DIGIT_BIT
354       Объявляет — unsigned block_count = DIGIT_BIT / shift;
355       Ветка препроцессора — #else
356         Объявляет — unsigned block_count = MP_DIGIT_BIT / shift;
358     Объявляет — unsigned block_shift = shift * block_count;
359     Объявляет — unsigned long long val, block;
360     Цикл с условием — while (*s)
362       Записывает в block значение 0
363       Цикл — for (unsigned i = 0; (i < block_count); ++i)
365         Если (*s >= '0' && *s <= '9')
366           Записывает в val значение *s - '0'
367         Иначе
367           Если (*s >= 'a' && *s <= 'f')
368             Записывает в val значение 10 + *s - 'a'
369           Иначе
369             Если (*s >= 'A' && *s <= 'F')
370               Записывает в val значение 10 + *s - 'A'
371             Иначе
372               Записывает в val значение 400
373         Если (val > radix)
375           Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error("Unexpected content found while parsing character string."))
377         Обновляет block операцией <<= с shift
378         Обновляет block операцией |= с val
379         Если (!*++s)
382           Записывает в block_shift значение (i + 1) * shift
383           Выходит из ближайшего цикла или switch — break;
386       Вызывает detail::check_tommath_result(mp_mul_2d(&data(), block_shift, &data()))
387       Если (data().used)
388         Обновляет data().dp[0] операцией |= с block
389       Иначе
390         Записывает в *this значение block
393   Иначе
397     Объявляет — std::uint32_t block_mult = 1000000000;
398     Цикл с условием — while (*s)
400       Объявляет — std::uint32_t block = 0;
401       Цикл — for (unsigned i = 0; i < 9; ++i)
403         Объявляет — std::uint32_t val;
404         Если (*s >= '0' && *s <= '9')
405           Записывает в val значение *s - '0'
406         Иначе
407           Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error("Unexpected character encountered in input."))
408         Обновляет block операцией *= с 10
409         Обновляет block операцией += с val
410         Если (!*++s)
412           Объявляет — constexpr const std::uint32_t block_multiplier[9] = {10, 100, 1000, 10000, 100000, 1000000, 10000000, 100000000, 1000000000};
413           Записывает в block_mult значение block_multiplier[i]
414           Выходит из ближайшего цикла или switch — break;
417       Объявляет — tommath_int t;
418       Записывает в t значение block_mult
419       Вызывает eval_multiply(*this, t)
420       Записывает в t значение block
421       Вызывает eval_add(*this, t)
425 Если (isneg)
426   Вызывает this->negate()
427 Возвращает *this
```

<a id="sym-1703943"></a>

## boost::multiprecision::backends::tommath_int::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 429 · function

```
std::string boost::multiprecision::backends::tommath_int::str(std::streamsize,std::ios_base::fmtflags f) const
```

AST · строки 429–476

```
431 Вызывает BOOST_MP_ASSERT(m_data.dp)
432 Объявляет — int base = 10;
433 Если ((f & std::ios_base::oct) == std::ios_base::oct)
434   Записывает в base значение 8
435 Иначе
435   Если ((f & std::ios_base::hex) == std::ios_base::hex)
436     Записывает в base значение 16
440 Если ((base != 10) && m_data.sign)
441   Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error("Formatted output in bases 8 or 16 is only available for positive numbers"))
444 Ветка препроцессора — #ifdef mp_tobinary
445   Объявляет — int s;
446   Ветка препроцессора — #else
447     Объявляет — size_t s;
449 Вызывает detail::check_tommath_result(mp_radix_size(const_cast< ::mp_int*>(&m_data), base, &s))
451 Объявляет — std::unique_ptr<char[]> a(new char[s + 1]);
452 Ветка препроцессора — #ifndef mp_to_binary
453   Вызывает detail::check_tommath_result(mp_toradix_n(const_cast< ::mp_int*>(&m_data), a.get(), base, s + 1))
454   Ветка препроцессора — #else
455     Объявляет — std::size_t written;
456     Вызывает detail::check_tommath_result(mp_to_radix(&m_data, a.get(), s + 1, &written, base))
458 Объявляет — std::string result = a.get();
459 Если (f & std::ios_base::uppercase)
460   Цикл — for (size_t i = 0; i < result.length(); ++i)
461     Записывает в result[i] значение std::toupper(result[i])
462 Если ((base != 10) && (f & std::ios_base::showbase))
464   Объявляет — int pos = result[0] == '-' ? 1 : 0;
465   Объявляет — const char* pp = base == 8 ? "0" : (f & std::ios_base::uppercase) ? "0X" : "0x";
466   Вызывает result.insert(static_cast<std::string::size_type>(pos), pp)
468 Если ((f & std::ios_base::showpos) && (result[0] != '-'))
469   Вызывает result.insert(static_cast<std::string::size_type>(0), 1, '+')
470 Если (((f & std::ios_base::uppercase) == 0) && (base == 16))
472   Цикл — for (std::size_t i = 0; i < result.size(); ++i)
473     Записывает в result[i] значение std::tolower(result[i])
475 Возвращает result
```

<a id="sym-1703944"></a>

## boost::multiprecision::backends::tommath_int::~tommath_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 477 · function

```
boost::multiprecision::backends::tommath_int::~tommath_int()
```

AST · строки 477–481

```
479 Если (m_data.dp)
480   Вызывает mp_clear(&m_data)
```

<a id="sym-1703945"></a>

## boost::multiprecision::backends::tommath_int::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 482 · function

```
void boost::multiprecision::backends::tommath_int::negate()
```

AST · строки 482–486

```
484 Вызывает BOOST_MP_ASSERT(m_data.dp)
485 Вызывает detail::check_tommath_result(mp_neg(&m_data, &m_data))
```

<a id="sym-1703946"></a>

## boost::multiprecision::backends::tommath_int::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 487 · function

```
int boost::multiprecision::backends::tommath_int::compare(const tommath_int & o) const
```

AST · строки 487–491

```
489 Вызывает BOOST_MP_ASSERT(m_data.dp && o.m_data.dp)
490 Возвращает mp_cmp(const_cast< ::mp_int*>(&m_data), const_cast< ::mp_int*>(&o.m_data))
```

<a id="sym-1703947"></a>

## boost::multiprecision::backends::tommath_int::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 493 · function

```
int boost::multiprecision::backends::tommath_int::compare(V v) const
```

AST · строки 493–500

```
495 Объявляет — tommath_int d;
496 Объявляет — tommath_int t(*this);
497 Вызывает detail::check_tommath_result(mp_shrink(&t.data()))
498 Записывает в d значение v
499 Возвращает t.compare(d)
```

<a id="sym-1703948"></a>

## boost::multiprecision::backends::tommath_int::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 501 · function

```
::mp_int & boost::multiprecision::backends::tommath_int::data()
```

Границы Ctags · строки 501–505

```
503 Вызывает BOOST_MP_ASSERT(m_data.dp)
504 Возвращает m_data
```

<a id="sym-1703949"></a>

## boost::multiprecision::backends::tommath_int::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 506 · function

```
const::mp_int & boost::multiprecision::backends::tommath_int::data() const
```

Границы Ctags · строки 506–510

```
508 Вызывает BOOST_MP_ASSERT(m_data.dp)
509 Возвращает m_data
```

<a id="sym-1703950"></a>

## boost::multiprecision::backends::tommath_int::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 511 · function

```
void boost::multiprecision::backends::tommath_int::swap(tommath_int & o)
```

AST · строки 511–514

```
513 Вызывает mp_exch(&m_data, &o.data())
```

<a id="sym-1703951"></a>

## boost::multiprecision::backends::eval_get_sign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 530 · prototype

```
int boost::multiprecision::backends::eval_get_sign(const tommath_int & val)
```

[Разбор связанной реализации](symbols-1704.md#sym-1703972)

<a id="sym-1703952"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 532 · function

```
void boost::multiprecision::backends::eval_add(tommath_int & t,const tommath_int & o)
```

AST · строки 532–535

```
534 Вызывает detail::check_tommath_result(mp_add(&t.data(), const_cast< ::mp_int*>(&o.data()), &t.data()))
```

<a id="sym-1703953"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 536 · function

```
void boost::multiprecision::backends::eval_subtract(tommath_int & t,const tommath_int & o)
```

AST · строки 536–539

```
538 Вызывает detail::check_tommath_result(mp_sub(&t.data(), const_cast< ::mp_int*>(&o.data()), &t.data()))
```

<a id="sym-1703954"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 540 · function

```
void boost::multiprecision::backends::eval_multiply(tommath_int & t,const tommath_int & o)
```

AST · строки 540–543

```
542 Вызывает detail::check_tommath_result(mp_mul(&t.data(), const_cast< ::mp_int*>(&o.data()), &t.data()))
```

<a id="sym-1703955"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 544 · function

```
void boost::multiprecision::backends::eval_divide(tommath_int & t,const tommath_int & o)
```

AST · строки 544–551

```
546 Объявляет — using default_ops::eval_is_zero;
547 Объявляет — tommath_int temp;
548 Если (eval_is_zero(o))
549   Вызывает BOOST_MP_THROW_EXCEPTION(std::overflow_error("Integer division by zero"))
550 Вызывает detail::check_tommath_result(mp_div(&t.data(), const_cast< ::mp_int*>(&o.data()), &t.data(), &temp.data()))
```

<a id="sym-1703956"></a>

## boost::multiprecision::backends::eval_modulus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 552 · function

```
void boost::multiprecision::backends::eval_modulus(tommath_int & t,const tommath_int & o)
```

AST · строки 552–570

```
554 Объявляет — using default_ops::eval_is_zero;
555 Если (eval_is_zero(o))
556   Вызывает BOOST_MP_THROW_EXCEPTION(std::overflow_error("Integer division by zero"))
557 Объявляет — bool neg = eval_get_sign(t) < 0;
558 Объявляет — bool neg2 = eval_get_sign(o) < 0;
559 Вызывает detail::check_tommath_result(mp_mod(&t.data(), const_cast< ::mp_int*>(&o.data()), &t.data()))
560 Если ((neg != neg2) && (eval_get_sign(t) != 0))
562   Вызывает t.negate()
563   Вызывает detail::check_tommath_result(mp_add(&t.data(), const_cast< ::mp_int*>(&o.data()), &t.data()))
564   Вызывает t.negate()
566 Иначе
566   Если (neg && (t.compare(o) == 0))
568     Вызывает mp_zero(&t.data())
```

<a id="sym-1703957"></a>

## boost::multiprecision::backends::eval_left_shift

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 572 · function

```
void boost::multiprecision::backends::eval_left_shift(tommath_int & t,UI i)
```

AST · строки 572–575

```
574 Вызывает detail::check_tommath_result(mp_mul_2d(&t.data(), static_cast<unsigned>(i), &t.data()))
```

<a id="sym-1703958"></a>

## boost::multiprecision::backends::eval_right_shift

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 577 · function

```
void boost::multiprecision::backends::eval_right_shift(tommath_int & t,UI i)
```

AST · строки 577–588

```
579 Объявляет — using default_ops::eval_decrement;
580 Объявляет — using default_ops::eval_increment;
581 Объявляет — bool neg = eval_get_sign(t) < 0;
582 Объявляет — tommath_int d;
583 Если (neg)
584   Вызывает eval_increment(t)
585 Вызывает detail::check_tommath_result(mp_div_2d(&t.data(), static_cast<unsigned>(i), &t.data(), &d.data()))
586 Если (neg)
587   Вызывает eval_decrement(t)
```

<a id="sym-1703959"></a>

## boost::multiprecision::backends::eval_left_shift

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 590 · function

```
void boost::multiprecision::backends::eval_left_shift(tommath_int & t,const tommath_int & v,UI i)
```

AST · строки 590–593

```
592 Вызывает detail::check_tommath_result(mp_mul_2d(const_cast< ::mp_int*>(&v.data()), static_cast<unsigned>(i), &t.data()))
```

<a id="sym-1703960"></a>

## boost::multiprecision::backends::eval_bitwise_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 602 · function

```
void boost::multiprecision::backends::eval_bitwise_and(tommath_int & result,const tommath_int & v)
```

AST · строки 602–607

```
604 Вызывает BOOST_MP_TOMMATH_BIT_OP_CHECK(result)
605 Вызывает BOOST_MP_TOMMATH_BIT_OP_CHECK(v)
606 Вызывает detail::check_tommath_result(mp_and(&result.data(), const_cast< ::mp_int*>(&v.data()), &result.data()))
```

<a id="sym-1703961"></a>

## boost::multiprecision::backends::eval_bitwise_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 609 · function

```
void boost::multiprecision::backends::eval_bitwise_or(tommath_int & result,const tommath_int & v)
```

AST · строки 609–614

```
611 Вызывает BOOST_MP_TOMMATH_BIT_OP_CHECK(result)
612 Вызывает BOOST_MP_TOMMATH_BIT_OP_CHECK(v)
613 Вызывает detail::check_tommath_result(mp_or(&result.data(), const_cast< ::mp_int*>(&v.data()), &result.data()))
```

<a id="sym-1703962"></a>

## boost::multiprecision::backends::eval_bitwise_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 616 · function

```
void boost::multiprecision::backends::eval_bitwise_xor(tommath_int & result,const tommath_int & v)
```

AST · строки 616–621

```
618 Вызывает BOOST_MP_TOMMATH_BIT_OP_CHECK(result)
619 Вызывает BOOST_MP_TOMMATH_BIT_OP_CHECK(v)
620 Вызывает detail::check_tommath_result(mp_xor(&result.data(), const_cast< ::mp_int*>(&v.data()), &result.data()))
```

<a id="sym-1703963"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 623 · function

```
void boost::multiprecision::backends::eval_add(tommath_int & t,const tommath_int & p,const tommath_int & o)
```

AST · строки 623–626

```
625 Вызывает detail::check_tommath_result(mp_add(const_cast< ::mp_int*>(&p.data()), const_cast< ::mp_int*>(&o.data()), &t.data()))
```

<a id="sym-1703964"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 627 · function

```
void boost::multiprecision::backends::eval_subtract(tommath_int & t,const tommath_int & p,const tommath_int & o)
```

AST · строки 627–630

```
629 Вызывает detail::check_tommath_result(mp_sub(const_cast< ::mp_int*>(&p.data()), const_cast< ::mp_int*>(&o.data()), &t.data()))
```

<a id="sym-1703965"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 631 · function

```
void boost::multiprecision::backends::eval_multiply(tommath_int & t,const tommath_int & p,const tommath_int & o)
```

AST · строки 631–634

```
633 Вызывает detail::check_tommath_result(mp_mul(const_cast< ::mp_int*>(&p.data()), const_cast< ::mp_int*>(&o.data()), &t.data()))
```

<a id="sym-1703966"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 635 · function

```
void boost::multiprecision::backends::eval_divide(tommath_int & t,const tommath_int & p,const tommath_int & o)
```

AST · строки 635–642

```
637 Объявляет — using default_ops::eval_is_zero;
638 Объявляет — tommath_int d;
639 Если (eval_is_zero(o))
640   Вызывает BOOST_MP_THROW_EXCEPTION(std::overflow_error("Integer division by zero"))
641 Вызывает detail::check_tommath_result(mp_div(const_cast< ::mp_int*>(&p.data()), const_cast< ::mp_int*>(&o.data()), &t.data(), &d.data()))
```

<a id="sym-1703967"></a>

## boost::multiprecision::backends::eval_modulus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 643 · function

```
void boost::multiprecision::backends::eval_modulus(tommath_int & t,const tommath_int & p,const tommath_int & o)
```

AST · строки 643–661

```
645 Объявляет — using default_ops::eval_is_zero;
646 Если (eval_is_zero(o))
647   Вызывает BOOST_MP_THROW_EXCEPTION(std::overflow_error("Integer division by zero"))
648 Объявляет — bool neg = eval_get_sign(p) < 0;
649 Объявляет — bool neg2 = eval_get_sign(o) < 0;
650 Вызывает detail::check_tommath_result(mp_mod(const_cast< ::mp_int*>(&p.data()), const_cast< ::mp_int*>(&o.data()), &t.data()))
651 Если ((neg != neg2) && (eval_get_sign(t) != 0))
653   Вызывает t.negate()
654   Вызывает detail::check_tommath_result(mp_add(&t.data(), const_cast< ::mp_int*>(&o.data()), &t.data()))
655   Вызывает t.negate()
657 Иначе
657   Если (neg && (t.compare(o) == 0))
659     Вызывает mp_zero(&t.data())
```

<a id="sym-1703968"></a>

## boost::multiprecision::backends::eval_bitwise_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 663 · function

```
void boost::multiprecision::backends::eval_bitwise_and(tommath_int & result,const tommath_int & u,const tommath_int & v)
```

AST · строки 663–668

```
665 Вызывает BOOST_MP_TOMMATH_BIT_OP_CHECK(u)
666 Вызывает BOOST_MP_TOMMATH_BIT_OP_CHECK(v)
667 Вызывает detail::check_tommath_result(mp_and(const_cast< ::mp_int*>(&u.data()), const_cast< ::mp_int*>(&v.data()), &result.data()))
```

<a id="sym-1703969"></a>

## boost::multiprecision::backends::eval_bitwise_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 670 · function

```
void boost::multiprecision::backends::eval_bitwise_or(tommath_int & result,const tommath_int & u,const tommath_int & v)
```

AST · строки 670–675

```
672 Вызывает BOOST_MP_TOMMATH_BIT_OP_CHECK(u)
673 Вызывает BOOST_MP_TOMMATH_BIT_OP_CHECK(v)
674 Вызывает detail::check_tommath_result(mp_or(const_cast< ::mp_int*>(&u.data()), const_cast< ::mp_int*>(&v.data()), &result.data()))
```

<a id="sym-1703970"></a>

## boost::multiprecision::backends::eval_bitwise_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 677 · function

```
void boost::multiprecision::backends::eval_bitwise_xor(tommath_int & result,const tommath_int & u,const tommath_int & v)
```

AST · строки 677–682

```
679 Вызывает BOOST_MP_TOMMATH_BIT_OP_CHECK(u)
680 Вызывает BOOST_MP_TOMMATH_BIT_OP_CHECK(v)
681 Вызывает detail::check_tommath_result(mp_xor(const_cast< ::mp_int*>(&u.data()), const_cast< ::mp_int*>(&v.data()), &result.data()))
```

<a id="sym-1703971"></a>

## boost::multiprecision::backends::eval_is_zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 713 · function

```
bool boost::multiprecision::backends::eval_is_zero(const tommath_int & val)
```

AST · строки 713–716

```
715 Возвращает mp_iszero(&val.data())
```

<a id="sym-1703972"></a>

## boost::multiprecision::backends::eval_get_sign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 717 · function

```
int boost::multiprecision::backends::eval_get_sign(const tommath_int & val)
```

AST · строки 717–724

```
719 Ветка препроцессора — #ifndef mp_isneg
720   Возвращает mp_iszero(&val.data()) ? 0 : SIGN(&val.data()) ? -1 : 1
721   Ветка препроцессора — #else
722     Возвращает mp_iszero(&val.data()) ? 0 : mp_isneg(&val.data()) ? -1 : 1
```

<a id="sym-1703973"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 726 · function

```
void boost::multiprecision::backends::eval_convert_to(unsigned long long * result,const tommath_int & val)
```

AST · строки 726–737

```
728 Если (mp_isneg(&val.data()))
730   Вызывает BOOST_MP_THROW_EXCEPTION(std::range_error("Converting negative arbitrary precision value to unsigned."))
732 Ветка препроцессора — #ifdef MP_DEPRECATED
733   Записывает в *result значение mp_get_ull(&val.data())
734   Ветка препроцессора — #else
735     Записывает в *result значение mp_get_long_long(const_cast<mp_int*>(&val.data()))
```

<a id="sym-1703974"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 739 · function

```
void boost::multiprecision::backends::eval_convert_to(long long * result,const tommath_int & val)
```

AST · строки 739–755

```
741 Если (!mp_iszero(&val.data()) && (mp_count_bits(const_cast<::mp_int*>(&val.data())) > std::numeric_limits<long long>::digits))
743   Записывает в *result значение mp_isneg(&val.data()) ? (std::numeric_limits<long long>::min)() : (std::numeric_limits<long long>::max)()
744   Завершает вызов без значения
746 Ветка препроцессора — #ifdef MP_DEPRECATED
747   Объявляет — unsigned long long r = mp_get_mag_ull(&val.data());
748   Ветка препроцессора — #else
749     Объявляет — unsigned long long r = mp_get_long_long(const_cast<mp_int*>(&val.data()));
751 Если (mp_isneg(&val.data()))
752   Записывает в *result значение -static_cast<long long>(r)
753 Иначе
754   Записывает в *result значение r
```

<a id="sym-1703975"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 758 · function

```
void boost::multiprecision::backends::eval_convert_to(uint128_type * result,const tommath_int & val)
```

AST · строки 758–791

```
760 Ветка препроцессора — #ifdef MP_DEPRECATED
761   Если (mp_ubin_size(&val.data()) > sizeof(uint128_type))
763     Записывает в *result значение ~static_cast<uint128_type>(0)
764     Завершает вызов без значения
766   Объявляет — unsigned char buf[sizeof(uint128_type)];
767   Объявляет — std::size_t len;
768   Вызывает detail::check_tommath_result(mp_to_ubin(&val.data(), buf, sizeof(buf), &len))
769   Записывает в *result значение 0
770   Цикл — for (std::size_t i = 0; i < len; ++i)
772     Обновляет *result операцией <<= с CHAR_BIT
773     Обновляет *result операцией |= с buf[i]
775   Ветка препроцессора — #else
776     Объявляет — std::size_t len = mp_unsigned_bin_size(const_cast<mp_int*>(&val.data()));
777     Если (len > sizeof(uint128_type))
779       Записывает в *result значение ~static_cast<uint128_type>(0)
780       Завершает вызов без значения
782     Объявляет — unsigned char buf[sizeof(uint128_type)];
783     Вызывает detail::check_tommath_result(mp_to_unsigned_bin(const_cast<mp_int*>(&val.data()), buf))
784     Записывает в *result значение 0
785     Цикл — for (std::size_t i = 0; i < len; ++i)
787       Обновляет *result операцией <<= с CHAR_BIT
788       Обновляет *result операцией |= с buf[i]
```

<a id="sym-1703976"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 792 · function

```
void boost::multiprecision::backends::eval_convert_to(int128_type * result,const tommath_int & val)
```

AST · строки 792–800

```
794 Объявляет — uint128_type r;
795 Вызывает eval_convert_to(&r, val)
796 Если (mp_isneg(&val.data()))
797   Записывает в *result значение -static_cast<int128_type>(r)
798 Иначе
799   Записывает в *result значение r
```

<a id="sym-1703977"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 803 · function

```
void boost::multiprecision::backends::eval_convert_to(float128_type * result,const tommath_int & val)
```

AST · строки 803–806

```
805 Записывает в *result значение float128_procs::strtoflt128(val.str(0, std::ios_base::scientific).c_str(), nullptr)
```

<a id="sym-1703978"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 808 · function

```
void boost::multiprecision::backends::eval_convert_to(long double * result,const tommath_int & val)
```

AST · строки 808–811

```
810 Записывает в *result значение std::strtold(val.str(0, std::ios_base::scientific).c_str(), nullptr)
```

<a id="sym-1703979"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 812 · function

```
void boost::multiprecision::backends::eval_convert_to(double * result,const tommath_int & val)
```

AST · строки 812–815

```
814 Записывает в *result значение std::strtod(val.str(0, std::ios_base::scientific).c_str(), nullptr)
```

<a id="sym-1703980"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 816 · function

```
void boost::multiprecision::backends::eval_convert_to(float * result,const tommath_int & val)
```

AST · строки 816–819

```
818 Записывает в *result значение std::strtof(val.str(0, std::ios_base::scientific).c_str(), nullptr)
```

<a id="sym-1703981"></a>

## boost::multiprecision::backends::eval_abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 822 · function

```
void boost::multiprecision::backends::eval_abs(tommath_int & result,const tommath_int & val)
```

AST · строки 822–825

```
824 Вызывает detail::check_tommath_result(mp_abs(const_cast< ::mp_int*>(&val.data()), &result.data()))
```

<a id="sym-1703982"></a>

## boost::multiprecision::backends::eval_gcd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 826 · function

```
void boost::multiprecision::backends::eval_gcd(tommath_int & result,const tommath_int & a,const tommath_int & b)
```

AST · строки 826–829

```
828 Вызывает detail::check_tommath_result(mp_gcd(const_cast< ::mp_int*>(&a.data()), const_cast< ::mp_int*>(&b.data()), const_cast< ::mp_int*>(&result.data())))
```

<a id="sym-1703983"></a>

## boost::multiprecision::backends::eval_lcm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 830 · function

```
void boost::multiprecision::backends::eval_lcm(tommath_int & result,const tommath_int & a,const tommath_int & b)
```

AST · строки 830–833

```
832 Вызывает detail::check_tommath_result(mp_lcm(const_cast< ::mp_int*>(&a.data()), const_cast< ::mp_int*>(&b.data()), const_cast< ::mp_int*>(&result.data())))
```

<a id="sym-1703984"></a>

## boost::multiprecision::backends::eval_powm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 834 · function

```
void boost::multiprecision::backends::eval_powm(tommath_int & result,const tommath_int & base,const tommath_int & p,const tommath_int & m)
```

AST · строки 834–841

```
836 Если (eval_get_sign(p) < 0)
838   Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error("powm requires a positive exponent."))
840 Вызывает detail::check_tommath_result(mp_exptmod(const_cast< ::mp_int*>(&base.data()), const_cast< ::mp_int*>(&p.data()), const_cast< ::mp_int*>(&m.data()), &result.data()))
```

<a id="sym-1703985"></a>

## boost::multiprecision::backends::eval_qr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 843 · function

```
void boost::multiprecision::backends::eval_qr(const tommath_int & x,const tommath_int & y,tommath_int & q,tommath_int & r)
```

AST · строки 843–847

```
846 Вызывает detail::check_tommath_result(mp_div(const_cast< ::mp_int*>(&x.data()), const_cast< ::mp_int*>(&y.data()), &q.data(), &r.data()))
```

<a id="sym-1703986"></a>

## boost::multiprecision::backends::eval_lsb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 849 · function

```
std::size_t boost::multiprecision::backends::eval_lsb(const tommath_int & val)
```

AST · строки 849–861

```
851 Объявляет — int c = eval_get_sign(val);
852 Если (c == 0)
854   Вызывает BOOST_MP_THROW_EXCEPTION(std::domain_error("No bits were set in the operand."))
856 Если (c < 0)
858   Вызывает BOOST_MP_THROW_EXCEPTION(std::domain_error("Testing individual bits in negative values is not supported - results are undefined."))
860 Возвращает mp_cnt_lsb(const_cast< ::mp_int*>(&val.data()))
```

<a id="sym-1703987"></a>

## boost::multiprecision::backends::eval_msb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 863 · function

```
std::size_t boost::multiprecision::backends::eval_msb(const tommath_int & val)
```

AST · строки 863–875

```
865 Объявляет — int c = eval_get_sign(val);
866 Если (c == 0)
868   Вызывает BOOST_MP_THROW_EXCEPTION(std::domain_error("No bits were set in the operand."))
870 Если (c < 0)
872   Вызывает BOOST_MP_THROW_EXCEPTION(std::domain_error("Testing individual bits in negative values is not supported - results are undefined."))
874 Возвращает mp_count_bits(const_cast< ::mp_int*>(&val.data())) - 1
```

<a id="sym-1703988"></a>

## boost::multiprecision::backends::eval_integer_modulus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 878 · function

```
std::enable_if<boost::multiprecision::detail::is_unsigned<Integer>::value,Integer>::type boost::multiprecision::backends::eval_integer_modulus(const tommath_int & x,Integer val)
```

AST · строки 878–895

```
880 Ветка препроцессора — #ifndef MP_DIGIT_BIT
881   Объявляет — constexpr const mp_digit m = (static_cast<mp_digit>(1) << DIGIT_BIT) - 1;
882   Ветка препроцессора — #else
883     Объявляет — constexpr const mp_digit m = (static_cast<mp_digit>(1) << MP_DIGIT_BIT) - 1;
885 Если (val <= m)
887   Объявляет — mp_digit d;
888   Вызывает detail::check_tommath_result(mp_mod_d(const_cast< ::mp_int*>(&x.data()), static_cast<mp_digit>(val), &d))
889   Возвращает d
891 Иначе
893   Возвращает default_ops::eval_integer_modulus(x, val)
```

<a id="sym-1703989"></a>

## boost::multiprecision::backends::eval_integer_modulus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 897 · function

```
boost::multiprecision::backends::eval_integer_modulus(const tommath_int & x,Integer val)
```

AST · строки 897–900

```
899 Возвращает eval_integer_modulus(x, boost::multiprecision::detail::unsigned_abs(val))
```

<a id="sym-1703990"></a>

## boost::multiprecision::backends::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 902 · function

```
std::size_t boost::multiprecision::backends::hash_value(const tommath_int & val)
```

AST · строки 902–910

```
904 Объявляет — std::size_t result = 0;
905 Объявляет — std::size_t len = val.data().used;
906 Цикл — for (std::size_t i = 0; i < len; ++i)
907   Вызывает boost::multiprecision::detail::hash_combine(result, val.data().dp[i])
908 Вызывает boost::multiprecision::detail::hash_combine(result, val.data().sign)
909 Возвращает result
```

<a id="sym-1703991"></a>

## std::numeric_limits::number_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 934 · function

```
std::numeric_limits::number_type(min)
```

Возвращает результат number_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 934–937

```
936 Возвращает number_type()
```

<a id="sym-1703992"></a>

## std::numeric_limits::number_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 938 · function

```
std::numeric_limits::number_type(max)
```

Возвращает результат number_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 938–941

```
940 Возвращает number_type()
```

<a id="sym-1703993"></a>

## std::numeric_limits::lowest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 942 · function

```
number_type std::numeric_limits::lowest()
```

AST · строки 942–942

```
942 Возвращает (min)()
```

<a id="sym-1703994"></a>

## std::numeric_limits::epsilon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 950 · function

```
number_type std::numeric_limits::epsilon()
```

Возвращает результат number_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 950–950

```
950 Возвращает number_type()
```

<a id="sym-1703995"></a>

## std::numeric_limits::round_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 951 · function

```
number_type std::numeric_limits::round_error()
```

Возвращает результат number_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 951–951

```
951 Возвращает number_type()
```

<a id="sym-1703996"></a>

## std::numeric_limits::infinity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 968 · function

```
number_type std::numeric_limits::infinity()
```

Возвращает результат number_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 968–968

```
968 Возвращает number_type()
```

<a id="sym-1703997"></a>

## std::numeric_limits::quiet_NaN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 969 · function

```
number_type std::numeric_limits::quiet_NaN()
```

Возвращает результат number_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 969–969

```
969 Возвращает number_type()
```

<a id="sym-1703998"></a>

## std::numeric_limits::signaling_NaN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 970 · function

```
number_type std::numeric_limits::signaling_NaN()
```

Возвращает результат number_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 970–970

```
970 Возвращает number_type()
```

<a id="sym-1703999"></a>

## std::numeric_limits::denorm_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/tommath.hpp, строка 971 · function

```
number_type std::numeric_limits::denorm_min()
```

Возвращает результат number_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 971–971

```
971 Возвращает number_type()
```

<a id="sym-1704000"></a>

## boost::multiprecision::detail::is_explicitly_convertible_imp::selector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/traits/explicit_conversion.hpp, строка 50 · prototype

```
int boost::multiprecision::detail::is_explicitly_convertible_imp::selector(dummy_size<static_cast<unsigned int> (sizeof (new T1 (std::declval<S1> ())))> *)
```

Реализация для этой записи пока не установлена.

