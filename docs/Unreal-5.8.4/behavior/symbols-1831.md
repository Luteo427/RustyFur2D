# Записи 1830001–1831000

[По модулям](README.md) · [Предыдущий том](symbols-1830.md) · [Следующий том](symbols-1832.md)

<a id="sym-1830001"></a>

## Matrix44::operator +=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 3717 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Matrix44<T> & Matrix44::operator +=(const Matrix44<T> & v)
```

AST · строки 3717–3737

```
3719 Обновляет x[0][0] операцией += с v.x[0][0]
3720 Обновляет x[0][1] операцией += с v.x[0][1]
3721 Обновляет x[0][2] операцией += с v.x[0][2]
3722 Обновляет x[0][3] операцией += с v.x[0][3]
3723 Обновляет x[1][0] операцией += с v.x[1][0]
3724 Обновляет x[1][1] операцией += с v.x[1][1]
3725 Обновляет x[1][2] операцией += с v.x[1][2]
3726 Обновляет x[1][3] операцией += с v.x[1][3]
3727 Обновляет x[2][0] операцией += с v.x[2][0]
3728 Обновляет x[2][1] операцией += с v.x[2][1]
3729 Обновляет x[2][2] операцией += с v.x[2][2]
3730 Обновляет x[2][3] операцией += с v.x[2][3]
3731 Обновляет x[3][0] операцией += с v.x[3][0]
3732 Обновляет x[3][1] операцией += с v.x[3][1]
3733 Обновляет x[3][2] операцией += с v.x[3][2]
3734 Обновляет x[3][3] операцией += с v.x[3][3]
3736 Возвращает *this
```

<a id="sym-1830002"></a>

## Matrix44::operator +=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 3741 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Matrix44<T> & Matrix44::operator +=(T a)
```

AST · строки 3741–3761

```
3743 Обновляет x[0][0] операцией += с a
3744 Обновляет x[0][1] операцией += с a
3745 Обновляет x[0][2] операцией += с a
3746 Обновляет x[0][3] операцией += с a
3747 Обновляет x[1][0] операцией += с a
3748 Обновляет x[1][1] операцией += с a
3749 Обновляет x[1][2] операцией += с a
3750 Обновляет x[1][3] операцией += с a
3751 Обновляет x[2][0] операцией += с a
3752 Обновляет x[2][1] операцией += с a
3753 Обновляет x[2][2] операцией += с a
3754 Обновляет x[2][3] операцией += с a
3755 Обновляет x[3][0] операцией += с a
3756 Обновляет x[3][1] операцией += с a
3757 Обновляет x[3][2] операцией += с a
3758 Обновляет x[3][3] операцией += с a
3760 Возвращает *this
```

<a id="sym-1830003"></a>

## Matrix44::operator +

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 3765 · function

```
IMATH_HOSTDEVICE Matrix44<T> Matrix44::operator +(const Matrix44<T> & v) const
```

AST · строки 3765–3784

```
3767 Возвращает Matrix44 ( x[0][0] + v.x[0][0], x[0][1] + v.x[0][1], x[0][2] + v.x[0][2], x[0][3] + v.x[0][3], x[1][0] + v.x[1][0], x[1][1] + v.x[1][1], x[1][2] + v.x[1][2], x[1][3] + v.x[1][3], x[2][0] + v.x[2][0], x[2][1] + v.x[2][1], x[2][2] + v.x[2][2], x[2][3] + v.x[2][3], x[3][0] + v.x[3][0], x[3][1] + v.x[3][1], x[3][2] + v.x[3][2], x[3][3] + v.x[3][3])
```

<a id="sym-1830004"></a>

## Matrix44::operator -=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 3788 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Matrix44<T> & Matrix44::operator -=(const Matrix44<T> & v)
```

AST · строки 3788–3808

```
3790 Обновляет x[0][0] операцией -= с v.x[0][0]
3791 Обновляет x[0][1] операцией -= с v.x[0][1]
3792 Обновляет x[0][2] операцией -= с v.x[0][2]
3793 Обновляет x[0][3] операцией -= с v.x[0][3]
3794 Обновляет x[1][0] операцией -= с v.x[1][0]
3795 Обновляет x[1][1] операцией -= с v.x[1][1]
3796 Обновляет x[1][2] операцией -= с v.x[1][2]
3797 Обновляет x[1][3] операцией -= с v.x[1][3]
3798 Обновляет x[2][0] операцией -= с v.x[2][0]
3799 Обновляет x[2][1] операцией -= с v.x[2][1]
3800 Обновляет x[2][2] операцией -= с v.x[2][2]
3801 Обновляет x[2][3] операцией -= с v.x[2][3]
3802 Обновляет x[3][0] операцией -= с v.x[3][0]
3803 Обновляет x[3][1] операцией -= с v.x[3][1]
3804 Обновляет x[3][2] операцией -= с v.x[3][2]
3805 Обновляет x[3][3] операцией -= с v.x[3][3]
3807 Возвращает *this
```

<a id="sym-1830005"></a>

## Matrix44::operator -=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 3812 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Matrix44<T> & Matrix44::operator -=(T a)
```

AST · строки 3812–3832

```
3814 Обновляет x[0][0] операцией -= с a
3815 Обновляет x[0][1] операцией -= с a
3816 Обновляет x[0][2] операцией -= с a
3817 Обновляет x[0][3] операцией -= с a
3818 Обновляет x[1][0] операцией -= с a
3819 Обновляет x[1][1] операцией -= с a
3820 Обновляет x[1][2] операцией -= с a
3821 Обновляет x[1][3] операцией -= с a
3822 Обновляет x[2][0] операцией -= с a
3823 Обновляет x[2][1] операцией -= с a
3824 Обновляет x[2][2] операцией -= с a
3825 Обновляет x[2][3] операцией -= с a
3826 Обновляет x[3][0] операцией -= с a
3827 Обновляет x[3][1] операцией -= с a
3828 Обновляет x[3][2] операцией -= с a
3829 Обновляет x[3][3] операцией -= с a
3831 Возвращает *this
```

<a id="sym-1830006"></a>

## Matrix44::operator -

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 3836 · function

```
IMATH_HOSTDEVICE Matrix44<T> Matrix44::operator -(const Matrix44<T> & v) const
```

AST · строки 3836–3855

```
3838 Возвращает Matrix44 ( x[0][0] - v.x[0][0], x[0][1] - v.x[0][1], x[0][2] - v.x[0][2], x[0][3] - v.x[0][3], x[1][0] - v.x[1][0], x[1][1] - v.x[1][1], x[1][2] - v.x[1][2], x[1][3] - v.x[1][3], x[2][0] - v.x[2][0], x[2][1] - v.x[2][1], x[2][2] - v.x[2][2], x[2][3] - v.x[2][3], x[3][0] - v.x[3][0], x[3][1] - v.x[3][1], x[3][2] - v.x[3][2], x[3][3] - v.x[3][3])
```

<a id="sym-1830007"></a>

## Matrix44::operator -

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 3859 · function

```
IMATH_HOSTDEVICE Matrix44<T> Matrix44::operator -() const
```

AST · строки 3859–3878

```
3861 Возвращает Matrix44 ( -x[0][0], -x[0][1], -x[0][2], -x[0][3], -x[1][0], -x[1][1], -x[1][2], -x[1][3], -x[2][0], -x[2][1], -x[2][2], -x[2][3], -x[3][0], -x[3][1], -x[3][2], -x[3][3])
```

<a id="sym-1830008"></a>

## Matrix44::negate

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 3882 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Matrix44<T> & Matrix44::negate()
```

AST · строки 3882–3902

```
3884 Записывает в x[0][0] значение -x[0][0]
3885 Записывает в x[0][1] значение -x[0][1]
3886 Записывает в x[0][2] значение -x[0][2]
3887 Записывает в x[0][3] значение -x[0][3]
3888 Записывает в x[1][0] значение -x[1][0]
3889 Записывает в x[1][1] значение -x[1][1]
3890 Записывает в x[1][2] значение -x[1][2]
3891 Записывает в x[1][3] значение -x[1][3]
3892 Записывает в x[2][0] значение -x[2][0]
3893 Записывает в x[2][1] значение -x[2][1]
3894 Записывает в x[2][2] значение -x[2][2]
3895 Записывает в x[2][3] значение -x[2][3]
3896 Записывает в x[3][0] значение -x[3][0]
3897 Записывает в x[3][1] значение -x[3][1]
3898 Записывает в x[3][2] значение -x[3][2]
3899 Записывает в x[3][3] значение -x[3][3]
3901 Возвращает *this
```

<a id="sym-1830009"></a>

## Matrix44::operator *=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 3906 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Matrix44<T> & Matrix44::operator *=(T a)
```

AST · строки 3906–3926

```
3908 Обновляет x[0][0] операцией *= с a
3909 Обновляет x[0][1] операцией *= с a
3910 Обновляет x[0][2] операцией *= с a
3911 Обновляет x[0][3] операцией *= с a
3912 Обновляет x[1][0] операцией *= с a
3913 Обновляет x[1][1] операцией *= с a
3914 Обновляет x[1][2] операцией *= с a
3915 Обновляет x[1][3] операцией *= с a
3916 Обновляет x[2][0] операцией *= с a
3917 Обновляет x[2][1] операцией *= с a
3918 Обновляет x[2][2] операцией *= с a
3919 Обновляет x[2][3] операцией *= с a
3920 Обновляет x[3][0] операцией *= с a
3921 Обновляет x[3][1] операцией *= с a
3922 Обновляет x[3][2] операцией *= с a
3923 Обновляет x[3][3] операцией *= с a
3925 Возвращает *this
```

<a id="sym-1830010"></a>

## Matrix44::operator *

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 3930 · function

```
IMATH_HOSTDEVICE Matrix44<T> Matrix44::operator *(T a) const
```

AST · строки 3930–3949

```
3932 Возвращает Matrix44 ( x[0][0] * a, x[0][1] * a, x[0][2] * a, x[0][3] * a, x[1][0] * a, x[1][1] * a, x[1][2] * a, x[1][3] * a, x[2][0] * a, x[2][1] * a, x[2][2] * a, x[2][3] * a, x[3][0] * a, x[3][1] * a, x[3][2] * a, x[3][3] * a)
```

<a id="sym-1830011"></a>

## operator *

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 3954 · function

```
IMATH_HOSTDEVICE Matrix44<T> operator *(T a,const Matrix44<T> & v)
```

AST · строки 3954–3957

```
3956 Возвращает v * a
```

<a id="sym-1830012"></a>

## Matrix44::multiply

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 3961 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 Matrix44<T> Matrix44::multiply(const Matrix44 & a,const Matrix44 & b)
```

AST · строки 3961–4035

```
3963 Объявляет — const auto a00 = a.x[0][0];
3964 Объявляет — const auto a01 = a.x[0][1];
3965 Объявляет — const auto a02 = a.x[0][2];
3966 Объявляет — const auto a03 = a.x[0][3];
3968 Объявляет — const auto c00 = a00 * b.x[0][0] + a01 * b.x[1][0] + a02 * b.x[2][0] + a03 * b.x[3][0];
3970 Объявляет — const auto c01 = a00 * b.x[0][1] + a01 * b.x[1][1] + a02 * b.x[2][1] + a03 * b.x[3][1];
3972 Объявляет — const auto c02 = a00 * b.x[0][2] + a01 * b.x[1][2] + a02 * b.x[2][2] + a03 * b.x[3][2];
3974 Объявляет — const auto c03 = a00 * b.x[0][3] + a01 * b.x[1][3] + a02 * b.x[2][3] + a03 * b.x[3][3];
3977 Объявляет — const auto a10 = a.x[1][0];
3978 Объявляет — const auto a11 = a.x[1][1];
3979 Объявляет — const auto a12 = a.x[1][2];
3980 Объявляет — const auto a13 = a.x[1][3];
3982 Объявляет — const auto c10 = a10 * b.x[0][0] + a11 * b.x[1][0] + a12 * b.x[2][0] + a13 * b.x[3][0];
3984 Объявляет — const auto c11 = a10 * b.x[0][1] + a11 * b.x[1][1] + a12 * b.x[2][1] + a13 * b.x[3][1];
3986 Объявляет — const auto c12 = a10 * b.x[0][2] + a11 * b.x[1][2] + a12 * b.x[2][2] + a13 * b.x[3][2];
3988 Объявляет — const auto c13 = a10 * b.x[0][3] + a11 * b.x[1][3] + a12 * b.x[2][3] + a13 * b.x[3][3];
3991 Объявляет — const auto a20 = a.x[2][0];
3992 Объявляет — const auto a21 = a.x[2][1];
3993 Объявляет — const auto a22 = a.x[2][2];
3994 Объявляет — const auto a23 = a.x[2][3];
3996 Объявляет — const auto c20 = a20 * b.x[0][0] + a21 * b.x[1][0] + a22 * b.x[2][0] + a23 * b.x[3][0];
3998 Объявляет — const auto c21 = a20 * b.x[0][1] + a21 * b.x[1][1] + a22 * b.x[2][1] + a23 * b.x[3][1];
4000 Объявляет — const auto c22 = a20 * b.x[0][2] + a21 * b.x[1][2] + a22 * b.x[2][2] + a23 * b.x[3][2];
4002 Объявляет — const auto c23 = a20 * b.x[0][3] + a21 * b.x[1][3] + a22 * b.x[2][3] + a23 * b.x[3][3];
4005 Объявляет — const auto a30 = a.x[3][0];
4006 Объявляет — const auto a31 = a.x[3][1];
4007 Объявляет — const auto a32 = a.x[3][2];
4008 Объявляет — const auto a33 = a.x[3][3];
4010 Объявляет — const auto c30 = a30 * b.x[0][0] + a31 * b.x[1][0] + a32 * b.x[2][0] + a33 * b.x[3][0];
4012 Объявляет — const auto c31 = a30 * b.x[0][1] + a31 * b.x[1][1] + a32 * b.x[2][1] + a33 * b.x[3][1];
4014 Объявляет — const auto c32 = a30 * b.x[0][2] + a31 * b.x[1][2] + a32 * b.x[2][2] + a33 * b.x[3][2];
4016 Объявляет — const auto c33 = a30 * b.x[0][3] + a31 * b.x[1][3] + a32 * b.x[2][3] + a33 * b.x[3][3];
4018 Возвращает Matrix44 ( c00, c01, c02, c03, c10, c11, c12, c13, c20, c21, c22, c23, c30, c31, c32, c33)
```

<a id="sym-1830013"></a>

## Matrix44::operator *=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 4039 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Matrix44<T> & Matrix44::operator *=(const Matrix44<T> & v)
```

AST · строки 4039–4043

```
4041 Записывает в *this значение multiply (*this, v)
4042 Возвращает *this
```

<a id="sym-1830014"></a>

## Matrix44::operator *

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 4047 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 Matrix44<T> Matrix44::operator *(const Matrix44<T> & v) const
```

AST · строки 4047–4050

```
4049 Возвращает multiply (*this, v)
```

<a id="sym-1830015"></a>

## Matrix44::multiply

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 4054 · function

```
IMATH_HOSTDEVICE void Matrix44::multiply(const Matrix44<T> & a,const Matrix44<T> & b,Matrix44<T> & c)
```

AST · строки 4054–4058

```
4057 Записывает в c значение multiply (a, b)
```

<a id="sym-1830016"></a>

## Matrix44::multVecMatrix

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 4063 · function

```
IMATH_HOSTDEVICE void Matrix44::multVecMatrix(const Vec3<S> & src,Vec3<S> & dst) const
```

AST · строки 4063–4076

```
4066 Объявляет — S a, b, c, w;
4068 Записывает в a значение src.x * x[0][0] + src.y * x[1][0] + src.z * x[2][0] + x[3][0]
4069 Записывает в b значение src.x * x[0][1] + src.y * x[1][1] + src.z * x[2][1] + x[3][1]
4070 Записывает в c значение src.x * x[0][2] + src.y * x[1][2] + src.z * x[2][2] + x[3][2]
4071 Записывает в w значение src.x * x[0][3] + src.y * x[1][3] + src.z * x[2][3] + x[3][3]
4073 Записывает в dst.x значение a / w
4074 Записывает в dst.y значение b / w
4075 Записывает в dst.z значение c / w
```

<a id="sym-1830017"></a>

## Matrix44::multDirMatrix

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 4081 · function

```
IMATH_HOSTDEVICE void Matrix44::multDirMatrix(const Vec3<S> & src,Vec3<S> & dst) const
```

AST · строки 4081–4093

```
4084 Объявляет — S a, b, c;
4086 Записывает в a значение src.x * x[0][0] + src.y * x[1][0] + src.z * x[2][0]
4087 Записывает в b значение src.x * x[0][1] + src.y * x[1][1] + src.z * x[2][1]
4088 Записывает в c значение src.x * x[0][2] + src.y * x[1][2] + src.z * x[2][2]
4090 Записывает в dst.x значение a
4091 Записывает в dst.y значение b
4092 Записывает в dst.z значение c
```

<a id="sym-1830018"></a>

## Matrix44::operator /=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 4097 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Matrix44<T> & Matrix44::operator /=(T a)
```

AST · строки 4097–4117

```
4099 Обновляет x[0][0] операцией /= с a
4100 Обновляет x[0][1] операцией /= с a
4101 Обновляет x[0][2] операцией /= с a
4102 Обновляет x[0][3] операцией /= с a
4103 Обновляет x[1][0] операцией /= с a
4104 Обновляет x[1][1] операцией /= с a
4105 Обновляет x[1][2] операцией /= с a
4106 Обновляет x[1][3] операцией /= с a
4107 Обновляет x[2][0] операцией /= с a
4108 Обновляет x[2][1] операцией /= с a
4109 Обновляет x[2][2] операцией /= с a
4110 Обновляет x[2][3] операцией /= с a
4111 Обновляет x[3][0] операцией /= с a
4112 Обновляет x[3][1] операцией /= с a
4113 Обновляет x[3][2] операцией /= с a
4114 Обновляет x[3][3] операцией /= с a
4116 Возвращает *this
```

<a id="sym-1830019"></a>

## Matrix44::operator /

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 4121 · function

```
IMATH_HOSTDEVICE Matrix44<T> Matrix44::operator /(T a) const
```

AST · строки 4121–4140

```
4123 Возвращает Matrix44 ( x[0][0] / a, x[0][1] / a, x[0][2] / a, x[0][3] / a, x[1][0] / a, x[1][1] / a, x[1][2] / a, x[1][3] / a, x[2][0] / a, x[2][1] / a, x[2][2] / a, x[2][3] / a, x[3][0] / a, x[3][1] / a, x[3][2] / a, x[3][3] / a)
```

<a id="sym-1830020"></a>

## Matrix44::transpose

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 4144 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Matrix44<T> & Matrix44::transpose()
```

AST · строки 4144–4165

```
4146 Объявляет — Matrix44 tmp ( x[0][0], x[1][0], x[2][0], x[3][0], x[0][1], x[1][1], x[2][1], x[3][1], x[0][2], x[1][2], x[2][2], x[3][2], x[0][3], x[1][3], x[2][3], x[3][3]);
4163 Записывает в *this значение tmp
4164 Возвращает *this
```

<a id="sym-1830021"></a>

## Matrix44::transposed

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 4169 · function

```
IMATH_HOSTDEVICE Matrix44<T> Matrix44::transposed() const
```

AST · строки 4169–4188

```
4171 Возвращает Matrix44 ( x[0][0], x[1][0], x[2][0], x[3][0], x[0][1], x[1][1], x[2][1], x[3][1], x[0][2], x[1][2], x[2][2], x[3][2], x[0][3], x[1][3], x[2][3], x[3][3])
```

<a id="sym-1830022"></a>

## Matrix44::gjInvert

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 4192 · function

```
IMATH_CONSTEXPR14 const Matrix44<T> & Matrix44::gjInvert(bool singExc)
```

AST · строки 4192–4196

```
4194 Записывает в *this значение gjInverse (singExc)
4195 Возвращает *this
```

<a id="sym-1830023"></a>

## Matrix44::gjInvert

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 4200 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Matrix44<T> & Matrix44::gjInvert()
```

AST · строки 4200–4204

```
4202 Записывает в *this значение gjInverse ()
4203 Возвращает *this
```

<a id="sym-1830024"></a>

## Matrix44::gjInverse

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 4208 · function

```
Matrix44<T> Matrix44::gjInverse(bool singExc) const
```

AST · строки 4208–4306

```
4210 Объявляет — int i, j, k;
4211 Объявляет — Matrix44 s;
4212 Объявляет — Matrix44 t (*this);
4216 Цикл — for (i = 0; i < 3; i++)
4218   Объявляет — int pivot = i;
4220   Объявляет — T pivotsize = t.x[i][i];
4222   Если (pivotsize < 0)
4222     Записывает в pivotsize значение -pivotsize
4224   Цикл — for (j = i + 1; j < 4; j++)
4226     Объявляет — T tmp = t.x[j][i];
4228     Если (tmp < 0)
4228       Записывает в tmp значение -tmp
4230     Если (tmp > pivotsize)
4232       Записывает в pivot значение j
4233       Записывает в pivotsize значение tmp
4237   Если (pivotsize == 0)
4239     Если (singExc)
4240       Выбрасывает исключение — throw std::invalid_argument ("Cannot invert singular matrix.");
4242     Возвращает Matrix44 ()
4245   Если (pivot != i)
4247     Цикл — for (j = 0; j < 4; j++)
4249       Объявляет — T tmp;
4251       Записывает в tmp значение t.x[i][j]
4252       Записывает в t.x[i][j] значение t.x[pivot][j]
4253       Записывает в t.x[pivot][j] значение tmp
4255       Записывает в tmp значение s.x[i][j]
4256       Записывает в s.x[i][j] значение s.x[pivot][j]
4257       Записывает в s.x[pivot][j] значение tmp
4261   Цикл — for (j = i + 1; j < 4; j++)
4263     Объявляет — T f = t.x[j][i] / t.x[i][i];
4265     Цикл — for (k = 0; k < 4; k++)
4267       Обновляет t.x[j][k] операцией -= с f * t.x[i][k]
4268       Обновляет s.x[j][k] операцией -= с f * s.x[i][k]
4275 Цикл — for (i = 3; i >= 0; --i)
4277   Объявляет — T f;
4279   Если ((f = t.x[i][i]) == 0)
4281     Если (singExc)
4282       Выбрасывает исключение — throw std::invalid_argument ("Cannot invert singular matrix.");
4284     Возвращает Matrix44 ()
4287   Цикл — for (j = 0; j < 4; j++)
4289     Обновляет t.x[i][j] операцией /= с f
4290     Обновляет s.x[i][j] операцией /= с f
4293   Цикл — for (j = 0; j < i; j++)
4295     Записывает в f значение t.x[j][i]
4297     Цикл — for (k = 0; k < 4; k++)
4299       Обновляет t.x[j][k] операцией -= с f * t.x[i][k]
4300       Обновляет s.x[j][k] операцией -= с f * s.x[i][k]
4305 Возвращает s
```

<a id="sym-1830025"></a>

## Matrix44::gjInverse

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 4310 · function

```
IMATH_HOSTDEVICE Matrix44<T> Matrix44::gjInverse() const
```

AST · строки 4310–4396

```
4312 Объявляет — int i, j, k;
4313 Объявляет — Matrix44 s;
4314 Объявляет — Matrix44 t (*this);
4318 Цикл — for (i = 0; i < 3; i++)
4320   Объявляет — int pivot = i;
4322   Объявляет — T pivotsize = t.x[i][i];
4324   Если (pivotsize < 0)
4324     Записывает в pivotsize значение -pivotsize
4326   Цикл — for (j = i + 1; j < 4; j++)
4328     Объявляет — T tmp = t.x[j][i];
4330     Если (tmp < 0)
4330       Записывает в tmp значение -tmp
4332     Если (tmp > pivotsize)
4334       Записывает в pivot значение j
4335       Записывает в pivotsize значение tmp
4339   Если (pivotsize == 0)
4339     Возвращает Matrix44 ()
4341   Если (pivot != i)
4343     Цикл — for (j = 0; j < 4; j++)
4345       Объявляет — T tmp;
4347       Записывает в tmp значение t.x[i][j]
4348       Записывает в t.x[i][j] значение t.x[pivot][j]
4349       Записывает в t.x[pivot][j] значение tmp
4351       Записывает в tmp значение s.x[i][j]
4352       Записывает в s.x[i][j] значение s.x[pivot][j]
4353       Записывает в s.x[pivot][j] значение tmp
4357   Цикл — for (j = i + 1; j < 4; j++)
4359     Объявляет — T f = t.x[j][i] / t.x[i][i];
4361     Цикл — for (k = 0; k < 4; k++)
4363       Обновляет t.x[j][k] операцией -= с f * t.x[i][k]
4364       Обновляет s.x[j][k] операцией -= с f * s.x[i][k]
4371 Цикл — for (i = 3; i >= 0; --i)
4373   Объявляет — T f;
4375   Если ((f = t.x[i][i]) == 0)
4375     Возвращает Matrix44 ()
4377   Цикл — for (j = 0; j < 4; j++)
4379     Обновляет t.x[i][j] операцией /= с f
4380     Обновляет s.x[i][j] операцией /= с f
4383   Цикл — for (j = 0; j < i; j++)
4385     Записывает в f значение t.x[j][i]
4387     Цикл — for (k = 0; k < 4; k++)
4389       Обновляет t.x[j][k] операцией -= с f * t.x[i][k]
4390       Обновляет s.x[j][k] операцией -= с f * s.x[i][k]
4395 Возвращает s
```

<a id="sym-1830026"></a>

## Matrix44::invert

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 4400 · function

```
IMATH_CONSTEXPR14 const Matrix44<T> & Matrix44::invert(bool singExc)
```

AST · строки 4400–4404

```
4402 Записывает в *this значение inverse (singExc)
4403 Возвращает *this
```

<a id="sym-1830027"></a>

## Matrix44::invert

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 4408 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Matrix44<T> & Matrix44::invert()
```

AST · строки 4408–4412

```
4410 Записывает в *this значение inverse ()
4411 Возвращает *this
```

<a id="sym-1830028"></a>

## Matrix44::inverse

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 4416 · function

```
IMATH_CONSTEXPR14 Matrix44<T> Matrix44::inverse(bool singExc) const
```

AST · строки 4416–4487

```
4418 Если (x[0][3] != 0 || x[1][3] != 0 || x[2][3] != 0 || x[3][3] != 1)
4419   Возвращает gjInverse (singExc)
4421 Объявляет — Matrix44 s ( x[1][1] * x[2][2] - x[2][1] * x[1][2], x[2][1] * x[0][2] - x[0][1] * x[2][2], x[0][1] * x[1][2] - x[1][1] * x[0][2], 0, x[2][0] * x[1][2] - x[1][0] * x[2][2], x[0][0] * x[2][2] - x[2][0] * x[0][2], x[1][0] * x[0][2] - x[0][0] * x[1][2], 0, x[1][0] * x[2][1] - x[2][0] * x[1][1], x[2][0] * x[0][1] - x[0][0] * x[2][1], x[0][0] * x[1][1] - x[1][0] * x[0][1], 0, 0, 0, 0, 1);
4442 Объявляет — T r = x[0][0] * s.x[0][0] + x[0][1] * s.x[1][0] + x[0][2] * s.x[2][0];
4444 Если (IMATH_INTERNAL_NAMESPACE::abs (r) >= 1)
4446   Цикл — for (int i = 0; i < 3; ++i)
4448     Цикл — for (int j = 0; j < 3; ++j)
4450       Обновляет s.x[i][j] операцией /= с r
4454 Иначе
4456   Объявляет — T mr = IMATH_INTERNAL_NAMESPACE::abs (r) / std::numeric_limits<T>::min ();
4459   Цикл — for (int i = 0; i < 3; ++i)
4461     Цикл — for (int j = 0; j < 3; ++j)
4463       Если (mr > IMATH_INTERNAL_NAMESPACE::abs (s.x[i][j]))
4465         Обновляет s.x[i][j] операцией /= с r
4467       Иначе
4469         Если (singExc)
4470           Выбрасывает исключение — throw std::invalid_argument ( "Cannot invert singular matrix.");
4473         Возвращает Matrix44 ()
4479 Записывает в s.x[3][0] значение -x[3][0] * s.x[0][0] - x[3][1] * s.x[1][0] - x[3][2] * s.x[2][0]
4481 Записывает в s.x[3][1] значение -x[3][0] * s.x[0][1] - x[3][1] * s.x[1][1] - x[3][2] * s.x[2][1]
4483 Записывает в s.x[3][2] значение -x[3][0] * s.x[0][2] - x[3][1] * s.x[1][2] - x[3][2] * s.x[2][2]
4486 Возвращает s
```

<a id="sym-1830029"></a>

## Matrix44::inverse

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 4491 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 Matrix44<T> Matrix44::inverse() const
```

AST · строки 4491–4558

```
4493 Если (x[0][3] != 0 || x[1][3] != 0 || x[2][3] != 0 || x[3][3] != 1)
4494   Возвращает gjInverse ()
4496 Объявляет — Matrix44 s ( x[1][1] * x[2][2] - x[2][1] * x[1][2], x[2][1] * x[0][2] - x[0][1] * x[2][2], x[0][1] * x[1][2] - x[1][1] * x[0][2], 0, x[2][0] * x[1][2] - x[1][0] * x[2][2], x[0][0] * x[2][2] - x[2][0] * x[0][2], x[1][0] * x[0][2] - x[0][0] * x[1][2], 0, x[1][0] * x[2][1] - x[2][0] * x[1][1], x[2][0] * x[0][1] - x[0][0] * x[2][1], x[0][0] * x[1][1] - x[1][0] * x[0][1], 0, 0, 0, 0, 1);
4517 Объявляет — T r = x[0][0] * s.x[0][0] + x[0][1] * s.x[1][0] + x[0][2] * s.x[2][0];
4519 Если (IMATH_INTERNAL_NAMESPACE::abs (r) >= 1)
4521   Цикл — for (int i = 0; i < 3; ++i)
4523     Цикл — for (int j = 0; j < 3; ++j)
4525       Обновляет s.x[i][j] операцией /= с r
4529 Иначе
4531   Объявляет — T mr = IMATH_INTERNAL_NAMESPACE::abs (r) / std::numeric_limits<T>::min ();
4534   Цикл — for (int i = 0; i < 3; ++i)
4536     Цикл — for (int j = 0; j < 3; ++j)
4538       Если (mr > IMATH_INTERNAL_NAMESPACE::abs (s.x[i][j]))
4540         Обновляет s.x[i][j] операцией /= с r
4542       Иначе
4544         Возвращает Matrix44 ()
4550 Записывает в s.x[3][0] значение -x[3][0] * s.x[0][0] - x[3][1] * s.x[1][0] - x[3][2] * s.x[2][0]
4552 Записывает в s.x[3][1] значение -x[3][0] * s.x[0][1] - x[3][1] * s.x[1][1] - x[3][2] * s.x[2][1]
4554 Записывает в s.x[3][2] значение -x[3][0] * s.x[0][2] - x[3][1] * s.x[1][2] - x[3][2] * s.x[2][2]
4557 Возвращает s
```

<a id="sym-1830030"></a>

## Matrix44::fastMinor

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 4562 · function

```
IMATH_HOSTDEVICE T Matrix44::fastMinor(const int r0,const int r1,const int r2,const int c0,const int c1,const int c2) const
```

AST · строки 4562–4573

```
4570 Возвращает x[r0][c0] * (x[r1][c1] * x[r2][c2] - x[r1][c2] * x[r2][c1]) + x[r0][c1] * (x[r1][c2] * x[r2][c0] - x[r1][c0] * x[r2][c2]) + x[r0][c2] * (x[r1][c0] * x[r2][c1] - x[r1][c1] * x[r2][c0])
```

<a id="sym-1830031"></a>

## Matrix44::minorOf

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 4577 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 T Matrix44::minorOf(const int r,const int c) const
```

AST · строки 4577–4598

```
4579 Объявляет — int r0 = 0 + (r < 1 ? 1 : 0);
4580 Объявляет — int r1 = 1 + (r < 2 ? 1 : 0);
4581 Объявляет — int r2 = 2 + (r < 3 ? 1 : 0);
4582 Объявляет — int c0 = 0 + (c < 1 ? 1 : 0);
4583 Объявляет — int c1 = 1 + (c < 2 ? 1 : 0);
4584 Объявляет — int c2 = 2 + (c < 3 ? 1 : 0);
4586 Объявляет — Matrix33<T> working ( x[r0][c0], x[r1][c0], x[r2][c0], x[r0][c1], x[r1][c1], x[r2][c1], x[r0][c2], x[r1][c2], x[r2][c2]);
4597 Возвращает working.determinant ()
```

<a id="sym-1830032"></a>

## Matrix44::determinant

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 4602 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 T Matrix44::determinant() const
```

AST · строки 4602–4612

```
4604 Объявляет — T sum = (T) 0;
4606 Если (x[0][3] != 0.)
4606   Обновляет sum операцией -= с x[0][3] * fastMinor (1, 2, 3, 0, 1, 2)
4607 Если (x[1][3] != 0.)
4607   Обновляет sum операцией += с x[1][3] * fastMinor (0, 2, 3, 0, 1, 2)
4608 Если (x[2][3] != 0.)
4608   Обновляет sum операцией -= с x[2][3] * fastMinor (0, 1, 3, 0, 1, 2)
4609 Если (x[3][3] != 0.)
4609   Обновляет sum операцией += с x[3][3] * fastMinor (0, 1, 2, 0, 1, 2)
4611 Возвращает sum
```

<a id="sym-1830033"></a>

## Matrix44::trace

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 4616 · function

```
IMATH_HOSTDEVICE T Matrix44::trace() const
```

AST · строки 4616–4619

```
4618 Возвращает x[0][0] + x[1][1] + x[2][2] + x[3][3]
```

<a id="sym-1830034"></a>

## Matrix44::setEulerAngles

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 4624 · function

```
IMATH_HOSTDEVICE const Matrix44<T> & Matrix44::setEulerAngles(const Vec3<S> & r)
```

AST · строки 4624–4657

```
4626 Объявляет — S cos_rz, sin_rz, cos_ry, sin_ry, cos_rx, sin_rx;
4628 Записывает в cos_rz значение cos ((T) r.z)
4629 Записывает в cos_ry значение cos ((T) r.y)
4630 Записывает в cos_rx значение cos ((T) r.x)
4632 Записывает в sin_rz значение sin ((T) r.z)
4633 Записывает в sin_ry значение sin ((T) r.y)
4634 Записывает в sin_rx значение sin ((T) r.x)
4636 Записывает в x[0][0] значение cos_rz * cos_ry
4637 Записывает в x[0][1] значение sin_rz * cos_ry
4638 Записывает в x[0][2] значение -sin_ry
4639 Записывает в x[0][3] значение 0
4641 Записывает в x[1][0] значение -sin_rz * cos_rx + cos_rz * sin_ry * sin_rx
4642 Записывает в x[1][1] значение cos_rz * cos_rx + sin_rz * sin_ry * sin_rx
4643 Записывает в x[1][2] значение cos_ry * sin_rx
4644 Записывает в x[1][3] значение 0
4646 Записывает в x[2][0] значение sin_rz * sin_rx + cos_rz * sin_ry * cos_rx
4647 Записывает в x[2][1] значение -cos_rz * sin_rx + sin_rz * sin_ry * cos_rx
4648 Записывает в x[2][2] значение cos_ry * cos_rx
4649 Записывает в x[2][3] значение 0
4651 Записывает в x[3][0] значение 0
4652 Записывает в x[3][1] значение 0
4653 Записывает в x[3][2] значение 0
4654 Записывает в x[3][3] значение 1
4656 Возвращает *this
```

<a id="sym-1830035"></a>

## Matrix44::setAxisAngle

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 4662 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Matrix44<T> & Matrix44::setAxisAngle(const Vec3<S> & axis,S angle)
```

AST · строки 4662–4689

```
4664 Объявляет — Vec3<S> unit (axis.normalized ());
4665 Объявляет — S sine = std::sin (angle);
4666 Объявляет — S cosine = std::cos (angle);
4668 Записывает в x[0][0] значение unit.x * unit.x * (1 - cosine) + cosine
4669 Записывает в x[0][1] значение unit.x * unit.y * (1 - cosine) + unit.z * sine
4670 Записывает в x[0][2] значение unit.x * unit.z * (1 - cosine) - unit.y * sine
4671 Записывает в x[0][3] значение 0
4673 Записывает в x[1][0] значение unit.x * unit.y * (1 - cosine) - unit.z * sine
4674 Записывает в x[1][1] значение unit.y * unit.y * (1 - cosine) + cosine
4675 Записывает в x[1][2] значение unit.y * unit.z * (1 - cosine) + unit.x * sine
4676 Записывает в x[1][3] значение 0
4678 Записывает в x[2][0] значение unit.x * unit.z * (1 - cosine) + unit.y * sine
4679 Записывает в x[2][1] значение unit.y * unit.z * (1 - cosine) - unit.x * sine
4680 Записывает в x[2][2] значение unit.z * unit.z * (1 - cosine) + cosine
4681 Записывает в x[2][3] значение 0
4683 Записывает в x[3][0] значение 0
4684 Записывает в x[3][1] значение 0
4685 Записывает в x[3][2] значение 0
4686 Записывает в x[3][3] значение 1
4688 Возвращает *this
```

<a id="sym-1830036"></a>

## Matrix44::rotate

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 4694 · function

```
IMATH_HOSTDEVICE const Matrix44<T> & Matrix44::rotate(const Vec3<S> & r)
```

AST · строки 4694–4737

```
4696 Объявляет — S cos_rz, sin_rz, cos_ry, sin_ry, cos_rx, sin_rx;
4697 Объявляет — S m00, m01, m02;
4698 Объявляет — S m10, m11, m12;
4699 Объявляет — S m20, m21, m22;
4701 Записывает в cos_rz значение cos ((S) r.z)
4702 Записывает в cos_ry значение cos ((S) r.y)
4703 Записывает в cos_rx значение cos ((S) r.x)
4705 Записывает в sin_rz значение sin ((S) r.z)
4706 Записывает в sin_ry значение sin ((S) r.y)
4707 Записывает в sin_rx значение sin ((S) r.x)
4709 Записывает в m00 значение cos_rz * cos_ry
4710 Записывает в m01 значение sin_rz * cos_ry
4711 Записывает в m02 значение -sin_ry
4712 Записывает в m10 значение -sin_rz * cos_rx + cos_rz * sin_ry * sin_rx
4713 Записывает в m11 значение cos_rz * cos_rx + sin_rz * sin_ry * sin_rx
4714 Записывает в m12 значение cos_ry * sin_rx
4715 Записывает в m20 значение -sin_rz * -sin_rx + cos_rz * sin_ry * cos_rx
4716 Записывает в m21 значение cos_rz * -sin_rx + sin_rz * sin_ry * cos_rx
4717 Записывает в m22 значение cos_ry * cos_rx
4719 Объявляет — Matrix44<T> P (*this);
4721 Записывает в x[0][0] значение P.x[0][0] * m00 + P.x[1][0] * m01 + P.x[2][0] * m02
4722 Записывает в x[0][1] значение P.x[0][1] * m00 + P.x[1][1] * m01 + P.x[2][1] * m02
4723 Записывает в x[0][2] значение P.x[0][2] * m00 + P.x[1][2] * m01 + P.x[2][2] * m02
4724 Записывает в x[0][3] значение P.x[0][3] * m00 + P.x[1][3] * m01 + P.x[2][3] * m02
4726 Записывает в x[1][0] значение P.x[0][0] * m10 + P.x[1][0] * m11 + P.x[2][0] * m12
4727 Записывает в x[1][1] значение P.x[0][1] * m10 + P.x[1][1] * m11 + P.x[2][1] * m12
4728 Записывает в x[1][2] значение P.x[0][2] * m10 + P.x[1][2] * m11 + P.x[2][2] * m12
4729 Записывает в x[1][3] значение P.x[0][3] * m10 + P.x[1][3] * m11 + P.x[2][3] * m12
4731 Записывает в x[2][0] значение P.x[0][0] * m20 + P.x[1][0] * m21 + P.x[2][0] * m22
4732 Записывает в x[2][1] значение P.x[0][1] * m20 + P.x[1][1] * m21 + P.x[2][1] * m22
4733 Записывает в x[2][2] значение P.x[0][2] * m20 + P.x[1][2] * m21 + P.x[2][2] * m22
4734 Записывает в x[2][3] значение P.x[0][3] * m20 + P.x[1][3] * m21 + P.x[2][3] * m22
4736 Возвращает *this
```

<a id="sym-1830037"></a>

## Matrix44::setScale

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 4741 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Matrix44<T> & Matrix44::setScale(T s)
```

AST · строки 4741–4768

```
4751 Записывает в x[0][0] значение s
4752 Записывает в x[0][1] значение 0
4753 Записывает в x[0][2] значение 0
4754 Записывает в x[0][3] значение 0
4755 Записывает в x[1][0] значение 0
4756 Записывает в x[1][1] значение s
4757 Записывает в x[1][2] значение 0
4758 Записывает в x[1][3] значение 0
4759 Записывает в x[2][0] значение 0
4760 Записывает в x[2][1] значение 0
4761 Записывает в x[2][2] значение s
4762 Записывает в x[2][3] значение 0
4763 Записывает в x[3][0] значение 0
4764 Записывает в x[3][1] значение 0
4765 Записывает в x[3][2] значение 0
4766 Записывает в x[3][3] значение 1
4767 Возвращает *this
```

<a id="sym-1830038"></a>

## Matrix44::setScale

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 4773 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Matrix44<T> & Matrix44::setScale(const Vec3<S> & s)
```

AST · строки 4773–4800

```
4783 Записывает в x[0][0] значение s.x
4784 Записывает в x[0][1] значение 0
4785 Записывает в x[0][2] значение 0
4786 Записывает в x[0][3] значение 0
4787 Записывает в x[1][0] значение 0
4788 Записывает в x[1][1] значение s.y
4789 Записывает в x[1][2] значение 0
4790 Записывает в x[1][3] значение 0
4791 Записывает в x[2][0] значение 0
4792 Записывает в x[2][1] значение 0
4793 Записывает в x[2][2] значение s.z
4794 Записывает в x[2][3] значение 0
4795 Записывает в x[3][0] значение 0
4796 Записывает в x[3][1] значение 0
4797 Записывает в x[3][2] значение 0
4798 Записывает в x[3][3] значение 1
4799 Возвращает *this
```

<a id="sym-1830039"></a>

## Matrix44::scale

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 4805 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Matrix44<T> & Matrix44::scale(const Vec3<S> & s)
```

AST · строки 4805–4823

```
4807 Обновляет x[0][0] операцией *= с s.x
4808 Обновляет x[0][1] операцией *= с s.x
4809 Обновляет x[0][2] операцией *= с s.x
4810 Обновляет x[0][3] операцией *= с s.x
4812 Обновляет x[1][0] операцией *= с s.y
4813 Обновляет x[1][1] операцией *= с s.y
4814 Обновляет x[1][2] операцией *= с s.y
4815 Обновляет x[1][3] операцией *= с s.y
4817 Обновляет x[2][0] операцией *= с s.z
4818 Обновляет x[2][1] операцией *= с s.z
4819 Обновляет x[2][2] операцией *= с s.z
4820 Обновляет x[2][3] операцией *= с s.z
4822 Возвращает *this
```

<a id="sym-1830040"></a>

## Matrix44::setTranslation

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 4828 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Matrix44<T> & Matrix44::setTranslation(const Vec3<S> & t)
```

AST · строки 4828–4851

```
4830 Записывает в x[0][0] значение 1
4831 Записывает в x[0][1] значение 0
4832 Записывает в x[0][2] значение 0
4833 Записывает в x[0][3] значение 0
4835 Записывает в x[1][0] значение 0
4836 Записывает в x[1][1] значение 1
4837 Записывает в x[1][2] значение 0
4838 Записывает в x[1][3] значение 0
4840 Записывает в x[2][0] значение 0
4841 Записывает в x[2][1] значение 0
4842 Записывает в x[2][2] значение 1
4843 Записывает в x[2][3] значение 0
4845 Записывает в x[3][0] значение t.x
4846 Записывает в x[3][1] значение t.y
4847 Записывает в x[3][2] значение t.z
4848 Записывает в x[3][3] значение 1
4850 Возвращает *this
```

<a id="sym-1830041"></a>

## Matrix44::translation

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 4855 · function

```
IMATH_HOSTDEVICE const Vec3<T> Matrix44::translation() const
```

AST · строки 4855–4858

```
4857 Возвращает Vec3<T> (x[3][0], x[3][1], x[3][2])
```

<a id="sym-1830042"></a>

## Matrix44::translate

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 4863 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Matrix44<T> & Matrix44::translate(const Vec3<S> & t)
```

AST · строки 4863–4871

```
4865 Обновляет x[3][0] операцией += с t.x * x[0][0] + t.y * x[1][0] + t.z * x[2][0]
4866 Обновляет x[3][1] операцией += с t.x * x[0][1] + t.y * x[1][1] + t.z * x[2][1]
4867 Обновляет x[3][2] операцией += с t.x * x[0][2] + t.y * x[1][2] + t.z * x[2][2]
4868 Обновляет x[3][3] операцией += с t.x * x[0][3] + t.y * x[1][3] + t.z * x[2][3]
4870 Возвращает *this
```

<a id="sym-1830043"></a>

## Matrix44::setShear

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 4876 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Matrix44<T> & Matrix44::setShear(const Vec3<S> & h)
```

AST · строки 4876–4899

```
4878 Записывает в x[0][0] значение 1
4879 Записывает в x[0][1] значение 0
4880 Записывает в x[0][2] значение 0
4881 Записывает в x[0][3] значение 0
4883 Записывает в x[1][0] значение h.x
4884 Записывает в x[1][1] значение 1
4885 Записывает в x[1][2] значение 0
4886 Записывает в x[1][3] значение 0
4888 Записывает в x[2][0] значение h.y
4889 Записывает в x[2][1] значение h.z
4890 Записывает в x[2][2] значение 1
4891 Записывает в x[2][3] значение 0
4893 Записывает в x[3][0] значение 0
4894 Записывает в x[3][1] значение 0
4895 Записывает в x[3][2] значение 0
4896 Записывает в x[3][3] значение 1
4898 Возвращает *this
```

<a id="sym-1830044"></a>

## Matrix44::setShear

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 4904 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Matrix44<T> & Matrix44::setShear(const Shear6<S> & h)
```

AST · строки 4904–4927

```
4906 Записывает в x[0][0] значение 1
4907 Записывает в x[0][1] значение h.yx
4908 Записывает в x[0][2] значение h.zx
4909 Записывает в x[0][3] значение 0
4911 Записывает в x[1][0] значение h.xy
4912 Записывает в x[1][1] значение 1
4913 Записывает в x[1][2] значение h.zy
4914 Записывает в x[1][3] значение 0
4916 Записывает в x[2][0] значение h.xz
4917 Записывает в x[2][1] значение h.yz
4918 Записывает в x[2][2] значение 1
4919 Записывает в x[2][3] значение 0
4921 Записывает в x[3][0] значение 0
4922 Записывает в x[3][1] значение 0
4923 Записывает в x[3][2] значение 0
4924 Записывает в x[3][3] значение 1
4926 Возвращает *this
```

<a id="sym-1830045"></a>

## Matrix44::shear

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 4932 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Matrix44<T> & Matrix44::shear(const Vec3<S> & h)
```

AST · строки 4932–4947

```
4940 Цикл — for (int i = 0; i < 4; i++)
4942   Обновляет x[2][i] операцией += с h.y * x[0][i] + h.z * x[1][i]
4943   Обновляет x[1][i] операцией += с h.x * x[0][i]
4946 Возвращает *this
```

<a id="sym-1830046"></a>

## Matrix44::shear

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 4952 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Matrix44<T> & Matrix44::shear(const Shear6<S> & h)
```

AST · строки 4952–4964

```
4954 Объявляет — Matrix44<T> P (*this);
4956 Цикл — for (int i = 0; i < 4; i++)
4958   Записывает в x[0][i] значение P.x[0][i] + h.yx * P.x[1][i] + h.zx * P.x[2][i]
4959   Записывает в x[1][i] значение h.xy * P.x[0][i] + P.x[1][i] + h.zy * P.x[2][i]
4960   Записывает в x[2][i] значение h.xz * P.x[0][i] + h.yz * P.x[1][i] + P.x[2][i]
4963 Возвращает *this
```

<a id="sym-1830047"></a>

## operator <<

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 4972 · function

```
std::ostream & operator <<(std::ostream & s,const Matrix22<T> & m)
```

AST · строки 4972–4998

```
4974 Объявляет — std::ios_base::fmtflags oldFlags = s.flags ();
4975 Объявляет — int width;
4977 Если (s.flags () & std::ios_base::fixed)
4979   Вызывает s.setf (std::ios_base::showpoint)
4980   Записывает в width значение static_cast<int> (s.precision ()) + 5
4982 Иначе
4984   Вызывает s.setf (std::ios_base::scientific)
4985   Вызывает s.setf (std::ios_base::showpoint)
4986   Записывает в width значение static_cast<int> (s.precision ()) + 8
4989 Операция — s << "(" << std::setw (width) << m[0][0] << " " << std::setw (width) << m[0][1] << "\n" << " " << std::setw (width) << m[1][0] << " " << std::setw (width) << m[1][1] << ")\n"
4996 Вызывает s.flags (oldFlags)
4997 Возвращает s
```

<a id="sym-1830048"></a>

## operator <<

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 5002 · function

```
std::ostream & operator <<(std::ostream & s,const Matrix33<T> & m)
```

AST · строки 5002–5032

```
5004 Объявляет — std::ios_base::fmtflags oldFlags = s.flags ();
5005 Объявляет — int width;
5007 Если (s.flags () & std::ios_base::fixed)
5009   Вызывает s.setf (std::ios_base::showpoint)
5010   Записывает в width значение static_cast<int> (s.precision ()) + 5
5012 Иначе
5014   Вызывает s.setf (std::ios_base::scientific)
5015   Вызывает s.setf (std::ios_base::showpoint)
5016   Записывает в width значение static_cast<int> (s.precision ()) + 8
5019 Операция — s << "(" << std::setw (width) << m[0][0] << " " << std::setw (width) << m[0][1] << " " << std::setw (width) << m[0][2] << "\n" << " " << std::setw (width) << m[1][0] << " " << std::setw (width) << m[1][1] << " " << std::setw (width) << m[1][2] << "\n" << " " << std::setw (width) << m[2][0] << " " << std::setw (width) << m[2][1] << " " << std::setw (width) << m[2][2] << ")\n"
5030 Вызывает s.flags (oldFlags)
5031 Возвращает s
```

<a id="sym-1830049"></a>

## operator <<

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 5036 · function

```
std::ostream & operator <<(std::ostream & s,const Matrix44<T> & m)
```

AST · строки 5036–5074

```
5038 Объявляет — std::ios_base::fmtflags oldFlags = s.flags ();
5039 Объявляет — int width;
5041 Если (s.flags () & std::ios_base::fixed)
5043   Вызывает s.setf (std::ios_base::showpoint)
5044   Записывает в width значение static_cast<int> (s.precision ()) + 5
5046 Иначе
5048   Вызывает s.setf (std::ios_base::scientific)
5049   Вызывает s.setf (std::ios_base::showpoint)
5050   Записывает в width значение static_cast<int> (s.precision ()) + 8
5053 Операция — s << "(" << std::setw (width) << m[0][0] << " " << std::setw (width) << m[0][1] << " " << std::setw (width) << m[0][2] << " " << std::setw (width) << m[0][3] << "\n" << " " << std::setw (width) << m[1][0] << " " << std::setw (width) << m[1][1] << " " << std::setw (width) << m[1][2] << " " << std::setw (width) << m[1][3] << "\n" << " " << std::setw (width) << m[2][0] << " " << std::setw (width) << m[2][1] << " " << std::setw (width) << m[2][2] << " " << std::setw (width) << m[2][3] << "\n" << " " << std::setw (width) << m[3][0] << " " << std::setw (width) << m[3][1] << " " << std::setw (width) << m[3][2] << " " << std::setw (width) << m[3][3] << ")\n"
5072 Вызывает s.flags (oldFlags)
5073 Возвращает s
```

<a id="sym-1830050"></a>

## operator *=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 5082 · function

```
IMATH_HOSTDEVICE const Vec2<S> & operator *=(Vec2<S> & v,const Matrix22<T> & m)
```

AST · строки 5082–5091

```
5084 Объявляет — S x = S (v.x * m.x[0][0] + v.y * m.x[1][0]);
5085 Объявляет — S y = S (v.x * m.x[0][1] + v.y * m.x[1][1]);
5087 Записывает в v.x значение x
5088 Записывает в v.y значение y
5090 Возвращает v
```

<a id="sym-1830051"></a>

## operator *

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 5095 · function

```
IMATH_HOSTDEVICE Vec2<S> operator *(const Vec2<S> & v,const Matrix22<T> & m)
```

AST · строки 5095–5101

```
5097 Объявляет — S x = S (v.x * m.x[0][0] + v.y * m.x[1][0]);
5098 Объявляет — S y = S (v.x * m.x[0][1] + v.y * m.x[1][1]);
5100 Возвращает Vec2<S> (x, y)
```

<a id="sym-1830052"></a>

## operator *=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 5105 · function

```
IMATH_HOSTDEVICE const Vec2<S> & operator *=(Vec2<S> & v,const Matrix33<T> & m)
```

AST · строки 5105–5115

```
5107 Объявляет — S x = S (v.x * m.x[0][0] + v.y * m.x[1][0] + m.x[2][0]);
5108 Объявляет — S y = S (v.x * m.x[0][1] + v.y * m.x[1][1] + m.x[2][1]);
5109 Объявляет — S w = S (v.x * m.x[0][2] + v.y * m.x[1][2] + m.x[2][2]);
5111 Записывает в v.x значение x / w
5112 Записывает в v.y значение y / w
5114 Возвращает v
```

<a id="sym-1830053"></a>

## operator *

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 5119 · function

```
IMATH_HOSTDEVICE Vec2<S> operator *(const Vec2<S> & v,const Matrix33<T> & m)
```

AST · строки 5119–5126

```
5121 Объявляет — S x = S (v.x * m.x[0][0] + v.y * m.x[1][0] + m.x[2][0]);
5122 Объявляет — S y = S (v.x * m.x[0][1] + v.y * m.x[1][1] + m.x[2][1]);
5123 Объявляет — S w = S (v.x * m.x[0][2] + v.y * m.x[1][2] + m.x[2][2]);
5125 Возвращает Vec2<S> (x / w, y / w)
```

<a id="sym-1830054"></a>

## operator *=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 5130 · function

```
IMATH_HOSTDEVICE const Vec3<S> & operator *=(Vec3<S> & v,const Matrix33<T> & m)
```

AST · строки 5130–5141

```
5132 Объявляет — S x = S (v.x * m.x[0][0] + v.y * m.x[1][0] + v.z * m.x[2][0]);
5133 Объявляет — S y = S (v.x * m.x[0][1] + v.y * m.x[1][1] + v.z * m.x[2][1]);
5134 Объявляет — S z = S (v.x * m.x[0][2] + v.y * m.x[1][2] + v.z * m.x[2][2]);
5136 Записывает в v.x значение x
5137 Записывает в v.y значение y
5138 Записывает в v.z значение z
5140 Возвращает v
```

<a id="sym-1830055"></a>

## operator *

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 5145 · function

```
IMATH_HOSTDEVICE Vec3<S> operator *(const Vec3<S> & v,const Matrix33<T> & m)
```

AST · строки 5145–5152

```
5147 Объявляет — S x = S (v.x * m.x[0][0] + v.y * m.x[1][0] + v.z * m.x[2][0]);
5148 Объявляет — S y = S (v.x * m.x[0][1] + v.y * m.x[1][1] + v.z * m.x[2][1]);
5149 Объявляет — S z = S (v.x * m.x[0][2] + v.y * m.x[1][2] + v.z * m.x[2][2]);
5151 Возвращает Vec3<S> (x, y, z)
```

<a id="sym-1830056"></a>

## operator *=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 5156 · function

```
IMATH_HOSTDEVICE const Vec3<S> & operator *=(Vec3<S> & v,const Matrix44<T> & m)
```

AST · строки 5156–5168

```
5158 Объявляет — S x = S (v.x * m.x[0][0] + v.y * m.x[1][0] + v.z * m.x[2][0] + m.x[3][0]);
5159 Объявляет — S y = S (v.x * m.x[0][1] + v.y * m.x[1][1] + v.z * m.x[2][1] + m.x[3][1]);
5160 Объявляет — S z = S (v.x * m.x[0][2] + v.y * m.x[1][2] + v.z * m.x[2][2] + m.x[3][2]);
5161 Объявляет — S w = S (v.x * m.x[0][3] + v.y * m.x[1][3] + v.z * m.x[2][3] + m.x[3][3]);
5163 Записывает в v.x значение x / w
5164 Записывает в v.y значение y / w
5165 Записывает в v.z значение z / w
5167 Возвращает v
```

<a id="sym-1830057"></a>

## operator *

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 5172 · function

```
IMATH_HOSTDEVICE Vec3<S> operator *(const Vec3<S> & v,const Matrix44<T> & m)
```

AST · строки 5172–5180

```
5174 Объявляет — S x = S (v.x * m.x[0][0] + v.y * m.x[1][0] + v.z * m.x[2][0] + m.x[3][0]);
5175 Объявляет — S y = S (v.x * m.x[0][1] + v.y * m.x[1][1] + v.z * m.x[2][1] + m.x[3][1]);
5176 Объявляет — S z = S (v.x * m.x[0][2] + v.y * m.x[1][2] + v.z * m.x[2][2] + m.x[3][2]);
5177 Объявляет — S w = S (v.x * m.x[0][3] + v.y * m.x[1][3] + v.z * m.x[2][3] + m.x[3][3]);
5179 Возвращает Vec3<S> (x / w, y / w, z / w)
```

<a id="sym-1830058"></a>

## operator *=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 5184 · function

```
IMATH_HOSTDEVICE const Vec4<S> & operator *=(Vec4<S> & v,const Matrix44<T> & m)
```

AST · строки 5184–5201

```
5186 Объявляет — S x = S ( v.x * m.x[0][0] + v.y * m.x[1][0] + v.z * m.x[2][0] + v.w * m.x[3][0]);
5188 Объявляет — S y = S ( v.x * m.x[0][1] + v.y * m.x[1][1] + v.z * m.x[2][1] + v.w * m.x[3][1]);
5190 Объявляет — S z = S ( v.x * m.x[0][2] + v.y * m.x[1][2] + v.z * m.x[2][2] + v.w * m.x[3][2]);
5192 Объявляет — S w = S ( v.x * m.x[0][3] + v.y * m.x[1][3] + v.z * m.x[2][3] + v.w * m.x[3][3]);
5195 Записывает в v.x значение x
5196 Записывает в v.y значение y
5197 Записывает в v.z значение z
5198 Записывает в v.w значение w
5200 Возвращает v
```

<a id="sym-1830059"></a>

## operator *

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrix.h, строка 5205 · function

```
IMATH_HOSTDEVICE Vec4<S> operator *(const Vec4<S> & v,const Matrix44<T> & m)
```

AST · строки 5205–5217

```
5207 Объявляет — S x = S ( v.x * m.x[0][0] + v.y * m.x[1][0] + v.z * m.x[2][0] + v.w * m.x[3][0]);
5209 Объявляет — S y = S ( v.x * m.x[0][1] + v.y * m.x[1][1] + v.z * m.x[2][1] + v.w * m.x[3][1]);
5211 Объявляет — S z = S ( v.x * m.x[0][2] + v.y * m.x[1][2] + v.z * m.x[2][2] + v.w * m.x[3][2]);
5213 Объявляет — S w = S ( v.x * m.x[0][3] + v.y * m.x[1][3] + v.z * m.x[2][3] + v.w * m.x[3][3]);
5216 Возвращает Vec4<S> (x, y, z, w)
```

<a id="sym-1830060"></a>

## extractScaling

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 97 · prototype

```
bool extractScaling(const Matrix44<T> & mat,Vec3<T> & scl,bool exc=true)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830094)

Комментарий исходника

```
Extract the scaling component of the given 4x4 matrix.

@param[in] mat The input matrix
@param[out] scl The extracted scale, i.e. the output value
@param[in] exc If true, throw an exception if the scaling in `mat` is very close to zero.
@return True if the scale could be extracted, false if the matrix is degenerate.
```

<a id="sym-1830061"></a>

## sansScaling

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 104 · prototype

```
Matrix44<T> sansScaling(const Matrix44<T> & mat,bool exc=true)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830095)

Комментарий исходника

```
Return the given 4x4 matrix with scaling removed.

@param[in] mat The input matrix
@param[in] exc If true, throw an exception if the scaling in `mat`
```

<a id="sym-1830062"></a>

## removeScaling

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 113 · prototype

```
bool removeScaling(Matrix44<T> & mat,bool exc=true)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830096)

Комментарий исходника

```
Remove scaling from the given 4x4 matrix in place.  Return true if the
scale could be successfully extracted, false if the matrix is
degenerate.

@param[in] mat The matrix to operate on
@param[in] exc If true, throw an exception if the scaling in `mat` is very close to zero.
@return True if the scale could be extracted, false if the matrix is degenerate.
```

<a id="sym-1830063"></a>

## extractScalingAndShear

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 125 · prototype

```
bool extractScalingAndShear(const Matrix44<T> & mat,Vec3<T> & scl,Vec3<T> & shr,bool exc=true)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830097)

Комментарий исходника

```
Extract the scaling and shear components of the given 4x4 matrix.
Return true if the scale could be successfully extracted, false if
the matrix is degenerate.

@param[in] mat The input matrix
@param[out] scl The extracted scale
@param[out] shr The extracted shear
@param[in] exc If true, throw an exception if the scaling in `mat` is very close to zero.
@return True if the scale could be extracted, false if the matrix is degenerate.
```

<a id="sym-1830064"></a>

## sansScalingAndShear

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 133 · prototype

```
Matrix44<T> sansScalingAndShear(const Matrix44<T> & mat,bool exc=true)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830098)

Комментарий исходника

```
Return the given 4x4 matrix with scaling and shear removed.

@param[in] mat The input matrix
@param[in] exc If true, throw an exception if the scaling in `mat` is very close to zero.
```

<a id="sym-1830065"></a>

## sansScalingAndShear

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 141 · prototype

```
void sansScalingAndShear(Matrix44<T> & result,const Matrix44<T> & mat,bool exc=true)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830099)

Комментарий исходника

```
Extract scaling and shear from the given 4x4 matrix in-place.

@param[in,out] result The output matrix
@param[in] mat The return value if `result` is degenerate
@param[in] exc If true, throw an exception if the scaling in `mat` is very close to zero.
```

<a id="sym-1830066"></a>

## removeScalingAndShear

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 150 · prototype

```
bool removeScalingAndShear(Matrix44<T> & mat,bool exc=true)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830100)

Комментарий исходника

```
Remove scaling and shear from the given 4x4 matrix in place.

@param[in,out] mat The matrix to operate on
@param[in] exc If true, throw an exception if the scaling in `mat` is very close to zero.
@return True if the scale could be extracted, false if the matrix is degenerate.
```

<a id="sym-1830067"></a>

## extractAndRemoveScalingAndShear

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 161 · prototype

```
bool extractAndRemoveScalingAndShear(Matrix44<T> & mat,Vec3<T> & scl,Vec3<T> & shr,bool exc=true)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830101)

Комментарий исходника

```
Remove scaling and shear from the given 4x4 matrix in place, returning
the extracted values.

@param[in,out] mat The matrix to operate on
@param[out] scl The extracted scale
@param[out] shr The extracted shear
@param[in] exc If true, throw an exception if the scaling in `mat` is very close to zero.
@return True if the scale could be extracted, false if the matrix is degenerate.
```

<a id="sym-1830068"></a>

## extractEulerXYZ

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 169 · prototype

```
void extractEulerXYZ(const Matrix44<T> & mat,Vec3<T> & rot)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830102)

Комментарий исходника

```
Extract the rotation from the given 4x4 matrix in the form of XYZ
euler angles.

@param[in] mat The input matrix
@param[out] rot The extracted XYZ euler angle vector
```

<a id="sym-1830069"></a>

## extractEulerZYX

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 176 · prototype

```
void extractEulerZYX(const Matrix44<T> & mat,Vec3<T> & rot)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830103)

Комментарий исходника

```
Extract the rotation from the given 4x4 matrix in the form of ZYX
euler angles.

@param[in] mat The input matrix
@param[out] rot The extracted ZYX euler angle vector
```

<a id="sym-1830070"></a>

## extractQuat

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 182 · prototype

```
Quat<T> extractQuat(const Matrix44<T> & mat)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830104)

Комментарий исходника

```
Extract the rotation from the given 4x4 matrix in the form of a quaternion.

@param[in] mat The input matrix
@return The extracted quaternion
```

<a id="sym-1830071"></a>

## extractSHRT

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 198 · prototype

```
bool extractSHRT(const Matrix44<T> & mat,Vec3<T> & s,Vec3<T> & h,Vec3<T> & r,Vec3<T> & t,bool exc,typename Euler<T>::Order rOrder)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830105)

Комментарий исходника

```
Extract the scaling, shear, rotation, and translation components
of the given 4x4 matrix. The values are such that:

M = S * H * R * T

@param[in] mat The input matrix
@param[out] s The extracted scale
@param[out] h The extracted shear
@param[out] r The extracted rotation
@param[out] t The extracted translation
@param[in] exc If true, throw an exception if the scaling in `mat` is very close to zero.
@param[in] rOrder The order with which to extract the rotation
@return True if the values could be extracted, false if the matrix is degenerate.
```

<a id="sym-1830072"></a>

## extractSHRT

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 218 · prototype

```
bool extractSHRT(const Matrix44<T> & mat,Vec3<T> & s,Vec3<T> & h,Vec3<T> & r,Vec3<T> & t,bool exc=true)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830106)

Комментарий исходника

```
Extract the scaling, shear, rotation, and translation components
of the given 4x4 matrix.

@param[in] mat The input matrix
@param[out] s The extracted scale
@param[out] h The extracted shear
@param[out] r The extracted rotation, in XYZ euler angles
@param[out] t The extracted translation
@param[in] exc If true, throw an exception if the scaling in `mat` is very close to zero.
@return True if the values could be extracted, false if the matrix is degenerate.
```

<a id="sym-1830073"></a>

## extractSHRT

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 237 · prototype

```
bool extractSHRT(const Matrix44<T> & mat,Vec3<T> & s,Vec3<T> & h,Euler<T> & r,Vec3<T> & t,bool exc=true)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830107)

Комментарий исходника

```
Extract the scaling, shear, rotation, and translation components
of the given 4x4 matrix.

@param[in] mat The input matrix
@param[out] s The extracted scale
@param[out] h The extracted shear
@param[out] r The extracted rotation, in Euler angles
@param[out] t The extracted translation
@param[in] exc If true, throw an exception if the scaling in `mat` is very close to zero.
@return True if the values could be extracted, false if the matrix is degenerate.
```

<a id="sym-1830074"></a>

## checkForZeroScaleInRow

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 249 · prototype

```
bool checkForZeroScaleInRow(const T & scl,const Vec3<T> & row,bool exc=true)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830108)

Комментарий исходника

```
Return true if the given scale can be removed from the given row
matrix, false if `scl` is small enough that the operation would
overflow. If `exc` is true, throw an exception on overflow.
```

<a id="sym-1830075"></a>

## outerProduct

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 253 · prototype

```
Matrix44<T> outerProduct(const Vec4<T> & a,const Vec4<T> & b)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830109)

Комментарий исходника

```
Return the 4x4 outer product two 4-vectors
```

<a id="sym-1830076"></a>

## rotationMatrix

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 260 · prototype

```
Matrix44<T> rotationMatrix(const Vec3<T> & fromDirection,const Vec3<T> & toDirection)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830110)

<a id="sym-1830077"></a>

## rotationMatrixWithUpDir

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 268 · prototype

```
Matrix44<T> rotationMatrixWithUpDir(const Vec3<T> & fromDir,const Vec3<T> & toDir,const Vec3<T> & upDir)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830111)

Комментарий исходника

```

Return a 4x4 matrix that rotates the `fromDir` vector
so that it points towards `toDir1.  You may also
specify that you want the up vector to be pointing
in a certain direction 1upDir`.
```

<a id="sym-1830078"></a>

## alignZAxisWithTargetDir

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 286 · prototype

```
void alignZAxisWithTargetDir(Matrix44<T> & result,Vec3<T> targetDir,Vec3<T> upDir)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830112)

<a id="sym-1830079"></a>

## computeLocalFrame

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 298 · prototype

```
Matrix44<T> computeLocalFrame(const Vec3<T> & p,const Vec3<T> & xDir,const Vec3<T> & normal)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830113)

Комментарий исходника

```
Compute an orthonormal direct 4x4 frame from a position, an x axis
direction and a normal to the y axis. If the x axis and normal are
perpendicular, then the normal will have the same direction as the
z axis.

@param[in] p The position of the frame
@param[in] xDir The x axis direction of the frame
@param[in] normal A normal to the y axis of the frame
@return The orthonormal frame
```

<a id="sym-1830080"></a>

## addOffset

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 311 · prototype

```
Matrix44<T> addOffset(const Matrix44<T> & inMat,const Vec3<T> & tOffset,const Vec3<T> & rOffset,const Vec3<T> & sOffset,const Vec3<T> & ref)
```

Комментарий исходника

```
Add a translate/rotate/scale offset to a 4x4 input frame
and put it in another frame of reference

@param[in] inMat Input frame
@param[in] tOffset Translation offset
@param[in] rOffset Rotation offset in degrees
@param[in] sOffset Scale offset
@param[in] ref Frame of reference
@return The offsetted frame
```

<a id="sym-1830081"></a>

## computeRSMatrix

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 327 · prototype

```
Matrix44<T> computeRSMatrix(bool keepRotateA,bool keepScaleA,const Matrix44<T> & A,const Matrix44<T> & B)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830115)

Комментарий исходника

```
Compute 4x4 translate/rotate/scale matrix from `A` with the
rotate/scale of `B`.

@param[in] keepRotateA If true, keep rotate from matrix `A`, use `B` otherwise
@param[in] keepScaleA If true, keep scale  from matrix `A`, use `B` otherwise
@param[in] A Matrix A
@param[in] B Matrix B
@return Matrix `A` with tweaked rotation/scale
```

<a id="sym-1830082"></a>

## extractScaling

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 344 · prototype

```
bool extractScaling(const Matrix33<T> & mat,Vec2<T> & scl,bool exc=true)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830116)

Комментарий исходника

```
Extract the scaling component of the given 3x3 matrix.

@param[in] mat The input matrix
@param[out] scl The extracted scale, i.e. the output value
@param[in] exc If true, throw an exception if the scaling in `mat` is very close to zero.
@return True if the scale could be extracted, false if the matrix is degenerate.
```

<a id="sym-1830083"></a>

## sansScaling

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 351 · prototype

```
Matrix33<T> sansScaling(const Matrix33<T> & mat,bool exc=true)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830117)

Комментарий исходника

```
Return the given 3x3 matrix with scaling removed.

@param[in] mat The input matrix
@param[in] exc If true, throw an exception if the scaling in `mat`
```

<a id="sym-1830084"></a>

## removeScaling

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 360 · prototype

```
bool removeScaling(Matrix33<T> & mat,bool exc=true)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830118)

Комментарий исходника

```
Remove scaling from the given 3x3 matrix in place.  Return true if the
scale could be successfully extracted, false if the matrix is
degenerate.

@param[in] mat The matrix to operate on
@param[in] exc If true, throw an exception if the scaling in `mat` is very close to zero.
@return True if the scale could be extracted, false if the matrix is degenerate.
```

<a id="sym-1830085"></a>

## extractScalingAndShear

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 372 · prototype

```
bool extractScalingAndShear(const Matrix33<T> & mat,Vec2<T> & scl,T & shr,bool exc=true)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830119)

Комментарий исходника

```
Extract the scaling and shear components of the given 3x3 matrix.
Return true if the scale could be successfully extracted, false if
the matrix is degenerate.

@param[in] mat The input matrix
@param[out] scl The extracted scale
@param[out] shr The extracted shear
@param[in] exc If true, throw an exception if the scaling in `mat` is very close to zero.
@return True if the scale could be extracted, false if the matrix is degenerate.
```

<a id="sym-1830086"></a>

## sansScalingAndShear

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 380 · prototype

```
Matrix33<T> sansScalingAndShear(const Matrix33<T> & mat,bool exc=true)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830120)

Комментарий исходника

```
Return the given 3x3 matrix with scaling and shear removed.

@param[in] mat The input matrix
@param[in] exc If true, throw an exception if the scaling in `mat` is very close to zero.
```

<a id="sym-1830087"></a>

## removeScalingAndShear

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 388 · prototype

```
bool removeScalingAndShear(Matrix33<T> & mat,bool exc=true)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830121)

Комментарий исходника

```
Remove scaling and shear from the given 3x3e matrix in place.

@param[in,out] mat The matrix to operate on
@param[in] exc If true, throw an exception if the scaling in `mat` is very close to zero.
@return True if the scale could be extracted, false if the matrix is degenerate.
```

<a id="sym-1830088"></a>

## extractAndRemoveScalingAndShear

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 399 · prototype

```
bool extractAndRemoveScalingAndShear(Matrix33<T> & mat,Vec2<T> & scl,T & shr,bool exc=true)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830122)

Комментарий исходника

```
Remove scaling and shear from the given 3x3 matrix in place, returning
the extracted values.

@param[in,out] mat The matrix to operate on
@param[out] scl The extracted scale
@param[out] shr The extracted shear
@param[in] exc If true, throw an exception if the scaling in `mat` is very close to zero.
@return True if the scale could be extracted, false if the matrix is degenerate.
```

<a id="sym-1830089"></a>

## extractEuler

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 406 · prototype

```
void extractEuler(const Matrix22<T> & mat,T & rot)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830123)

Комментарий исходника

```
Extract the rotation from the given 2x2 matrix

@param[in] mat The input matrix
@param[out] rot The extracted rotation value
```

<a id="sym-1830090"></a>

## extractEuler

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 412 · prototype

```
void extractEuler(const Matrix33<T> & mat,T & rot)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830124)

Комментарий исходника

```
Extract the rotation from the given 3x3 matrix

@param[in] mat The input matrix
@param[out] rot The extracted rotation value
```

<a id="sym-1830091"></a>

## extractSHRT

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 427 · prototype

```
bool extractSHRT(const Matrix33<T> & mat,Vec2<T> & s,T & h,T & r,Vec2<T> & t,bool exc=true)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830125)

Комментарий исходника

```
Extract the scaling, shear, rotation, and translation components
of the given 3x3 matrix. The values are such that:

M = S * H * R * T

@param[in] mat The input matrix
@param[out] s The extracted scale
@param[out] h The extracted shear
@param[out] r The extracted rotation
@param[out] t The extracted translation
@param[in] exc If true, throw an exception if the scaling in `mat` is very close to zero.
@return True if the values could be extracted, false if the matrix is degenerate.
```

<a id="sym-1830092"></a>

## checkForZeroScaleInRow

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 439 · prototype

```
bool checkForZeroScaleInRow(const T & scl,const Vec2<T> & row,bool exc=true)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830126)

Комментарий исходника

```
Return true if the given scale can be removed from the given row
matrix, false if `scl` is small enough that the operation would
overflow. If `exc` is true, throw an exception on overflow.
```

<a id="sym-1830093"></a>

## outerProduct

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 443 · prototype

```
Matrix33<T> outerProduct(const Vec3<T> & a,const Vec3<T> & b)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830127)

Комментарий исходника

```
Return the 3xe outer product two 3-vectors
```

<a id="sym-1830094"></a>

## extractScaling

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 451 · function

```
bool extractScaling(const Matrix44<T> & mat,Vec3<T> & scl,bool exc)
```

AST · строки 451–459

```
453 Объявляет — Vec3<T> shr;
454 Объявляет — Matrix44<T> M (mat);
456 Если (!extractAndRemoveScalingAndShear (M, scl, shr, exc))
456   Возвращает false
458 Возвращает true
```

<a id="sym-1830095"></a>

## sansScaling

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 463 · function

```
Matrix44<T> sansScaling(const Matrix44<T> & mat,bool exc)
```

AST · строки 463–479

```
465 Объявляет — Vec3<T> scl;
466 Объявляет — Vec3<T> shr;
467 Объявляет — Vec3<T> rot;
468 Объявляет — Vec3<T> tran;
470 Если (!extractSHRT (mat, scl, shr, rot, tran, exc))
470   Возвращает mat
472 Объявляет — Matrix44<T> M;
474 Вызывает M.translate (tran)
475 Вызывает M.rotate (rot)
476 Вызывает M.shear (shr)
478 Возвращает M
```

<a id="sym-1830096"></a>

## removeScaling

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 483 · function

```
bool removeScaling(Matrix44<T> & mat,bool exc)
```

AST · строки 483–498

```
485 Объявляет — Vec3<T> scl;
486 Объявляет — Vec3<T> shr;
487 Объявляет — Vec3<T> rot;
488 Объявляет — Vec3<T> tran;
490 Если (!extractSHRT (mat, scl, shr, rot, tran, exc))
490   Возвращает false
492 Вызывает mat.makeIdentity ()
493 Вызывает mat.translate (tran)
494 Вызывает mat.rotate (rot)
495 Вызывает mat.shear (shr)
497 Возвращает true
```

<a id="sym-1830097"></a>

## extractScalingAndShear

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 502 · function

```
bool extractScalingAndShear(const Matrix44<T> & mat,Vec3<T> & scl,Vec3<T> & shr,bool exc)
```

AST · строки 502–510

```
505 Объявляет — Matrix44<T> M (mat);
507 Если (!extractAndRemoveScalingAndShear (M, scl, shr, exc))
507   Возвращает false
509 Возвращает true
```

<a id="sym-1830098"></a>

## sansScalingAndShear

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 514 · function

```
Matrix44<T> sansScalingAndShear(const Matrix44<T> & mat,bool exc)
```

AST · строки 514–523

```
516 Объявляет — Vec3<T> scl;
517 Объявляет — Vec3<T> shr;
518 Объявляет — Matrix44<T> M (mat);
520 Если (!extractAndRemoveScalingAndShear (M, scl, shr, exc))
520   Возвращает mat
522 Возвращает M
```

<a id="sym-1830099"></a>

## sansScalingAndShear

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 527 · function

```
void sansScalingAndShear(Matrix44<T> & result,const Matrix44<T> & mat,bool exc)
```

AST · строки 527–533

```
529 Объявляет — Vec3<T> scl;
530 Объявляет — Vec3<T> shr;
532 Если (!extractAndRemoveScalingAndShear (result, scl, shr, exc))
532   Записывает в result значение mat
```

<a id="sym-1830100"></a>

## removeScalingAndShear

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 537 · function

```
bool removeScalingAndShear(Matrix44<T> & mat,bool exc)
```

AST · строки 537–545

```
539 Объявляет — Vec3<T> scl;
540 Объявляет — Vec3<T> shr;
542 Если (!extractAndRemoveScalingAndShear (mat, scl, shr, exc))
542   Возвращает false
544 Возвращает true
```

<a id="sym-1830101"></a>

## extractAndRemoveScalingAndShear

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 549 · function

```
bool extractAndRemoveScalingAndShear(Matrix44<T> & mat,Vec3<T> & scl,Vec3<T> & shr,bool exc)
```

AST · строки 549–656

```
558 Объявляет — Vec3<T> row[3];
560 Записывает в row[0] значение Vec3<T> (mat[0][0], mat[0][1], mat[0][2])
561 Записывает в row[1] значение Vec3<T> (mat[1][0], mat[1][1], mat[1][2])
562 Записывает в row[2] значение Vec3<T> (mat[2][0], mat[2][1], mat[2][2])
564 Объявляет — T maxVal = 0;
565 Цикл — for (int i = 0; i < 3; i++)
566   Цикл — for (int j = 0; j < 3; j++)
567     Если (IMATH_INTERNAL_NAMESPACE::abs (row[i][j]) > maxVal)
568       Записывает в maxVal значение IMATH_INTERNAL_NAMESPACE::abs (row[i][j])
578 Если (maxVal != 0)
580   Цикл — for (int i = 0; i < 3; i++)
581     Если (!checkForZeroScaleInRow (maxVal, row[i], exc))
582       Возвращает false
583     Иначе
584       Обновляет row[i] операцией /= с maxVal
588 Записывает в scl.x значение row[0].length ()
589 Если (!checkForZeroScaleInRow (scl.x, row[0], exc))
589   Возвращает false
592 Обновляет row[0] операцией /= с scl.x
605 Записывает в shr[0] значение row[0].dot (row[1])
606 Обновляет row[1] операцией -= с shr[0] * row[0]
609 Записывает в scl.y значение row[1].length ()
610 Если (!checkForZeroScaleInRow (scl.y, row[1], exc))
610   Возвращает false
613 Обновляет row[1] операцией /= с scl.y
614 Обновляет shr[0] операцией /= с scl.y
617 Записывает в shr[1] значение row[0].dot (row[2])
618 Обновляет row[2] операцией -= с shr[1] * row[0]
619 Записывает в shr[2] значение row[1].dot (row[2])
620 Обновляет row[2] операцией -= с shr[2] * row[1]
623 Записывает в scl.z значение row[2].length ()
624 Если (!checkForZeroScaleInRow (scl.z, row[2], exc))
624   Возвращает false
627 Обновляет row[2] операцией /= с scl.z
628 Обновляет shr[1] операцией /= с scl.z
629 Обновляет shr[2] операцией /= с scl.z
634 Если (row[0].dot (row[1].cross (row[2])) < 0)
635   Цикл — for (int i = 0; i < 3; i++)
637     Обновляет scl[i] операцией *= с -1
638     Обновляет row[i] операцией *= с -1
643 Цикл — for (int i = 0; i < 3; i++)
645   Записывает в mat[i][0] значение row[i][0]
646   Записывает в mat[i][1] значение row[i][1]
647   Записывает в mat[i][2] значение row[i][2]
653 Обновляет scl операцией *= с maxVal
655 Возвращает true
```

<a id="sym-1830102"></a>

## extractEulerXYZ

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 660 · function

```
void extractEulerXYZ(const Matrix44<T> & mat,Vec3<T> & rot)
```

AST · строки 660–715

```
666 Объявляет — Vec3<T> i (mat[0][0], mat[0][1], mat[0][2]);
667 Объявляет — Vec3<T> j (mat[1][0], mat[1][1], mat[1][2]);
668 Объявляет — Vec3<T> k (mat[2][0], mat[2][1], mat[2][2]);
670 Вызывает i.normalize ()
671 Вызывает j.normalize ()
672 Вызывает k.normalize ()
674 Объявляет — Matrix44<T> M ( i[0], i[1], i[2], 0, j[0], j[1], j[2], 0, k[0], k[1], k[2], 0, 0, 0, 0, 1);
696 Записывает в rot.x значение std::atan2 (M[1][2], M[2][2])
704 Объявляет — Matrix44<T> N;
705 Вызывает N.rotate (Vec3<T> (-rot.x, 0, 0))
706 Записывает в N значение N * M
712 Объявляет — T cy = std::sqrt (N[0][0] * N[0][0] + N[0][1] * N[0][1]);
713 Записывает в rot.y значение std::atan2 (-N[0][2], cy)
714 Записывает в rot.z значение std::atan2 (-N[1][0], N[1][1])
```

<a id="sym-1830103"></a>

## extractEulerZYX

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 719 · function

```
void extractEulerZYX(const Matrix44<T> & mat,Vec3<T> & rot)
```

AST · строки 719–774

```
725 Объявляет — Vec3<T> i (mat[0][0], mat[0][1], mat[0][2]);
726 Объявляет — Vec3<T> j (mat[1][0], mat[1][1], mat[1][2]);
727 Объявляет — Vec3<T> k (mat[2][0], mat[2][1], mat[2][2]);
729 Вызывает i.normalize ()
730 Вызывает j.normalize ()
731 Вызывает k.normalize ()
733 Объявляет — Matrix44<T> M ( i[0], i[1], i[2], 0, j[0], j[1], j[2], 0, k[0], k[1], k[2], 0, 0, 0, 0, 1);
755 Записывает в rot.x значение -std::atan2 (M[1][0], M[0][0])
763 Объявляет — Matrix44<T> N;
764 Вызывает N.rotate (Vec3<T> (0, 0, -rot.x))
765 Записывает в N значение N * M
771 Объявляет — T cy = std::sqrt (N[2][2] * N[2][2] + N[2][1] * N[2][1]);
772 Записывает в rot.y значение -std::atan2 (-N[2][0], cy)
773 Записывает в rot.z значение -std::atan2 (-N[1][2], N[1][1])
```

<a id="sym-1830104"></a>

## extractQuat

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 778 · function

```
Quat<T> extractQuat(const Matrix44<T> & mat)
```

AST · строки 778–824

```
780 Объявляет — T tr, s;
781 Объявляет — T q[4];
782 Объявляет — int i, j, k;
783 Объявляет — Quat<T> quat;
785 Объявляет — int nxt[3] = {1, 2, 0};
786 Записывает в tr значение mat[0][0] + mat[1][1] + mat[2][2]
789 Если (tr > 0.0)
791   Записывает в s значение std::sqrt (tr + T (1.0))
792   Записывает в quat.r значение s / T (2.0)
793   Записывает в s значение T (0.5) / s
795   Записывает в quat.v.x значение (mat[1][2] - mat[2][1]) * s
796   Записывает в quat.v.y значение (mat[2][0] - mat[0][2]) * s
797   Записывает в quat.v.z значение (mat[0][1] - mat[1][0]) * s
799 Иначе
802   Записывает в i значение 0
803   Если (mat[1][1] > mat[0][0])
803     Записывает в i значение 1
804   Если (mat[2][2] > mat[i][i])
804     Записывает в i значение 2
806   Записывает в j значение nxt[i]
807   Записывает в k значение nxt[j]
808   Записывает в s значение std::sqrt ((mat[i][i] - (mat[j][j] + mat[k][k])) + T (1.0))
810   Записывает в q[i] значение s * T (0.5)
811   Если (s != T (0.0))
811     Записывает в s значение T (0.5) / s
813   Записывает в q[3] значение (mat[j][k] - mat[k][j]) * s
814   Записывает в q[j] значение (mat[i][j] + mat[j][i]) * s
815   Записывает в q[k] значение (mat[i][k] + mat[k][i]) * s
817   Записывает в quat.v.x значение q[0]
818   Записывает в quat.v.y значение q[1]
819   Записывает в quat.v.z значение q[2]
820   Записывает в quat.r значение q[3]
823 Возвращает quat
```

<a id="sym-1830105"></a>

## extractSHRT

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 828 · function

```
bool extractSHRT(const Matrix44<T> & mat,Vec3<T> & s,Vec3<T> & h,Vec3<T> & r,Vec3<T> & t,bool exc,typename Euler<T>::Order rOrder)
```

AST · строки 828–856

```
837 Объявляет — Matrix44<T> rot;
839 Записывает в rot значение mat
840 Если (!extractAndRemoveScalingAndShear (rot, s, h, exc))
840   Возвращает false
842 Вызывает extractEulerXYZ (rot, r)
844 Записывает в t.x значение mat[3][0]
845 Записывает в t.y значение mat[3][1]
846 Записывает в t.z значение mat[3][2]
848 Если (rOrder != Euler<T>::XYZ)
850   Объявляет — Euler<T> eXYZ (r, Euler<T>::XYZ);
851   Объявляет — Euler<T> e (eXYZ, rOrder);
852   Записывает в r значение e.toXYZVector ()
855 Возвращает true
```

<a id="sym-1830106"></a>

## extractSHRT

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 860 · function

```
bool extractSHRT(const Matrix44<T> & mat,Vec3<T> & s,Vec3<T> & h,Vec3<T> & r,Vec3<T> & t,bool exc)
```

AST · строки 860–869

```
868 Возвращает extractSHRT (mat, s, h, r, t, exc, Euler<T>::XYZ)
```

<a id="sym-1830107"></a>

## extractSHRT

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 873 · function

```
bool extractSHRT(const Matrix44<T> & mat,Vec3<T> & s,Vec3<T> & h,Euler<T> & r,Vec3<T> & t,bool exc)
```

AST · строки 873–882

```
881 Возвращает extractSHRT (mat, s, h, r, t, exc, r.order ())
```

<a id="sym-1830108"></a>

## checkForZeroScaleInRow

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 886 · function

```
bool checkForZeroScaleInRow(const T & scl,const Vec3<T> & row,bool exc)
```

AST · строки 886–902

```
888 Цикл — for (int i = 0; i < 3; i++)
890   Если ((abs (scl) < 1 && abs (row[i]) >= std::numeric_limits<T>::max () * abs (scl)))
893     Если (exc)
894       Выбрасывает исключение — throw std::domain_error ("Cannot remove zero scaling " "from matrix.");
896     Иначе
897       Возвращает false
901 Возвращает true
```

<a id="sym-1830109"></a>

## outerProduct

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 906 · function

```
Matrix44<T> outerProduct(const Vec4<T> & a,const Vec4<T> & b)
```

AST · строки 906–925

```
908 Возвращает Matrix44<T> ( a.x * b.x, a.x * b.y, a.x * b.z, a.x * b.w, a.y * b.x, a.y * b.y, a.y * b.z, a.x * b.w, a.z * b.x, a.z * b.y, a.z * b.z, a.x * b.w, a.w * b.x, a.w * b.y, a.w * b.z, a.w * b.w)
```

<a id="sym-1830110"></a>

## rotationMatrix

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 929 · function

```
Matrix44<T> rotationMatrix(const Vec3<T> & from,const Vec3<T> & to)
```

AST · строки 929–934

```
931 Объявляет — Quat<T> q;
932 Вызывает q.setRotation (from, to)
933 Возвращает q.toMatrix44 ()
```

<a id="sym-1830111"></a>

## rotationMatrixWithUpDir

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 938 · function

```
Matrix44<T> rotationMatrixWithUpDir(const Vec3<T> & fromDir,const Vec3<T> & toDir,const Vec3<T> & upDir)
```

AST · строки 938–965

```
950 Если (fromDir.length () == 0)
951   Возвращает Matrix44<T> ()
953 Иначе
955   Объявляет — Matrix44<T> zAxis2FromDir (UNINITIALIZED);
956   Вызывает alignZAxisWithTargetDir (zAxis2FromDir, fromDir, Vec3<T> (0, 1, 0))
958   Объявляет — Matrix44<T> fromDir2zAxis = zAxis2FromDir.transposed ();
960   Объявляет — Matrix44<T> zAxis2ToDir (UNINITIALIZED);
961   Вызывает alignZAxisWithTargetDir (zAxis2ToDir, toDir, upDir)
963   Возвращает fromDir2zAxis * zAxis2ToDir
```

<a id="sym-1830112"></a>

## alignZAxisWithTargetDir

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 969 · function

```
void alignZAxisWithTargetDir(Matrix44<T> & result,Vec3<T> targetDir,Vec3<T> upDir)
```

AST · строки 969–1032

```
975 Если (targetDir.length () == 0)
975   Записывает в targetDir значение Vec3<T> (0, 0, 1)
981 Если (upDir.length () == 0)
981   Записывает в upDir значение Vec3<T> (0, 1, 0)
989 Если (upDir.cross (targetDir).length () == 0)
991   Записывает в upDir значение targetDir.cross (Vec3<T> (1, 0, 0))
992   Если (upDir.length () == 0)
992     Записывает в upDir значение targetDir.cross (Vec3<T> (0, 0, 1))
999 Объявляет — Vec3<T> targetPerpDir = upDir.cross (targetDir);
1000 Объявляет — Vec3<T> targetUpDir = targetDir.cross (targetPerpDir);
1008 Объявляет — Vec3<T> row[3];
1009 Записывает в row[0] значение targetPerpDir.normalized ()
1010 Записывает в row[1] значение targetUpDir.normalized ()
1011 Записывает в row[2] значение targetDir.normalized ()
1013 Записывает в result.x[0][0] значение row[0][0]
1014 Записывает в result.x[0][1] значение row[0][1]
1015 Записывает в result.x[0][2] значение row[0][2]
1016 Записывает в result.x[0][3] значение (T) 0
1018 Записывает в result.x[1][0] значение row[1][0]
1019 Записывает в result.x[1][1] значение row[1][1]
1020 Записывает в result.x[1][2] значение row[1][2]
1021 Записывает в result.x[1][3] значение (T) 0
1023 Записывает в result.x[2][0] значение row[2][0]
1024 Записывает в result.x[2][1] значение row[2][1]
1025 Записывает в result.x[2][2] значение row[2][2]
1026 Записывает в result.x[2][3] значение (T) 0
1028 Записывает в result.x[3][0] значение (T) 0
1029 Записывает в result.x[3][1] значение (T) 0
1030 Записывает в result.x[3][2] значение (T) 0
1031 Записывает в result.x[3][3] значение (T) 1
```

<a id="sym-1830113"></a>

## computeLocalFrame

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 1043 · function

```
Matrix44<T> computeLocalFrame(const Vec3<T> & p,const Vec3<T> & xDir,const Vec3<T> & normal)
```

AST · строки 1043–1072

```
1045 Объявляет — Vec3<T> _xDir (xDir);
1046 Объявляет — Vec3<T> x = _xDir.normalize ();
1047 Объявляет — Vec3<T> y = (normal % x).normalize ();
1048 Объявляет — Vec3<T> z = (x % y).normalize ();
1050 Объявляет — Matrix44<T> L;
1051 Записывает в L[0][0] значение x[0]
1052 Записывает в L[0][1] значение x[1]
1053 Записывает в L[0][2] значение x[2]
1054 Записывает в L[0][3] значение 0.0
1056 Записывает в L[1][0] значение y[0]
1057 Записывает в L[1][1] значение y[1]
1058 Записывает в L[1][2] значение y[2]
1059 Записывает в L[1][3] значение 0.0
1061 Записывает в L[2][0] значение z[0]
1062 Записывает в L[2][1] значение z[1]
1063 Записывает в L[2][2] значение z[2]
1064 Записывает в L[2][3] значение 0.0
1066 Записывает в L[3][0] значение p[0]
1067 Записывает в L[3][1] значение p[1]
1068 Записывает в L[3][2] значение p[2]
1069 Записывает в L[3][3] значение 1.0
1071 Возвращает L
```

<a id="sym-1830114"></a>

## addOffset

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 1085 · function

```
Matrix44<T> addOffset(const Matrix44<T> & inMat,const Vec3<T> & tOffset,const Vec3<T> & rOffset,const Vec3<T> & sOffset,const Matrix44<T> & ref)
```

AST · строки 1085–1108

```
1092 Объявляет — Matrix44<T> O;
1094 Объявляет — Vec3<T> _rOffset (rOffset);
1095 Обновляет _rOffset операцией *= с T(M_PI / 180.0)
1096 Вызывает O.rotate (_rOffset)
1098 Записывает в O[3][0] значение tOffset[0]
1099 Записывает в O[3][1] значение tOffset[1]
1100 Записывает в O[3][2] значение tOffset[2]
1102 Объявляет — Matrix44<T> S;
1103 Вызывает S.scale (sOffset)
1105 Объявляет — Matrix44<T> X = S * O * inMat * ref;
1107 Возвращает X
```

<a id="sym-1830115"></a>

## computeRSMatrix

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 1119 · function

```
Matrix44<T> computeRSMatrix(bool keepRotateA,bool keepScaleA,const Matrix44<T> & A,const Matrix44<T> & B)
```

AST · строки 1119–1144

```
1125 Объявляет — Vec3<T> as, ah, ar, at;
1126 Если (!extractSHRT (A, as, ah, ar, at))
1127   Выбрасывает исключение — throw std::domain_error ("degenerate A matrix in computeRSMatrix");
1129 Объявляет — Vec3<T> bs, bh, br, bt;
1130 Если (!extractSHRT (B, bs, bh, br, bt))
1131   Выбрасывает исключение — throw std::domain_error ("degenerate B matrix in computeRSMatrix");
1133 Если (!keepRotateA)
1133   Записывает в ar значение br
1135 Если (!keepScaleA)
1135   Записывает в as значение bs
1137 Объявляет — Matrix44<T> mat;
1138 Вызывает mat.makeIdentity ()
1139 Вызывает mat.translate (at)
1140 Вызывает mat.rotate (ar)
1141 Вызывает mat.scale (as)
1143 Возвращает mat
```

<a id="sym-1830116"></a>

## extractScaling

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 1152 · function

```
bool extractScaling(const Matrix33<T> & mat,Vec2<T> & scl,bool exc)
```

AST · строки 1152–1160

```
1154 Объявляет — T shr;
1155 Объявляет — Matrix33<T> M (mat);
1157 Если (!extractAndRemoveScalingAndShear (M, scl, shr, exc))
1157   Возвращает false
1159 Возвращает true
```

<a id="sym-1830117"></a>

## sansScaling

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 1164 · function

```
Matrix33<T> sansScaling(const Matrix33<T> & mat,bool exc)
```

AST · строки 1164–1180

```
1166 Объявляет — Vec2<T> scl;
1167 Объявляет — T shr;
1168 Объявляет — T rot;
1169 Объявляет — Vec2<T> tran;
1171 Если (!extractSHRT (mat, scl, shr, rot, tran, exc))
1171   Возвращает mat
1173 Объявляет — Matrix33<T> M;
1175 Вызывает M.translate (tran)
1176 Вызывает M.rotate (rot)
1177 Вызывает M.shear (shr)
1179 Возвращает M
```

<a id="sym-1830118"></a>

## removeScaling

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 1184 · function

```
bool removeScaling(Matrix33<T> & mat,bool exc)
```

AST · строки 1184–1199

```
1186 Объявляет — Vec2<T> scl;
1187 Объявляет — T shr;
1188 Объявляет — T rot;
1189 Объявляет — Vec2<T> tran;
1191 Если (!extractSHRT (mat, scl, shr, rot, tran, exc))
1191   Возвращает false
1193 Вызывает mat.makeIdentity ()
1194 Вызывает mat.translate (tran)
1195 Вызывает mat.rotate (rot)
1196 Вызывает mat.shear (shr)
1198 Возвращает true
```

<a id="sym-1830119"></a>

## extractScalingAndShear

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 1203 · function

```
bool extractScalingAndShear(const Matrix33<T> & mat,Vec2<T> & scl,T & shr,bool exc)
```

AST · строки 1203–1210

```
1205 Объявляет — Matrix33<T> M (mat);
1207 Если (!extractAndRemoveScalingAndShear (M, scl, shr, exc))
1207   Возвращает false
1209 Возвращает true
```

<a id="sym-1830120"></a>

## sansScalingAndShear

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 1214 · function

```
Matrix33<T> sansScalingAndShear(const Matrix33<T> & mat,bool exc)
```

AST · строки 1214–1223

```
1216 Объявляет — Vec2<T> scl;
1217 Объявляет — T shr;
1218 Объявляет — Matrix33<T> M (mat);
1220 Если (!extractAndRemoveScalingAndShear (M, scl, shr, exc))
1220   Возвращает mat
1222 Возвращает M
```

<a id="sym-1830121"></a>

## removeScalingAndShear

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 1227 · function

```
bool removeScalingAndShear(Matrix33<T> & mat,bool exc)
```

AST · строки 1227–1235

```
1229 Объявляет — Vec2<T> scl;
1230 Объявляет — T shr;
1232 Если (!extractAndRemoveScalingAndShear (mat, scl, shr, exc))
1232   Возвращает false
1234 Возвращает true
```

<a id="sym-1830122"></a>

## extractAndRemoveScalingAndShear

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 1239 · function

```
bool extractAndRemoveScalingAndShear(Matrix33<T> & mat,Vec2<T> & scl,T & shr,bool exc)
```

AST · строки 1239–1321

```
1242 Объявляет — Vec2<T> row[2];
1244 Записывает в row[0] значение Vec2<T> (mat[0][0], mat[0][1])
1245 Записывает в row[1] значение Vec2<T> (mat[1][0], mat[1][1])
1247 Объявляет — T maxVal = 0;
1248 Цикл — for (int i = 0; i < 2; i++)
1249   Цикл — for (int j = 0; j < 2; j++)
1250     Если (IMATH_INTERNAL_NAMESPACE::abs (mat[i][j]) > maxVal)
1251       Записывает в maxVal значение IMATH_INTERNAL_NAMESPACE::abs (mat[i][j])
1261 Если (maxVal != 0)
1263   Цикл — for (int i = 0; i < 2; i++)
1264     Если (!checkForZeroScaleInRow (maxVal, row[i], exc))
1265       Возвращает false
1266     Иначе
1267       Обновляет row[i] операцией /= с maxVal
1271 Записывает в scl.x значение row[0].length ()
1272 Если (!checkForZeroScaleInRow (scl.x, row[0], exc))
1272   Возвращает false
1275 Обновляет row[0] операцией /= с scl.x
1287 Записывает в shr значение row[0].dot (row[1])
1288 Обновляет row[1] операцией -= с shr * row[0]
1291 Записывает в scl.y значение row[1].length ()
1292 Если (!checkForZeroScaleInRow (scl.y, row[1], exc))
1292   Возвращает false
1295 Обновляет row[1] операцией /= с scl.y
1296 Обновляет shr операцией /= с scl.y
1302 Если (row[0].x * row[1].y - row[0].y * row[1].x < 0)
1304   Обновляет row[1].x операцией *= с -1
1305   Обновляет row[1].y операцией *= с -1
1306   Обновляет scl.y операцией *= с -1
1307   Обновляет shr операцией *= с -1
1312 Цикл — for (int i = 0; i < 2; i++)
1314   Записывает в mat[i][0] значение row[i].x
1315   Записывает в mat[i][1] значение row[i].y
1318 Обновляет scl операцией *= с maxVal
1320 Возвращает true
```

<a id="sym-1830123"></a>

## extractEuler

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 1325 · function

```
void extractEuler(const Matrix22<T> & mat,T & rot)
```

AST · строки 1325–1342

```
1331 Объявляет — Vec2<T> i (mat[0][0], mat[0][1]);
1332 Объявляет — Vec2<T> j (mat[1][0], mat[1][1]);
1334 Вызывает i.normalize ()
1335 Вызывает j.normalize ()
1341 Записывает в rot значение -std::atan2 (j[0], i[0])
```

<a id="sym-1830124"></a>

## extractEuler

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 1346 · function

```
void extractEuler(const Matrix33<T> & mat,T & rot)
```

AST · строки 1346–1363

```
1352 Объявляет — Vec2<T> i (mat[0][0], mat[0][1]);
1353 Объявляет — Vec2<T> j (mat[1][0], mat[1][1]);
1355 Вызывает i.normalize ()
1356 Вызывает j.normalize ()
1362 Записывает в rot значение -std::atan2 (j[0], i[0])
```

<a id="sym-1830125"></a>

## extractSHRT

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 1367 · function

```
bool extractSHRT(const Matrix33<T> & mat,Vec2<T> & s,T & h,T & r,Vec2<T> & t,bool exc)
```

AST · строки 1367–1381

```
1370 Объявляет — Matrix33<T> rot;
1372 Записывает в rot значение mat
1373 Если (!extractAndRemoveScalingAndShear (rot, s, h, exc))
1373   Возвращает false
1375 Вызывает extractEuler (rot, r)
1377 Записывает в t.x значение mat[2][0]
1378 Записывает в t.y значение mat[2][1]
1380 Возвращает true
```

<a id="sym-1830126"></a>

## checkForZeroScaleInRow

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 1386 · function

```
bool checkForZeroScaleInRow(const T & scl,const Vec2<T> & row,bool exc)
```

AST · строки 1386–1402

```
1388 Цикл — for (int i = 0; i < 2; i++)
1390   Если ((abs (scl) < 1 && abs (row[i]) >= std::numeric_limits<T>::max () * abs (scl)))
1393     Если (exc)
1394       Выбрасывает исключение — throw std::domain_error ( "Cannot remove zero scaling from matrix.");
1396     Иначе
1397       Возвращает false
1401 Возвращает true
```

<a id="sym-1830127"></a>

## outerProduct

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 1407 · function

```
Matrix33<T> outerProduct(const Vec3<T> & a,const Vec3<T> & b)
```

AST · строки 1407–1419

```
1409 Возвращает Matrix33<T> ( a.x * b.x, a.x * b.y, a.x * b.z, a.y * b.x, a.y * b.y, a.y * b.z, a.z * b.x, a.z * b.y, a.z * b.z)
```

<a id="sym-1830128"></a>

## procrustesRotationAndTranslation

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 1437 · prototype

```
M44d procrustesRotationAndTranslation(const Vec3<T> * A,const Vec3<T> * B,const T * weights,const size_t numPoints,const bool doScaling=false)
```

Комментарий исходника

```
Computes the translation and rotation that brings the 'from' points
as close as possible to the 'to' points under the Frobenius norm.
To be more specific, let x be the matrix of 'from' points and y be
the matrix of 'to' points, we want to find the matrix A of the form
[ R t ]
[ 0 1 ]
that minimizes
|| (A*x - y)^T * W * (A*x - y) ||_F
If doScaling is true, then a uniform scale is allowed also.
@param A From points
@param B To points
@param weights Per-point weights
@param numPoints The number of points in `A`, `B`, and `weights` (must be equal)
@param doScaling If true, include a scaling transformation
@return The procrustes transformation
```

<a id="sym-1830129"></a>

## procrustesRotationAndTranslation

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 1459 · prototype

```
M44d procrustesRotationAndTranslation(const Vec3<T> * A,const Vec3<T> * B,const size_t numPoints,const bool doScaling=false)
```

Комментарий исходника

```
Computes the translation and rotation that brings the 'from' points
as close as possible to the 'to' points under the Frobenius norm.
To be more specific, let x be the matrix of 'from' points and y be
the matrix of 'to' points, we want to find the matrix A of the form
[ R t ]
[ 0 1 ]
that minimizes
|| (A*x - y)^T * W * (A*x - y) ||_F
If doScaling is true, then a uniform scale is allowed also.
@param A From points
@param B To points
@param numPoints The number of points in `A` and `B` (must be equal)
@param doScaling If true, include a scaling transformation
@return The procrustes transformation
```

<a id="sym-1830130"></a>

## jacobiSVD

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 1481 · prototype

```
void jacobiSVD(const Matrix33<T> & A,Matrix33<T> & U,Vec3<T> & S,Matrix33<T> & V,const T tol=std::numeric_limits<T>::epsilon (),const bool forcePositiveDeterminant=false)
```

Комментарий исходника

```
Compute the SVD of a 3x3 matrix using Jacobi transformations.  This method
should be quite accurate (competitive with LAPACK) even for poorly
conditioned matrices, and because it has been written specifically for the
3x3/4x4 case it is much faster than calling out to LAPACK.

The SVD of a 3x3/4x4 matrix A is defined as follows:
A = U * S * V^T
where S is the diagonal matrix of singular values and both U and V are
orthonormal.  By convention, the entries S are all positive and sorted from
the largest to the smallest.  However, some uses of this function may
require that the matrix U*V^T have positive determinant; in this case, we
may make the smallest singular value negative to ensure that this is
satisfied.

Currently only available for single- and double-precision matrices.
```

<a id="sym-1830131"></a>

## jacobiSVD

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 1505 · prototype

```
void jacobiSVD(const Matrix44<T> & A,Matrix44<T> & U,Vec4<T> & S,Matrix44<T> & V,const T tol=std::numeric_limits<T>::epsilon (),const bool forcePositiveDeterminant=false)
```

Комментарий исходника

```
Compute the SVD of a 3x3 matrix using Jacobi transformations.  This method
should be quite accurate (competitive with LAPACK) even for poorly
conditioned matrices, and because it has been written specifically for the
3x3/4x4 case it is much faster than calling out to LAPACK.

The SVD of a 3x3/4x4 matrix A is defined as follows:
A = U * S * V^T
where S is the diagonal matrix of singular values and both U and V are
orthonormal.  By convention, the entries S are all positive and sorted from
the largest to the smallest.  However, some uses of this function may
require that the matrix U*V^T have positive determinant; in this case, we
may make the smallest singular value negative to ensure that this is
satisfied.

Currently only available for single- and double-precision matrices.
```

<a id="sym-1830132"></a>

## jacobiEigenSolver

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 1524 · prototype

```
void jacobiEigenSolver(Matrix33<T> & A,Vec3<T> & S,Matrix33<T> & V,const T tol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830133"></a>

## jacobiEigenSolver

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 1536 · function

```
void jacobiEigenSolver(Matrix33<T> & A,Vec3<T> & S,Matrix33<T> & V)
```

AST · строки 1536–1539

```
1538 Вызывает jacobiEigenSolver (A, S, V, std::numeric_limits<T>::epsilon ())
```

<a id="sym-1830134"></a>

## jacobiEigenSolver

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 1552 · prototype

```
void jacobiEigenSolver(Matrix44<T> & A,Vec4<T> & S,Matrix44<T> & V,const T tol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830135"></a>

## jacobiEigenSolver

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 1564 · function

```
void jacobiEigenSolver(Matrix44<T> & A,Vec4<T> & S,Matrix44<T> & V)
```

AST · строки 1564–1567

```
1566 Вызывает jacobiEigenSolver (A, S, V, std::numeric_limits<T>::epsilon ())
```

<a id="sym-1830136"></a>

## maxEigenVector

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 1571 · prototype

```
void maxEigenVector(TM & A,TV & S)
```

Комментарий исходника

```
Compute a eigenvector corresponding to the abs max eigenvalue
of a real symmetric matrix using Jacobi transformation.
```

<a id="sym-1830137"></a>

## minEigenVector

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathMatrixAlgo.h, строка 1575 · prototype

```
void minEigenVector(TM & A,TV & S)
```

Комментарий исходника

```
Compute a eigenvector corresponding to the abs min eigenvalue
of a real symmetric matrix using Jacobi transformation.
```

<a id="sym-1830138"></a>

## Plane3::Plane3

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathPlane.h, строка 49 · function

```
IMATH_HOSTDEVICE Plane3::Plane3()
```

Границы Ctags · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-1830139"></a>

## Plane3::Plane3

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathPlane.h, строка 53 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 Plane3::Plane3(const Vec3<T> & normal,T distance)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830151)

<a id="sym-1830140"></a>

## Plane3::Plane3

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathPlane.h, строка 57 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 Plane3::Plane3(const Vec3<T> & point,const Vec3<T> & normal)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830152)

<a id="sym-1830141"></a>

## Plane3::Plane3

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathPlane.h, строка 60 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 Plane3::Plane3(const Vec3<T> & point1,const Vec3<T> & point2,const Vec3<T> & point3)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830150)

Комментарий исходника

```
Initialize with three points
```

<a id="sym-1830142"></a>

## Plane3::set

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathPlane.h, строка 72 · prototype

```
IMATH_HOSTDEVICE void Plane3::set(const Vec3<T> & normal,T distance)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830155)

<a id="sym-1830143"></a>

## Plane3::set

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathPlane.h, строка 76 · prototype

```
IMATH_HOSTDEVICE void Plane3::set(const Vec3<T> & point,const Vec3<T> & normal)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830154)

<a id="sym-1830144"></a>

## Plane3::set

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathPlane.h, строка 80 · prototype

```
IMATH_HOSTDEVICE void Plane3::set(const Vec3<T> & point1,const Vec3<T> & point2,const Vec3<T> & point3)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830153)

<a id="sym-1830145"></a>

## Plane3::intersect

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathPlane.h, строка 92 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 bool Plane3::intersect(const Line3<T> & line,Vec3<T> & intersection) const
```

[Разбор связанной реализации](symbols-1831.md#sym-1830159)

Комментарий исходника

```
Determine if a line intersects the plane.
@param line The line
@param[out] intersection The point of intersection
@return True if the line intersects the plane.
```

<a id="sym-1830146"></a>

## Plane3::intersectT

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathPlane.h, строка 100 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 bool Plane3::intersectT(const Line3<T> & line,T & parameter) const
```

[Разбор связанной реализации](symbols-1831.md#sym-1830160)

<a id="sym-1830147"></a>

## Plane3::distanceTo

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathPlane.h, строка 104 · prototype

```
IMATH_HOSTDEVICE T Plane3::distanceTo(const Vec3<T> & point) const
```

[Разбор связанной реализации](symbols-1831.md#sym-1830156)

<a id="sym-1830148"></a>

## Plane3::reflectPoint

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathPlane.h, строка 108 · prototype

```
IMATH_HOSTDEVICE Vec3<T> Plane3::reflectPoint(const Vec3<T> & point) const
```

[Разбор связанной реализации](symbols-1831.md#sym-1830157)

<a id="sym-1830149"></a>

## Plane3::reflectVector

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathPlane.h, строка 112 · prototype

```
IMATH_HOSTDEVICE Vec3<T> Plane3::reflectVector(const Vec3<T> & vec) const
```

[Разбор связанной реализации](symbols-1831.md#sym-1830158)

<a id="sym-1830150"></a>

## Plane3::Plane3

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathPlane.h, строка 130 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 Plane3::Plane3(const Vec3<T> & p0,const Vec3<T> & p1,const Vec3<T> & p2)
```

AST · строки 130–134

```
133 Вызывает set (p0, p1, p2)
```

<a id="sym-1830151"></a>

## Plane3::Plane3

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathPlane.h, строка 137 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 Plane3::Plane3(const Vec3<T> & n,T d)
```

AST · строки 137–141

```
140 Вызывает set (n, d)
```

<a id="sym-1830152"></a>

## Plane3::Plane3

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathPlane.h, строка 144 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 Plane3::Plane3(const Vec3<T> & p,const Vec3<T> & n)
```

AST · строки 144–148

```
147 Вызывает set (p, n)
```

<a id="sym-1830153"></a>

## Plane3::set

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathPlane.h, строка 152 · function

```
IMATH_HOSTDEVICE void Plane3::set(const Vec3<T> & point1,const Vec3<T> & point2,const Vec3<T> & point3)
```

AST · строки 152–160

```
157 Записывает в normal значение (point2 - point1) % (point3 - point1)
158 Вызывает normal.normalize ()
159 Записывает в distance значение normal ^ point1
```

<a id="sym-1830154"></a>

## Plane3::set

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathPlane.h, строка 164 · function

```
IMATH_HOSTDEVICE void Plane3::set(const Vec3<T> & point,const Vec3<T> & n)
```

AST · строки 164–169

```
166 Записывает в normal значение n
167 Вызывает normal.normalize ()
168 Записывает в distance значение normal ^ point
```

<a id="sym-1830155"></a>

## Plane3::set

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathPlane.h, строка 173 · function

```
IMATH_HOSTDEVICE void Plane3::set(const Vec3<T> & n,T d)
```

AST · строки 173–178

```
175 Записывает в normal значение n
176 Вызывает normal.normalize ()
177 Записывает в distance значение d
```

<a id="sym-1830156"></a>

## Plane3::distanceTo

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathPlane.h, строка 182 · function

```
IMATH_HOSTDEVICE T Plane3::distanceTo(const Vec3<T> & point) const
```

AST · строки 182–185

```
184 Возвращает (point ^ normal) - distance
```

<a id="sym-1830157"></a>

## Plane3::reflectPoint

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathPlane.h, строка 189 · function

```
IMATH_HOSTDEVICE Vec3<T> Plane3::reflectPoint(const Vec3<T> & point) const
```

AST · строки 189–192

```
191 Возвращает normal * distanceTo (point) * -2.0 + point
```

<a id="sym-1830158"></a>

## Plane3::reflectVector

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathPlane.h, строка 196 · function

```
IMATH_HOSTDEVICE Vec3<T> Plane3::reflectVector(const Vec3<T> & v) const
```

AST · строки 196–199

```
198 Возвращает normal * (normal ^ v) * 2.0 - v
```

<a id="sym-1830159"></a>

## Plane3::intersect

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathPlane.h, строка 203 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 bool Plane3::intersect(const Line3<T> & line,Vec3<T> & point) const
```

AST · строки 203–210

```
205 Объявляет — T d = normal ^ line.dir;
206 Если (d == 0.0)
206   Возвращает false
207 Объявляет — T t = -((normal ^ line.pos) - distance) / d;
208 Записывает в point значение line (t)
209 Возвращает true
```

<a id="sym-1830160"></a>

## Plane3::intersectT

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathPlane.h, строка 214 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 bool Plane3::intersectT(const Line3<T> & line,T & t) const
```

AST · строки 214–220

```
216 Объявляет — T d = normal ^ line.dir;
217 Если (d == 0.0)
217   Возвращает false
218 Записывает в t значение -((normal ^ line.pos) - distance) / d
219 Возвращает true
```

<a id="sym-1830161"></a>

## operator <<

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathPlane.h, строка 225 · function

```
std::ostream & operator <<(std::ostream & o,const Plane3<T> & plane)
```

AST · строки 225–228

```
227 Возвращает o << "(" << plane.normal << ", " << plane.distance << ")"
```

<a id="sym-1830162"></a>

## operator *

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathPlane.h, строка 233 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 Plane3<T> operator *(const Plane3<T> & plane,const Matrix44<T> & M)
```

AST · строки 233–261

```
240 Объявляет — Vec3<T> dir1 = Vec3<T> (1, 0, 0) % plane.normal;
241 Объявляет — T dir1Len = dir1 ^ dir1;
243 Объявляет — Vec3<T> tmp = Vec3<T> (0, 1, 0) % plane.normal;
244 Объявляет — T tmpLen = tmp ^ tmp;
246 Если (tmpLen > dir1Len)
248   Записывает в dir1 значение tmp
249   Записывает в dir1Len значение tmpLen
252 Записывает в tmp значение Vec3<T> (0, 0, 1) % plane.normal
253 Записывает в tmpLen значение tmp ^ tmp
255 Если (tmpLen > dir1Len)
255   Записывает в dir1 значение tmp
257 Объявляет — Vec3<T> dir2 = dir1 % plane.normal;
258 Объявляет — Vec3<T> point = plane.distance * plane.normal;
260 Возвращает Plane3<T> (point * M, (point + dir2) * M, (point + dir1) * M)
```

<a id="sym-1830163"></a>

## operator -

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathPlane.h, строка 266 · function

```
IMATH_HOSTDEVICE Plane3<T> operator -(const Plane3<T> & plane)
```

AST · строки 266–269

```
268 Возвращает Plane3<T> (-plane.normal, -plane.distance)
```

<a id="sym-1830164"></a>

## Quat::operator [] 

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 61 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 T & Quat::operator [] (int index)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830228)

<a id="sym-1830165"></a>

## Quat::operator [] 

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 65 · prototype

```
IMATH_HOSTDEVICE T Quat::operator [] (int index) const
```

[Разбор связанной реализации](symbols-1831.md#sym-1830229)

Комментарий исходника

```
Element access: q[0] is the real part, (q[1],q[2],q[3]) is the
imaginary part.
```

<a id="sym-1830166"></a>

## Quat::Quat

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 71 · prototype

```
IMATH_HOSTDEVICE  Quat::Quat()
```

[Разбор связанной реализации](symbols-1831.md#sym-1830215)

Комментарий исходника

```
Default constructor is the identity quat
```

<a id="sym-1830167"></a>

## Quat::Quat

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 74 · prototype

```
IMATH_HOSTDEVICE  Quat::Quat(const Quat & q)
```

Комментарий исходника

```
Copy constructor
```

<a id="sym-1830168"></a>

## Quat::Quat

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 78 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 Quat::Quat(const Quat<S> & q)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830216)

Комментарий исходника

```
Construct from a quaternion of a another base type
```

<a id="sym-1830169"></a>

## Quat::Quat

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 81 · prototype

```
IMATH_HOSTDEVICE  Quat::Quat(T s,T i,T j,T k)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830217)

Комментарий исходника

```
Initialize with real part `s` and imaginary vector 1(i,j,k)`
```

<a id="sym-1830170"></a>

## Quat::Quat

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 84 · prototype

```
IMATH_HOSTDEVICE  Quat::Quat(T s,Vec3<T> d)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830218)

Комментарий исходника

```
Initialize with real part `s` and imaginary vector `d`
```

<a id="sym-1830171"></a>

## Quat::identity

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 87 · prototype

```
IMATH_HOSTDEVICE Quat<T> Quat::identity()
```

[Разбор связанной реализации](symbols-1831.md#sym-1830220)

Комментарий исходника

```
The identity quaternion
```

<a id="sym-1830172"></a>

## Quat::operator =

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 91 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Quat<T> & Quat::operator =(const Quat<T> & q)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830221)

<a id="sym-1830173"></a>

## Quat::~Quat

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 94 · prototype

```
Quat::~Quat()
```

Комментарий исходника

```
Destructor
```

<a id="sym-1830174"></a>

## Quat::operator *=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 106 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Quat<T> & Quat::operator *=(const Quat<T> & q)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830222)

<a id="sym-1830175"></a>

## Quat::operator *=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 111 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Quat<T> & Quat::operator *=(T t)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830223)

<a id="sym-1830176"></a>

## Quat::operator /=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 115 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Quat<T> & Quat::operator /=(const Quat<T> & q)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830224)

<a id="sym-1830177"></a>

## Quat::operator /=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 120 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Quat<T> & Quat::operator /=(T t)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830225)

<a id="sym-1830178"></a>

## Quat::operator +=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 124 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Quat<T> & Quat::operator +=(const Quat<T> & q)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830226)

<a id="sym-1830179"></a>

## Quat::operator -=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 128 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Quat<T> & Quat::operator -=(const Quat<T> & q)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830227)

<a id="sym-1830180"></a>

## Quat::operator ==

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 133 · prototype

```
IMATH_HOSTDEVICE bool Quat::operator ==(const Quat<S> & q) const
```

[Разбор связанной реализации](symbols-1831.md#sym-1830230)

<a id="sym-1830181"></a>

## Quat::operator !=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 138 · prototype

```
IMATH_HOSTDEVICE bool Quat::operator !=(const Quat<S> & q) const
```

[Разбор связанной реализации](symbols-1831.md#sym-1830231)

<a id="sym-1830182"></a>

## Quat::length

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 146 · prototype

```
IMATH_HOSTDEVICE T Quat::length() const
```

[Разбор связанной реализации](symbols-1831.md#sym-1830233)

Комментарий исходника

```
Return the R4 length
```

<a id="sym-1830183"></a>

## Quat::angle

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 149 · prototype

```
IMATH_HOSTDEVICE T Quat::angle() const
```

[Разбор связанной реализации](symbols-1831.md#sym-1830248)

Комментарий исходника

```
Return the angle of the axis/angle representation
```

<a id="sym-1830184"></a>

## Quat::axis

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 152 · prototype

```
IMATH_HOSTDEVICE Vec3<T> Quat::axis() const
```

[Разбор связанной реализации](symbols-1831.md#sym-1830249)

Комментарий исходника

```
Return the axis of the axis/angle representation
```

<a id="sym-1830185"></a>

## Quat::toMatrix33

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 155 · prototype

```
IMATH_HOSTDEVICE Matrix33<T> Quat::toMatrix33() const
```

[Разбор связанной реализации](symbols-1831.md#sym-1830253)

Комментарий исходника

```
Return a 3x3 rotation matrix
```

<a id="sym-1830186"></a>

## Quat::toMatrix44

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 158 · prototype

```
IMATH_HOSTDEVICE Matrix44<T> Quat::toMatrix44() const
```

[Разбор связанной реализации](symbols-1831.md#sym-1830254)

Комментарий исходника

```
Return a 4x4 rotation matrix
```

<a id="sym-1830187"></a>

## Quat::log

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 161 · prototype

```
IMATH_HOSTDEVICE Quat<T> Quat::log() const
```

[Разбор связанной реализации](symbols-1831.md#sym-1830246)

Комментарий исходника

```
Return the logarithm of the quaterion
```

<a id="sym-1830188"></a>

## Quat::exp

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 164 · prototype

```
IMATH_HOSTDEVICE Quat<T> Quat::exp() const
```

[Разбор связанной реализации](symbols-1831.md#sym-1830247)

Комментарий исходника

```
Return the exponent of the quaterion
```

<a id="sym-1830189"></a>

## Quat::invert

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 173 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 Quat<T> & Quat::invert()
```

[Разбор связанной реализации](symbols-1831.md#sym-1830237)

Комментарий исходника

```
Invert in place: this = 1 / this.
@return const reference to this.
```

<a id="sym-1830190"></a>

## Quat::inverse

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 176 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 Quat<T> Quat::inverse() const
```

[Разбор связанной реализации](symbols-1831.md#sym-1830236)

Комментарий исходника

```
Return 1/this, leaving this unchanged.
```

<a id="sym-1830191"></a>

## Quat::normalize

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 180 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 Quat<T> & Quat::normalize()
```

[Разбор связанной реализации](symbols-1831.md#sym-1830234)

Комментарий исходника

```
Normalize in place
@return const reference to this.
```

<a id="sym-1830192"></a>

## Quat::normalized

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 184 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 Quat<T> Quat::normalized() const
```

[Разбор связанной реализации](symbols-1831.md#sym-1830235)

<a id="sym-1830193"></a>

## Quat::rotateVector

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 188 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 Vec3<T> Quat::rotateVector(const Vec3<T> & original) const
```

[Разбор связанной реализации](symbols-1831.md#sym-1830238)

<a id="sym-1830194"></a>

## Quat::euclideanInnerProduct

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 192 · prototype

```
IMATH_HOSTDEVICE T Quat::euclideanInnerProduct(const Quat<T> & q) const
```

[Разбор связанной реализации](symbols-1831.md#sym-1830239)

<a id="sym-1830195"></a>

## Quat::setAxisAngle

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 198 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 Quat<T> & Quat::setAxisAngle(const Vec3<T> & axis,T radians)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830250)

<a id="sym-1830196"></a>

## Quat::setRotation

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 204 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 Quat<T> & Quat::setRotation(const Vec3<T> & fromDirection,const Vec3<T> & toDirection)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830251)

<a id="sym-1830197"></a>

## Quat::setRotationInternal

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 214 · prototype

```
IMATH_HOSTDEVICE void Quat::setRotationInternal(const Vec3<T> & f0,const Vec3<T> & t0,Quat<T> & q)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830252)

<a id="sym-1830198"></a>

## slerp

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 220 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 Quat<T> slerp(const Quat<T> & q1,const Quat<T> & q2,T t)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830241)

<a id="sym-1830199"></a>

## slerpShortestArc

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 224 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 Quat<T> slerpShortestArc(const Quat<T> & q1,const Quat<T> & q2,T t)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830242)

<a id="sym-1830200"></a>

## squad

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 227 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 Quat<T> squad(const Quat<T> & q1,const Quat<T> & q2,const Quat<T> & qa,const Quat<T> & qb,T t)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830244)

<a id="sym-1830201"></a>

## intermediate

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 241 · prototype

```
IMATH_HOSTDEVICE void intermediate(const Quat<T> & q0,const Quat<T> & q1,const Quat<T> & q2,const Quat<T> & q3,Quat<T> & qa,Quat<T> & qb)
```

Комментарий исходника

```

From advanced Animation and Rendering Techniques by Watt and Watt,
Page 366:

computing the inner quadrangle points (qa and qb) to guarantee
tangent continuity.
```

<a id="sym-1830202"></a>

## operator *

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 251 · prototype

```
IMATH_HOSTDEVICE Matrix33<T> operator *(const Matrix33<T> & M,const Quat<T> & q)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830255)

<a id="sym-1830203"></a>

## operator *

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 255 · prototype

```
IMATH_HOSTDEVICE Matrix33<T> operator *(const Quat<T> & q,const Matrix33<T> & M)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830256)

<a id="sym-1830204"></a>

## operator <<

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 257 · prototype

```
std::ostream & operator <<(std::ostream & o,const Quat<T> & q)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830257)

<a id="sym-1830205"></a>

## operator *

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 261 · prototype

```
IMATH_HOSTDEVICE Quat<T> operator *(const Quat<T> & q1,const Quat<T> & q2)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830258)

<a id="sym-1830206"></a>

## operator /

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 265 · prototype

```
IMATH_HOSTDEVICE Quat<T> operator /(const Quat<T> & q1,const Quat<T> & q2)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830259)

<a id="sym-1830207"></a>

## operator /

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 269 · prototype

```
IMATH_HOSTDEVICE Quat<T> operator /(const Quat<T> & q,T t)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830260)

<a id="sym-1830208"></a>

## operator *

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 273 · prototype

```
IMATH_HOSTDEVICE Quat<T> operator *(const Quat<T> & q,T t)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830261)

<a id="sym-1830209"></a>

## operator *

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 277 · prototype

```
IMATH_HOSTDEVICE Quat<T> operator *(T t,const Quat<T> & q)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830262)

<a id="sym-1830210"></a>

## operator +

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 281 · prototype

```
IMATH_HOSTDEVICE Quat<T> operator +(const Quat<T> & q1,const Quat<T> & q2)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830263)

<a id="sym-1830211"></a>

## operator -

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 285 · prototype

```
IMATH_HOSTDEVICE Quat<T> operator -(const Quat<T> & q1,const Quat<T> & q2)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830264)

<a id="sym-1830212"></a>

## operator ~

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 288 · prototype

```
IMATH_HOSTDEVICE Quat<T> operator ~(const Quat<T> & q)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830265)

<a id="sym-1830213"></a>

## operator -

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 291 · prototype

```
IMATH_HOSTDEVICE Quat<T> operator -(const Quat<T> & q)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830266)

<a id="sym-1830214"></a>

## operator *

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 295 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 Vec3<T> operator *(const Vec3<T> & v,const Quat<T> & q)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830267)

<a id="sym-1830215"></a>

## Quat::Quat

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 308 · function

```
IMATH_HOSTDEVICE  Quat::Quat()
```

Границы Ctags · строки 308–312

```
310 Пустое тело функции.
```

<a id="sym-1830216"></a>

## Quat::Quat

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 317 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 Quat::Quat(const Quat<S> & q)
```

Границы Ctags · строки 317–322

```
320 Пустое тело функции.
```

<a id="sym-1830217"></a>

## Quat::Quat

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 325 · function

```
IMATH_HOSTDEVICE  Quat::Quat(T s,T i,T j,T k)
```

Границы Ctags · строки 325–330

```
328 Пустое тело функции.
```

<a id="sym-1830218"></a>

## Quat::Quat

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 333 · function

```
IMATH_HOSTDEVICE  Quat::Quat(T s,Vec3<T> d)
```

Границы Ctags · строки 333–338

```
336 Пустое тело функции.
```

<a id="sym-1830219"></a>

## Quat::Quat

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 341 · function

```
IMATH_HOSTDEVICE  Quat::Quat(const Quat<T> & q)
```

Границы Ctags · строки 341–346

```
344 Пустое тело функции.
```

<a id="sym-1830220"></a>

## Quat::identity

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 350 · function

```
IMATH_HOSTDEVICE Quat<T> Quat::identity()
```

AST · строки 350–353

```
352 Возвращает Quat<T> ()
```

<a id="sym-1830221"></a>

## Quat::operator =

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 357 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Quat<T> & Quat::operator =(const Quat<T> & q)
```

AST · строки 357–362

```
359 Записывает в r значение q.r
360 Записывает в v значение q.v
361 Возвращает *this
```

<a id="sym-1830222"></a>

## Quat::operator *=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 366 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Quat<T> & Quat::operator *=(const Quat<T> & q)
```

AST · строки 366–372

```
368 Объявляет — T rtmp = r * q.r - (v ^ q.v);
369 Записывает в v значение r * q.v + v * q.r + v % q.v
370 Записывает в r значение rtmp
371 Возвращает *this
```

<a id="sym-1830223"></a>

## Quat::operator *=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 376 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Quat<T> & Quat::operator *=(T t)
```

AST · строки 376–381

```
378 Обновляет r операцией *= с t
379 Обновляет v операцией *= с t
380 Возвращает *this
```

<a id="sym-1830224"></a>

## Quat::operator /=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 385 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Quat<T> & Quat::operator /=(const Quat<T> & q)
```

AST · строки 385–389

```
387 Записывает в *this значение *this * q.inverse ()
388 Возвращает *this
```

<a id="sym-1830225"></a>

## Quat::operator /=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 393 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Quat<T> & Quat::operator /=(T t)
```

AST · строки 393–398

```
395 Обновляет r операцией /= с t
396 Обновляет v операцией /= с t
397 Возвращает *this
```

<a id="sym-1830226"></a>

## Quat::operator +=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 402 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Quat<T> & Quat::operator +=(const Quat<T> & q)
```

AST · строки 402–407

```
404 Обновляет r операцией += с q.r
405 Обновляет v операцией += с q.v
406 Возвращает *this
```

<a id="sym-1830227"></a>

## Quat::operator -=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 411 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Quat<T> & Quat::operator -=(const Quat<T> & q)
```

AST · строки 411–416

```
413 Обновляет r операцией -= с q.r
414 Обновляет v операцией -= с q.v
415 Возвращает *this
```

<a id="sym-1830228"></a>

## Quat::operator [] 

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 420 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 T & Quat::operator [] (int index)
```

AST · строки 420–423

```
422 Возвращает index ? v[index - 1] : r
```

<a id="sym-1830229"></a>

## Quat::operator [] 

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 427 · function

```
IMATH_HOSTDEVICE T Quat::operator [] (int index) const
```

AST · строки 427–430

```
429 Возвращает index ? v[index - 1] : r
```

<a id="sym-1830230"></a>

## Quat::operator ==

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 435 · function

```
IMATH_HOSTDEVICE bool Quat::operator ==(const Quat<S> & q) const
```

AST · строки 435–438

```
437 Возвращает r == q.r && v == q.v
```

<a id="sym-1830231"></a>

## Quat::operator !=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 443 · function

```
IMATH_HOSTDEVICE bool Quat::operator !=(const Quat<S> & q) const
```

AST · строки 443–446

```
445 Возвращает r != q.r || v != q.v
```

<a id="sym-1830232"></a>

## operator ^

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 451 · function

```
IMATH_HOSTDEVICE T operator ^(const Quat<T> & q1,const Quat<T> & q2)
```

AST · строки 451–454

```
453 Возвращает q1.r * q2.r + (q1.v ^ q2.v)
```

<a id="sym-1830233"></a>

## Quat::length

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 458 · function

```
IMATH_HOSTDEVICE T Quat::length() const
```

AST · строки 458–461

```
460 Возвращает std::sqrt (r * r + (v ^ v))
```

<a id="sym-1830234"></a>

## Quat::normalize

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 465 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 Quat<T> & Quat::normalize()
```

AST · строки 465–479

```
467 Если (T l = length ())
469   Обновляет r операцией /= с l
470   Обновляет v операцией /= с l
472 Иначе
474   Записывает в r значение 1
475   Записывает в v значение Vec3<T> (0)
478 Возвращает *this
```

<a id="sym-1830235"></a>

## Quat::normalized

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 483 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 Quat<T> Quat::normalized() const
```

AST · строки 483–488

```
485 Если (T l = length ())
485   Возвращает Quat (r / l, v / l)
487 Возвращает Quat ()
```

<a id="sym-1830236"></a>

## Quat::inverse

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 492 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 Quat<T> Quat::inverse() const
```

AST · строки 492–502

```
500 Объявляет — T qdot = *this ^ *this;
501 Возвращает Quat (r / qdot, -v / qdot)
```

<a id="sym-1830237"></a>

## Quat::invert

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 506 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 Quat<T> & Quat::invert()
```

AST · строки 506–512

```
508 Объявляет — T qdot = (*this) ^ (*this);
509 Обновляет r операцией /= с qdot
510 Записывает в v значение -v / qdot
511 Возвращает *this
```

<a id="sym-1830238"></a>

## Quat::rotateVector

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 516 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 Vec3<T> Quat::rotateVector(const Vec3<T> & original) const
```

AST · строки 516–532

```
527 Объявляет — Quat<T> vec (0, original);
528 Объявляет — Quat<T> inv (*this);
529 Обновляет inv.v операцией *= с -1
530 Объявляет — Quat<T> result = *this * vec * inv;
531 Возвращает result.v
```

<a id="sym-1830239"></a>

## Quat::euclideanInnerProduct

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 536 · function

```
IMATH_HOSTDEVICE T Quat::euclideanInnerProduct(const Quat<T> & q) const
```

AST · строки 536–539

```
538 Возвращает r * q.r + v.x * q.v.x + v.y * q.v.y + v.z * q.v.z
```

<a id="sym-1830240"></a>

## angle4D

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 546 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 T angle4D(const Quat<T> & q1,const Quat<T> & q2)
```

AST · строки 546–555

```
548 Объявляет — Quat<T> d = q1 - q2;
549 Объявляет — T lengthD = std::sqrt (d ^ d);
551 Объявляет — Quat<T> s = q1 + q2;
552 Объявляет — T lengthS = std::sqrt (s ^ s);
554 Возвращает 2 * std::atan2 (lengthD, lengthS)
```

<a id="sym-1830241"></a>

## slerp

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 576 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 Quat<T> slerp(const Quat<T> & q1,const Quat<T> & q2,T t)
```

AST · строки 576–585

```
578 Объявляет — T a = angle4D (q1, q2);
579 Объявляет — T s = 1 - t;
581 Объявляет — Quat<T> q = sinx_over_x (s * a) / sinx_over_x (a) * s * q1 + sinx_over_x (t * a) / sinx_over_x (a) * t * q2;
584 Возвращает q.normalized ()
```

<a id="sym-1830242"></a>

## slerpShortestArc

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 593 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 Quat<T> slerpShortestArc(const Quat<T> & q1,const Quat<T> & q2,T t)
```

AST · строки 593–599

```
595 Если ((q1 ^ q2) >= 0)
596   Возвращает slerp (q1, q2, t)
597 Иначе
598   Возвращает slerp (q1, -q2, t)
```

<a id="sym-1830243"></a>

## spline

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 621 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 Quat<T> spline(const Quat<T> & q0,const Quat<T> & q1,const Quat<T> & q2,const Quat<T> & q3,T t)
```

AST · строки 621–633

```
628 Объявляет — Quat<T> qa = intermediate (q0, q1, q2);
629 Объявляет — Quat<T> qb = intermediate (q1, q2, q3);
630 Объявляет — Quat<T> result = squad (q1, qa, qb, q2, t);
632 Возвращает result
```

<a id="sym-1830244"></a>

## squad

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 644 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 Quat<T> squad(const Quat<T> & q1,const Quat<T> & qa,const Quat<T> & qb,const Quat<T> & q2,T t)
```

AST · строки 644–656

```
651 Объявляет — Quat<T> r1 = slerp (q1, q2, t);
652 Объявляет — Quat<T> r2 = slerp (qa, qb, t);
653 Объявляет — Quat<T> result = slerp (r1, r2, 2 * t * (1 - t));
655 Возвращает result
```

<a id="sym-1830245"></a>

## intermediate

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 662 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 Quat<T> intermediate(const Quat<T> & q0,const Quat<T> & q1,const Quat<T> & q2)
```

AST · строки 662–672

```
665 Объявляет — Quat<T> q1inv = q1.inverse ();
666 Объявляет — Quat<T> c1 = q1inv * q2;
667 Объявляет — Quat<T> c2 = q1inv * q0;
668 Объявляет — Quat<T> c3 = (T) (-0.25) * (c2.log () + c1.log ());
669 Объявляет — Quat<T> qa = q1 * c3.exp ();
670 Вызывает qa.normalize ()
671 Возвращает qa
```

<a id="sym-1830246"></a>

## Quat::log

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 676 · function

```
IMATH_HOSTDEVICE Quat<T> Quat::log() const
```

AST · строки 676–698

```
683 Объявляет — T theta = std::acos (std::min (r, (T) 1.0));
685 Если (theta == 0)
685   Возвращает Quat<T> (0, v)
687 Объявляет — T sintheta = std::sin (theta);
689 Объявляет — T k;
690 Если (std::abs (sintheta) < 1 && std::abs (theta) >= std::numeric_limits<T>::max () * std::abs (sintheta))
693   Записывает в k значение 1
694 Иначе
695   Записывает в k значение theta / sintheta
697 Возвращает Quat<T> ((T) 0, v.x * k, v.y * k, v.z * k)
```

<a id="sym-1830247"></a>

## Quat::exp

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 702 · function

```
IMATH_HOSTDEVICE Quat<T> Quat::exp() const
```

AST · строки 702–723

```
710 Объявляет — T theta = v.length ();
711 Объявляет — T sintheta = std::sin (theta);
713 Объявляет — T k;
714 Если (abs (theta) < 1 && abs (sintheta) >= std::numeric_limits<T>::max () * abs (theta))
716   Записывает в k значение 1
717 Иначе
718   Записывает в k значение sintheta / theta
720 Объявляет — T costheta = std::cos (theta);
722 Возвращает Quat<T> (costheta, v.x * k, v.y * k, v.z * k)
```

<a id="sym-1830248"></a>

## Quat::angle

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 727 · function

```
IMATH_HOSTDEVICE T Quat::angle() const
```

AST · строки 727–730

```
729 Возвращает 2 * std::atan2 (v.length (), r)
```

<a id="sym-1830249"></a>

## Quat::axis

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 734 · function

```
IMATH_HOSTDEVICE Vec3<T> Quat::axis() const
```

AST · строки 734–737

```
736 Возвращает v.normalized ()
```

<a id="sym-1830250"></a>

## Quat::setAxisAngle

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 741 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 Quat<T> & Quat::setAxisAngle(const Vec3<T> & axis,T radians)
```

AST · строки 741–746

```
743 Записывает в r значение std::cos (radians / 2)
744 Записывает в v значение axis.normalized () * std::sin (radians / 2)
745 Возвращает *this
```

<a id="sym-1830251"></a>

## Quat::setRotation

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 750 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 Quat<T> & Quat::setRotation(const Vec3<T> & from,const Vec3<T> & to)
```

AST · строки 750–820

```
768 Объявляет — Vec3<T> f0 = from.normalized ();
769 Объявляет — Vec3<T> t0 = to.normalized ();
771 Если ((f0 ^ t0) >= 0)
777   Вызывает setRotationInternal (f0, t0, *this)
779 Иначе
787   Объявляет — Vec3<T> h0 = (f0 + t0).normalized ();
789   Если ((h0 ^ h0) != 0)
791     Вызывает setRotationInternal (f0, h0, *this)
793     Объявляет — Quat<T> q;
794     Вызывает setRotationInternal (h0, t0, q)
796     Обновляет *this операцией *= с q
798   Иначе
806     Записывает в r значение T (0)
808     Объявляет — Vec3<T> f02 = f0 * f0;
810     Если (f02.x <= f02.y && f02.x <= f02.z)
811       Записывает в v значение (f0 % Vec3<T> (1, 0, 0)).normalized ()
812     Иначе
812       Если (f02.y <= f02.z)
813         Записывает в v значение (f0 % Vec3<T> (0, 1, 0)).normalized ()
814       Иначе
815         Записывает в v значение (f0 % Vec3<T> (0, 0, 1)).normalized ()
819 Возвращает *this
```

<a id="sym-1830252"></a>

## Quat::setRotationInternal

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 824 · function

```
IMATH_HOSTDEVICE void Quat::setRotationInternal(const Vec3<T> & f0,const Vec3<T> & t0,Quat<T> & q)
```

AST · строки 824–852

```
844 Объявляет — Vec3<T> h0 = (f0 + t0).normalized ();
850 Записывает в q.r значение f0 ^ h0
851 Записывает в q.v значение f0 % h0
```

<a id="sym-1830253"></a>

## Quat::toMatrix33

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 856 · function

```
IMATH_HOSTDEVICE Matrix33<T> Quat::toMatrix33() const
```

AST · строки 856–870

```
858 Возвращает Matrix33<T> ( 1 - 2 * (v.y * v.y + v.z * v.z), 2 * (v.x * v.y + v.z * r), 2 * (v.z * v.x - v.y * r), 2 * (v.x * v.y - v.z * r), 1 - 2 * (v.z * v.z + v.x * v.x), 2 * (v.y * v.z + v.x * r), 2 * (v.z * v.x + v.y * r), 2 * (v.y * v.z - v.x * r), 1 - 2 * (v.y * v.y + v.x * v.x))
```

<a id="sym-1830254"></a>

## Quat::toMatrix44

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 874 · function

```
IMATH_HOSTDEVICE Matrix44<T> Quat::toMatrix44() const
```

AST · строки 874–893

```
876 Возвращает Matrix44<T> ( 1 - 2 * (v.y * v.y + v.z * v.z), 2 * (v.x * v.y + v.z * r), 2 * (v.z * v.x - v.y * r), 0, 2 * (v.x * v.y - v.z * r), 1 - 2 * (v.z * v.z + v.x * v.x), 2 * (v.y * v.z + v.x * r), 0, 2 * (v.z * v.x + v.y * r), 2 * (v.y * v.z - v.x * r), 1 - 2 * (v.y * v.y + v.x * v.x), 0, 0, 0, 0, 1)
```

<a id="sym-1830255"></a>

## operator *

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 899 · function

```
IMATH_HOSTDEVICE Matrix33<T> operator *(const Matrix33<T> & M,const Quat<T> & q)
```

AST · строки 899–902

```
901 Возвращает M * q.toMatrix33 ()
```

<a id="sym-1830256"></a>

## operator *

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 908 · function

```
IMATH_HOSTDEVICE Matrix33<T> operator *(const Quat<T> & q,const Matrix33<T> & M)
```

AST · строки 908–911

```
910 Возвращает q.toMatrix33 () * M
```

<a id="sym-1830257"></a>

## operator <<

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 916 · function

```
std::ostream & operator <<(std::ostream & o,const Quat<T> & q)
```

AST · строки 916–920

```
918 Возвращает o << "(" << q.r << " " << q.v.x << " " << q.v.y << " " << q.v.z << ")"
```

<a id="sym-1830258"></a>

## operator *

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 925 · function

```
IMATH_HOSTDEVICE Quat<T> operator *(const Quat<T> & q1,const Quat<T> & q2)
```

AST · строки 925–929

```
927 Возвращает Quat<T> ( q1.r * q2.r - (q1.v ^ q2.v), q1.r * q2.v + q1.v * q2.r + q1.v % q2.v)
```

<a id="sym-1830259"></a>

## operator /

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 934 · function

```
IMATH_HOSTDEVICE Quat<T> operator /(const Quat<T> & q1,const Quat<T> & q2)
```

AST · строки 934–937

```
936 Возвращает q1 * q2.inverse ()
```

<a id="sym-1830260"></a>

## operator /

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 942 · function

```
IMATH_HOSTDEVICE Quat<T> operator /(const Quat<T> & q,T t)
```

AST · строки 942–945

```
944 Возвращает Quat<T> (q.r / t, q.v / t)
```

<a id="sym-1830261"></a>

## operator *

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 951 · function

```
IMATH_HOSTDEVICE Quat<T> operator *(const Quat<T> & q,T t)
```

AST · строки 951–954

```
953 Возвращает Quat<T> (q.r * t, q.v * t)
```

<a id="sym-1830262"></a>

## operator *

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 960 · function

```
IMATH_HOSTDEVICE Quat<T> operator *(T t,const Quat<T> & q)
```

AST · строки 960–963

```
962 Возвращает Quat<T> (q.r * t, q.v * t)
```

<a id="sym-1830263"></a>

## operator +

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 968 · function

```
IMATH_HOSTDEVICE Quat<T> operator +(const Quat<T> & q1,const Quat<T> & q2)
```

AST · строки 968–971

```
970 Возвращает Quat<T> (q1.r + q2.r, q1.v + q2.v)
```

<a id="sym-1830264"></a>

## operator -

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 976 · function

```
IMATH_HOSTDEVICE Quat<T> operator -(const Quat<T> & q1,const Quat<T> & q2)
```

AST · строки 976–979

```
978 Возвращает Quat<T> (q1.r - q2.r, q1.v - q2.v)
```

<a id="sym-1830265"></a>

## operator ~

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 984 · function

```
IMATH_HOSTDEVICE Quat<T> operator ~(const Quat<T> & q)
```

AST · строки 984–987

```
986 Возвращает Quat<T> (q.r, -q.v)
```

<a id="sym-1830266"></a>

## operator -

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 992 · function

```
IMATH_HOSTDEVICE Quat<T> operator -(const Quat<T> & q)
```

AST · строки 992–995

```
994 Возвращает Quat<T> (-q.r, -q.v)
```

<a id="sym-1830267"></a>

## operator *

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathQuat.h, строка 1001 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 Vec3<T> operator *(const Vec3<T> & v,const Quat<T> & q)
```

AST · строки 1001–1006

```
1003 Объявляет — Vec3<T> a = q.v % v;
1004 Объявляет — Vec3<T> b = q.v % a;
1005 Возвращает v + T (2) * (q.r * a + b)
```

<a id="sym-1830268"></a>

## Rand32::Rand32

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathRandom.h, строка 36 · prototype

```
IMATH_HOSTDEVICE Rand32::Rand32(unsigned long int seed=0)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830291)

Комментарий исходника

```
Constructor, given a seed
```

<a id="sym-1830269"></a>

## Rand32::init

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathRandom.h, строка 39 · prototype

```
IMATH_HOSTDEVICE void Rand32::init(unsigned long int seed)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830290)

Комментарий исходника

```
Re-initialize with a given seed
```

<a id="sym-1830270"></a>

## Rand32::nextb

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathRandom.h, строка 42 · prototype

```
IMATH_HOSTDEVICE bool Rand32::nextb()
```

[Разбор связанной реализации](symbols-1831.md#sym-1830293)

Комментарий исходника

```
Get the next value in the sequence (range: [false, true])
```

<a id="sym-1830271"></a>

## Rand32::nexti

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathRandom.h, строка 45 · prototype

```
IMATH_HOSTDEVICE unsigned long int Rand32::nexti()
```

[Разбор связанной реализации](symbols-1831.md#sym-1830294)

Комментарий исходника

```
Get the next value in the sequence (range: [0 ... 0xffffffff])
```

<a id="sym-1830272"></a>

## Rand32::nextf

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathRandom.h, строка 48 · prototype

```
IMATH_HOSTDEVICE IMATH_EXPORT float Rand32::nextf()
```

Комментарий исходника

```
Get the next value in the sequence (range: [0 ... 1[)
```

<a id="sym-1830273"></a>

## Rand32::nextf

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathRandom.h, строка 51 · prototype

```
IMATH_HOSTDEVICE float Rand32::nextf(float rangeMin,float rangeMax)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830295)

Комментарий исходника

```
Get the next value in the sequence (range [rangeMin ... rangeMax[)
```

<a id="sym-1830274"></a>

## Rand32::next

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathRandom.h, строка 54 · prototype

```
IMATH_HOSTDEVICE void Rand32::next()
```

[Разбор связанной реализации](symbols-1831.md#sym-1830292)

<a id="sym-1830275"></a>

## Rand48::Rand48

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathRandom.h, строка 66 · prototype

```
IMATH_HOSTDEVICE Rand48::Rand48(unsigned long int seed=0)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830297)

Комментарий исходника

```
Constructor
```

<a id="sym-1830276"></a>

## Rand48::init

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathRandom.h, строка 69 · prototype

```
IMATH_HOSTDEVICE void Rand48::init(unsigned long int seed)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830296)

Комментарий исходника

```
Re-initialize with a given seed
```

<a id="sym-1830277"></a>

## Rand48::nextb

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathRandom.h, строка 72 · prototype

```
IMATH_HOSTDEVICE bool Rand48::nextb()
```

[Разбор связанной реализации](symbols-1831.md#sym-1830298)

Комментарий исходника

```
Get the next value in the sequence (range: [false, true])
```

<a id="sym-1830278"></a>

## Rand48::nexti

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathRandom.h, строка 75 · prototype

```
IMATH_HOSTDEVICE long int Rand48::nexti()
```

[Разбор связанной реализации](symbols-1831.md#sym-1830299)

Комментарий исходника

```
Get the next value in the sequence (range: [0 ... 0x7fffffff])
```

<a id="sym-1830279"></a>

## Rand48::nextf

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathRandom.h, строка 78 · prototype

```
IMATH_HOSTDEVICE double Rand48::nextf()
```

[Разбор связанной реализации](symbols-1831.md#sym-1830300)

Комментарий исходника

```
Get the next value in the sequence (range: [0 ... 1[)
```

<a id="sym-1830280"></a>

## Rand48::nextf

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathRandom.h, строка 81 · prototype

```
IMATH_HOSTDEVICE double Rand48::nextf(double rangeMin,double rangeMax)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830301)

Комментарий исходника

```
Get the next value in the sequence (range [rangeMin ... rangeMax[)
```

<a id="sym-1830281"></a>

## solidSphereRand

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathRandom.h, строка 90 · prototype

```
IMATH_HOSTDEVICE Vec solidSphereRand(Rand & rand)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830302)

Комментарий исходника

```
Return random points uniformly distributed in a sphere with
radius 1 around the origin (distance from origin <= 1).
```

<a id="sym-1830282"></a>

## hollowSphereRand

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathRandom.h, строка 95 · prototype

```
IMATH_HOSTDEVICE Vec hollowSphereRand(Rand & rand)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830303)

Комментарий исходника

```
Return random points uniformly distributed on the surface of
a sphere with radius 1 around the origin.
```

<a id="sym-1830283"></a>

## gaussRand

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathRandom.h, строка 99 · prototype

```
IMATH_HOSTDEVICE float gaussRand(Rand & rand)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830304)

Комментарий исходника

```
Return random numbers with a normal (Gaussian)
distribution with zero mean and unit variance.
```

<a id="sym-1830284"></a>

## gaussSphereRand

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathRandom.h, строка 105 · prototype

```
IMATH_HOSTDEVICE Vec gaussSphereRand(Rand & rand)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830305)

Комментарий исходника

```
Return random points whose distance from the origin
has a normal (Gaussian) distribution with zero mean
and unit variance.
```

<a id="sym-1830285"></a>

## erand48

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathRandom.h, строка 112 · prototype

```
IMATH_HOSTDEVICE IMATH_EXPORT double erand48(unsigned short state[3])
```

Комментарий исходника

```
@cond Doxygen_Suppress
```

<a id="sym-1830286"></a>

## drand48

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathRandom.h, строка 113 · prototype

```
IMATH_HOSTDEVICE IMATH_EXPORT double drand48()
```

Реализация для этой записи пока не установлена.

<a id="sym-1830287"></a>

## nrand48

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathRandom.h, строка 114 · prototype

```
IMATH_HOSTDEVICE IMATH_EXPORT long int nrand48(unsigned short state[3])
```

Реализация для этой записи пока не установлена.

<a id="sym-1830288"></a>

## lrand48

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathRandom.h, строка 115 · prototype

```
IMATH_HOSTDEVICE IMATH_EXPORT long int lrand48()
```

Реализация для этой записи пока не установлена.

<a id="sym-1830289"></a>

## srand48

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathRandom.h, строка 116 · prototype

```
IMATH_HOSTDEVICE IMATH_EXPORT void srand48(long int seed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830290"></a>

## Rand32::init

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathRandom.h, строка 124 · function

```
IMATH_HOSTDEVICE void Rand32::init(unsigned long int seed)
```

AST · строки 124–127

```
126 Записывает в _state значение (seed * 0xa5a573a5L) ^ 0x5a5a5a5aL
```

<a id="sym-1830291"></a>

## Rand32::Rand32

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathRandom.h, строка 129 · function

```
IMATH_HOSTDEVICE Rand32::Rand32(unsigned long int seed)
```

AST · строки 129–132

```
131 Вызывает init (seed)
```

<a id="sym-1830292"></a>

## Rand32::next

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathRandom.h, строка 135 · function

```
IMATH_HOSTDEVICE void Rand32::next()
```

AST · строки 135–138

```
137 Записывает в _state значение 1664525L * _state + 1013904223L
```

<a id="sym-1830293"></a>

## Rand32::nextb

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathRandom.h, строка 141 · function

```
IMATH_HOSTDEVICE bool Rand32::nextb()
```

AST · строки 141–146

```
143 Вызывает next ()
145 Возвращает !!(_state & 2147483648UL)
```

<a id="sym-1830294"></a>

## Rand32::nexti

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathRandom.h, строка 149 · function

```
IMATH_HOSTDEVICE unsigned long int Rand32::nexti()
```

AST · строки 149–153

```
151 Вызывает next ()
152 Возвращает _state & 0xffffffff
```

<a id="sym-1830295"></a>

## Rand32::nextf

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathRandom.h, строка 156 · function

```
IMATH_HOSTDEVICE float Rand32::nextf(float rangeMin,float rangeMax)
```

AST · строки 156–160

```
158 Объявляет — float f = nextf ();
159 Возвращает rangeMin * (1 - f) + rangeMax * f
```

<a id="sym-1830296"></a>

## Rand48::init

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathRandom.h, строка 163 · function

```
IMATH_HOSTDEVICE void Rand48::init(unsigned long int seed)
```

AST · строки 163–170

```
165 Записывает в seed значение (seed * 0xa5a573a5L) ^ 0x5a5a5a5aL
167 Записывает в _state[0] значение (unsigned short int) (seed & 0xFFFF)
168 Записывает в _state[1] значение (unsigned short int) ((seed >> 16) & 0xFFFF)
169 Записывает в _state[2] значение (unsigned short int) (seed & 0xFFFF)
```

<a id="sym-1830297"></a>

## Rand48::Rand48

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathRandom.h, строка 172 · function

```
IMATH_HOSTDEVICE Rand48::Rand48(unsigned long int seed)
```

AST · строки 172–175

```
174 Вызывает init (seed)
```

<a id="sym-1830298"></a>

## Rand48::nextb

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathRandom.h, строка 178 · function

```
IMATH_HOSTDEVICE bool Rand48::nextb()
```

AST · строки 178–181

```
180 Возвращает nrand48 (_state) & 1
```

<a id="sym-1830299"></a>

## Rand48::nexti

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathRandom.h, строка 184 · function

```
IMATH_HOSTDEVICE long int Rand48::nexti()
```

AST · строки 184–187

```
186 Возвращает nrand48 (_state)
```

<a id="sym-1830300"></a>

## Rand48::nextf

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathRandom.h, строка 190 · function

```
IMATH_HOSTDEVICE double Rand48::nextf()
```

AST · строки 190–193

```
192 Возвращает erand48 (_state)
```

<a id="sym-1830301"></a>

## Rand48::nextf

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathRandom.h, строка 196 · function

```
IMATH_HOSTDEVICE double Rand48::nextf(double rangeMin,double rangeMax)
```

AST · строки 196–200

```
198 Объявляет — double f = nextf ();
199 Возвращает rangeMin * (1 - f) + rangeMax * f
```

<a id="sym-1830302"></a>

## solidSphereRand

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathRandom.h, строка 204 · function

```
IMATH_HOSTDEVICE Vec solidSphereRand(Rand & rand)
```

AST · строки 204–215

```
206 Объявляет — Vec v;
208 Тело цикла — do
210   Цикл — for (unsigned int i = 0; i < Vec::dimensions (); i++)
211     Записывает в v[i] значение (typename Vec::BaseType) rand.nextf (-1, 1)
208 Условие продолжения — (v.length2 () > 1)
214 Возвращает v
```

<a id="sym-1830303"></a>

## hollowSphereRand

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathRandom.h, строка 219 · function

```
IMATH_HOSTDEVICE Vec hollowSphereRand(Rand & rand)
```

AST · строки 219–233

```
221 Объявляет — Vec v;
222 Объявляет — typename Vec::BaseType length;
224 Тело цикла — do
226   Цикл — for (unsigned int i = 0; i < Vec::dimensions (); i++)
227     Записывает в v[i] значение (typename Vec::BaseType) rand.nextf (-1, 1)
229   Записывает в length значение v.length ()
224 Условие продолжения — (length > 1 || length == 0)
232 Возвращает v / length
```

<a id="sym-1830304"></a>

## gaussRand

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathRandom.h, строка 237 · function

```
IMATH_HOSTDEVICE float gaussRand(Rand & rand)
```

AST · строки 237–251

```
239 Объявляет — float x;
240 Объявляет — float y;
241 Объявляет — float length2;
243 Тело цикла — do
245   Записывает в x значение float (rand.nextf (-1, 1))
246   Записывает в y значение float (rand.nextf (-1, 1))
247   Записывает в length2 значение x * x + y * y
243 Условие продолжения — (length2 >= 1 || length2 == 0)
250 Возвращает x * sqrt (-2 * log (double (length2)) / length2)
```

<a id="sym-1830305"></a>

## gaussSphereRand

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathRandom.h, строка 255 · function

```
IMATH_HOSTDEVICE Vec gaussSphereRand(Rand & rand)
```

AST · строки 255–258

```
257 Возвращает hollowSphereRand<Vec> (rand) * gaussRand (rand)
```

<a id="sym-1830306"></a>

## solveLinear

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathRoots.h, строка 46 · prototype

```
IMATH_INTERNAL_NAMESPACE_HEADER_ENTER IMATH_HOSTDEVICE IMATH_CONSTEXPR14 int solveLinear(T a,T b,T & x)
```

Комментарий исходника

```

Solve for x in the linear equation:

a * x + b == 0

@return 1 if the equation has a solution, 0 if there is no
solution, and -1 if all real numbers are solutions.
```

<a id="sym-1830307"></a>

## solveQuadratic

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathRoots.h, строка 57 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 int solveQuadratic(T a,T b,T c,T x[2])
```

Комментарий исходника

```

Solve for x in the quadratic equation:

a * x*x + b * x + c == 0

@return 2 if the equation has two solutions, 1 if the equation has
a single solution, 0 if there is no solution, and -1 if all real
numbers are solutions.
```

<a id="sym-1830308"></a>

## solveNormalizedCubic

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathRoots.h, строка 72 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 int solveNormalizedCubic(T r,T s,T t,T x[3])
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 208](symbols-1831.md#sym-1830314)

<a id="sym-1830309"></a>

## solveCubic

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathRoots.h, строка 86 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 int solveCubic(T a,T b,T c,T d,T x[3])
```

Комментарий исходника

```

Solve for x in the cubic equation:

a * x*x*x + b * x*x + c * x + d == 0

The equation is solved using Cardano's Formula; even though only
real solutions are produced, some intermediate results are complex
(std::complex<T>).

@return 0 if there is no solution, and -1 if all real
numbers are solutions, otherwise return the number of solutions.
```

<a id="sym-1830310"></a>

## solveLinear

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathRoots.h, строка 94 · function

```
IMATH_CONSTEXPR14 int solveLinear(T a,T b,T & x)
```

AST · строки 94–109

```
96 Если (a != 0)
98   Записывает в x значение -b / a
99   Возвращает 1
101 Иначе
101   Если (b != 0)
103     Возвращает 0
105   Иначе
107     Возвращает -1
```

<a id="sym-1830311"></a>

## solveQuadratic

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathRoots.h, строка 113 · function

```
IMATH_CONSTEXPR14 int solveQuadratic(T a,T b,T c,T x[2])
```

AST · строки 113–139

```
115 Если (a == 0)
115   Возвращает solveLinear (b, c, x[0])
116 Иначе
118   Объявляет — T D = b * b - 4 * a * c;
120   Если (D > 0)
122     Объявляет — T s = std::sqrt (D);
123     Объявляет — T q = -(b + (b > 0 ? 1 : -1) * s) / T (2);
125     Записывает в x[0] значение q / a
126     Записывает в x[1] значение c / q
127     Возвращает 2
129   Если (D == 0)
131     Записывает в x[0] значение -b / (2 * a)
132     Возвращает 1
134   Иначе
136     Возвращает 0
```

<a id="sym-1830312"></a>

## solveNormalizedCubic

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathRoots.h, строка 143 · function

```
IMATH_CONSTEXPR14 int solveNormalizedCubic(T r,T s,T t,T x[3])
```

AST · строки 143–199

```
145 Объявляет — T p = (3 * s - r * r) / 3;
146 Объявляет — T q = 2 * r * r * r / 27 - r * s / 3 + t;
147 Объявляет — T p3 = p / 3;
148 Объявляет — T q2 = q / 2;
149 Объявляет — T D = p3 * p3 * p3 + q2 * q2;
151 Если (D == 0 && p3 == 0)
153   Записывает в x[0] значение -r / 3
154   Записывает в x[1] значение -r / 3
155   Записывает в x[2] значение -r / 3
156   Возвращает 1
159 Если (D > 0)
161   Объявляет — auto real_root = [] (T a, T x) -> T { T sign = std::copysign (T (1), a); return sign * std::pow (sign * a, T (1) / x); };
166   Объявляет — T u = real_root (-q / 2 + std::sqrt (D), 3);
167   Объявляет — T v = -p / (T (3) * u);
169   Записывает в x[0] значение u + v - r / 3
170   Возвращает 1
173 Операция — namespace CN = COMPLEX_NAMESPACE;
174 Объявляет — CN::complex<T> u = CN::pow (-q / 2 + CN::sqrt (CN::complex<T> (D)), T (1) / T (3));
176 Объявляет — CN::complex<T> v = -p / (T (3) * u);
178 Объявляет — const T sqrt3 = T (1.73205080756887729352744634150587);
180 Объявляет — CN::complex<T> y0 (u + v);
181 Объявляет — CN::complex<T> y1 ( -(u + v) / T (2) + (u - v) / T (2) * CN::complex<T> (0, sqrt3));
183 Объявляет — CN::complex<T> y2 ( -(u + v) / T (2) - (u - v) / T (2) * CN::complex<T> (0, sqrt3));
186 Если (D == 0)
188   Записывает в x[0] значение y0.real () - r / 3
189   Записывает в x[1] значение y1.real () - r / 3
190   Возвращает 2
192 Иначе
194   Записывает в x[0] значение y0.real () - r / 3
195   Записывает в x[1] значение y1.real () - r / 3
196   Записывает в x[2] значение y2.real () - r / 3
197   Возвращает 3
```

<a id="sym-1830313"></a>

## solveNormalizedCubic::__anonee5cd1b40102

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathRoots.h, строка 161 · function

```
T solveNormalizedCubic::__anonee5cd1b40102(T a, T x)
```

Лямбда AST · строки 161–164

```
161 Захват лямбды — []
162 Объявляет — T sign = std::copysign (T (1), a);
163 Возвращает sign * std::pow (sign * a, T (1) / x)
```

<a id="sym-1830314"></a>

## solveCubic

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathRoots.h, строка 203 · function

```
IMATH_CONSTEXPR14 int solveCubic(T a,T b,T c,T d,T x[3])
```

AST · строки 203–210

```
205 Если (a == 0)
205   Возвращает solveQuadratic (b, c, d, x)
206 Иначе
208   Возвращает solveNormalizedCubic (b / a, c / a, d / a, x)
```

<a id="sym-1830315"></a>

## Shear6::operator [] 

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 132 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 T & Shear6::operator [] (int i)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830358)

Комментарий исходника

```
Element access

NB: This method of access uses dynamic array accesses which
can prevent compiler optimizations and force temporaries to be
stored to the stack and other missed vectorization
opportunities. Use of direct access to xy, xz, etc when
possible should be preferred.
```

<a id="sym-1830316"></a>

## Shear6::operator [] 

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 141 · prototype

```
IMATH_HOSTDEVICE const T & Shear6::operator [] (int i) const
```

[Разбор связанной реализации](symbols-1831.md#sym-1830359)

Комментарий исходника

```
Element access

NB: This method of access uses dynamic array accesses which
can prevent compiler optimizations and force temporaries to be
stored to the stack and other missed vectorization
opportunities. Use of direct access to xy, xz, etc when
possible should be preferred.
```

<a id="sym-1830317"></a>

## Shear6::Shear6

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 147 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 Shear6::Shear6()
```

[Разбор связанной реализации](symbols-1831.md#sym-1830360)

Комментарий исходника

```
Initialize to 0
```

<a id="sym-1830318"></a>

## Shear6::Shear6

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 150 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 Shear6::Shear6(T XY,T XZ,T YZ)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830361)

Комментарий исходника

```
Initialize to the given XY, XZ, YZ values
```

<a id="sym-1830319"></a>

## Shear6::Shear6

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 153 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 Shear6::Shear6(const Vec3<T> & v)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830362)

Комментарий исходника

```
Initialize to the given XY, XZ, YZ values held in (v.x, v.y, v.z)
```

<a id="sym-1830320"></a>

## Shear6::Shear6

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 157 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 Shear6::Shear6(const Vec3<S> & v)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830363)

Комментарий исходника

```
Initialize to the given XY, XZ, YZ values held in (v.x, v.y, v.z)
```

<a id="sym-1830321"></a>

## Shear6::Shear6

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 161 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 Shear6::Shear6(T XY,T XZ,T YZ,T YX,T ZX,T ZY)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830364)

<a id="sym-1830322"></a>

## Shear6::Shear6

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 164 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 Shear6::Shear6(const Shear6 & h)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830365)

Комментарий исходника

```
Copy constructor
```

<a id="sym-1830323"></a>

## Shear6::Shear6

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 168 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 Shear6::Shear6(const Shear6<S> & h)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830366)

Комментарий исходника

```
Construct from a Shear6 object of another base type
```

<a id="sym-1830324"></a>

## Shear6::operator =

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 172 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Shear6 & Shear6::operator =(const Shear6 & h)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830325"></a>

## Shear6::operator =

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 177 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Shear6 & Shear6::operator =(const Vec3<S> & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830326"></a>

## Shear6::~Shear6

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 180 · prototype

```
Shear6::~Shear6()
```

Явное объявление · строки 180–180

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1830327"></a>

## Shear6::setValue

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 189 · prototype

```
IMATH_HOSTDEVICE void Shear6::setValue(S XY,S XZ,S YZ,S YX,S ZX,S ZY)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830369)

Комментарий исходника

```
Set the value
```

<a id="sym-1830328"></a>

## Shear6::setValue

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 192 · prototype

```
IMATH_HOSTDEVICE void Shear6::setValue(const Shear6<S> & h)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830370)

Комментарий исходника

```
Set the value
```

<a id="sym-1830329"></a>

## Shear6::getValue

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 197 · prototype

```
IMATH_HOSTDEVICE void Shear6::getValue(S & XY,S & XZ,S & YZ,S & YX,S & ZX,S & ZY) const
```

[Разбор связанной реализации](symbols-1831.md#sym-1830371)

<a id="sym-1830330"></a>

## Shear6::getValue

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 200 · prototype

```
IMATH_HOSTDEVICE void Shear6::getValue(Shear6<S> & h) const
```

[Разбор связанной реализации](symbols-1831.md#sym-1830372)

Комментарий исходника

```
Return the value in `h`
```

<a id="sym-1830331"></a>

## Shear6::getValue

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 203 · prototype

```
IMATH_HOSTDEVICE T * Shear6::getValue()
```

[Разбор связанной реализации](symbols-1831.md#sym-1830373)

Комментарий исходника

```
Return a raw pointer to the array of values
```

<a id="sym-1830332"></a>

## Shear6::getValue

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 206 · prototype

```
IMATH_HOSTDEVICE const T * Shear6::getValue() const
```

[Разбор связанной реализации](symbols-1831.md#sym-1830374)

Комментарий исходника

```
Return a raw pointer to the array of values
```

<a id="sym-1830333"></a>

## Shear6::operator ==

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 215 · prototype

```
IMATH_HOSTDEVICE bool Shear6::operator ==(const Shear6<S> & h) const
```

[Разбор связанной реализации](symbols-1831.md#sym-1830375)

Комментарий исходника

```
Equality
```

<a id="sym-1830334"></a>

## Shear6::operator !=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 219 · prototype

```
IMATH_HOSTDEVICE bool Shear6::operator !=(const Shear6<S> & h) const
```

[Разбор связанной реализации](symbols-1831.md#sym-1830376)

Комментарий исходника

```
Inequality
```

<a id="sym-1830335"></a>

## Shear6::equalWithAbsError

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 226 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 bool Shear6::equalWithAbsError(const Shear6<T> & h,T e) const
```

[Разбор связанной реализации](symbols-1831.md#sym-1830377)

<a id="sym-1830336"></a>

## Shear6::equalWithRelError

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 233 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 bool Shear6::equalWithRelError(const Shear6<T> & h,T e) const
```

[Разбор связанной реализации](symbols-1831.md#sym-1830378)

<a id="sym-1830337"></a>

## Shear6::operator +=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 237 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Shear6 & Shear6::operator +=(const Shear6 & h)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830338"></a>

## Shear6::operator +

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 240 · prototype

```
IMATH_HOSTDEVICE Shear6 Shear6::operator +(const Shear6 & h) const
```

Комментарий исходника

```
Component-wise addition
```

<a id="sym-1830339"></a>

## Shear6::operator -=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 244 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Shear6 & Shear6::operator -=(const Shear6 & h)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830340"></a>

## Shear6::operator -

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 247 · prototype

```
IMATH_HOSTDEVICE Shear6 Shear6::operator -(const Shear6 & h) const
```

Комментарий исходника

```
Component-wise subtraction
```

<a id="sym-1830341"></a>

## Shear6::operator -

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 250 · prototype

```
IMATH_HOSTDEVICE Shear6 Shear6::operator -() const
```

Комментарий исходника

```
Component-wise multiplication by -1
```

<a id="sym-1830342"></a>

## Shear6::negate

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 253 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Shear6 & Shear6::negate()
```

Комментарий исходника

```
Component-wise multiplication by -1
```

<a id="sym-1830343"></a>

## Shear6::operator *=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 257 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Shear6 & Shear6::operator *=(const Shear6 & h)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830344"></a>

## Shear6::operator *=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 259 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Shear6 & Shear6::operator *=(T a)
```

Комментарий исходника

```
Scalar multiplication
```

<a id="sym-1830345"></a>

## Shear6::operator *

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 262 · prototype

```
IMATH_HOSTDEVICE Shear6 Shear6::operator *(const Shear6 & h) const
```

Комментарий исходника

```
Component-wise multiplication
```

<a id="sym-1830346"></a>

## Shear6::operator *

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 265 · prototype

```
IMATH_HOSTDEVICE Shear6 Shear6::operator *(T a) const
```

Комментарий исходника

```
Scalar multiplication
```

<a id="sym-1830347"></a>

## Shear6::operator /=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 269 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Shear6 & Shear6::operator /=(const Shear6 & h)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830348"></a>

## Shear6::operator /=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 272 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Shear6 & Shear6::operator /=(T a)
```

Комментарий исходника

```
Scalar division
```

<a id="sym-1830349"></a>

## Shear6::operator /

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 275 · prototype

```
IMATH_HOSTDEVICE Shear6 Shear6::operator /(const Shear6 & h) const
```

Комментарий исходника

```
Component-wise division
```

<a id="sym-1830350"></a>

## Shear6::operator /

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 278 · prototype

```
IMATH_HOSTDEVICE Shear6 Shear6::operator /(T a) const
```

Комментарий исходника

```
Scalar division
```

<a id="sym-1830351"></a>

## Shear6::baseTypeLowest

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 286 · function

```
IMATH_HOSTDEVICE T Shear6::baseTypeLowest()
```

Границы Ctags · строки 286–289

```
288 Возвращает std::numeric_limits<T>::lowest ()
```

<a id="sym-1830352"></a>

## Shear6::baseTypeMax

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 292 · function

```
IMATH_HOSTDEVICE T Shear6::baseTypeMax()
```

Границы Ctags · строки 292–295

```
294 Возвращает std::numeric_limits<T>::max ()
```

<a id="sym-1830353"></a>

## Shear6::baseTypeSmallest

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 298 · function

```
IMATH_HOSTDEVICE T Shear6::baseTypeSmallest()
```

Границы Ctags · строки 298–301

```
300 Возвращает std::numeric_limits<T>::min ()
```

<a id="sym-1830354"></a>

## Shear6::baseTypeEpsilon

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 304 · function

```
IMATH_HOSTDEVICE T Shear6::baseTypeEpsilon()
```

Границы Ctags · строки 304–307

```
306 Возвращает std::numeric_limits<T>::epsilon ()
```

<a id="sym-1830355"></a>

## Shear6::dimensions

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 312 · function

```
IMATH_HOSTDEVICE unsigned int Shear6::dimensions()
```

AST · строки 312–312

```
312 Возвращает 6
```

<a id="sym-1830356"></a>

## operator <<

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 321 · prototype

```
std::ostream & operator <<(std::ostream & s,const Shear6<T> & h)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830393)

Комментарий исходника

```
Stream output, as "(xy xz yz yx zx zy)"
```

<a id="sym-1830357"></a>

## operator *

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 325 · prototype

```
IMATH_HOSTDEVICE Shear6<T> operator *(S a,const Shear6<T> & h)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830394)

Комментарий исходника

```
Reverse multiplication: scalar * Shear6<T>
```

<a id="sym-1830358"></a>

## Shear6::operator [] 

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 345 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 T & Shear6::operator [] (int i)
```

AST · строки 345–348

```
347 Возвращает reinterpret_cast<T*> (this)[i]
```

<a id="sym-1830359"></a>

## Shear6::operator [] 

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 352 · function

```
IMATH_HOSTDEVICE const T & Shear6::operator [] (int i) const
```

AST · строки 352–355

```
354 Возвращает reinterpret_cast<const T*> (this)[i]
```

<a id="sym-1830360"></a>

## Shear6::Shear6

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 358 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 Shear6::Shear6()
```

AST · строки 358–361

```
360 Записывает в xy значение xz = yz = yx = zx = zy = 0
```

<a id="sym-1830361"></a>

## Shear6::Shear6

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 364 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 Shear6::Shear6(T XY,T XZ,T YZ)
```

AST · строки 364–372

```
366 Записывает в xy значение XY
367 Записывает в xz значение XZ
368 Записывает в yz значение YZ
369 Записывает в yx значение 0
370 Записывает в zx значение 0
371 Записывает в zy значение 0
```

<a id="sym-1830362"></a>

## Shear6::Shear6

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 375 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 Shear6::Shear6(const Vec3<T> & v)
```

AST · строки 375–383

```
377 Записывает в xy значение v.x
378 Записывает в xz значение v.y
379 Записывает в yz значение v.z
380 Записывает в yx значение 0
381 Записывает в zx значение 0
382 Записывает в zy значение 0
```

<a id="sym-1830363"></a>

## Shear6::Shear6

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 387 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 Shear6::Shear6(const Vec3<S> & v)
```

AST · строки 387–395

```
389 Записывает в xy значение T (v.x)
390 Записывает в xz значение T (v.y)
391 Записывает в yz значение T (v.z)
392 Записывает в yx значение 0
393 Записывает в zx значение 0
394 Записывает в zy значение 0
```

<a id="sym-1830364"></a>

## Shear6::Shear6

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 398 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 Shear6::Shear6(T XY,T XZ,T YZ,T YX,T ZX,T ZY)
```

AST · строки 398–407

```
401 Записывает в xy значение XY
402 Записывает в xz значение XZ
403 Записывает в yz значение YZ
404 Записывает в yx значение YX
405 Записывает в zx значение ZX
406 Записывает в zy значение ZY
```

<a id="sym-1830365"></a>

## Shear6::Shear6

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 410 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 Shear6::Shear6(const Shear6 & h)
```

AST · строки 410–418

```
412 Записывает в xy значение h.xy
413 Записывает в xz значение h.xz
414 Записывает в yz значение h.yz
415 Записывает в yx значение h.yx
416 Записывает в zx значение h.zx
417 Записывает в zy значение h.zy
```

<a id="sym-1830366"></a>

## Shear6::Shear6

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 422 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 Shear6::Shear6(const Shear6<S> & h)
```

AST · строки 422–430

```
424 Записывает в xy значение T (h.xy)
425 Записывает в xz значение T (h.xz)
426 Записывает в yz значение T (h.yz)
427 Записывает в yx значение T (h.yx)
428 Записывает в zx значение T (h.zx)
429 Записывает в zy значение T (h.zy)
```

<a id="sym-1830367"></a>

## Shear6::operator =

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 434 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Shear6<T> & Shear6::operator =(const Shear6 & h)
```

AST · строки 434–443

```
436 Записывает в xy значение h.xy
437 Записывает в xz значение h.xz
438 Записывает в yz значение h.yz
439 Записывает в yx значение h.yx
440 Записывает в zx значение h.zx
441 Записывает в zy значение h.zy
442 Возвращает *this
```

<a id="sym-1830368"></a>

## Shear6::operator =

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 448 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Shear6<T> & Shear6::operator =(const Vec3<S> & v)
```

AST · строки 448–457

```
450 Записывает в xy значение T (v.x)
451 Записывает в xz значение T (v.y)
452 Записывает в yz значение T (v.z)
453 Записывает в yx значение 0
454 Записывает в zx значение 0
455 Записывает в zy значение 0
456 Возвращает *this
```

<a id="sym-1830369"></a>

## Shear6::setValue

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 462 · function

```
IMATH_HOSTDEVICE void Shear6::setValue(S XY,S XZ,S YZ,S YX,S ZX,S ZY)
```

AST · строки 462–470

```
464 Записывает в xy значение T (XY)
465 Записывает в xz значение T (XZ)
466 Записывает в yz значение T (YZ)
467 Записывает в yx значение T (YX)
468 Записывает в zx значение T (ZX)
469 Записывает в zy значение T (ZY)
```

<a id="sym-1830370"></a>

## Shear6::setValue

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 475 · function

```
IMATH_HOSTDEVICE void Shear6::setValue(const Shear6<S> & h)
```

AST · строки 475–483

```
477 Записывает в xy значение T (h.xy)
478 Записывает в xz значение T (h.xz)
479 Записывает в yz значение T (h.yz)
480 Записывает в yx значение T (h.yx)
481 Записывает в zx значение T (h.zx)
482 Записывает в zy значение T (h.zy)
```

<a id="sym-1830371"></a>

## Shear6::getValue

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 488 · function

```
IMATH_HOSTDEVICE void Shear6::getValue(S & XY,S & XZ,S & YZ,S & YX,S & ZX,S & ZY) const
```

AST · строки 488–496

```
490 Записывает в XY значение S (xy)
491 Записывает в XZ значение S (xz)
492 Записывает в YZ значение S (yz)
493 Записывает в YX значение S (yx)
494 Записывает в ZX значение S (zx)
495 Записывает в ZY значение S (zy)
```

<a id="sym-1830372"></a>

## Shear6::getValue

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 501 · function

```
IMATH_HOSTDEVICE void Shear6::getValue(Shear6<S> & h) const
```

AST · строки 501–509

```
503 Записывает в h.xy значение S (xy)
504 Записывает в h.xz значение S (xz)
505 Записывает в h.yz значение S (yz)
506 Записывает в h.yx значение S (yx)
507 Записывает в h.zx значение S (zx)
508 Записывает в h.zy значение S (zy)
```

<a id="sym-1830373"></a>

## Shear6::getValue

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 513 · function

```
IMATH_HOSTDEVICE T * Shear6::getValue()
```

AST · строки 513–516

```
515 Возвращает (T*) &xy
```

<a id="sym-1830374"></a>

## Shear6::getValue

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 520 · function

```
IMATH_HOSTDEVICE const T * Shear6::getValue() const
```

AST · строки 520–523

```
522 Возвращает (const T*) &xy
```

<a id="sym-1830375"></a>

## Shear6::operator ==

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 528 · function

```
IMATH_HOSTDEVICE bool Shear6::operator ==(const Shear6<S> & h) const
```

AST · строки 528–532

```
530 Возвращает xy == h.xy && xz == h.xz && yz == h.yz && yx == h.yx && zx == h.zx && zy == h.zy
```

<a id="sym-1830376"></a>

## Shear6::operator !=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 537 · function

```
IMATH_HOSTDEVICE bool Shear6::operator !=(const Shear6<S> & h) const
```

AST · строки 537–541

```
539 Возвращает xy != h.xy || xz != h.xz || yz != h.yz || yx != h.yx || zx != h.zx || zy != h.zy
```

<a id="sym-1830377"></a>

## Shear6::equalWithAbsError

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 545 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 bool Shear6::equalWithAbsError(const Shear6<T> & h,T e) const
```

AST · строки 545–552

```
547 Цикл — for (int i = 0; i < 6; i++)
548   Если (!IMATH_INTERNAL_NAMESPACE::equalWithAbsError ((*this)[i], h[i], e))
549     Возвращает false
551 Возвращает true
```

<a id="sym-1830378"></a>

## Shear6::equalWithRelError

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 556 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 bool Shear6::equalWithRelError(const Shear6<T> & h,T e) const
```

AST · строки 556–563

```
558 Цикл — for (int i = 0; i < 6; i++)
559   Если (!IMATH_INTERNAL_NAMESPACE::equalWithRelError ((*this)[i], h[i], e))
560     Возвращает false
562 Возвращает true
```

<a id="sym-1830379"></a>

## Shear6::operator +=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 567 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Shear6<T> & Shear6::operator +=(const Shear6 & h)
```

AST · строки 567–576

```
569 Обновляет xy операцией += с h.xy
570 Обновляет xz операцией += с h.xz
571 Обновляет yz операцией += с h.yz
572 Обновляет yx операцией += с h.yx
573 Обновляет zx операцией += с h.zx
574 Обновляет zy операцией += с h.zy
575 Возвращает *this
```

<a id="sym-1830380"></a>

## Shear6::operator +

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 580 · function

```
IMATH_HOSTDEVICE Shear6<T> Shear6::operator +(const Shear6 & h) const
```

AST · строки 580–584

```
582 Возвращает Shear6 ( xy + h.xy, xz + h.xz, yz + h.yz, yx + h.yx, zx + h.zx, zy + h.zy)
```

<a id="sym-1830381"></a>

## Shear6::operator -=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 588 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Shear6<T> & Shear6::operator -=(const Shear6 & h)
```

AST · строки 588–597

```
590 Обновляет xy операцией -= с h.xy
591 Обновляет xz операцией -= с h.xz
592 Обновляет yz операцией -= с h.yz
593 Обновляет yx операцией -= с h.yx
594 Обновляет zx операцией -= с h.zx
595 Обновляет zy операцией -= с h.zy
596 Возвращает *this
```

<a id="sym-1830382"></a>

## Shear6::operator -

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 601 · function

```
IMATH_HOSTDEVICE Shear6<T> Shear6::operator -(const Shear6 & h) const
```

AST · строки 601–605

```
603 Возвращает Shear6 ( xy - h.xy, xz - h.xz, yz - h.yz, yx - h.yx, zx - h.zx, zy - h.zy)
```

<a id="sym-1830383"></a>

## Shear6::operator -

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 609 · function

```
IMATH_HOSTDEVICE Shear6<T> Shear6::operator -() const
```

AST · строки 609–612

```
611 Возвращает Shear6 (-xy, -xz, -yz, -yx, -zx, -zy)
```

<a id="sym-1830384"></a>

## Shear6::negate

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 616 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Shear6<T> & Shear6::negate()
```

AST · строки 616–625

```
618 Записывает в xy значение -xy
619 Записывает в xz значение -xz
620 Записывает в yz значение -yz
621 Записывает в yx значение -yx
622 Записывает в zx значение -zx
623 Записывает в zy значение -zy
624 Возвращает *this
```

<a id="sym-1830385"></a>

## Shear6::operator *=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 629 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Shear6<T> & Shear6::operator *=(const Shear6 & h)
```

AST · строки 629–638

```
631 Обновляет xy операцией *= с h.xy
632 Обновляет xz операцией *= с h.xz
633 Обновляет yz операцией *= с h.yz
634 Обновляет yx операцией *= с h.yx
635 Обновляет zx операцией *= с h.zx
636 Обновляет zy операцией *= с h.zy
637 Возвращает *this
```

<a id="sym-1830386"></a>

## Shear6::operator *=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 642 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Shear6<T> & Shear6::operator *=(T a)
```

AST · строки 642–651

```
644 Обновляет xy операцией *= с a
645 Обновляет xz операцией *= с a
646 Обновляет yz операцией *= с a
647 Обновляет yx операцией *= с a
648 Обновляет zx операцией *= с a
649 Обновляет zy операцией *= с a
650 Возвращает *this
```

<a id="sym-1830387"></a>

## Shear6::operator *

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 655 · function

```
IMATH_HOSTDEVICE Shear6<T> Shear6::operator *(const Shear6 & h) const
```

AST · строки 655–659

```
657 Возвращает Shear6 ( xy * h.xy, xz * h.xz, yz * h.yz, yx * h.yx, zx * h.zx, zy * h.zy)
```

<a id="sym-1830388"></a>

## Shear6::operator *

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 663 · function

```
IMATH_HOSTDEVICE Shear6<T> Shear6::operator *(T a) const
```

AST · строки 663–666

```
665 Возвращает Shear6 (xy * a, xz * a, yz * a, yx * a, zx * a, zy * a)
```

<a id="sym-1830389"></a>

## Shear6::operator /=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 670 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Shear6<T> & Shear6::operator /=(const Shear6 & h)
```

AST · строки 670–679

```
672 Обновляет xy операцией /= с h.xy
673 Обновляет xz операцией /= с h.xz
674 Обновляет yz операцией /= с h.yz
675 Обновляет yx операцией /= с h.yx
676 Обновляет zx операцией /= с h.zx
677 Обновляет zy операцией /= с h.zy
678 Возвращает *this
```

<a id="sym-1830390"></a>

## Shear6::operator /=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 683 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Shear6<T> & Shear6::operator /=(T a)
```

AST · строки 683–692

```
685 Обновляет xy операцией /= с a
686 Обновляет xz операцией /= с a
687 Обновляет yz операцией /= с a
688 Обновляет yx операцией /= с a
689 Обновляет zx операцией /= с a
690 Обновляет zy операцией /= с a
691 Возвращает *this
```

<a id="sym-1830391"></a>

## Shear6::operator /

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 696 · function

```
IMATH_HOSTDEVICE Shear6<T> Shear6::operator /(const Shear6 & h) const
```

AST · строки 696–700

```
698 Возвращает Shear6 ( xy / h.xy, xz / h.xz, yz / h.yz, yx / h.yx, zx / h.zx, zy / h.zy)
```

<a id="sym-1830392"></a>

## Shear6::operator /

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 704 · function

```
IMATH_HOSTDEVICE Shear6<T> Shear6::operator /(T a) const
```

AST · строки 704–707

```
706 Возвращает Shear6 (xy / a, xz / a, yz / a, yx / a, zx / a, zy / a)
```

<a id="sym-1830393"></a>

## operator <<

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 715 · function

```
std::ostream & operator <<(std::ostream & s,const Shear6<T> & h)
```

AST · строки 715–719

```
717 Возвращает s << '(' << h.xy << ' ' << h.xz << ' ' << h.yz << h.yx << ' ' << h.zx << ' ' << h.zy << ')'
```

<a id="sym-1830394"></a>

## operator *

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathShear.h, строка 727 · function

```
IMATH_HOSTDEVICE Shear6<T> operator *(S a,const Shear6<T> & h)
```

AST · строки 727–731

```
729 Возвращает Shear6<T> ( a * h.xy, a * h.xz, a * h.yz, a * h.yx, a * h.zx, a * h.zy)
```

<a id="sym-1830395"></a>

## Sphere3::Sphere3

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathSphere.h, строка 44 · function

```
IMATH_HOSTDEVICE  Sphere3::Sphere3()
```

Границы Ctags · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1830396"></a>

## Sphere3::Sphere3

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathSphere.h, строка 47 · function

```
IMATH_HOSTDEVICE  Sphere3::Sphere3(const Vec3<T> & c,T r)
```

Границы Ctags · строки 47–49

```
49 Пустое тело функции.
```

<a id="sym-1830397"></a>

## Sphere3::circumscribe

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathSphere.h, строка 58 · prototype

```
IMATH_HOSTDEVICE void Sphere3::circumscribe(const Box<Vec3<T>> & box)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830400)

Комментарий исходника

```
Set the center and radius of the sphere so that it tightly
encloses Box b.
```

<a id="sym-1830398"></a>

## Sphere3::intersect

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathSphere.h, строка 73 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 bool Sphere3::intersect(const Line3<T> & l,Vec3<T> & intersection) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1830399"></a>

## Sphere3::intersectT

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathSphere.h, строка 83 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 bool Sphere3::intersectT(const Line3<T> & l,T & t) const
```

[Разбор связанной реализации](symbols-1831.md#sym-1830401)

<a id="sym-1830400"></a>

## Sphere3::circumscribe

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathSphere.h, строка 100 · function

```
IMATH_HOSTDEVICE void Sphere3::circumscribe(const Box<Vec3<T>> & box)
```

AST · строки 100–104

```
102 Записывает в center значение T (0.5) * (box.min + box.max)
103 Записывает в radius значение (box.max - center).length ()
```

<a id="sym-1830401"></a>

## Sphere3::intersectT

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathSphere.h, строка 108 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 bool Sphere3::intersectT(const Line3<T> & line,T & t) const
```

AST · строки 108–145

```
110 Объявляет — bool doesIntersect = true;
112 Объявляет — Vec3<T> v = line.pos - center;
113 Объявляет — T B = T (2.0) * (line.dir ^ v);
114 Объявляет — T C = (v ^ v) - (radius * radius);
119 Объявляет — T discr = B * B - T (4.0) * C;
121 Если (discr < 0.0)
125   Записывает в doesIntersect значение false
127 Иначе
131   Объявляет — T sqroot = std::sqrt (discr);
132   Записывает в t значение (-B - sqroot) * T (0.5)
134   Если (t < 0.0)
138     Записывает в t значение (-B + sqroot) * T (0.5)
141   Если (t < 0.0)
141     Записывает в doesIntersect значение false
144 Возвращает doesIntersect
```

<a id="sym-1830402"></a>

## Sphere3::intersect

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathSphere.h, строка 149 · function

```
IMATH_CONSTEXPR14 bool Sphere3::intersect(const Line3<T> & line,Vec3<T> & intersection) const
```

AST · строки 149–162

```
151 Объявляет — T t (0);
153 Если (intersectT (line, t))
155   Записывает в intersection значение line (t)
156   Возвращает true
158 Иначе
160   Возвращает false
```

<a id="sym-1830403"></a>

## has_xy::test

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathTypeTraits.h, строка 90 · prototype

```
Yes & has_xy::test(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830404"></a>

## has_xy::test

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathTypeTraits.h, строка 93 · prototype

```
No & has_xy::test(...)
```

Комментарий исходника

```
Fallback, default to returning a No.
```

<a id="sym-1830405"></a>

## has_xyz::test

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathTypeTraits.h, строка 119 · prototype

```
Yes & has_xyz::test(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830406"></a>

## has_xyz::test

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathTypeTraits.h, строка 122 · prototype

```
No & has_xyz::test(...)
```

Комментарий исходника

```
Fallback, default to returning a No.
```

<a id="sym-1830407"></a>

## has_xyzw::test

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathTypeTraits.h, строка 149 · prototype

```
Yes & has_xyzw::test(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830408"></a>

## has_xyzw::test

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathTypeTraits.h, строка 152 · prototype

```
No & has_xyzw::test(...)
```

Комментарий исходника

```
Fallback, default to returning a No.
```

<a id="sym-1830409"></a>

## has_subscript::test

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathTypeTraits.h, строка 178 · prototype

```
Yes & has_subscript::test(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830410"></a>

## has_subscript::test

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathTypeTraits.h, строка 181 · prototype

```
No & has_subscript::test(...)
```

Комментарий исходника

```
Fallback, default to returning a No.
```

<a id="sym-1830411"></a>

## has_double_subscript::test

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathTypeTraits.h, строка 213 · prototype

```
Yes & has_double_subscript::test(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830412"></a>

## has_double_subscript::test

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathTypeTraits.h, строка 216 · prototype

```
No & has_double_subscript::test(...)
```

Комментарий исходника

```
Fallback, default to returning a No.
```

<a id="sym-1830413"></a>

## Vec2::operator [] 

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 70 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 T & Vec2::operator [] (int i)
```

Комментарий исходника

```
Element access by index.

NB: This method of access may use dynamic array accesses which
can prevent compiler optimizations and force temporaries to be
stored to the stack and other missed vectorization
opportunities. Use of direct access to x, y when
possible should be preferred.
```

<a id="sym-1830414"></a>

## Vec2::operator [] 

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 79 · prototype

```
IMATH_HOSTDEVICE const T & Vec2::operator [] (int i) const
```

[Разбор связанной реализации](symbols-1831.md#sym-1830650)

Комментарий исходника

```
Element access by index.

NB: This method of access may use dynamic array accesses which
can prevent compiler optimizations and force temporaries to be
stored to the stack and other missed vectorization
opportunities. Use of direct access to x, y when
possible should be preferred.
```

<a id="sym-1830415"></a>

## Vec2::Vec2

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 85 · prototype

```
IMATH_HOSTDEVICE Vec2::Vec2()
```

Комментарий исходника

```
Uninitialized by default
```

<a id="sym-1830416"></a>

## Vec2::Vec2

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 88 · prototype

```
IMATH_HOSTDEVICE  Vec2::Vec2(T a)
```

Комментарий исходника

```
Initialize to a scalar `(a,a)`
```

<a id="sym-1830417"></a>

## Vec2::Vec2

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 91 · prototype

```
IMATH_HOSTDEVICE  Vec2::Vec2(T a,T b)
```

Комментарий исходника

```
Initialize to given elements `(a,b)`
```

<a id="sym-1830418"></a>

## Vec2::Vec2

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 94 · prototype

```
IMATH_HOSTDEVICE  Vec2::Vec2(const Vec2 & v)
```

Комментарий исходника

```
Copy constructor
```

<a id="sym-1830419"></a>

## Vec2::Vec2

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 98 · prototype

```
IMATH_HOSTDEVICE  Vec2::Vec2(const Vec2<S> & v)
```

Комментарий исходника

```
Construct from Vec2 of another base type
```

<a id="sym-1830420"></a>

## Vec2::operator =

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 102 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Vec2 & Vec2::operator =(const Vec2 & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830421"></a>

## Vec2::~Vec2

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 105 · prototype

```
Vec2::~Vec2()
```

Комментарий исходника

```
Destructor
```

<a id="sym-1830422"></a>

## Vec2::Vec2

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 126 · function

```
IMATH_HOSTDEVICE  Vec2::Vec2(const V & v)
```

Границы Ctags · строки 126–128

```
128 Пустое тело функции.
```

<a id="sym-1830423"></a>

## Vec2::Vec2

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 133 · function

```
IMATH_HOSTDEVICE Vec2::Vec2(const V & v)
```

Границы Ctags · строки 133–134

```
134 Пустое тело функции.
```

<a id="sym-1830424"></a>

## Vec2::operator =

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 138 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Vec2 & Vec2::operator =(const V & v)
```

AST · строки 138–143

```
140 Записывает в x значение T (v.x)
141 Записывает в y значение T (v.y)
142 Возвращает *this
```

<a id="sym-1830425"></a>

## Vec2::operator =

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 148 · function

```
IMATH_HOSTDEVICE const Vec2 & Vec2::operator =(const V & v)
```

Границы Ctags · строки 148–153

```
150 Записывает в x значение T (v[0])
151 Записывает в y значение T (v[1])
152 Возвращает *this
```

<a id="sym-1830426"></a>

## Vec2::setValue

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 160 · prototype

```
IMATH_HOSTDEVICE void Vec2::setValue(S a,S b)
```

Комментарий исходника

```
Set the value
```

<a id="sym-1830427"></a>

## Vec2::setValue

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 164 · prototype

```
IMATH_HOSTDEVICE void Vec2::setValue(const Vec2<S> & v)
```

Комментарий исходника

```
Set the value
```

<a id="sym-1830428"></a>

## Vec2::getValue

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 168 · prototype

```
IMATH_HOSTDEVICE void Vec2::getValue(S & a,S & b) const
```

Комментарий исходника

```
Return the value in `a` and `b`
```

<a id="sym-1830429"></a>

## Vec2::getValue

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 172 · prototype

```
IMATH_HOSTDEVICE void Vec2::getValue(Vec2<S> & v) const
```

Комментарий исходника

```
Return the value in `v`
```

<a id="sym-1830430"></a>

## Vec2::getValue

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 175 · prototype

```
IMATH_HOSTDEVICE T * Vec2::getValue()
```

Комментарий исходника

```
Return a raw pointer to the array of values
```

<a id="sym-1830431"></a>

## Vec2::getValue

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 178 · prototype

```
IMATH_HOSTDEVICE const T * Vec2::getValue() const
```

Комментарий исходника

```
Return a raw pointer to the array of values
```

<a id="sym-1830432"></a>

## Vec2::operator ==

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 188 · prototype

```
IMATH_HOSTDEVICE bool Vec2::operator ==(const Vec2<S> & v) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1830433"></a>

## Vec2::operator !=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 193 · prototype

```
IMATH_HOSTDEVICE bool Vec2::operator !=(const Vec2<S> & v) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1830434"></a>

## Vec2::equalWithAbsError

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 201 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 bool Vec2::equalWithAbsError(const Vec2<T> & v,T e) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1830435"></a>

## Vec2::equalWithRelError

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 209 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 bool Vec2::equalWithRelError(const Vec2<T> & v,T e) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1830436"></a>

## Vec2::dot

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 212 · prototype

```
IMATH_HOSTDEVICE T Vec2::dot(const Vec2 & v) const
```

Комментарий исходника

```
Dot product
```

<a id="sym-1830437"></a>

## Vec2::operator ^

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 215 · prototype

```
IMATH_HOSTDEVICE T Vec2::operator ^(const Vec2 & v) const
```

Комментарий исходника

```
Dot product
```

<a id="sym-1830438"></a>

## Vec2::cross

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 219 · prototype

```
IMATH_HOSTDEVICE T Vec2::cross(const Vec2 & v) const
```

Комментарий исходника

```
Right-handed cross product, i.e. z component of
Vec3 (this->x, this->y, 0) % Vec3 (v.x, v.y, 0)
```

<a id="sym-1830439"></a>

## Vec2::operator %

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 223 · prototype

```
IMATH_HOSTDEVICE T Vec2::operator %(const Vec2 & v) const
```

Комментарий исходника

```
Right-handed cross product, i.e. z component of
Vec3 (this->x, this->y, 0) % Vec3 (v.x, v.y, 0)
```

<a id="sym-1830440"></a>

## Vec2::operator +=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 227 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Vec2 & Vec2::operator +=(const Vec2 & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830441"></a>

## Vec2::operator +

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 231 · prototype

```
IMATH_HOSTDEVICE Vec2 Vec2::operator +(const Vec2 & v) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1830442"></a>

## Vec2::operator -=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 235 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Vec2 & Vec2::operator -=(const Vec2 & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830443"></a>

## Vec2::operator -

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 239 · prototype

```
IMATH_HOSTDEVICE Vec2 Vec2::operator -(const Vec2 & v) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1830444"></a>

## Vec2::operator -

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 242 · prototype

```
IMATH_HOSTDEVICE Vec2 Vec2::operator -() const
```

Комментарий исходника

```
Component-wise multiplication by -1
```

<a id="sym-1830445"></a>

## Vec2::negate

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 245 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Vec2 & Vec2::negate()
```

Комментарий исходника

```
Component-wise multiplication by -1
```

<a id="sym-1830446"></a>

## Vec2::operator *=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 249 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Vec2 & Vec2::operator *=(const Vec2 & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830447"></a>

## Vec2::operator *=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 253 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Vec2 & Vec2::operator *=(T a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830448"></a>

## Vec2::operator *

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 257 · prototype

```
IMATH_HOSTDEVICE Vec2 Vec2::operator *(const Vec2 & v) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1830449"></a>

## Vec2::operator *

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 260 · prototype

```
IMATH_HOSTDEVICE Vec2 Vec2::operator *(T a) const
```

Комментарий исходника

```
Component-wise multiplication
```

<a id="sym-1830450"></a>

## Vec2::operator /=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 264 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Vec2 & Vec2::operator /=(const Vec2 & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830451"></a>

## Vec2::operator /=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 268 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Vec2 & Vec2::operator /=(T a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830452"></a>

## Vec2::operator /

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 272 · prototype

```
IMATH_HOSTDEVICE Vec2 Vec2::operator /(const Vec2 & v) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1830453"></a>

## Vec2::operator /

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 275 · prototype

```
IMATH_HOSTDEVICE Vec2 Vec2::operator /(T a) const
```

Комментарий исходника

```
Component-wise division
```

<a id="sym-1830454"></a>

## Vec2::length

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 283 · prototype

```
IMATH_HOSTDEVICE T Vec2::length() const
```

Комментарий исходника

```
Return the Euclidean norm
```

<a id="sym-1830455"></a>

## Vec2::length2

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 287 · prototype

```
IMATH_HOSTDEVICE T Vec2::length2() const
```

Комментарий исходника

```
Return the square of the Euclidean norm, i.e. the dot product
with itself.
```

<a id="sym-1830456"></a>

## Vec2::normalize

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 290 · prototype

```
IMATH_HOSTDEVICE const Vec2 & Vec2::normalize()
```

Комментарий исходника

```
Normalize in place. If length()==0, return a null vector.
```

<a id="sym-1830457"></a>

## Vec2::normalizeExc

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 293 · prototype

```
const Vec2 & Vec2::normalizeExc()
```

Комментарий исходника

```
Normalize in place. If length()==0, throw an exception.
```

<a id="sym-1830458"></a>

## Vec2::normalizeNonNull

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 298 · prototype

```
IMATH_HOSTDEVICE const Vec2 & Vec2::normalizeNonNull()
```

Комментарий исходника

```
Normalize without any checks for length()==0. Slightly faster
than the other normalization routines, but if v.length() is
0.0, the result is undefined.
```

<a id="sym-1830459"></a>

## Vec2::normalized

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 301 · prototype

```
IMATH_HOSTDEVICE Vec2<T> Vec2::normalized() const
```

Комментарий исходника

```
Return a normalized vector. Does not modify *this.
```

<a id="sym-1830460"></a>

## Vec2::normalizedExc

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 305 · prototype

```
Vec2<T> Vec2::normalizedExc() const
```

Комментарий исходника

```
Return a normalized vector. Does not modify *this. Throw an
exception if length()==0.
```

<a id="sym-1830461"></a>

## Vec2::normalizedNonNull

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 311 · prototype

```
IMATH_HOSTDEVICE Vec2<T> Vec2::normalizedNonNull() const
```

Комментарий исходника

```
Return a normalized vector. Does not modify *this, and does
not check for length()==0. Slightly faster than the other
normalization routines, but if v.length() is 0.0, the result
is undefined.
```

<a id="sym-1830462"></a>

## Vec2::baseTypeLowest

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 319 · function

```
IMATH_HOSTDEVICE T Vec2::baseTypeLowest()
```

Границы Ctags · строки 319–322

```
321 Возвращает std::numeric_limits<T>::lowest ()
```

<a id="sym-1830463"></a>

## Vec2::baseTypeMax

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 325 · function

```
IMATH_HOSTDEVICE T Vec2::baseTypeMax()
```

Границы Ctags · строки 325–328

```
327 Возвращает std::numeric_limits<T>::max ()
```

<a id="sym-1830464"></a>

## Vec2::baseTypeSmallest

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 331 · function

```
IMATH_HOSTDEVICE T Vec2::baseTypeSmallest()
```

Границы Ctags · строки 331–334

```
333 Возвращает std::numeric_limits<T>::min ()
```

<a id="sym-1830465"></a>

## Vec2::baseTypeEpsilon

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 337 · function

```
IMATH_HOSTDEVICE T Vec2::baseTypeEpsilon()
```

Границы Ctags · строки 337–340

```
339 Возвращает std::numeric_limits<T>::epsilon ()
```

<a id="sym-1830466"></a>

## Vec2::dimensions

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 345 · function

```
IMATH_HOSTDEVICE unsigned int Vec2::dimensions()
```

Границы Ctags · строки 345–348

```
347 Возвращает 2
```

<a id="sym-1830467"></a>

## Vec2::lengthTiny

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 355 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 T Vec2::lengthTiny() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1830468"></a>

## Vec3::operator [] 

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 379 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 T & Vec3::operator [] (int i)
```

Комментарий исходника

```
Element access by index.

NB: This method of access uses dynamic array accesses which
can prevent compiler optimizations and force temporaries to be
stored to the stack and other missed vectorization
opportunities. Use of direct access to x, y, z when
possible should be preferred.
```

<a id="sym-1830469"></a>

## Vec3::operator [] 

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 388 · prototype

```
IMATH_HOSTDEVICE const T & Vec3::operator [] (int i) const
```

Комментарий исходника

```
Element access by index.

NB: This method of access uses dynamic array accesses which
can prevent compiler optimizations and force temporaries to be
stored to the stack and other missed vectorization
opportunities. Use of direct access to x, y, z when
possible should be preferred.
```

<a id="sym-1830470"></a>

## Vec3::Vec3

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 394 · prototype

```
IMATH_HOSTDEVICE Vec3::Vec3()
```

Комментарий исходника

```
Uninitialized by default
```

<a id="sym-1830471"></a>

## Vec3::Vec3

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 397 · prototype

```
IMATH_HOSTDEVICE  Vec3::Vec3(T a)
```

Комментарий исходника

```
Initialize to a scalar `(a,a,a)`
```

<a id="sym-1830472"></a>

## Vec3::Vec3

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 400 · prototype

```
IMATH_HOSTDEVICE  Vec3::Vec3(T a,T b,T c)
```

Комментарий исходника

```
Initialize to given elements `(a,b,c)`
```

<a id="sym-1830473"></a>

## Vec3::Vec3

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 403 · prototype

```
IMATH_HOSTDEVICE  Vec3::Vec3(const Vec3 & v)
```

Комментарий исходника

```
Copy constructor
```

<a id="sym-1830474"></a>

## Vec3::Vec3

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 407 · prototype

```
IMATH_HOSTDEVICE  Vec3::Vec3(const Vec3<S> & v)
```

Комментарий исходника

```
Construct from Vec3 of another base type
```

<a id="sym-1830475"></a>

## Vec3::Vec3

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 413 · prototype

```
IMATH_HOSTDEVICE  Vec3::Vec3(const Vec4<S> & v)
```

Комментарий исходника

```
Vec4 to Vec3 conversion: divide x, y and z by w, even if w is
0.  The result depends on how the environment handles
floating-point exceptions.
```

<a id="sym-1830476"></a>

## Vec3::Vec3

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 419 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 Vec3::Vec3(const Vec4<S> & v,InfException)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830477"></a>

## Vec3::operator =

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 423 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Vec3 & Vec3::operator =(const Vec3 & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830478"></a>

## Vec3::~Vec3

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 426 · prototype

```
Vec3::~Vec3()
```

Комментарий исходника

```
Destructor
```

<a id="sym-1830479"></a>

## Vec3::Vec3

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 447 · function

```
IMATH_HOSTDEVICE  Vec3::Vec3(const V & v)
```

Границы Ctags · строки 447–449

```
449 Пустое тело функции.
```

<a id="sym-1830480"></a>

## Vec3::Vec3

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 455 · function

```
IMATH_HOSTDEVICE Vec3::Vec3(const V & v)
```

Границы Ctags · строки 455–457

```
457 Пустое тело функции.
```

<a id="sym-1830481"></a>

## Vec3::operator =

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 462 · function

```
IMATH_HOSTDEVICE const Vec3 & Vec3::operator =(const V & v)
```

Границы Ctags · строки 462–468

```
464 Записывает в x значение T (v.x)
465 Записывает в y значение T (v.y)
466 Записывает в z значение T (v.z)
467 Возвращает *this
```

<a id="sym-1830482"></a>

## Vec3::operator =

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 474 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Vec3 & Vec3::operator =(const V & v)
```

Границы Ctags · строки 474–480

```
476 Записывает в x значение T (v[0])
477 Записывает в y значение T (v[1])
478 Записывает в z значение T (v[2])
479 Возвращает *this
```

<a id="sym-1830483"></a>

## Vec3::setValue

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 489 · prototype

```
IMATH_HOSTDEVICE void Vec3::setValue(S a,S b,S c)
```

Комментарий исходника

```
Set the value
```

<a id="sym-1830484"></a>

## Vec3::setValue

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 493 · prototype

```
IMATH_HOSTDEVICE void Vec3::setValue(const Vec3<S> & v)
```

Комментарий исходника

```
Set the value
```

<a id="sym-1830485"></a>

## Vec3::getValue

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 497 · prototype

```
IMATH_HOSTDEVICE void Vec3::getValue(S & a,S & b,S & c) const
```

Комментарий исходника

```
Return the value in `a`, `b`, and `c`
```

<a id="sym-1830486"></a>

## Vec3::getValue

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 501 · prototype

```
IMATH_HOSTDEVICE void Vec3::getValue(Vec3<S> & v) const
```

Комментарий исходника

```
Return the value in `v`
```

<a id="sym-1830487"></a>

## Vec3::getValue

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 504 · prototype

```
IMATH_HOSTDEVICE T * Vec3::getValue()
```

Комментарий исходника

```
Return a raw pointer to the array of values
```

<a id="sym-1830488"></a>

## Vec3::getValue

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 507 · prototype

```
IMATH_HOSTDEVICE const T * Vec3::getValue() const
```

Комментарий исходника

```
Return a raw pointer to the array of values
```

<a id="sym-1830489"></a>

## Vec3::operator ==

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 517 · prototype

```
IMATH_HOSTDEVICE bool Vec3::operator ==(const Vec3<S> & v) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1830490"></a>

## Vec3::operator !=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 522 · prototype

```
IMATH_HOSTDEVICE bool Vec3::operator !=(const Vec3<S> & v) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1830491"></a>

## Vec3::equalWithAbsError

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 530 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 bool Vec3::equalWithAbsError(const Vec3<T> & v,T e) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1830492"></a>

## Vec3::equalWithRelError

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 538 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 bool Vec3::equalWithRelError(const Vec3<T> & v,T e) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1830493"></a>

## Vec3::dot

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 541 · prototype

```
IMATH_HOSTDEVICE T Vec3::dot(const Vec3 & v) const
```

Комментарий исходника

```
Dot product
```

<a id="sym-1830494"></a>

## Vec3::operator ^

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 544 · prototype

```
IMATH_HOSTDEVICE T Vec3::operator ^(const Vec3 & v) const
```

Комментарий исходника

```
Dot product
```

<a id="sym-1830495"></a>

## Vec3::cross

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 547 · prototype

```
IMATH_HOSTDEVICE Vec3 Vec3::cross(const Vec3 & v) const
```

Комментарий исходника

```
Right-handed cross product
```

<a id="sym-1830496"></a>

## Vec3::operator %=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 551 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Vec3 & Vec3::operator %=(const Vec3 & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830497"></a>

## Vec3::operator %

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 555 · prototype

```
IMATH_HOSTDEVICE Vec3 Vec3::operator %(const Vec3 & v) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1830498"></a>

## Vec3::operator +=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 559 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Vec3 & Vec3::operator +=(const Vec3 & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830499"></a>

## Vec3::operator +

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 563 · prototype

```
IMATH_HOSTDEVICE Vec3 Vec3::operator +(const Vec3 & v) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1830500"></a>

## Vec3::operator -=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 567 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Vec3 & Vec3::operator -=(const Vec3 & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830501"></a>

## Vec3::operator -

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 571 · prototype

```
IMATH_HOSTDEVICE Vec3 Vec3::operator -(const Vec3 & v) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1830502"></a>

## Vec3::operator -

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 574 · prototype

```
IMATH_HOSTDEVICE Vec3 Vec3::operator -() const
```

Комментарий исходника

```
Component-wise multiplication by -1
```

<a id="sym-1830503"></a>

## Vec3::negate

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 577 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Vec3 & Vec3::negate()
```

Комментарий исходника

```
Component-wise multiplication by -1
```

<a id="sym-1830504"></a>

## Vec3::operator *=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 581 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Vec3 & Vec3::operator *=(const Vec3 & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830505"></a>

## Vec3::operator *=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 585 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Vec3 & Vec3::operator *=(T a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830506"></a>

## Vec3::operator *

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 589 · prototype

```
IMATH_HOSTDEVICE Vec3 Vec3::operator *(const Vec3 & v) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1830507"></a>

## Vec3::operator *

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 592 · prototype

```
IMATH_HOSTDEVICE Vec3 Vec3::operator *(T a) const
```

Комментарий исходника

```
Component-wise multiplication
```

<a id="sym-1830508"></a>

## Vec3::operator /=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 596 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Vec3 & Vec3::operator /=(const Vec3 & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830509"></a>

## Vec3::operator /=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 600 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Vec3 & Vec3::operator /=(T a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830510"></a>

## Vec3::operator /

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 604 · prototype

```
IMATH_HOSTDEVICE Vec3 Vec3::operator /(const Vec3 & v) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1830511"></a>

## Vec3::operator /

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 607 · prototype

```
IMATH_HOSTDEVICE Vec3 Vec3::operator /(T a) const
```

Комментарий исходника

```
Component-wise division
```

<a id="sym-1830512"></a>

## Vec3::length

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 615 · prototype

```
IMATH_HOSTDEVICE T Vec3::length() const
```

Комментарий исходника

```
Return the Euclidean norm
```

<a id="sym-1830513"></a>

## Vec3::length2

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 619 · prototype

```
IMATH_HOSTDEVICE T Vec3::length2() const
```

Комментарий исходника

```
Return the square of the Euclidean norm, i.e. the dot product
with itself.
```

<a id="sym-1830514"></a>

## Vec3::normalize

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 622 · prototype

```
IMATH_HOSTDEVICE const Vec3 & Vec3::normalize()
```

Комментарий исходника

```
Normalize in place. If length()==0, return a null vector.
```

<a id="sym-1830515"></a>

## Vec3::normalizeExc

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 625 · prototype

```
const Vec3 & Vec3::normalizeExc()
```

Комментарий исходника

```
Normalize in place. If length()==0, throw an exception.
```

<a id="sym-1830516"></a>

## Vec3::normalizeNonNull

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 630 · prototype

```
IMATH_HOSTDEVICE const Vec3 & Vec3::normalizeNonNull()
```

Комментарий исходника

```
Normalize without any checks for length()==0. Slightly faster
than the other normalization routines, but if v.length() is
0.0, the result is undefined.
```

<a id="sym-1830517"></a>

## Vec3::normalized

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 634 · prototype

```
IMATH_HOSTDEVICE Vec3<T> Vec3::normalized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1830518"></a>

## Vec3::normalizedExc

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 638 · prototype

```
Vec3<T> Vec3::normalizedExc() const
```

Комментарий исходника

```
Return a normalized vector. Does not modify *this. Throw an
exception if length()==0.
```

<a id="sym-1830519"></a>

## Vec3::normalizedNonNull

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 644 · prototype

```
IMATH_HOSTDEVICE Vec3<T> Vec3::normalizedNonNull() const
```

Комментарий исходника

```
Return a normalized vector. Does not modify *this, and does
not check for length()==0. Slightly faster than the other
normalization routines, but if v.length() is 0.0, the result
is undefined.
```

<a id="sym-1830520"></a>

## Vec3::baseTypeLowest

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 652 · function

```
IMATH_HOSTDEVICE T Vec3::baseTypeLowest()
```

Границы Ctags · строки 652–655

```
654 Возвращает std::numeric_limits<T>::lowest ()
```

<a id="sym-1830521"></a>

## Vec3::baseTypeMax

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 658 · function

```
IMATH_HOSTDEVICE T Vec3::baseTypeMax()
```

Границы Ctags · строки 658–661

```
660 Возвращает std::numeric_limits<T>::max ()
```

<a id="sym-1830522"></a>

## Vec3::baseTypeSmallest

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 664 · function

```
IMATH_HOSTDEVICE T Vec3::baseTypeSmallest()
```

Границы Ctags · строки 664–667

```
666 Возвращает std::numeric_limits<T>::min ()
```

<a id="sym-1830523"></a>

## Vec3::baseTypeEpsilon

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 670 · function

```
IMATH_HOSTDEVICE T Vec3::baseTypeEpsilon()
```

Границы Ctags · строки 670–673

```
672 Возвращает std::numeric_limits<T>::epsilon ()
```

<a id="sym-1830524"></a>

## Vec3::dimensions

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 678 · function

```
IMATH_HOSTDEVICE unsigned int Vec3::dimensions()
```

Границы Ctags · строки 678–681

```
680 Возвращает 3
```

<a id="sym-1830525"></a>

## Vec3::lengthTiny

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 688 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 T Vec3::lengthTiny() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1830526"></a>

## Vec4::operator [] 

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 712 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 T & Vec4::operator [] (int i)
```

Комментарий исходника

```
Element access by index.

NB: This method of access uses dynamic array accesses which
can prevent compiler optimizations and force temporaries to be
stored to the stack and other missed vectorization
opportunities. Use of direct access to x, y, z, w when
possible should be preferred.
```

<a id="sym-1830527"></a>

## Vec4::operator [] 

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 721 · prototype

```
IMATH_HOSTDEVICE const T & Vec4::operator [] (int i) const
```

Комментарий исходника

```
Element access by index.

NB: This method of access uses dynamic array accesses which
can prevent compiler optimizations and force temporaries to be
stored to the stack and other missed vectorization
opportunities. Use of direct access to x, y, z, w when
possible should be preferred.
```

<a id="sym-1830528"></a>

## Vec4::Vec4

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 727 · prototype

```
IMATH_HOSTDEVICE Vec4::Vec4()
```

Комментарий исходника

```
Uninitialized by default
```

<a id="sym-1830529"></a>

## Vec4::Vec4

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 730 · prototype

```
IMATH_HOSTDEVICE  Vec4::Vec4(T a)
```

Комментарий исходника

```
Initialize to a scalar `(a,a,a,a)`
```

<a id="sym-1830530"></a>

## Vec4::Vec4

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 733 · prototype

```
IMATH_HOSTDEVICE  Vec4::Vec4(T a,T b,T c,T d)
```

Комментарий исходника

```
Initialize to given elements `(a,b,c,d)`
```

<a id="sym-1830531"></a>

## Vec4::Vec4

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 736 · prototype

```
IMATH_HOSTDEVICE  Vec4::Vec4(const Vec4 & v)
```

Комментарий исходника

```
Copy constructor
```

<a id="sym-1830532"></a>

## Vec4::Vec4

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 740 · prototype

```
IMATH_HOSTDEVICE  Vec4::Vec4(const Vec4<S> & v)
```

Комментарий исходника

```
Construct from Vec4 of another base type
```

<a id="sym-1830533"></a>

## Vec4::Vec4

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 744 · prototype

```
IMATH_HOSTDEVICE  Vec4::Vec4(const Vec3<S> & v)
```

Комментарий исходника

```
Vec3 to Vec4 conversion, sets w to 1.
```

<a id="sym-1830534"></a>

## Vec4::operator =

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 748 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Vec4 & Vec4::operator =(const Vec4 & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830535"></a>

## Vec4::~Vec4

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 751 · prototype

```
Vec4::~Vec4()
```

Комментарий исходника

```
Destructor
```

<a id="sym-1830536"></a>

## Vec4::Vec4

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 772 · function

```
IMATH_HOSTDEVICE  Vec4::Vec4(const V & v)
```

Границы Ctags · строки 772–774

```
774 Пустое тело функции.
```

<a id="sym-1830537"></a>

## Vec4::Vec4

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 780 · function

```
IMATH_HOSTDEVICE Vec4::Vec4(const V & v)
```

Границы Ctags · строки 780–782

```
782 Пустое тело функции.
```

<a id="sym-1830538"></a>

## Vec4::operator =

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 786 · function

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Vec4 & Vec4::operator =(const V & v)
```

AST · строки 786–793

```
788 Записывает в x значение T (v.x)
789 Записывает в y значение T (v.y)
790 Записывает в z значение T (v.z)
791 Записывает в w значение T (v.w)
792 Возвращает *this
```

<a id="sym-1830539"></a>

## Vec4::operator =

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 799 · function

```
IMATH_HOSTDEVICE const Vec4 & Vec4::operator =(const V & v)
```

Границы Ctags · строки 799–806

```
801 Записывает в x значение T (v[0])
802 Записывает в y значение T (v[1])
803 Записывает в z значение T (v[2])
804 Записывает в w значение T (v[3])
805 Возвращает *this
```

<a id="sym-1830540"></a>

## Vec4::setValue

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 814 · prototype

```
IMATH_HOSTDEVICE void Vec4::setValue(S a,S b,S c,S d)
```

Комментарий исходника

```
Set the value
```

<a id="sym-1830541"></a>

## Vec4::setValue

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 818 · prototype

```
IMATH_HOSTDEVICE void Vec4::setValue(const Vec4<S> & v)
```

Комментарий исходника

```
Set the value
```

<a id="sym-1830542"></a>

## Vec4::getValue

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 822 · prototype

```
IMATH_HOSTDEVICE void Vec4::getValue(S & a,S & b,S & c,S & d) const
```

Комментарий исходника

```
Return the value in `a` and `b`
```

<a id="sym-1830543"></a>

## Vec4::getValue

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 826 · prototype

```
IMATH_HOSTDEVICE void Vec4::getValue(Vec4<S> & v) const
```

Комментарий исходника

```
Return the value in `v`
```

<a id="sym-1830544"></a>

## Vec4::getValue

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 829 · prototype

```
IMATH_HOSTDEVICE T * Vec4::getValue()
```

Комментарий исходника

```
Return a raw pointer to the array of values
```

<a id="sym-1830545"></a>

## Vec4::getValue

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 832 · prototype

```
IMATH_HOSTDEVICE const T * Vec4::getValue() const
```

Комментарий исходника

```
Return a raw pointer to the array of values
```

<a id="sym-1830546"></a>

## Vec4::operator ==

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 842 · prototype

```
IMATH_HOSTDEVICE bool Vec4::operator ==(const Vec4<S> & v) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1830547"></a>

## Vec4::operator !=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 847 · prototype

```
IMATH_HOSTDEVICE bool Vec4::operator !=(const Vec4<S> & v) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1830548"></a>

## Vec4::equalWithAbsError

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 855 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 bool Vec4::equalWithAbsError(const Vec4<T> & v,T e) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1830549"></a>

## Vec4::equalWithRelError

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 863 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 bool Vec4::equalWithRelError(const Vec4<T> & v,T e) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1830550"></a>

## Vec4::dot

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 866 · prototype

```
IMATH_HOSTDEVICE T Vec4::dot(const Vec4 & v) const
```

Комментарий исходника

```
Dot product
```

<a id="sym-1830551"></a>

## Vec4::operator ^

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 869 · prototype

```
IMATH_HOSTDEVICE T Vec4::operator ^(const Vec4 & v) const
```

Комментарий исходника

```
Dot product
```

<a id="sym-1830552"></a>

## Vec4::operator +=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 873 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Vec4 & Vec4::operator +=(const Vec4 & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830553"></a>

## Vec4::operator +

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 877 · prototype

```
IMATH_HOSTDEVICE Vec4 Vec4::operator +(const Vec4 & v) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1830554"></a>

## Vec4::operator -=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 881 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Vec4 & Vec4::operator -=(const Vec4 & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830555"></a>

## Vec4::operator -

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 885 · prototype

```
IMATH_HOSTDEVICE Vec4 Vec4::operator -(const Vec4 & v) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1830556"></a>

## Vec4::operator -

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 888 · prototype

```
IMATH_HOSTDEVICE Vec4 Vec4::operator -() const
```

Комментарий исходника

```
Component-wise multiplication by -1
```

<a id="sym-1830557"></a>

## Vec4::negate

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 891 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Vec4 & Vec4::negate()
```

Комментарий исходника

```
Component-wise multiplication by -1
```

<a id="sym-1830558"></a>

## Vec4::operator *=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 895 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Vec4 & Vec4::operator *=(const Vec4 & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830559"></a>

## Vec4::operator *=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 899 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Vec4 & Vec4::operator *=(T a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830560"></a>

## Vec4::operator *

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 903 · prototype

```
IMATH_HOSTDEVICE Vec4 Vec4::operator *(const Vec4 & v) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1830561"></a>

## Vec4::operator *

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 906 · prototype

```
IMATH_HOSTDEVICE Vec4 Vec4::operator *(T a) const
```

Комментарий исходника

```
Component-wise multiplication
```

<a id="sym-1830562"></a>

## Vec4::operator /=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 910 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Vec4 & Vec4::operator /=(const Vec4 & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830563"></a>

## Vec4::operator /=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 914 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 const Vec4 & Vec4::operator /=(T a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830564"></a>

## Vec4::operator /

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 918 · prototype

```
IMATH_HOSTDEVICE Vec4 Vec4::operator /(const Vec4 & v) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1830565"></a>

## Vec4::operator /

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 921 · prototype

```
IMATH_HOSTDEVICE Vec4 Vec4::operator /(T a) const
```

Комментарий исходника

```
Component-wise division
```

<a id="sym-1830566"></a>

## Vec4::length

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 929 · prototype

```
IMATH_HOSTDEVICE T Vec4::length() const
```

Комментарий исходника

```
Return the Euclidean norm
```

<a id="sym-1830567"></a>

## Vec4::length2

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 933 · prototype

```
IMATH_HOSTDEVICE T Vec4::length2() const
```

Комментарий исходника

```
Return the square of the Euclidean norm, i.e. the dot product
with itself.
```

<a id="sym-1830568"></a>

## Vec4::normalize

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 936 · prototype

```
IMATH_HOSTDEVICE const Vec4 & Vec4::normalize()
```

Комментарий исходника

```
Normalize in place. If length()==0, return a null vector.
```

<a id="sym-1830569"></a>

## Vec4::normalizeExc

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 939 · prototype

```
const Vec4 & Vec4::normalizeExc()
```

Комментарий исходника

```
Normalize in place. If length()==0, throw an exception.
```

<a id="sym-1830570"></a>

## Vec4::normalizeNonNull

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 944 · prototype

```
IMATH_HOSTDEVICE const Vec4 & Vec4::normalizeNonNull()
```

Комментарий исходника

```
Normalize without any checks for length()==0. Slightly faster
than the other normalization routines, but if v.length() is
0.0, the result is undefined.
```

<a id="sym-1830571"></a>

## Vec4::normalized

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 948 · prototype

```
IMATH_HOSTDEVICE Vec4<T> Vec4::normalized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1830572"></a>

## Vec4::normalizedExc

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 952 · prototype

```
Vec4<T> Vec4::normalizedExc() const
```

Комментарий исходника

```
Return a normalized vector. Does not modify *this. Throw an
exception if length()==0.
```

<a id="sym-1830573"></a>

## Vec4::normalizedNonNull

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 958 · prototype

```
IMATH_HOSTDEVICE Vec4<T> Vec4::normalizedNonNull() const
```

Комментарий исходника

```
Return a normalized vector. Does not modify *this, and does
not check for length()==0. Slightly faster than the other
normalization routines, but if v.length() is 0.0, the result
is undefined.
```

<a id="sym-1830574"></a>

## Vec4::baseTypeLowest

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 966 · function

```
IMATH_HOSTDEVICE T Vec4::baseTypeLowest()
```

Границы Ctags · строки 966–969

```
968 Возвращает std::numeric_limits<T>::lowest ()
```

<a id="sym-1830575"></a>

## Vec4::baseTypeMax

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 972 · function

```
IMATH_HOSTDEVICE T Vec4::baseTypeMax()
```

Границы Ctags · строки 972–975

```
974 Возвращает std::numeric_limits<T>::max ()
```

<a id="sym-1830576"></a>

## Vec4::baseTypeSmallest

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 978 · function

```
IMATH_HOSTDEVICE T Vec4::baseTypeSmallest()
```

Границы Ctags · строки 978–981

```
980 Возвращает std::numeric_limits<T>::min ()
```

<a id="sym-1830577"></a>

## Vec4::baseTypeEpsilon

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 984 · function

```
IMATH_HOSTDEVICE T Vec4::baseTypeEpsilon()
```

Границы Ctags · строки 984–987

```
986 Возвращает std::numeric_limits<T>::epsilon ()
```

<a id="sym-1830578"></a>

## Vec4::dimensions

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 992 · function

```
IMATH_HOSTDEVICE unsigned int Vec4::dimensions()
```

Границы Ctags · строки 992–995

```
994 Возвращает 4
```

<a id="sym-1830579"></a>

## Vec4::lengthTiny

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1002 · prototype

```
IMATH_HOSTDEVICE IMATH_CONSTEXPR14 T Vec4::lengthTiny() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1830580"></a>

## operator <<

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1006 · prototype

```
std::ostream & operator <<(std::ostream & s,const Vec2<T> & v)
```

Комментарий исходника

```
Stream output, as "(x y)"
```

<a id="sym-1830581"></a>

## operator <<

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1009 · prototype

```
std::ostream & operator <<(std::ostream & s,const Vec3<T> & v)
```

Комментарий исходника

```
Stream output, as "(x y z)"
```

<a id="sym-1830582"></a>

## operator <<

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1012 · prototype

```
std::ostream & operator <<(std::ostream & s,const Vec4<T> & v)
```

Комментарий исходника

```
Stream output, as "(x y z w)"
```

<a id="sym-1830583"></a>

## operator *

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1017 · prototype

```
IMATH_HOSTDEVICE Vec2<T> operator *(T a,const Vec2<T> & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830584"></a>

## operator *

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1022 · prototype

```
IMATH_HOSTDEVICE Vec3<T> operator *(T a,const Vec3<T> & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830585"></a>

## operator *

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1027 · prototype

```
IMATH_HOSTDEVICE Vec4<T> operator *(T a,const Vec4<T> & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830586"></a>

## Vec2::length

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1097 · prototype

```
IMATH_HOSTDEVICE short Vec2::length() const
```

Комментарий исходника

```
Vec2<short>
```

<a id="sym-1830587"></a>

## Vec2::normalize

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1100 · prototype

```
IMATH_HOSTDEVICE const Vec2<short> & Vec2::normalize()
```

Реализация для этой записи пока не установлена.

<a id="sym-1830588"></a>

## Vec2::normalizeExc

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1101 · prototype

```
const Vec2<short> & Vec2::normalizeExc()
```

Явное объявление · строки 1101–1101

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1830589"></a>

## Vec2::normalizeNonNull

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1104 · prototype

```
IMATH_HOSTDEVICE const Vec2<short> & Vec2::normalizeNonNull()
```

Реализация для этой записи пока не установлена.

<a id="sym-1830590"></a>

## Vec2::normalized

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1107 · prototype

```
IMATH_HOSTDEVICE Vec2<short> Vec2::normalized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1830591"></a>

## Vec2::normalizedExc

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1108 · prototype

```
Vec2<short> Vec2::normalizedExc() const
```

Явное объявление · строки 1108–1108

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1830592"></a>

## Vec2::normalizedNonNull

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1111 · prototype

```
IMATH_HOSTDEVICE Vec2<short> Vec2::normalizedNonNull() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1830593"></a>

## Vec2::length

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1115 · prototype

```
IMATH_HOSTDEVICE int Vec2::length() const
```

Комментарий исходника

```
Vec2<int>
```

<a id="sym-1830594"></a>

## Vec2::normalize

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1118 · prototype

```
IMATH_HOSTDEVICE const Vec2<int> & Vec2::normalize()
```

Реализация для этой записи пока не установлена.

<a id="sym-1830595"></a>

## Vec2::normalizeExc

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1119 · prototype

```
const Vec2<int> & Vec2::normalizeExc()
```

Явное объявление · строки 1119–1119

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1830596"></a>

## Vec2::normalizeNonNull

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1122 · prototype

```
IMATH_HOSTDEVICE const Vec2<int> & Vec2::normalizeNonNull()
```

Реализация для этой записи пока не установлена.

<a id="sym-1830597"></a>

## Vec2::normalized

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1125 · prototype

```
IMATH_HOSTDEVICE Vec2<int> Vec2::normalized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1830598"></a>

## Vec2::normalizedExc

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1126 · prototype

```
Vec2<int> Vec2::normalizedExc() const
```

Явное объявление · строки 1126–1126

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1830599"></a>

## Vec2::normalizedNonNull

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1129 · prototype

```
IMATH_HOSTDEVICE Vec2<int> Vec2::normalizedNonNull() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1830600"></a>

## Vec2::length

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1133 · prototype

```
IMATH_HOSTDEVICE int64_t Vec2::length() const
```

Комментарий исходника

```
Vec2<int64_t>
```

<a id="sym-1830601"></a>

## Vec2::normalize

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1136 · prototype

```
IMATH_HOSTDEVICE const Vec2<int64_t> & Vec2::normalize()
```

Реализация для этой записи пока не установлена.

<a id="sym-1830602"></a>

## Vec2::normalizeExc

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1137 · prototype

```
const Vec2<int64_t> & Vec2::normalizeExc()
```

Явное объявление · строки 1137–1137

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1830603"></a>

## Vec2::normalizeNonNull

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1140 · prototype

```
IMATH_HOSTDEVICE const Vec2<int64_t> & Vec2::normalizeNonNull()
```

Реализация для этой записи пока не установлена.

<a id="sym-1830604"></a>

## Vec2::normalized

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1143 · prototype

```
IMATH_HOSTDEVICE Vec2<int64_t> Vec2::normalized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1830605"></a>

## Vec2::normalizedExc

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1144 · prototype

```
Vec2<int64_t> Vec2::normalizedExc() const
```

Явное объявление · строки 1144–1144

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1830606"></a>

## Vec2::normalizedNonNull

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1147 · prototype

```
IMATH_HOSTDEVICE Vec2<int64_t> Vec2::normalizedNonNull() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1830607"></a>

## Vec3::length

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1151 · prototype

```
IMATH_HOSTDEVICE short Vec3::length() const
```

Комментарий исходника

```
Vec3<short>
```

<a id="sym-1830608"></a>

## Vec3::normalize

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1154 · prototype

```
IMATH_HOSTDEVICE const Vec3<short> & Vec3::normalize()
```

Реализация для этой записи пока не установлена.

<a id="sym-1830609"></a>

## Vec3::normalizeExc

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1155 · prototype

```
const Vec3<short> & Vec3::normalizeExc()
```

Явное объявление · строки 1155–1155

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1830610"></a>

## Vec3::normalizeNonNull

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1158 · prototype

```
IMATH_HOSTDEVICE const Vec3<short> & Vec3::normalizeNonNull()
```

Реализация для этой записи пока не установлена.

<a id="sym-1830611"></a>

## Vec3::normalized

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1161 · prototype

```
IMATH_HOSTDEVICE Vec3<short> Vec3::normalized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1830612"></a>

## Vec3::normalizedExc

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1162 · prototype

```
Vec3<short> Vec3::normalizedExc() const
```

Явное объявление · строки 1162–1162

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1830613"></a>

## Vec3::normalizedNonNull

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1165 · prototype

```
IMATH_HOSTDEVICE Vec3<short> Vec3::normalizedNonNull() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1830614"></a>

## Vec3::length

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1169 · prototype

```
IMATH_HOSTDEVICE int Vec3::length() const
```

Комментарий исходника

```
Vec3<int>
```

<a id="sym-1830615"></a>

## Vec3::normalize

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1172 · prototype

```
IMATH_HOSTDEVICE const Vec3<int> & Vec3::normalize()
```

Реализация для этой записи пока не установлена.

<a id="sym-1830616"></a>

## Vec3::normalizeExc

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1173 · prototype

```
const Vec3<int> & Vec3::normalizeExc()
```

Явное объявление · строки 1173–1173

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1830617"></a>

## Vec3::normalizeNonNull

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1176 · prototype

```
IMATH_HOSTDEVICE const Vec3<int> & Vec3::normalizeNonNull()
```

Реализация для этой записи пока не установлена.

<a id="sym-1830618"></a>

## Vec3::normalized

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1179 · prototype

```
IMATH_HOSTDEVICE Vec3<int> Vec3::normalized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1830619"></a>

## Vec3::normalizedExc

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1180 · prototype

```
Vec3<int> Vec3::normalizedExc() const
```

Явное объявление · строки 1180–1180

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1830620"></a>

## Vec3::normalizedNonNull

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1183 · prototype

```
IMATH_HOSTDEVICE Vec3<int> Vec3::normalizedNonNull() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1830621"></a>

## Vec3::length

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1187 · prototype

```
IMATH_HOSTDEVICE int64_t Vec3::length() const
```

Комментарий исходника

```
Vec3<int64_t>
```

<a id="sym-1830622"></a>

## Vec3::normalize

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1190 · prototype

```
IMATH_HOSTDEVICE const Vec3<int64_t> & Vec3::normalize()
```

Реализация для этой записи пока не установлена.

<a id="sym-1830623"></a>

## Vec3::normalizeExc

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1191 · prototype

```
const Vec3<int64_t> & Vec3::normalizeExc()
```

Явное объявление · строки 1191–1191

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1830624"></a>

## Vec3::normalizeNonNull

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1194 · prototype

```
IMATH_HOSTDEVICE const Vec3<int64_t> & Vec3::normalizeNonNull()
```

Реализация для этой записи пока не установлена.

<a id="sym-1830625"></a>

## Vec3::normalized

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1197 · prototype

```
IMATH_HOSTDEVICE Vec3<int64_t> Vec3::normalized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1830626"></a>

## Vec3::normalizedExc

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1198 · prototype

```
Vec3<int64_t> Vec3::normalizedExc() const
```

Явное объявление · строки 1198–1198

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1830627"></a>

## Vec3::normalizedNonNull

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1201 · prototype

```
IMATH_HOSTDEVICE Vec3<int64_t> Vec3::normalizedNonNull() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1830628"></a>

## Vec4::length

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1205 · prototype

```
IMATH_HOSTDEVICE short Vec4::length() const
```

Комментарий исходника

```
Vec4<short>
```

<a id="sym-1830629"></a>

## Vec4::normalize

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1208 · prototype

```
IMATH_HOSTDEVICE const Vec4<short> & Vec4::normalize()
```

Реализация для этой записи пока не установлена.

<a id="sym-1830630"></a>

## Vec4::normalizeExc

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1209 · prototype

```
const Vec4<short> & Vec4::normalizeExc()
```

Явное объявление · строки 1209–1209

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1830631"></a>

## Vec4::normalizeNonNull

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1212 · prototype

```
IMATH_HOSTDEVICE const Vec4<short> & Vec4::normalizeNonNull()
```

Реализация для этой записи пока не установлена.

<a id="sym-1830632"></a>

## Vec4::normalized

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1215 · prototype

```
IMATH_HOSTDEVICE Vec4<short> Vec4::normalized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1830633"></a>

## Vec4::normalizedExc

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1216 · prototype

```
Vec4<short> Vec4::normalizedExc() const
```

Явное объявление · строки 1216–1216

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1830634"></a>

## Vec4::normalizedNonNull

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1219 · prototype

```
IMATH_HOSTDEVICE Vec4<short> Vec4::normalizedNonNull() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1830635"></a>

## Vec4::length

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1223 · prototype

```
IMATH_HOSTDEVICE int Vec4::length() const
```

Комментарий исходника

```
Vec4<int>
```

<a id="sym-1830636"></a>

## Vec4::normalize

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1226 · prototype

```
IMATH_HOSTDEVICE const Vec4<int> & Vec4::normalize()
```

Реализация для этой записи пока не установлена.

<a id="sym-1830637"></a>

## Vec4::normalizeExc

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1227 · prototype

```
const Vec4<int> & Vec4::normalizeExc()
```

Явное объявление · строки 1227–1227

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1830638"></a>

## Vec4::normalizeNonNull

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1230 · prototype

```
IMATH_HOSTDEVICE const Vec4<int> & Vec4::normalizeNonNull()
```

Реализация для этой записи пока не установлена.

<a id="sym-1830639"></a>

## Vec4::normalized

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1233 · prototype

```
IMATH_HOSTDEVICE Vec4<int> Vec4::normalized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1830640"></a>

## Vec4::normalizedExc

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1234 · prototype

```
Vec4<int> Vec4::normalizedExc() const
```

Явное объявление · строки 1234–1234

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1830641"></a>

## Vec4::normalizedNonNull

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1237 · prototype

```
IMATH_HOSTDEVICE Vec4<int> Vec4::normalizedNonNull() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1830642"></a>

## Vec4::length

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1241 · prototype

```
IMATH_HOSTDEVICE int64_t Vec4::length() const
```

Комментарий исходника

```
Vec4<int64_t>
```

<a id="sym-1830643"></a>

## Vec4::normalize

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1244 · prototype

```
IMATH_HOSTDEVICE const Vec4<int64_t> & Vec4::normalize()
```

Реализация для этой записи пока не установлена.

<a id="sym-1830644"></a>

## Vec4::normalizeExc

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1245 · prototype

```
const Vec4<int64_t> & Vec4::normalizeExc()
```

Явное объявление · строки 1245–1245

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1830645"></a>

## Vec4::normalizeNonNull

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1248 · prototype

```
IMATH_HOSTDEVICE const Vec4<int64_t> & Vec4::normalizeNonNull()
```

Реализация для этой записи пока не установлена.

<a id="sym-1830646"></a>

## Vec4::normalized

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1251 · prototype

```
IMATH_HOSTDEVICE Vec4<int64_t> Vec4::normalized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1830647"></a>

## Vec4::normalizedExc

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1252 · prototype

```
Vec4<int64_t> Vec4::normalizedExc() const
```

Явное объявление · строки 1252–1252

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1830648"></a>

## Vec4::normalizedNonNull

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1255 · prototype

```
IMATH_HOSTDEVICE Vec4<int64_t> Vec4::normalizedNonNull() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1830649"></a>

## Vec2::operator [] 

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1265 · function

```
IMATH_CONSTEXPR14 IMATH_HOSTDEVICE T & Vec2::operator [] (int i)
```

AST · строки 1265–1268

```
1267 Возвращает reinterpret_cast<T*> (this)[i]
```

<a id="sym-1830650"></a>

## Vec2::operator [] 

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVec.h, строка 1272 · function

```
IMATH_HOSTDEVICE const T & Vec2::operator [] (int i) const
```

Текст тела в диапазоне Ctags · строки 1272–1278

```
1274 Директива препроцессора — #ifdef __cpp_if_consteval
1275 Условие в исходнике — if consteval
1277 Возвращает — return (i == 0) ? x : y;
```

<a id="sym-1830651"></a>

## project

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVecAlgo.h, строка 36 · function

```
IMATH_INTERNAL_NAMESPACE_HEADER_ENTER IMATH_CONSTEXPR14 Vec project(const Vec & s,const Vec & t)
```

AST · строки 36–40

```
38 Объявляет — Vec sNormalized = s.normalized ();
39 Возвращает sNormalized * (sNormalized ^ t)
```

<a id="sym-1830652"></a>

## orthogonal

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVecAlgo.h, строка 50 · function

```
Vec orthogonal(const Vec & s,const Vec & t)
```

AST · строки 50–53

```
52 Возвращает t - project (s, t)
```

<a id="sym-1830653"></a>

## reflect

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVecAlgo.h, строка 63 · function

```
Vec reflect(const Vec & s,const Vec & t)
```

AST с фрагментами · строки 63–66

```
65 Возвращает s - typename Vec::BaseType (2) * (s - project (t, s))
```

<a id="sym-1830654"></a>

## closestVertex

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/ImathVecAlgo.h, строка 74 · function

```
IMATH_CONSTEXPR14 Vec closestVertex(const Vec & v0,const Vec & v1,const Vec & v2,const Vec & p)
```

AST · строки 74–96

```
77 Объявляет — Vec nearest = v0;
78 Объявляет — typename Vec::BaseType neardot = (v0 - p).length2 ();
79 Объявляет — typename Vec::BaseType tmp = (v1 - p).length2 ();
81 Если (tmp < neardot)
83   Записывает в neardot значение tmp
84   Записывает в nearest значение v1
87 Записывает в tmp значение (v2 - p).length2 ()
89 Если (tmp < neardot)
91   Записывает в neardot значение tmp
92   Записывает в nearest значение v2
95 Возвращает nearest
```

<a id="sym-1830655"></a>

## imath_half_to_float

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 285 · function

```
float imath_half_to_float(imath_half_bits_t h)
```

AST · строки 285–364

```
287 Ветка препроцессора — #if defined(__F16C__)
293   Ветка препроцессора — # ifdef _MSC_VER
295     Возвращает _mm_cvtss_f32 (_mm_cvtph_ps (_mm_set1_epi16 (h)))
296     Ветка препроцессора — # else
297       Возвращает _cvtsh_ss (h)
299   Ветка препроцессора — #elif defined(IMATH_HALF_USE_LOOKUP_TABLE) && \
301     Возвращает imath_half_to_float_table[h].f
302     Ветка препроцессора — #else
303       Объявляет — imath_half_uif_t v;
308       Объявляет — uint32_t hexpmant = ((uint32_t) (h) << 17) >> 4;
309       Записывает в v.i значение ((uint32_t) (h >> 15)) << 31
312       Если (IMATH_LIKELY ((hexpmant >= 0x00800000)))
314         Обновляет v.i операцией |= с hexpmant
317         Если (IMATH_LIKELY ((hexpmant < 0x0f800000)))
318           Обновляет v.i операцией += с 0x38000000
319         Иначе
320           Обновляет v.i операцией |= с 0x7f800000
322       Иначе
322         Если (hexpmant != 0)
330           Объявляет — uint32_t lc;
331           Ветка препроцессора — # if defined(_MSC_VER)
336             Объявляет — unsigned long bsr;
337             Вызывает _BitScanReverse (&bsr, hexpmant)
338             Записывает в lc значение (31 - bsr)
339             Ветка препроцессора — # elif defined(__GNUC__) || defined(__clang__)
340               Записывает в lc значение (uint32_t) __builtin_clz (hexpmant)
341               Ветка препроцессора — # else
342                 Записывает в lc значение 0
343                 Цикл с условием — while (0 == ((hexpmant << lc) & 0x80000000))
344                   Операция — ++lc
346           Обновляет lc операцией -= с 8
355           Обновляет v.i операцией |= с 0x38800000
359           Обновляет v.i операцией |= с (hexpmant << lc)
360           Обновляет v.i операцией -= с (lc << 23)
362       Возвращает v.f
```

<a id="sym-1830656"></a>

## imath_float_to_half

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 374 · function

```
imath_half_bits_t imath_float_to_half(float f)
```

AST · строки 374–443

```
376 Ветка препроцессора — #if defined(__F16C__)
377   Ветка препроцессора — # ifdef _MSC_VER
379     Возвращает _mm_extract_epi16 ( _mm_cvtps_ph ( _mm_set_ss (f), (_MM_FROUND_TO_NEAREST_INT)), 0)
383     Ветка препроцессора — # else
385       Возвращает _cvtss_sh (f, (_MM_FROUND_TO_NEAREST_INT | _MM_FROUND_NO_EXC))
387   Ветка препроцессора — #else
388     Объявляет — imath_half_uif_t v;
389     Объявляет — imath_half_bits_t ret;
390     Объявляет — uint32_t e, m, ui, r, shift;
392     Записывает в v.f значение f
394     Записывает в ui значение (v.i & ~0x80000000)
395     Записывает в ret значение ((v.i >> 16) & 0x8000)
398     Если (ui >= 0x38800000)
401       Если (IMATH_UNLIKELY (ui >= 0x7f800000))
403         Обновляет ret операцией |= с 0x7c00
404         Если (ui == 0x7f800000)
404           Возвращает ret
405         Записывает в m значение (ui & 0x7fffff) >> 13
407         Возвращает ret | (uint16_t) m | (uint16_t) (m == 0)
411       Если (IMATH_UNLIKELY (ui > 0x477fefff))
413         Ветка препроцессора — # ifdef IMATH_HALF_ENABLE_FP_EXCEPTIONS
414           Вызывает feraiseexcept (FE_OVERFLOW)
416         Возвращает ret | 0x7c00
419       Обновляет ui операцией -= с 0x38000000
420       Записывает в ui значение ((ui + 0x00000fff + ((ui >> 13) & 1)) >> 13)
421       Возвращает ret | (uint16_t) ui
425     Если (ui < 0x33000001)
427       Ветка препроцессора — # ifdef IMATH_HALF_ENABLE_FP_EXCEPTIONS
428         Если (ui == 0)
428           Возвращает ret
429         Вызывает feraiseexcept (FE_UNDERFLOW)
431       Возвращает ret
435     Записывает в e значение (ui >> 23)
436     Записывает в shift значение 0x7e - e
437     Записывает в m значение 0x800000 | (ui & 0x7fffff)
438     Записывает в r значение m << (32 - shift)
439     Обновляет ret операцией |= с (m >> shift)
440     Если (r > 0x80000000 || (r == 0x80000000 && (ret & 0x1) != 0))
440       Операция — ++ret
441     Возвращает ret
```

<a id="sym-1830657"></a>

## half::half

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 512 · prototype

```
half::half()
```

Комментарий исходника

```
Default construction provides no initialization (hence it is
not constexpr).
```

<a id="sym-1830658"></a>

## half::half

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 518 · prototype

```
half::half(FromBitsTag,uint16_t bits)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830692)

Комментарий исходника

```
Construct from bit-vector
```

<a id="sym-1830659"></a>

## half::half

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 521 · prototype

```
half::half(const half &)
```

Комментарий исходника

```
Copy constructor
```

<a id="sym-1830660"></a>

## half::half

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 524 · prototype

```
half::half(half &&)
```

Комментарий исходника

```
Move constructor
```

<a id="sym-1830661"></a>

## half::~half

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 527 · prototype

```
half::~half()
```

Комментарий исходника

```
Destructor
```

<a id="sym-1830662"></a>

## half::operator float

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 532 · prototype

```
half::operator float() const
```

[Разбор связанной реализации](symbols-1831.md#sym-1830693)

Комментарий исходника

```
Conversion to float
```

<a id="sym-1830663"></a>

## half::operator -

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 538 · prototype

```
half half::operator -() const
```

[Разбор связанной реализации](symbols-1831.md#sym-1830695)

Комментарий исходника

```
Unary minus
```

<a id="sym-1830664"></a>

## half::operator =

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 541 · prototype

```
half & half::operator =(const half & h)
```

Комментарий исходника

```
Assignment
```

<a id="sym-1830665"></a>

## half::operator =

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 544 · prototype

```
half & half::operator =(half && h)
```

Комментарий исходника

```
Move assignment
```

<a id="sym-1830666"></a>

## half::operator =

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 547 · prototype

```
half & half::operator =(float f)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830696)

Комментарий исходника

```
Assignment from float
```

<a id="sym-1830667"></a>

## half::operator +=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 550 · prototype

```
half & half::operator +=(half h)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830697)

Комментарий исходника

```
Addition assignment
```

<a id="sym-1830668"></a>

## half::operator +=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 553 · prototype

```
half & half::operator +=(float f)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830698)

Комментарий исходника

```
Addition assignment from float
```

<a id="sym-1830669"></a>

## half::operator -=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 556 · prototype

```
half & half::operator -=(half h)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830699)

Комментарий исходника

```
Subtraction assignment
```

<a id="sym-1830670"></a>

## half::operator -=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 559 · prototype

```
half & half::operator -=(float f)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830700)

Комментарий исходника

```
Subtraction assignment from float
```

<a id="sym-1830671"></a>

## half::operator *=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 562 · prototype

```
half & half::operator *=(half h)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830701)

Комментарий исходника

```
Multiplication assignment
```

<a id="sym-1830672"></a>

## half::operator *=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 565 · prototype

```
half & half::operator *=(float f)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830702)

Комментарий исходника

```
Multiplication assignment from float
```

<a id="sym-1830673"></a>

## half::operator /=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 568 · prototype

```
half & half::operator /=(half h)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830703)

Комментарий исходника

```
Division assignment
```

<a id="sym-1830674"></a>

## half::operator /=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 571 · prototype

```
half & half::operator /=(float f)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830704)

Комментарий исходника

```
Division assignment from float
```

<a id="sym-1830675"></a>

## half::round

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 578 · prototype

```
IMATH_CONSTEXPR14 half half::round(unsigned int n) const
```

[Разбор связанной реализации](symbols-1831.md#sym-1830694)

Комментарий исходника

```
Round to n-bit precision (n should be between 0 and 10).
After rounding, the significand's 10-n least significant
bits will be zero.
```

<a id="sym-1830676"></a>

## half::isFinite

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 585 · prototype

```
bool half::isFinite() const
```

[Разбор связанной реализации](symbols-1831.md#sym-1830707)

Комментарий исходника

```
Return true if a normalized number, a denormalized number, or
zero.
```

<a id="sym-1830677"></a>

## half::isNormalized

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 588 · prototype

```
bool half::isNormalized() const
```

[Разбор связанной реализации](symbols-1831.md#sym-1830708)

Комментарий исходника

```
Return true if a normalized number.
```

<a id="sym-1830678"></a>

## half::isDenormalized

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 591 · prototype

```
bool half::isDenormalized() const
```

[Разбор связанной реализации](symbols-1831.md#sym-1830709)

Комментарий исходника

```
Return true if a denormalized number.
```

<a id="sym-1830679"></a>

## half::isZero

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 594 · prototype

```
bool half::isZero() const
```

[Разбор связанной реализации](symbols-1831.md#sym-1830710)

Комментарий исходника

```
Return true if zero.
```

<a id="sym-1830680"></a>

## half::isNan

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 597 · prototype

```
bool half::isNan() const
```

[Разбор связанной реализации](symbols-1831.md#sym-1830711)

Комментарий исходника

```
Return true if NAN.
```

<a id="sym-1830681"></a>

## half::isInfinity

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 600 · prototype

```
bool half::isInfinity() const
```

[Разбор связанной реализации](symbols-1831.md#sym-1830712)

Комментарий исходника

```
Return true if a positive or a negative infinity
```

<a id="sym-1830682"></a>

## half::isNegative

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 603 · prototype

```
bool half::isNegative() const
```

[Разбор связанной реализации](symbols-1831.md#sym-1830713)

Комментарий исходника

```
Return true if the sign bit is set (negative)
```

<a id="sym-1830683"></a>

## half::posInf

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 611 · prototype

```
half half::posInf()
```

[Разбор связанной реализации](symbols-1831.md#sym-1830714)

Комментарий исходника

```
Return +infinity
```

<a id="sym-1830684"></a>

## half::negInf

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 614 · prototype

```
half half::negInf()
```

[Разбор связанной реализации](symbols-1831.md#sym-1830715)

Комментарий исходника

```
Return -infinity
```

<a id="sym-1830685"></a>

## half::qNan

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 617 · prototype

```
half half::qNan()
```

[Разбор связанной реализации](symbols-1831.md#sym-1830716)

Комментарий исходника

```
Returns a NAN with the bit pattern 0111111111111111
```

<a id="sym-1830686"></a>

## half::sNan

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 620 · prototype

```
half half::sNan()
```

[Разбор связанной реализации](symbols-1831.md#sym-1830717)

Комментарий исходника

```
Return a NAN with the bit pattern 0111110111111111
```

<a id="sym-1830687"></a>

## half::bits

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 628 · prototype

```
uint16_t half::bits() const
```

[Разбор связанной реализации](symbols-1831.md#sym-1830718)

Комментарий исходника

```
Return the bit pattern
```

<a id="sym-1830688"></a>

## half::setBits

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 631 · prototype

```
IMATH_CONSTEXPR14 void half::setBits(uint16_t bits)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830719)

Комментарий исходника

```
Set the bit pattern
```

<a id="sym-1830689"></a>

## half::mantissa

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 642 · prototype

```
uint16_t half::mantissa() const
```

[Разбор связанной реализации](symbols-1831.md#sym-1830705)

<a id="sym-1830690"></a>

## half::exponent

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 643 · prototype

```
uint16_t half::exponent() const
```

[Разбор связанной реализации](symbols-1831.md#sym-1830706)

<a id="sym-1830691"></a>

## half::half

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 652 · function

```
half::half(float f)
```

AST · строки 652–653

```
652 Инициализирует — : _h (imath_float_to_half (f))
653 Пустое тело функции.
```

<a id="sym-1830692"></a>

## half::half

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 659 · function

```
half::half(FromBitsTag,uint16_t bits)
```

AST · строки 659–661

```
660 Инициализирует — : _h (bits)
661 Пустое тело функции.
```

<a id="sym-1830693"></a>

## half::operator float

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 667 · function

```
half::operator float() const
```

Границы Ctags · строки 667–670

```
669 Возвращает imath_half_to_float (_h)
```

<a id="sym-1830694"></a>

## half::round

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 677 · function

```
IMATH_CONSTEXPR14 half half::round(unsigned int n) const
```

AST · строки 677–726

```
683 Если (n >= 10)
683   Возвращает *this
690 Объявляет — uint16_t s = _h & 0x8000;
691 Объявляет — uint16_t e = _h & 0x7fff;
700 Обновляет e операцией >>= с 9 - n
701 Обновляет e операцией += с e & 1
702 Обновляет e операцией <<= с 9 - n
708 Если (e >= 0x7c00)
714   Записывает в e значение _h
715   Обновляет e операцией >>= с 10 - n
716   Обновляет e операцией <<= с 10 - n
723 Объявляет — half h (FromBits, s | e);
725 Возвращает h
```

<a id="sym-1830695"></a>

## half::operator -

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 733 · function

```
half half::operator -() const
```

AST · строки 733–736

```
735 Возвращает half (FromBits, bits () ^ 0x8000)
```

<a id="sym-1830696"></a>

## half::operator =

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 739 · function

```
half & half::operator =(float f)
```

AST · строки 739–743

```
741 Записывает в *this значение half (f)
742 Возвращает *this
```

<a id="sym-1830697"></a>

## half::operator +=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 746 · function

```
half & half::operator +=(half h)
```

AST · строки 746–750

```
748 Записывает в *this значение half (float (*this) + float (h))
749 Возвращает *this
```

<a id="sym-1830698"></a>

## half::operator +=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 753 · function

```
half & half::operator +=(float f)
```

AST · строки 753–757

```
755 Записывает в *this значение half (float (*this) + f)
756 Возвращает *this
```

<a id="sym-1830699"></a>

## half::operator -=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 760 · function

```
half & half::operator -=(half h)
```

AST · строки 760–764

```
762 Записывает в *this значение half (float (*this) - float (h))
763 Возвращает *this
```

<a id="sym-1830700"></a>

## half::operator -=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 767 · function

```
half & half::operator -=(float f)
```

AST · строки 767–771

```
769 Записывает в *this значение half (float (*this) - f)
770 Возвращает *this
```

<a id="sym-1830701"></a>

## half::operator *=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 774 · function

```
half & half::operator *=(half h)
```

AST · строки 774–778

```
776 Записывает в *this значение half (float (*this) * float (h))
777 Возвращает *this
```

<a id="sym-1830702"></a>

## half::operator *=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 781 · function

```
half & half::operator *=(float f)
```

AST · строки 781–785

```
783 Записывает в *this значение half (float (*this) * f)
784 Возвращает *this
```

<a id="sym-1830703"></a>

## half::operator /=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 788 · function

```
half & half::operator /=(half h)
```

AST · строки 788–792

```
790 Записывает в *this значение half (float (*this) / float (h))
791 Возвращает *this
```

<a id="sym-1830704"></a>

## half::operator /=

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 795 · function

```
half & half::operator /=(float f)
```

AST · строки 795–799

```
797 Записывает в *this значение half (float (*this) / f)
798 Возвращает *this
```

<a id="sym-1830705"></a>

## half::mantissa

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 802 · function

```
uint16_t half::mantissa() const
```

AST · строки 802–805

```
804 Возвращает _h & 0x3ff
```

<a id="sym-1830706"></a>

## half::exponent

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 808 · function

```
uint16_t half::exponent() const
```

AST · строки 808–811

```
810 Возвращает (_h >> 10) & 0x001f
```

<a id="sym-1830707"></a>

## half::isFinite

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 814 · function

```
bool half::isFinite() const
```

AST · строки 814–817

```
816 Возвращает exponent () < 31
```

<a id="sym-1830708"></a>

## half::isNormalized

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 820 · function

```
bool half::isNormalized() const
```

AST · строки 820–823

```
822 Возвращает exponent () > 0 && exponent () < 31
```

<a id="sym-1830709"></a>

## half::isDenormalized

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 826 · function

```
bool half::isDenormalized() const
```

AST · строки 826–829

```
828 Возвращает exponent () == 0 && mantissa () != 0
```

<a id="sym-1830710"></a>

## half::isZero

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 832 · function

```
bool half::isZero() const
```

AST · строки 832–835

```
834 Возвращает (_h & 0x7fff) == 0
```

<a id="sym-1830711"></a>

## half::isNan

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 838 · function

```
bool half::isNan() const
```

AST · строки 838–841

```
840 Возвращает exponent () == 31 && mantissa () != 0
```

<a id="sym-1830712"></a>

## half::isInfinity

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 844 · function

```
bool half::isInfinity() const
```

AST · строки 844–847

```
846 Возвращает exponent () == 31 && mantissa () == 0
```

<a id="sym-1830713"></a>

## half::isNegative

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 850 · function

```
bool half::isNegative() const
```

AST · строки 850–853

```
852 Возвращает (_h & 0x8000) != 0
```

<a id="sym-1830714"></a>

## half::posInf

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 856 · function

```
half half::posInf()
```

Границы Ctags · строки 856–859

```
858 Возвращает half (FromBits, 0x7c00)
```

<a id="sym-1830715"></a>

## half::negInf

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 862 · function

```
half half::negInf()
```

Границы Ctags · строки 862–865

```
864 Возвращает half (FromBits, 0xfc00)
```

<a id="sym-1830716"></a>

## half::qNan

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 868 · function

```
half half::qNan()
```

Границы Ctags · строки 868–871

```
870 Возвращает half (FromBits, 0x7fff)
```

<a id="sym-1830717"></a>

## half::sNan

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 874 · function

```
half half::sNan()
```

Границы Ctags · строки 874–877

```
876 Возвращает half (FromBits, 0x7dff)
```

<a id="sym-1830718"></a>

## half::bits

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 880 · function

```
uint16_t half::bits() const
```

AST · строки 880–883

```
882 Возвращает _h
```

<a id="sym-1830719"></a>

## half::setBits

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 886 · function

```
IMATH_CONSTEXPR14 void half::setBits(uint16_t bits)
```

Выполняет присваивание _h из bits. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 886–889

```
888 Записывает в _h значение bits
```

<a id="sym-1830720"></a>

## operator <<

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 895 · prototype

```
IMATH_INTERNAL_NAMESPACE_HEADER_EXIT IMATH_EXPORT std::ostream & operator <<(std::ostream & os,IMATH_INTERNAL_NAMESPACE::half h)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830721"></a>

## operator >>

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 899 · prototype

```
IMATH_EXPORT std::istream & operator >>(std::istream & is,IMATH_INTERNAL_NAMESPACE::half & h)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830722"></a>

## std::numeric_limits::min

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 911 · function

```
IMATH_INTERNAL_NAMESPACE::half std::numeric_limits::min()
```

Границы Ctags · строки 911–914

```
913 Возвращает IMATH_INTERNAL_NAMESPACE::half (IMATH_INTERNAL_NAMESPACE::half::FromBits, 0x0400)
```

<a id="sym-1830723"></a>

## std::numeric_limits::max

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 915 · function

```
IMATH_INTERNAL_NAMESPACE::half std::numeric_limits::max()
```

Границы Ctags · строки 915–918

```
917 Возвращает IMATH_INTERNAL_NAMESPACE::half (IMATH_INTERNAL_NAMESPACE::half::FromBits, 0x7bff)
```

<a id="sym-1830724"></a>

## std::numeric_limits::lowest

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 919 · function

```
IMATH_INTERNAL_NAMESPACE::half std::numeric_limits::lowest()
```

AST · строки 919–922

```
921 Возвращает IMATH_INTERNAL_NAMESPACE::half (IMATH_INTERNAL_NAMESPACE::half::FromBits, 0xfbff)
```

<a id="sym-1830725"></a>

## std::numeric_limits::epsilon

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 931 · function

```
IMATH_INTERNAL_NAMESPACE::half std::numeric_limits::epsilon()
```

Границы Ctags · строки 931–934

```
933 Возвращает IMATH_INTERNAL_NAMESPACE::half (IMATH_INTERNAL_NAMESPACE::half::FromBits, 0x1400)
```

<a id="sym-1830726"></a>

## std::numeric_limits::round_error

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 935 · function

```
IMATH_INTERNAL_NAMESPACE::half std::numeric_limits::round_error()
```

AST · строки 935–938

```
937 Возвращает IMATH_INTERNAL_NAMESPACE::half (IMATH_INTERNAL_NAMESPACE::half::FromBits, 0x3800)
```

<a id="sym-1830727"></a>

## std::numeric_limits::infinity

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 950 · function

```
IMATH_INTERNAL_NAMESPACE::half std::numeric_limits::infinity()
```

Границы Ctags · строки 950–953

```
952 Возвращает IMATH_INTERNAL_NAMESPACE::half (IMATH_INTERNAL_NAMESPACE::half::FromBits, 0x7c00)
```

<a id="sym-1830728"></a>

## std::numeric_limits::quiet_NaN

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 954 · function

```
IMATH_INTERNAL_NAMESPACE::half std::numeric_limits::quiet_NaN()
```

Границы Ctags · строки 954–957

```
956 Возвращает IMATH_INTERNAL_NAMESPACE::half (IMATH_INTERNAL_NAMESPACE::half::FromBits, 0x7fff)
```

<a id="sym-1830729"></a>

## std::numeric_limits::signaling_NaN

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 958 · function

```
IMATH_INTERNAL_NAMESPACE::half std::numeric_limits::signaling_NaN()
```

AST · строки 958–961

```
960 Возвращает IMATH_INTERNAL_NAMESPACE::half (IMATH_INTERNAL_NAMESPACE::half::FromBits, 0x7dff)
```

<a id="sym-1830730"></a>

## std::numeric_limits::denorm_min

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 962 · function

```
IMATH_INTERNAL_NAMESPACE::half std::numeric_limits::denorm_min()
```

Границы Ctags · строки 962–965

```
964 Возвращает IMATH_INTERNAL_NAMESPACE::half (IMATH_INTERNAL_NAMESPACE::half::FromBits, 0x0001)
```

<a id="sym-1830731"></a>

## printBits

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 983 · prototype

```
IMATH_EXPORT void printBits(std::ostream & os,IMATH_INTERNAL_NAMESPACE::half h)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830732"></a>

## printBits

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 984 · prototype

```
IMATH_EXPORT void printBits(std::ostream & os,float f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830733"></a>

## printBits

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 985 · prototype

```
IMATH_EXPORT void printBits(char c[19],IMATH_INTERNAL_NAMESPACE::half h)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830734"></a>

## printBits

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/half.h, строка 986 · prototype

```
IMATH_EXPORT void printBits(char c[35],float f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830735"></a>

## halfFunction::halfFunction

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/halfFunction.h, строка 72 · prototype

```
halfFunction::halfFunction(Function f,half domainMin=-HALF_MAX,half domainMax=HALF_MAX,T defaultValue=0,T posInfValue=0,T negInfValue=0,T nanValue=0)
```

[Разбор связанной реализации](symbols-1831.md#sym-1830742)

<a id="sym-1830736"></a>

## halfFunction::~halfFunction

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/halfFunction.h, строка 82 · function

```
halfFunction::~halfFunction()
```

AST · строки 82–82

```
82 Операция — delete[] _lut
```

<a id="sym-1830737"></a>

## halfFunction::halfFunction

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/halfFunction.h, строка 83 · prototype

```
halfFunction::halfFunction(const halfFunction &)
```

Явное объявление · строки 83–83

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1830738"></a>

## halfFunction::operator =

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/halfFunction.h, строка 84 · prototype

```
halfFunction & halfFunction::operator =(const halfFunction &)
```

Явное объявление · строки 84–84

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1830739"></a>

## halfFunction::halfFunction

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/halfFunction.h, строка 85 · prototype

```
halfFunction::halfFunction(halfFunction &&)
```

Явное объявление · строки 85–85

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1830740"></a>

## halfFunction::operator =

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/halfFunction.h, строка 86 · prototype

```
halfFunction & halfFunction::operator =(halfFunction &&)
```

Явное объявление · строки 86–86

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1830741"></a>

## halfFunction::operator () 

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/halfFunction.h, строка 93 · prototype

```
T halfFunction::operator () (half x) const
```

[Разбор связанной реализации](symbols-1831.md#sym-1830743)

<a id="sym-1830742"></a>

## halfFunction::halfFunction

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/halfFunction.h, строка 109 · function

```
halfFunction::halfFunction(Function f,half domainMin,half domainMax,T defaultValue,T posInfValue,T negInfValue,T nanValue)
```

AST · строки 109–136

```
118 Ветка препроцессора — #ifndef IMATH_HAVE_LARGE_STACK
119   Записывает в _lut значение new T[1 << 16]
122 Цикл — for (int i = 0; i < (1 << 16); i++)
124   Объявляет — half x;
125   Вызывает x.setBits (i)
127   Если (x.isNan ())
128     Записывает в _lut[i] значение nanValue
129   Иначе
129     Если (x.isInfinity ())
130       Записывает в _lut[i] значение x.isNegative () ? negInfValue : posInfValue
131     Иначе
131       Если (x < domainMin || x > domainMax)
132         Записывает в _lut[i] значение defaultValue
133       Иначе
134         Записывает в _lut[i] значение f (x)
```

<a id="sym-1830743"></a>

## halfFunction::operator () 

Source/ThirdParty/Imath/Deploy/Imath-3.2.2/include/Imath/halfFunction.h, строка 140 · function

```
T halfFunction::operator () (half x) const
```

AST · строки 140–143

```
142 Возвращает _lut[x.bits ()]
```

<a id="sym-1830744"></a>

## rtcNewBuffer

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_buffer.h, строка 39 · prototype

```
RTC_API RTCBuffer rtcNewBuffer(RTCDevice device,size_t byteSize)
```

Комментарий исходника

```
Creates a new buffer.
```

<a id="sym-1830745"></a>

## rtcNewSharedBuffer

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_buffer.h, строка 42 · prototype

```
RTC_API RTCBuffer rtcNewSharedBuffer(RTCDevice device,void * ptr,size_t byteSize)
```

Комментарий исходника

```
Creates a new shared buffer.
```

<a id="sym-1830746"></a>

## rtcGetBufferData

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_buffer.h, строка 45 · prototype

```
RTC_API void * rtcGetBufferData(RTCBuffer buffer)
```

Комментарий исходника

```
Returns a pointer to the buffer data.
```

<a id="sym-1830747"></a>

## rtcRetainBuffer

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_buffer.h, строка 48 · prototype

```
RTC_API void rtcRetainBuffer(RTCBuffer buffer)
```

Комментарий исходника

```
Retains the buffer (increments the reference count).
```

<a id="sym-1830748"></a>

## rtcReleaseBuffer

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_buffer.h, строка 51 · prototype

```
RTC_API void rtcReleaseBuffer(RTCBuffer buffer)
```

Комментарий исходника

```
Releases the buffer (decrements the reference count).
```

<a id="sym-1830749"></a>

## rtcDefaultBuildArguments

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_builder.h, строка 82 · function

```
RTC_FORCEINLINE struct RTCBuildArguments rtcDefaultBuildArguments()
```

AST · строки 82–107

```
84 Объявляет — struct RTCBuildArguments args;
85 Записывает в args.byteSize значение sizeof(args)
86 Записывает в args.buildQuality значение RTC_BUILD_QUALITY_MEDIUM
87 Записывает в args.buildFlags значение RTC_BUILD_FLAG_NONE
88 Записывает в args.maxBranchingFactor значение 2
89 Записывает в args.maxDepth значение 32
90 Записывает в args.sahBlockSize значение 1
91 Записывает в args.minLeafSize значение 1
92 Записывает в args.maxLeafSize значение RTC_BUILD_MAX_PRIMITIVES_PER_LEAF
93 Записывает в args.traversalCost значение 1.0f
94 Записывает в args.intersectionCost значение 1.0f
95 Записывает в args.bvh значение NULL
96 Записывает в args.primitives значение NULL
97 Записывает в args.primitiveCount значение 0
98 Записывает в args.primitiveArrayCapacity значение 0
99 Записывает в args.createNode значение NULL
100 Записывает в args.setNodeChildren значение NULL
101 Записывает в args.setNodeBounds значение NULL
102 Записывает в args.createLeaf значение NULL
103 Записывает в args.splitPrimitive значение NULL
104 Записывает в args.buildProgress значение NULL
105 Записывает в args.userPtr значение NULL
106 Возвращает args
```

<a id="sym-1830750"></a>

## rtcNewBVH

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_builder.h, строка 110 · prototype

```
RTC_API RTCBVH rtcNewBVH(RTCDevice device)
```

Комментарий исходника

```
Creates a new BVH.
```

<a id="sym-1830751"></a>

## rtcBuildBVH

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_builder.h, строка 113 · prototype

```
RTC_API void * rtcBuildBVH(const struct RTCBuildArguments * args)
```

Комментарий исходника

```
Builds a BVH.
```

<a id="sym-1830752"></a>

## rtcThreadLocalAlloc

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_builder.h, строка 116 · prototype

```
RTC_API void * rtcThreadLocalAlloc(RTCThreadLocalAllocator allocator,size_t bytes,size_t align)
```

Комментарий исходника

```
Allocates memory using the thread local allocator.
```

<a id="sym-1830753"></a>

## rtcRetainBVH

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_builder.h, строка 119 · prototype

```
RTC_API void rtcRetainBVH(RTCBVH bvh)
```

Комментарий исходника

```
Retains the BVH (increments reference count).
```

<a id="sym-1830754"></a>

## rtcReleaseBVH

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_builder.h, строка 122 · prototype

```
RTC_API void rtcReleaseBVH(RTCBVH bvh)
```

Комментарий исходника

```
Releases the BVH (decrements reference count).
```

<a id="sym-1830755"></a>

## rtcInitRayQueryContext

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_common.h, строка 347 · function

```
RTC_FORCEINLINE void rtcInitRayQueryContext(struct RTCRayQueryContext * context)
```

AST · строки 347–361

```
349 Объявляет — unsigned l = 0;
351 Ветка препроцессора — #if RTC_MAX_INSTANCE_LEVEL_COUNT > 1
352   Записывает в context->instStackSize значение 0
355 Цикл — for (; l < RTC_MAX_INSTANCE_LEVEL_COUNT; ++l)
356   Записывает в context->instID[l] значение RTC_INVALID_GEOMETRY_ID
357   Ветка препроцессора — #if defined(RTC_GEOMETRY_INSTANCE_ARRAY)
358     Записывает в context->instPrimID[l] значение RTC_INVALID_GEOMETRY_ID
```

<a id="sym-1830756"></a>

## rtcInitPointQueryContext

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_common.h, строка 428 · function

```
RTC_FORCEINLINE void rtcInitPointQueryContext(struct RTCPointQueryContext * context)
```

AST · строки 428–440

```
430 Объявляет — unsigned l = 0;
432 Записывает в context->instStackSize значение 0
434 Цикл — for (; l < RTC_MAX_INSTANCE_LEVEL_COUNT; ++l)
435   Записывает в context->instID[l] значение RTC_INVALID_GEOMETRY_ID
436   Ветка препроцессора — #if defined(RTC_GEOMETRY_INSTANCE_ARRAY)
437     Записывает в context->instPrimID[l] значение RTC_INVALID_GEOMETRY_ID
```

<a id="sym-1830757"></a>

## rtcGetSYCLDeviceFunctionPointer

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_common.h, строка 480 · function

```
decltype(F) rtcGetSYCLDeviceFunctionPointer(sycl::queue & queue)
```

AST · строки 480–498

```
482 Объявляет — sycl::buffer<cl_ulong> fptr_buf(1);
484 Объявляет — auto fptr_acc = fptr_buf.get_host_access();
485 Записывает в fptr_acc[0] значение 0
488 Вызывает queue.submit([&](sycl::handler& cgh) { auto fptr_acc = fptr_buf.get_access<sycl::access::mode::discard_write>(cgh); cgh.single_task([=]() { fptr_acc[0] = reinterpret_cast<cl_ulong>(F); }); })
494 Вызывает queue.wait_and_throw()
496 Объявляет — auto fptr_acc = fptr_buf.get_host_access();
497 Возвращает (decltype(F)) fptr_acc[0]
```

<a id="sym-1830758"></a>

## rtcGetSYCLDeviceFunctionPointer::__anon5f552bda0102

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_common.h, строка 488 · function

```
rtcGetSYCLDeviceFunctionPointer::__anon5f552bda0102(sycl::handler& cgh)
```

Лямбда AST · строки 488–493

```
488 Захват лямбды — [&]
489 Объявляет — auto fptr_acc = fptr_buf.get_access<sycl::access::mode::discard_write>(cgh);
490 Вызывает cgh.single_task([=]() { fptr_acc[0] = reinterpret_cast<cl_ulong>(F); })
```

<a id="sym-1830759"></a>

## rtcGetSYCLDeviceFunctionPointer::__anon5f552bda0102::__anon5f552bda0202

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_common.h, строка 490 · function

```
rtcGetSYCLDeviceFunctionPointer::__anon5f552bda0102::__anon5f552bda0202()
```

Лямбда AST · строки 490–492

```
490 Захват лямбды — [=]
491 Записывает в fptr_acc[0] значение reinterpret_cast<cl_ulong>(F)
```

<a id="sym-1830760"></a>

## rtcNewDevice

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_device.h, строка 14 · prototype

```
RTC_API RTCDevice rtcNewDevice(const char * config)
```

Комментарий исходника

```
Creates a new Embree device.
```

<a id="sym-1830761"></a>

## rtcNewSYCLDevice

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_device.h, строка 20 · prototype

```
RTC_API_EXTERN_C RTCDevice rtcNewSYCLDevice(sycl::context context,const char * config)
```

Комментарий исходника

```
Creates a new Embree SYCL device.
```

<a id="sym-1830762"></a>

## rtcIsSYCLDeviceSupported

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_device.h, строка 23 · prototype

```
RTC_API bool rtcIsSYCLDeviceSupported(const sycl::device sycl_device)
```

Комментарий исходника

```
Checks if SYCL device is supported by Embree.
```

<a id="sym-1830763"></a>

## rtcSYCLDeviceSelector

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_device.h, строка 26 · prototype

```
RTC_API int rtcSYCLDeviceSelector(const sycl::device sycl_device)
```

Комментарий исходника

```
SYCL selector for Embree supported devices
```

<a id="sym-1830764"></a>

## rtcSetDeviceSYCLDevice

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_device.h, строка 29 · prototype

```
RTC_API void rtcSetDeviceSYCLDevice(RTCDevice device,const sycl::device sycl_device)
```

Комментарий исходника

```
Set the SYCL device to be used to allocate data
```

<a id="sym-1830765"></a>

## rtcRetainDevice

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_device.h, строка 35 · prototype

```
RTC_API void rtcRetainDevice(RTCDevice device)
```

Комментарий исходника

```
Retains the Embree device (increments the reference count).
```

<a id="sym-1830766"></a>

## rtcReleaseDevice

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_device.h, строка 38 · prototype

```
RTC_API void rtcReleaseDevice(RTCDevice device)
```

Комментарий исходника

```
Releases an Embree device (decrements the reference count).
```

<a id="sym-1830767"></a>

## rtcGetDeviceProperty

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_device.h, строка 76 · prototype

```
RTC_API ssize_t rtcGetDeviceProperty(RTCDevice device,enum RTCDeviceProperty prop)
```

Комментарий исходника

```
Gets a device property.
```

<a id="sym-1830768"></a>

## rtcSetDeviceProperty

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_device.h, строка 79 · prototype

```
RTC_API void rtcSetDeviceProperty(RTCDevice device,const enum RTCDeviceProperty prop,ssize_t value)
```

Комментарий исходника

```
Sets a device property.
```

<a id="sym-1830769"></a>

## rtcGetErrorString

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_device.h, строка 95 · prototype

```
RTC_API const char * rtcGetErrorString(enum RTCError error)
```

Комментарий исходника

```
Returns the string representation for the error code. For example, for RTC_ERROR_UNKNOWN the string "RTC_ERROR_UNKNOWN" will be returned.
```

<a id="sym-1830770"></a>

## rtcGetDeviceError

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_device.h, строка 98 · prototype

```
RTC_API enum RTCError rtcGetDeviceError(RTCDevice device)
```

Комментарий исходника

```
Returns the error code.
```

<a id="sym-1830771"></a>

## rtcGetDeviceLastErrorMessage

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_device.h, строка 103 · prototype

```
RTC_API const char * rtcGetDeviceLastErrorMessage(RTCDevice device)
```

Комментарий исходника

```
Returns a message corresponding to the last error code (returned by rtcGetDeviceError) which provides details about the error that happened.
The same message will be written to console when verbosity is > 0 or when an error callback function is set for the device.
However, when device creation itself fails this is the only way to get additional information about the error.
```

<a id="sym-1830772"></a>

## rtcSetDeviceErrorFunction

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_device.h, строка 109 · prototype

```
RTC_API void rtcSetDeviceErrorFunction(RTCDevice device,RTCErrorFunction error,void * userPtr)
```

Комментарий исходника

```
Sets the error callback function.
```

<a id="sym-1830773"></a>

## rtcSetDeviceMemoryMonitorFunction

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_device.h, строка 115 · prototype

```
RTC_API void rtcSetDeviceMemoryMonitorFunction(RTCDevice device,RTCMemoryMonitorFunction memoryMonitor,void * userPtr)
```

Комментарий исходника

```
Sets the memory monitor callback function.
```

<a id="sym-1830774"></a>

## rtcNewGeometry

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_geometry.h, строка 130 · prototype

```
RTC_API RTCGeometry rtcNewGeometry(RTCDevice device,enum RTCGeometryType type)
```

Комментарий исходника

```
Creates a new geometry of specified type.
```

<a id="sym-1830775"></a>

## rtcRetainGeometry

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_geometry.h, строка 133 · prototype

```
RTC_API void rtcRetainGeometry(RTCGeometry geometry)
```

Комментарий исходника

```
Retains the geometry (increments the reference count).
```

<a id="sym-1830776"></a>

## rtcReleaseGeometry

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_geometry.h, строка 136 · prototype

```
RTC_API void rtcReleaseGeometry(RTCGeometry geometry)
```

Комментарий исходника

```
Releases the geometry (decrements the reference count)
```

<a id="sym-1830777"></a>

## rtcCommitGeometry

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_geometry.h, строка 139 · prototype

```
RTC_API void rtcCommitGeometry(RTCGeometry geometry)
```

Комментарий исходника

```
Commits the geometry.
```

<a id="sym-1830778"></a>

## rtcEnableGeometry

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_geometry.h, строка 143 · prototype

```
RTC_API void rtcEnableGeometry(RTCGeometry geometry)
```

Комментарий исходника

```
Enables the geometry.
```

<a id="sym-1830779"></a>

## rtcDisableGeometry

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_geometry.h, строка 146 · prototype

```
RTC_API void rtcDisableGeometry(RTCGeometry geometry)
```

Комментарий исходника

```
Disables the geometry.
```

<a id="sym-1830780"></a>

## rtcSetGeometryTimeStepCount

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_geometry.h, строка 150 · prototype

```
RTC_API void rtcSetGeometryTimeStepCount(RTCGeometry geometry,unsigned int timeStepCount)
```

Комментарий исходника

```
Sets the number of motion blur time steps of the geometry.
```

<a id="sym-1830781"></a>

## rtcSetGeometryTimeRange

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_geometry.h, строка 153 · prototype

```
RTC_API void rtcSetGeometryTimeRange(RTCGeometry geometry,float startTime,float endTime)
```

Комментарий исходника

```
Sets the motion blur time range of the geometry.
```

<a id="sym-1830782"></a>

## rtcSetGeometryVertexAttributeCount

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_geometry.h, строка 156 · prototype

```
RTC_API void rtcSetGeometryVertexAttributeCount(RTCGeometry geometry,unsigned int vertexAttributeCount)
```

Комментарий исходника

```
Sets the number of vertex attributes of the geometry.
```

<a id="sym-1830783"></a>

## rtcSetGeometryMask

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_geometry.h, строка 159 · prototype

```
RTC_API void rtcSetGeometryMask(RTCGeometry geometry,unsigned int mask)
```

Комментарий исходника

```
Sets the ray mask of the geometry.
```

<a id="sym-1830784"></a>

## rtcSetGeometryBuildQuality

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_geometry.h, строка 162 · prototype

```
RTC_API void rtcSetGeometryBuildQuality(RTCGeometry geometry,enum RTCBuildQuality quality)
```

Комментарий исходника

```
Sets the build quality of the geometry.
```

<a id="sym-1830785"></a>

## rtcSetGeometryMaxRadiusScale

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_geometry.h, строка 165 · prototype

```
RTC_API void rtcSetGeometryMaxRadiusScale(RTCGeometry geometry,float maxRadiusScale)
```

Комментарий исходника

```
Sets the maximal curve or point radius scale allowed by min-width feature.
```

<a id="sym-1830786"></a>

## rtcSetGeometryBuffer

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_geometry.h, строка 169 · prototype

```
RTC_API void rtcSetGeometryBuffer(RTCGeometry geometry,enum RTCBufferType type,unsigned int slot,enum RTCFormat format,RTCBuffer buffer,size_t byteOffset,size_t byteStride,size_t itemCount)
```

Комментарий исходника

```
Sets a geometry buffer.
```

<a id="sym-1830787"></a>

## rtcSetSharedGeometryBuffer

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_geometry.h, строка 172 · prototype

```
RTC_API void rtcSetSharedGeometryBuffer(RTCGeometry geometry,enum RTCBufferType type,unsigned int slot,enum RTCFormat format,const void * ptr,size_t byteOffset,size_t byteStride,size_t itemCount)
```

Комментарий исходника

```
Sets a shared geometry buffer.
```

<a id="sym-1830788"></a>

## rtcSetNewGeometryBuffer

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_geometry.h, строка 175 · prototype

```
RTC_API void * rtcSetNewGeometryBuffer(RTCGeometry geometry,enum RTCBufferType type,unsigned int slot,enum RTCFormat format,size_t byteStride,size_t itemCount)
```

Комментарий исходника

```
Creates and sets a new geometry buffer.
```

<a id="sym-1830789"></a>

## rtcGetGeometryBufferData

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_geometry.h, строка 178 · prototype

```
RTC_API void * rtcGetGeometryBufferData(RTCGeometry geometry,enum RTCBufferType type,unsigned int slot)
```

Комментарий исходника

```
Returns the pointer to the data of a buffer.
```

<a id="sym-1830790"></a>

## rtcUpdateGeometryBuffer

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_geometry.h, строка 181 · prototype

```
RTC_API void rtcUpdateGeometryBuffer(RTCGeometry geometry,enum RTCBufferType type,unsigned int slot)
```

Комментарий исходника

```
Updates a geometry buffer.
```

<a id="sym-1830791"></a>

## rtcSetGeometryIntersectFilterFunction

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_geometry.h, строка 185 · prototype

```
RTC_API void rtcSetGeometryIntersectFilterFunction(RTCGeometry geometry,RTCFilterFunctionN filter)
```

Комментарий исходника

```
Sets the intersection filter callback function of the geometry.
```

<a id="sym-1830792"></a>

## rtcSetGeometryOccludedFilterFunction

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_geometry.h, строка 188 · prototype

```
RTC_API void rtcSetGeometryOccludedFilterFunction(RTCGeometry geometry,RTCFilterFunctionN filter)
```

Комментарий исходника

```
Sets the occlusion filter callback function of the geometry.
```

<a id="sym-1830793"></a>

## rtcSetGeometryEnableFilterFunctionFromArguments

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_geometry.h, строка 191 · prototype

```
RTC_API void rtcSetGeometryEnableFilterFunctionFromArguments(RTCGeometry geometry,bool enable)
```

Комментарий исходника

```
Enables argument version of intersection or occlusion filter function.
```

<a id="sym-1830794"></a>

## rtcSetGeometryUserData

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_geometry.h, строка 194 · prototype

```
RTC_API void rtcSetGeometryUserData(RTCGeometry geometry,void * ptr)
```

Комментарий исходника

```
Sets the user-defined data pointer of the geometry.
```

<a id="sym-1830795"></a>

## rtcGetGeometryUserData

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_geometry.h, строка 197 · prototype

```
RTC_API void * rtcGetGeometryUserData(RTCGeometry geometry)
```

Комментарий исходника

```
Gets the user-defined data pointer of the geometry.
```

<a id="sym-1830796"></a>

## rtcSetGeometryPointQueryFunction

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_geometry.h, строка 200 · prototype

```
RTC_API void rtcSetGeometryPointQueryFunction(RTCGeometry geometry,RTCPointQueryFunction pointQuery)
```

Комментарий исходника

```
Set the point query callback function of a geometry.
```

<a id="sym-1830797"></a>

## rtcSetGeometryUserPrimitiveCount

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_geometry.h, строка 203 · prototype

```
RTC_API void rtcSetGeometryUserPrimitiveCount(RTCGeometry geometry,unsigned int userPrimitiveCount)
```

Комментарий исходника

```
Sets the number of primitives of a user geometry.
```

<a id="sym-1830798"></a>

## rtcSetGeometryBoundsFunction

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_geometry.h, строка 206 · prototype

```
RTC_API void rtcSetGeometryBoundsFunction(RTCGeometry geometry,RTCBoundsFunction bounds,void * userPtr)
```

Комментарий исходника

```
Sets the bounding callback function to calculate bounding boxes for user primitives.
```

<a id="sym-1830799"></a>

## rtcSetGeometryIntersectFunction

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_geometry.h, строка 209 · prototype

```
RTC_API void rtcSetGeometryIntersectFunction(RTCGeometry geometry,RTCIntersectFunctionN intersect)
```

Комментарий исходника

```
Set the intersect callback function of a user geometry.
```

<a id="sym-1830800"></a>

## rtcSetGeometryOccludedFunction

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_geometry.h, строка 212 · prototype

```
RTC_API void rtcSetGeometryOccludedFunction(RTCGeometry geometry,RTCOccludedFunctionN occluded)
```

Комментарий исходника

```
Set the occlusion callback function of a user geometry.
```

<a id="sym-1830801"></a>

## rtcInvokeIntersectFilterFromGeometry

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_geometry.h, строка 215 · prototype

```
RTC_SYCL_API void rtcInvokeIntersectFilterFromGeometry(const struct RTCIntersectFunctionNArguments * args,const struct RTCFilterFunctionNArguments * filterArgs)
```

Комментарий исходника

```
Invokes the intersection filter from the intersection callback function.
```

<a id="sym-1830802"></a>

## rtcInvokeOccludedFilterFromGeometry

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_geometry.h, строка 218 · prototype

```
RTC_SYCL_API void rtcInvokeOccludedFilterFromGeometry(const struct RTCOccludedFunctionNArguments * args,const struct RTCFilterFunctionNArguments * filterArgs)
```

Комментарий исходника

```
Invokes the occlusion filter from the occlusion callback function.
```

<a id="sym-1830803"></a>

## rtcSetGeometryInstancedScene

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_geometry.h, строка 221 · prototype

```
RTC_API void rtcSetGeometryInstancedScene(RTCGeometry geometry,RTCScene scene)
```

Комментарий исходника

```
Sets the instanced scene of an instance geometry.
```

<a id="sym-1830804"></a>

## rtcSetGeometryInstancedScenes

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_geometry.h, строка 224 · prototype

```
RTC_API void rtcSetGeometryInstancedScenes(RTCGeometry geometry,RTCScene * scenes,size_t numScenes)
```

Комментарий исходника

```
Sets the instanced scenes of an instance array geometry.
```

<a id="sym-1830805"></a>

## rtcSetGeometryTransform

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_geometry.h, строка 227 · prototype

```
RTC_API void rtcSetGeometryTransform(RTCGeometry geometry,unsigned int timeStep,enum RTCFormat format,const void * xfm)
```

Комментарий исходника

```
Sets the transformation of an instance for the specified time step.
```

<a id="sym-1830806"></a>

## rtcSetGeometryTransformQuaternion

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_geometry.h, строка 230 · prototype

```
RTC_API void rtcSetGeometryTransformQuaternion(RTCGeometry geometry,unsigned int timeStep,const struct RTCQuaternionDecomposition * qd)
```

Комментарий исходника

```
Sets the transformation quaternion of an instance for the specified time step.
```

<a id="sym-1830807"></a>

## rtcGetGeometryTransform

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_geometry.h, строка 233 · prototype

```
RTC_API void rtcGetGeometryTransform(RTCGeometry geometry,float time,enum RTCFormat format,void * xfm)
```

Комментарий исходника

```
Returns the interpolated transformation of an instance for the specified time.
```

<a id="sym-1830808"></a>

## rtcGetGeometryTransformEx

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_geometry.h, строка 240 · prototype

```
RTC_API void rtcGetGeometryTransformEx(RTCGeometry geometry,unsigned int instPrimID,float time,enum RTCFormat format,void * xfm)
```

Комментарий исходника

```
Returns the interpolated transformation of the instPrimID'th instance of an
instance array for the specified time. If geometry is an regular instance,
instPrimID must be 0.
```

<a id="sym-1830809"></a>

## rtcSetGeometryTessellationRate

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_geometry.h, строка 243 · prototype

```
RTC_API void rtcSetGeometryTessellationRate(RTCGeometry geometry,float tessellationRate)
```

Комментарий исходника

```
Sets the uniform tessellation rate of the geometry.
```

<a id="sym-1830810"></a>

## rtcSetGeometryTopologyCount

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_geometry.h, строка 246 · prototype

```
RTC_API void rtcSetGeometryTopologyCount(RTCGeometry geometry,unsigned int topologyCount)
```

Комментарий исходника

```
Sets the number of topologies of a subdivision surface.
```

<a id="sym-1830811"></a>

## rtcSetGeometrySubdivisionMode

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_geometry.h, строка 249 · prototype

```
RTC_API void rtcSetGeometrySubdivisionMode(RTCGeometry geometry,unsigned int topologyID,enum RTCSubdivisionMode mode)
```

Комментарий исходника

```
Sets the subdivision interpolation mode.
```

<a id="sym-1830812"></a>

## rtcSetGeometryVertexAttributeTopology

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_geometry.h, строка 252 · prototype

```
RTC_API void rtcSetGeometryVertexAttributeTopology(RTCGeometry geometry,unsigned int vertexAttributeID,unsigned int topologyID)
```

Комментарий исходника

```
Binds a vertex attribute to a topology of the geometry.
```

<a id="sym-1830813"></a>

## rtcSetGeometryDisplacementFunction

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_geometry.h, строка 255 · prototype

```
RTC_API void rtcSetGeometryDisplacementFunction(RTCGeometry geometry,RTCDisplacementFunctionN displacement)
```

Комментарий исходника

```
Sets the displacement callback function of a subdivision surface.
```

<a id="sym-1830814"></a>

## rtcGetGeometryFirstHalfEdge

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_geometry.h, строка 258 · prototype

```
RTC_API unsigned int rtcGetGeometryFirstHalfEdge(RTCGeometry geometry,unsigned int faceID)
```

Комментарий исходника

```
Returns the first half edge of a face.
```

<a id="sym-1830815"></a>

## rtcGetGeometryFace

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_geometry.h, строка 261 · prototype

```
RTC_API unsigned int rtcGetGeometryFace(RTCGeometry geometry,unsigned int edgeID)
```

Комментарий исходника

```
Returns the face the half edge belongs to.
```

<a id="sym-1830816"></a>

## rtcGetGeometryNextHalfEdge

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_geometry.h, строка 264 · prototype

```
RTC_API unsigned int rtcGetGeometryNextHalfEdge(RTCGeometry geometry,unsigned int edgeID)
```

Комментарий исходника

```
Returns next half edge.
```

<a id="sym-1830817"></a>

## rtcGetGeometryPreviousHalfEdge

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_geometry.h, строка 267 · prototype

```
RTC_API unsigned int rtcGetGeometryPreviousHalfEdge(RTCGeometry geometry,unsigned int edgeID)
```

Комментарий исходника

```
Returns previous half edge.
```

<a id="sym-1830818"></a>

## rtcGetGeometryOppositeHalfEdge

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_geometry.h, строка 270 · prototype

```
RTC_API unsigned int rtcGetGeometryOppositeHalfEdge(RTCGeometry geometry,unsigned int topologyID,unsigned int edgeID)
```

Комментарий исходника

```
Returns opposite half edge.
```

<a id="sym-1830819"></a>

## rtcInterpolate

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_geometry.h, строка 292 · prototype

```
RTC_API void rtcInterpolate(const struct RTCInterpolateArguments * args)
```

Комментарий исходника

```
Interpolates vertex data to some u/v location and optionally calculates all derivatives.
```

<a id="sym-1830820"></a>

## rtcInterpolate0

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_geometry.h, строка 295 · function

```
RTC_FORCEINLINE void rtcInterpolate0(RTCGeometry geometry,unsigned int primID,float u,float v,enum RTCBufferType bufferType,unsigned int bufferSlot,float * P,unsigned int valueCount)
```

AST · строки 295–312

```
297 Объявляет — struct RTCInterpolateArguments args;
298 Записывает в args.geometry значение geometry
299 Записывает в args.primID значение primID
300 Записывает в args.u значение u
301 Записывает в args.v значение v
302 Записывает в args.bufferType значение bufferType
303 Записывает в args.bufferSlot значение bufferSlot
304 Записывает в args.P значение P
305 Записывает в args.dPdu значение NULL
306 Записывает в args.dPdv значение NULL
307 Записывает в args.ddPdudu значение NULL
308 Записывает в args.ddPdvdv значение NULL
309 Записывает в args.ddPdudv значение NULL
310 Записывает в args.valueCount значение valueCount
311 Вызывает rtcInterpolate(&args)
```

<a id="sym-1830821"></a>

## rtcInterpolate1

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_geometry.h, строка 315 · function

```
RTC_FORCEINLINE void rtcInterpolate1(RTCGeometry geometry,unsigned int primID,float u,float v,enum RTCBufferType bufferType,unsigned int bufferSlot,float * P,float * dPdu,float * dPdv,unsigned int valueCount)
```

AST · строки 315–333

```
318 Объявляет — struct RTCInterpolateArguments args;
319 Записывает в args.geometry значение geometry
320 Записывает в args.primID значение primID
321 Записывает в args.u значение u
322 Записывает в args.v значение v
323 Записывает в args.bufferType значение bufferType
324 Записывает в args.bufferSlot значение bufferSlot
325 Записывает в args.P значение P
326 Записывает в args.dPdu значение dPdu
327 Записывает в args.dPdv значение dPdv
328 Записывает в args.ddPdudu значение NULL
329 Записывает в args.ddPdvdv значение NULL
330 Записывает в args.ddPdudv значение NULL
331 Записывает в args.valueCount значение valueCount
332 Вызывает rtcInterpolate(&args)
```

<a id="sym-1830822"></a>

## rtcInterpolate2

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_geometry.h, строка 336 · function

```
RTC_FORCEINLINE void rtcInterpolate2(RTCGeometry geometry,unsigned int primID,float u,float v,enum RTCBufferType bufferType,unsigned int bufferSlot,float * P,float * dPdu,float * dPdv,float * ddPdudu,float * ddPdvdv,float * ddPdudv,unsigned int valueCount)
```

AST · строки 336–354

```
339 Объявляет — struct RTCInterpolateArguments args;
340 Записывает в args.geometry значение geometry
341 Записывает в args.primID значение primID
342 Записывает в args.u значение u
343 Записывает в args.v значение v
344 Записывает в args.bufferType значение bufferType
345 Записывает в args.bufferSlot значение bufferSlot
346 Записывает в args.P значение P
347 Записывает в args.dPdu значение dPdu
348 Записывает в args.dPdv значение dPdv
349 Записывает в args.ddPdudu значение ddPdudu
350 Записывает в args.ddPdvdv значение ddPdvdv
351 Записывает в args.ddPdudv значение ddPdudv
352 Записывает в args.valueCount значение valueCount
353 Вызывает rtcInterpolate(&args)
```

<a id="sym-1830823"></a>

## rtcInterpolateN

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_geometry.h, строка 377 · prototype

```
RTC_API void rtcInterpolateN(const struct RTCInterpolateNArguments * args)
```

Комментарий исходника

```
Interpolates vertex data to an array of u/v locations.
```

<a id="sym-1830824"></a>

## rtcInitQuaternionDecomposition

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_quaternion.h, строка 34 · function

```
RTC_FORCEINLINE void rtcInitQuaternionDecomposition(struct RTCQuaternionDecomposition * qdecomp)
```

AST · строки 34–52

```
36 Записывает в qdecomp->scale_x значение 1.f
37 Записывает в qdecomp->scale_y значение 1.f
38 Записывает в qdecomp->scale_z значение 1.f
39 Записывает в qdecomp->skew_xy значение 0.f
40 Записывает в qdecomp->skew_xz значение 0.f
41 Записывает в qdecomp->skew_yz значение 0.f
42 Записывает в qdecomp->shift_x значение 0.f
43 Записывает в qdecomp->shift_y значение 0.f
44 Записывает в qdecomp->shift_z значение 0.f
45 Записывает в qdecomp->quaternion_r значение 1.f
46 Записывает в qdecomp->quaternion_i значение 0.f
47 Записывает в qdecomp->quaternion_j значение 0.f
48 Записывает в qdecomp->quaternion_k значение 0.f
49 Записывает в qdecomp->translation_x значение 0.f
50 Записывает в qdecomp->translation_y значение 0.f
51 Записывает в qdecomp->translation_z значение 0.f
```

<a id="sym-1830825"></a>

## rtcQuaternionDecompositionSetQuaternion

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_quaternion.h, строка 54 · function

```
RTC_FORCEINLINE void rtcQuaternionDecompositionSetQuaternion(struct RTCQuaternionDecomposition * qdecomp,float r,float i,float j,float k)
```

AST · строки 54–62

```
58 Записывает в qdecomp->quaternion_r значение r
59 Записывает в qdecomp->quaternion_i значение i
60 Записывает в qdecomp->quaternion_j значение j
61 Записывает в qdecomp->quaternion_k значение k
```

<a id="sym-1830826"></a>

## rtcQuaternionDecompositionSetScale

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_quaternion.h, строка 64 · function

```
RTC_FORCEINLINE void rtcQuaternionDecompositionSetScale(struct RTCQuaternionDecomposition * qdecomp,float scale_x,float scale_y,float scale_z)
```

AST · строки 64–71

```
68 Записывает в qdecomp->scale_x значение scale_x
69 Записывает в qdecomp->scale_y значение scale_y
70 Записывает в qdecomp->scale_z значение scale_z
```

<a id="sym-1830827"></a>

## rtcQuaternionDecompositionSetSkew

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_quaternion.h, строка 73 · function

```
RTC_FORCEINLINE void rtcQuaternionDecompositionSetSkew(struct RTCQuaternionDecomposition * qdecomp,float skew_xy,float skew_xz,float skew_yz)
```

AST · строки 73–80

```
77 Записывает в qdecomp->skew_xy значение skew_xy
78 Записывает в qdecomp->skew_xz значение skew_xz
79 Записывает в qdecomp->skew_yz значение skew_yz
```

<a id="sym-1830828"></a>

## rtcQuaternionDecompositionSetShift

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_quaternion.h, строка 82 · function

```
RTC_FORCEINLINE void rtcQuaternionDecompositionSetShift(struct RTCQuaternionDecomposition * qdecomp,float shift_x,float shift_y,float shift_z)
```

AST · строки 82–89

```
86 Записывает в qdecomp->shift_x значение shift_x
87 Записывает в qdecomp->shift_y значение shift_y
88 Записывает в qdecomp->shift_z значение shift_z
```

<a id="sym-1830829"></a>

## rtcQuaternionDecompositionSetTranslation

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_quaternion.h, строка 91 · function

```
RTC_FORCEINLINE void rtcQuaternionDecompositionSetTranslation(struct RTCQuaternionDecomposition * qdecomp,float translation_x,float translation_y,float translation_z)
```

AST · строки 91–98

```
95 Записывает в qdecomp->translation_x значение translation_x
96 Записывает в qdecomp->translation_y значение translation_y
97 Записывает в qdecomp->translation_z значение translation_z
```

<a id="sym-1830830"></a>

## RTCRayN_org_x

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_ray.h, строка 193 · function

```
RTC_FORCEINLINE float & RTCRayN_org_x(RTCRayN * ray,unsigned int N,unsigned int i)
```

Границы Ctags · строки 193–193

```
193 Возвращает ((float*)ray)[0*N+i]
```

<a id="sym-1830831"></a>

## RTCRayN_org_y

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_ray.h, строка 194 · function

```
RTC_FORCEINLINE float & RTCRayN_org_y(RTCRayN * ray,unsigned int N,unsigned int i)
```

Границы Ctags · строки 194–194

```
194 Возвращает ((float*)ray)[1*N+i]
```

<a id="sym-1830832"></a>

## RTCRayN_org_z

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_ray.h, строка 195 · function

```
RTC_FORCEINLINE float & RTCRayN_org_z(RTCRayN * ray,unsigned int N,unsigned int i)
```

Границы Ctags · строки 195–195

```
195 Возвращает ((float*)ray)[2*N+i]
```

<a id="sym-1830833"></a>

## RTCRayN_tnear

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_ray.h, строка 196 · function

```
RTC_FORCEINLINE float & RTCRayN_tnear(RTCRayN * ray,unsigned int N,unsigned int i)
```

Границы Ctags · строки 196–196

```
196 Возвращает ((float*)ray)[3*N+i]
```

<a id="sym-1830834"></a>

## RTCRayN_dir_x

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_ray.h, строка 198 · function

```
RTC_FORCEINLINE float & RTCRayN_dir_x(RTCRayN * ray,unsigned int N,unsigned int i)
```

Границы Ctags · строки 198–198

```
198 Возвращает ((float*)ray)[4*N+i]
```

<a id="sym-1830835"></a>

## RTCRayN_dir_y

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_ray.h, строка 199 · function

```
RTC_FORCEINLINE float & RTCRayN_dir_y(RTCRayN * ray,unsigned int N,unsigned int i)
```

Границы Ctags · строки 199–199

```
199 Возвращает ((float*)ray)[5*N+i]
```

<a id="sym-1830836"></a>

## RTCRayN_dir_z

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_ray.h, строка 200 · function

```
RTC_FORCEINLINE float & RTCRayN_dir_z(RTCRayN * ray,unsigned int N,unsigned int i)
```

Границы Ctags · строки 200–200

```
200 Возвращает ((float*)ray)[6*N+i]
```

<a id="sym-1830837"></a>

## RTCRayN_time

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_ray.h, строка 201 · function

```
RTC_FORCEINLINE float & RTCRayN_time(RTCRayN * ray,unsigned int N,unsigned int i)
```

Границы Ctags · строки 201–201

```
201 Возвращает ((float*)ray)[7*N+i]
```

<a id="sym-1830838"></a>

## RTCRayN_tfar

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_ray.h, строка 203 · function

```
RTC_FORCEINLINE float & RTCRayN_tfar(RTCRayN * ray,unsigned int N,unsigned int i)
```

Границы Ctags · строки 203–203

```
203 Возвращает ((float*)ray)[8*N+i]
```

<a id="sym-1830839"></a>

## RTCRayN_mask

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_ray.h, строка 204 · function

```
RTC_FORCEINLINE unsigned int & RTCRayN_mask(RTCRayN * ray,unsigned int N,unsigned int i)
```

Границы Ctags · строки 204–204

```
204 Возвращает ((unsigned*)ray)[9*N+i]
```

<a id="sym-1830840"></a>

## RTCRayN_id

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_ray.h, строка 205 · function

```
RTC_FORCEINLINE unsigned int & RTCRayN_id(RTCRayN * ray,unsigned int N,unsigned int i)
```

Границы Ctags · строки 205–205

```
205 Возвращает ((unsigned*)ray)[10*N+i]
```

<a id="sym-1830841"></a>

## RTCRayN_flags

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_ray.h, строка 206 · function

```
RTC_FORCEINLINE unsigned int & RTCRayN_flags(RTCRayN * ray,unsigned int N,unsigned int i)
```

Границы Ctags · строки 206–206

```
206 Возвращает ((unsigned*)ray)[11*N+i]
```

<a id="sym-1830842"></a>

## RTCHitN_Ng_x

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_ray.h, строка 209 · function

```
RTC_FORCEINLINE float & RTCHitN_Ng_x(RTCHitN * hit,unsigned int N,unsigned int i)
```

Границы Ctags · строки 209–209

```
209 Возвращает ((float*)hit)[0*N+i]
```

<a id="sym-1830843"></a>

## RTCHitN_Ng_y

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_ray.h, строка 210 · function

```
RTC_FORCEINLINE float & RTCHitN_Ng_y(RTCHitN * hit,unsigned int N,unsigned int i)
```

Границы Ctags · строки 210–210

```
210 Возвращает ((float*)hit)[1*N+i]
```

<a id="sym-1830844"></a>

## RTCHitN_Ng_z

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_ray.h, строка 211 · function

```
RTC_FORCEINLINE float & RTCHitN_Ng_z(RTCHitN * hit,unsigned int N,unsigned int i)
```

Границы Ctags · строки 211–211

```
211 Возвращает ((float*)hit)[2*N+i]
```

<a id="sym-1830845"></a>

## RTCHitN_u

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_ray.h, строка 213 · function

```
RTC_FORCEINLINE float & RTCHitN_u(RTCHitN * hit,unsigned int N,unsigned int i)
```

Границы Ctags · строки 213–213

```
213 Возвращает ((float*)hit)[3*N+i]
```

<a id="sym-1830846"></a>

## RTCHitN_v

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_ray.h, строка 214 · function

```
RTC_FORCEINLINE float & RTCHitN_v(RTCHitN * hit,unsigned int N,unsigned int i)
```

Границы Ctags · строки 214–214

```
214 Возвращает ((float*)hit)[4*N+i]
```

<a id="sym-1830847"></a>

## RTCHitN_primID

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_ray.h, строка 216 · function

```
RTC_FORCEINLINE unsigned int & RTCHitN_primID(RTCHitN * hit,unsigned int N,unsigned int i)
```

Границы Ctags · строки 216–216

```
216 Возвращает ((unsigned*)hit)[5*N+i]
```

<a id="sym-1830848"></a>

## RTCHitN_geomID

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_ray.h, строка 217 · function

```
RTC_FORCEINLINE unsigned int & RTCHitN_geomID(RTCHitN * hit,unsigned int N,unsigned int i)
```

Границы Ctags · строки 217–217

```
217 Возвращает ((unsigned*)hit)[6*N+i]
```

<a id="sym-1830849"></a>

## RTCHitN_instID

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_ray.h, строка 218 · function

```
RTC_FORCEINLINE unsigned int & RTCHitN_instID(RTCHitN * hit,unsigned int N,unsigned int i,unsigned int l)
```

Границы Ctags · строки 218–218

```
218 Возвращает ((unsigned*)hit)[7*N + N*l + i]
```

<a id="sym-1830850"></a>

## RTCHitN_instPrimID

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_ray.h, строка 220 · function

```
RTC_FORCEINLINE unsigned int & RTCHitN_instPrimID(RTCHitN * hit,unsigned int N,unsigned int i,unsigned int l)
```

Границы Ctags · строки 220–220

```
220 Возвращает ((unsigned*)hit)[7*N + N*RTC_MAX_INSTANCE_LEVEL_COUNT + N*l + i]
```

<a id="sym-1830851"></a>

## RTCRayHitN_RayN

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_ray.h, строка 224 · function

```
RTC_FORCEINLINE RTCRayN * RTCRayHitN_RayN(RTCRayHitN * rayhit,unsigned int N)
```

AST · строки 224–224

```
224 Возвращает (RTCRayN*)&((float*)rayhit)[0*N]
```

<a id="sym-1830852"></a>

## RTCRayHitN_HitN

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_ray.h, строка 225 · function

```
RTC_FORCEINLINE RTCHitN * RTCRayHitN_HitN(RTCRayHitN * rayhit,unsigned int N)
```

AST · строки 225–225

```
225 Возвращает (RTCHitN*)&((float*)rayhit)[12*N]
```

<a id="sym-1830853"></a>

## rtcGetRayFromRayN

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_ray.h, строка 274 · function

```
RTC_FORCEINLINE RTCRay rtcGetRayFromRayN(RTCRayN * rayN,unsigned int N,unsigned int i)
```

AST · строки 274–290

```
276 Объявляет — RTCRay ray;
277 Записывает в ray.org_x значение RTCRayN_org_x(rayN,N,i)
278 Записывает в ray.org_y значение RTCRayN_org_y(rayN,N,i)
279 Записывает в ray.org_z значение RTCRayN_org_z(rayN,N,i)
280 Записывает в ray.tnear значение RTCRayN_tnear(rayN,N,i)
281 Записывает в ray.dir_x значение RTCRayN_dir_x(rayN,N,i)
282 Записывает в ray.dir_y значение RTCRayN_dir_y(rayN,N,i)
283 Записывает в ray.dir_z значение RTCRayN_dir_z(rayN,N,i)
284 Записывает в ray.time значение RTCRayN_time(rayN,N,i)
285 Записывает в ray.tfar значение RTCRayN_tfar(rayN,N,i)
286 Записывает в ray.mask значение RTCRayN_mask(rayN,N,i)
287 Записывает в ray.id значение RTCRayN_id(rayN,N,i)
288 Записывает в ray.flags значение RTCRayN_flags(rayN,N,i)
289 Возвращает ray
```

<a id="sym-1830854"></a>

## rtcGetHitFromHitN

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_ray.h, строка 292 · function

```
RTC_FORCEINLINE RTCHit rtcGetHitFromHitN(RTCHitN * hitN,unsigned int N,unsigned int i)
```

AST · строки 292–309

```
294 Объявляет — RTCHit hit;
295 Записывает в hit.Ng_x значение RTCHitN_Ng_x(hitN,N,i)
296 Записывает в hit.Ng_y значение RTCHitN_Ng_y(hitN,N,i)
297 Записывает в hit.Ng_z значение RTCHitN_Ng_z(hitN,N,i)
298 Записывает в hit.u значение RTCHitN_u(hitN,N,i)
299 Записывает в hit.v значение RTCHitN_v(hitN,N,i)
300 Записывает в hit.primID значение RTCHitN_primID(hitN,N,i)
301 Записывает в hit.geomID значение RTCHitN_geomID(hitN,N,i)
302 Цикл — for (unsigned int l = 0; l < RTC_MAX_INSTANCE_LEVEL_COUNT; l++)
303   Записывает в hit.instID[l] значение RTCHitN_instID(hitN,N,i,l)
304   Ветка препроцессора — #if defined(RTC_GEOMETRY_INSTANCE_ARRAY)
305     Записывает в hit.instPrimID[l] значение RTCHitN_instPrimID(hitN,N,i,l)
308 Возвращает hit
```

<a id="sym-1830855"></a>

## rtcCopyHitToHitN

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_ray.h, строка 311 · function

```
RTC_FORCEINLINE void rtcCopyHitToHitN(RTCHitN * hitN,const RTCHit * hit,unsigned int N,unsigned int i)
```

AST · строки 311–326

```
313 Записывает в RTCHitN_Ng_x(hitN,N,i) значение hit->Ng_x
314 Записывает в RTCHitN_Ng_y(hitN,N,i) значение hit->Ng_y
315 Записывает в RTCHitN_Ng_z(hitN,N,i) значение hit->Ng_z
316 Записывает в RTCHitN_u(hitN,N,i) значение hit->u
317 Записывает в RTCHitN_v(hitN,N,i) значение hit->v
318 Записывает в RTCHitN_primID(hitN,N,i) значение hit->primID
319 Записывает в RTCHitN_geomID(hitN,N,i) значение hit->geomID
320 Цикл — for (unsigned int l = 0; l < RTC_MAX_INSTANCE_LEVEL_COUNT; l++)
321   Записывает в RTCHitN_instID(hitN,N,i,l) значение hit->instID[l]
322   Ветка препроцессора — #if defined(RTC_GEOMETRY_INSTANCE_ARRAY)
323     Записывает в RTCHitN_instPrimID(hitN,N,i,l) значение hit->instPrimID[l]
```

<a id="sym-1830856"></a>

## rtcGetRayHitFromRayHitN

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_ray.h, строка 328 · function

```
RTC_FORCEINLINE RTCRayHit rtcGetRayHitFromRayHitN(RTCRayHitN * rayhitN,unsigned int N,unsigned int i)
```

AST · строки 328–362

```
330 Объявляет — RTCRayHit rh;
332 Объявляет — RTCRayN* ray = RTCRayHitN_RayN(rayhitN,N);
333 Записывает в rh.ray.org_x значение RTCRayN_org_x(ray,N,i)
334 Записывает в rh.ray.org_y значение RTCRayN_org_y(ray,N,i)
335 Записывает в rh.ray.org_z значение RTCRayN_org_z(ray,N,i)
336 Записывает в rh.ray.tnear значение RTCRayN_tnear(ray,N,i)
337 Записывает в rh.ray.dir_x значение RTCRayN_dir_x(ray,N,i)
338 Записывает в rh.ray.dir_y значение RTCRayN_dir_y(ray,N,i)
339 Записывает в rh.ray.dir_z значение RTCRayN_dir_z(ray,N,i)
340 Записывает в rh.ray.time значение RTCRayN_time(ray,N,i)
341 Записывает в rh.ray.tfar значение RTCRayN_tfar(ray,N,i)
342 Записывает в rh.ray.mask значение RTCRayN_mask(ray,N,i)
343 Записывает в rh.ray.id значение RTCRayN_id(ray,N,i)
344 Записывает в rh.ray.flags значение RTCRayN_flags(ray,N,i)
346 Объявляет — RTCHitN* hit = RTCRayHitN_HitN(rayhitN,N);
347 Записывает в rh.hit.Ng_x значение RTCHitN_Ng_x(hit,N,i)
348 Записывает в rh.hit.Ng_y значение RTCHitN_Ng_y(hit,N,i)
349 Записывает в rh.hit.Ng_z значение RTCHitN_Ng_z(hit,N,i)
350 Записывает в rh.hit.u значение RTCHitN_u(hit,N,i)
351 Записывает в rh.hit.v значение RTCHitN_v(hit,N,i)
352 Записывает в rh.hit.primID значение RTCHitN_primID(hit,N,i)
353 Записывает в rh.hit.geomID значение RTCHitN_geomID(hit,N,i)
354 Цикл — for (unsigned int l = 0; l < RTC_MAX_INSTANCE_LEVEL_COUNT; l++)
355   Записывает в rh.hit.instID[l] значение RTCHitN_instID(hit,N,i,l)
356   Ветка препроцессора — #if defined(RTC_GEOMETRY_INSTANCE_ARRAY)
357     Записывает в rh.hit.instPrimID[l] значение RTCHitN_instPrimID(hit,N,i,l)
361 Возвращает rh
```

<a id="sym-1830857"></a>

## rtcInitIntersectArguments

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_scene.h, строка 41 · function

```
RTC_FORCEINLINE void rtcInitIntersectArguments(struct RTCIntersectArguments * args)
```

AST · строки 41–52

```
43 Записывает в args->flags значение RTC_RAY_QUERY_FLAG_INCOHERENT
44 Записывает в args->feature_mask значение RTC_FEATURE_FLAG_ALL
45 Записывает в args->context значение NULL
46 Записывает в args->filter значение NULL
47 Записывает в args->intersect значение NULL
49 Ветка препроцессора — #if RTC_MIN_WIDTH
50   Записывает в args->minWidthDistanceFactor значение 0.0f
```

<a id="sym-1830858"></a>

## rtcInitOccludedArguments

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_scene.h, строка 69 · function

```
RTC_FORCEINLINE void rtcInitOccludedArguments(struct RTCOccludedArguments * args)
```

AST · строки 69–80

```
71 Записывает в args->flags значение RTC_RAY_QUERY_FLAG_INCOHERENT
72 Записывает в args->feature_mask значение RTC_FEATURE_FLAG_ALL
73 Записывает в args->context значение NULL
74 Записывает в args->filter значение NULL
75 Записывает в args->occluded значение NULL
77 Ветка препроцессора — #if RTC_MIN_WIDTH
78   Записывает в args->minWidthDistanceFactor значение 0.0f
```

<a id="sym-1830859"></a>

## rtcNewScene

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_scene.h, строка 83 · prototype

```
RTC_API RTCScene rtcNewScene(RTCDevice device)
```

Комментарий исходника

```
Creates a new scene.
```

<a id="sym-1830860"></a>

## rtcGetSceneDevice

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_scene.h, строка 87 · prototype

```
RTC_API RTCDevice rtcGetSceneDevice(RTCScene hscene)
```

Комментарий исходника

```
Returns the device the scene got created in. The reference count of
the device is incremented by this function.
```

<a id="sym-1830861"></a>

## rtcRetainScene

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_scene.h, строка 90 · prototype

```
RTC_API void rtcRetainScene(RTCScene scene)
```

Комментарий исходника

```
Retains the scene (increments the reference count).
```

<a id="sym-1830862"></a>

## rtcReleaseScene

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_scene.h, строка 93 · prototype

```
RTC_API void rtcReleaseScene(RTCScene scene)
```

Комментарий исходника

```
Releases the scene (decrements the reference count).
```

<a id="sym-1830863"></a>

## rtcAttachGeometry

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_scene.h, строка 97 · prototype

```
RTC_API unsigned int rtcAttachGeometry(RTCScene scene,RTCGeometry geometry)
```

Комментарий исходника

```
Attaches the geometry to a scene.
```

<a id="sym-1830864"></a>

## rtcAttachGeometryByID

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_scene.h, строка 100 · prototype

```
RTC_API void rtcAttachGeometryByID(RTCScene scene,RTCGeometry geometry,unsigned int geomID)
```

Комментарий исходника

```
Attaches the geometry to a scene using the specified geometry ID.
```

<a id="sym-1830865"></a>

## rtcDetachGeometry

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_scene.h, строка 103 · prototype

```
RTC_API void rtcDetachGeometry(RTCScene scene,unsigned int geomID)
```

Комментарий исходника

```
Detaches the geometry from the scene.
```

<a id="sym-1830866"></a>

## rtcGetGeometry

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_scene.h, строка 106 · prototype

```
RTC_API RTCGeometry rtcGetGeometry(RTCScene scene,unsigned int geomID)
```

Комментарий исходника

```
Gets a geometry handle from the scene. This function is not thread safe and should get used during rendering.
```

<a id="sym-1830867"></a>

## rtcGetGeometryThreadSafe

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_scene.h, строка 109 · prototype

```
RTC_API RTCGeometry rtcGetGeometryThreadSafe(RTCScene scene,unsigned int geomID)
```

Комментарий исходника

```
Gets a geometry handle from the scene. This function is thread safe and should NOT get used during rendering.
```

<a id="sym-1830868"></a>

## rtcGetGeometryUserDataFromScene

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_scene.h, строка 112 · prototype

```
RTC_SYCL_API void * rtcGetGeometryUserDataFromScene(RTCScene scene,unsigned int geomID)
```

Комментарий исходника

```
Gets the user-defined data pointer of the geometry. This function is not thread safe and should get used during rendering.
```

<a id="sym-1830869"></a>

## rtcGetGeometryTransformFromScene

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_scene.h, строка 115 · prototype

```
RTC_SYCL_API void rtcGetGeometryTransformFromScene(RTCScene scene,unsigned int geomID,float time,enum RTCFormat format,void * xfm)
```

Комментарий исходника

```
Returns the interpolated transformation of an instance for the specified time.
```

<a id="sym-1830870"></a>

## rtcCommitScene

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_scene.h, строка 119 · prototype

```
RTC_API void rtcCommitScene(RTCScene scene)
```

Комментарий исходника

```
Commits the scene.
```

<a id="sym-1830871"></a>

## rtcJoinCommitScene

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_scene.h, строка 122 · prototype

```
RTC_API void rtcJoinCommitScene(RTCScene scene)
```

Комментарий исходника

```
Commits the scene from multiple threads.
```

<a id="sym-1830872"></a>

## rtcSetSceneProgressMonitorFunction

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_scene.h, строка 129 · prototype

```
RTC_API void rtcSetSceneProgressMonitorFunction(RTCScene scene,RTCProgressMonitorFunction progress,void * ptr)
```

Комментарий исходника

```
Sets the progress monitor callback function of the scene.
```

<a id="sym-1830873"></a>

## rtcSetSceneBuildQuality

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_scene.h, строка 132 · prototype

```
RTC_API void rtcSetSceneBuildQuality(RTCScene scene,enum RTCBuildQuality quality)
```

Комментарий исходника

```
Sets the build quality of the scene.
```

<a id="sym-1830874"></a>

## rtcSetSceneFlags

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_scene.h, строка 135 · prototype

```
RTC_API void rtcSetSceneFlags(RTCScene scene,enum RTCSceneFlags flags)
```

Комментарий исходника

```
Sets the scene flags.
```

<a id="sym-1830875"></a>

## rtcGetSceneFlags

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_scene.h, строка 138 · prototype

```
RTC_API enum RTCSceneFlags rtcGetSceneFlags(RTCScene scene)
```

Комментарий исходника

```
Returns the scene flags.
```

<a id="sym-1830876"></a>

## rtcGetSceneBounds

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_scene.h, строка 141 · prototype

```
RTC_API void rtcGetSceneBounds(RTCScene scene,struct RTCBounds * bounds_o)
```

Комментарий исходника

```
Returns the axis-aligned bounds of the scene.
```

<a id="sym-1830877"></a>

## rtcGetSceneLinearBounds

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_scene.h, строка 144 · prototype

```
RTC_API void rtcGetSceneLinearBounds(RTCScene scene,struct RTCLinearBounds * bounds_o)
```

Комментарий исходника

```
Returns the linear axis-aligned bounds of the scene.
```

<a id="sym-1830878"></a>

## rtcPointQuery

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_scene.h, строка 148 · prototype

```
RTC_API bool rtcPointQuery(RTCScene scene,struct RTCPointQuery * query,struct RTCPointQueryContext * context,RTCPointQueryFunction queryFunc,void * userPtr)
```

Комментарий исходника

```
Perform a closest point query of the scene.
```

<a id="sym-1830879"></a>

## rtcPointQuery4

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_scene.h, строка 151 · prototype

```
RTC_API bool rtcPointQuery4(const int * valid,RTCScene scene,struct RTCPointQuery4 * query,struct RTCPointQueryContext * context,RTCPointQueryFunction queryFunc,void ** userPtr)
```

Комментарий исходника

```
Perform a closest point query with a packet of 4 points with the scene.
```

<a id="sym-1830880"></a>

## rtcPointQuery8

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_scene.h, строка 154 · prototype

```
RTC_API bool rtcPointQuery8(const int * valid,RTCScene scene,struct RTCPointQuery8 * query,struct RTCPointQueryContext * context,RTCPointQueryFunction queryFunc,void ** userPtr)
```

Комментарий исходника

```
Perform a closest point query with a packet of 4 points with the scene.
```

<a id="sym-1830881"></a>

## rtcPointQuery16

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_scene.h, строка 157 · prototype

```
RTC_API bool rtcPointQuery16(const int * valid,RTCScene scene,struct RTCPointQuery16 * query,struct RTCPointQueryContext * context,RTCPointQueryFunction queryFunc,void ** userPtr)
```

Комментарий исходника

```
Perform a closest point query with a packet of 4 points with the scene.
```

<a id="sym-1830882"></a>

## rtcIntersect1

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_scene.h, строка 161 · prototype

```
RTC_SYCL_API void rtcIntersect1(RTCScene scene,struct RTCRayHit * rayhit,struct RTCIntersectArguments * args RTC_OPTIONAL_ARGUMENT)
```

Комментарий исходника

```
Intersects a single ray with the scene.
```

<a id="sym-1830883"></a>

## rtcIntersect4

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_scene.h, строка 164 · prototype

```
RTC_API void rtcIntersect4(const int * valid,RTCScene scene,struct RTCRayHit4 * rayhit,struct RTCIntersectArguments * args RTC_OPTIONAL_ARGUMENT)
```

Комментарий исходника

```
Intersects a packet of 4 rays with the scene.
```

<a id="sym-1830884"></a>

## rtcIntersect8

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_scene.h, строка 167 · prototype

```
RTC_API void rtcIntersect8(const int * valid,RTCScene scene,struct RTCRayHit8 * rayhit,struct RTCIntersectArguments * args RTC_OPTIONAL_ARGUMENT)
```

Комментарий исходника

```
Intersects a packet of 8 rays with the scene.
```

<a id="sym-1830885"></a>

## rtcIntersect16

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_scene.h, строка 170 · prototype

```
RTC_API void rtcIntersect16(const int * valid,RTCScene scene,struct RTCRayHit16 * rayhit,struct RTCIntersectArguments * args RTC_OPTIONAL_ARGUMENT)
```

Комментарий исходника

```
Intersects a packet of 16 rays with the scene.
```

<a id="sym-1830886"></a>

## rtcForwardIntersect1

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_scene.h, строка 174 · prototype

```
RTC_SYCL_API void rtcForwardIntersect1(const struct RTCIntersectFunctionNArguments * args,RTCScene scene,struct RTCRay * ray,unsigned int instID)
```

Комментарий исходника

```
Forwards ray inside user geometry callback.
```

<a id="sym-1830887"></a>

## rtcForwardIntersect1Ex

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_scene.h, строка 177 · prototype

```
RTC_SYCL_API void rtcForwardIntersect1Ex(const struct RTCIntersectFunctionNArguments * args,RTCScene scene,struct RTCRay * ray,unsigned int instID,unsigned int instPrimID)
```

Комментарий исходника

```
Forwards ray inside user geometry callback. Extended to handle instance arrays using instPrimID parameter.
```

<a id="sym-1830888"></a>

## rtcForwardIntersect4

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_scene.h, строка 180 · prototype

```
RTC_API void rtcForwardIntersect4(const int * valid,const struct RTCIntersectFunctionNArguments * args,RTCScene scene,struct RTCRay4 * ray,unsigned int instID)
```

Комментарий исходника

```
Forwards ray packet of size 4 inside user geometry callback.
```

<a id="sym-1830889"></a>

## rtcForwardIntersect4Ex

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_scene.h, строка 183 · prototype

```
RTC_API void rtcForwardIntersect4Ex(const int * valid,const struct RTCIntersectFunctionNArguments * args,RTCScene scene,struct RTCRay4 * ray,unsigned int instID,unsigned int primInstID)
```

Комментарий исходника

```
Forwards ray packet of size 4 inside user geometry callback. Extended to handle instance arrays using instPrimID parameter.
```

<a id="sym-1830890"></a>

## rtcForwardIntersect8

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_scene.h, строка 186 · prototype

```
RTC_API void rtcForwardIntersect8(const int * valid,const struct RTCIntersectFunctionNArguments * args,RTCScene scene,struct RTCRay8 * ray,unsigned int instID)
```

Комментарий исходника

```
Forwards ray packet of size 8 inside user geometry callback.
```

<a id="sym-1830891"></a>

## rtcForwardIntersect8Ex

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_scene.h, строка 189 · prototype

```
RTC_API void rtcForwardIntersect8Ex(const int * valid,const struct RTCIntersectFunctionNArguments * args,RTCScene scene,struct RTCRay8 * ray,unsigned int instID,unsigned int primInstID)
```

Комментарий исходника

```
Forwards ray packet of size 4 inside user geometry callback. Extended to handle instance arrays using instPrimID parameter.
```

<a id="sym-1830892"></a>

## rtcForwardIntersect16

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_scene.h, строка 192 · prototype

```
RTC_API void rtcForwardIntersect16(const int * valid,const struct RTCIntersectFunctionNArguments * args,RTCScene scene,struct RTCRay16 * ray,unsigned int instID)
```

Комментарий исходника

```
Forwards ray packet of size 16 inside user geometry callback.
```

<a id="sym-1830893"></a>

## rtcForwardIntersect16Ex

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_scene.h, строка 195 · prototype

```
RTC_API void rtcForwardIntersect16Ex(const int * valid,const struct RTCIntersectFunctionNArguments * args,RTCScene scene,struct RTCRay16 * ray,unsigned int instID,unsigned int primInstID)
```

Комментарий исходника

```
Forwards ray packet of size 4 inside user geometry callback. Extended to handle instance arrays using instPrimID parameter.
```

<a id="sym-1830894"></a>

## rtcOccluded1

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_scene.h, строка 199 · prototype

```
RTC_SYCL_API void rtcOccluded1(RTCScene scene,struct RTCRay * ray,struct RTCOccludedArguments * args RTC_OPTIONAL_ARGUMENT)
```

Комментарий исходника

```
Tests a single ray for occlusion with the scene.
```

<a id="sym-1830895"></a>

## rtcOccluded4

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_scene.h, строка 202 · prototype

```
RTC_API void rtcOccluded4(const int * valid,RTCScene scene,struct RTCRay4 * ray,struct RTCOccludedArguments * args RTC_OPTIONAL_ARGUMENT)
```

Комментарий исходника

```
Tests a packet of 4 rays for occlusion occluded with the scene.
```

<a id="sym-1830896"></a>

## rtcOccluded8

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_scene.h, строка 205 · prototype

```
RTC_API void rtcOccluded8(const int * valid,RTCScene scene,struct RTCRay8 * ray,struct RTCOccludedArguments * args RTC_OPTIONAL_ARGUMENT)
```

Комментарий исходника

```
Tests a packet of 8 rays for occlusion with the scene.
```

<a id="sym-1830897"></a>

## rtcOccluded16

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_scene.h, строка 208 · prototype

```
RTC_API void rtcOccluded16(const int * valid,RTCScene scene,struct RTCRay16 * ray,struct RTCOccludedArguments * args RTC_OPTIONAL_ARGUMENT)
```

Комментарий исходника

```
Tests a packet of 16 rays for occlusion with the scene.
```

<a id="sym-1830898"></a>

## rtcForwardOccluded1

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_scene.h, строка 212 · prototype

```
RTC_SYCL_API void rtcForwardOccluded1(const struct RTCOccludedFunctionNArguments * args,RTCScene scene,struct RTCRay * ray,unsigned int instID)
```

Комментарий исходника

```
Forwards single occlusion ray inside user geometry callback.
```

<a id="sym-1830899"></a>

## rtcForwardOccluded1Ex

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_scene.h, строка 215 · prototype

```
RTC_SYCL_API void rtcForwardOccluded1Ex(const struct RTCOccludedFunctionNArguments * args,RTCScene scene,struct RTCRay * ray,unsigned int instID,unsigned int instPrimID)
```

Комментарий исходника

```
Forwards single occlusion ray inside user geometry callback. Extended to handle instance arrays using instPrimID parameter.
```

<a id="sym-1830900"></a>

## rtcForwardOccluded4

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_scene.h, строка 218 · prototype

```
RTC_API void rtcForwardOccluded4(const int * valid,const struct RTCOccludedFunctionNArguments * args,RTCScene scene,struct RTCRay4 * ray,unsigned int instID)
```

Комментарий исходника

```
Forwards occlusion ray packet of size 4 inside user geometry callback.
```

<a id="sym-1830901"></a>

## rtcForwardOccluded4Ex

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_scene.h, строка 221 · prototype

```
RTC_API void rtcForwardOccluded4Ex(const int * valid,const struct RTCOccludedFunctionNArguments * args,RTCScene scene,struct RTCRay4 * ray,unsigned int instID,unsigned int instPrimID)
```

Комментарий исходника

```
Forwards occlusion ray packet of size 4 inside user geometry callback. Extended to handle instance arrays using instPrimID parameter.
```

<a id="sym-1830902"></a>

## rtcForwardOccluded8

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_scene.h, строка 224 · prototype

```
RTC_API void rtcForwardOccluded8(const int * valid,const struct RTCOccludedFunctionNArguments * args,RTCScene scene,struct RTCRay8 * ray,unsigned int instID)
```

Комментарий исходника

```
Forwards occlusion ray packet of size 8 inside user geometry callback.
```

<a id="sym-1830903"></a>

## rtcForwardOccluded8Ex

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_scene.h, строка 227 · prototype

```
RTC_API void rtcForwardOccluded8Ex(const int * valid,const struct RTCOccludedFunctionNArguments * args,RTCScene scene,struct RTCRay8 * ray,unsigned int instID,unsigned int instPrimID)
```

Комментарий исходника

```
Forwards occlusion ray packet of size 8 inside user geometry callback. Extended to handle instance arrays using instPrimID parameter.
```

<a id="sym-1830904"></a>

## rtcForwardOccluded16

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_scene.h, строка 230 · prototype

```
RTC_API void rtcForwardOccluded16(const int * valid,const struct RTCOccludedFunctionNArguments * args,RTCScene scene,struct RTCRay16 * ray,unsigned int instID)
```

Комментарий исходника

```
Forwards occlusion ray packet of size 16 inside user geometry callback.
```

<a id="sym-1830905"></a>

## rtcForwardOccluded16Ex

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_scene.h, строка 233 · prototype

```
RTC_API void rtcForwardOccluded16Ex(const int * valid,const struct RTCOccludedFunctionNArguments * args,RTCScene scene,struct RTCRay16 * ray,unsigned int instID,unsigned int instPrimID)
```

Комментарий исходника

```
Forwards occlusion ray packet of size 16 inside user geometry callback. Extended to handle instance arrays using instPrimID parameter.
```

<a id="sym-1830906"></a>

## rtcCollide

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_scene.h, строка 241 · prototype

```
RTC_API void rtcCollide(RTCScene scene0,RTCScene scene1,RTCCollideFunc callback,void * userPtr)
```

Комментарий исходника

```
! Performs collision detection of two scenes
```

<a id="sym-1830907"></a>

## operator |

Source/ThirdParty/Intel/Embree/Deploy/embree-4.3.3/include/embree4/rtcore_scene.h, строка 246 · function

```
RTCSceneFlags operator |(RTCSceneFlags a,RTCSceneFlags b)
```

AST · строки 246–248

```
247 Возвращает (RTCSceneFlags)((size_t)a | (size_t)b)
```

<a id="sym-1830908"></a>

## INTCParamValue::Set

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 173 · function

```
void INTCParamValue::Set(uint32_t paramId,uint32_t val)
```

AST · строки 173–178

```
175 Записывает в id значение paramId
176 Записывает в value.u32 значение val
177 Записывает в type значение INTC_DEVICE_VALUE_TYPE_UINT32
```

<a id="sym-1830909"></a>

## INTCParamValue::Set

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 180 · function

```
void INTCParamValue::Set(uint32_t paramId,int32_t val)
```

AST · строки 180–185

```
182 Записывает в id значение paramId
183 Записывает в value.i32 значение val
184 Записывает в type значение INTC_DEVICE_VALUE_TYPE_INT32
```

<a id="sym-1830910"></a>

## INTCParamValue::Set

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 187 · function

```
void INTCParamValue::Set(uint32_t paramId,float val)
```

AST · строки 187–192

```
189 Записывает в id значение paramId
190 Записывает в value.f32 значение val
191 Записывает в type значение INTC_DEVICE_VALUE_TYPE_FLOAT
```

<a id="sym-1830911"></a>

## INTCParamValue::Set

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 194 · function

```
void INTCParamValue::Set(uint32_t paramId,uint64_t val)
```

AST · строки 194–199

```
196 Записывает в id значение paramId
197 Записывает в value.u64 значение val
198 Записывает в type значение INTC_DEVICE_VALUE_TYPE_UINT64
```

<a id="sym-1830912"></a>

## INTCParamValue::Set

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 201 · function

```
void INTCParamValue::Set(uint32_t paramId,void * ptr)
```

AST · строки 201–206

```
203 Записывает в id значение paramId
204 Записывает в value.ptr значение ptr
205 Записывает в type значение INTC_DEVICE_VALUE_TYPE_PTR
```

<a id="sym-1830913"></a>

## INTC_D3D11_BeginUAVOverlap

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 554 · prototype

```
HRESULT INTC_D3D11_BeginUAVOverlap(INTCExtensionContext * pExtensionContext)
```

Комментарий исходника

```

@brief BeginUAVOverlap marks the beginning point for disabling GPU synchronization between consecutive draws and dispatches that share UAV resources.
@param pExtensionContext A pointer to the extension context associated with the current Device.
```

<a id="sym-1830914"></a>

## INTC_D3D11_EndUAVOverlap

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 560 · prototype

```
HRESULT INTC_D3D11_EndUAVOverlap(INTCExtensionContext * pExtensionContext)
```

Комментарий исходника

```

@brief EndUAVOverlap marks the end point for disabling GPU synchronization between consecutive draws and dispatches that share UAV resources.
@param pExtensionContext A pointer to the extension context associated with the current Device.
```

<a id="sym-1830915"></a>

## INTC_D3D11_Begin_Retrieve_Resource_Handle

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 566 · prototype

```
HRESULT INTC_D3D11_Begin_Retrieve_Resource_Handle(INTCExtensionContext * pExtensionContext)
```

Комментарий исходника

```

@brief Begin_Retrieve_Resource_Handle marks the beginning point for retrieving the resource driver handle, it turns on the handle retrieval flag. flag off means no subsequent resource handle retrieval, thus no performance impact for normal resource creation flow.
@param pExtensionContext A pointer to the extension context associated with the current Device.
```

<a id="sym-1830916"></a>

## INTC_D3D11_End_Retrieve_Resource_Handle

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 572 · prototype

```
HRESULT INTC_D3D11_End_Retrieve_Resource_Handle(INTCExtensionContext * pExtensionContext)
```

Комментарий исходника

```

@brief End_Retrieve_Resource_Handle marks the end point for retrieving the resource driver handle, it writes the resource handle to the destination memory where the application provides.
@param pExtensionContext A pointer to the extension context associated with the current Device.
```

<a id="sym-1830917"></a>

## INTC_D3D11_MultiDrawInstancedIndirect

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 583 · prototype

```
void INTC_D3D11_MultiDrawInstancedIndirect(INTCExtensionContext * pExtensionContext,ID3D11DeviceContext * pDeviceContext,UINT drawCount,ID3D11Buffer * pBufferForArgs,UINT alignedByteOffsetForArgs,UINT byteStrideForArgs)
```

Комментарий исходника

```

@brief MultiDrawInstancedIndirect function submits multiple DrawInstancedIndirect in one call.
@param pExtensionContext A pointer to the extension context associated with the current Device.
@param pDeviceContext A pointer to the device context that will be used to generate rendering commands.
@param drawCount The number of draws.
@param pBufferForArgs Pointer to the Arguments Buffer.
@param alignedByteOffsetForArgs Offset into the Arguments Buffer.
@param byteStrideForArgs The stride between elements in the Argument Buffer.
```

<a id="sym-1830918"></a>

## INTC_D3D11_MultiDrawIndexedInstancedIndirect

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 599 · prototype

```
void INTC_D3D11_MultiDrawIndexedInstancedIndirect(INTCExtensionContext * pExtensionContext,ID3D11DeviceContext * pDeviceContext,UINT drawCount,ID3D11Buffer * pBufferForArgs,UINT alignedByteOffsetForArgs,UINT byteStrideForArgs)
```

Комментарий исходника

```

@brief MultiDrawIndexedInstancedIndirect function submits multiple DrawIndexedInstancedIndirect in one call.
@param pExtensionContext A pointer to the extension context associated with the current Device.
@param pDeviceContext A pointer to the device context that will be used to generate rendering commands.
@param drawCount The number of draws.
@param pBufferForArgs Pointer to the Arguments Buffer.
@param alignedByteOffsetForArgs Offset into the Arguments Buffer.
@param byteStrideForArgs The stride between elements in the Argument Buffer.
```

<a id="sym-1830919"></a>

## INTC_D3D11_MultiDrawInstancedIndirectCountIndirect

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 617 · prototype

```
void INTC_D3D11_MultiDrawInstancedIndirectCountIndirect(INTCExtensionContext * pExtensionContext,ID3D11DeviceContext * pDeviceContext,ID3D11Buffer * pBufferForDrawCount,UINT alignedByteOffsetForDrawCount,UINT maxCount,ID3D11Buffer * pBufferForArgs,UINT alignedByteOffsetForArgs,UINT byteStrideForArgs)
```

Комментарий исходника

```

@brief MultiDrawInstancedIndirect function submits multiple DrawInstancedIndirect in one call. The number of draws are passed using Draw Count Buffer. It must be less or equal the Max Count argument.
@param pExtensionContext A pointer to the extension context associated with the current Device.
@param pDeviceContext A pointer to the device context that will be used to generate rendering commands.
@param pBufferForDrawCount Buffer that contains the number of draws.
@param alignedByteOffsetForDrawCount Offset into the Draw Count Buffer.
@param maxCount Maximum count of draws generated by this call.
@param pBufferForArgs Pointer to the Arguments Buffer.
@param alignedByteOffsetForArgs Offset into the Arguments Buffer.
@param byteStrideForArgs The stride between elements in the Argument Buffer.
```

<a id="sym-1830920"></a>

## INTC_D3D11_MultiDrawIndexedInstancedIndirectCountIndirect

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 637 · prototype

```
void INTC_D3D11_MultiDrawIndexedInstancedIndirectCountIndirect(INTCExtensionContext * pExtensionContext,ID3D11DeviceContext * pDeviceContext,ID3D11Buffer * pBufferForDrawCount,UINT alignedByteOffsetForDrawCount,UINT maxCount,ID3D11Buffer * pBufferForArgs,UINT alignedByteOffsetForArgs,UINT byteStrideForArgs)
```

Комментарий исходника

```

@brief MultiDrawIndexedInstancedIndirect function submits multiple DrawInstancedIndirect in one call. The number of draws are passed using Draw Count Buffer. It must be less or equal the Max Count argument.
@param pExtensionContext A pointer to the extension context associated with the current Device.
@param pDeviceContext A pointer to the device context that will be used to generate rendering commands.
@param pBufferForDrawCount Buffer that contains the number of draws.
@param alignedByteOffsetForDrawCount Offset into the Draw Count Buffer.
@param maxCount Maximum count of draws generated by this call.
@param pBufferForArgs Pointer to the Arguments Buffer.
@param alignedByteOffsetForArgs Offset into the Arguments Buffer.
@param byteStrideForArgs The stride between elements in the Argument Buffer.
```

<a id="sym-1830921"></a>

## INTC_D3D11_SetDepthBounds

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 653 · prototype

```
void INTC_D3D11_SetDepthBounds(INTCExtensionContext * pExtensionContext,BOOL bEnable,FLOAT Min,FLOAT Max)
```

Комментарий исходника

```

@brief SetDepthBounds method enables you to change the depth bounds dynamically.
@param pExtensionContext A pointer to the extension context associated with the current Device.
@param bEnable Enable or disable depth bounds test.
@param Min Specifies the minimum depth bounds. The default value is 0. NaN values silently convert to 0.
@param Max Specifies the maximum depth bounds. The default value is 1. NaN values silently convert to 0.
```

<a id="sym-1830922"></a>

## INTC_D3D11_CreateTexture2D

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 665 · prototype

```
HRESULT INTC_D3D11_CreateTexture2D(INTCExtensionContext * pExtensionContext,const INTC_D3D11_TEXTURE2D_DESC * pDesc,const D3D11_SUBRESOURCE_DATA * pInitialData,ID3D11Texture2D ** ppTexture2D)
```

Комментарий исходника

```

@brief Create an array of 2D textures. Supported extensions: Emulated64bitTypedAtomics - Enable usage of 64bit Typed Atomics on a texture created.
@param pExtensionContext A pointer to the extension context associated with the current Device.
@param pDesc A pointer to a INTC_D3D11_TEXTURE2D_DESC structure that describes a 2D texture resource.
@param pInitialData A pointer to an array of D3D11_SUBRESOURCE_DATA structures that describe subresources for the 2D texture resource.
@param ppTexture2D A pointer to a buffer that receives a pointer to a ID3D11Texture2D interface for the created texture.
```

<a id="sym-1830923"></a>

## INTC_D3D12_CreateCommandQueue

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 685 · prototype

```
HRESULT INTC_D3D12_CreateCommandQueue(INTCExtensionContext * pExtensionContext,const INTC_D3D12_COMMAND_QUEUE_DESC * pDesc,REFIID riid,void ** ppCommandQueue)
```

Комментарий исходника

```

@brief Creates a command queue.
@param pExtensionContext A pointer to the extension context associated with the current Device.
@param pDesc A pointer to a D3D12_COMPUTE_PIPELINE_STATE_DESC structure that describes compute pipeline state.
@param riid The globally unique identifier (GUID) for the command queue interface.
@param ppCommandQueue A pointer to a memory block that receives a pointer to the ID3D12CommandQueue interface for the command queue.
```

<a id="sym-1830924"></a>

## INTC_D3D12_CreateComputePipelineState

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 697 · prototype

```
HRESULT INTC_D3D12_CreateComputePipelineState(INTCExtensionContext * pExtensionContext,const INTC_D3D12_COMPUTE_PIPELINE_STATE_DESC * pDesc,REFIID riid,void ** ppPipelineState)
```

Комментарий исходника

```

@brief Creates a compute pipeline state object.
@param pExtensionContext A pointer to the extension context associated with the current Device.
@param pDesc A pointer to a D3D12_COMPUTE_PIPELINE_STATE_DESC structure that describes compute pipeline state.
@param riid The globally unique identifier (GUID) for the pipeline state interface.
@param ppPipelineState A pointer to a memory block that receives a pointer to the ID3D12PipelineState interface for the pipeline state object.
```

<a id="sym-1830925"></a>

## INTC_D3D12_CreateReservedResource

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 711 · prototype

```
HRESULT INTC_D3D12_CreateReservedResource(INTCExtensionContext * pExtensionContext,const INTC_D3D12_RESOURCE_DESC * pDesc,D3D12_RESOURCE_STATES InitialState,const D3D12_CLEAR_VALUE * pOptimizedClearValue,REFIID riid,void ** ppvResource)
```

Комментарий исходника

```

@brief Creates a resource that is reserved, which is not yet mapped to any pages in a heap.
@param pExtensionContext A pointer to the extension context associated with the current Device.
@param pDesc A pointer to a overridden D3D12_RESOURCE_DESC structure that describes the resource.
@param InitialState The initial state of the resource, as a bitwise-OR'd combination of D3D12_RESOURCE_STATES enumeration constants.
@param pOptimizedClearValue Specifies a D3D12_CLEAR_VALUE that describes the default value for a clear color.
@param riid The globally unique identifier (GUID) for the resource interface.
@param ppvResource A pointer to a memory block that receives a pointer to the resource.
```

<a id="sym-1830926"></a>

## INTC_D3D12_CreateCommittedResource

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 729 · prototype

```
HRESULT INTC_D3D12_CreateCommittedResource(INTCExtensionContext * pExtensionContext,const D3D12_HEAP_PROPERTIES * pHeapProperties,D3D12_HEAP_FLAGS HeapFlags,const INTC_D3D12_RESOURCE_DESC_0001 * pDesc,D3D12_RESOURCE_STATES InitialResourceState,const D3D12_CLEAR_VALUE * pOptimizedClearValue,REFIID riidResource,void ** ppvResource)
```

Комментарий исходника

```

@brief Creates both a resource and an implicit heap, such that the heap is big enough to contain the entire resource and the resource is mapped to the heap.
@param pExtensionContext A pointer to a D3D12_HEAP_PROPERTIES structure that provides properties for the resource's heap.
@param pHeapProperties A pointer to the ID3D12Heap interface that represents the heap in which the resource is placed.
@param HeapFlags The offset, in bytes, to the resource.
@param pDesc A pointer to a overridden D3D12_RESOURCE_DESC structure that describes the resource.
@param InitialResourceState The initial state of the resource, as a bitwise-OR'd combination of D3D12_RESOURCE_STATES enumeration constants.
@param pOptimizedClearValue Specifies a D3D12_CLEAR_VALUE that describes the default value for a clear color.
@param riidResource The globally unique identifier (GUID) for the resource interface.
@param ppvResource A pointer to memory that receives the requested interface pointer to the created resource object.
```

<a id="sym-1830927"></a>

## INTC_D3D12_CreateCommittedResource1

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 749 · prototype

```
HRESULT INTC_D3D12_CreateCommittedResource1(INTCExtensionContext * pExtensionContext,const D3D12_HEAP_PROPERTIES * pHeapProperties,D3D12_HEAP_FLAGS HeapFlags,const INTC_D3D12_RESOURCE_DESC_0002 * pDesc,D3D12_RESOURCE_STATES InitialResourceState,const D3D12_CLEAR_VALUE * pOptimizedClearValue,REFIID riidResource,void ** ppvResource)
```

Комментарий исходника

```

@brief Creates both a resource and an implicit heap, such that the heap is big enough to contain the entire resource and the resource is mapped to the heap.
@param pExtensionContext A pointer to the extension context associated with the current Device.
@param pHeapProperties A pointer to the ID3D12Heap interface that represents the heap in which the resource is placed.
@param HeapFlags The offset, in bytes, to the resource.
@param pDesc A pointer to a overridden D3D12_RESOURCE_DESC structure that describes the resource.
@param InitialResourceState The initial state of the resource, as a bitwise-OR'd combination of D3D12_RESOURCE_STATES enumeration constants.
@param pOptimizedClearValue Specifies a D3D12_CLEAR_VALUE that describes the default value for a clear color.
@param riidResource The globally unique identifier (GUID) for the resource interface.
@param ppvResource A pointer to memory that receives the requested interface pointer to the created resource object.
```

<a id="sym-1830928"></a>

## INTC_D3D12_CreateHeap

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 765 · prototype

```
HRESULT INTC_D3D12_CreateHeap(INTCExtensionContext * pExtensionContext,const INTC_D3D12_HEAP_DESC * pDesc,REFIID riid,void ** ppvHeap)
```

Комментарий исходника

```

@brief Creates a heap.
@param pExtensionContext A pointer to the extension context associated with the current Device.
@param pDesc A pointer to a overridden D3D12_HEAP_DESC structure that describes the heap.
@param riid The globally unique identifier (GUID) for the heap interface.
@param ppvHeap A pointer to a memory block that receives a pointer to the heap.
```

<a id="sym-1830929"></a>

## INTC_D3D12_CreatePlacedResource

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 781 · prototype

```
HRESULT INTC_D3D12_CreatePlacedResource(INTCExtensionContext * pExtensionContext,ID3D12Heap * pHeap,UINT64 HeapOffset,const INTC_D3D12_RESOURCE_DESC_0001 * pDesc,D3D12_RESOURCE_STATES InitialState,const D3D12_CLEAR_VALUE * pOptimizedClearValue,REFIID riid,void ** ppvResource)
```

Комментарий исходника

```

@brief Creates a resource that is placed in a specific heap.
@param pExtensionContext A pointer to the extension context associated with the current Device.
@param pHeap A pointer to the ID3D12Heap interface that represents the heap in which the resource is placed.
@param HeapOffset The offset, in bytes, to the resource.
@param pDesc A pointer to a overridden D3D12_RESOURCE_DESC structure that describes the resource.
@param InitialState The initial state of the resource, as a bitwise-OR'd combination of D3D12_RESOURCE_STATES enumeration constants.
@param pOptimizedClearValue Specifies a D3D12_CLEAR_VALUE that describes the default value for a clear color.
@param riid The globally unique identifier (GUID) for the resource interface.
@param ppvResource A pointer to a memory block that receives a pointer to the resource.
```

<a id="sym-1830930"></a>

## INTC_D3D12_CreateHostRTASResource

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 798 · prototype

```
HRESULT INTC_D3D12_CreateHostRTASResource(INTCExtensionContext * pExtensionContext,size_t SizeInBytes,DWORD Flags,REFIID riidResource,void ** ppvResource)
```

Комментарий исходника

```

@brief Constructs a buffer resource suitable for storing raytracing acceleration structures build on the host.
@param pExtensionContext A pointer to the extension context associated with the current Device.
@param SizeInBytes Size of the resource, in bytes.
@param Flags Reserved, must be zero.
@param riidResource Interface id for the returned resource.
@param ppvResource Pointer to a pointer which is set to the output resource.
```

<a id="sym-1830931"></a>

## INTC_D3D12_BuildRaytracingAccelerationStructure_Host

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 811 · prototype

```
void INTC_D3D12_BuildRaytracingAccelerationStructure_Host(INTCExtensionContext * pExtensionContext,const D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_DESC * pDesc,const D3D12_GPU_VIRTUAL_ADDRESS * pInstanceGPUVAs,UINT NumInstances)
```

Комментарий исходника

```

@brief Builds an acceleration structure on the host timeline.
@param pExtensionContext A pointer to the extension context associated with the current Device.
@param pDesc An acceleration structure description. All GPUVA fields contained in the description are interpreted as host pointers cast to uintptr_t.
@param pInstanceGPUVAs For a top-level AS, this contains the GPUVA of the bottom-level AS for each instance which will be used for ray traversal.
@param NumInstances Number of addresses in 'pInstanceGPUVAs'.
```

<a id="sym-1830932"></a>

## INTC_D3D12_CopyRaytracingAccelerationStructure_Host

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 823 · prototype

```
void INTC_D3D12_CopyRaytracingAccelerationStructure_Host(INTCExtensionContext * pExtensionContext,void * DestAccelerationStructureData,const void * SourceAccelerationStructureData,D3D12_RAYTRACING_ACCELERATION_STRUCTURE_COPY_MODE Mode)
```

Комментарий исходника

```

@brief Copies an acceleration structure on the host timeline.
@param pExtensionContext A pointer to the extension context associated with the current Device.
@param DestAccelerationStructureData Pointer to destination AS. Must point into a mapped Host RTAS resource.
@param SourceAccelerationStructureData Pointer to source AS. Must point into a mapped Host RTAS resource.
@param Mode See DXR spec.
```

<a id="sym-1830933"></a>

## INTC_D3D12_EmitRaytracingAccelerationStructurePostbuildInfo_Host

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 835 · prototype

```
void INTC_D3D12_EmitRaytracingAccelerationStructurePostbuildInfo_Host(INTCExtensionContext * pExtensionContext,D3D12_RAYTRACING_ACCELERATION_STRUCTURE_POSTBUILD_INFO_TYPE InfoType,void * DestBuffer,const void * SourceRTAS)
```

Комментарий исходника

```

@brief Retrieves post-build info for a host-built AS on the host timeline.
@param pExtensionContext A pointer to the extension context associated with the current Device.
@param InfoType See DXR spec.
@param DestBuffer Pointer to output structure (see DXR spec).
@param SourceRTAS Pointer to source RTAS. Must lie within a Host rtas resource.
```

<a id="sym-1830934"></a>

## INTC_D3D12_GetRaytracingAccelerationStructurePrebuildInfo_Host

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 846 · prototype

```
void INTC_D3D12_GetRaytracingAccelerationStructurePrebuildInfo_Host(INTCExtensionContext * pExtensionContext,const D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_INPUTS * pDesc,D3D12_RAYTRACING_ACCELERATION_STRUCTURE_PREBUILD_INFO * pInfo)
```

Комментарий исходника

```

@brief Retrieves pre-build info for a host-built AS.
@param pExtensionContext A pointer to the extension context associated with the current Device.
@param pDesc See DXR spec.
@param pInfo See DXR spec. This function gives the AS and scratch sizes for a host-built AS, which might not match the device-built equivalents.
```

<a id="sym-1830935"></a>

## INTC_D3D12_TransferHostRTAS

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 858 · prototype

```
void INTC_D3D12_TransferHostRTAS(INTCExtensionContext * pExtensionContext,ID3D12GraphicsCommandList * pCommandList,D3D12_GPU_VIRTUAL_ADDRESS DestAccelerationStructureData,D3D12_GPU_VIRTUAL_ADDRESS SrcAccelerationStructureData,D3D12_RAYTRACING_ACCELERATION_STRUCTURE_COPY_MODE Mode)
```

Комментарий исходника

```

@brief Copy host-built acceleration structures to/from device memory on the GPU timeline.
@param pExtensionContext A pointer to the extension context associated with the current Device.
@param pCommandList A command list to receive copy commands.
@param DestAccelerationStructureData GPU address of destination.
@param SrcAccelerationStructureData GPU address of source.
@param Mode See DXR spec. At least one of Dest and Src must be a Host RTAS resource. The other must be a conventional DXR acceleration structure buffer.
```

<a id="sym-1830936"></a>

## INTC_D3D12_SetDriverEventMetadata

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 870 · prototype

```
void INTC_D3D12_SetDriverEventMetadata(INTCExtensionContext * pExtensionContext,ID3D12GraphicsCommandList * pCommandList,UINT64 Metadata)
```

Комментарий исходника

```

@brief Set Metadata associated with the CommandList.
@param pExtensionContext A pointer to the extension context associated with the current Device.
@param pCommandList A command list to set metadata.
@param Metadata Metadata.
```

<a id="sym-1830937"></a>

## INTC_D3D12_QueryCpuVisibleVidmem

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 880 · prototype

```
void INTC_D3D12_QueryCpuVisibleVidmem(INTCExtensionContext * pExtensionContext,UINT64 * pTotalBytes,UINT64 * pFreeBytes)
```

Комментарий исходника

```

@brief Queries total number of bytes and number of free bytes in CPU visible local memory.
@param pExtensionContext A pointer to the extension context associated with the current Device.
@param pTotalBytes A pointer to total number of bytes in CPU visible vidmem.
@param pFreeBytes A pointer to number of free bytes in CPU visible vidmem.
```

<a id="sym-1830938"></a>

## INTC_D3D12_CreateStateObject

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 891 · prototype

```
HRESULT INTC_D3D12_CreateStateObject(INTCExtensionContext * pExtensionContext,const INTC_D3D12_STATE_OBJECT_DESC * pDesc,REFIID riid,void ** ppPipelineState)
```

Комментарий исходника

```

@brief Creates an ID3D12StateObject.
@param pExtensionContext A pointer to the extension context associated with the current Device.
@param pDesc The description of the state object to create.
@param riid The GUID of the interface to create.
@param ppPipelineState The returned Raytracing pipeline state object.
```

<a id="sym-1830939"></a>

## INTC_D3D12_BuildRaytracingAccelerationStructure

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 905 · prototype

```
void INTC_D3D12_BuildRaytracingAccelerationStructure(INTCExtensionContext * pExtensionContext,ID3D12GraphicsCommandList * pCommandList,const D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_DESC * pDesc,UINT NumPostbuildInfoDescs,const D3D12_RAYTRACING_ACCELERATION_STRUCTURE_POSTBUILD_INFO_DESC * pPostbuildInfoDescs,const INTC_D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_DESC_INSTANCE_COMPARISON_DATA * pComparisonDataDesc)
```

Комментарий исходника

```

@brief Performs a raytracing acceleration structure build on the GPU.
@param pExtensionContext A pointer to the extension context associated with the current Device.
@param pCommandList A command list to build acceleration structure.
@param pDesc Description of the acceleration structure to build.
@param NumPostbuildInfoDescs Size of the pPostbuildInfoDescs array.
@param pPostbuildInfoDescs Optional array of descriptions for post-build info to generate describing properties of the acceleration structure that was built.
@param pComparisonDataDesc Description of the comparison data.
```

<a id="sym-1830940"></a>

## INTC_D3D12_GetRaytracingAccelerationStructurePrebuildInfo

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 919 · prototype

```
void INTC_D3D12_GetRaytracingAccelerationStructurePrebuildInfo(INTCExtensionContext * pExtensionContext,const D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_INPUTS * pDesc,D3D12_RAYTRACING_ACCELERATION_STRUCTURE_PREBUILD_INFO * pInfo,const INTC_D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_DESC_INSTANCE_COMPARISON_DATA * pComparisonDataDesc)
```

Комментарий исходника

```

@brief Query the driver for resource requirements to build an acceleration structure.
@param pExtensionContext A pointer to the extension context associated with the current Device.
@param pDesc Description of the acceleration structure build.
@param pInfo The result of the query.
@param pComparisonDataDesc Description of the comparison data.
```

<a id="sym-1830941"></a>

## INTC_D3D12_SetFeatureSupport

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 929 · prototype

```
HRESULT INTC_D3D12_SetFeatureSupport(INTCExtensionContext * pExtensionContext,INTC_D3D12_FEATURE * pFeature)
```

Комментарий исходника

```

@brief Sets feature support.
@param pExtensionContext A pointer to the extension context associated with the current Device.
@param pFeature Pointer to the feature to be set.
```

<a id="sym-1830942"></a>

## INTC_D3D12_GetResourceAllocationInfo

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 939 · prototype

```
D3D12_RESOURCE_ALLOCATION_INFO INTC_D3D12_GetResourceAllocationInfo(INTCExtensionContext * pExtensionContext,UINT visibleMask,UINT numResourceDescs,const INTC_D3D12_RESOURCE_DESC_0001 * pResourceDescs)
```

Комментарий исходника

```

@brief Gets the size and alignment of memory required for a collection of resources on this adapter.
@param pExtensionContext A pointer to the extension context associated with the current Device.
@param visibleMask For single-GPU operation, set this to zero. If there are multiple GPU nodes, set bits to identify the nodes (the device's physical adapters). Each bit in the mask corresponds to a single node.
@param numResourceDescs The number of resource descriptors in the pResourceDescs array.
@param pResourceDescs A pointer to a overridden D3D12_RESOURCE_DESC structure that describes the resource.
```

<a id="sym-1830943"></a>

## INTC_D3D12_CheckFeatureSupport

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 951 · prototype

```
HRESULT INTC_D3D12_CheckFeatureSupport(INTCExtensionContext * pExtensionContext,INTC_D3D12_FEATURES Feature,void * pFeatureSupportData,UINT FeatureSupportDataSize)
```

Комментарий исходника

```

@brief Gets information about the features that are supported by the current graphics driver.
@param pExtensionContext A pointer to the extension context associated with the current Device.
@param Feature A constant from the D3D12_FEATURES enumeration describing the feature(s) that you want to query for support.
@param pFeatureSupportData A pointer to a data structure that corresponds to the value of the Feature parameter. To determine the corresponding data structure for each constant, see INTC_D3D12_FEATURES.
@param FeatureSupportDataSize The size of the structure pointed to by the pFeatureSupportData parameter.
```

<a id="sym-1830944"></a>

## INTC_D3D12_AddShaderBinariesPath

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 961 · prototype

```
HRESULT INTC_D3D12_AddShaderBinariesPath(INTCExtensionContext * pExtensionContext,const wchar_t * filePath)
```

Комментарий исходника

```

@brief Sets a custom shader binary file path.
@param pExtensionContext A pointer to the extension context associated with the current Device.
@param filePath Path to a pre-built shader binary file.
```

<a id="sym-1830945"></a>

## INTC_D3D12_RemoveShaderBinariesPath

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 969 · prototype

```
HRESULT INTC_D3D12_RemoveShaderBinariesPath(INTCExtensionContext * pExtensionContext,const wchar_t * filePath)
```

Комментарий исходника

```

@brief Removes a custom shader binary file path.
@param pExtensionContext A pointer to the extension context associated with the current Device.
@param filePath Path to a pre-built shader binary file.
```

<a id="sym-1830946"></a>

## INTC_D3D12_SetApplicationInfo

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 976 · prototype

```
HRESULT INTC_D3D12_SetApplicationInfo(INTCExtensionAppInfo1 * pExtensionAppInfo)
```

Комментарий исходника

```

@brief Register Application Info in the graphics driver.
@param pExtensionAppInfo Application Info to be passed to the driver.
```

<a id="sym-1830947"></a>

## INTC_D3D12_SetNumGeneratedFrames

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 983 · prototype

```
HRESULT INTC_D3D12_SetNumGeneratedFrames(INTCExtensionContext * pExtensionContext,UINT NumFrames)
```

Комментарий исходника

```

@brief Internal use - Sets NumFrames which notifies Display how many generated frames should be paced during next Present calls.
@param pExtensionContext A pointer to the extension context associated with the current Device.
@param NumFrames Number of generated frames that Display should pace.
```

<a id="sym-1830948"></a>

## INTC_D3D12_SetPresentSequenceNumber

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 991 · prototype

```
HRESULT INTC_D3D12_SetPresentSequenceNumber(INTCExtensionContext * pExtensionContext,UINT PresentSequenceNumber)
```

Комментарий исходника

```

@brief Internal use - Sets PresentSequenceNumber which allows application and driver to establish mapping between present calls and entries returned by INTC_D3D12_GetDisplayTelemetry.
@param pExtensionContext A pointer to the extension context associated with the current Device.
@param PresentSequenceNumber Next Present's sequence number passed from an application to the driver.
```

<a id="sym-1830949"></a>

## INTC_D3D12_GetDisplayTelemetry

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 1000 · prototype

```
HRESULT INTC_D3D12_GetDisplayTelemetry(INTCExtensionContext * pExtensionContext,void * pTelemetryData,UINT size)
```

Комментарий исходника

```

@brief Internal use - Queries the driver for the current display telemetry data. The telemetry contains timing information about previous Present calls, presentation mode used and future vsync interval information.
@param pExtensionContext A pointer to the extension context associated with the current Device.
@param pTelemetryData A pointer to memory allocated by application where the driver will write the telemetry data.
@param size Size of memory allocated by the caller for telemetry data.
```

<a id="sym-1830950"></a>

## INTC_D3D12_GetLatencyReductionStatus

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 1009 · prototype

```
HRESULT INTC_D3D12_GetLatencyReductionStatus(INTCExtensionContext * pExtensionContext,INTC_D3D12_LATENCY_REDUCTION_STATUS * pLatencyReductionStatus)
```

Комментарий исходника

```

@brief Internal use - Query Latency Reduction status.
@param pExtensionContext A pointer to the extension context associated with the current Device.
@param pLatencyReductionStatus A pointer to INTC_D3D12_LATENCY_REDUCTION_STATUS structure.
```

<a id="sym-1830951"></a>

## INTC_D3D12_LatencyReductionExt

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 1020 · prototype

```
HRESULT INTC_D3D12_LatencyReductionExt(INTCExtensionContext * pExtensionContext,uint32_t version,BOOL latencyReductionEnabled,BOOL renderSubmitTimingsEnabled,uint32_t timingSlots)
```

Комментарий исходника

```

@brief Internal use - Control Latency Reduction.
@param pExtensionContext A pointer to the extension context associated with the current Device.
@param version Requested Latency Reduction version.
@param latencyReductionEnabled Enable or disable Latency Reduction.
@param renderSubmitTimingsEnabled Enable or disable Render Submit Timings.
@param timingSlots Number of timing slots in the buffers.
```

<a id="sym-1830952"></a>

## INTC_D3D12_LatencyReductionGetRenderSubmitTimingsBuffers

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 1032 · prototype

```
HRESULT INTC_D3D12_LatencyReductionGetRenderSubmitTimingsBuffers(INTCExtensionContext * pExtensionContext,void ** ppRenderSubmitCpuTimings,void ** ppRenderSubmitGpuTimings)
```

Комментарий исходника

```

@brief Internal use - Retrieves buffers for render submit timings.
@param pExtensionContext A pointer to the extension context associated with the current Device.
@param ppRenderSubmitCpuTimings A pointer to pointer to the buffer that will receive CPU timings.
@param ppRenderSubmitGpuTimings A pointer to pointer to the buffer that will receive GPU timings.
```

<a id="sym-1830953"></a>

## INTC_D3D12_RenderSubmitStart

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 1041 · prototype

```
HRESULT INTC_D3D12_RenderSubmitStart(INTCExtensionContext * pExtensionContext,uint32_t frameId)
```

Комментарий исходника

```

@brief Internal use - Starts render submit detection.
@param pExtensionContext A pointer to the extension context associated with the current Device.
@param frameId Frame ID used in the current Render Submit detection.
```

<a id="sym-1830954"></a>

## INTC_D3D12_GetCommandListHandle

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 1049 · prototype

```
uint64_t INTC_D3D12_GetCommandListHandle(INTCExtensionContext * pExtensionContext,void * pCommandList)
```

Комментарий исходника

```

@brief Obtains an Graphics Extensions CommandListHandle associated with the D3D12 CommandList Object.
@param pExtensionContext A pointer to the extension context associated with the current Device.
@param pCommandList Pointer to the D3D12 CommandList Object.
```

<a id="sym-1830955"></a>

## INTC_D3D12_SetEventMarker

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 1060 · prototype

```
void INTC_D3D12_SetEventMarker(INTCExtensionContext * pExtensionContext,ID3D12GraphicsCommandList * pCommandList,uint32_t eventType,const void * marker,uint32_t markerSize)
```

Комментарий исходника

```

@brief Places a marker in the Command List. Markers (breadcrumbs) are then decoded in the GPU crash dump.
@param pExtensionContext A pointer to the extension context associated with the current Device.
@param pCommandList A command list to set the event marker.
@param eventType The type of the event marker.
@param marker The marker data.
@param markerSize The size of the marker data.
```

<a id="sym-1830956"></a>

## INTC_D3D12_GetCurrentShaderHeapUsage

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 1071 · prototype

```
HRESULT INTC_D3D12_GetCurrentShaderHeapUsage(INTCExtensionContext * pExtensionContext,UINT64 * pShaderHeapUsage)
```

Комментарий исходника

```

@brief Returns the current shader heap usage.
@param pExtensionContext A pointer to the extension context associated with the current Device.
@param pShaderHeapUsage A pointer to a variable that receives the current shader heap usage in bytes.
```

<a id="sym-1830957"></a>

## INTC_D3D12_SetDeviceParams

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 1078 · prototype

```
HRESULT INTC_D3D12_SetDeviceParams(INTCDeviceParams * pDeviceParams)
```

Комментарий исходника

```

@brief Sets additional device information for the next/current D3D12 device.
@param pDeviceParams A pointer to a structure containing device params to be set.
```

<a id="sym-1830958"></a>

## INTC_D3D12_GetCachedBlob

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 1087 · prototype

```
HRESULT INTC_D3D12_GetCachedBlob(INTCExtensionContext * pExtensionContext,ID3D12PipelineState * pPipelineState,ID3DBlob ** ppBlob,INTC_D3D12_CACHED_BLOB_FLAGS flags)
```

Комментарий исходника

```

@brief Gets the cached blob representing the pipeline state.
@param pExtensionContext A pointer to the extension context associated with the current Device.
@param pPipelineState A pipeline state object.
@param ppBlob After this method returns, points to the cached blob representing the pipeline state.
@param flags Flags to specify the behavior of the method.
```

<a id="sym-1830959"></a>

## INTC_EnableGpuCrashDumps

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 1100 · prototype

```
HRESULT INTC_EnableGpuCrashDumps(INTC_GPU_CRASH_FLAGS flags,const INTC_CALLBACKS & callbacks,void * pPrivateData)
```

Комментарий исходника

```

@brief Enables Intel Breadcrumbs GPU crash dumps - should be called *before* device creation.
@param flags Flags to enable the crash dump.
@param callbacks Callbacks to be used for the crash dump.
@param pPrivateData Private data that can be associated with the crash dump.
```

<a id="sym-1830960"></a>

## INTC_IsGpuCrashDumpsEnabled

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 1107 · prototype

```
BOOL INTC_IsGpuCrashDumpsEnabled()
```

Комментарий исходника

```

@brief Used to determine if application GPU crash dumps are enabled.
```

<a id="sym-1830961"></a>

## INTC_DisableGpuCrashDumps

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 1111 · prototype

```
void INTC_DisableGpuCrashDumps()
```

Комментарий исходника

```

@brief Disables Intel Breadcrumbs GPU crash dumps.
```

<a id="sym-1830962"></a>

## INTC_GetGpuCrashDump

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 1116 · prototype

```
HRESULT INTC_GetGpuCrashDump(INTC_CRASHDUMP_STATUS & Status)
```

Комментарий исходника

```

@brief Checks the status of the GPU Crash Dump.
@param Status The status of the GPU Crash Dump.
```

<a id="sym-1830963"></a>

## INTC_DecodeGpuCrashDump

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 1123 · prototype

```
HRESULT INTC_DecodeGpuCrashDump(wchar_t * crashDump,uint32_t & crashDumpSize)
```

Комментарий исходника

```

@brief Decodes the GPU Crash Dump and generates a text with the crash dump information.
@param crashDump The string buffer that receives GPU Crash Dump decoded text.
@param crashDumpSize The size of the crash dump. If crashDump is NULL, this will return the size of the crash dump string required.
```

<a id="sym-1830964"></a>

## INTC_RetrieveGpuCrashDump

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 1130 · prototype

```
HRESULT INTC_RetrieveGpuCrashDump(INTC_CRASHDUMP_INFO * & pCrashDumpInfo)
```

Комментарий исходника

```

@brief Retrieves the GPU Crash Dump information in a structured format for further processing.
@param pCrashDumpInfo Pointer to the INTC_CRASHDUMP_INFO structure to be filled with the crash dump information.
```

<a id="sym-1830965"></a>

## INTC_LoadGpuCrashDump

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 1137 · prototype

```
HRESULT INTC_LoadGpuCrashDump(uint8_t * crashDump,uint32_t crashDumpSize)
```

Комментарий исходника

```

@brief Loads the binary GPU Crash Dump data.
@param crashDump The raw buffer that receives GPU Crash Dump data.
@param crashDumpSize The size of the crash dump. If crashDump is NULL, this will return the size of the crash dump buffer required.
```

<a id="sym-1830966"></a>

## INTC_D3D11_GetSupportedVersions

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 1152 · prototype

```
HRESULT INTC_D3D11_GetSupportedVersions(const ID3D11Device * pDevice,INTCExtensionVersion * pSupportedExtVersions,uint32_t * pSupportedExtVersionsCount)
```

Комментарий исходника

```

@brief Returns all Graphics Extensions interface versions supported on a current platform/driver/header file combination using D3D11 Device.
@param pDevice A pointer to the current D3D11 Device.
@param pSupportedExtVersions A pointer to the table of supported versions.
@param pSupportedExtVersionsCount A pointer to the variable that will hold the number of supported versions. Pointer is null if Init fails.
```

<a id="sym-1830967"></a>

## INTC_D3D11_CreateDeviceExtensionContext

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 1163 · prototype

```
HRESULT INTC_D3D11_CreateDeviceExtensionContext(const ID3D11Device * pDevice,INTCExtensionContext ** ppExtensionContext,INTCExtensionInfo * pExtensionInfo,INTCExtensionAppInfo * pExtensionAppInfo)
```

Комментарий исходника

```

@brief Creates D3D11 Graphics Extensions Device Context and returns ppfnExtensionContext Extension Context object and ppfnExtensionFuncs extension function pointers table. This function must be called prior to using extensions.
@param pDevice A pointer to the current Device.
@param ppExtensionContext A pointer to a pointer to the extension context associated with the current Device.
@param pExtensionInfo A pointer to the ExtensionInfo structure. The requestedExtensionVersion member must be set prior to calling this function. The remaining members are filled in with device info about the Intel GPU and info about the graphics driver version.
@param pExtensionAppInfo A pointer to the ExtensionAppInfo structure that can be optionally passed to the driver identifying application and engine.
```

<a id="sym-1830968"></a>

## INTC_D3D11_CreateDeviceExtensionContext1

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 1175 · prototype

```
HRESULT INTC_D3D11_CreateDeviceExtensionContext1(const ID3D11Device * pDevice,INTCExtensionContext ** ppExtensionContext,INTCExtensionInfo * pExtensionInfo,INTCExtensionAppInfo1 * pExtensionAppInfo)
```

Комментарий исходника

```

@brief Creates a device extension context for Direct3D 11.
@param pDevice A pointer to the Direct3D 11 device.
@param ppExtensionContext A pointer to a memory block that receives a pointer to the extension context.
@param pExtensionInfo A pointer to the extension information.
@param pExtensionAppInfo A pointer to the application-specific extension information.
```

<a id="sym-1830969"></a>

## INTC_D3D11_RegisterApplicationCallbacks

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 1184 · prototype

```
HRESULT INTC_D3D11_RegisterApplicationCallbacks(const INTC_D3D11_API_CALLBACKS * pCallbacks)
```

Комментарий исходника

```

@brief INTC_D3D11_RegisterApplicationCallbacks function sets the callback table for D3D11 API handlers. All registered callbacks will be called when the corresponding original API is called.
@param pCallbacks A pointer to a INTC_D3D12_API_CALLBACKS structure that registers the callbacks to D3D12 API handlers.
```

<a id="sym-1830970"></a>

## INTC_D3D12_GetSupportedVersions

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 1200 · prototype

```
HRESULT INTC_D3D12_GetSupportedVersions(const ID3D12Device * pDevice,INTCExtensionVersion * pSupportedExtVersions,uint32_t * pSupportedExtVersionsCount)
```

Комментарий исходника

```

@brief Returns all Graphics Extensions interface versions supported on a current platform/driver/header file combination using D3D12 Device.
@param pDevice A pointer to the current D3D11 Device.
@param pSupportedExtVersions A pointer to the table of supported versions.
@param pSupportedExtVersionsCount A pointer to the variable that will hold the number of supported versions. Pointer is null if Init fails.
```

<a id="sym-1830971"></a>

## INTC_D3D12_CreateDeviceExtensionContext

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 1211 · prototype

```
HRESULT INTC_D3D12_CreateDeviceExtensionContext(const ID3D12Device * pDevice,INTCExtensionContext ** ppExtensionContext,INTCExtensionInfo * pExtensionInfo,INTCExtensionAppInfo * pExtensionAppInfo)
```

Комментарий исходника

```

@brief Creates D3D12 Graphics Extensions Device Context and returns ppfnExtensionContext Extension Context object and ppfnExtensionFuncs extension function pointers table. This function must be called prior to using extensions.
@param pDevice A pointer to the current Device.
@param ppExtensionContext A pointer to a pointer to the extension context associated with the current Device.
@param pExtensionInfo A pointer to the ExtensionInfo structure. The requestedExtensionVersion member must be set prior to calling this function. The remaining members are filled in with device info about the Intel GPU and info about the graphics driver version.
@param pExtensionAppInfo A pointer to the ExtensionAppInfo structure that can be optionally passed to the driver identifying application and engine.
```

<a id="sym-1830972"></a>

## INTC_D3D12_CreateDeviceExtensionContext1

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 1223 · prototype

```
HRESULT INTC_D3D12_CreateDeviceExtensionContext1(const ID3D12Device * pDevice,INTCExtensionContext ** ppExtensionContext,INTCExtensionInfo * pExtensionInfo,INTCExtensionAppInfo1 * pExtensionAppInfo)
```

Комментарий исходника

```

@brief Creates D3D12 Graphics Extensions Device Context and returns ppfnExtensionContext Extension Context object and ppfnExtensionFuncs extension function pointers table. This function must be called prior to using extensions.
@param pDevice A pointer to the current Device.
@param ppExtensionContext A pointer to a pointer to the extension context associated with the current Device.
@param pExtensionInfo A pointer to the ExtensionInfo structure. The requestedExtensionVersion member must be set prior to calling this function. The remaining members are filled in with device info about the Intel GPU and info about the graphics driver version.
@param pExtensionAppInfo A pointer to the ExtensionAppInfo1 structure that can optionally be used in the driver to identify workload.
```

<a id="sym-1830973"></a>

## INTC_D3D12_CreateDeviceExtensionContext2

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 1235 · prototype

```
HRESULT INTC_D3D12_CreateDeviceExtensionContext2(const ID3D12Device * pDevice,INTCExtensionContext ** ppExtensionContext,INTCExtensionInfo1 * pExtensionInfo,INTCExtensionAppInfo1 * pExtensionAppInfo)
```

Комментарий исходника

```

@brief Creates D3D12 Graphics Extensions Device Context and returns ppfnExtensionContext Extension Context object and ppfnExtensionFuncs extension function pointers table. This function must be called prior to using extensions.
@param pDevice A pointer to the current Device.
@param ppExtensionContext A pointer to a pointer to the extension context associated with the current Device.
@param pExtensionInfo A pointer to the ExtensionInfo structure. The requestedExtensionVersion member must be set prior to calling this function. The remaining members are filled in with device info about the Intel GPU and info about the graphics driver version.
@param pExtensionAppInfo A pointer to the ExtensionAppInfo1 structure that can optionally be used in the driver to identify workload.
```

<a id="sym-1830974"></a>

## INTC_D3D12_RegisterApplicationCallbacks

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 1244 · prototype

```
HRESULT INTC_D3D12_RegisterApplicationCallbacks(const INTC_D3D12_API_CALLBACKS * pCallbacks)
```

Комментарий исходника

```

@brief INTC_D3D12_RegisterApplicationCallbacks function sets the callback table for D3D12 API handlers. All registered callbacks will be called when the corresponding original API is called.
@param pCallbacks A pointer to a INTC_D3D12_API_CALLBACKS structure that registers the callbacks to D3D12 API handlers.
```

<a id="sym-1830975"></a>

## INTC_D3D12_RegisterApplicationCallbacks1

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 1250 · prototype

```
HRESULT INTC_D3D12_RegisterApplicationCallbacks1(const INTC_D3D12_API_CALLBACKS1 * pCallbacks)
```

Комментарий исходника

```

@brief INTC_D3D12_RegisterApplicationCallbacks1 function sets the callback table for D3D12 API handlers. All registered callbacks will be called when the corresponding original API is called.
@param pCallbacks A pointer to a INTC_D3D12_API_CALLBACKS1 structure that registers the callbacks to D3D12 API handlers.
```

<a id="sym-1830976"></a>

## INTC_CreateDeviceExtensionContext

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 1268 · prototype

```
HRESULT INTC_CreateDeviceExtensionContext(const ID3D11Device * pD3D11Device,const ID3D12Device * pD3D12Device,INTCExtensionContext ** ppExtensionContext,INTCExtensionInfo * pExtensionInfo,INTCExtensionAppInfo * pExtensionAppInfo)
```

Комментарий исходника

```

@brief Creates a D3D Graphics Extensions Device Context and returns ppExtensionContext Extension Context object. This function must be called prior to using extensions when creating an extension context with a D3D11 and D3D12 device.
@param pD3D11Device A pointer to the current D3D11 device.
@param pD3D12Device A pointer to the current D3D12 device.
@param ppExtensionContext A pointer to a pointer to the extension context associated with the current Device.
@param pExtensionInfo A pointer to the ExtensionInfo structure. The requestedExtensionVersion member must be set prior to calling this function. The remaining members are filled in with device info about the Intel GPU and info about the graphics driver version.
@param pExtensionAppInfo A pointer to the ExtensionAppInfo structure that can be optionally passed to the driver identifying application and engine.
```

<a id="sym-1830977"></a>

## INTC_CreateDeviceExtensionContext1

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 1282 · prototype

```
HRESULT INTC_CreateDeviceExtensionContext1(ID3D11Device * pD3D11Device,ID3D12Device * pD3D12Device,INTCExtensionContext ** ppExtensionContext,INTCExtensionInfo * pExtensionInfo,INTCExtensionAppInfo1 * pExtensionAppInfo)
```

Комментарий исходника

```

@brief Creates a device extension context for DX12.
@param pD3D11Device Pointer to the D3D11 device.
@param pD3D12Device Pointer to the D3D12 device.
@param ppExtensionContext Pointer to the extension context.
@param pExtensionInfo Pointer to the extension information.
@param pExtensionAppInfo Pointer to the extension application information.
```

<a id="sym-1830978"></a>

## INTC_LoadExtensionsLibrary

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 1312 · prototype

```
HRESULT INTC_LoadExtensionsLibrary(bool useCurrentProcessDir=false,size_t VendorID=0,size_t DeviceID=0)
```

Комментарий исходника

```

@brief Extension library loading helper function.
Function helps load Graphics Extensions Framework module into the currently executing process.
If useCurrentProcessDir is set, the function tries to load the library from the current
process directory first. If that was unsuccessful or useCurrentProcessDir was not set,
it tries to find the full path to the Intel Graphics Driver module that must be loaded
by the current process. Library is loaded from the same path (whether it is DriverStore
location or system32 folder).
@param useCurrentProcessDir If true, this function attempts to load the Extensions Framework DLL
from the current process directory. If false, this function attempts to load the Extensions
Framework DLL from the installed graphics driver directory."
@param VendorID The Vendor ID of the graphics adapter.
NOTE: This function determines the path to the installed Intel graphics driver directory using
Intel's D3D11 or D3D12 user mode driver DLL, which is expected to already be loaded by the
current process. If this function is called before one of those DLLs is loaded, then the
Vendor and Device ID need to be supplied.
@param DeviceID The Device ID of the graphics adapter.
NOTE: This function determines the path to the installed Intel graphics driver directory using
Intel's D3D11 or D3D12 user mode driver DLL, which is expected to already be loaded by the
current process. If this function is called before one of those DLLs is loaded, then the
Vendor and Device ID need to be supplied.
```

<a id="sym-1830979"></a>

## INTC_UnloadExtensionsLibrary

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 1319 · prototype

```
void INTC_UnloadExtensionsLibrary()
```

Комментарий исходника

```

@brief Extension library unloading helper function.
```

<a id="sym-1830980"></a>

## INTC_DestroyDeviceExtensionContext

Source/ThirdParty/Intel/ExtensionsFramework/igdext.h, строка 1324 · prototype

```
HRESULT INTC_DestroyDeviceExtensionContext(INTCExtensionContext ** ppExtensionContext)
```

Комментарий исходника

```

@brief Destroys D3D12 Graphics Extensions Device Context and provides cleanup for the Graphics Extensions Framework. No D3D12 extensions can be used after calling this function.
@param ppExtensionContext A pointer to a pointer to the extension context associated with the current Device.
```

<a id="sym-1830981"></a>

## GetProfile_ultrafast

Source/ThirdParty/Intel/ISPCTexComp/ISPCTextureCompressor-14d998c/ispc_texcomp/ispc_texcomp.h, строка 74 · prototype

```
void GetProfile_ultrafast(bc7_enc_settings * settings)
```

Комментарий исходника

```
profiles for RGB data (alpha channel will be ignored)
```

<a id="sym-1830982"></a>

## GetProfile_veryfast

Source/ThirdParty/Intel/ISPCTexComp/ISPCTextureCompressor-14d998c/ispc_texcomp/ispc_texcomp.h, строка 75 · prototype

```
void GetProfile_veryfast(bc7_enc_settings * settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830983"></a>

## GetProfile_fast

Source/ThirdParty/Intel/ISPCTexComp/ISPCTextureCompressor-14d998c/ispc_texcomp/ispc_texcomp.h, строка 76 · prototype

```
void GetProfile_fast(bc7_enc_settings * settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830984"></a>

## GetProfile_basic

Source/ThirdParty/Intel/ISPCTexComp/ISPCTextureCompressor-14d998c/ispc_texcomp/ispc_texcomp.h, строка 77 · prototype

```
void GetProfile_basic(bc7_enc_settings * settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830985"></a>

## GetProfile_slow

Source/ThirdParty/Intel/ISPCTexComp/ISPCTextureCompressor-14d998c/ispc_texcomp/ispc_texcomp.h, строка 78 · prototype

```
void GetProfile_slow(bc7_enc_settings * settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830986"></a>

## GetProfile_alpha_ultrafast

Source/ThirdParty/Intel/ISPCTexComp/ISPCTextureCompressor-14d998c/ispc_texcomp/ispc_texcomp.h, строка 81 · prototype

```
void GetProfile_alpha_ultrafast(bc7_enc_settings * settings)
```

Комментарий исходника

```
profiles for RGBA inputs
```

<a id="sym-1830987"></a>

## GetProfile_alpha_veryfast

Source/ThirdParty/Intel/ISPCTexComp/ISPCTextureCompressor-14d998c/ispc_texcomp/ispc_texcomp.h, строка 82 · prototype

```
void GetProfile_alpha_veryfast(bc7_enc_settings * settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830988"></a>

## GetProfile_alpha_fast

Source/ThirdParty/Intel/ISPCTexComp/ISPCTextureCompressor-14d998c/ispc_texcomp/ispc_texcomp.h, строка 83 · prototype

```
void GetProfile_alpha_fast(bc7_enc_settings * settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830989"></a>

## GetProfile_alpha_basic

Source/ThirdParty/Intel/ISPCTexComp/ISPCTextureCompressor-14d998c/ispc_texcomp/ispc_texcomp.h, строка 84 · prototype

```
void GetProfile_alpha_basic(bc7_enc_settings * settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830990"></a>

## GetProfile_alpha_slow

Source/ThirdParty/Intel/ISPCTexComp/ISPCTextureCompressor-14d998c/ispc_texcomp/ispc_texcomp.h, строка 85 · prototype

```
void GetProfile_alpha_slow(bc7_enc_settings * settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830991"></a>

## GetProfile_bc6h_veryfast

Source/ThirdParty/Intel/ISPCTexComp/ISPCTextureCompressor-14d998c/ispc_texcomp/ispc_texcomp.h, строка 88 · prototype

```
void GetProfile_bc6h_veryfast(bc6h_enc_settings * settings)
```

Комментарий исходника

```
profiles for BC6H (RGB HDR)
```

<a id="sym-1830992"></a>

## GetProfile_bc6h_fast

Source/ThirdParty/Intel/ISPCTexComp/ISPCTextureCompressor-14d998c/ispc_texcomp/ispc_texcomp.h, строка 89 · prototype

```
void GetProfile_bc6h_fast(bc6h_enc_settings * settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830993"></a>

## GetProfile_bc6h_basic

Source/ThirdParty/Intel/ISPCTexComp/ISPCTextureCompressor-14d998c/ispc_texcomp/ispc_texcomp.h, строка 90 · prototype

```
void GetProfile_bc6h_basic(bc6h_enc_settings * settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830994"></a>

## GetProfile_bc6h_slow

Source/ThirdParty/Intel/ISPCTexComp/ISPCTextureCompressor-14d998c/ispc_texcomp/ispc_texcomp.h, строка 91 · prototype

```
void GetProfile_bc6h_slow(bc6h_enc_settings * settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830995"></a>

## GetProfile_bc6h_veryslow

Source/ThirdParty/Intel/ISPCTexComp/ISPCTextureCompressor-14d998c/ispc_texcomp/ispc_texcomp.h, строка 92 · prototype

```
void GetProfile_bc6h_veryslow(bc6h_enc_settings * settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830996"></a>

## GetProfile_etc_slow

Source/ThirdParty/Intel/ISPCTexComp/ISPCTextureCompressor-14d998c/ispc_texcomp/ispc_texcomp.h, строка 95 · prototype

```
void GetProfile_etc_slow(etc_enc_settings * settings)
```

Комментарий исходника

```
profiles for ETC
```

<a id="sym-1830997"></a>

## GetProfile_astc_fast

Source/ThirdParty/Intel/ISPCTexComp/ISPCTextureCompressor-14d998c/ispc_texcomp/ispc_texcomp.h, строка 98 · prototype

```
void GetProfile_astc_fast(astc_enc_settings * settings,int block_width,int block_height)
```

Комментарий исходника

```
profiles for ASTC
```

<a id="sym-1830998"></a>

## GetProfile_astc_alpha_fast

Source/ThirdParty/Intel/ISPCTexComp/ISPCTextureCompressor-14d998c/ispc_texcomp/ispc_texcomp.h, строка 99 · prototype

```
void GetProfile_astc_alpha_fast(astc_enc_settings * settings,int block_width,int block_height)
```

Реализация для этой записи пока не установлена.

<a id="sym-1830999"></a>

## GetProfile_astc_alpha_slow

Source/ThirdParty/Intel/ISPCTexComp/ISPCTextureCompressor-14d998c/ispc_texcomp/ispc_texcomp.h, строка 100 · prototype

```
void GetProfile_astc_alpha_slow(astc_enc_settings * settings,int block_width,int block_height)
```

Реализация для этой записи пока не установлена.

<a id="sym-1831000"></a>

## ReplicateBorders

Source/ThirdParty/Intel/ISPCTexComp/ISPCTextureCompressor-14d998c/ispc_texcomp/ispc_texcomp.h, строка 103 · prototype

```
void ReplicateBorders(rgba_surface * dst_slice,const rgba_surface * src_tex,int x,int y,int bpp)
```

Комментарий исходника

```
helper function to replicate border pixels for the desired block sizes (bpp = 32 or 64)
```

