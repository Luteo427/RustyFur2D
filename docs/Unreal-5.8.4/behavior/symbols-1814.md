# Записи 1813001–1814000

[По модулям](README.md) · [Предыдущий том](symbols-1813.md) · [Следующий том](symbols-1815.md)

<a id="sym-1813001"></a>

## FbxMatrix::operator -

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmatrix.h, строка 152 · prototype

```
FbxMatrix FbxMatrix::operator -() const
```

Комментарий исходника

```
Unary minus operator.
\return A matrix where each element is multiplied by -1.
```

<a id="sym-1813002"></a>

## FbxMatrix::operator +

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmatrix.h, строка 157 · prototype

```
FbxMatrix FbxMatrix::operator +(const FbxMatrix & pMatrix) const
```

Комментарий исходника

```
Add two matrices together.
\param pMatrix A matrix.
\return The result of this matrix + pMatrix.
```

<a id="sym-1813003"></a>

## FbxMatrix::operator -

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmatrix.h, строка 162 · prototype

```
FbxMatrix FbxMatrix::operator -(const FbxMatrix & pMatrix) const
```

Комментарий исходника

```
Subtract a matrix from another matrix.
\param pMatrix A matrix.
\return The result of this matrix - pMatrix.
```

<a id="sym-1813004"></a>

## FbxMatrix::operator *

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmatrix.h, строка 167 · prototype

```
FbxMatrix FbxMatrix::operator *(const FbxMatrix & pMatrix) const
```

Комментарий исходника

```
Multiply two matrices.
\param pMatrix A matrix.
\return The result of this matrix * pMatrix.
```

<a id="sym-1813005"></a>

## FbxMatrix::operator +=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmatrix.h, строка 172 · prototype

```
FbxMatrix & FbxMatrix::operator +=(const FbxMatrix & pMatrix)
```

Комментарий исходника

```
Add two matrices together.
\param pMatrix A matrix.
\return The result of this matrix + pMatrix, replacing this matrix.
```

<a id="sym-1813006"></a>

## FbxMatrix::operator -=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmatrix.h, строка 177 · prototype

```
FbxMatrix & FbxMatrix::operator -=(const FbxMatrix & pMatrix)
```

Комментарий исходника

```
Subtract a matrix from another matrix.
\param pMatrix A matrix.
\return The result of this matrix - pMatrix, replacing this matrix.
```

<a id="sym-1813007"></a>

## FbxMatrix::operator *=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmatrix.h, строка 182 · prototype

```
FbxMatrix & FbxMatrix::operator *=(const FbxMatrix & pMatrix)
```

Комментарий исходника

```
Multiply two matrices.
\param pMatrix A matrix.
\return The result of this matrix * pMatrix, replacing this matrix.
```

<a id="sym-1813008"></a>

## FbxMatrix::operator ==

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmatrix.h, строка 187 · prototype

```
bool FbxMatrix::operator ==(const FbxMatrix & pM) const
```

Комментарий исходника

```
Equivalence operator.
\param pM The matrix to be compared against this matrix.
\return \c true if the two matrices are equal (each element is within a FBXSDK_TOLERANCE tolerance), \c false otherwise.
```

<a id="sym-1813009"></a>

## FbxMatrix::operator ==

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmatrix.h, строка 192 · prototype

```
bool FbxMatrix::operator ==(const FbxAMatrix & pM) const
```

Комментарий исходника

```
Equivalence operator.
\param pM The affine matrix to be compared against this matrix.
\return \c true if the two matrices are equal (each element is within a FBXSDK_TOLERANCE tolerance), \c false otherwise.
```

<a id="sym-1813010"></a>

## FbxMatrix::operator !=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmatrix.h, строка 197 · prototype

```
bool FbxMatrix::operator !=(const FbxMatrix & pM) const
```

Комментарий исходника

```
Non-equivalence operator.
\param pM The matrix to be compared against this matrix.
\return \c false if the two matrices are equal (each element is within a FBXSDK_TOLERANCE tolerance), \c true otherwise.
```

<a id="sym-1813011"></a>

## FbxMatrix::operator !=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmatrix.h, строка 202 · prototype

```
bool FbxMatrix::operator !=(const FbxAMatrix & pM) const
```

Комментарий исходника

```
Non-equivalence operator.
\param pM The affine matrix to be compared against this matrix.
\return \c false if the two matrices are equal (each element is within a FBXSDK_TOLERANCE tolerance), \c true otherwise.
```

<a id="sym-1813012"></a>

## FbxMatrix::operator double*

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmatrix.h, строка 208 · prototype

```
FbxMatrix::operator double*()
```

Комментарий исходника

```
! \name Casting
@{
! Cast the vector in a double pointer.
```

<a id="sym-1813013"></a>

## FbxMatrix::operator const double*

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmatrix.h, строка 211 · prototype

```
FbxMatrix::operator const double*() const
```

Комментарий исходника

```
! Cast the vector in a const double pointer.
```

<a id="sym-1813014"></a>

## FbxMatrix::Double44

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmatrix.h, строка 217 · function

```
kDouble44 & FbxMatrix::Double44() const
```

Границы Ctags · строки 217–217

```
217 Возвращает *((kDouble44 *)&mData[0][0])
```

<a id="sym-1813015"></a>

## FbxMatrix::Inverse

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmatrix.h, строка 224 · prototype

```
FbxMatrix FbxMatrix::Inverse() const
```

Комментарий исходника

```
Calculate the matrix inverse.
\return The inverse matrix.
```

<a id="sym-1813016"></a>

## FbxMatrix::Transpose

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmatrix.h, строка 228 · prototype

```
FbxMatrix FbxMatrix::Transpose() const
```

Комментарий исходника

```
Calculate the matrix transpose.
\return This matrix transposed.
```

<a id="sym-1813017"></a>

## FbxMatrix::SetIdentity

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmatrix.h, строка 231 · prototype

```
void FbxMatrix::SetIdentity()
```

Комментарий исходника

```
! Set matrix to identity.
```

<a id="sym-1813018"></a>

## FbxMatrix::SetLookToLH

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmatrix.h, строка 237 · prototype

```
void FbxMatrix::SetLookToLH(const FbxVector4 & pEyePosition,const FbxVector4 & pEyeDirection,const FbxVector4 & pUpDirection)
```

Комментарий исходника

```
Set the matrix to a "Look To" left handed.
\param pEyePosition The position of the eye.
\param pEyeDirection The direction of the eye.
\param pUpDirection The up direction of the eye.
```

<a id="sym-1813019"></a>

## FbxMatrix::SetLookToRH

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmatrix.h, строка 243 · prototype

```
void FbxMatrix::SetLookToRH(const FbxVector4 & pEyePosition,const FbxVector4 & pEyeDirection,const FbxVector4 & pUpDirection)
```

Комментарий исходника

```
Set the matrix to a "Look To" right handed.
\param pEyePosition The position of the eye.
\param pEyeDirection The direction of the eye.
\param pUpDirection The up direction of the eye.
```

<a id="sym-1813020"></a>

## FbxMatrix::SetLookAtLH

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmatrix.h, строка 249 · prototype

```
void FbxMatrix::SetLookAtLH(const FbxVector4 & pEyePosition,const FbxVector4 & pLookAt,const FbxVector4 & pUpDirection)
```

Комментарий исходника

```
Set the matrix to a "Look At" left handed.
\param pEyePosition The position of the eye.
\param pLookAt The look at position of the eye focus.
\param pUpDirection The up direction of the eye.
```

<a id="sym-1813021"></a>

## FbxMatrix::SetLookAtRH

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmatrix.h, строка 255 · prototype

```
void FbxMatrix::SetLookAtRH(const FbxVector4 & pEyePosition,const FbxVector4 & pLookAt,const FbxVector4 & pUpDirection)
```

Комментарий исходника

```
Set the matrix values as a "Look At" right handed.
\param pEyePosition The position of the eye.
\param pLookAt The look at position of the eye focus.
\param pUpDirection The up direction of the eye.
```

<a id="sym-1813022"></a>

## FbxMatrix::MultNormalize

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmatrix.h, строка 260 · prototype

```
FbxVector4 FbxMatrix::MultNormalize(const FbxVector4 & pVector) const
```

Комментарий исходника

```
Multiply this matrix by pVector, the w component is normalized to 1.
\param pVector A vector.
\return The result of this matrix * pVector.
```

<a id="sym-1813023"></a>

## FbxMatrix::Compare

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmatrix.h, строка 267 · prototype

```
int FbxMatrix::Compare(const FbxMatrix pM,const double pThreshold=FBXSDK_TOLERANCE) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1813024"></a>

## FbxMatrix::Compare

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmatrix.h, строка 268 · prototype

```
int FbxMatrix::Compare(const FbxAMatrix pM,const double pThreshold=FBXSDK_TOLERANCE) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1813025"></a>

## FbxMatrix::operator *

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmatrix.h, строка 270 · prototype

```
FbxMatrix FbxMatrix::operator *(double pValue) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1813026"></a>

## FbxMatrix::operator *=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmatrix.h, строка 271 · prototype

```
FbxMatrix & FbxMatrix::operator *=(double pValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813027"></a>

## FbxMatrix::LUDecomposition

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmatrix.h, строка 273 · prototype

```
double FbxMatrix::LUDecomposition(FbxVector4 & pVector)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813028"></a>

## FbxMatrix::LUMult

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmatrix.h, строка 274 · prototype

```
FbxMatrix FbxMatrix::LUMult(FbxMatrix pM,const FbxVector4 & pVector) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1813029"></a>

## FbxMatrix::Determinant

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmatrix.h, строка 275 · prototype

```
double FbxMatrix::Determinant() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1813030"></a>

## FbxQuaternion::FbxQuaternion

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxquaternion.h, строка 37 · prototype

```
FbxQuaternion::FbxQuaternion()
```

Комментарий исходника

```
Constructor.
Initialize to the multiplicative identity.
```

<a id="sym-1813031"></a>

## FbxQuaternion::FbxQuaternion

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxquaternion.h, строка 42 · prototype

```
FbxQuaternion::FbxQuaternion(const FbxQuaternion & pV)
```

Комментарий исходника

```
Copy constructor.
\param pV FbxQuaternion object copied to this one.
```

<a id="sym-1813032"></a>

## FbxQuaternion::FbxQuaternion

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxquaternion.h, строка 50 · prototype

```
FbxQuaternion::FbxQuaternion(double pX,double pY,double pZ,double pW=1.0)
```

Комментарий исходника

```
Constructor.
\param pX     The X component.
\param pY     The Y component.
\param pZ     The Z component.
\param pW     The W component.
```

<a id="sym-1813033"></a>

## FbxQuaternion::FbxQuaternion

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxquaternion.h, строка 55 · prototype

```
FbxQuaternion::FbxQuaternion(const FbxVector4 & pAxis,double pDegree)
```

Комментарий исходника

```
From axis degree constructor
\param pAxis The axis to rotate around.
\param pDegree The amount of degree to rotate around the axis.
```

<a id="sym-1813034"></a>

## FbxQuaternion::~FbxQuaternion

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxquaternion.h, строка 58 · prototype

```
FbxQuaternion::~FbxQuaternion()
```

Комментарий исходника

```
! Destructor.
```

<a id="sym-1813035"></a>

## FbxQuaternion::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxquaternion.h, строка 68 · prototype

```
FbxQuaternion & FbxQuaternion::operator =(const FbxQuaternion & pQuaternion)
```

Комментарий исходника

```
Assignment operation.
\param pQuaternion FbxQuaternion object assigned to this one.
```

<a id="sym-1813036"></a>

## FbxQuaternion::operator []

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxquaternion.h, строка 75 · prototype

```
double & FbxQuaternion::operator [](int pIndex)
```

Комментарий исходника

```
Accessor.
\param pIndex     The index of the component to access.
\return           The reference to the indexed component.
\remarks          The index parameter is not checked for values out of bounds. The valid range is [0,3].
```

<a id="sym-1813037"></a>

## FbxQuaternion::operator []

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxquaternion.h, строка 82 · prototype

```
const double & FbxQuaternion::operator [](int pIndex) const
```

Комментарий исходника

```
Accessor.
\param pIndex     The index of the component to access.
\return           The const reference to the indexed component.
\remarks          The index parameter is not checked for values out of bounds. The valid range is [0,3].
```

<a id="sym-1813038"></a>

## FbxQuaternion::GetAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxquaternion.h, строка 89 · prototype

```
double FbxQuaternion::GetAt(int pIndex) const
```

Комментарий исходника

```
Get a vector element.
\param pIndex     The index of the component to access.
\return           The value of the indexed component.
\remarks          The index parameter is not checked for values out of bounds. The valid range is [0,3].
```

<a id="sym-1813039"></a>

## FbxQuaternion::SetAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxquaternion.h, строка 96 · prototype

```
void FbxQuaternion::SetAt(int pIndex,double pValue)
```

Комментарий исходника

```
Set a vector element.
\param pIndex     The index of the component to set.
\param pValue     The new value to set the component.
\remarks          The index parameter is not checked for values out of bounds. The valid range is [0,3].
```

<a id="sym-1813040"></a>

## FbxQuaternion::Set

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxquaternion.h, строка 104 · prototype

```
void FbxQuaternion::Set(double pX,double pY,double pZ,double pW=1.0)
```

Комментарий исходника

```
Set vector.
\param pX     The X component value.
\param pY     The Y component value.
\param pZ     The Z component value.
\param pW     The W component value.
```

<a id="sym-1813041"></a>

## FbxQuaternion::operator +

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxquaternion.h, строка 115 · prototype

```
FbxQuaternion FbxQuaternion::operator +(double pValue) const
```

Комментарий исходника

```
The addition operator between the scalar part of this quaternion and a scalar value, no influence on the vector part of the quaternion.
\param pValue     The scalar value to be added.
\return           The sum of addition.
```

<a id="sym-1813042"></a>

## FbxQuaternion::operator -

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxquaternion.h, строка 121 · prototype

```
FbxQuaternion FbxQuaternion::operator -(double pValue) const
```

Комментарий исходника

```
The subtraction operator between the scalar part of this quaternion and a scalar value, no influence on the vector part of the quaternion.
\param pValue     The scalar subtrahend.
\return           The difference of subtraction.
```

<a id="sym-1813043"></a>

## FbxQuaternion::operator *

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxquaternion.h, строка 128 · prototype

```
FbxQuaternion FbxQuaternion::operator *(double pValue) const
```

Комментарий исходника

```
Multiply all vector components by a value.
\param pValue     The value multiplying each component of the vector.
\return           New vector.
\remarks          The passed value is not checked.
```

<a id="sym-1813044"></a>

## FbxQuaternion::operator /

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxquaternion.h, строка 135 · prototype

```
FbxQuaternion FbxQuaternion::operator /(double pValue) const
```

Комментарий исходника

```
Divide all vector components by a value.
\param pValue     The value dividing each component of the vector.
\return           New vector.
\remarks          The passed value is not checked.
```

<a id="sym-1813045"></a>

## FbxQuaternion::operator +=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxquaternion.h, строка 141 · prototype

```
FbxQuaternion & FbxQuaternion::operator +=(double pValue)
```

Комментарий исходника

```
The in place addition operator between the real part of this quaternion and a scalar value.
\param pValue     The value to be added.
\return           The sum of addition.
```

<a id="sym-1813046"></a>

## FbxQuaternion::operator -=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxquaternion.h, строка 147 · prototype

```
FbxQuaternion & FbxQuaternion::operator -=(double pValue)
```

Комментарий исходника

```
The subtraction operator between the real part of this quaternion and a scalar value.
\param pValue     The scalar subtrahend.
\return           The difference of subtraction.
```

<a id="sym-1813047"></a>

## FbxQuaternion::operator *=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxquaternion.h, строка 154 · prototype

```
FbxQuaternion & FbxQuaternion::operator *=(double pValue)
```

Комментарий исходника

```
Multiply a value to all vector elements.
\param pValue     The value multiplying each component of the vector.
\return           The result of multiplying each component of the vector by pValue, replacing this quaternion.
\remarks          The passed value is not checked.
```

<a id="sym-1813048"></a>

## FbxQuaternion::operator /=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxquaternion.h, строка 161 · prototype

```
FbxQuaternion & FbxQuaternion::operator /=(double pValue)
```

Комментарий исходника

```
Divide all vector elements by a value.
\param pValue     The value dividing each component of the vector.
\return           The result of dividing each component of the vector by pValue, replacing this quaternion.
\remarks          The passed value is not checked.
```

<a id="sym-1813049"></a>

## FbxQuaternion::operator -

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxquaternion.h, строка 171 · prototype

```
FbxQuaternion FbxQuaternion::operator -() const
```

Комментарий исходника

```
Unary minus operator.
\return      A quaternion where each component is multiplied by -1.
```

<a id="sym-1813050"></a>

## FbxQuaternion::operator +

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxquaternion.h, строка 178 · prototype

```
FbxQuaternion FbxQuaternion::operator +(const FbxQuaternion & pQuaternion) const
```

Комментарий исходника

```
Add two vectors together.
\param pQuaternion     Quaternion to add.
\return                The quaternion v' = this + pQuaternion.
\remarks               The values in pQuaternion are not checked.
```

<a id="sym-1813051"></a>

## FbxQuaternion::operator -

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxquaternion.h, строка 185 · prototype

```
FbxQuaternion FbxQuaternion::operator -(const FbxQuaternion & pQuaternion) const
```

Комментарий исходника

```
Subtract a quaternion from another quaternion.
\param pQuaternion     Quaternion to subtract.
\return                The quaternion v' = this - pQuaternion.
\remarks               The values in pQuaternion are not checked.
```

<a id="sym-1813052"></a>

## FbxQuaternion::operator *

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxquaternion.h, строка 192 · prototype

```
FbxQuaternion FbxQuaternion::operator *(const FbxQuaternion & pOther) const
```

Комментарий исходника

```
The quaternion multiplication operator.
\param pOther          The quaternion to be multiplied with this quaternion.
\return                The product of two quaternions.
\remarks               In general, quaternion multiplication does not commute.
```

<a id="sym-1813053"></a>

## FbxQuaternion::operator /

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxquaternion.h, строка 199 · prototype

```
FbxQuaternion FbxQuaternion::operator /(const FbxQuaternion & pOther) const
```

Комментарий исходника

```
The quaternion division operator.
\param pOther          The divisor quaternion.
\return                The quotient quaternion.
\remarks               If the divisor has a zero length, return zero quaternion.
```

<a id="sym-1813054"></a>

## FbxQuaternion::operator +=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxquaternion.h, строка 206 · prototype

```
FbxQuaternion & FbxQuaternion::operator +=(const FbxQuaternion & pQuaternion)
```

Комментарий исходника

```
Add two quaternions together.
\param pQuaternion     Quaternion to add.
\return                The quaternion v' = this + pQuaternion, replacing this quaternion.
\remarks               The values in pQuaternion are not checked.
```

<a id="sym-1813055"></a>

## FbxQuaternion::operator -=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxquaternion.h, строка 213 · prototype

```
FbxQuaternion & FbxQuaternion::operator -=(const FbxQuaternion & pQuaternion)
```

Комментарий исходника

```
Subtract a quaternion from another vector.
\param pQuaternion     Quaternion to subtract.
\return                The quaternion v' = this - pQuaternion, replacing this quaternion.
\remarks               The values in pQuaternion are not checked.
```

<a id="sym-1813056"></a>

## FbxQuaternion::operator *=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxquaternion.h, строка 220 · prototype

```
FbxQuaternion & FbxQuaternion::operator *=(const FbxQuaternion & pOther)
```

Комментарий исходника

```
The in place quaternion multiplication operator.
\param pOther          The quaternion to be multiplied with this quaternion.
\return                The product of two quaternions.
\remarks               In general, quaternion multiplication does not commute.
```

<a id="sym-1813057"></a>

## FbxQuaternion::operator /=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxquaternion.h, строка 227 · prototype

```
FbxQuaternion & FbxQuaternion::operator /=(const FbxQuaternion & pOther)
```

Комментарий исходника

```
The in place quaternion division operator.
\param pOther          The divisor quaternion.
\return                The quotient quaternion.
\remarks               If the divisor has a zero length, return zero quaternion.
```

<a id="sym-1813058"></a>

## FbxQuaternion::Product

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxquaternion.h, строка 233 · prototype

```
FbxQuaternion FbxQuaternion::Product(const FbxQuaternion & pOther) const
```

Комментарий исходника

```
Return quaternion product.
\param pOther          The quaternion to be multiplied with this quaternion.
\return                The product of two quaternions.
```

<a id="sym-1813059"></a>

## FbxQuaternion::DotProduct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxquaternion.h, строка 239 · prototype

```
double FbxQuaternion::DotProduct(const FbxQuaternion & pQuaternion) const
```

Комментарий исходника

```
Return quaternion dot product.
\param pQuaternion     Dot product quaternion.
\return                The dot product of this quaternion and pQuaternion.
```

<a id="sym-1813060"></a>

## FbxQuaternion::Normalize

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxquaternion.h, строка 243 · prototype

```
void FbxQuaternion::Normalize()
```

Комментарий исходника

```
Normalize the quaternion, length set to 1.
```

<a id="sym-1813061"></a>

## FbxQuaternion::Conjugate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxquaternion.h, строка 248 · prototype

```
void FbxQuaternion::Conjugate()
```

Комментарий исходника

```
Calculate the quaternion conjugate.
\return      The conjugate of this quaternion.
```

<a id="sym-1813062"></a>

## FbxQuaternion::Length

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxquaternion.h, строка 253 · prototype

```
double FbxQuaternion::Length()
```

Комментарий исходника

```
Calculate the length (norm) of the quaternion.
\return The length of the quaternion.
```

<a id="sym-1813063"></a>

## FbxQuaternion::Inverse

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxquaternion.h, строка 260 · prototype

```
void FbxQuaternion::Inverse()
```

Комментарий исходника

```
Calculate the inverse of the quaternion.
\return      The inverse of this quaternion. 
\remarks     If this quaternion has a zero length, retain the original value.
\remarks     If the quaternion is normalized, then its inverse is equal to its conjugate.
```

<a id="sym-1813064"></a>

## FbxQuaternion::SetAxisAngle

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxquaternion.h, строка 265 · prototype

```
void FbxQuaternion::SetAxisAngle(const FbxVector4 & pAxis,double pDegree)
```

Комментарий исходника

```
Set the quaternion rotation from an axis degree angle.
\param pAxis The axis to rotate around.
\param pDegree The amount of degree to rotate around the axis.
```

<a id="sym-1813065"></a>

## FbxQuaternion::Slerp

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxquaternion.h, строка 270 · prototype

```
FbxQuaternion FbxQuaternion::Slerp(const FbxQuaternion & pOther,double pWeight) const
```

Комментарий исходника

```
Calculate a spherical linear interpolation quaternion.
\param pOther The other quaternion to interpolate with.
\param pWeight A value between 0.0 and 1.0 to specify the interpolation amount.
```

<a id="sym-1813066"></a>

## FbxQuaternion::ComposeSphericalXYZ

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxquaternion.h, строка 275 · prototype

```
void FbxQuaternion::ComposeSphericalXYZ(const FbxVector4 pEuler)
```

Комментарий исходника

```
Create a Quaternion equivalent to the supplied Euler XYZ in spherical coordinate.
\param pEuler   The Euler XYZ angle (in degrees).
```

<a id="sym-1813067"></a>

## FbxQuaternion::DecomposeSphericalXYZ

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxquaternion.h, строка 280 · prototype

```
FbxVector4 FbxQuaternion::DecomposeSphericalXYZ() const
```

Комментарий исходника

```
Create an Euler XYZ equivalent to the current quaternion.
\return     The Euler XYZ angle (in degrees) equivalent to the current quaternion in spherical coordinate.
```

<a id="sym-1813068"></a>

## FbxQuaternion::operator ==

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxquaternion.h, строка 291 · prototype

```
bool FbxQuaternion::operator ==(const FbxQuaternion & pV) const
```

Комментарий исходника

```
Equivalence operator.
\param pV     The quaternion to be compared to this quaternion.
\return       \c true  if the two quaternions are equal (each element is within a FBXSDK_TOLERANCE tolerance), \c false  otherwise.
```

<a id="sym-1813069"></a>

## FbxQuaternion::operator !=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxquaternion.h, строка 297 · prototype

```
bool FbxQuaternion::operator !=(const FbxQuaternion & pV) const
```

Комментарий исходника

```
Non equivalence operator.
\param pV     The quaternion to be compared to \e this.
\return       \c  false if the two quaternions are equal (each element is within a FBXSDK_TOLERANCE tolerance), \c true  otherwise.
```

<a id="sym-1813070"></a>

## FbxQuaternion::operator double*

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxquaternion.h, строка 305 · prototype

```
FbxQuaternion::operator double*()
```

Комментарий исходника

```
@{
! Cast the vector in a double pointer.
```

<a id="sym-1813071"></a>

## FbxQuaternion::operator const double*

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxquaternion.h, строка 308 · prototype

```
FbxQuaternion::operator const double*() const
```

Комментарий исходника

```
! Cast the vector in a const double pointer.
```

<a id="sym-1813072"></a>

## FbxQuaternion::Compare

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxquaternion.h, строка 320 · prototype

```
int FbxQuaternion::Compare(const FbxQuaternion & pQ2,const double pThreshold=FBXSDK_TOLERANCE) const
```

Комментарий исходника

```
Comparison method.
\param pQ2 Quaternion to compare with this
\param pThreshold Epsilon for small number comparison
\return 0 if quaternions are equal, non-zero value otherwise.
```

<a id="sym-1813073"></a>

## FbxQuaternion::GetQuaternionFromPositionToPosition

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxquaternion.h, строка 327 · prototype

```
void FbxQuaternion::GetQuaternionFromPositionToPosition(const FbxVector4 & pP0,const FbxVector4 & pP1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813074"></a>

## FbxLimits::FbxLimits

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 38 · prototype

```
FbxLimits::FbxLimits()
```

Комментарий исходника

```
! Constructor
```

<a id="sym-1813075"></a>

## FbxLimits::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 41 · prototype

```
FbxLimits & FbxLimits::operator =(const FbxLimits & pLimits)
```

Комментарий исходника

```
! Assignment Operator
```

<a id="sym-1813076"></a>

## FbxLimits::GetActive

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 46 · prototype

```
bool FbxLimits::GetActive() const
```

Комментарий исходника

```
Retrieve the active state of this limit.
\return True if the limit is active.
```

<a id="sym-1813077"></a>

## FbxLimits::SetActive

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 51 · prototype

```
void FbxLimits::SetActive(const bool pActive)
```

Комментарий исходника

```
Set the active state of this limit.
\param pActive If true, this limit will become globally active.
```

<a id="sym-1813078"></a>

## FbxLimits::GetMinXActive

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 56 · prototype

```
bool FbxLimits::GetMinXActive() const
```

Комментарий исходника

```
Get the active state of the minimum X component.
\return True if the X component minimum limit is active.
```

<a id="sym-1813079"></a>

## FbxLimits::GetMinYActive

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 61 · prototype

```
bool FbxLimits::GetMinYActive() const
```

Комментарий исходника

```
Get the active state of the minimum Y component.
\return True if the Y component minimum limit is active.
```

<a id="sym-1813080"></a>

## FbxLimits::GetMinZActive

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 66 · prototype

```
bool FbxLimits::GetMinZActive() const
```

Комментарий исходника

```
Get the active state of the minimum Z component.
\return True if the Z component minimum limit is active.
```

<a id="sym-1813081"></a>

## FbxLimits::GetMinActive

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 73 · prototype

```
void FbxLimits::GetMinActive(bool & pXActive,bool & pYActive,bool & pZActive) const
```

Комментарий исходника

```
Get the active states of the three components of the minimum limit.
\param pXActive \c True if the X component minimum limit is active.
\param pYActive \c True if the Y component minimum limit is active.
\param pZActive \c True if the Z component minimum limit is active.
```

<a id="sym-1813082"></a>

## FbxLimits::GetMin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 78 · prototype

```
FbxDouble3 FbxLimits::GetMin() const
```

Комментарий исходника

```
Get the minimum limits.
\return The current X, Y and Z values for the minimum limits.
```

<a id="sym-1813083"></a>

## FbxLimits::SetMinXActive

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 83 · prototype

```
void FbxLimits::SetMinXActive(bool pActive)
```

Комментарий исходника

```
Set the active state of the minimum X component.
\param pActive If true, the X component minimum limit will be active.
```

<a id="sym-1813084"></a>

## FbxLimits::SetMinYActive

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 88 · prototype

```
void FbxLimits::SetMinYActive(bool pActive)
```

Комментарий исходника

```
Set the active state of the minimum Y component.
\param pActive If true, the Y component minimum limit will be active.
```

<a id="sym-1813085"></a>

## FbxLimits::SetMinZActive

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 93 · prototype

```
void FbxLimits::SetMinZActive(bool pActive)
```

Комментарий исходника

```
Set the active state of the minimum Z component.
\param pActive If true, the Z component minimum limit will be active.
```

<a id="sym-1813086"></a>

## FbxLimits::SetMinActive

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 100 · prototype

```
void FbxLimits::SetMinActive(bool pXActive,bool pYActive,bool pZActive)
```

Комментарий исходника

```
Set the active states of the three components of the minimum limits.
\param pXActive If true, the X component minimum limit will be active.
\param pYActive If true, the Y component minimum limit will be active.
\param pZActive If true, the Z component minimum limit will be active.
```

<a id="sym-1813087"></a>

## FbxLimits::SetMin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 105 · prototype

```
void FbxLimits::SetMin(const FbxDouble3 & pMin)
```

Комментарий исходника

```
Set the minimum limits.
\param pMin The X, Y and Z values for the minimum limits.
```

<a id="sym-1813088"></a>

## FbxLimits::GetMaxXActive

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 110 · prototype

```
bool FbxLimits::GetMaxXActive() const
```

Комментарий исходника

```
Get the active state of the maximum X component.
\return True if the X component maximum limit is active.
```

<a id="sym-1813089"></a>

## FbxLimits::GetMaxYActive

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 115 · prototype

```
bool FbxLimits::GetMaxYActive() const
```

Комментарий исходника

```
Get the active state of the maximum Y component.
\return True if the Y component maximum limit is active.
```

<a id="sym-1813090"></a>

## FbxLimits::GetMaxZActive

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 120 · prototype

```
bool FbxLimits::GetMaxZActive() const
```

Комментарий исходника

```
Get the active state of the maximum Z component.
\return True if the Z component maximum limit is active.
```

<a id="sym-1813091"></a>

## FbxLimits::GetMaxActive

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 127 · prototype

```
void FbxLimits::GetMaxActive(bool & pXActive,bool & pYActive,bool & pZActive) const
```

Комментарий исходника

```
Get the active states of the three components of the maximum limit.
\param pXActive \c True if the X component maximum limit is active.
\param pYActive \c True if the Y component maximum limit is active.
\param pZActive \c True if the Z component maximum limit is active.
```

<a id="sym-1813092"></a>

## FbxLimits::GetMax

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 132 · prototype

```
FbxDouble3 FbxLimits::GetMax() const
```

Комментарий исходника

```
Get the maximum limits.
\return The current X, Y and Z values for the maximum limits.
```

<a id="sym-1813093"></a>

## FbxLimits::SetMaxXActive

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 137 · prototype

```
void FbxLimits::SetMaxXActive(bool pActive)
```

Комментарий исходника

```
Set the active state of the maximum X component.
\param pActive If true, the X component maximum limit will be active.
```

<a id="sym-1813094"></a>

## FbxLimits::SetMaxYActive

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 142 · prototype

```
void FbxLimits::SetMaxYActive(bool pActive)
```

Комментарий исходника

```
Set the active state of the maximum Y component.
\param pActive If true, the Y component maximum limit will be active.
```

<a id="sym-1813095"></a>

## FbxLimits::SetMaxZActive

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 147 · prototype

```
void FbxLimits::SetMaxZActive(bool pActive)
```

Комментарий исходника

```
Set the active state of the maximum Z component.
\param pActive If true, the Z component maximum limit will be active.
```

<a id="sym-1813096"></a>

## FbxLimits::SetMaxActive

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 154 · prototype

```
void FbxLimits::SetMaxActive(bool pXActive,bool pYActive,bool pZActive)
```

Комментарий исходника

```
Set the active states of the three components of the maximum limits.
\param pXActive If true, the X component maximum limit will be active.
\param pYActive If true, the Y component maximum limit will be active.
\param pZActive If true, the Z component maximum limit will be active.
```

<a id="sym-1813097"></a>

## FbxLimits::SetMax

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 159 · prototype

```
void FbxLimits::SetMax(const FbxDouble3 & pMax)
```

Комментарий исходника

```
Set the maximum limits.
\param pMax The X, Y and Z values for the maximum limits.
```

<a id="sym-1813098"></a>

## FbxLimits::GetAnyMinMaxActive

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 165 · prototype

```
bool FbxLimits::GetAnyMinMaxActive() const
```

Комментарий исходника

```
Find if any of the minimum or maximum active state are set.
\return If any component of the minimum or maximum active state are set, true is returned.
\remarks The global active state will not count when resolving this.
```

<a id="sym-1813099"></a>

## FbxLimits::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 170 · prototype

```
FbxDouble3 FbxLimits::Apply(const FbxDouble3 & pVector)
```

Комментарий исходника

```
Apply the active limits to the components of the vector provided.
\return The new vector clamped by active limits.
```

<a id="sym-1813100"></a>

## FbxRotationOrder::FbxRotationOrder

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 188 · prototype

```
FbxRotationOrder::FbxRotationOrder(FbxEuler::EOrder pOrder=FbxEuler::eOrderXYZ)
```

Вхождение вызова · строки 188–188

```
188 В теле другой функции вызывается FbxRotationOrder(FbxEuler::EOrder pOrder=FbxEuler::eOrderXYZ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1813101"></a>

## FbxRotationOrder::GetOrder

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 190 · prototype

```
FbxEuler::EOrder FbxRotationOrder::GetOrder() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1813102"></a>

## FbxRotationOrder::SetOrder

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 191 · prototype

```
void FbxRotationOrder::SetOrder(FbxEuler::EOrder pOrder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813103"></a>

## FbxRotationOrder::V2M

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 192 · prototype

```
void FbxRotationOrder::V2M(FbxAMatrix & pRM,const FbxVector4 & pV)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813104"></a>

## FbxRotationOrder::M2V

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 193 · prototype

```
void FbxRotationOrder::M2V(FbxVector4 & pV,const FbxAMatrix & pRM)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813105"></a>

## FbxRotationOrder::V2VRef

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 194 · prototype

```
bool FbxRotationOrder::V2VRef(FbxVector4 & pVOut,const FbxVector4 & pVIn,const FbxVector4 & pVRef)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813106"></a>

## FbxTransform::FbxTransform

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 207 · prototype

```
FbxTransform::FbxTransform()
```

Реализация для этой записи пока не установлена.

<a id="sym-1813107"></a>

## FbxTransform::GetInheritType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 209 · prototype

```
EInheritType FbxTransform::GetInheritType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1813108"></a>

## FbxTransform::SetInheritType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 210 · prototype

```
void FbxTransform::SetInheritType(EInheritType pType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813109"></a>

## FbxTransform::GetTranslationLimits

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 211 · prototype

```
FbxLimits & FbxTransform::GetTranslationLimits()
```

Реализация для этой записи пока не установлена.

<a id="sym-1813110"></a>

## FbxTransform::GetRotationLimits

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 212 · prototype

```
FbxLimits & FbxTransform::GetRotationLimits()
```

Реализация для этой записи пока не установлена.

<a id="sym-1813111"></a>

## FbxTransform::GetScalingLimits

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 213 · prototype

```
FbxLimits & FbxTransform::GetScalingLimits()
```

Реализация для этой записи пока не установлена.

<a id="sym-1813112"></a>

## FbxTransform::GetRotationOrder

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 214 · prototype

```
FbxRotationOrder & FbxTransform::GetRotationOrder()
```

Реализация для этой записи пока не установлена.

<a id="sym-1813113"></a>

## FbxTransform::HasROffset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 215 · prototype

```
bool FbxTransform::HasROffset() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1813114"></a>

## FbxTransform::HasRPivot

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 216 · prototype

```
bool FbxTransform::HasRPivot() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1813115"></a>

## FbxTransform::HasSOffset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 217 · prototype

```
bool FbxTransform::HasSOffset() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1813116"></a>

## FbxTransform::HasSPivot

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 218 · prototype

```
bool FbxTransform::HasSPivot() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1813117"></a>

## FbxTransform::HasPreRM

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 219 · prototype

```
bool FbxTransform::HasPreRM() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1813118"></a>

## FbxTransform::HasPostRM

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 220 · prototype

```
bool FbxTransform::HasPostRM() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1813119"></a>

## FbxTransform::SetROffset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 221 · prototype

```
void FbxTransform::SetROffset(const FbxVector4 & pROffset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813120"></a>

## FbxTransform::SetRPivot

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 222 · prototype

```
void FbxTransform::SetRPivot(const FbxVector4 & pRPivot)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813121"></a>

## FbxTransform::SetSOffset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 223 · prototype

```
void FbxTransform::SetSOffset(const FbxVector4 & pSOffset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813122"></a>

## FbxTransform::SetSPivot

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 224 · prototype

```
void FbxTransform::SetSPivot(const FbxVector4 & pSPivot)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813123"></a>

## FbxTransform::SetPreRM

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 225 · prototype

```
void FbxTransform::SetPreRM(const FbxVector4 & pPreR)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813124"></a>

## FbxTransform::SetPostRM

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 226 · prototype

```
void FbxTransform::SetPostRM(const FbxVector4 & pPostR)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813125"></a>

## FbxTransform::GetRotationSpaceForLimitOnly

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 227 · prototype

```
bool FbxTransform::GetRotationSpaceForLimitOnly() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1813126"></a>

## FbxTransform::SetRotationSpaceForLimitOnly

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 228 · prototype

```
void FbxTransform::SetRotationSpaceForLimitOnly(bool pRotationSpaceForLimitOnly)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813127"></a>

## FbxTransform::DoF2LT

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 230 · prototype

```
void FbxTransform::DoF2LT(FbxVector4 & pLT,const FbxVector4 & pDoF,const FbxAMatrix & pLRM,const FbxAMatrix & pLSM)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813128"></a>

## FbxTransform::LT2DoF

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 231 · prototype

```
void FbxTransform::LT2DoF(FbxVector4 & pDoF,const FbxVector4 & pLT,const FbxAMatrix & pLRM,const FbxAMatrix & pLSM)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813129"></a>

## FbxTransform::DoF2LRM

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 232 · prototype

```
void FbxTransform::DoF2LRM(FbxAMatrix & pLRM,const FbxVector4 & pRDoF,bool pForLimit=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813130"></a>

## FbxTransform::LRM2DoF

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 233 · prototype

```
void FbxTransform::LRM2DoF(FbxVector4 & pRDoF,const FbxAMatrix & pLRM,bool pForLimit=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813131"></a>

## FbxTransform::LSM2GSM

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 234 · prototype

```
void FbxTransform::LSM2GSM(FbxAMatrix & pGSM,const FbxAMatrix & pPGSM,const FbxAMatrix & pLSM,const FbxAMatrix & pLRM,const FbxVector4 & pPLS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813132"></a>

## FbxTransform::GTRSM2GX

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 235 · prototype

```
void FbxTransform::GTRSM2GX(FbxAMatrix & pGX,const FbxVector4 & pGT,const FbxAMatrix & pGRM,const FbxAMatrix & pGSM)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813133"></a>

## FbxTransform::SumPivots

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 238 · prototype

```
void FbxTransform::SumPivots(FbxVector4 & pSum,const FbxAMatrix & pLRM,const FbxAMatrix & pLSM)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813134"></a>

## FbxTransform::RotationSpace::RotationSpace

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 245 · prototype

```
FbxTransform::RotationSpace::RotationSpace()
```

Реализация для этой записи пока не установлена.

<a id="sym-1813135"></a>

## FbxTransform::RotationSpace::HasPreRM

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 247 · prototype

```
bool FbxTransform::RotationSpace::HasPreRM() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1813136"></a>

## FbxTransform::RotationSpace::HasPostRM

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 248 · prototype

```
bool FbxTransform::RotationSpace::HasPostRM() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1813137"></a>

## FbxTransform::RotationSpace::GetPreRM

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 249 · prototype

```
void FbxTransform::RotationSpace::GetPreRM(FbxAMatrix & pPreRM) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1813138"></a>

## FbxTransform::RotationSpace::GetPostRM

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 250 · prototype

```
void FbxTransform::RotationSpace::GetPostRM(FbxAMatrix & pPostRM) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1813139"></a>

## FbxTransform::RotationSpace::SetPreRM

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 251 · prototype

```
void FbxTransform::RotationSpace::SetPreRM(const FbxVector4 & pPreR)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813140"></a>

## FbxTransform::RotationSpace::SetPostRM

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 252 · prototype

```
void FbxTransform::RotationSpace::SetPostRM(const FbxVector4 & pPostR)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813141"></a>

## FbxTransform::RotationSpace::DoF2LRM

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 253 · prototype

```
void FbxTransform::RotationSpace::DoF2LRM(FbxAMatrix & pLRM,const FbxVector4 & pRDoF)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813142"></a>

## FbxTransform::RotationSpace::LRM2DoF

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 254 · prototype

```
void FbxTransform::RotationSpace::LRM2DoF(FbxVector4 & pRDoF,const FbxAMatrix & pLRM)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813143"></a>

## FbxGetContinuousRotation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 277 · prototype

```
FBXSDK_DLL bool FbxGetContinuousRotation(FbxVector4 & pRes,const FbxVector4 & pRot,const FbxVector4 & pRef,const int * pOrder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813144"></a>

## FbxGetContinuousRotation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxtransforms.h, строка 278 · prototype

```
FBXSDK_DLL void FbxGetContinuousRotation(FbxVector4 & pRes,const FbxVector4 & pRot,const FbxVector4 & pRef)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813145"></a>

## FbxVector2::FbxVector2

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector2.h, строка 31 · prototype

```
FbxVector2::FbxVector2()
```

Комментарий исходника

```
@{
! Constructor.
```

<a id="sym-1813146"></a>

## FbxVector2::FbxVector2

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector2.h, строка 36 · prototype

```
FbxVector2::FbxVector2(const FbxVector2 & pVector2)
```

Комментарий исходника

```
Copy constructor.
\param pVector2 The vector copied to this one.
```

<a id="sym-1813147"></a>

## FbxVector2::FbxVector2

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector2.h, строка 42 · prototype

```
FbxVector2::FbxVector2(double pX,double pY)
```

Комментарий исходника

```
Constructor.
\param pX X component.
\param pY Y component.
```

<a id="sym-1813148"></a>

## FbxVector2::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector2.h, строка 53 · prototype

```
FbxVector2 & FbxVector2::operator =(const FbxVector2 & pVector2)
```

Комментарий исходника

```
Assignment operation.
\param pVector2   The vector assigned to this one.
\return           This vector after assignment.
```

<a id="sym-1813149"></a>

## FbxVector2::Set

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector2.h, строка 59 · prototype

```
void FbxVector2::Set(double pX,double pY)
```

Комментарий исходника

```
Set vector.
\param pX The X component value.
\param pY The Y component value.
```

<a id="sym-1813150"></a>

## FbxVector2::operator +

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector2.h, строка 71 · prototype

```
FbxVector2 FbxVector2::operator +(double pValue) const
```

Комментарий исходника

```
Add a value to all vector components.
\param pValue The value to add to each component of the vector.
\return           A new vector with the result of adding pValue to each component of this vector.
\remarks          The pValue parameter is not checked.
```

<a id="sym-1813151"></a>

## FbxVector2::operator -

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector2.h, строка 78 · prototype

```
FbxVector2 FbxVector2::operator -(double pValue) const
```

Комментарий исходника

```
Subtract a value from all vector components.
\param pValue The value to subtract from each component of the vector.
\return           A new vector with the result of subtracting pValue from each component of this vector.
\remarks          The pValue parameter is not checked.
```

<a id="sym-1813152"></a>

## FbxVector2::operator *

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector2.h, строка 85 · prototype

```
FbxVector2 FbxVector2::operator *(double pValue) const
```

Комментарий исходника

```
Multiply a value to all vector components.
\param pValue The value multiplying each component of the vector.
\return           A new vector with the result of multiplying each component of this vector by pValue.
\remarks          The pValue parameter is not checked.
```

<a id="sym-1813153"></a>

## FbxVector2::operator /

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector2.h, строка 92 · prototype

```
FbxVector2 FbxVector2::operator /(double pValue) const
```

Комментарий исходника

```
Divide all vector components by a value.
\param pValue The value dividing each component of the vector.
\return           A new vector with the result of dividing each component of this vector by pValue.
\remarks          The pValue parameter is not checked.
```

<a id="sym-1813154"></a>

## FbxVector2::operator +=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector2.h, строка 99 · prototype

```
FbxVector2 & FbxVector2::operator +=(double pValue)
```

Комментарий исходника

```
Add a value to all vector components.
\param pValue The value to add to each component of the vector.
\return           The result of adding pValue to each component of this vector, replacing this vector.
\remarks          The pValue parameter is not checked.
```

<a id="sym-1813155"></a>

## FbxVector2::operator -=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector2.h, строка 106 · prototype

```
FbxVector2 & FbxVector2::operator -=(double pValue)
```

Комментарий исходника

```
Subtract a value from all vector components.
\param pValue The value to subtract from each component of the vector.
\return           The result of subtracting pValue from each component of this vector, replacing this vector.
\remarks          The pValue parameter is not checked.
```

<a id="sym-1813156"></a>

## FbxVector2::operator *=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector2.h, строка 113 · prototype

```
FbxVector2 & FbxVector2::operator *=(double pValue)
```

Комментарий исходника

```
Multiply a value to all vector elements.
\param pValue The value multiplying each component of the vector.
\return           The result of multiplying each component of this vector by pValue, replacing this vector.
\remarks          The pValue parameter is not checked.
```

<a id="sym-1813157"></a>

## FbxVector2::operator /=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector2.h, строка 120 · prototype

```
FbxVector2 & FbxVector2::operator /=(double pValue)
```

Комментарий исходника

```
Divide all vector elements by a value.
\param pValue The value dividing each component of the vector.
\return           The result of multiplying each component of this vector by pValue, replacing this vector.
\remarks          The pValue parameter is not checked.
```

<a id="sym-1813158"></a>

## FbxVector2::operator -

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector2.h, строка 130 · prototype

```
FbxVector2 FbxVector2::operator -() const
```

Комментарий исходника

```
Unary minus operator.
\return The vector that is the negation of \c this.
```

<a id="sym-1813159"></a>

## FbxVector2::operator +

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector2.h, строка 137 · prototype

```
FbxVector2 FbxVector2::operator +(const FbxVector2 & pVector) const
```

Комментарий исходника

```
Add two vectors together.
\param pVector Vector to add.
\return            The result of this vector + pVector.
\remarks           The values in pVector are not checked.
```

<a id="sym-1813160"></a>

## FbxVector2::operator -

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector2.h, строка 144 · prototype

```
FbxVector2 FbxVector2::operator -(const FbxVector2 & pVector) const
```

Комментарий исходника

```
Subtract a vector from another vector.
\param pVector Vector to subtract.
\return            The result of this vector - pVector.
\remarks           The values in pVector are not checked.
```

<a id="sym-1813161"></a>

## FbxVector2::operator *

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector2.h, строка 151 · prototype

```
FbxVector2 FbxVector2::operator *(const FbxVector2 & pVector) const
```

Комментарий исходника

```
Memberwise multiplication of two vectors.
\param pVector      Multiplying vector.
\return             The result of this vector * pVector.
\remarks            The values in pVector are not checked.
```

<a id="sym-1813162"></a>

## FbxVector2::operator /

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector2.h, строка 158 · prototype

```
FbxVector2 FbxVector2::operator /(const FbxVector2 & pVector) const
```

Комментарий исходника

```
Memberwise division of a vector with another vector.
\param pVector     Dividing vector.
\return            The result of this vector / pVector.
\remarks           The values in pVector are not checked.
```

<a id="sym-1813163"></a>

## FbxVector2::operator +=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector2.h, строка 165 · prototype

```
FbxVector2 & FbxVector2::operator +=(const FbxVector2 & pVector)
```

Комментарий исходника

```
Add two vectors together.
\param pVector Vector to add.
\return            The result of this vector + pVector, replacing this vector.
\remarks           The values in pVector are not checked.
```

<a id="sym-1813164"></a>

## FbxVector2::operator -=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector2.h, строка 172 · prototype

```
FbxVector2 & FbxVector2::operator -=(const FbxVector2 & pVector)
```

Комментарий исходника

```
Subtract a vector from another vector.
\param pVector Vector to subtract.
\return            The result of this vector - pVector, replacing this vector.
\remarks           The values in pVector are not checked.
```

<a id="sym-1813165"></a>

## FbxVector2::operator *=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector2.h, строка 179 · prototype

```
FbxVector2 & FbxVector2::operator *=(const FbxVector2 & pVector)
```

Комментарий исходника

```
Memberwise multiplication of two vectors.
\param pVector Multiplying vector.
\return            The result of this vector * pVector, replacing this vector.
\remarks           The values in pVector are not checked.
```

<a id="sym-1813166"></a>

## FbxVector2::operator /=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector2.h, строка 187 · prototype

```
FbxVector2 & FbxVector2::operator /=(const FbxVector2 & pVector)
```

Комментарий исходника

```
Memberwise division of a vector with another vector.
\param pVector Dividing vector.
\remarks           The values in pVector are not checked.
\return            The result of this vector / pVector, replacing this vector.
\remarks           The values in pVector are not checked.
```

<a id="sym-1813167"></a>

## FbxVector2::DotProduct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector2.h, строка 193 · prototype

```
double FbxVector2::DotProduct(const FbxVector2 & pVector) const
```

Комментарий исходника

```
Calculate the dot product of two vectors.
\param pVector The second vector.
\return The dot product value.
```

<a id="sym-1813168"></a>

## FbxVector2::operator ==

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector2.h, строка 204 · prototype

```
bool FbxVector2::operator ==(const FbxVector2 & pVector) const
```

Комментарий исходника

```
Equivalence operator.
\param pVector The vector to be compared to \e this.
\return            \c true if the two vectors are equal (each element is within a FBXSDK_TOLERANCE tolerance), \c false otherwise.
```

<a id="sym-1813169"></a>

## FbxVector2::operator !=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector2.h, строка 210 · prototype

```
bool FbxVector2::operator !=(const FbxVector2 & pVector) const
```

Комментарий исходника

```
Non-equivalence operator.
\param pVector The vector to be compared to \e this.
\return            \c false if the two vectors are equal (each element is within a FBXSDK_TOLERANCE tolerance), \c true otherwise.
```

<a id="sym-1813170"></a>

## FbxVector2::Length

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector2.h, строка 220 · prototype

```
double FbxVector2::Length() const
```

Комментарий исходника

```
Get the vector's length.
\return The mathematical length of the vector.
```

<a id="sym-1813171"></a>

## FbxVector2::SquareLength

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector2.h, строка 225 · prototype

```
double FbxVector2::SquareLength() const
```

Комментарий исходника

```
Get the vector's length squared.
\return The mathematical square length of the vector.
```

<a id="sym-1813172"></a>

## FbxVector2::Distance

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector2.h, строка 231 · prototype

```
double FbxVector2::Distance(const FbxVector2 & pVector) const
```

Комментарий исходника

```
Find the distance between 2 vectors.
\param pVector The second vector.
\return The mathematical distance between the two vectors.
```

<a id="sym-1813173"></a>

## FbxVector2::Normalize

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector2.h, строка 234 · prototype

```
void FbxVector2::Normalize()
```

Комментарий исходника

```
! Normalize the vector, length set to 1.
```

<a id="sym-1813174"></a>

## FbxVector2::operator double*

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector2.h, строка 242 · prototype

```
FbxVector2::operator double*()
```

Комментарий исходника

```
@{
! Cast the vector in a double pointer.
```

<a id="sym-1813175"></a>

## FbxVector2::operator const double*

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector2.h, строка 245 · prototype

```
FbxVector2::operator const double*() const
```

Комментарий исходника

```
! Cast the vector in a const double pointer.
```

<a id="sym-1813176"></a>

## FbxVector2::IsZero

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector2.h, строка 251 · prototype

```
bool FbxVector2::IsZero(int pSize=2) const
```

Комментарий исходника

```
Find out if the vector is equal to zero.
\param pSize The number of element to test, starting at beginning. Value must range between [1, 2].
\return \c true if all elements of the vector are zero, \c false otherwise.
```

<a id="sym-1813177"></a>

## FbxVector2::FixIncorrectValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector2.h, строка 254 · prototype

```
void FbxVector2::FixIncorrectValue()
```

Комментарий исходника

```
Fix value like 1.#IND, 1.#INF, nan, and inf
```

<a id="sym-1813178"></a>

## FbxVector4::FbxVector4

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector4.h, строка 33 · prototype

```
FbxVector4::FbxVector4()
```

Комментарий исходника

```
@{
! Constructor.
```

<a id="sym-1813179"></a>

## FbxVector4::FbxVector4

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector4.h, строка 38 · prototype

```
FbxVector4::FbxVector4(const FbxVector4 & pVector4)
```

Комментарий исходника

```
Copy constructor.
\param pVector4   The vector copied to this one.
```

<a id="sym-1813180"></a>

## FbxVector4::FbxVector4

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector4.h, строка 46 · prototype

```
FbxVector4::FbxVector4(double pX,double pY,double pZ,double pW=1.0)
```

Комментарий исходника

```
Constructor.
\param pX X component.
\param pY Y component.
\param pZ Z component.
\param pW W component.
```

<a id="sym-1813181"></a>

## FbxVector4::FbxVector4

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector4.h, строка 51 · prototype

```
FbxVector4::FbxVector4(const double pValue[4])
```

Комментарий исходника

```
Constructor.
\param pValue X,Y,Z,W components.
```

<a id="sym-1813182"></a>

## FbxVector4::FbxVector4

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector4.h, строка 57 · prototype

```
FbxVector4::FbxVector4(const FbxDouble3 & pValue)
```

Комментарий исходника

```
Constructor.
\param pValue X,Y,Z components.
\remarks The fourth component of this object is assigned 1.
```

<a id="sym-1813183"></a>

## FbxVector4::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector4.h, строка 68 · prototype

```
FbxVector4 & FbxVector4::operator =(const FbxVector4 & pVector4)
```

Комментарий исходника

```
Assignment operation.
\param pVector4  The vector assigned to this one.
\return          This vector after assignment.
```

<a id="sym-1813184"></a>

## FbxVector4::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector4.h, строка 74 · prototype

```
FbxVector4 & FbxVector4::operator =(const double * pValue)
```

Комментарий исходника

```
Assignment operation.
\param pValue    The pointer to an array whose elements are assigned to this vector.
\return          This vector after assignment.
```

<a id="sym-1813185"></a>

## FbxVector4::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector4.h, строка 81 · prototype

```
FbxVector4 & FbxVector4::operator =(const FbxDouble3 & pValue)
```

Комментарий исходника

```
Assignment operation.
\param pValue    The vector with 3 elements assigned to this vector.
\return          This vector after assignment.
\remarks         The first three elements are assigned with pValue. The fourth element is set as 1.0
```

<a id="sym-1813186"></a>

## FbxVector4::Set

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector4.h, строка 89 · prototype

```
void FbxVector4::Set(double pX,double pY,double pZ,double pW=1.0)
```

Комментарий исходника

```
Set vector.
\param pX The X component value.
\param pY The Y component value.
\param pZ The Z component value.
\param pW The W component value.
```

<a id="sym-1813187"></a>

## FbxVector4::operator +

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector4.h, строка 101 · prototype

```
FbxVector4 FbxVector4::operator +(double pValue) const
```

Комментарий исходника

```
Add a value to all vector components.
\param pValue The value to add to each component of the vector.
\return New vector.
\remarks          The passed value is not checked.
```

<a id="sym-1813188"></a>

## FbxVector4::operator -

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector4.h, строка 108 · prototype

```
FbxVector4 FbxVector4::operator -(double pValue) const
```

Комментарий исходника

```
Subtract a value from all vector components.
\param pValue The value to subtract from each component of the vector.
\return New vector.
\remarks          The passed value is not checked.
```

<a id="sym-1813189"></a>

## FbxVector4::operator *

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector4.h, строка 115 · prototype

```
FbxVector4 FbxVector4::operator *(double pValue) const
```

Комментарий исходника

```
Multiply a value to all vector components.
\param pValue The value multiplying each component of the vector.
\return New vector.
\remarks          The passed value is not checked.
```

<a id="sym-1813190"></a>

## FbxVector4::operator /

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector4.h, строка 122 · prototype

```
FbxVector4 FbxVector4::operator /(double pValue) const
```

Комментарий исходника

```
Divide all vector components by a value.
\param pValue The value dividing each component of the vector.
\return New vector.
\remarks          The passed value is not checked.
```

<a id="sym-1813191"></a>

## FbxVector4::operator +=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector4.h, строка 129 · prototype

```
FbxVector4 & FbxVector4::operator +=(double pValue)
```

Комментарий исходника

```
Add a value to all vector components.
\param pValue The value to add to each component of the vector.
\return \e this updated with the operation result.
\remarks          The passed value is not checked.
```

<a id="sym-1813192"></a>

## FbxVector4::operator -=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector4.h, строка 136 · prototype

```
FbxVector4 & FbxVector4::operator -=(double pValue)
```

Комментарий исходника

```
Subtract a value from all vector components.
\param pValue The value to subtract from each component of the vector.
\return \e this updated with the operation result.
\remarks          The passed value is not checked.
```

<a id="sym-1813193"></a>

## FbxVector4::operator *=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector4.h, строка 143 · prototype

```
FbxVector4 & FbxVector4::operator *=(double pValue)
```

Комментарий исходника

```
Multiply a value to all vector elements.
\param pValue The value multiplying each component of the vector.
\return \e this updated with the operation result.
\remarks          The passed value is not checked.
```

<a id="sym-1813194"></a>

## FbxVector4::operator /=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector4.h, строка 150 · prototype

```
FbxVector4 & FbxVector4::operator /=(double pValue)
```

Комментарий исходника

```
Divide all vector elements by a value.
\param pValue The value dividing each component of the vector.
\return \e this updated with the operation result.
\remarks          The passed value is not checked.
```

<a id="sym-1813195"></a>

## FbxVector4::operator -

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector4.h, строка 160 · prototype

```
FbxVector4 FbxVector4::operator -() const
```

Комментарий исходника

```
Unary minus operator.
\return The vector that is the negation of \c this.
```

<a id="sym-1813196"></a>

## FbxVector4::operator +

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector4.h, строка 167 · prototype

```
FbxVector4 FbxVector4::operator +(const FbxVector4 & pVector) const
```

Комментарий исходника

```
Add two vectors together.
\param pVector Vector to add.
\return The vector v' = this + pVector.
\remarks           The values in pVector are not checked.
```

<a id="sym-1813197"></a>

## FbxVector4::operator -

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector4.h, строка 174 · prototype

```
FbxVector4 FbxVector4::operator -(const FbxVector4 & pVector) const
```

Комментарий исходника

```
Subtract a vector from another vector.
\param pVector Vector to subtract.
\return The vector v' = this - pVector.
\remarks           The values in pVector are not checked.
```

<a id="sym-1813198"></a>

## FbxVector4::operator *

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector4.h, строка 181 · prototype

```
FbxVector4 FbxVector4::operator *(const FbxVector4 & pVector) const
```

Комментарий исходника

```
Memberwise multiplication of two vectors.
\param pVector Multiplying vector.
\return The vector v' = this * pVector.
\remarks           The values in pVector are not checked.
```

<a id="sym-1813199"></a>

## FbxVector4::operator /

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector4.h, строка 188 · prototype

```
FbxVector4 FbxVector4::operator /(const FbxVector4 & pVector) const
```

Комментарий исходника

```
Memberwise division of a vector with another vector.
\param pVector Dividing vector.
\return The vector v[i]' = this[i] / pVector[i].
\remarks           The values in pVector are not checked.
```

<a id="sym-1813200"></a>

## FbxVector4::operator +=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector4.h, строка 195 · prototype

```
FbxVector4 & FbxVector4::operator +=(const FbxVector4 & pVector)
```

Комментарий исходника

```
Add two vectors together.
\param pVector Vector to add.
\return \e this updated with the operation result.
\remarks           The values in pVector are not checked.
```

<a id="sym-1813201"></a>

## FbxVector4::operator -=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector4.h, строка 202 · prototype

```
FbxVector4 & FbxVector4::operator -=(const FbxVector4 & pVector)
```

Комментарий исходника

```
Subtract a vector from another vector.
\param pVector Vector to subtract.
\return \e this updated with the operation result.
\remarks           The values in pVector are not checked.
```

<a id="sym-1813202"></a>

## FbxVector4::operator *=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector4.h, строка 209 · prototype

```
FbxVector4 & FbxVector4::operator *=(const FbxVector4 & pVector)
```

Комментарий исходника

```
Memberwise multiplication of two vectors.
\param pVector Multiplying vector.
\return \e this updated with the operation result.
\remarks           The values in pVector are not checked.
```

<a id="sym-1813203"></a>

## FbxVector4::operator /=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector4.h, строка 216 · prototype

```
FbxVector4 & FbxVector4::operator /=(const FbxVector4 & pVector)
```

Комментарий исходника

```
Memberwise division of a vector with another vector.
\param pVector Dividing vector.
\return \e this updated with the operation result.
\remarks           The values in pVector are not checked.
```

<a id="sym-1813204"></a>

## FbxVector4::DotProduct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector4.h, строка 223 · prototype

```
double FbxVector4::DotProduct(const FbxVector4 & pVector) const
```

Комментарий исходника

```
Calculate the dot product of two vectors.
\param pVector The second vector.
\return The dot product value.
\remarks           Being considered as a XYZ vector with a weight, only the 3 first elements are considered in this operation.
```

<a id="sym-1813205"></a>

## FbxVector4::CrossProduct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector4.h, строка 230 · prototype

```
FbxVector4 FbxVector4::CrossProduct(const FbxVector4 & pVector) const
```

Комментарий исходника

```
Calculate the cross product of two vectors.
\param pVector The second vector.
\return The cross product vector.
\remarks           Being considered as a XYZ vector with a weight, only the first 3 elements are considered in this operation.
```

<a id="sym-1813206"></a>

## FbxVector4::AxisAlignmentInEulerAngle

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector4.h, строка 240 · prototype

```
bool FbxVector4::AxisAlignmentInEulerAngle(const FbxVector4 & pAB,const FbxVector4 & pA,const FbxVector4 & pB,FbxVector4 & pAngles)
```

Комментарий исходника

```
Calculate the Euler rotation required to align axis pAB-pA on pAB-pB.
\param pAB The intersection of the 2 axis.
\param pA A point on axis to be aligned.
\param pB A point on reference axis.
\param pAngles Resulting euler angles.
\return \c true on success.
\remarks           Being considered as a XYZ vector with a weight, only the first 3 elements are considered in this operation.
```

<a id="sym-1813207"></a>

## FbxVector4::operator ==

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector4.h, строка 251 · prototype

```
bool FbxVector4::operator ==(const FbxVector4 & pVector) const
```

Комментарий исходника

```
Equivalence operator.
\param pVector The vector to be compared to \e this.
\return            \c true if the two vectors are equal (each element is within a FBXSDK_TOLERANCE tolerance) and \c false otherwise.
```

<a id="sym-1813208"></a>

## FbxVector4::operator !=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector4.h, строка 257 · prototype

```
bool FbxVector4::operator !=(const FbxVector4 & pVector) const
```

Комментарий исходника

```
Non equivalence operator.
\param pVector The vector to be compared to \e this.
\return            \c false if the two vectors are equal (each element is within a FBXSDK_TOLERANCE tolerance) and \c true otherwise.
```

<a id="sym-1813209"></a>

## FbxVector4::Length

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector4.h, строка 268 · prototype

```
double FbxVector4::Length() const
```

Комментарий исходника

```
Get the vector's length.
\return The mathematical length of the vector.
\remarks     Being considered as a XYZ vector with a weight, only the first 3 elements are considered in this operation.
```

<a id="sym-1813210"></a>

## FbxVector4::SquareLength

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector4.h, строка 274 · prototype

```
double FbxVector4::SquareLength() const
```

Комментарий исходника

```
Get the vector's length squared.
\return The mathematical square length of the vector.
\remarks     Being considered as a XYZ vector with a weight, only the first 3 elements are considered in this operation.
```

<a id="sym-1813211"></a>

## FbxVector4::Distance

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector4.h, строка 281 · prototype

```
double FbxVector4::Distance(const FbxVector4 & pVector) const
```

Комментарий исходника

```
Find the distance between 2 vectors.
\param pVector The second vector.
\return The mathematical distance between the two vectors.
\remarks           Being considered as a XYZ vector with a weight, only the 3 first elements are considered in this operation.
```

<a id="sym-1813212"></a>

## FbxVector4::Normalize

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector4.h, строка 286 · prototype

```
void FbxVector4::Normalize()
```

Комментарий исходника

```
Normalize the vector, length set to 1.
\remarks     Being considered as a XYZ vector with a weight, only the first 3 elements are considered in this operation.
```

<a id="sym-1813213"></a>

## FbxVector4::SetXYZ

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector4.h, строка 292 · prototype

```
void FbxVector4::SetXYZ(const FbxQuaternion pQuat)
```

Комментарий исходника

```
Set the Euler XYZ from a Quaternion.
\param pQuat    Quaternion from which Euler XYZ information is got.
```

<a id="sym-1813214"></a>

## FbxVector4::operator double*

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector4.h, строка 300 · prototype

```
FbxVector4::operator double*()
```

Комментарий исходника

```
@{
! Cast the vector in a double pointer.
```

<a id="sym-1813215"></a>

## FbxVector4::operator const double*

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector4.h, строка 303 · prototype

```
FbxVector4::operator const double*() const
```

Комментарий исходника

```
! Cast the vector in a const double pointer.
```

<a id="sym-1813216"></a>

## FbxVector4::IsZero

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector4.h, строка 309 · prototype

```
bool FbxVector4::IsZero(int pSize=4) const
```

Комментарий исходника

```
Find out if the vector is equal to zero.
\param pSize The number of element to test, starting at beginning. Value must range between [1, 4].
\return \c true if all elements of the vector are zero, \c false otherwise.
```

<a id="sym-1813217"></a>

## FbxVector4::FixIncorrectValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector4.h, строка 312 · prototype

```
void FbxVector4::FixIncorrectValue()
```

Комментарий исходника

```
Fix value like 1.#IND, 1.#INF, nan, and inf
```

<a id="sym-1813218"></a>

## FbxVector4::Compare

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxvector4.h, строка 318 · prototype

```
int FbxVector4::Compare(const FbxVector4 & pV,const double pThreshold=FBXSDK_TOLERANCE) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1813219"></a>

## FbxAtomOp::Inc

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxatomic.h, строка 25 · prototype

```
void FbxAtomOp::Inc(volatile FbxAtomic * pPtr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813220"></a>

## FbxAtomOp::Dec

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxatomic.h, строка 26 · prototype

```
void FbxAtomOp::Dec(volatile FbxAtomic * pPtr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813221"></a>

## FbxAtomOp::Add

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxatomic.h, строка 27 · prototype

```
bool FbxAtomOp::Add(volatile FbxAtomic * pPtr,FbxAtomic pVal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813222"></a>

## FbxAtomOp::Sub

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxatomic.h, строка 28 · prototype

```
bool FbxAtomOp::Sub(volatile FbxAtomic * pPtr,FbxAtomic pVal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813223"></a>

## FbxAtomOp::And

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxatomic.h, строка 29 · prototype

```
bool FbxAtomOp::And(volatile FbxAtomic * pPtr,FbxAtomic pVal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813224"></a>

## FbxAtomOp::Or

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxatomic.h, строка 30 · prototype

```
bool FbxAtomOp::Or(volatile FbxAtomic * pPtr,FbxAtomic pVal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813225"></a>

## FbxAtomOp::Nand

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxatomic.h, строка 31 · prototype

```
bool FbxAtomOp::Nand(volatile FbxAtomic * pPtr,FbxAtomic pVal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813226"></a>

## FbxAtomOp::Xor

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxatomic.h, строка 32 · prototype

```
bool FbxAtomOp::Xor(volatile FbxAtomic * pPtr,FbxAtomic pVal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813227"></a>

## FbxAtomOp::CompareAndSwap

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxatomic.h, строка 33 · prototype

```
bool FbxAtomOp::CompareAndSwap(volatile FbxAtomic * pPtr,FbxAtomic pOld,FbxAtomic pSwap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813228"></a>

## FbxAtomOp::TestAndSet

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxatomic.h, строка 34 · prototype

```
FbxAtomic FbxAtomOp::TestAndSet(volatile FbxAtomic * pPtr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813229"></a>

## FbxAtomOp::FetchAndSwap

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxatomic.h, строка 35 · prototype

```
FbxAtomic FbxAtomOp::FetchAndSwap(volatile FbxAtomic * pPtr,FbxAtomic pSwap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813230"></a>

## FbxAtomOp::FetchAndInc

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxatomic.h, строка 36 · prototype

```
FbxAtomic FbxAtomOp::FetchAndInc(volatile FbxAtomic * pPtr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813231"></a>

## FbxAtomOp::FetchAndDec

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxatomic.h, строка 37 · prototype

```
FbxAtomic FbxAtomOp::FetchAndDec(volatile FbxAtomic * pPtr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813232"></a>

## FbxAtomOp::FetchAndAdd

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxatomic.h, строка 38 · prototype

```
FbxAtomic FbxAtomOp::FetchAndAdd(volatile FbxAtomic * pPtr,FbxAtomic pVal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813233"></a>

## FbxAtomOp::FetchAndSub

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxatomic.h, строка 39 · prototype

```
FbxAtomic FbxAtomOp::FetchAndSub(volatile FbxAtomic * pPtr,FbxAtomic pVal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813234"></a>

## FbxAtomOp::FetchAndOr

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxatomic.h, строка 40 · prototype

```
FbxAtomic FbxAtomOp::FetchAndOr(volatile FbxAtomic * pPtr,FbxAtomic pVal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813235"></a>

## FbxAtomOp::FetchAndAnd

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxatomic.h, строка 41 · prototype

```
FbxAtomic FbxAtomOp::FetchAndAnd(volatile FbxAtomic * pPtr,FbxAtomic pVal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813236"></a>

## FbxAtomOp::FetchAndXor

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxatomic.h, строка 42 · prototype

```
FbxAtomic FbxAtomOp::FetchAndXor(volatile FbxAtomic * pPtr,FbxAtomic pVal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813237"></a>

## FbxAtomOp::FetchAndNand

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxatomic.h, строка 43 · prototype

```
FbxAtomic FbxAtomOp::FetchAndNand(volatile FbxAtomic * pPtr,FbxAtomic pVal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813238"></a>

## FbxAtomOp::IncAndFetch

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxatomic.h, строка 44 · prototype

```
FbxAtomic FbxAtomOp::IncAndFetch(volatile FbxAtomic * pPtr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813239"></a>

## FbxAtomOp::DecAndFetch

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxatomic.h, строка 45 · prototype

```
FbxAtomic FbxAtomOp::DecAndFetch(volatile FbxAtomic * pPtr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813240"></a>

## FbxAtomOp::AddAndFetch

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxatomic.h, строка 46 · prototype

```
FbxAtomic FbxAtomOp::AddAndFetch(volatile FbxAtomic * pPtr,FbxAtomic pVal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813241"></a>

## FbxAtomOp::SubAndFetch

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxatomic.h, строка 47 · prototype

```
FbxAtomic FbxAtomOp::SubAndFetch(volatile FbxAtomic * pPtr,FbxAtomic pVal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813242"></a>

## FbxAtomOp::OrAndFetch

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxatomic.h, строка 48 · prototype

```
FbxAtomic FbxAtomOp::OrAndFetch(volatile FbxAtomic * pPtr,FbxAtomic pVal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813243"></a>

## FbxAtomOp::AndAndFetch

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxatomic.h, строка 49 · prototype

```
FbxAtomic FbxAtomOp::AndAndFetch(volatile FbxAtomic * pPtr,FbxAtomic pVal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813244"></a>

## FbxAtomOp::XorAndFetch

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxatomic.h, строка 50 · prototype

```
FbxAtomic FbxAtomOp::XorAndFetch(volatile FbxAtomic * pPtr,FbxAtomic pVal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813245"></a>

## FbxAtomOp::NandAndFetch

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxatomic.h, строка 51 · prototype

```
FbxAtomic FbxAtomOp::NandAndFetch(volatile FbxAtomic * pPtr,FbxAtomic pVal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813246"></a>

## FbxSleep

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxclock.h, строка 25 · prototype

```
FBXSDK_DLL void FbxSleep(int pMilliseconds)
```

Комментарий исходника

```
Put the current thread to sleep.
\param pMilliseconds The duration of the sleep in milli-seconds.
```

<a id="sym-1813247"></a>

## FbxGetHighResCounter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxclock.h, строка 31 · prototype

```
FBXSDK_DLL FbxLongLong FbxGetHighResCounter()
```

Комментарий исходника

```
Retrieves the current value of the high-resolution performance counter.
\return The current value of the high-resolution performance counter, in "counts".
\remarks To convert "counts" into time, divide it by the frequency available from FbxGetHighResFrequency().
```

<a id="sym-1813248"></a>

## FbxGetHighResFrequency

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxclock.h, строка 38 · prototype

```
FBXSDK_DLL FbxLongLong FbxGetHighResFrequency()
```

Комментарий исходника

```
Retrieves the frequency of the high-resolution performance counter.
\return The frequency of the high-resolution performance counter value, in "counts" per second.
\remarks The first time this function is called, the frequency is queried from the system and then cached
so that further requests are fast. This means it is guaranteed to not change during run-time.
```

<a id="sym-1813249"></a>

## FbxSpinLock::FbxSpinLock

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxsync.h, строка 41 · prototype

```
FbxSpinLock::FbxSpinLock()
```

Вхождение вызова · строки 41–41

```
41 В теле другой функции вызывается FbxSpinLock(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1813250"></a>

## FbxSpinLock::Acquire

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxsync.h, строка 44 · prototype

```
void FbxSpinLock::Acquire()
```

Комментарий исходника

```
Acquire the lock; thread will wait indefinitely until it is available.
```

<a id="sym-1813251"></a>

## FbxSpinLock::Release

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxsync.h, строка 47 · prototype

```
void FbxSpinLock::Release()
```

Комментарий исходника

```
Release the lock; this will allow other threads to acquire the lock if they are waiting.
```

<a id="sym-1813252"></a>

## FbxMutex::FbxMutex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxsync.h, строка 66 · prototype

```
FbxMutex::FbxMutex(bool pInitialOwnership=false)
```

Комментарий исходника

```
Constructor
\param pInitialOwnership If pInitialOwnership is true, the lock will be initialized as being locked by the
current thread.
```

<a id="sym-1813253"></a>

## FbxMutex::~FbxMutex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxsync.h, строка 67 · prototype

```
FbxMutex::~FbxMutex()
```

Реализация для этой записи пока не установлена.

<a id="sym-1813254"></a>

## FbxMutex::Acquire

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxsync.h, строка 72 · prototype

```
void FbxMutex::Acquire()
```

Комментарий исходника

```
Acquire the lock; thread will wait indefinitely until it is available.
\remarks The same thread can acquire the lock multiple times without blocking.
```

<a id="sym-1813255"></a>

## FbxMutex::TryAcquire

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxsync.h, строка 79 · prototype

```
bool FbxMutex::TryAcquire(unsigned int pRetryCount)
```

Комментарий исходника

```
Try acquiring the lock; thread will not wait if it is not available.
\param pRetryCount The number of retries in case the lock is not available.
\return True if the lock is acquired, false otherwise.
\remarks The same thread can acquire the lock multiple times without blocking.
```

<a id="sym-1813256"></a>

## FbxMutex::Release

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxsync.h, строка 85 · prototype

```
void FbxMutex::Release()
```

Комментарий исходника

```
Release the lock; this will allow other threads to acquire the lock if they are waiting.
\remarks Only the owner thread should call Release(), and it needs to be released as many times as it was
acquired.
```

<a id="sym-1813257"></a>

## FbxSemaphore::FbxSemaphore

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxsync.h, строка 99 · prototype

```
FbxSemaphore::FbxSemaphore()
```

Вхождение вызова · строки 99–99

```
99 В теле другой функции вызывается FbxSemaphore(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1813258"></a>

## FbxSemaphore::~FbxSemaphore

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxsync.h, строка 100 · prototype

```
FbxSemaphore::~FbxSemaphore()
```

Реализация для этой записи пока не установлена.

<a id="sym-1813259"></a>

## FbxSemaphore::Wait

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxsync.h, строка 107 · prototype

```
bool FbxSemaphore::Wait(unsigned int pCount=1)
```

Комментарий исходника

```
Wait indefinitely until the semaphore as been signaled as many times as specified.
\param pCount Number of signal to wait before this function returns.
\return True if the wait exit without errors.
\remarks If pCount is set to zero, this function returns immediately without waiting.
```

<a id="sym-1813260"></a>

## FbxSemaphore::Signal

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxsync.h, строка 113 · prototype

```
bool FbxSemaphore::Signal(unsigned int pCount=1)
```

Комментарий исходника

```
Signal the semaphore as many times as specified.
\param pCount The number of signal to send to the semaphore.
\return True if the semaphore was signaled without errors.
```

<a id="sym-1813261"></a>

## FbxGate::FbxGate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxsync.h, строка 126 · prototype

```
FbxGate::FbxGate()
```

Вхождение вызова · строки 126–126

```
126 В теле другой функции вызывается FbxGate(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1813262"></a>

## FbxGate::~FbxGate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxsync.h, строка 127 · prototype

```
FbxGate::~FbxGate()
```

Реализация для этой записи пока не установлена.

<a id="sym-1813263"></a>

## FbxGate::Open

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxsync.h, строка 132 · prototype

```
void FbxGate::Open()
```

Комментарий исходника

```
Open the gate to release all threads waiting.
\remarks All waiting threads will unblock until the gate is closed.
```

<a id="sym-1813264"></a>

## FbxGate::Close

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxsync.h, строка 135 · prototype

```
void FbxGate::Close()
```

Комментарий исходника

```
Close the gate so that the next time a thread call Wait() it will be blocked.
```

<a id="sym-1813265"></a>

## FbxGate::IsOpen

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxsync.h, строка 140 · prototype

```
bool FbxGate::IsOpen()
```

Комментарий исходника

```
Check if the gate is open.
\return True if the gate is open, otherwise false.
```

<a id="sym-1813266"></a>

## FbxGate::Wait

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxsync.h, строка 146 · prototype

```
bool FbxGate::Wait()
```

Комментарий исходника

```
Wait indefinitely until the gate open.
\return True if the wait completed without errors.
\remarks If the gate is already open, this function returns immediately.
```

<a id="sym-1813267"></a>

## FbxSyncStack::Item::Item

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxsync.h, строка 161 · function

```
FbxSyncStack::Item::Item()
```

Выполняет присваивание mNext из NULL. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 161–161

```
161 Записывает в mNext значение NULL
```

<a id="sym-1813268"></a>

## FbxSyncStack::Item::Set

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxsync.h, строка 162 · function

```
Item * FbxSyncStack::Item::Set(Item * pNext)
```

AST · строки 162–162

```
162 Возвращает mNext = pNext
```

<a id="sym-1813269"></a>

## FbxSyncStack::Item::Next

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxsync.h, строка 163 · function

```
Item * FbxSyncStack::Item::Next()
```

AST · строки 163–163

```
163 Возвращает mNext
```

<a id="sym-1813270"></a>

## FbxSyncStack::FbxSyncStack

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxsync.h, строка 167 · prototype

```
FbxSyncStack::FbxSyncStack()
```

Комментарий исходника

```
! Constructor
```

<a id="sym-1813271"></a>

## FbxSyncStack::Push

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxsync.h, строка 172 · prototype

```
void FbxSyncStack::Push(Item * pItem)
```

Комментарий исходника

```
Add an item on the top of the stack.
\param pItem The item to add on top of the stack.
```

<a id="sym-1813272"></a>

## FbxSyncStack::Pop

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxsync.h, строка 177 · prototype

```
Item * FbxSyncStack::Pop()
```

Комментарий исходника

```
Remove the item on the top of the stack.
\return Returns the item on top of the stack, otherwise NULL if stack empty.
```

<a id="sym-1813273"></a>

## FbxThread::FbxThread

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxthread.h, строка 40 · prototype

```
FbxThread::FbxThread(FbxThreadProc pProc,void * pArg,bool pSuspend=false)
```

Комментарий исходника

```
Constructor
\param pProc The procedure called upon thread startup.
\param pArg The arguments passed to the procedure.
\param pSuspend Start the thread suspended.
```

<a id="sym-1813274"></a>

## FbxThread::FbxThread

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxthread.h, строка 48 · prototype

```
FbxThread::FbxThread(FbxThreadProc pProc,void * pArg,EPriority pPriority,bool pSuspend=false)
```

Комментарий исходника

```
Constructor
\param pProc The procedure called upon thread startup.
\param pArg The arguments passed to the procedure.
\param pPriority The thread priority to set upon creation.
\param pSuspend Start the thread suspended.
```

<a id="sym-1813275"></a>

## FbxThread::~FbxThread

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxthread.h, строка 51 · prototype

```
FbxThread::~FbxThread()
```

Комментарий исходника

```
! Destructor
```

<a id="sym-1813276"></a>

## FbxThread::Suspend

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxthread.h, строка 58 · prototype

```
bool FbxThread::Suspend()
```

Комментарий исходника

```
Suspend the execution of the thread.
\return Return true if the thread was successfully suspended, otherwise false.
\remarks It should be used only if you can control where the thread will be suspended in its procedure,
otherwise the state of the thread and its memory is unknown, since the code will stop anywhere.
```

<a id="sym-1813277"></a>

## FbxThread::Resume

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxthread.h, строка 63 · prototype

```
bool FbxThread::Resume()
```

Комментарий исходника

```
Resume the execution of the thread.
\return Return true if the thread was successfully resumed, otherwise false.
```

<a id="sym-1813278"></a>

## FbxThread::Join

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxthread.h, строка 68 · prototype

```
bool FbxThread::Join()
```

Комментарий исходника

```
Wait for the thread completion.
\return True if the thread successfully returned from its procedure.
```

<a id="sym-1813279"></a>

## FbxThread::Kill

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxthread.h, строка 73 · prototype

```
bool FbxThread::Kill()
```

Комментарий исходника

```
Do not wait for the thread completion and terminate it.
\return True if the thread successfully died.
```

<a id="sym-1813280"></a>

## FbxThread::GetPriority

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxthread.h, строка 78 · prototype

```
EPriority FbxThread::GetPriority()
```

Комментарий исходника

```
Retrieve the priority of the thread.
\return The thread's priority.
```

<a id="sym-1813281"></a>

## FbxThread::SetPriority

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxthread.h, строка 84 · prototype

```
bool FbxThread::SetPriority(EPriority pPriority)
```

Комментарий исходника

```
Set the thread priority.
\param pPriority The priority to set to this thread.
\return True if the thread priority was successfully changed.
```

<a id="sym-1813282"></a>

## FbxThread::GetState

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/sync/fbxthread.h, строка 89 · prototype

```
EState FbxThread::GetState()
```

Комментарий исходника

```
Retrieve the thread current state.
\return The state of the thread.
```

<a id="sym-1813283"></a>

## AnimationElement::AnimationElement

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladaanimationelement.h, строка 31 · prototype

```
AnimationElement::AnimationElement()
```

Реализация для этой записи пока не установлена.

<a id="sym-1813284"></a>

## AnimationElement::~AnimationElement

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladaanimationelement.h, строка 32 · prototype

```
AnimationElement::~AnimationElement()
```

Реализация для этой записи пока не установлена.

<a id="sym-1813285"></a>

## AnimationElement::GetChannelCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladaanimationelement.h, строка 37 · prototype

```
int AnimationElement::GetChannelCount() const
```

Комментарий исходника

```
Get the count of animation channels in the element.
\return Return the channel count.
```

<a id="sym-1813286"></a>

## AnimationElement::FromCOLLADA

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladaanimationelement.h, строка 42 · prototype

```
bool AnimationElement::FromCOLLADA(xmlNode * pElement,const SourceElementMapType & pSourceElements)
```

Комментарий исходника

```
Initialize with the content of a COLLADA element.
This method should be called before ToFBX.
```

<a id="sym-1813287"></a>

## AnimationElement::FromFBX

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladaanimationelement.h, строка 49 · prototype

```
bool AnimationElement::FromFBX(const FbxAnimCurve * pCurve,double pUnitConversion=1.0)
```

Комментарий исходника

```
Initialize with an animation curve.
This method should be called before ToCOLLADA.
\param pCurve The specific animation curve.
\param pUnitConversion The unit conversion for key value.
```

<a id="sym-1813288"></a>

## AnimationElement::ToFBX

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladaanimationelement.h, строка 56 · prototype

```
bool AnimationElement::ToFBX(FbxAnimCurve * pFBXCurve,int pChannelIndex,double pUnitConversion=1.0) const
```

Комментарий исходника

```
Copy the channel with specific index to the FBX animation curve.
\param pFBXCurve The destination FBX animation curve.
\param pChannelIndex The index of the source channel.
\param pUnitConversion The unit conversion from local element to global.
```

<a id="sym-1813289"></a>

## AnimationElement::ToFBX

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladaanimationelement.h, строка 64 · prototype

```
bool AnimationElement::ToFBX(FbxNode * pFBXNode,FbxAnimLayer * pAnimLayer,double pUnitConversion=1.0) const
```

Комментарий исходника

```
Copy the matrix animation to the FBX node TRS properties.
\param pFBXNode The destination FBX node.
\param pAnimLayer The animation layer whose X, Y and Z curves will be set up.
\param pUnitConversion The unit conversion from local element to global.
```

<a id="sym-1813290"></a>

## AnimationElement::ToCOLLADA

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladaanimationelement.h, строка 72 · prototype

```
bool AnimationElement::ToCOLLADA(xmlNode * pAnimationLibrary,const char * pNodeID,const char * pAttributeSID)
```

Комментарий исходника

```
Add the content to COLLADA animation library.
\param pAnimationLibrary The COLLADA animation library element.
\param pNodeID The ID of the element to who this curve is belong.
\param pAttributeSID The ID the attribute to who this curve is belong.
```

<a id="sym-1813291"></a>

## TypeToArrayTag

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladaelement.h, строка 22 · function

```
const FbxString TypeToArrayTag()
```

AST · строки 22–25

```
24 Возвращает COLLADA_FLOAT_ARRAY_STRUCTURE
```

<a id="sym-1813292"></a>

## TypeToArrayTag

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladaelement.h, строка 28 · function

```
const FbxString TypeToArrayTag()
```

AST · строки 28–31

```
30 Возвращает COLLADA_BOOL_ARRAY_STRUCTURE
```

<a id="sym-1813293"></a>

## TypeToArrayTag

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladaelement.h, строка 34 · function

```
const FbxString TypeToArrayTag()
```

AST · строки 34–37

```
36 Возвращает COLLADA_INT_ARRAY_STRUCTURE
```

<a id="sym-1813294"></a>

## TypeToArrayTag

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladaelement.h, строка 40 · function

```
const FbxString TypeToArrayTag()
```

AST · строки 40–43

```
42 Возвращает COLLADA_NAME_ARRAY_STRUCTURE
```

<a id="sym-1813295"></a>

## TypeToParameterTag

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladaelement.h, строка 47 · function

```
const FbxString TypeToParameterTag()
```

AST · строки 47–50

```
49 Возвращает COLLADA_FLOAT_TYPE
```

<a id="sym-1813296"></a>

## TypeToParameterTag

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladaelement.h, строка 53 · function

```
const FbxString TypeToParameterTag()
```

AST · строки 53–56

```
55 Возвращает COLLADA_BOOL_TYPE
```

<a id="sym-1813297"></a>

## TypeToParameterTag

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladaelement.h, строка 59 · function

```
const FbxString TypeToParameterTag()
```

AST · строки 59–62

```
61 Возвращает COLLADA_INT_TYPE
```

<a id="sym-1813298"></a>

## TypeToParameterTag

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladaelement.h, строка 65 · function

```
const FbxString TypeToParameterTag()
```

AST · строки 65–68

```
67 Возвращает COLLADA_NAME_TYPE
```

<a id="sym-1813299"></a>

## ElementContentAccessor::ElementContentAccessor

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladaelement.h, строка 76 · prototype

```
ElementContentAccessor::ElementContentAccessor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1813300"></a>

## ElementContentAccessor::ElementContentAccessor

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladaelement.h, строка 77 · prototype

```
ElementContentAccessor::ElementContentAccessor(xmlNode * pElement)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813301"></a>

## ElementContentAccessor::~ElementContentAccessor

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladaelement.h, строка 78 · prototype

```
ElementContentAccessor::~ElementContentAccessor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1813302"></a>

## ElementContentAccessor::GetNext

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladaelement.h, строка 81 · function

```
bool ElementContentAccessor::GetNext(TYPE * pData)
```

Возвращает результат FromString с аргументами pData, mPointer, &mPointer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает FromString(pData, mPointer, &mPointer)
```

<a id="sym-1813303"></a>

## ElementContentAccessor::GetArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladaelement.h, строка 87 · function

```
int ElementContentAccessor::GetArray(TYPE * pArray,int pArraySize,int pSourceUnitOffset=0,int pSourceUnitValidCount=1,int pSourceUnitSize=1,int pDestUnitOffset=0,int pDestUnitValidCount=1,int pDestUnitSize=1,TYPE pDefaultValue=TYPE ())
```

AST · строки 87–99

```
92 Если (pArray)
94   Возвращает FromStringToArray(mPointer, pArray, pArraySize, pSourceUnitOffset, pSourceUnitValidCount, pSourceUnitSize, pDestUnitOffset, pDestUnitValidCount, pDestUnitSize, pDefaultValue)
98 Возвращает 0
```

<a id="sym-1813304"></a>

## SourceElementContentAccessor::SourceElementContentAccessor

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladaelement.h, строка 112 · function

```
SourceElementContentAccessor::SourceElementContentAccessor(xmlNode * pSourceElement)
```

AST · строки 112–140

```
113 Инициализирует — : mCount(0), mStride(1), mOffset(0)
115 Объявляет — bool lReadCount = true;
116 Объявляет — xmlNode* lTechniqueElement = DAE_FindChildElementByTag(pSourceElement, COLLADA_TECHNIQUE_COMMON_ELEMENT);
117 Если (lTechniqueElement)
119   Объявляет — xmlNode* lAccessorElement = DAE_FindChildElementByTag(lTechniqueElement, COLLADA_ACCESSOR_STRUCTURE);
120   Если (lAccessorElement)
122     Вызывает DAE_GetElementAttributeValue(lAccessorElement, COLLADA_COUNT_PROPERTY, mCount)
123     Вызывает DAE_GetElementAttributeValue(lAccessorElement, COLLADA_STRIDE_PROPERTY, mStride)
124     Вызывает DAE_GetElementAttributeValue(lAccessorElement, COLLADA_OFFSET_PROPERTY, mOffset)
126   Записывает в lReadCount значение false
129 Объявляет — xmlNode * lDataArrayElement = DAE_FindChildElementByTag(pSourceElement, TypeToArrayTag<TYPE>());
131 Если (!lDataArrayElement && TypeToArrayTag<TYPE>() == COLLADA_NAME_ARRAY_STRUCTURE)
132   Записывает в lDataArrayElement значение DAE_FindChildElementByTag(pSourceElement, COLLADA_IDREF_ARRAY_STRUCTURE)
133 Вызывает FBX_ASSERT(lDataArrayElement)
135 Если (lDataArrayElement && lReadCount)
136   Вызывает DAE_GetElementAttributeValue(lDataArrayElement, COLLADA_COUNT_PROPERTY, mCount)
138 Записывает в mContent значение xmlNodeGetContent(lDataArrayElement)
139 Записывает в mPointer значение (const char *)mContent
```

<a id="sym-1813305"></a>

## ElementBase::ElementBase

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladaelement.h, строка 164 · prototype

```
ElementBase::ElementBase()
```

Комментарий исходника

```
Constructor & Destructor.
```

<a id="sym-1813306"></a>

## ElementBase::~ElementBase

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladaelement.h, строка 165 · prototype

```
ElementBase::~ElementBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-1813307"></a>

## ElementBase::SetXMLElement

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladaelement.h, строка 169 · function

```
void ElementBase::SetXMLElement(xmlNode * pElement)
```

Выполняет присваивание mXMLElement из pElement. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 169–169

```
169 Записывает в mXMLElement значение pElement
```

<a id="sym-1813308"></a>

## ElementBase::GetXMLElement

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladaelement.h, строка 170 · function

```
xmlNode * ElementBase::GetXMLElement() const
```

AST · строки 170–170

```
170 Возвращает mXMLElement
```

<a id="sym-1813309"></a>

## ElementBase::GetID

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladaelement.h, строка 175 · prototype

```
const FbxString & ElementBase::GetID() const
```

Комментарий исходника

```
Get the ID of the element.
\return Return the ID string.
```

<a id="sym-1813310"></a>

## ElementBase::GetUnit

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladaelement.h, строка 181 · prototype

```
const FbxSystemUnit * ElementBase::GetUnit() const
```

Комментарий исходника

```
Get the unit of the element,
which takes effect in this element and its children elements.
\return Return the unit.
```

<a id="sym-1813311"></a>

## URL

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladaelement.h, строка 193 · function

```
const FbxString URL(const FbxString & pID)
```

AST · строки 193–196

```
195 Возвращает FbxString("#") + pID
```

<a id="sym-1813312"></a>

## AddSourceElement

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladaelement.h, строка 209 · function

```
xmlNode * AddSourceElement(xmlNode * pParentElement,const char * pID,const T * pData,int pCount,int pStride=1)
```

AST · строки 209–247

```
212 Вызывает FBX_ASSERT(pParentElement && pData)
213 Если (!pParentElement || !pData)
214   Возвращает NULL
216 Объявляет — xmlNode * lSourceElement = DAE_AddChildElement(pParentElement, COLLADA_SOURCE_STRUCTURE);
217 Вызывает DAE_AddAttribute(lSourceElement, COLLADA_ID_PROPERTY, pID)
219 Объявляет — FbxString lContent;
220 Объявляет — const int lDataCount = pCount * pStride;
221 Цикл — for (int lIndex = 0; lIndex < lDataCount; ++lIndex)
223   Обновляет lContent операцией += с ToString(pData[lIndex])
224   Если (lIndex != lDataCount - 1)
225     Обновляет lContent операцией += с " "
227 Объявляет — const FbxString lArrayID = FbxString(pID) + "-array";
228 Объявляет — xmlNode * lArrayElement = DAE_AddChildElement(lSourceElement, TypeToArrayTag<T>(), lContent);
229 Вызывает DAE_AddAttribute(lArrayElement, COLLADA_ID_PROPERTY, lArrayID)
230 Вызывает DAE_AddAttribute(lArrayElement, COLLADA_COUNT_PROPERTY, lDataCount)
232 Объявляет — xmlNode * lTechniqueCommonElement = DAE_AddChildElement(lSourceElement, COLLADA_TECHNIQUE_COMMON_ELEMENT);
234 Объявляет — xmlNode * lAccessElement = DAE_AddChildElement(lTechniqueCommonElement, COLLADA_ACCESSOR_STRUCTURE);
236 Вызывает DAE_AddAttribute(lAccessElement, COLLADA_SOURCE_PROPERTY, URL(lArrayID))
237 Вызывает DAE_AddAttribute(lAccessElement, COLLADA_COUNT_PROPERTY, pCount)
238 Вызывает DAE_AddAttribute(lAccessElement, COLLADA_STRIDE_PROPERTY, pStride)
240 Цикл — for (int lStrideIndex = 0; lStrideIndex < pStride; ++lStrideIndex)
242   Объявляет — xmlNode * lParamElement = DAE_AddChildElement(lAccessElement, COLLADA_PARAMETER_STRUCTURE);
243   Вызывает DAE_AddAttribute(lParamElement, COLLADA_TYPE_PROPERTY, TypeToParameterTag<T>())
246 Возвращает lSourceElement
```

<a id="sym-1813313"></a>

## PopulateLayerElementDirectArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladaelement.h, строка 255 · function

```
FbxLayerElementArray * PopulateLayerElementDirectArray(FbxLayerElement * pLayerElement,xmlNode * pSourceElement,int pSize)
```

AST · строки 255–271

```
257 Объявляет — SourceElementContentAccessor<TYPE> lSourceElementAccessor(pSourceElement);
259 Объявляет — FbxLayerElementTemplate<TYPE> * lLayerElement = (FbxLayerElementTemplate<TYPE> *)pLayerElement;
260 Вызывает lLayerElement->SetMappingMode(FbxLayerElement::eByPolygonVertex)
261 Вызывает lLayerElement->SetReferenceMode(FbxLayerElement::eIndexToDirect)
262 Вызывает lLayerElement->GetDirectArray().SetCount(lSourceElementAccessor.mCount)
264 Объявляет — TYPE * lArray = NULL;
265 Записывает в lArray значение lLayerElement->GetDirectArray().GetLocked(lArray)
266 Вызывает lSourceElementAccessor.GetArray((double *)lArray, lSourceElementAccessor.mCount*pSize, 0, pSize, lSourceElementAccessor.mStride, 0, pSize, sizeof(TYPE)/sizeof(double), 1.0)
268 Вызывает lLayerElement->GetDirectArray().Release(&lArray, lArray)
270 Возвращает &(lLayerElement->GetIndexArray())
```

<a id="sym-1813314"></a>

## FromString

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladaiostream.h, строка 28 · prototype

```
bool FromString(T * pDest,const char * pSourceBegin,const char ** pSourceEnd=NULL)
```

Комментарий исходника

```
Convert part of the source string into destination type.
\param pDest The destination with a specific type.
\param pSourceBegin The begin of the source string.
\param pSourceEnd Return the end of the part of the source string.
\return Return \c true on success and \c false if else.
```

<a id="sym-1813315"></a>

## FromString

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladaiostream.h, строка 29 · prototype

```
bool FromString(int * pDest,const char * pSourceBegin,const char ** pSourceEnd)
```

Комментарий исходника

```
Convert part of the source string into destination type.
\param pDest The destination with a specific type.
\param pSourceBegin The begin of the source string.
\param pSourceEnd Return the end of the part of the source string.
\return Return \c true on success and \c false if else.
```

<a id="sym-1813316"></a>

## FromString

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladaiostream.h, строка 30 · prototype

```
bool FromString(double * pDest,const char * pSourceBegin,const char ** pSourceEnd)
```

Комментарий исходника

```
Convert part of the source string into destination type.
\param pDest The destination with a specific type.
\param pSourceBegin The begin of the source string.
\param pSourceEnd Return the end of the part of the source string.
\return Return \c true on success and \c false if else.
```

<a id="sym-1813317"></a>

## FromString

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladaiostream.h, строка 31 · prototype

```
bool FromString(FbxString * pDest,const char * pSourceBegin,const char ** pSourceEnd)
```

Комментарий исходника

```
Convert part of the source string into destination type.
\param pDest The destination with a specific type.
\param pSourceBegin The begin of the source string.
\param pSourceEnd Return the end of the part of the source string.
\return Return \c true on success and \c false if else.
```

<a id="sym-1813318"></a>

## FromString

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladaiostream.h, строка 32 · prototype

```
bool FromString(FbxDouble2 * pDest,const char * pSourceBegin,const char ** pSourceEnd)
```

Комментарий исходника

```
Convert part of the source string into destination type.
\param pDest The destination with a specific type.
\param pSourceBegin The begin of the source string.
\param pSourceEnd Return the end of the part of the source string.
\return Return \c true on success and \c false if else.
```

<a id="sym-1813319"></a>

## FromString

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladaiostream.h, строка 33 · prototype

```
bool FromString(FbxDouble3 * pDest,const char * pSourceBegin,const char ** pSourceEnd)
```

Комментарий исходника

```
Convert part of the source string into destination type.
\param pDest The destination with a specific type.
\param pSourceBegin The begin of the source string.
\param pSourceEnd Return the end of the part of the source string.
\return Return \c true on success and \c false if else.
```

<a id="sym-1813320"></a>

## FromString

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladaiostream.h, строка 34 · prototype

```
bool FromString(FbxDouble4 * pDest,const char * pSourceBegin,const char ** pSourceEnd)
```

Комментарий исходника

```
Convert part of the source string into destination type.
\param pDest The destination with a specific type.
\param pSourceBegin The begin of the source string.
\param pSourceEnd Return the end of the part of the source string.
\return Return \c true on success and \c false if else.
```

<a id="sym-1813321"></a>

## FromString

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladaiostream.h, строка 35 · prototype

```
bool FromString(FbxVector4 * pDest,const char * pSourceBegin,const char ** pSourceEnd)
```

Комментарий исходника

```
Convert part of the source string into destination type.
\param pDest The destination with a specific type.
\param pSourceBegin The begin of the source string.
\param pSourceEnd Return the end of the part of the source string.
\return Return \c true on success and \c false if else.
```

<a id="sym-1813322"></a>

## FromString

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladaiostream.h, строка 36 · prototype

```
bool FromString(FbxAMatrix * pDest,const char * pSourceBegin,const char ** pSourceEnd)
```

Комментарий исходника

```
Convert part of the source string into destination type.
\param pDest The destination with a specific type.
\param pSourceBegin The begin of the source string.
\param pSourceEnd Return the end of the part of the source string.
\return Return \c true on success and \c false if else.
```

<a id="sym-1813323"></a>

## FromString

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladaiostream.h, строка 37 · prototype

```
bool FromString(FbxAMatrix * pDest,const char * pSourceBegin,const char ** pSourceEnd)
```

Комментарий исходника

```
Convert part of the source string into destination type.
\param pDest The destination with a specific type.
\param pSourceBegin The begin of the source string.
\param pSourceEnd Return the end of the part of the source string.
\return Return \c true on success and \c false if else.
```

<a id="sym-1813324"></a>

## FromStringToArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladaiostream.h, строка 48 · function

```
int FromStringToArray(const char * pString,TYPE * pArray,int pArraySize,int pSourceUnitOffset,int pSourceValidUnitCount,int pSourceGroupSize,int pDestUnitOffset,int pDestValidUnitCount,int pDestGroupSize,TYPE pDefaultValue=TYPE ())
```

AST · строки 48–109

```
50 Если (pString == 0 || pArray == 0)
51   Возвращает 0
53 Вызывает FBX_ASSERT(pSourceUnitOffset >= 0 && pSourceUnitOffset < pSourceGroupSize)
54 Вызывает FBX_ASSERT(pSourceValidUnitCount >= 0 && pSourceUnitOffset + pSourceValidUnitCount <= pSourceGroupSize)
55 Вызывает FBX_ASSERT(pDestUnitOffset >= 0 && pDestUnitOffset < pDestGroupSize)
56 Вызывает FBX_ASSERT(pDestValidUnitCount >= 0 && pDestUnitOffset + pDestValidUnitCount <= pDestGroupSize)
57 Объявляет — const char * lSource = pString;
58 Объявляет — TYPE * lDest = pArray;
60 Объявляет — int lReadCount = 0;
61 Объявляет — int lSourceCounter = 0;
62 Объявляет — int lDestCounter = 0;
63 Объявляет — const int lSourceUnitValidEnd = pSourceUnitOffset + pSourceValidUnitCount;
64 Объявляет — const int lDestUnitGap = pDestGroupSize - pDestValidUnitCount - pDestUnitOffset;
66 Цикл с условием — while (lSource && *lSource)
68   Объявляет — TYPE lData;
69   Объявляет — const char * lSourceStart = lSource;
70   Если (FromString(&lData, lSource, &lSource) && lSourceCounter >= pSourceUnitOffset && lSourceCounter < lSourceUnitValidEnd)
72     Если (lReadCount >= pArraySize)
75       Возвращает 0
78     Если (lDestCounter == 0)
80       Цикл — for (int lIndex = 0; lIndex < pDestUnitOffset; ++lIndex)
81         Записывает в *(lDest++) значение pDefaultValue
84     Записывает в *lDest++ значение lData
85     Операция — ++lReadCount
86     Операция — ++lDestCounter
87     Если (lDestCounter == pDestValidUnitCount)
89       Записывает в lDestCounter значение 0
90       Цикл — for (int lIndex = 0; lIndex < lDestUnitGap; ++lIndex)
91         Записывает в *lDest++ значение pDefaultValue
94   Иначе
99     Если (lSource == lSourceStart)
101       Выходит из ближайшего цикла или switch — break;
104   Операция — ++lSourceCounter
105   Если (lSourceCounter == pSourceGroupSize)
106     Записывает в lSourceCounter значение 0
108 Возвращает lReadCount
```

<a id="sym-1813325"></a>

## ToString

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladaiostream.h, строка 114 · function

```
const FbxString ToString(const T & pValue)
```

Возвращает результат FbxString с аргументами pValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает FbxString(pValue)
```

<a id="sym-1813326"></a>

## ToString

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladaiostream.h, строка 119 · prototype

```
const FbxString ToString(const FbxVector4 & pValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813327"></a>

## ToString

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladaiostream.h, строка 121 · prototype

```
const FbxString ToString(const FbxAMatrix & pValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813328"></a>

## DecodePercentEncoding

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladaiostream.h, строка 130 · prototype

```
const FbxString DecodePercentEncoding(const FbxString & pEncodedString)
```

Комментарий исходника

```
Decode percent encoded characters, returns an empty string if there's an error.
For example, a string like "abc%20abc" is converted into "abc abc".
\param pEncodedString The percent encoded string.
\return The decoded string.
```

<a id="sym-1813329"></a>

## FbxColladaNamespace::Push

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladanamespace.h, строка 31 · prototype

```
void FbxColladaNamespace::Push(xmlNode * pElement)
```

Комментарий исходника

```
Push the newparam and setparam elements found in this element.
Call this method at the beginning of importing an element.
\param pElement The specific element.
```

<a id="sym-1813330"></a>

## FbxColladaNamespace::Pop

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladanamespace.h, строка 36 · prototype

```
void FbxColladaNamespace::Pop()
```

Комментарий исходника

```
Pop the newparam and setparam elements found in this element.
Call this method at the end of importing an element.
```

<a id="sym-1813331"></a>

## FbxColladaNamespace::FindParamDefinition

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladanamespace.h, строка 42 · prototype

```
xmlNode * FbxColladaNamespace::FindParamDefinition(const char * pSID) const
```

Комментарий исходника

```
Find the specific newparam element with given SID.
\param pSID The given SID.
\return Return the found element or NULL if fail.
```

<a id="sym-1813332"></a>

## FbxColladaNamespace::FindParamModification

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladanamespace.h, строка 48 · prototype

```
xmlNode * FbxColladaNamespace::FindParamModification(const char * pSID) const
```

Комментарий исходника

```
Find the specific setparam element with given SID.
\param pSID The given SID.
\return Return the found element or NULL if fail.
```

<a id="sym-1813333"></a>

## FbxColladaNamespace::GetParamModificationCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladanamespace.h, строка 53 · prototype

```
int FbxColladaNamespace::GetParamModificationCount() const
```

Комментарий исходника

```
Get the count of all the setparam elements in local scope.
\return The count.
```

<a id="sym-1813334"></a>

## FbxColladaNamespace::GetParamModification

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladanamespace.h, строка 59 · prototype

```
xmlNode * FbxColladaNamespace::GetParamModification(int pIndex) const
```

Комментарий исходника

```
Get the setparam element with given index.
\param pIndex The given index.
\return The element.
```

<a id="sym-1813335"></a>

## FbxRenamingStrategyCollada::FbxRenamingStrategyCollada

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 31 · prototype

```
FbxRenamingStrategyCollada::FbxRenamingStrategyCollada()
```

Вхождение вызова · строки 31–31

```
31 В теле другой функции вызывается FbxRenamingStrategyCollada(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1813336"></a>

## FbxRenamingStrategyCollada::~FbxRenamingStrategyCollada

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 32 · prototype

```
FbxRenamingStrategyCollada::~FbxRenamingStrategyCollada()
```

Реализация для этой записи пока не установлена.

<a id="sym-1813337"></a>

## FbxRenamingStrategyCollada::CleanUp

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 34 · prototype

```
void FbxRenamingStrategyCollada::CleanUp()
```

Реализация для этой записи пока не установлена.

<a id="sym-1813338"></a>

## FbxRenamingStrategyCollada::DecodeScene

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 35 · prototype

```
bool FbxRenamingStrategyCollada::DecodeScene(FbxScene * pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813339"></a>

## FbxRenamingStrategyCollada::EncodeScene

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 36 · prototype

```
bool FbxRenamingStrategyCollada::EncodeScene(FbxScene * pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813340"></a>

## FbxRenamingStrategyCollada::DecodeString

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 37 · prototype

```
bool FbxRenamingStrategyCollada::DecodeString(FbxNameHandler & pName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813341"></a>

## FbxRenamingStrategyCollada::EncodeString

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 38 · prototype

```
bool FbxRenamingStrategyCollada::EncodeString(FbxNameHandler & pName,bool pIsPropertyName=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813342"></a>

## XmlNodeDeletionPolicy::DeleteIt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 64 · function

```
void XmlNodeDeletionPolicy::DeleteIt(xmlNode ** ptr)
```

AST · строки 64–71

```
66 Если (*ptr != NULL)
68   Вызывает xmlFreeNode(*ptr)
69   Записывает в *ptr значение NULL
```

<a id="sym-1813343"></a>

## ColladaLayerTraits::ColladaLayerTraits

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 81 · function

```
ColladaLayerTraits::ColladaLayerTraits()
```

AST · строки 81–82

```
82 Инициализирует — : mLayerType(FbxLayerElement::eUnknown), mLayerElementLength(0)
82 Пустое тело функции.
```

<a id="sym-1813344"></a>

## ColladaLayerTraits::ColladaLayerTraits

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 84 · function

```
ColladaLayerTraits::ColladaLayerTraits(FbxLayerElement::EType pType,int pLength)
```

AST · строки 84–85

```
85 Инициализирует — : mLayerType(pType), mLayerElementLength(pLength)
85 Пустое тело функции.
```

<a id="sym-1813345"></a>

## ColladaLayerTraits::GetLayerTraits

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 96 · prototype

```
const ColladaLayerTraits ColladaLayerTraits::GetLayerTraits(const FbxString & pLabel)
```

Комментарий исходника

```
Construct traits according to COLLADA layer string.
\param pLabel COLLADA layer string.
\return Return created traits.
```

<a id="sym-1813346"></a>

## DAE_AddNotificationError

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 103 · prototype

```
void DAE_AddNotificationError(const FbxManager * pSdkManger,const FbxString & pErrorMessage)
```

Комментарий исходника

```
Emit error message.
\param pSdkManger The SDK manager used to access user notification object.
\param pErrorMessage The message to be presented.
```

<a id="sym-1813347"></a>

## DAE_AddNotificationWarning

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 109 · prototype

```
void DAE_AddNotificationWarning(const FbxManager * pSdkManger,const FbxString & pWarningMessage)
```

Комментарий исходника

```
Emit warning message.
\param pSdkManger The SDK manager used to access user notification object.
\param pWarningMessage The message to be presented.
```

<a id="sym-1813348"></a>

## DAE_ExportArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 111 · prototype

```
void DAE_ExportArray(xmlNode * parentXmlNode,const char * id,FbxArray<FbxVector4> & arr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813349"></a>

## DAE_ExportArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 112 · prototype

```
void DAE_ExportArray(xmlNode * parentXmlNode,const char * id,FbxArray<FbxVector2> & arr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813350"></a>

## DAE_ExportArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 113 · prototype

```
void DAE_ExportArray(xmlNode * parentXmlNode,const char * id,FbxArray<FbxColor> & arr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813351"></a>

## DAE_ExportArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 114 · prototype

```
void DAE_ExportArray(xmlNode * parentXmlNode,const char * id,FbxArray<double> & arr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813352"></a>

## DAE_ExportArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 115 · prototype

```
void DAE_ExportArray(xmlNode * parentXmlNode,const char * id,FbxStringList & arr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813353"></a>

## DAE_ExportSource14

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 118 · prototype

```
xmlNode * DAE_ExportSource14(xmlNode * parentXmlNode,const char * id,FbxStringList & accessorParams,FbxArray<double> & arr,bool isCommonProfile=true)
```

Комментарий исходника

```
Syntax modification - for COLLADA 1.4
```

<a id="sym-1813354"></a>

## DAE_ExportSource14

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 119 · prototype

```
xmlNode * DAE_ExportSource14(xmlNode * parentXmlNode,const char * id,FbxArray<FbxVector4> & arr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813355"></a>

## DAE_ExportSource14

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 120 · prototype

```
xmlNode * DAE_ExportSource14(xmlNode * parentXmlNode,const char * id,FbxArray<FbxVector2> & arr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813356"></a>

## DAE_ExportSource14

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 121 · prototype

```
xmlNode * DAE_ExportSource14(xmlNode * parentXmlNode,const char * id,FbxArray<FbxColor> & arr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813357"></a>

## DAE_ExportSource14

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 122 · prototype

```
xmlNode * DAE_ExportSource14(xmlNode * parentXmlNode,const char * id,FbxArray<FbxAMatrix> & arr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813358"></a>

## DAE_ExportSource14

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 123 · prototype

```
xmlNode * DAE_ExportSource14(xmlNode * parentXmlNode,const char * id,FbxArray<FbxMatrix> & arr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813359"></a>

## DAE_ExportSource14

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 124 · prototype

```
xmlNode * DAE_ExportSource14(xmlNode * parentXmlNode,const char * id,FbxStringList & arr,const char * type,bool isCommonProfile=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813360"></a>

## DAE_ExportSourceArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 127 · prototype

```
void DAE_ExportSourceArray(xmlNode * sourceNode,const char * id,FbxArray<FbxColor> & arr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813361"></a>

## DAE_ExportSourceArray14

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 128 · prototype

```
void DAE_ExportSourceArray14(xmlNode * sourceNode,const char * id,FbxArray<FbxColor> & arr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813362"></a>

## DAE_ExportAccessor

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 130 · prototype

```
xmlNode * DAE_ExportAccessor(xmlNode * parentXmlNode,const char * id,const char * arrayRef,int count,int stride,const char * name,const char * type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813363"></a>

## DAE_ExportAccessor14

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 131 · prototype

```
xmlNode * DAE_ExportAccessor14(xmlNode * parentXmlNode,const char * id,const char * arrayRef,int count,int stride,const char * name,const char * type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813364"></a>

## DAE_AddXYZAccessor

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 133 · prototype

```
void DAE_AddXYZAccessor(xmlNode * parentXmlNode,const char * profile,const char * arrayName,const char * arrayRef,int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813365"></a>

## DAE_AddSTAccessor

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 134 · prototype

```
void DAE_AddSTAccessor(xmlNode * parentXmlNode,const char * profile,const char * arrayName,const char * arrayRef,int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813366"></a>

## DAE_AddFlow

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 135 · prototype

```
void DAE_AddFlow(xmlNode * node,DAE_Flow flow)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813367"></a>

## DAE_AddXYZAccessor14

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 136 · prototype

```
void DAE_AddXYZAccessor14(xmlNode * parentXmlNode,const char * profile,const char * arrayName,const char * arrayRef,int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813368"></a>

## DAE_AddSTAccessor14

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 137 · prototype

```
void DAE_AddSTAccessor14(xmlNode * parentXmlNode,const char * profile,const char * arrayName,const char * arrayRef,int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813369"></a>

## DAE_AddParameter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 140 · prototype

```
xmlNode * DAE_AddParameter(xmlNode * parentXmlNode,const char * name,const FbxColor & color,DAE_Flow flow)
```

Комментарий исходника

```
AddParameter functions for COLLADA 1.3.
```

<a id="sym-1813370"></a>

## DAE_AddParameter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 141 · prototype

```
xmlNode * DAE_AddParameter(xmlNode * parentXmlNode,const char * name,const FbxVector4 & vector,DAE_Flow flow)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813371"></a>

## DAE_AddParameter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 142 · prototype

```
xmlNode * DAE_AddParameter(xmlNode * parentXmlNode,const char * name,double value,DAE_Flow flow)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813372"></a>

## DAE_AddParameter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 143 · prototype

```
xmlNode * DAE_AddParameter(xmlNode * parentXmlNode,const char * name,bool value,DAE_Flow flow)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813373"></a>

## DAE_AddParameter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 144 · prototype

```
xmlNode * DAE_AddParameter(xmlNode * parentXmlNode,const char * name,const char * type,const char * value,DAE_Flow flow)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813374"></a>

## DAE_AddParameter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 147 · prototype

```
xmlNode * DAE_AddParameter(xmlNode * parentXmlNode,const char * name,const FbxDouble3 & color)
```

Комментарий исходника

```
Overload functions without DAE_Flow, for COLLADA 1.4.
```

<a id="sym-1813375"></a>

## DAE_AddParameter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 148 · prototype

```
xmlNode * DAE_AddParameter(xmlNode * parentXmlNode,const char * name,const FbxColor & color)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813376"></a>

## DAE_AddParameter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 149 · prototype

```
xmlNode * DAE_AddParameter(xmlNode * parentXmlNode,const char * name,const FbxVector4 & vector)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813377"></a>

## DAE_AddParameter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 150 · prototype

```
xmlNode * DAE_AddParameter(xmlNode * parentXmlNode,const char * name,double value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813378"></a>

## DAE_AddParameter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 151 · prototype

```
xmlNode * DAE_AddParameter(xmlNode * parentXmlNode,const char * name,bool value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813379"></a>

## DAE_AddParameter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 152 · prototype

```
xmlNode * DAE_AddParameter(xmlNode * parentXmlNode,const char * name,const char * type,const char * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813380"></a>

## DAE_AddTechnique

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 153 · prototype

```
xmlNode * DAE_AddTechnique(xmlNode * parentXmlNode,const char * technique)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813381"></a>

## DAE_AddInput

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 154 · prototype

```
void DAE_AddInput(xmlNode * parentXmlNode,const char * semantic,const char * source,int idx=-1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813382"></a>

## DAE_AddInput14

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 155 · prototype

```
void DAE_AddInput14(xmlNode * parentXmlNode,const char * semantic,const char * source,int offset=-1,int set=-1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813383"></a>

## matrixToString

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 157 · prototype

```
FbxString matrixToString(const FbxAMatrix & mx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813384"></a>

## findChildrenByType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 166 · prototype

```
void findChildrenByType(xmlNode * pParentElement,const FbxSet<FbxString> & pTypes,CNodeList & pChildrenElements)
```

Комментарий исходника

```
Find children elements whose type is included in a list of type.
\param pParentElement The parent element.
\param pTypes The list of types.
\param pChildrenElements The found children elements.
```

<a id="sym-1813385"></a>

## findChildrenByType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 173 · prototype

```
void findChildrenByType(xmlNode * pParentElement,const char * pType,CNodeList & pChildrenElements)
```

Комментарий исходника

```
Find children elements of a specific type.
\param pParentElement The parent element.
\param pType The type.
\param pChildrenElements The found children elements.
```

<a id="sym-1813386"></a>

## getSourceAccessor

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 175 · prototype

```
xmlNode * getSourceAccessor(xmlNode * sourceNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813387"></a>

## getTechniqueNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 176 · prototype

```
xmlNode * getTechniqueNode(xmlNode * parent,const char * profile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813388"></a>

## inchesToCentimeters

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 179 · function

```
double inchesToCentimeters(double val)
```

AST · строки 179–179

```
179 Возвращает FbxFloor(val / CENTIMETERS_TO_INCHES * 100000) / 100000
```

<a id="sym-1813389"></a>

## centimetersToInches

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 180 · function

```
double centimetersToInches(double val)
```

AST · строки 180–180

```
180 Возвращает FbxFloor(val * CENTIMETERS_TO_INCHES * 100000) / 100000
```

<a id="sym-1813390"></a>

## degreesToRadians

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 182 · function

```
double degreesToRadians(double val)
```

AST · строки 182–182

```
182 Возвращает FbxFloor(val / RADIANS_TO_DEGREES * 100000) / 100000
```

<a id="sym-1813391"></a>

## radiansToDegrees

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 183 · function

```
double radiansToDegrees(double val)
```

AST · строки 183–183

```
183 Возвращает FbxFloor(val * RADIANS_TO_DEGREES * 100000) / 100000
```

<a id="sym-1813392"></a>

## DAE_FindChildElementByAttribute

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 192 · prototype

```
xmlNode * DAE_FindChildElementByAttribute(xmlNode * pParentElement,const char * pAttributeName,const char * pAttributeValue,const char * pDefaultAttributeValue="")
```

Комментарий исходника

```
Find a child element with a given attribute value.
\param pParentElement The parent element.
\param pAttributeName The name of the attribute.
\param pAttributeValue The value of the attribute.
\param pDefaultAttributeValue The default value of the attribute used when the attribute is not found explicitly.
\return Return NULL if no child element has the given attribute value.
```

<a id="sym-1813393"></a>

## DAE_FindChildElementByTag

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 201 · prototype

```
xmlNode * DAE_FindChildElementByTag(xmlNode * pParentElement,const char * pTag,xmlNode * pFindFrom=NULL)
```

Комментарий исходника

```
Find a child element with a given tag.
\param pParentElement The parent element.
\param pTag The value of the tag.
\param pFindFrom Find from the next child after pFindFrom if pFindFrom is not NULL.
\return Return NULL if no child element has the given tag.
```

<a id="sym-1813394"></a>

## DAE_GetElementContent

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 208 · function

```
void DAE_GetElementContent(xmlNode * pElement,TYPE & pData)
```

AST · строки 208–219

```
210 Если (pElement != NULL)
212   Объявляет — xmlChar* lContent = xmlNodeGetContent(pElement);
213   Если (lContent)
215     Вызывает FromString(&pData, (const char *)lContent)
216     Вызывает xmlFree(lContent)
```

<a id="sym-1813395"></a>

## DAE_CheckCompatibility

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 225 · prototype

```
bool DAE_CheckCompatibility(xmlNode * pNodeElement)
```

Комментарий исходника

```
Check whether this node is compatible to FBX transform structure.
\param pNodeElement The specific node element.
\return Return true if it is compatible.
```

<a id="sym-1813396"></a>

## DAE_GetElementTag

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 231 · prototype

```
void DAE_GetElementTag(xmlNode * pElement,FbxString & pTag)
```

Комментарий исходника

```
Get the tag of the specific element.
\param pElement The specific element.
\param pTag Return the tag of the element.
```

<a id="sym-1813397"></a>

## DAE_GetElementAttributeValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 238 · prototype

```
const FbxString DAE_GetElementAttributeValue(xmlNode * pElement,const char * pAttributeName)
```

Комментарий исходника

```
Get the value of an attribute of an element.
\param pElement The specific XML element.
\param pAttributeName The name of the specific attribute.
\return The value of the attribute in the form of a string. If the attribute is not available, an empty string is returned.
```

<a id="sym-1813398"></a>

## DAE_GetElementAttributeValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 247 · function

```
bool DAE_GetElementAttributeValue(xmlNode * pElement,const char * pAttributeName,TYPE & pData)
```

AST · строки 247–260

```
249 Если (!pElement || !pAttributeName)
250   Возвращает false
252 Объявляет — xmlChar* lPropertyValue = xmlGetProp(pElement, (const xmlChar *)pAttributeName);
253 Если (lPropertyValue)
255   Вызывает FromString(&pData, (const char *)lPropertyValue)
256   Вызывает xmlFree(lPropertyValue)
257   Возвращает true
259 Возвращает false
```

<a id="sym-1813399"></a>

## DAE_GetElementAttributeValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 265 · function

```
bool DAE_GetElementAttributeValue(xmlNode * pElement,const char * pAttributeName,FbxString & pData)
```

AST · строки 265–280

```
269 Если (!pElement || !pAttributeName)
270   Возвращает false
272 Объявляет — xmlChar* lPropertyValue =xmlGetProp(pElement, (const xmlChar *)pAttributeName);
273 Если (lPropertyValue)
275   Записывает в pData значение (const char *)lPropertyValue
276   Вызывает xmlFree(lPropertyValue)
277   Возвращает true
279 Возвращает false
```

<a id="sym-1813400"></a>

## DAE_CompareAttributeValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 288 · prototype

```
bool DAE_CompareAttributeValue(xmlNode * pElement,const char * pAttributeName,const char * pValue)
```

Комментарий исходника

```
Compare the value of specific attribute of specific element with given value.
\param pElement The specific element.
\param pAttributeName The name of the specific attribute.
\param pValue The value to compare with.
\return Return true if values equal.
```

<a id="sym-1813401"></a>

## DAE_GetIDFromUrlAttribute

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 297 · prototype

```
const FbxString DAE_GetIDFromUrlAttribute(xmlNode * pElement,FbxString & pExternalRef)
```

Комментарий исходника

```
Get the ID of another element from the url attribute of the given element.
\param pElement The specific XML element in which the ID is looked for.
\param pExternalRef The external reference part of the url (before the #)
\return The ID of another element if success, or an empty string if no url attributes are found.
```

<a id="sym-1813402"></a>

## DAE_GetIDFromSourceAttribute

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 303 · prototype

```
const FbxString DAE_GetIDFromSourceAttribute(xmlNode * pElement)
```

Комментарий исходника

```
Get the ID of another element from the source attribute of the given element.
\param pElement The specific XML element in which the ID is looked for.
\return The ID of another element if success, or an empty string if no source attributes are found.
```

<a id="sym-1813403"></a>

## DAE_GetIDFromTargetAttribute

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 310 · prototype

```
const FbxString DAE_GetIDFromTargetAttribute(xmlNode * pElement)
```

Комментарий исходника

```
Get the ID of another element from the target attribute of the given element.
Note that in target attribute, the URI identifier may or may not preceded with the pound sign.
\param pElement The specific XML element in which the ID is looked for.
\return The ID of another element if success, or an empty string if no target attributes are found.
```

<a id="sym-1813404"></a>

## DAE_SetName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 317 · prototype

```
void DAE_SetName(FbxObject * pObject,const FbxString & pName,const FbxString & pID)
```

Комментарий исходника

```
Set the name of the object with a given name. If the name is empty, use the ID.
\param pObject The object whose name is to be set.
\param pName The name string.
\param pID The ID string.
```

<a id="sym-1813405"></a>

## DAE_GetSourceWithSemantic

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 328 · prototype

```
xmlNode * DAE_GetSourceWithSemantic(xmlNode * pConsumerElement,const char * pSemantic,const SourceElementMapType & pSourceElements)
```

Комментарий исходника

```
Get the COLLADA source element with a semantic meaning and a consumer element;
The COLLADA input element declares the input connections to a data source that a consumer requires.
A data source is a container of raw data that lacks semantic meaning so that the data can be reused within the
document. To use the data, a consumer declares a connection to it with the desired semantic information.
\param pConsumerElement A consumer element, like sampler element in animation system or joints element in controller system.
\param pSemantic A semantic meaning, like "INPUT", "OUTPUT" or "INTERPOLATION" in animation system.
\param pSourceElements The container of raw data.
\return Return \c NULL is failed.
```

<a id="sym-1813406"></a>

## DAE_AddChildElement

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 338 · function

```
xmlNode * DAE_AddChildElement(xmlNode * pParentElement,const char * pTag,const T & pContent)
```

AST · строки 338–344

```
341 Объявляет — const FbxString lRepr = ToString(pContent);
342 Возвращает xmlNewChild(pParentElement, NULL, (xmlChar *)pTag, (xmlChar *)lRepr.Buffer())
```

<a id="sym-1813407"></a>

## DAE_AddChildElement

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 347 · function

```
xmlNode * DAE_AddChildElement(xmlNode * pParentElement,const char * pTag)
```

AST · строки 347–350

```
349 Возвращает DAE_AddChildElement(pParentElement, pTag, FbxString())
```

<a id="sym-1813408"></a>

## DAE_NewElement

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 353 · function

```
xmlNode * DAE_NewElement(const char * pTag)
```

AST · строки 353–356

```
355 Возвращает xmlNewNode(NULL, reinterpret_cast<xmlChar*>(const_cast<char *>(pTag)))
```

<a id="sym-1813409"></a>

## DAE_AddAttribute

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 365 · function

```
xmlAttr * DAE_AddAttribute(xmlNode * pElement,const FbxString & pAttributeName,const T & pAttributeValue)
```

AST · строки 365–371

```
368 Объявляет — const FbxString lRepr = ToString(pAttributeValue);
369 Возвращает xmlNewProp(pElement, (xmlChar *)pAttributeName.Buffer(), (xmlChar *)lRepr.Buffer())
```

<a id="sym-1813410"></a>

## DAE_ImportUnit

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 377 · prototype

```
const FbxSystemUnit DAE_ImportUnit(xmlNode * pUnitElement)
```

Комментарий исходника

```
Import a COLLADA unit element into a FBX system unit.
\param pUnitElement The COLLADA unit element.
\return The created FBX system unit.
```

<a id="sym-1813411"></a>

## IncreaseLclTranslationAnimation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 383 · prototype

```
void IncreaseLclTranslationAnimation(FbxNode * pNode,FbxDouble3 & pOffset)
```

Комментарий исходника

```
If the specific node has animation on its local translation, increase every key by the offset.
\param pNode The specific node.
\param pOffset The specific offset value.
```

<a id="sym-1813412"></a>

## RecursiveSearchElement

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxcolladautils.h, строка 390 · prototype

```
void RecursiveSearchElement(xmlNode * pBaseElement,const char * pTag,FbxArray<xmlNode * > & pResult)
```

Комментарий исходника

```
Search the elements with given tag, push the found results to the end of the given array.
\param pBaseElement Search from this element.
\param pTag The given tag.
\param pResult The array to return the found results.
```

<a id="sym-1813413"></a>

## FbxReaderCollada::FbxReaderCollada

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 66 · prototype

```
FbxReaderCollada::FbxReaderCollada(FbxManager & pManager,int pID,FbxStatus & pStatus)
```

Комментарий исходника

```
Constructor.
\param pManager FBX SDK object Manager.
\param pID      Internal ID.
\param pStatus  The FbxStatus object to hold error codes.
```

<a id="sym-1813414"></a>

## FbxReaderCollada::~FbxReaderCollada

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 69 · prototype

```
FbxReaderCollada::~FbxReaderCollada()
```

Комментарий исходника

```
! Destructor.
```

<a id="sym-1813415"></a>

## FbxReaderCollada::FileOpen

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 82 · prototype

```
bool FbxReaderCollada::FileOpen(char * pFileName)
```

Комментарий исходника

```
Open file with the given name.
\param pFileName the name of file.
\return Return true if the specified file is opened.
```

<a id="sym-1813416"></a>

## FbxReaderCollada::FileClose

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 87 · prototype

```
bool FbxReaderCollada::FileClose()
```

Комментарий исходника

```
Close file.
\return Return true if file is closed successfully, false otherwise.
```

<a id="sym-1813417"></a>

## FbxReaderCollada::IsFileOpen

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 92 · prototype

```
bool FbxReaderCollada::IsFileOpen()
```

Комментарий исходника

```
Check if current file is open.
\return Return true if file is open, false otherwise.
```

<a id="sym-1813418"></a>

## FbxReaderCollada::GetReadOptions

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 105 · function

```
bool FbxReaderCollada::GetReadOptions(bool pParseFileAsNeeded=true)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 105–105

```
105 Возвращает true
```

<a id="sym-1813419"></a>

## FbxReaderCollada::GetAxisInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 112 · prototype

```
bool FbxReaderCollada::GetAxisInfo(FbxAxisSystem * pAxisSystem,FbxSystemUnit * pSystemUnits)
```

Комментарий исходника

```
Get axis system information from file
\param pAxisSystem      axis system in file
\param pSystemUnits     system unit in file
\return if either pAxisSystem or pSystemUnits is \c NULL return \c false, otherwise return \c true.
```

<a id="sym-1813420"></a>

## FbxReaderCollada::GetTakeInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 117 · prototype

```
FbxArray<FbxTakeInfo * > * FbxReaderCollada::GetTakeInfo()
```

Комментарий исходника

```
Returns the list of take infos from the file.
\return NULL
```

<a id="sym-1813421"></a>

## FbxReaderCollada::Read

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 123 · prototype

```
bool FbxReaderCollada::Read(FbxDocument * pDocument)
```

Комментарий исходника

```
Read from Collada file and import it to the FBX document, according to the given options settings.
\param pDocument FBX Document to import.
\return true on success, false otherwise.
```

<a id="sym-1813422"></a>

## FbxReaderCollada::ReadCollada

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 142 · prototype

```
bool FbxReaderCollada::ReadCollada(FbxScene & pScene,xmlNode * pXmlNode)
```

Комментарий исходника

```
Import Collada XML nodes tree to FBX scene.
\param pScene The FBX scene object.
\param pXmlNode The XML Node to import, it should be the root of Collada nodes tree.
\return true on success, false otherwise.
```

<a id="sym-1813423"></a>

## FbxReaderCollada::ImportVisualScene

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 149 · prototype

```
bool FbxReaderCollada::ImportVisualScene(xmlNode * pXmlNode,FbxScene * pScene)
```

Комментарий исходника

```
Import a Collada visual_scene element to the given FBX scene.
\param pXmlNode The COLLADA visual_scene element.
\param pScene The FBX scene to contain the imported data.
\return Return \c true on success and \c false otherwise.
```

<a id="sym-1813424"></a>

## FbxReaderCollada::ImportVisualSceneMax3DExtension

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 156 · prototype

```
bool FbxReaderCollada::ImportVisualSceneMax3DExtension(xmlNode * pTechniqueElement,FbxScene * pScene)
```

Комментарий исходника

```
Import a Collada visual_scene MAX3D extension to the given FBX scene.
\param pXmlNode The COLLADA technique element with profile MAX3D.
\param pScene The FBX scene to contain the imported data.
\return Return \c true on success and \c false otherwise.
```

<a id="sym-1813425"></a>

## FbxReaderCollada::ImportVisualSceneFCOLLADAExtension

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 163 · prototype

```
bool FbxReaderCollada::ImportVisualSceneFCOLLADAExtension(xmlNode * pTechniqueElement,FbxScene * pScene)
```

Комментарий исходника

```
Import a Collada visual_scene FCOLLADA extension to the given FBX scene.
\param pXmlNode The COLLADA technique element with profile FCOLLADA.
\param pScene The FBX scene to contain the imported data.
\return Return \c true on success and \c false otherwise.
```

<a id="sym-1813426"></a>

## FbxReaderCollada::ImportVisualSceneMayaExtension

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 170 · prototype

```
bool FbxReaderCollada::ImportVisualSceneMayaExtension(xmlNode * pTechniqueElement,FbxScene * pScene)
```

Комментарий исходника

```
Import a Collada visual_scene MAYA extension to the given FBX scene.
\param pXmlNode The COLLADA technique element with profile MAYA.
\param pScene The FBX scene to contain the imported data.
\return Return \c true on success and \c false otherwise.
```

<a id="sym-1813427"></a>

## FbxReaderCollada::ImportAsset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 180 · prototype

```
bool FbxReaderCollada::ImportAsset(xmlNode * pXmlNode,FbxGlobalSettings & pGlobalSettings,FbxDocumentInfo & pSceneInfo)
```

Комментарий исходника

```
Import Collada asset element.
\param pXmlNode The XML Node, asset is read from pXmlNode and its children.
\param pGlobalSettings The FBX global settings.
\param pSceneInfo The FBX scene information object.
\return Return true if asset is imported successfully.
\remarks Imported asset has following contents:
Axis System, system Unit, author, comments, title, subject, keywords, revision, etc.
```

<a id="sym-1813428"></a>

## FbxReaderCollada::ImportNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 189 · prototype

```
FbxNode * FbxReaderCollada::ImportNode(xmlNode * pXmlNode)
```

Комментарий исходника

```
Import a COLLADA node element.
If the COLLADA node element contains only one node attribute (node attribute means instance_geometry,
instance_camera, instance_light and instance_controller), node attribute will be attached directly under the node;
If not, one child node will be created for each node attribute except the first one.
\param pXmlNode The COLLADA node element.
\return The created node and return \c NULL if failed.
```

<a id="sym-1813429"></a>

## FbxReaderCollada::ImportNodeFCOLLADAExtension

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 196 · prototype

```
bool FbxReaderCollada::ImportNodeFCOLLADAExtension(xmlNode * pTechniqueElement,FbxNode * pNode)
```

Комментарий исходника

```
Import a COLLADA node FCOLLADA extension to the given FBX node.
\param pXmlNode The COLLADA technique element with profile FCOLLADA.
\param pNode The FBX node to contain the imported data.
\return Return \c true on success and \c false otherwise.
```

<a id="sym-1813430"></a>

## FbxReaderCollada::ImportNodeXSIExtension

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 203 · prototype

```
bool FbxReaderCollada::ImportNodeXSIExtension(xmlNode * pTechniqueElement,FbxNode * pNode)
```

Комментарий исходника

```
Import a COLLADA node XSI extension to the given FBX node.
\param pXmlNode The COLLADA technique element with profile XSI.
\param pNode The FBX node to contain the imported data.
\return Return \c true on success and \c false otherwise.
```

<a id="sym-1813431"></a>

## FbxReaderCollada::ImportNodeFBXExtension

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 210 · prototype

```
bool FbxReaderCollada::ImportNodeFBXExtension(xmlNode * pTechniqueElement,FbxNode * pNode)
```

Комментарий исходника

```
Import a COLLADA node FBX extension to the given FBX node.
\param pXmlNode The COLLADA technique element with profile FBX.
\param pNode The FBX node to contain the imported data.
\return Return \c true on success and \c false otherwise.
```

<a id="sym-1813432"></a>

## FbxReaderCollada::ImportGeometry

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 218 · prototype

```
FbxGeometry * FbxReaderCollada::ImportGeometry(const FbxString & pGeometryID,const FbxDynamicArray<FbxString> & pMaterialSequence)
```

Комментарий исходника

```
Import a COLLADA geometry element.
\param pGeometryID The COLLADA geometry ID.
\param pMaterialSequence A ordered sequence of material symbols connecting to the geometry.
\return The created geometry object and return \c NULL if failed.
\remarks Except mesh, other types of geometry are not supported now.
```

<a id="sym-1813433"></a>

## FbxReaderCollada::ImportSkin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 224 · prototype

```
bool FbxReaderCollada::ImportSkin(xmlNode * pSkinElement)
```

Комментарий исходника

```
Import a COLLADA skin element.
\param pSkinElement The COLLADA skin element.
\return Return \c true on success and \c false otherwise.
```

<a id="sym-1813434"></a>

## FbxReaderCollada::ImportMorph

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 231 · prototype

```
FbxGeometry * FbxReaderCollada::ImportMorph(xmlNode * pMorphElement,const FbxDynamicArray<FbxString> & pMaterialSequence)
```

Комментарий исходника

```
Import a COLLADA morph element or morphs recursively.
\param pXmlNode The COLLADA morph element.
\param pMaterialSequence A ordered sequence of material symbols connecting to the target geometry.
\return Return the pointer to the target geometry.
```

<a id="sym-1813435"></a>

## FbxReaderCollada::ImportController

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 238 · prototype

```
FbxGeometry * FbxReaderCollada::ImportController(const FbxString & pControllerID,const FbxDynamicArray<FbxString> & pMaterialSequence)
```

Комментарий исходника

```
Import a COLLADA controller element.
\param pXmlNode The COLLADA controller ID.
\param pMaterialSequence A ordered sequence of material symbols connecting to the target geometry.
\return Return the pointer to the target geometry.
```

<a id="sym-1813436"></a>

## FbxReaderCollada::ImportCamera

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 245 · prototype

```
FbxCamera * FbxReaderCollada::ImportCamera(xmlNode * pXmlNode)
```

Комментарий исходника

```
Import a COLLADA camera element.
\param pXmlNode The COLLADA camera element.
\return The created camera object and return \c NULL if failed.
\remarks Camera parameters will also be imported, such as FOV, aspect ratio, etc.
```

<a id="sym-1813437"></a>

## FbxReaderCollada::ImportLight

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 252 · prototype

```
FbxLight * FbxReaderCollada::ImportLight(xmlNode * pXmlNode)
```

Комментарий исходника

```
Import a COLLADA light element.
\param pXmlNode The COLLADA light element.
\return The created light object and return \c NULL if failed.
Following types of light are supported now: ambient light, directional light, point light, and spot light.
```

<a id="sym-1813438"></a>

## FbxReaderCollada::ImportMaterial

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 258 · prototype

```
FbxSurfaceMaterial * FbxReaderCollada::ImportMaterial(xmlNode * pXmlNode)
```

Комментарий исходника

```
Import a COLLADA material element.
\param pXmlNode The COLLADA material element.
\return The created material object and return \c NULL if failed.
```

<a id="sym-1813439"></a>

## FbxReaderCollada::ImportEffect

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 264 · prototype

```
FbxSurfaceMaterial * FbxReaderCollada::ImportEffect(xmlNode * pEffectElement)
```

Комментарий исходника

```
Import a COLLADA effect element.
\param pEffectElement The COLLADA effect element.
\return The created material object and return \c NULL if failed.
```

<a id="sym-1813440"></a>

## FbxReaderCollada::ImportEffectNVidiaExtension

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 271 · prototype

```
FbxSurfaceMaterial * FbxReaderCollada::ImportEffectNVidiaExtension(xmlNode * pEffectElement)
```

Комментарий исходника

```
Import a COLLADA effect NVIDIA_FXCOMPOSER extension.
\param pXmlNode The COLLADA technique element with profile
NVIDIA_FXCOMPOSER.
\return The created material object and return \c NULL if failed.
```

<a id="sym-1813441"></a>

## FbxReaderCollada::ImportTexture

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 278 · prototype

```
FbxFileTexture * FbxReaderCollada::ImportTexture(xmlNode * pXmlNode)
```

Комментарий исходника

```
Import a COLLADA texture element.
\param pXmlNode The COLLADA texture element.
\return The created texture object and return \c NULL if failed.
\remarks Following types of texture are supported now: ambient, diffuse, emission, reflective, specular, transparent.
```

<a id="sym-1813442"></a>

## FbxReaderCollada::ImportImage

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 284 · prototype

```
FbxFileTexture * FbxReaderCollada::ImportImage(xmlNode * pXmlNode)
```

Комментарий исходника

```
Import a COLLADA image element.
\param pXmlNode The COLLADA image element.
\return The created texture object and return \c NULL if failed.
```

<a id="sym-1813443"></a>

## FbxReaderCollada::ImportMesh

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 295 · prototype

```
FbxGeometry * FbxReaderCollada::ImportMesh(xmlNode * pXmlNode,const FbxDynamicArray<FbxString> & pMaterialSequence,FbxArray<FbxObject * > & pObjects)
```

Комментарий исходника

```
Import a COLLADA mesh element.
If this mesh element contains polygons, polygon list or triangles elements, a FBX mesh will be created.
If it contains lines or line strips elements, a FBX line will be created.
\param pXmlNode The COLLADA mesh element.
\param pMaterialSequence A ordered sequence of material symbols connecting to the geometry.
\param pObjects List of all the created objects. If this mesh contains lines or line strips as well as
                the polymesh, the array will be filled with: [mesh, line, line strip]
\return The created geometry object and return \c NULL if failed.
```

<a id="sym-1813444"></a>

## FbxReaderCollada::ImportVertices

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 303 · prototype

```
bool FbxReaderCollada::ImportVertices(xmlNode * pVerticesElement,FbxGeometry * pGeometry)
```

Комментарий исходника

```
Import a COLLADA vertices element.
\param pVerticesElement The COLLADA vertices element.
\param pGeometry The FBX geometry object to store the vertices.
\return true on success, false otherwise.
\remarks Besides vertex, the vertex colors and normals are also imported.
```

<a id="sym-1813445"></a>

## FbxReaderCollada::ImportPolygons

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 312 · prototype

```
bool FbxReaderCollada::ImportPolygons(xmlNode * pXmlNode,FbxMesh & pMesh,const FbxDynamicArray<FbxString> & pMaterialSequence)
```

Комментарий исходника

```
Import polygons of Collada mesh node to FBX mesh node.
\param pXmlNode Pointer to XML mesh Node.
\param pMesh The FBX mesh object.
\param pMaterialSequence A ordered sequence of material symbols connecting to the mesh.
\return true on success, false otherwise.
\remarks Vertex colors, normals, UVs, textures and materials which related to polygons, are also imported.
```

<a id="sym-1813446"></a>

## FbxReaderCollada::ImportTransforms

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 320 · prototype

```
bool FbxReaderCollada::ImportTransforms(xmlNode * pXmlNode,FbxNode * pNode)
```

Комментарий исходника

```
Import the transformation of Collada node to FBX node.
\param pXmlNode Pointer to XML Node.
\param pNode The FBX node.
\return true on success, false otherwise.
\remarks Transformation will cover matrix, translation, rotation, scale, skew, perspective, etc.
```

<a id="sym-1813447"></a>

## FbxReaderCollada::ImportRotationElement

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 327 · prototype

```
int FbxReaderCollada::ImportRotationElement(xmlNode * pXmlNode,FbxVector4 & pRotationVector)
```

Комментарий исходника

```
Import a COLLADA rotation element.
\param pXmlNode The COLLADA rotation element.
\param pRotationVector Vector4 value to return the rotation vector.
\return Return the rotation axis index.
```

<a id="sym-1813448"></a>

## FbxReaderCollada::SetRotationOrder

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 333 · prototype

```
void FbxReaderCollada::SetRotationOrder(FbxNode * pNode,const FbxArray<int> & pRotationOrder)
```

Комментарий исходника

```
Extrapolate rotation order by the given int list.
\param pNode The node whose rotation order is updated.
\param pRotationOrder The int list representing the rotation order.
```

<a id="sym-1813449"></a>

## FbxReaderCollada::ImportLookAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 344 · prototype

```
bool FbxReaderCollada::ImportLookAt(xmlNode * pXmlNode,FbxVector4 & lCameraPosition,FbxVector4 & lInterestPosition,FbxVector4 & lUpVector,FbxAMatrix & lCameraTransformMatrix)
```

Комментарий исходника

```
Import Collada look at node, and computed camera position, interest, up vector, etc.
\param pXmlNode Pointer to XML look at Node.
\param lCameraPosition Vector4 value to return camera position.
\param lInterestPosition Vector4 value to return camera interest position.
\param lUpVector Vector4 value to return camera up vector.
\param lCameraTransformMatrix XMatrix value to return camera transform matrix.
\return true on success, false otherwise.
\remarks Computed camera parameters are saved in lCameraPosition, lInterestPosition, lUpVector, lCameraTransformMatrix.
```

<a id="sym-1813450"></a>

## FbxReaderCollada::IsNodeExportable

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 362 · prototype

```
bool FbxReaderCollada::IsNodeExportable(FbxString lId)
```

Комментарий исходника

```
Return false if we do not want to import a node with the given ID.
\param lId The node ID.
\return true for importable, false for in-importable.
\remarks Do not import camera nodes with IDs (perspective, top, bottom,
left, right, side, front or back), since they are global cameras already created in FBX.
```

<a id="sym-1813451"></a>

## FbxReaderCollada::CheckColladaVersion

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 368 · prototype

```
bool FbxReaderCollada::CheckColladaVersion(const FbxString & pVersionString)
```

Комментарий исходника

```
Check if the Collada version is 1.4.*.
\param pVersionString The string representing the COLLADA version, like "1.4.1".
\return \c true if the Collada version is 1.4.* or \c false otherwise.
```

<a id="sym-1813452"></a>

## FbxReaderCollada::AddNotificationError

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 381 · prototype

```
void FbxReaderCollada::AddNotificationError(FbxString pError)
```

Комментарий исходника

```
Add notification error info to notify users.
\param pError String of error info.
```

<a id="sym-1813453"></a>

## FbxReaderCollada::AddNotificationWarning

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 386 · prototype

```
void FbxReaderCollada::AddNotificationWarning(FbxString pWarning)
```

Комментарий исходника

```
Add notification warning info to notify users.
\param pWarning String of warning info.
```

<a id="sym-1813454"></a>

## FbxReaderCollada::ImportScene

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 394 · prototype

```
bool FbxReaderCollada::ImportScene(xmlNode * pColladaNode)
```

Комментарий исходника

```
Import the whole scene from the root element of a COLLADA file.
This is the main entry of COLLADA reader.
\param pColladaNode The root element.
\return Return \c true on success and \c false otherwise.
```

<a id="sym-1813455"></a>

## FbxReaderCollada::Preprocess

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 399 · prototype

```
void FbxReaderCollada::Preprocess(xmlNode * pColladaElement)
```

Комментарий исходника

```
Preprocess the COLLADA scene.
\param pColladaElement The root element of COLLADA scene.
```

<a id="sym-1813456"></a>

## FbxReaderCollada::BuildUpLibraryMap

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 403 · prototype

```
void FbxReaderCollada::BuildUpLibraryMap()
```

Комментарий исходника

```
Build up the cache map from COLLADA element id to their data, which contain COLLADA elements and FBX objects.
```

<a id="sym-1813457"></a>

## FbxReaderCollada::BuildUpLibraryMap

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 409 · prototype

```
void FbxReaderCollada::BuildUpLibraryMap(xmlNode * pElement,const FbxString & pElementTag)
```

Комментарий исходника

```
Recursively build up the cache map from COLLADA element id to their data, which contain COLLADA elements and FBX objects.
/param pElement The parent element which may contain target elements.
/param pElementTag The tag of target elements.
```

<a id="sym-1813458"></a>

## FbxReaderCollada::ConnectMaterialsToNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 418 · prototype

```
bool FbxReaderCollada::ConnectMaterialsToNode(FbxNode * pNode,xmlNode * pElement,FbxDynamicArray<FbxString> & pMaterialSequence)
```

Комментарий исходника

```
Retrieve the material map from the bind_material element under an instance_geometry or instance_controller.
And connected the created materials to the node.
\param pNode The node to which the materials connect.
\param pElement The COLLADA instance_goemetry or instance_controller element.
\param pMaterialSequence The ordered material symbols which is used to create geometries.
\return Return \c true on success and \c false otherwise.
```

<a id="sym-1813459"></a>

## FbxReaderCollada::ImportTransparent

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 425 · prototype

```
bool FbxReaderCollada::ImportTransparent(xmlNode * pElement,FbxSurfaceLambert * pSurfaceMaterial)
```

Комментарий исходника

```
Import COLLADA transparent and transparency attributes in a COLLADA effect element.
\param pElement A COLLADA Lambert, Phong, constant or Blinn element.
\param pSurfaceMaterial A FBX surface material.
\return Return \c true on success and \c false otherwise.
```

<a id="sym-1813460"></a>

## FbxReaderCollada::GetLibrary

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 439 · prototype

```
FbxObject * FbxReaderCollada::GetLibrary(const LibraryTypeTraits & pTypeTraits,const FbxString & pID)
```

Комментарий исходника

```
Get a typed element from the library element with a given ID.
\param pTypeTraits The traits of type.
\param pID The ID of the element.
\return The FBX object.
```

<a id="sym-1813461"></a>

## FbxReaderCollada::GetLibrary

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 440 · prototype

```
FbxObject * FbxReaderCollada::GetLibrary(const LibraryTypeTraits & pTypeTraits,xmlNode * pElement)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813462"></a>

## FbxReaderCollada::ImportMatrixAnimation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 447 · prototype

```
bool FbxReaderCollada::ImportMatrixAnimation(FbxNode * pNode,const FbxString & pAnimationChannelID)
```

Комментарий исходника

```
Import the transform animation of a given node.
\param pNode The node whose transform to be animated.
\pAnimationChannelID The ID of animation element.
\return Return \c true on success and \c false otherwise.
```

<a id="sym-1813463"></a>

## FbxReaderCollada::ImportPropertyAnimation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 455 · prototype

```
bool FbxReaderCollada::ImportPropertyAnimation(FbxProperty & pProperty,const FbxString & pAnimationChannelID,const char * pChannelName=NULL)
```

Комментарий исходника

```
Import the animation of a given attribute.
\param pProperty The property to be animated.
\param pAnimationChannelID The ID of animation element.
\param pChannelName The channel name if the property has multiple channels.
\return Return \c true on success and \c false otherwise.
```

<a id="sym-1813464"></a>

## FbxReaderCollada::GetAnimLayer

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 461 · prototype

```
FbxAnimLayer * FbxReaderCollada::GetAnimLayer(const FbxString & pAnimationID)
```

Комментарий исходника

```
Get the animation layer to which the specific animation curve belongs.
\param pAnimationID The ID of the animation curve.
\return The animation layer.
```

<a id="sym-1813465"></a>

## FbxReaderCollada::GetLocalUnitConversion

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 467 · prototype

```
double FbxReaderCollada::GetLocalUnitConversion(xmlNode * pElement)
```

Комментарий исходника

```
Import local unit conversion.
\param pElement The specific element.
\return Return the local unit conversion.
```

<a id="sym-1813466"></a>

## FbxReaderCollada::SetProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 473 · prototype

```
void FbxReaderCollada::SetProperty(xmlNode * pPropertyElement,FbxProperty & pProperty)
```

Комментарий исходника

```
Set the value of the property.
\param pPropertyElement The corresponding element.
\param pProperty The specific property.
```

<a id="sym-1813467"></a>

## FbxReaderCollada::ImportPropertyValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 480 · prototype

```
void FbxReaderCollada::ImportPropertyValue(FbxObject * pObject,const char * pPropertyName,xmlNode * pPropertyValueElement)
```

Комментарий исходника

```
Create a property with given name and set the value.
\param pObject The object as the parent of the property.
\param pPropertyName The name of the property.
\param pPropertyValueElement The element containing the value.
```

<a id="sym-1813468"></a>

## FbxReaderCollada::ColladaElementData::ColladaElementData

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 501 · function

```
FbxReaderCollada::ColladaElementData::ColladaElementData(xmlNode * pElement=NULL)
```

AST · строки 501–502

```
502 Инициализирует — : mColladaElement(pElement), mFBXObject(NULL)
502 Пустое тело функции.
```

<a id="sym-1813469"></a>

## FbxReaderCollada::AnimationClipData::AnimationClipData

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 527 · function

```
FbxReaderCollada::AnimationClipData::AnimationClipData(const FbxString & pID)
```

AST · строки 527–527

```
527 Инициализирует — : mID(pID), mAnimLayer(NULL)
527 Пустое тело функции.
```

<a id="sym-1813470"></a>

## FbxReaderCollada::AnimationClipData::AnimationClipData

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 528 · function

```
FbxReaderCollada::AnimationClipData::AnimationClipData(const AnimationClipData & pOther)
```

AST · строки 528–528

```
528 Записывает в *this значение pOther
```

<a id="sym-1813471"></a>

## FbxReaderCollada::AnimationClipData::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxreadercollada14.h, строка 529 · function

```
AnimationClipData & FbxReaderCollada::AnimationClipData::operator =(const AnimationClipData & pOther)
```

Границы Ctags · строки 529–529

```
529 Записывает в mID значение pOther.mID
529 Записывает в mAnimationElementIDs значение pOther.mAnimationElementIDs
529 Записывает в mAnimLayer значение pOther.mAnimLayer
529 Возвращает *this
```

<a id="sym-1813472"></a>

## FbxWriterCollada::FbxWriterCollada

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 38 · prototype

```
FbxWriterCollada::FbxWriterCollada(FbxManager & pManager,int pID,FbxStatus & pStatus)
```

Комментарий исходника

```
Constructor.
\param pManager FBX SDK object Manager.
\param pID      Internal ID.
\param pStatus  The FbxStatus object to hold error codes.
```

<a id="sym-1813473"></a>

## FbxWriterCollada::~FbxWriterCollada

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 41 · prototype

```
FbxWriterCollada::~FbxWriterCollada()
```

Комментарий исходника

```
! Destructor.
```

<a id="sym-1813474"></a>

## FbxWriterCollada::FileCreate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 54 · prototype

```
bool FbxWriterCollada::FileCreate(char * pFileName)
```

Комментарий исходника

```
Create and open file with the given name.
\param pFileName the name of file.
\return Return true if the specified file is created and opened.
```

<a id="sym-1813475"></a>

## FbxWriterCollada::FileClose

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 59 · prototype

```
bool FbxWriterCollada::FileClose()
```

Комментарий исходника

```
Close file.
\return Return true if file is closed successfully, false otherwise.
```

<a id="sym-1813476"></a>

## FbxWriterCollada::IsFileOpen

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 64 · prototype

```
bool FbxWriterCollada::IsFileOpen()
```

Комментарий исходника

```
Check if current file is open.
\return Return true if file is open, false otherwise.
```

<a id="sym-1813477"></a>

## FbxWriterCollada::GetWriteOptions

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 75 · function

```
void FbxWriterCollada::GetWriteOptions()
```

AST · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-1813478"></a>

## FbxWriterCollada::Write

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 81 · prototype

```
bool FbxWriterCollada::Write(FbxDocument * pDocument)
```

Комментарий исходника

```
Export the FBX document to Collada file, according to the given options settings.
\param pDocument FBX Document to export.
\return true on success, false otherwise.
```

<a id="sym-1813479"></a>

## FbxWriterCollada::PreprocessScene

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 88 · prototype

```
bool FbxWriterCollada::PreprocessScene(FbxScene & pScene)
```

Комментарий исходника

```
Process FBX scene before exporting FBX scene to Collada file.
\param pScene the FBX scene to precess.
\return Return true if the given scene is processed successfully.
\remarks This function is processing name clash, special transformation conversion etc.
```

<a id="sym-1813480"></a>

## FbxWriterCollada::PostprocessScene

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 94 · prototype

```
bool FbxWriterCollada::PostprocessScene(FbxScene & pScene)
```

Комментарий исходника

```
Process FBX scene after exporting FBX scene to Collada file.
\param pScene the FBX scene to precess.
\return Return true if the given scene is processed successfully.
```

<a id="sym-1813481"></a>

## FbxWriterCollada::ExportAsset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 116 · prototype

```
xmlNode * FbxWriterCollada::ExportAsset(xmlNode * pXmlNode,FbxDocumentInfo * pSceneInfo)
```

Комментарий исходника

```
Export FBX scene info to Collada asset.
\param pXmlNode the XML Node to export asset, asset nodes will be added as children to this XML node.
\param pSceneInfo Pointer to the FBX scene information object.
\return Return pointer to XML asset node.
\remarks Asset here contains user-defined summary data, such as:
contributor, author, authoring tool, created time, Axis System, etc.
```

<a id="sym-1813482"></a>

## FbxWriterCollada::ExportScene

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 122 · prototype

```
xmlNode * FbxWriterCollada::ExportScene(FbxScene * pScene)
```

Комментарий исходника

```
Export FBX scene.
\param pScene Pointer to the FBX scene object.
\return The pointer to XML scene element.
```

<a id="sym-1813483"></a>

## FbxWriterCollada::ExportLibraries

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 130 · prototype

```
bool FbxWriterCollada::ExportLibraries(xmlNode * pXmlNode)
```

Комментарий исходника

```
Export Libraries to the Collada document.
\param pXmlNode Pointer to XML Node, it should be the asset node.
\return Return true if all libraries are exported successfully.
\remarks  After the libraries are created, call this function to add libraries to the Collada document.
Libraries are added as the siblings just after the given pXmlNode.
```

<a id="sym-1813484"></a>

## FbxWriterCollada::ExportNodeRecursive

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 140 · prototype

```
xmlNode * FbxWriterCollada::ExportNodeRecursive(xmlNode * pXmlNode,const FbxNode * pNode)
```

Комментарий исходника

```
Export the given FBX node and its hierarchy to Collada XML nodes.
\param pXmlNode Pointer to XML Node, created XML nodes hierarchy will be added as children to this XML node.
\param pNode Pointer to FBX node, it should be one node in FBX nodes tree.
\return Return pointer to XML node.
\remarks The returned XML node is corresponding to the given FBX node,
the returned XML node will be added as child to the given pXmlNode,
this method is called recursively.
```

<a id="sym-1813485"></a>

## FbxWriterCollada::ExportVisualSceneMAX3DExtension

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 146 · prototype

```
void FbxWriterCollada::ExportVisualSceneMAX3DExtension(xmlNode * pExtraElement,FbxScene * pScene)
```

Комментарий исходника

```
Export a Collada visual_scene MAX3D extension for the given FBX scene.
\param pExtraElement The parent COLLADA extra element.
\param pScene The FBX scene to be exported.
```

<a id="sym-1813486"></a>

## FbxWriterCollada::ExportVisualSceneFCOLLADAExtension

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 152 · prototype

```
void FbxWriterCollada::ExportVisualSceneFCOLLADAExtension(xmlNode * pExtraElement,FbxScene * pScene)
```

Комментарий исходника

```
Export a Collada visual_scene FCOLLADA extension for the given FBX scene.
\param pExtraElement The parent COLLADA extra element.
\param pScene The FBX scene to be exported.
```

<a id="sym-1813487"></a>

## FbxWriterCollada::ExportNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 161 · prototype

```
xmlNode * FbxWriterCollada::ExportNode(xmlNode * pXmlNode,const FbxNode * pNode)
```

Комментарий исходника

```
Export the given FBX node and its node attributes to Collada XML node.
\param pXmlNode Pointer to XML Node, created XML node will be added as child to this XML node.
\param pNode Pointer to FBX node, it should be one node in FBX nodes tree.
\return Return pointer to the created XML node.
\remarks The returned XML node is corresponding to the given FBX node,
the returned XML node will be added as child to the given pXmlNode.
```

<a id="sym-1813488"></a>

## FbxWriterCollada::ExportTransform

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 170 · prototype

```
bool FbxWriterCollada::ExportTransform(xmlNode * pXmlNode,const FbxNode * pNode)
```

Комментарий исходника

```
Export the given FBX node's default transformation.
\param pXmlNode Pointer to XML Node.
\param pNode Pointer to FBX node.
\return Return true if transformation is exported successfully.
\remarks  FBX node transformation info is exported to properties of pXmlNode and its children,
according to the Collada transformation structures.
```

<a id="sym-1813489"></a>

## FbxWriterCollada::ExportNodeAttribute

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 179 · prototype

```
bool FbxWriterCollada::ExportNodeAttribute(xmlNode * pXmlNode,const FbxNode * pNode)
```

Комментарий исходника

```
Export FBX node attributes, create different libraries according to different node attribute type.
\param pXmlNode Pointer to XML Node.
\param pNode Pointer to FBX node.
\return Return true if FBX node attributes is exported successfully, false otherwise.
\remarks  According to different FBX node attribute type, different libraries will be created, such as:
light, camera, geometry. See more details in CreateMeshLibrary(FbxNode* pNode), CreateCameraLibrary(FbxNode* pNode), CreateLightLibrary(FbxNode* pNode).
```

<a id="sym-1813490"></a>

## FbxWriterCollada::CreateMeshLibrary

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 187 · prototype

```
xmlNode * FbxWriterCollada::CreateMeshLibrary(const FbxNode * pNode)
```

Комментарий исходника

```
Create geometry library for the given FBX node.
\param pNode Pointer to FBX node, its node attribute type should be FbxNodeAttribute::eMesh, or FbxNodeAttribute::eNurbs, or FbxNodeAttribute::ePatch.
\return Return pointer to XML mesh library node.
\remarks The returned XML node will be added to the geometry library,
the geometry library will be added to the Collada document by ExportLibraries(xmlNode* pXmlNode).
```

<a id="sym-1813491"></a>

## FbxWriterCollada::CreateCameraLibrary

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 195 · prototype

```
xmlNode * FbxWriterCollada::CreateCameraLibrary(const FbxNode * pNode)
```

Комментарий исходника

```
Create camera library for the given FBX node.
\param pNode Pointer to FBX node, its node attribute type should be FbxNodeAttribute::eCamera.
\return Return pointer to XML camera library node.
\remarks The returned XML node will be added to the camera library,
the camera library will be added to the Collada document by ExportLibraries(xmlNode* pXmlNode).
```

<a id="sym-1813492"></a>

## FbxWriterCollada::CreateLightLibrary

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 203 · prototype

```
xmlNode * FbxWriterCollada::CreateLightLibrary(const FbxNode * pNode)
```

Комментарий исходника

```
Create light library for the given FBX node.
\param pNode Pointer to FBX node, its node attribute type should be FbxNodeAttribute::eLight.
\return Return pointer to XML light library node.
\remarks The returned XML node will be added to the light library,
the light library will be added to the Collada document by ExportLibraries(xmlNode* pXmlNode).
```

<a id="sym-1813493"></a>

## FbxWriterCollada::ExportMesh

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 211 · prototype

```
xmlNode * FbxWriterCollada::ExportMesh(const FbxNode * pNode)
```

Комментарий исходника

```
Export the given FBX mesh node to Collada XML node.
\param pNode Pointer to FBX node, its node attribute type should be FbxNodeAttribute::eMesh.
\return Return pointer to XML mesh node.
\remarks Vertex, polygons of the mesh will be exported.
Textures, materials, controllers, and shapes which linked to the mesh will also be exported.
```

<a id="sym-1813494"></a>

## FbxWriterCollada::ExportShapeGeometry

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 219 · prototype

```
xmlNode * FbxWriterCollada::ExportShapeGeometry(FbxMesh * pMeshShape,FbxString pShapeId)
```

Комментарий исходника

```
Export the given shape's geometry to Collada XML node.
\param pMeshShape, Pointer to FBX mesh, corresponding to shape.
\param pShapeId, a string to identify shape from internal shape meshes list.
\return Return pointer to XML shape geometry node.
\remarks The geometry of shape will be exported, materials of shape will not be exported.
```

<a id="sym-1813495"></a>

## FbxWriterCollada::ExportVertexPositions

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 232 · prototype

```
xmlNode * FbxWriterCollada::ExportVertexPositions(xmlNode * pXmlNode,FbxMesh * pMesh,FbxString pMeshName,bool pInGeometry,bool pExportControlPoints)
```

Комментарий исходника

```
Note why internally set pExportControlPoints to true?
```

<a id="sym-1813496"></a>

## FbxWriterCollada::ExportLayerElements

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 242 · prototype

```
xmlNode * FbxWriterCollada::ExportLayerElements(xmlNode * pXmlMesh,FbxMesh * pMesh,FbxString pName)
```

Комментарий исходника

```
Export all layer elements of the given mesh to Collada XML node.
\param pXmlMesh Pointer to XML Node, created XML layer elements nodes will be added as child to this XML node.
\param pMesh Pointer to FBX mesh object, all layer elements of this mesh node will be exported.
\param pName String which used to construct the names of XML layer elements nodes.
\return Return the modified pXmlMesh.
\remarks Layer elements including Normals, UVs, Vertex Colors are covered,
polygon groups and other undefined layer elements are NOT supported.
```

<a id="sym-1813497"></a>

## FbxWriterCollada::ExportNormals

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 253 · prototype

```
xmlNode * FbxWriterCollada::ExportNormals(xmlNode * pXmlNode,FbxMesh * pMesh,FbxString pName,FbxString pExt,int pLayerIndex)
```

Комментарий исходника

```
Export Normals of specified layer of the given mesh to Collada XML node.
\param pXmlNode Pointer to XML Node, created XML Normals node will be added as child to this XML node.
\param pMesh Pointer to FBX mesh object, normals layer element of this mesh node will be exported.
\param pName String which used to construct the names of XML normals nodes.
\param pExt Extension string which used to construct the names of XML normals nodes.
\param pLayerIndex Specify an index of layers to export, normals of other layers will NOT be exported.
\return Return pointer to XML Normals node.
\remarks The returned XML node will be added as child to the given pXmlNode.
```

<a id="sym-1813498"></a>

## FbxWriterCollada::ExportUVs

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 263 · prototype

```
xmlNode * FbxWriterCollada::ExportUVs(xmlNode * pXmlNode,FbxMesh * pMesh,FbxString pName,int pLayerIndex)
```

Комментарий исходника

```
Export UVs of specified layer of the given mesh to Collada XML node.
\param pXmlNode Pointer to XML Node, created XML UVs node will be added as child to this XML node.
\param pMesh Pointer to FBX mesh object, UVs layer element of this mesh node will be exported.
\param pName String which used to construct the names of XML UVs nodes.
\param pLayerIndex Specify an index of layers to export, UVs of other layers will NOT be exported.
\return Return pointer to XML UVs node.
\remarks The returned XML node will be added as child to the given pXmlNode.
```

<a id="sym-1813499"></a>

## FbxWriterCollada::ExportVertexColors

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 273 · prototype

```
xmlNode * FbxWriterCollada::ExportVertexColors(xmlNode * pXmlNode,FbxMesh * pMesh,FbxString pName,int pLayerIndex)
```

Комментарий исходника

```
Export VertexColors of specified layer of the given mesh to Collada XML node.
\param pXmlNode Pointer to XML Node, created XML VertexColors node will be added as child to this XML node.
\param pMesh Pointer to FBX mesh object, VertexColors layer element of this mesh node will be exported.
\param pName String which used to construct the names of XML VertexColors nodes.   
\param pLayerIndex Specify an index of layers to export, VertexColors of other layers will NOT be exported.
\return Return pointer to XML VertexColors node.
\remarks The returned XML node will be added as child to the given pXmlNode.
```

<a id="sym-1813500"></a>

## FbxWriterCollada::ExportVertices

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 281 · prototype

```
xmlNode * FbxWriterCollada::ExportVertices(xmlNode * pXmlNode,FbxMesh * pMesh,FbxString pName)
```

Комментарий исходника

```
Export the given mesh's vertex to Collada XML node.
\param pXmlNode Pointer to XML Node.
\param pMesh Pointer to FBX mesh object.
\param pName Name of the XML node to export, usually it's the name of FBX mesh node.
\return Return pointer to the created XML vertex node.
```

<a id="sym-1813501"></a>

## FbxWriterCollada::ExportPolygons

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 293 · prototype

```
xmlNode * FbxWriterCollada::ExportPolygons(xmlNode * pMeshElement,FbxMesh * pMesh,FbxString pMaterialName,int pMaterialIndexInNode,FbxString pName,bool pShape=false)
```

Комментарий исходника

```
Export the given mesh's polygons to Collada XML node.
\param pMeshElement Pointer to XML Node.
\param pMesh Pointer to FBX mesh object.
\param pMaterialName Specify the name of materials property.
\param pMaterialIndexInNode Specify the material index in the FBXNode (will be ignored if there is only 1 material in the node)
\param pName String which used to construct the names of created XML nodes.
\param pShape true for shape node, false for general node, the default value is false;
don't write out the materials if pShape is true.
\return Return pointer to the created XML Polygons node.
```

<a id="sym-1813502"></a>

## FbxWriterCollada::ExportMeshMaterials

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 300 · prototype

```
bool FbxWriterCollada::ExportMeshMaterials(FbxMesh * pMesh,int pNbMat)
```

Комментарий исходника

```
Export all the materials used by the given mesh.
\param pMesh FBX mesh to export.
\param pNbMat materials count of pMesh.
\return true on success, false otherwise.
```

<a id="sym-1813503"></a>

## FbxWriterCollada::ExportMaterial

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 308 · prototype

```
xmlNode * FbxWriterCollada::ExportMaterial(FbxSurfaceMaterial * pMaterial)
```

Комментарий исходника

```
Export the given material to the Material library.
\param pMaterial Specify the surface material to export.
\return Return pointer to the corresponding XML material node.
\remarks If the given material is already in the materials library, return the XML node;
otherwise, create and add XML material node to the Material library.
```

<a id="sym-1813504"></a>

## FbxWriterCollada::ExportEffect

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 320 · prototype

```
xmlNode * FbxWriterCollada::ExportEffect(FbxSurfaceMaterial * pMaterial,FbxString pEffectId)
```

Комментарий исходника

```
Export the given material to the Effect library.
\param pMaterial Specify the surface material to export.
\param pEffectId Specify the effect ID to export.
\return Return pointer to the corresponding XML effect node.
\remarks Material is an instance of an effect.
If the given material is already in the Effect library, return the XML node;
otherwise, create and add XML effect node to the Effect library.
Collada Effect support: Ambient Color, Diffuse Color, Emissive Color, Specular Color, Shiness, Reflective / Reflectivity,
Opacity / Transparency.
```

<a id="sym-1813505"></a>

## FbxWriterCollada::AddMaterialTextureInput

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 331 · prototype

```
bool FbxWriterCollada::AddMaterialTextureInput(xmlNode * pXmlMaterial,FbxFileTexture * pTexture,FbxString pImageId,int pLayerIndex,int pLayerElementType)
```

Комментарий исходника

```
Note why return true when failed and popped waring?
```

<a id="sym-1813506"></a>

## FbxWriterCollada::ExportTexture

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 339 · prototype

```
xmlNode * FbxWriterCollada::ExportTexture(FbxFileTexture * pTexture,FbxString pImageId,int pLayerIndex)
```

Комментарий исходника

```
Export the given texture to Collada XML node.
\param pTexture FBX texture to export.
\param pImageId A string to identify image from the image library.
\param pLayerIndex Specify an index of layers to export.
\return Return pointer to the created XML texture node.
```

<a id="sym-1813507"></a>

## FbxWriterCollada::ExportMeshTextures

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 346 · prototype

```
bool FbxWriterCollada::ExportMeshTextures(FbxMesh * pMesh)
```

Комментарий исходника

```
Export all the textures used by the given mesh.
\param pMesh FBX mesh to export.
\return true on success, false otherwise.
\remarks The materials will also be Exported if needed.
```

<a id="sym-1813508"></a>

## FbxWriterCollada::ExportCamera

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 353 · prototype

```
xmlNode * FbxWriterCollada::ExportCamera(const FbxNode * pNode)
```

Комментарий исходника

```
Export the given FBX camera node to Collada XML node.
\param pNode Pointer to FBX node, its node attribute type should be FbxNodeAttribute::eCamera.
\return Return pointer to XML node.
\remarks Camera parameters and properties will be exported.
```

<a id="sym-1813509"></a>

## FbxWriterCollada::ExportLight

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 360 · prototype

```
xmlNode * FbxWriterCollada::ExportLight(const FbxNode * pNode)
```

Комментарий исходника

```
Export the given FBX light node to Collada XML node.
\param pNode Pointer to FBX node, its node attribute type should be FbxNodeAttribute::eLight.
\return Return pointer to XML node.
\remarks Light parameters and properties will be exported.
```

<a id="sym-1813510"></a>

## FbxWriterCollada::ExportSceneAmbient

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 364 · prototype

```
void FbxWriterCollada::ExportSceneAmbient(xmlNode * pVisualSceneElement)
```

Комментарий исходника

```
Export the global ambient to Collada XML light node.
```

<a id="sym-1813511"></a>

## FbxWriterCollada::ExportController

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 371 · prototype

```
bool FbxWriterCollada::ExportController(FbxMesh * pMesh)
```

Комментарий исходника

```
Export controllers of the given mesh to Collada XML node.
\param pMesh FBX mesh to export, it should be a binded skin.
\return true on success.
\remarks A morph controller will be exported by ExportControllerShape().
```

<a id="sym-1813512"></a>

## FbxWriterCollada::ExportControllerShape

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 378 · prototype

```
bool FbxWriterCollada::ExportControllerShape(FbxMesh * pMesh)
```

Комментарий исходника

```
Export morph controllers of the given mesh to Collada XML node.
\param pMesh FBX mesh to export, it should has more than one shape.
\return true on success.
\remarks Morph controller is also called shape deformer.
```

<a id="sym-1813513"></a>

## FbxWriterCollada::ExportJointWeights

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 387 · prototype

```
xmlNode * FbxWriterCollada::ExportJointWeights(xmlNode * pXmlNode,FbxMesh * pMesh,FbxString pExt)
```

Комментарий исходника

```
Note : empty method now
```

<a id="sym-1813514"></a>

## FbxWriterCollada::UpdateMeshLibraryWithShapes

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 395 · prototype

```
bool FbxWriterCollada::UpdateMeshLibraryWithShapes(xmlNode * pXmlNode)
```

Комментарий исходника

```
Update mesh library with the shapes found, and add shapes as nodes in the scene.
\param pXmlNode Pointer to XML Node, created shape node will be added as child to this XML node.
\return true on success, false otherwise.
\remarks This method will create a geometry node in geometry library for every shape as needed,
XML shape nodes will also be created and added to scene.
```

<a id="sym-1813515"></a>

## FbxWriterCollada::ExportAnimation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 402 · prototype

```
bool FbxWriterCollada::ExportAnimation(FbxNode * pNode)
```

Комментарий исходника

```
Export animations of the given node and its children, if they are animated.
\param pNode FBX node to export, it should be animated.
\return true on success, false otherwise.
\remarks This method is called recursively, the animations of all the children of pXmlNode will also be exported.
```

<a id="sym-1813516"></a>

## FbxWriterCollada::ExportAnimationCurves

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 409 · prototype

```
bool FbxWriterCollada::ExportAnimationCurves(FbxNode * pNode,xmlNode * pAnimationNode)
```

Комментарий исходника

```
Export all the animation curves of the given node to Collada XML node.
\param pNode FBX node to export, it should be animated.
\param pAnimationNode Pointer to XML Node, created sub-animation nodes will be added as children to this XML node.
\return true on success.
```

<a id="sym-1813517"></a>

## FbxWriterCollada::ExportImage

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 415 · prototype

```
const FbxString FbxWriterCollada::ExportImage(FbxFileTexture * pTexture)
```

Комментарий исходника

```
Export the texture into library_images.
\param pTexture The texture whose file name to be exported.
\return Return the ID of the create image element.
```

<a id="sym-1813518"></a>

## FbxWriterCollada::ExportCurve

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 428 · prototype

```
bool FbxWriterCollada::ExportCurve(xmlNode * pAnimationNode,FbxAnimCurve * pCurve,const char * pChannelName,const char * pSubChannelName,bool pExportShape=false,bool pExportIntensity=false,bool pExportLib=false)
```

Комментарий исходника

```
Export the given animation curve (FCurve) to Collada XML node.
\param pAnimationNode Pointer to XML Node, created sub-animation node will be added as child to this XML node.
\param pCurve Animation Curve to export.
\param pChannelName The name of animation channel.
\param pSubChannelName The name of animation sub-channel.
\param pExportShape Shape animation flag, default value is false; When it's true, Id nomenclature is a bit different.
\param pExportIntensity Intensity flag, default value is false; When it's true, FCurve values are divided by 100.
\param pExportLib Library flag, default value is false; When it's true, Id nomenclature is a bit different.
\return true on success.
\remarks When pExportShape or pExportIntensity is true, FCurve values are divided by 100.
```

<a id="sym-1813519"></a>

## FbxWriterCollada::NotZero

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 437 · prototype

```
bool FbxWriterCollada::NotZero(FbxVector4 pV)
```

Комментарий исходника

```
Check whether the first three elements of the given vector are both zero.
\param pV the FBX vector4 to check.    
\return Return true if one of the first three elements of pV is not zero, return false if all of the three elements are both zero.
\remarks If the absolute value of element is less than a tolerance, the element will be considered as zero.
```

<a id="sym-1813520"></a>

## FbxWriterCollada::NotValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 444 · prototype

```
bool FbxWriterCollada::NotValue(FbxVector4 pV,double pValue)
```

Комментарий исходника

```
Check whether the first three elements of the given vector are both equal to the given value.
\param pV the FBX vector4 to check.
\param pValue the value to check.
\return Return true if one of the first three elements of pV is NOT equal to pValue, return false if all of the three elements are both equal to pValue.
```

<a id="sym-1813521"></a>

## FbxWriterCollada::NotZero

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 451 · prototype

```
bool FbxWriterCollada::NotZero(double pD)
```

Комментарий исходника

```
Check whether the given value is zero.
\param pD the value to check.    
\return Return true if pD is NOT zero, return false if pD is zero.
\remarks If the absolute value of pD is less than a tolerance, pD is considered as zero.
```

<a id="sym-1813522"></a>

## FbxWriterCollada::IsTranslationAnimated

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 458 · prototype

```
bool FbxWriterCollada::IsTranslationAnimated(const FbxNode * pNode)
```

Комментарий исходника

```
Check whether the given node's translation is animated.
\param pNode the FBX node to check.
\return Return true if one of Translation X/Y/Z is animated, return false if both of Translation X/Y/Z are not animated.
\remarks If there is no key on one property, this property is not animated.
```

<a id="sym-1813523"></a>

## FbxWriterCollada::IsRotationAnimated

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 465 · prototype

```
bool FbxWriterCollada::IsRotationAnimated(const FbxNode * pNode)
```

Комментарий исходника

```
Check whether the given node's rotation is animated.
\param pNode the FBX node to check.
\return Return true if one of Rotation X/Y/Z is animated, return false if both of Rotation X/Y/Z are not animated.
\remarks If there is no key on one property, this property is not animated.
```

<a id="sym-1813524"></a>

## FbxWriterCollada::IsRotationAnimated

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 473 · prototype

```
bool FbxWriterCollada::IsRotationAnimated(const FbxNode * pNode,int pAxis)
```

Комментарий исходника

```
Check whether the given node's rotation of specified axis is animated.
\param pNode the FBX node to check.
\param pAxis Specify index of rotation axis, 0 for Rotation X, 1 for Rotation Y, 2 for Rotation Z.
\return Return true if the rotation of specified axis is animated, return false if it is not animated.
\remarks If there is no key on one property, this property is not animated.
```

<a id="sym-1813525"></a>

## FbxWriterCollada::IsScaleAnimated

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 480 · prototype

```
bool FbxWriterCollada::IsScaleAnimated(const FbxNode * pNode)
```

Комментарий исходника

```
Check whether the given node's scale is animated.
\param pNode the FBX node to check.
\return Return true if one of Scale X/Y/Z is animated, return false if both of Scale X/Y/Z are not animated.
\remarks If there is no key on one property, this property is not animated.
```

<a id="sym-1813526"></a>

## FbxWriterCollada::CopyMesh

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 487 · prototype

```
void FbxWriterCollada::CopyMesh(FbxMesh * lNewMesh,FbxMesh * lRefMesh)
```

Комментарий исходника

```
Copy mesh parameters from pRefMesh to pNewMesh.
\param lNewMesh New FBX mesh.
\param lRefMesh Referenced FBX mesh.
\remarks Vertices, polygons, layers will be copied.
```

<a id="sym-1813527"></a>

## FbxWriterCollada::ConvertFocalLengthCurveToFOV

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 494 · prototype

```
void FbxWriterCollada::ConvertFocalLengthCurveToFOV(FbxAnimCurve * pFOVCurve,FbxAnimCurve * pFLCurve,FbxCamera * pCamera)
```

Комментарий исходника

```
Convert camera focal length animation curve to camera field of view animation curve.
\param pFOVCurve A curve that represents camera field of view.
\param pFLCurve A curve that represents camera focal length animation.
\param pCamera FBX camera to convert.
```

<a id="sym-1813528"></a>

## FbxWriterCollada::PreprocessNodeRecursive

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 502 · prototype

```
void FbxWriterCollada::PreprocessNodeRecursive(FbxNode * pNode)
```

Комментарий исходника

```
Preprocess the given FBX node and its hierarchy.
\param pNode Pointer to FBX node.
\remarks To correctly export FBX scene to Collada, this method process FBX nodes,
such as set pivot state for every FBX node, do special transformation conversion for FBX lights and cameras.
This method is called recursively.
```

<a id="sym-1813529"></a>

## FbxWriterCollada::ExportPropertyValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 508 · prototype

```
void FbxWriterCollada::ExportPropertyValue(const FbxProperty & pProperty,xmlNode * pParentElement)
```

Комментарий исходника

```
Export the value of the specific property as a child element of an element.
\param pProperty The property whose value to be exported.
\param pParentElement The parent element of the created element.
```

<a id="sym-1813530"></a>

## FbxWriterCollada::AddNotificationError

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 521 · prototype

```
void FbxWriterCollada::AddNotificationError(FbxString pError)
```

Комментарий исходника

```
Add notification error info to notify users.
\param pError String of error info.
```

<a id="sym-1813531"></a>

## FbxWriterCollada::AddNotificationWarning

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/collada/fbxwritercollada14.h, строка 526 · prototype

```
void FbxWriterCollada::AddNotificationWarning(FbxString pWarning)
```

Комментарий исходника

```
Add notification warning info to notify users.
\param pWarning String of warning info.
```

<a id="sym-1813532"></a>

## FbxFileVersionStrToInt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 194 · prototype

```
FBXSDK_DLL int FbxFileVersionStrToInt(const char * pFileVersion)
```

Комментарий исходника

```
Convert the FBX file version string to an integral number for <= or >= tests purposes.
\param pFileVersion File version string.
Some examples:
\code
    int version;
        version = FileVersionStrToInt(FBX2012_00_COMPATIBLE);    // version = 201200
        version = FileVersionStrToInt(FBX60_COMPATIBLE);         // version = 6000
        version = FileVersionStrToInt("FBX200900");              // version = 200900
        version = FileVersionStrToInt("Toto");                   // version = 0
        version = FileVersionStrToInt("");                       // version = -1
\endcode
\returns the file version number or 0 if an unsupported string value is passed.
```

<a id="sym-1813533"></a>

## FbxIODefaultRenderResolution::FbxIODefaultRenderResolution

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 226 · prototype

```
FbxIODefaultRenderResolution::FbxIODefaultRenderResolution()
```

Комментарий исходника

```
@{
! Default constructor.
```

<a id="sym-1813534"></a>

## FbxIODefaultRenderResolution::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 234 · prototype

```
void FbxIODefaultRenderResolution::Reset()
```

Комментарий исходника

```
@{
! Reset values to default.
```

<a id="sym-1813535"></a>

## FbxIOFileHeaderInfo::FbxIOFileHeaderInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 250 · prototype

```
FbxIOFileHeaderInfo::FbxIOFileHeaderInfo()
```

Комментарий исходника

```
@{
! Default constructor.
```

<a id="sym-1813536"></a>

## FbxIOFileHeaderInfo::~FbxIOFileHeaderInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 253 · prototype

```
FbxIOFileHeaderInfo::~FbxIOFileHeaderInfo()
```

Комментарий исходника

```
! Destructor.
```

<a id="sym-1813537"></a>

## FbxIOFileHeaderInfo::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 262 · prototype

```
void FbxIOFileHeaderInfo::Reset()
```

Комментарий исходника

```
! Reset values to default.
```

<a id="sym-1813538"></a>

## FbxIOFileHeaderInfo::ReadExtendedHeaderInformation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 267 · prototype

```
bool FbxIOFileHeaderInfo::ReadExtendedHeaderInformation(FbxIO *)
```

Комментарий исходника

```
A derived class can override this function to read additional information from the file header.
  \return false in case of failure that should stop loading the file.
```

<a id="sym-1813539"></a>

## FbxIO::FbxAutoResetXRefManager::FbxAutoResetXRefManager

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 355 · function

```
FbxIO::FbxAutoResetXRefManager::FbxAutoResetXRefManager(FbxIO * pFbx,FbxXRefManager & pXRefManager)
```

AST · строки 355–364

```
356 Инициализирует — : mFbx(pFbx) , mXRefManager(NULL)
359 Если ( mFbx )
361   Записывает в mXRefManager значение mFbx->ProjectGetXRefManager()
362   Вызывает mFbx->ProjectSetXRefManager(&pXRefManager)
```

<a id="sym-1813540"></a>

## FbxIO::FbxAutoResetXRefManager::~FbxAutoResetXRefManager

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 367 · function

```
FbxIO::FbxAutoResetXRefManager::~FbxAutoResetXRefManager()
```

AST · строки 367–373

```
369 Если ( mFbx )
371   Вызывает mFbx->ProjectSetXRefManager(mXRefManager)
```

<a id="sym-1813541"></a>

## FbxIO::Create

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 386 · function

```
FbxIO * FbxIO::Create(BinaryType pBinaryType,FbxStatus & pStatus)
```

AST · строки 386–386

```
386 Возвращает FbxNew< FbxIO >(pBinaryType, pStatus)
```

<a id="sym-1813542"></a>

## FbxIO::FbxIO

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 389 · prototype

```
FbxIO::FbxIO(BinaryType pBinaryType,FbxStatus & pStatus)
```

Комментарий исходника

```
Default constructor
```

<a id="sym-1813543"></a>

## FbxIO::~FbxIO

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 392 · prototype

```
FbxIO::~FbxIO()
```

Комментарий исходника

```
Destructor
```

<a id="sym-1813544"></a>

## FbxIO::ProjectOpen

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 410 · prototype

```
bool FbxIO::ProjectOpen(void * pAddress,FbxULong pMaxLength,FbxReader * pReader,bool pCheckCRC=false,bool pOpenMainSection=true,FbxIOFileHeaderInfo * pFileHeaderInfo=NULL)
```

Комментарий исходника

```
Open a project already in Memory 
\param pAddress
\param pMaxLength
\param pReader
\param pCheckCRC
\param pOpenMainSection
\param pFileHeaderInfo
\return \c true on success, \c false otherwise.
```

<a id="sym-1813545"></a>

## FbxIO::ProjectOpen

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 420 · prototype

```
bool FbxIO::ProjectOpen(const char * pName,FbxReader * pReader,bool pCheckCRC=false,bool pOpenMainSection=true,FbxIOFileHeaderInfo * pFileHeaderInfo=NULL)
```

Комментарий исходника

```
Open a project. 
\param pName
\param pReader
\param pCheckCRC
\param pOpenMainSection
\param pFileHeaderInfo
\return \c true on success, \c false otherwise.
```

<a id="sym-1813546"></a>

## FbxIO::ProjectOpen

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 431 · prototype

```
bool FbxIO::ProjectOpen(FbxStream * pStream,void * pStreamData,FbxReader * pReader,bool pCheckCRC=false,bool pOpenMainSection=true,FbxIOFileHeaderInfo * pFileHeaderInfo=NULL)
```

Комментарий исходника

```
Open a project. 
\param pStream
\param pStreamData
\param pReader
\param pCheckCRC
\param pOpenMainSection
\param pFileHeaderInfo
\return \c true on success, \c false otherwise.
```

<a id="sym-1813547"></a>

## FbxIO::ProjectOpenDirect

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 441 · prototype

```
bool FbxIO::ProjectOpenDirect(const char * pName,FbxReader * pReader,bool pCheckCRC=false,bool pOpenMainSection=true,FbxIOFileHeaderInfo * pFileHeaderInfo=NULL)
```

Комментарий исходника

```
Open project file without necessarily an .fbx extension. 
\param pName
\param pReader
\param pCheckCRC
\param pOpenMainSection
\param pFileHeaderInfo
\return \c true on success, \c false otherwise.
```

<a id="sym-1813548"></a>

## FbxIO::ProjectCreate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 452 · prototype

```
bool FbxIO::ProjectCreate(void * pAddress,FbxUInt pSize,FbxWriter * pWriter,bool pBinary,bool pEncrypted,FbxIOFileHeaderInfo * pFileHeaderInfo=NULL)
```

Комментарий исходника

```
Create a project in Memory 
\param pAddress
\param pSize
\param pWriter
\param pBinary
\param pEncrypted
\param pFileHeaderInfo
\return \c true on success, \c false otherwise.
```

<a id="sym-1813549"></a>

## FbxIO::ProjectCreate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 462 · prototype

```
bool FbxIO::ProjectCreate(const char * pName,FbxWriter * pWriter,bool pBinary,bool pEncrypted,FbxIOFileHeaderInfo * pFileHeaderInfo=NULL)
```

Комментарий исходника

```
Create a project. 
\param pName
\param pWriter
\param pBinary
\param pEncrypted
\param pFileHeaderInfo
\return \c true on success, \c false otherwise.
```

<a id="sym-1813550"></a>

## FbxIO::ProjectCreate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 473 · prototype

```
bool FbxIO::ProjectCreate(FbxStream * pStream,void * pStreamData,FbxWriter * pWriter,bool pBinary,bool pEncrypted,FbxIOFileHeaderInfo * pFileHeaderInfo=NULL)
```

Комментарий исходника

```
Create a project. 
\param pStream
\param pStreamData
\param pWriter
\param pBinary
\param pEncrypted
\param pFileHeaderInfo
\return \c true on success, \c false otherwise.
```

<a id="sym-1813551"></a>

## FbxIO::ProjectCreateDirect

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 483 · prototype

```
bool FbxIO::ProjectCreateDirect(const char * pName,FbxWriter * pWriter,bool pBinary,bool pEncrypted,FbxIOFileHeaderInfo * pFileHeaderInfo=NULL)
```

Комментарий исходника

```
Create a project without necessary an .fbx extension.
\param pName
\param pWriter
\param pBinary
\param pEncrypted
\param pFileHeaderInfo
\return \c true on success, \c false otherwise.
```

<a id="sym-1813552"></a>

## FbxIO::ProjectCreateEmpty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 493 · prototype

```
bool FbxIO::ProjectCreateEmpty(const char * pName,FbxWriter * pWriter,int pVersion,bool pBinary,bool pEncrypted)
```

Комментарий исходника

```
Create a project, without writing out the header (yet)
\param pName
\param pWriter
\param pVersion
\param pBinary
\param pEncrypted
\return \c true on success, \c false otherwise.
```

<a id="sym-1813553"></a>

## FbxIO::ProjectCreateEmpty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 504 · prototype

```
bool FbxIO::ProjectCreateEmpty(FbxStream * pStream,void * pStreamData,FbxWriter * pWriter,int pVersion,bool pBinary,bool pEncrypted)
```

Комментарий исходника

```
Create a project, without writing out the header (yet)
\param pStream
\param pStreamData
\param pWriter
\param pVersion
\param pBinary
\param pEncrypted
\return \c true on success, \c false otherwise.
```

<a id="sym-1813554"></a>

## FbxIO::ProjectWrite_BeginFileHeader

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 509 · prototype

```
bool FbxIO::ProjectWrite_BeginFileHeader()
```

Комментарий исходника

```
Write FBX signature at the top of the file, prepare file for writing header information 
\return \c true on success, \c false otherwise.
```

<a id="sym-1813555"></a>

## FbxIO::ProjectWrite_BeginExtendedHeader

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 514 · prototype

```
bool FbxIO::ProjectWrite_BeginExtendedHeader()
```

Комментарий исходника

```
Open up the 'extended header' 
\return \c true on success, \c false otherwise.
```

<a id="sym-1813556"></a>

## FbxIO::ProjectWrite_WriteExtendedHeader

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 520 · prototype

```
bool FbxIO::ProjectWrite_WriteExtendedHeader(const FbxIOFileHeaderInfo * pExtendedHeader)
```

Комментарий исходника

```
Write the contents of the extended header 
\param pExtendedHeader
\return \c true on success, \c false otherwise.
```

<a id="sym-1813557"></a>

## FbxIO::ProjectWrite_EndExtendedHeader

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 525 · prototype

```
bool FbxIO::ProjectWrite_EndExtendedHeader()
```

Комментарий исходника

```
Close the extended header 
\return \c true on success, \c false otherwise.
```

<a id="sym-1813558"></a>

## FbxIO::ProjectWrite_EndFileHeader

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 530 · prototype

```
bool FbxIO::ProjectWrite_EndFileHeader()
```

Комментарий исходника

```
Close up the header, prepare file for payload write. 
\return \c true on success, \c false otherwise.
```

<a id="sym-1813559"></a>

## FbxIO::ProjectClose

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 538 · prototype

```
bool FbxIO::ProjectClose(void ** pData=0,size_t * pSize=0)
```

Комментарий исходника

```
Close the project. 
\param pData
\param pSize
\return \c true on success, \c false otherwise.
\remark Caller is responsible for releasing pData
```

<a id="sym-1813560"></a>

## FbxIO::ProjectSetXRefManager

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 543 · prototype

```
void FbxIO::ProjectSetXRefManager(const FbxXRefManager *)
```

Комментарий исходника

```
Provide the XRef Manager to use to create the .fbm folder. 
\remarks If NULL is used, the old behavior (using the .fbx's folder) is used instead.
```

<a id="sym-1813561"></a>

## FbxIO::ProjectGetXRefManager

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 548 · prototype

```
const FbxXRefManager * FbxIO::ProjectGetXRefManager() const
```

Комментарий исходника

```
Get the XRef Manager to use. 
\return NULL if no XRef manager has been set.
```

<a id="sym-1813562"></a>

## FbxIO::ProjectCreateEmbeddedFolder

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 564 · prototype

```
bool FbxIO::ProjectCreateEmbeddedFolder(const FbxXRefManager & pXRefManager,FbxString & pCreatedFolder,const char * pUserDefinedFolder=NULL)
```

Комментарий исходника

```
Select (and create) a folder to store embedded files (the .fbm 
  file folder).  Takes into account the settings from the XRef Manager. 
\param pXRefManager
\param pCreatedFolder
\param pUserDefinedFolder User defined "working folder"
\return \c true on success, \c false otherwise.
\remarks If this already been called successfully, uses the path
previously created.
 
Client application is responsible for cleaning up this folder.
 
This will be automatically called if ProjectSetXRefManager()
has been called before the .fbm folder needs to be created.
```

<a id="sym-1813563"></a>

## FbxIO::SetEmbedded

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 569 · prototype

```
void FbxIO::SetEmbedded(bool pValue)
```

Комментарий исходника

```
On store event, use this function to tell if we are embedding. 
\param pValue
```

<a id="sym-1813564"></a>

## FbxIO::SetEmbeddingExtractionFolder

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 574 · prototype

```
void FbxIO::SetEmbeddingExtractionFolder(const char * pExtractionFolder)
```

Комментарий исходника

```
Explicitly set the embedding extraction folder. If this is never called, the FBX SDK will determine the best folder to extract embedded files.
\param pExtractionFolder The file path name where the embedded files should be extracted.
```

<a id="sym-1813565"></a>

## FbxIO::GetEmbeddingExtractionFolder

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 578 · prototype

```
const char * FbxIO::GetEmbeddingExtractionFolder()
```

Комментарий исходника

```
Retrieve the current folder destination where the embedded files will be extracted. This might not be initialized until file I/O is performed.
```

<a id="sym-1813566"></a>

## FbxIO::IsEmbedded

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 583 · prototype

```
bool FbxIO::IsEmbedded() const
```

Комментарий исходника

```
Check if file is embedded or not. 
\return \c true if file is embedded, false otherwise.
```

<a id="sym-1813567"></a>

## FbxIO::IsBinary

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 588 · prototype

```
bool FbxIO::IsBinary() const
```

Комментарий исходника

```
Check if file is binary or ASCII 
\return \c true if file is binary, false otherwise.
```

<a id="sym-1813568"></a>

## FbxIO::IsEncrypted

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 593 · prototype

```
bool FbxIO::IsEncrypted() const
```

Комментарий исходника

```
Return if binary file is encrypted 
\return \c true if file is encrypted, false otherwise.
```

<a id="sym-1813569"></a>

## FbxIO::CheckCRC

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 598 · prototype

```
bool FbxIO::CheckCRC()
```

Комментарий исходника

```
Check CRC code. File must be open, binary and encrypted.
  \return \c true if CRC code is valid or file is not open, binary and encrypted.
```

<a id="sym-1813570"></a>

## FbxIO::GetFileVersionNumber

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 603 · prototype

```
FbxUInt32 FbxIO::GetFileVersionNumber() const
```

Комментарий исходника

```
Return the file version number 
\return the file version number
```

<a id="sym-1813571"></a>

## FbxIO::CacheSize

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 608 · prototype

```
void FbxIO::CacheSize(FbxUInt32 pCacheSize)
```

Комментарий исходника

```
Set the cache size for accelerated IO 
\param pCacheSize cache size to set (Kilo Byte)
```

<a id="sym-1813572"></a>

## FbxIO::CacheSize

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 613 · prototype

```
FbxUInt32 FbxIO::CacheSize() const
```

Комментарий исходника

```
Return the current cache size
\return the current cache size
```

<a id="sym-1813573"></a>

## FbxIO::Fbx7Support

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 629 · prototype

```
bool FbxIO::Fbx7Support() const
```

Комментарий исходника

```
! \return Current state of the flag.
```

<a id="sym-1813574"></a>

## FbxIO::Fbx7Support

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 634 · prototype

```
void FbxIO::Fbx7Support(bool pSupport)
```

Комментарий исходника

```
Set the flag state to tell the parser to handle FBX7 files.
\param pSupport New flag state.
```

<a id="sym-1813575"></a>

## FbxIO::CompressArrays

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 637 · prototype

```
bool FbxIO::CompressArrays() const
```

Комментарий исходника

```
! \return Current State of the flag.
```

<a id="sym-1813576"></a>

## FbxIO::CompressArrays

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 642 · prototype

```
void FbxIO::CompressArrays(bool pCompress)
```

Комментарий исходника

```
Set the flag state. 
\param pCompress New flag state.
```

<a id="sym-1813577"></a>

## FbxIO::CompressMinimumSize

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 645 · prototype

```
int FbxIO::CompressMinimumSize() const
```

Комментарий исходника

```
! \return Current compression minimum size.
```

<a id="sym-1813578"></a>

## FbxIO::CompressMinimumSize

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 650 · prototype

```
void FbxIO::CompressMinimumSize(int pSize)
```

Комментарий исходника

```
Set the compression minimum size.
\param pSize Threshold at which compression may embark.
```

<a id="sym-1813579"></a>

## FbxIO::CompressLevel

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 653 · prototype

```
int FbxIO::CompressLevel() const
```

Комментарий исходника

```
! \return Current compression level.
```

<a id="sym-1813580"></a>

## FbxIO::CompressLevel

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 660 · prototype

```
void FbxIO::CompressLevel(int pLevel)
```

Комментарий исходника

```
Set the compression level.
\param pLevel Value of the desired compression.
\remarks The allowed range for pLevel is [0-9] where 0 equals no compression and
9 is as-much-as-we-can.
```

<a id="sym-1813581"></a>

## FbxIO::ProjectOpenMainSection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 672 · prototype

```
bool FbxIO::ProjectOpenMainSection()
```

Комментарий исходника

```
Open the main section of a project. 
\return \c true on success, \c false otherwise.
```

<a id="sym-1813582"></a>

## FbxIO::ProjectGetExtensionSectionCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 677 · prototype

```
int FbxIO::ProjectGetExtensionSectionCount() const
```

Комментарий исходника

```
Get the number of extension sections of a project.
\return the number of extension sections of a project.
```

<a id="sym-1813583"></a>

## FbxIO::ProjectOpenExtensionSection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 683 · prototype

```
bool FbxIO::ProjectOpenExtensionSection(int pExtensionSectionIndex)
```

Комментарий исходника

```
Open an extension section of a project. 
\param pExtensionSectionIndex
\return \c true on success, \c false otherwise.
```

<a id="sym-1813584"></a>

## FbxIO::ProjectCreateExtensionSection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 689 · prototype

```
bool FbxIO::ProjectCreateExtensionSection(bool pOverwriteLastExtensionSection=false)
```

Комментарий исходника

```
Create an extension section in a project, not allowed in ASCII and encrypted modes.
\param pOverwriteLastExtensionSection
\return \c true on success, \c false otherwise.
```

<a id="sym-1813585"></a>

## FbxIO::ProjectCloseSection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 693 · prototype

```
void FbxIO::ProjectCloseSection()
```

Комментарий исходника

```
Close current section.
```

<a id="sym-1813586"></a>

## FbxIO::ProjectGetCurrentSection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 698 · prototype

```
int FbxIO::ProjectGetCurrentSection() const
```

Комментарий исходника

```
Get current section. 
\return the current section.
```

<a id="sym-1813587"></a>

## FbxIO::ProjectGetCurrentSectionMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 703 · prototype

```
int FbxIO::ProjectGetCurrentSectionMode() const
```

Комментарий исходника

```
Get current section mode. 
\return the current section mode.
```

<a id="sym-1813588"></a>

## FbxIO::ProjectGetCurrentSectionVersion

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 708 · prototype

```
int FbxIO::ProjectGetCurrentSectionVersion() const
```

Комментарий исходника

```
Get current section version. 
\return the current section version.
```

<a id="sym-1813589"></a>

## FbxIO::ProjectGetSectionVersion

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 717 · prototype

```
int FbxIO::ProjectGetSectionVersion(int pSection) const
```

Комментарий исходника

```
Get the version number of a section.
\param pSection
\return the version number of a section.
\remarks For main section it can be either 1000, 2000, 2001, 3000, 3001, 4000, 4001 or 4050.
 For the extension section it can be either 4000, 4001 or 4050.
 Returns 0 if section number does not exist.
```

<a id="sym-1813590"></a>

## FbxIO::ProjectConvertVersionNumber

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 725 · prototype

```
void FbxIO::ProjectConvertVersionNumber(int pVersion,int & pMajor,int & pMinor,int & pRevision)
```

Комментарий исходника

```
Split a version number into major, minor and revision numbers.
\param pVersion Version number to split.
\param pMajor Integer to receive major version number.
\param pMinor Integer to receive minor version number.
\param pRevision Integer to receive revision version number.
```

<a id="sym-1813591"></a>

## FbxIO::IsPasswordProtected

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 730 · prototype

```
bool FbxIO::IsPasswordProtected() const
```

Комментарий исходника

```
Check the password protection flag.
\return \c true if the current section has a password, \c false otherwise.
```

<a id="sym-1813592"></a>

## FbxIO::CheckPassword

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 737 · prototype

```
bool FbxIO::CheckPassword(const char * pPassword)
```

Комментарий исходника

```
Set password protection flag to \c false if the argument matches the password stored in the section.
\param pPassword
\return \c true if the argument matches the password stored in the section, \c false otherwise.
\remarks This function only works in read mode.
```

<a id="sym-1813593"></a>

## FbxIO::WritePassword

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 745 · prototype

```
bool FbxIO::WritePassword(const char * pPassword)
```

Комментарий исходника

```
Encrypt and store password in a section.
\param pPassword
\return \c true on success, \c false otherwise.
\remarks This function only works in write mode and out of any enclosing block.
\remarks This function must not be called more than once per section.
```

<a id="sym-1813594"></a>

## FbxIO::GetFilename

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 757 · prototype

```
const char * FbxIO::GetFilename() const
```

Комментарий исходника

```
Get project file name. 
\return project file name.
```

<a id="sym-1813595"></a>

## FbxIO::GetDataDirectory

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 763 · prototype

```
FbxString FbxIO::GetDataDirectory(bool pAutoCreate=true)
```

Комментарий исходника

```
Get project data directory name. 
\param pAutoCreate
\return project data directory name.
```

<a id="sym-1813596"></a>

## FbxIO::GetMediaDirectory

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 773 · prototype

```
FbxString FbxIO::GetMediaDirectory(bool pCreate=false,const char * pUserDefinedFolder=NULL)
```

Комментарий исходника

```
Get the current embedded folder used by this object.  
\param pCreate  Whether create the media or not if no such folder is found
\param pUserDefinedFolder   User define working folder
\return the current embedded folder used by this object.
\remarks If ProjectCreateEmbeddedFolder has never been called this will
 return an empty string, unless we're explicitly asked to
 create it.
```

<a id="sym-1813597"></a>

## FbxIO::GetContainerTemplateDirectory

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 780 · prototype

```
FbxString FbxIO::GetContainerTemplateDirectory(const char * pTemplateName,bool pCreate)
```

Комментарий исходника

```
Get the full path of the directory to extract the template file. 
\param pTemplateName
\param pCreate
\return the full path of the directory to extract the template file.
```

<a id="sym-1813598"></a>

## FbxIO::GetRelativePath

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 786 · prototype

```
char * FbxIO::GetRelativePath(const char * pPath)
```

Комментарий исходника

```
Get the path relative to project directory. 
\param pPath
\return the path relative to project directory.
```

<a id="sym-1813599"></a>

## FbxIO::GetRelativeFilePath

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 792 · prototype

```
char * FbxIO::GetRelativeFilePath(const char * pFilePath)
```

Комментарий исходника

```
Get the file path relative to project directory. 
\param pFilePath
\return the file path relative to project directory.
```

<a id="sym-1813600"></a>

## FbxIO::GetFullPath

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 798 · prototype

```
char * FbxIO::GetFullPath(const char * pRelativePath)
```

Комментарий исходника

```
Get the full path of path relative to project directory. 
\param pRelativePath
\return the full path of path relative to project directory.
```

<a id="sym-1813601"></a>

## FbxIO::GetFullFilePath

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 804 · prototype

```
char * FbxIO::GetFullFilePath(const char * pRelativeFilePath)
```

Комментарий исходника

```
Get the full file path of path relative to project directory. 
\param pRelativeFilePath
\return the full file path of path relative to project directory.
```

<a id="sym-1813602"></a>

## FbxIO::GetTmpProjectName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 810 · prototype

```
char * FbxIO::GetTmpProjectName(const char * pName) const
```

Комментарий исходника

```
Get the temporary project name. 
\param pName
\return the temporary project name.
```

<a id="sym-1813603"></a>

## FbxIO::SwapFromTmpProject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 818 · prototype

```
bool FbxIO::SwapFromTmpProject(const char * pName,char * pError=NULL,int pErrorSize=0)
```

Комментарий исходника

```
Swap from temporary project. 
\param pName
\param pError
\param pErrorSize 
\return \c true on success, \c false otherwise.
```

<a id="sym-1813604"></a>

## FbxIO::FieldReadResetPosition

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 830 · prototype

```
void FbxIO::FieldReadResetPosition()
```

Комментарий исходника

```
Reset the field read position.
```

<a id="sym-1813605"></a>

## FbxIO::FieldGetCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 835 · prototype

```
int FbxIO::FieldGetCount() const
```

Комментарий исходника

```
Get the number of fields. 
\return the number of fields.
```

<a id="sym-1813606"></a>

## FbxIO::FieldGetName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 841 · prototype

```
const char * FbxIO::FieldGetName(int pFieldIndex) const
```

Комментарий исходника

```
Get the name of field indexed pFieldIndex. 
\param pFieldIndex
\return the name of field indexed pFieldIndex.
```

<a id="sym-1813607"></a>

## FbxIO::FieldGetInstanceCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 847 · prototype

```
int FbxIO::FieldGetInstanceCount(const char * pFieldName) const
```

Комментарий исходника

```
Get number of instance field pFieldName has. 
\param pFieldName
\return the number of instance field pFieldName has.
```

<a id="sym-1813608"></a>

## FbxIO::FieldReadBegin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 854 · prototype

```
bool FbxIO::FieldReadBegin(int pFieldIndex,int pInstance)
```

Комментарий исходника

```
Start to read field instance referred by field indexed pFieldIndex, instance indexed pInstance. 
\param pFieldIndex
\param pInstance
\return \c true on success, \c false otherwise.
```

<a id="sym-1813609"></a>

## FbxIO::FieldReadBegin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 860 · prototype

```
bool FbxIO::FieldReadBegin(const char * pFieldName)
```

Комментарий исходника

```
Start to read field pFieldName. 
\param pFieldName
\return \c true on success, \c false otherwise.
```

<a id="sym-1813610"></a>

## FbxIO::FieldReadBegin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 867 · prototype

```
bool FbxIO::FieldReadBegin(const char * pFieldName,int pInstance)
```

Комментарий исходника

```
Start to read field instance referred field pFieldName, instance indexed pInstance. 
\param pFieldName
\param pInstance
\return \c true on success, \c false otherwise.
```

<a id="sym-1813611"></a>

## FbxIO::FieldReadEnd

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 870 · prototype

```
void FbxIO::FieldReadEnd()
```

Комментарий исходника

```
! Stop to read the current field.
```

<a id="sym-1813612"></a>

## FbxIO::FieldReadIsBlock

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 873 · prototype

```
bool FbxIO::FieldReadIsBlock()
```

Комментарий исходника

```
! Return if current field is a block.
```

<a id="sym-1813613"></a>

## FbxIO::FieldReadBlockBegin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 876 · prototype

```
bool FbxIO::FieldReadBlockBegin()
```

Комментарий исходника

```
! Start to read a field block.
```

<a id="sym-1813614"></a>

## FbxIO::FieldReadBlockEnd

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 879 · prototype

```
void FbxIO::FieldReadBlockEnd()
```

Комментарий исходника

```
! Stop to read a field block.
```

<a id="sym-1813615"></a>

## FbxIO::FieldReadGetCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 882 · prototype

```
int FbxIO::FieldReadGetCount() const
```

Комментарий исходника

```
! Return the number of read field.
```

<a id="sym-1813616"></a>

## FbxIO::FieldReadGetRemain

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 885 · prototype

```
int FbxIO::FieldReadGetRemain() const
```

Комментарий исходника

```
! Return the number of field remaining to be read.
```

<a id="sym-1813617"></a>

## FbxIO::FieldReadGetType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 888 · prototype

```
char FbxIO::FieldReadGetType() const
```

Комментарий исходника

```
! Return current field value type.
```

<a id="sym-1813618"></a>

## FbxIO::FieldReadCH

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 891 · prototype

```
char FbxIO::FieldReadCH()
```

Комментарий исходника

```
! Return current field value as a char.
```

<a id="sym-1813619"></a>

## FbxIO::FieldReadCH

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 897 · prototype

```
char FbxIO::FieldReadCH(const char * pFieldName,char pDefault=0)
```

Комментарий исходника

```
Return field pFieldName's value as a char. 
\param pFieldName
\param pDefault
```

<a id="sym-1813620"></a>

## FbxIO::FieldReadC

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 900 · prototype

```
const char * FbxIO::FieldReadC()
```

Комментарий исходника

```
! Return current field value as a char pointer.
```

<a id="sym-1813621"></a>

## FbxIO::FieldReadC

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 906 · prototype

```
const char * FbxIO::FieldReadC(const char * pFieldName,const char * pDefault="")
```

Комментарий исходника

```
Return field pFieldName's value as a char pointer. 
\param pFieldName
\param pDefault
```

<a id="sym-1813622"></a>

## FbxIO::FieldReadS

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 909 · prototype

```
const char * FbxIO::FieldReadS()
```

Комментарий исходника

```
! Return current field value as a string (a char pointer).
```

<a id="sym-1813623"></a>

## FbxIO::FieldReadS

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 915 · prototype

```
const char * FbxIO::FieldReadS(const char * pFieldName,const char * pDefault="")
```

Комментарий исходника

```
Return field pFieldName's value as a char pointer. 
\param pFieldName
\param pDefault
```

<a id="sym-1813624"></a>

## FbxIO::FieldReadB

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 918 · prototype

```
bool FbxIO::FieldReadB()
```

Комментарий исходника

```
! Return current field value as an bool.
```

<a id="sym-1813625"></a>

## FbxIO::FieldReadB

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 924 · prototype

```
bool FbxIO::FieldReadB(const char * pFieldName,bool pDefault=false)
```

Комментарий исходника

```
Return field pFieldName's value as an integer. 
\param pFieldName
\param pDefault
```

<a id="sym-1813626"></a>

## FbxIO::FieldReadI

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 927 · prototype

```
int FbxIO::FieldReadI()
```

Комментарий исходника

```
! Return current field value as an integer.
```

<a id="sym-1813627"></a>

## FbxIO::FieldReadI

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 932 · prototype

```
int FbxIO::FieldReadI(const char * pFieldName,int pDefault=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813628"></a>

## FbxIO::FieldReadLL

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 935 · prototype

```
FbxLongLong FbxIO::FieldReadLL()
```

Комментарий исходника

```
! Return current field value as an integer.
```

<a id="sym-1813629"></a>

## FbxIO::FieldReadLL

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 941 · prototype

```
FbxLongLong FbxIO::FieldReadLL(const char * pFieldName,FbxLongLong pDefault=0)
```

Комментарий исходника

```
Return field pFieldName's value as an integer. 
\param pFieldName
\param pDefault
```

<a id="sym-1813630"></a>

## FbxIO::FieldReadF

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 944 · prototype

```
float FbxIO::FieldReadF()
```

Комментарий исходника

```
! Return current field value as a float.
```

<a id="sym-1813631"></a>

## FbxIO::FieldReadF

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 950 · prototype

```
float FbxIO::FieldReadF(const char * pFieldName,float pDefault=0)
```

Комментарий исходника

```
Return field pFieldName's value as a float. 
\param pFieldName
\param pDefault
```

<a id="sym-1813632"></a>

## FbxIO::FieldReadD

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 953 · prototype

```
double FbxIO::FieldReadD()
```

Комментарий исходника

```
! Return current field value as a double.
```

<a id="sym-1813633"></a>

## FbxIO::FieldReadD

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 959 · prototype

```
double FbxIO::FieldReadD(const char * pFieldName,double pDefault=0)
```

Комментарий исходника

```
Return field pFieldName's value as a double. 
\param pFieldName
\param pDefault
```

<a id="sym-1813634"></a>

## FbxIO::FieldReadT

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 964 · prototype

```
FbxTime FbxIO::FieldReadT(const char * pFieldName)
```

Комментарий исходника

```
Return field pFieldName's value as a time value. 
\param pFieldName
```

<a id="sym-1813635"></a>

## FbxIO::FieldReadT

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 967 · prototype

```
FbxTime FbxIO::FieldReadT()
```

Комментарий исходника

```
! Return field pFieldName's value as a time value.
```

<a id="sym-1813636"></a>

## FbxIO::FieldReadTS

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 972 · prototype

```
FbxTimeSpan FbxIO::FieldReadTS(const char * pFieldName)
```

Комментарий исходника

```
Return field pFieldName's value as a timespan value. 
\param pFieldName
```

<a id="sym-1813637"></a>

## FbxIO::FieldReadTS

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 975 · prototype

```
FbxTimeSpan FbxIO::FieldReadTS()
```

Комментарий исходника

```
! Return field pFieldName's value as a timespan value.
```

<a id="sym-1813638"></a>

## FbxIO::FieldReadFn

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 981 · prototype

```
void FbxIO::FieldReadFn(float * pValue,FbxUInt pn)
```

Комментарий исходника

```
Return current field value as a n floats array. 
\param pValue
\param pn
```

<a id="sym-1813639"></a>

## FbxIO::FieldRead3F

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 986 · prototype

```
void FbxIO::FieldRead3F(float * pValue)
```

Комментарий исходника

```
Return current field value as a 3 floats array. 
\param pValue
```

<a id="sym-1813640"></a>

## FbxIO::FieldRead4F

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 991 · prototype

```
void FbxIO::FieldRead4F(float * pValue)
```

Комментарий исходника

```
Return current field value as a 4 floats array. 
\param pValue
```

<a id="sym-1813641"></a>

## FbxIO::FieldReadFn

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 999 · prototype

```
void FbxIO::FieldReadFn(const char * pFieldName,float * pValue,const float * pDefault,FbxUInt pn)
```

Комментарий исходника

```
Return field pFieldName's value as n floats array. 
\param pFieldName
\param pValue
\param pDefault
\param pn
```

<a id="sym-1813642"></a>

## FbxIO::FieldRead3F

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1006 · prototype

```
void FbxIO::FieldRead3F(const char * pFieldName,float * pValue,const float * pDefault=NULL)
```

Комментарий исходника

```
Return field pFieldName's value as 4 floats array. 
\param pFieldName
\param pValue
\param pDefault
```

<a id="sym-1813643"></a>

## FbxIO::FieldRead4F

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1013 · prototype

```
void FbxIO::FieldRead4F(const char * pFieldName,float * pValue,const float * pDefault=NULL)
```

Комментарий исходника

```
Return field pFieldName's value as 3 floats array. 
\param pFieldName
\param pValue
\param pDefault
```

<a id="sym-1813644"></a>

## FbxIO::FieldReadDn

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1019 · prototype

```
void FbxIO::FieldReadDn(double * pValue,FbxUInt pn)
```

Комментарий исходника

```
Return current field value as a n doubles array. 
\param pValue
\param pn
```

<a id="sym-1813645"></a>

## FbxIO::FieldRead3D

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1024 · prototype

```
void FbxIO::FieldRead3D(double * pValue)
```

Комментарий исходника

```
Return current field value as a 3 doubles array. 
\param pValue
```

<a id="sym-1813646"></a>

## FbxIO::FieldRead4D

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1029 · prototype

```
void FbxIO::FieldRead4D(double * pValue)
```

Комментарий исходника

```
Return current field value as a 4 doubles array. 
\param pValue
```

<a id="sym-1813647"></a>

## FbxIO::FieldReadDn

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1037 · prototype

```
void FbxIO::FieldReadDn(const char * pFieldName,double * pValue,const double * pDefault,FbxUInt pn)
```

Комментарий исходника

```
Return field pFieldName's value as n doubles array. 
\param pFieldName
\param pValue
\param pDefault
\param pn
```

<a id="sym-1813648"></a>

## FbxIO::FieldRead3D

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1044 · prototype

```
void FbxIO::FieldRead3D(const char * pFieldName,double * pValue,const double * pDefault=NULL)
```

Комментарий исходника

```
Return field pFieldName's value as 4 doubles array. 
\param pFieldName
\param pValue
\param pDefault
```

<a id="sym-1813649"></a>

## FbxIO::FieldRead4D

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1051 · prototype

```
void FbxIO::FieldRead4D(const char * pFieldName,double * pValue,const double * pDefault=NULL)
```

Комментарий исходника

```
Return field pFieldName's value as 3 doubles array. 
\param pFieldName
\param pValue
\param pDefault
```

<a id="sym-1813650"></a>

## FbxIO::FieldReadR

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1056 · prototype

```
void * FbxIO::FieldReadR(int * pByteSize)
```

Комментарий исходника

```
Return current field value as raw data. 
\param pByteSize
```

<a id="sym-1813651"></a>

## FbxIO::FieldReadR

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1062 · prototype

```
void * FbxIO::FieldReadR(const char * pFieldName,int * pByteSize)
```

Комментарий исходника

```
Return field pFieldName's value as raw data. 
\param pFieldName
\param pByteSize
```

<a id="sym-1813652"></a>

## FbxIO::FieldReadByte

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1069 · prototype

```
FbxChar FbxIO::FieldReadByte()
```

Комментарий исходника

```
@{
! Return field pFieldName's value as byte.
```

<a id="sym-1813653"></a>

## FbxIO::FieldReadByte

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1075 · prototype

```
FbxChar FbxIO::FieldReadByte(const char * pFieldName,FbxChar pDefault=0)
```

Комментарий исходника

```
Return field pFieldName's value as a byte value. 
\param pFieldName
\param pDefault
```

<a id="sym-1813654"></a>

## FbxIO::FieldReadUByte

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1078 · prototype

```
FbxUChar FbxIO::FieldReadUByte()
```

Комментарий исходника

```
! Return field pFieldName's value as unsigned byte.
```

<a id="sym-1813655"></a>

## FbxIO::FieldReadUByte

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1084 · prototype

```
FbxUChar FbxIO::FieldReadUByte(const char * pFieldName,FbxUChar pDefault=0)
```

Комментарий исходника

```
Return field pFieldName's value as an unsigned byte value. 
\param pFieldName
\param pDefault
```

<a id="sym-1813656"></a>

## FbxIO::FieldReadShort

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1087 · prototype

```
FbxShort FbxIO::FieldReadShort()
```

Комментарий исходника

```
! Return field pFieldName's value as short.
```

<a id="sym-1813657"></a>

## FbxIO::FieldReadShort

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1093 · prototype

```
FbxShort FbxIO::FieldReadShort(const char * pFieldName,FbxShort pDefault=0)
```

Комментарий исходника

```
Return field pFieldName's value as a short value. 
\param pFieldName
\param pDefault
```

<a id="sym-1813658"></a>

## FbxIO::FieldReadUShort

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1096 · prototype

```
FbxUShort FbxIO::FieldReadUShort()
```

Комментарий исходника

```
! Return field pFieldName's value as unsigned short.
```

<a id="sym-1813659"></a>

## FbxIO::FieldReadUShort

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1102 · prototype

```
FbxUShort FbxIO::FieldReadUShort(const char * pFieldName,FbxUShort pDefault=0)
```

Комментарий исходника

```
Return field pFieldName's value as an unsigned short value. 
\param pFieldName
\param pDefault
```

<a id="sym-1813660"></a>

## FbxIO::FieldReadUI

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1105 · prototype

```
unsigned int FbxIO::FieldReadUI()
```

Комментарий исходника

```
! Return field pFieldName's value as unsigned integer.
```

<a id="sym-1813661"></a>

## FbxIO::FieldReadUI

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1111 · prototype

```
unsigned int FbxIO::FieldReadUI(const char * pFieldName,unsigned int pDefault=0)
```

Комментарий исходника

```
Return field pFieldName's value as an unsigned int as a value. 
\param pFieldName
\param pDefault
```

<a id="sym-1813662"></a>

## FbxIO::FieldReadULL

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1114 · prototype

```
FbxULongLong FbxIO::FieldReadULL()
```

Комментарий исходника

```
! Return field pFieldName's value as 64 bit unsigned integer.
```

<a id="sym-1813663"></a>

## FbxIO::FieldReadULL

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1120 · prototype

```
FbxULongLong FbxIO::FieldReadULL(const char * pFieldName,FbxULongLong pDefault=0)
```

Комментарий исходника

```
Return field pFieldName's value as an 64 bit unsigned int as a value. 
\param pFieldName
\param pDefault
```

<a id="sym-1813664"></a>

## FbxIO::FieldReadArraySBytes

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1125 · prototype

```
const FbxChar * FbxIO::FieldReadArraySBytes(int & pCount)
```

Комментарий исходника

```
Read the whole array and return the pointer to it.
\param pCount Nb of items in the array.
```

<a id="sym-1813665"></a>

## FbxIO::FieldReadArrayShort

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1129 · prototype

```
const FbxShort * FbxIO::FieldReadArrayShort(int & pCount)
```

Комментарий исходника

```
Read the whole array and return the pointer to it.
\param pCount Nb of items in the array.
```

<a id="sym-1813666"></a>

## FbxIO::FieldReadArrayUShort

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1133 · prototype

```
const FbxUShort * FbxIO::FieldReadArrayUShort(int & pCount)
```

Комментарий исходника

```
Read the whole array and return the pointer to it.
\param pCount Nb of items in the array.
```

<a id="sym-1813667"></a>

## FbxIO::FieldReadArrayUI

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1137 · prototype

```
const unsigned int * FbxIO::FieldReadArrayUI(int & pCount)
```

Комментарий исходника

```
Read the whole array and return the pointer to it.
\param pCount Nb of items in the array.
```

<a id="sym-1813668"></a>

## FbxIO::FieldReadArrayULL

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1141 · prototype

```
const FbxULongLong * FbxIO::FieldReadArrayULL(int & pCount)
```

Комментарий исходника

```
Read the whole array and return the pointer to it.
\param pCount Nb of items in the array.
```

<a id="sym-1813669"></a>

## FbxIO::FieldReadArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1146 · prototype

```
const FbxChar * FbxIO::FieldReadArray(int & pCount,const FbxChar *)
```

Комментарий исходника

```
Read the whole array and return the pointer to it.
\param pCount Nb of items in the array.
```

<a id="sym-1813670"></a>

## FbxIO::FieldReadArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1153 · prototype

```
const FbxShort * FbxIO::FieldReadArray(int & pCount,const FbxShort *)
```

Комментарий исходника

```
Read the whole array and return the pointer to it.
\param pCount Nb of items in the array.
```

<a id="sym-1813671"></a>

## FbxIO::FieldReadArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1157 · prototype

```
const FbxUShort * FbxIO::FieldReadArray(int & pCount,const FbxUShort *)
```

Комментарий исходника

```
Read the whole array and return the pointer to it.
\param pCount Nb of items in the array.
```

<a id="sym-1813672"></a>

## FbxIO::FieldReadArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1161 · prototype

```
const unsigned int * FbxIO::FieldReadArray(int & pCount,const unsigned int *)
```

Комментарий исходника

```
Read the whole array and return the pointer to it.
\param pCount Nb of items in the array.
```

<a id="sym-1813673"></a>

## FbxIO::FieldReadArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1165 · prototype

```
const FbxULongLong * FbxIO::FieldReadArray(int & pCount,const FbxULongLong *)
```

Комментарий исходника

```
Read the whole array and return the pointer to it.
\param pCount Nb of items in the array.
```

<a id="sym-1813674"></a>

## FbxIO::FieldReadEmbeddedFile

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1179 · prototype

```
bool FbxIO::FieldReadEmbeddedFile(FbxString & pFileName,FbxString & pRelativeFileName,const char * pEmbeddedMediaDirectory="",bool * pIsFileCreated=NULL,FbxClassId pExpectedTypeHint=FbxClassId ())
```

Комментарий исходника

```
Read field and copy it into a file.
\param pFileName Embedded file full path+name.
\param pRelativeFileName Relative path+name of the embedded file.
\param pEmbeddedMediaDirectory Directory of the embedded media.
\param pIsFileCreated Status of the extraction of the embedded data. Set to \c true if the embedded media is correctly extracted in the media directory.
\param pExpectedTypeHint Hint that specify the container type of the processed data (for example, the container of a bitmap is an FbxVideo object).
\return \c false if operation failed.
\remarks \c pExpectedTypeHint is only provided for the callback (when set) and can be used as a guess of what the buffer pointer is holding.
\remarks This function is not related to flag mEmbedded.
\see  FbxEmbeddedFileCallback
```

<a id="sym-1813675"></a>

## FbxIO::FieldReadArrayD

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1186 · prototype

```
const double * FbxIO::FieldReadArrayD(int & pCount)
```

Комментарий исходника

```
Read the whole array and return the pointer to it.
\param pCount Nb of items in the array.
```

<a id="sym-1813676"></a>

## FbxIO::FieldReadArrayF

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1190 · prototype

```
const float * FbxIO::FieldReadArrayF(int & pCount)
```

Комментарий исходника

```
Read the whole array and return the pointer to it.
\param pCount Nb of items in the array.
```

<a id="sym-1813677"></a>

## FbxIO::FieldReadArrayI

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1194 · prototype

```
const int * FbxIO::FieldReadArrayI(int & pCount)
```

Комментарий исходника

```
Read the whole array and return the pointer to it.
\param pCount Nb of items in the array.
```

<a id="sym-1813678"></a>

## FbxIO::FieldReadArrayLL

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1198 · prototype

```
const FbxLongLong * FbxIO::FieldReadArrayLL(int & pCount)
```

Комментарий исходника

```
Read the whole array and return the pointer to it.
\param pCount Nb of items in the array.
```

<a id="sym-1813679"></a>

## FbxIO::FieldReadArrayB

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1202 · prototype

```
const bool * FbxIO::FieldReadArrayB(int & pCount)
```

Комментарий исходника

```
Read the whole array and return the pointer to it.
\param pCount Nb of items in the array.
```

<a id="sym-1813680"></a>

## FbxIO::FieldReadArrayBytes

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1206 · prototype

```
const FbxUChar * FbxIO::FieldReadArrayBytes(int & pCount)
```

Комментарий исходника

```
Read the whole array and return the pointer to it.
\param pCount Nb of items in the array.
```

<a id="sym-1813681"></a>

## FbxIO::FieldReadArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1211 · prototype

```
const int * FbxIO::FieldReadArray(int & pCount,const int *)
```

Комментарий исходника

```
Read the whole array and return the pointer to it.
\param pCount Nb of items in the array.
```

<a id="sym-1813682"></a>

## FbxIO::FieldReadArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1215 · prototype

```
const float * FbxIO::FieldReadArray(int & pCount,const float *)
```

Комментарий исходника

```
Read the whole array and return the pointer to it.
\param pCount Nb of items in the array.
```

<a id="sym-1813683"></a>

## FbxIO::FieldReadArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1219 · prototype

```
const double * FbxIO::FieldReadArray(int & pCount,const double *)
```

Комментарий исходника

```
Read the whole array and return the pointer to it.
\param pCount Nb of items in the array.
```

<a id="sym-1813684"></a>

## FbxIO::FieldReadArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1223 · prototype

```
const FbxLongLong * FbxIO::FieldReadArray(int & pCount,const FbxLongLong *)
```

Комментарий исходника

```
Read the whole array and return the pointer to it.
\param pCount Nb of items in the array.
```

<a id="sym-1813685"></a>

## FbxIO::FieldReadArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1227 · prototype

```
const bool * FbxIO::FieldReadArray(int & pCount,const bool *)
```

Комментарий исходника

```
Read the whole array and return the pointer to it.
\param pCount Nb of items in the array.
```

<a id="sym-1813686"></a>

## FbxIO::FieldReadArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1231 · prototype

```
const FbxUChar * FbxIO::FieldReadArray(int & pCount,const FbxUChar *)
```

Комментарий исходника

```
Read the whole array and return the pointer to it.
\param pCount Nb of items in the array.
```

<a id="sym-1813687"></a>

## FbxIO::FieldWriteBegin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1244 · prototype

```
void FbxIO::FieldWriteBegin(const char * pFieldName)
```

Комментарий исходника

```
Start to write a field called pFieldName. 
\param pFieldName
```

<a id="sym-1813688"></a>

## FbxIO::FieldWriteEnd

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1247 · prototype

```
void FbxIO::FieldWriteEnd()
```

Комментарий исходника

```
! Stop to write the current field.
```

<a id="sym-1813689"></a>

## FbxIO::FieldWriteBlockBegin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1250 · prototype

```
void FbxIO::FieldWriteBlockBegin()
```

Комментарий исходника

```
! Start to write a field block.
```

<a id="sym-1813690"></a>

## FbxIO::FieldWriteObjectBegin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1257 · prototype

```
void FbxIO::FieldWriteObjectBegin(const char * pObjectType,const char * pName,const char * pSubType=NULL)
```

Комментарий исходника

```
Start to write an object reference field. 
\param pObjectType
\param pName
\param pSubType
```

<a id="sym-1813691"></a>

## FbxIO::FieldWriteObjectEnd

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1260 · prototype

```
void FbxIO::FieldWriteObjectEnd()
```

Комментарий исходника

```
! Stop to write an object reference field.
```

<a id="sym-1813692"></a>

## FbxIO::FieldWriteBlockBegin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1266 · prototype

```
void FbxIO::FieldWriteBlockBegin(const char * pFileName)
```

Комментарий исходника

```
Start to write a field block in file pFileName. 
\param pFileName
\remarks This function is disabled but kept accessible for the FBX SDK.
```

<a id="sym-1813693"></a>

## FbxIO::FieldWriteBlockEnd

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1269 · prototype

```
void FbxIO::FieldWriteBlockEnd()
```

Комментарий исходника

```
! Stop to write a block of field.
```

<a id="sym-1813694"></a>

## FbxIO::FieldWriteCH

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1274 · prototype

```
void FbxIO::FieldWriteCH(char pValue)
```

Комментарий исходника

```
Write field value as a char. 
\param pValue
```

<a id="sym-1813695"></a>

## FbxIO::FieldWriteCH

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1280 · prototype

```
void FbxIO::FieldWriteCH(const char * pFieldName,char pValue)
```

Комментарий исходника

```
Write field pFieldName field with a char as a value. 
\param pFieldName
\param pValue
```

<a id="sym-1813696"></a>

## FbxIO::FieldWriteC

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1285 · prototype

```
void FbxIO::FieldWriteC(const char * pValue)
```

Комментарий исходника

```
Write field value as char pointer pValue. 
\param pValue
```

<a id="sym-1813697"></a>

## FbxIO::FieldWriteC

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1291 · prototype

```
void FbxIO::FieldWriteC(const char * pFieldName,const char * pValue)
```

Комментарий исходника

```
Write field pFieldName with a char pointer as a value. 
\param pFieldName
\param pValue
```

<a id="sym-1813698"></a>

## FbxIO::FieldWriteS

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1296 · prototype

```
void FbxIO::FieldWriteS(const char * pValue)
```

Комментарий исходника

```
Write field value as FbxString pValue. 
\param pValue
```

<a id="sym-1813699"></a>

## FbxIO::FieldWriteS

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1301 · prototype

```
void FbxIO::FieldWriteS(const FbxString & pValue)
```

Комментарий исходника

```
Write field value as FbxString pValue. 
\param pValue
```

<a id="sym-1813700"></a>

## FbxIO::FieldWriteS

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1307 · prototype

```
void FbxIO::FieldWriteS(const char * pFieldName,const char * pValue)
```

Комментарий исходника

```
Write field pFieldName field with a FbxString as a value. 
\param pFieldName
\param pValue
```

<a id="sym-1813701"></a>

## FbxIO::FieldWriteS

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1313 · prototype

```
void FbxIO::FieldWriteS(const char * pFieldName,const FbxString & pValue)
```

Комментарий исходника

```
Write field pFieldName field with a FbxString as a value. 
\param pFieldName
\param pValue
```

<a id="sym-1813702"></a>

## FbxIO::FieldWriteB

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1318 · prototype

```
void FbxIO::FieldWriteB(bool pValue)
```

Комментарий исходника

```
Write field value as bool. 
\param pValue
```

<a id="sym-1813703"></a>

## FbxIO::FieldWriteB

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1324 · prototype

```
void FbxIO::FieldWriteB(const char * pFieldName,bool pValue)
```

Комментарий исходника

```
Write field pFieldName field with a bool value. 
\param pFieldName
\param pValue
```

<a id="sym-1813704"></a>

## FbxIO::FieldWriteI

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1329 · prototype

```
void FbxIO::FieldWriteI(int pValue)
```

Комментарий исходника

```
Write field value as integer. 
\param pValue
```

<a id="sym-1813705"></a>

## FbxIO::FieldWriteI

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1335 · prototype

```
void FbxIO::FieldWriteI(const char * pFieldName,int pValue)
```

Комментарий исходника

```
Write field pFieldName field with an int as a value. 
\param pFieldName
\param pValue
```

<a id="sym-1813706"></a>

## FbxIO::FieldWriteLL

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1340 · prototype

```
void FbxIO::FieldWriteLL(FbxLongLong pValue)
```

Комментарий исходника

```
Write field value as 64 bit integer. 
\param pValue
```

<a id="sym-1813707"></a>

## FbxIO::FieldWriteLL

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1346 · prototype

```
void FbxIO::FieldWriteLL(const char * pFieldName,FbxLongLong pValue)
```

Комментарий исходника

```
Write field pFieldName field with an 64 bit int as a value.
\param pFieldName 
\param pValue
```

<a id="sym-1813708"></a>

## FbxIO::FieldWriteF

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1352 · prototype

```
void FbxIO::FieldWriteF(float pValue)
```

Комментарий исходника

```
Write field value as float.
\param pValue
\remarks Only compatible with 1) MotionBuilder 4.0 and later 2) FBX SDK 3.6.1 and later.
```

<a id="sym-1813709"></a>

## FbxIO::FieldWriteF

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1359 · prototype

```
void FbxIO::FieldWriteF(const char * pFieldName,float pValue)
```

Комментарий исходника

```
Write field pFieldName field with a float as a value.
\param pFieldName
\param pValue
\remarks Only compatible with 1) MotionBuilder 4.0 and later 2) FBX SDK 3.6.1 and later.
```

<a id="sym-1813710"></a>

## FbxIO::FieldWriteD

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1364 · prototype

```
void FbxIO::FieldWriteD(double pValue)
```

Комментарий исходника

```
Write field value as double. 
\param pValue
```

<a id="sym-1813711"></a>

## FbxIO::FieldWriteD

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1370 · prototype

```
void FbxIO::FieldWriteD(const char * pFieldName,double pValue)
```

Комментарий исходника

```
Write field pFieldName field with a double as a value. 
\param pFieldName
\param pValue
```

<a id="sym-1813712"></a>

## FbxIO::FieldWriteT

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1375 · prototype

```
void FbxIO::FieldWriteT(FbxTime pTime)
```

Комментарий исходника

```
Write field value as time value. 
\param pTime
```

<a id="sym-1813713"></a>

## FbxIO::FieldWriteT

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1381 · prototype

```
void FbxIO::FieldWriteT(const char * pFieldName,FbxTime pValue)
```

Комментарий исходника

```
Write field pFieldName field with a time as a value. 
\param pFieldName
\param pValue
```

<a id="sym-1813714"></a>

## FbxIO::FieldWriteTS

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1386 · prototype

```
void FbxIO::FieldWriteTS(FbxTimeSpan pTimeSpan)
```

Комментарий исходника

```
Write field value as timespan value. 
\param pTimeSpan
```

<a id="sym-1813715"></a>

## FbxIO::FieldWriteTS

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1392 · prototype

```
void FbxIO::FieldWriteTS(const char * pFieldName,FbxTimeSpan pValue)
```

Комментарий исходника

```
Write field pFieldName field with a timespan as a value. 
\param pFieldName
\param pValue
```

<a id="sym-1813716"></a>

## FbxIO::FieldWriteFn

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1398 · prototype

```
void FbxIO::FieldWriteFn(const float * pValue,FbxUInt pn)
```

Комментарий исходника

```
Write field value as an array of n floats (nF vector). 
\param pValue
\param pn
```

<a id="sym-1813717"></a>

## FbxIO::FieldWriteFn

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1405 · prototype

```
void FbxIO::FieldWriteFn(const char * pFieldName,const float * pValue,FbxUInt pn)
```

Комментарий исходника

```
Write field pFieldName field with a array of n floats as a value. 
\param pFieldName
\param pValue
\param pn
```

<a id="sym-1813718"></a>

## FbxIO::FieldWrite3F

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1410 · prototype

```
void FbxIO::FieldWrite3F(const float * pValue)
```

Комментарий исходника

```
Write field value as an array of 3 floats (3F vector). 
\param pValue
```

<a id="sym-1813719"></a>

## FbxIO::FieldWrite3F

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1416 · prototype

```
void FbxIO::FieldWrite3F(const char * pFieldName,const float * pValue)
```

Комментарий исходника

```
Write field pFieldName field with a array of 3 floats as a value. 
\param pFieldName
\param pValue
```

<a id="sym-1813720"></a>

## FbxIO::FieldWrite4F

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1421 · prototype

```
void FbxIO::FieldWrite4F(const float * pValue)
```

Комментарий исходника

```
Write field value as an array of 4 floats (4F vector). 
\param pValue
```

<a id="sym-1813721"></a>

## FbxIO::FieldWrite4F

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1427 · prototype

```
void FbxIO::FieldWrite4F(const char * pFieldName,const float * pValue)
```

Комментарий исходника

```
Write field pFieldName field with a array of 4 floats as a value. 
\param pFieldName
\param pValue
```

<a id="sym-1813722"></a>

## FbxIO::FieldWriteDn

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1433 · prototype

```
void FbxIO::FieldWriteDn(const double * pValue,FbxUInt pn)
```

Комментарий исходника

```
Write field value as an array of n doubles (nD vector). 
\param pValue
\param pn
```

<a id="sym-1813723"></a>

## FbxIO::FieldWriteDn

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1440 · prototype

```
void FbxIO::FieldWriteDn(const char * pFieldName,const double * pValue,FbxUInt pn)
```

Комментарий исходника

```
Write field pFieldName field with a array of n doubles as a value. 
\param pFieldName
\param pValue
\param pn
```

<a id="sym-1813724"></a>

## FbxIO::FieldWrite3D

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1445 · prototype

```
void FbxIO::FieldWrite3D(const double * pValue)
```

Комментарий исходника

```
Write field value as an array of 3 doubles (3D vector). 
\param pValue
```

<a id="sym-1813725"></a>

## FbxIO::FieldWrite3D

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1451 · prototype

```
void FbxIO::FieldWrite3D(const char * pFieldName,const double * pValue)
```

Комментарий исходника

```
Write field pFieldName field with a array of 3 doubles as a value. 
\param pFieldName
\param pValue
```

<a id="sym-1813726"></a>

## FbxIO::FieldWrite4D

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1456 · prototype

```
void FbxIO::FieldWrite4D(const double * pValue)
```

Комментарий исходника

```
Write field value as an array of 4 doubles (4D vector). 
\param pValue
```

<a id="sym-1813727"></a>

## FbxIO::FieldWrite4D

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1462 · prototype

```
void FbxIO::FieldWrite4D(const char * pFieldName,const double * pValue)
```

Комментарий исходника

```
Write field pFieldName field with a array of 4 doubles as a value. 
\param pFieldName
\param pValue
```

<a id="sym-1813728"></a>

## FbxIO::FieldWriteArrayD

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1475 · prototype

```
void FbxIO::FieldWriteArrayD(int n,const double * pValue,int pSize=1,int pStride=0)
```

Комментарий исходника

```
Write array to file.
\param n Nb of items in the array.
\param pValue Pointer to the data.
\param pSize Size of each item in the array.
\param pStride Array stride.
```

<a id="sym-1813729"></a>

## FbxIO::FieldWriteArrayF

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1482 · prototype

```
void FbxIO::FieldWriteArrayF(int n,const float * pValue,int pSize=1,int pStride=0)
```

Комментарий исходника

```
Write array to file.
\param n Nb of items in the array.
\param pValue Pointer to the data.
\param pSize Size of each item in the array.
\param pStride Array stride.
```

<a id="sym-1813730"></a>

## FbxIO::FieldWriteArrayI

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1489 · prototype

```
void FbxIO::FieldWriteArrayI(int n,const int * pValue,int pSize=1,int pStride=0)
```

Комментарий исходника

```
Write array to file.
\param n Nb of items in the array.
\param pValue Pointer to the data.
\param pSize Size of each item in the array.
\param pStride Array stride.
```

<a id="sym-1813731"></a>

## FbxIO::FieldWriteArrayLL

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1496 · prototype

```
void FbxIO::FieldWriteArrayLL(int n,const FbxLongLong * pValue,int pSize=1,int pStride=0)
```

Комментарий исходника

```
Write array to file.
\param n Nb of items in the array.
\param pValue Pointer to the data.
\param pSize Size of each item in the array.
\param pStride Array stride.
```

<a id="sym-1813732"></a>

## FbxIO::FieldWriteArrayB

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1503 · prototype

```
void FbxIO::FieldWriteArrayB(int n,const bool * pValue,int pSize=1,int pStride=0)
```

Комментарий исходника

```
Write array to file.
\param n Nb of items in the array.
\param pValue Pointer to the data.
\param pSize Size of each item in the array.
\param pStride Array stride.
```

<a id="sym-1813733"></a>

## FbxIO::FieldWriteArrayBytes

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1510 · prototype

```
void FbxIO::FieldWriteArrayBytes(int n,const FbxUChar * pValue,int pSize=1,int pStride=0)
```

Комментарий исходника

```
Write array to file.
\param n Nb of items in the array.
\param pValue Pointer to the data.
\param pSize Size of each item in the array.
\param pStride Array stride.
```

<a id="sym-1813734"></a>

## FbxIO::FieldWriteR

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1516 · prototype

```
void FbxIO::FieldWriteR(const void * pRawData,int pByteSize)
```

Комментарий исходника

```
Write field value as a raw data. 
\param pRawData
\param pByteSize
```

<a id="sym-1813735"></a>

## FbxIO::FieldWriteR

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1523 · prototype

```
void FbxIO::FieldWriteR(const char * pFieldName,const void * pRawData,int pByteSize)
```

Комментарий исходника

```
Write field pFieldName field with raw data as a value. 
\param pFieldName
\param pRawData
\param pByteSize
```

<a id="sym-1813736"></a>

## FbxIO::FieldWriteByte

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1533 · prototype

```
void FbxIO::FieldWriteByte(FbxChar pValue)
```

Комментарий исходника

```
Write field value as byte. 
\param pValue
```

<a id="sym-1813737"></a>

## FbxIO::FieldWriteByte

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1539 · prototype

```
void FbxIO::FieldWriteByte(const char * pFieldName,FbxChar pValue)
```

Комментарий исходника

```
Write field pFieldName field with a byte value. 
\param pFieldName
\param pValue
```

<a id="sym-1813738"></a>

## FbxIO::FieldWriteUByte

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1544 · prototype

```
void FbxIO::FieldWriteUByte(FbxUChar pValue)
```

Комментарий исходника

```
Write field value as unsigned byte. 
\param pValue
```

<a id="sym-1813739"></a>

## FbxIO::FieldWriteUByte

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1550 · prototype

```
void FbxIO::FieldWriteUByte(const char * pFieldName,FbxUChar pValue)
```

Комментарий исходника

```
Write field pFieldName field with an unsigned byte value. 
\param pFieldName
\param pValue
```

<a id="sym-1813740"></a>

## FbxIO::FieldWriteShort

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1555 · prototype

```
void FbxIO::FieldWriteShort(FbxShort pValue)
```

Комментарий исходника

```
Write field value as short. 
\param pValue
```

<a id="sym-1813741"></a>

## FbxIO::FieldWriteShort

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1561 · prototype

```
void FbxIO::FieldWriteShort(const char * pFieldName,FbxShort pValue)
```

Комментарий исходника

```
Write field pFieldName field with a short value. 
\param pFieldName
\param pValue
```

<a id="sym-1813742"></a>

## FbxIO::FieldWriteUShort

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1566 · prototype

```
void FbxIO::FieldWriteUShort(FbxUShort pValue)
```

Комментарий исходника

```
Write field value as unsigned short. 
\param pValue
```

<a id="sym-1813743"></a>

## FbxIO::FieldWriteUShort

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1572 · prototype

```
void FbxIO::FieldWriteUShort(const char * pFieldName,FbxUShort pValue)
```

Комментарий исходника

```
Write field pFieldName field with an unsigned short value. 
\param pFieldName
\param pValue
```

<a id="sym-1813744"></a>

## FbxIO::FieldWriteUI

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1577 · prototype

```
void FbxIO::FieldWriteUI(unsigned int pValue)
```

Комментарий исходника

```
Write field value as an unsigned integer. 
\param pValue
```

<a id="sym-1813745"></a>

## FbxIO::FieldWriteUI

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1583 · prototype

```
void FbxIO::FieldWriteUI(const char * pFieldName,unsigned int pValue)
```

Комментарий исходника

```
Write field pFieldName field with an unsigned int as a value. 
\param pFieldName
\param pValue
```

<a id="sym-1813746"></a>

## FbxIO::FieldWriteULL

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1588 · prototype

```
void FbxIO::FieldWriteULL(FbxULongLong pValue)
```

Комментарий исходника

```
Write field value as 64 bit unsigned integer. 
\param pValue
```

<a id="sym-1813747"></a>

## FbxIO::FieldWriteULL

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1595 · prototype

```
void FbxIO::FieldWriteULL(const char * pFieldName,FbxULongLong pValue)
```

Комментарий исходника

```
Write field pFieldName field with an 64 bit unsigned int as a value. 
\param pFieldName
\param pValue
\return void
```

<a id="sym-1813748"></a>

## FbxIO::FieldWriteArraySBytes

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1603 · prototype

```
void FbxIO::FieldWriteArraySBytes(int n,const FbxChar * pValue,int pSize=1,int pStride=0)
```

Комментарий исходника

```
Write array to file.
\param n Nb of items in the array.
\param pValue Pointer to the data.
\param pSize Size of each item in the array.
\param pStride Array stride.
```

<a id="sym-1813749"></a>

## FbxIO::FieldWriteArrayShort

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1610 · prototype

```
void FbxIO::FieldWriteArrayShort(int n,const FbxShort * pValue,int pSize=1,int pStride=0)
```

Комментарий исходника

```
Write array to file.
\param n Nb of items in the array.
\param pValue Pointer to the data.
\param pSize Size of each item in the array.
\param pStride Array stride.
```

<a id="sym-1813750"></a>

## FbxIO::FieldWriteArrayUShort

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1617 · prototype

```
void FbxIO::FieldWriteArrayUShort(int n,const FbxUShort * pValue,int pSize=1,int pStride=0)
```

Комментарий исходника

```
Write array to file.
\param n Nb of items in the array.
\param pValue Pointer to the data.
\param pSize Size of each item in the array.
\param pStride Array stride.
```

<a id="sym-1813751"></a>

## FbxIO::FieldWriteArrayUI

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1624 · prototype

```
void FbxIO::FieldWriteArrayUI(int n,const unsigned int * pValue,int pSize=1,int pStride=0)
```

Комментарий исходника

```
Write array to file.
\param n Nb of items in the array.
\param pValue Pointer to the data.
\param pSize Size of each item in the array.
\param pStride Array stride.
```

<a id="sym-1813752"></a>

## FbxIO::FieldWriteArrayULL

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1631 · prototype

```
void FbxIO::FieldWriteArrayULL(int n,const FbxULongLong * pValue,int pSize=1,int pStride=0)
```

Комментарий исходника

```
Write array to file.
\param n Nb of items in the array.
\param pValue Pointer to the data.
\param pSize Size of each item in the array.
\param pStride Array stride.
```

<a id="sym-1813753"></a>

## FbxIO::GetFieldRMaxChunkSize

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1637 · prototype

```
int FbxIO::GetFieldRMaxChunkSize() const
```

Комментарий исходника

```
ASCII files may limit how big you can write your raw data, forcing you to break it down into chunks. 
\return int
```

<a id="sym-1813754"></a>

## FbxIO::FieldWriteObjectReference

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1642 · prototype

```
void FbxIO::FieldWriteObjectReference(const char * pName)
```

Комментарий исходника

```
Write object reference pName in the current field. 
\param pName
```

<a id="sym-1813755"></a>

## FbxIO::FieldWriteObjectReference

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1648 · prototype

```
void FbxIO::FieldWriteObjectReference(const char * pFieldName,const char * pName)
```

Комментарий исходника

```
Write object reference pName in field pFieldName. 
\param pFieldName
\param pName
```

<a id="sym-1813756"></a>

## FbxIO::FieldWriteEmbeddedFile

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1659 · prototype

```
bool FbxIO::FieldWriteEmbeddedFile(FbxString pFileName,FbxString pRelativeFileName,FbxClassId pTypeHint=FbxClassId ())
```

Комментарий исходника

```
Write field with file content as a value.
\param pFileName
\param pRelativeFileName
\param pTypeHint Hint that specify the container type that will receive the data (for example, the container of a bitmap is an FbxVideo object).
\return \c false if operation failed.
\remarks \c pTypeHint is only provided for the callback (when set) so it knows which container is going to receive the data
\remarks This function is not related to flag mEmbedded.
\see FbxEmbeddedFileCallback
```

<a id="sym-1813757"></a>

## FbxIO::WriteComments

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1664 · prototype

```
void FbxIO::WriteComments(const char * pFieldName)
```

Комментарий исходника

```
Write comments, only effective in ASCII mode. 
\param pFieldName
```

<a id="sym-1813758"></a>

## FbxIO::StdoutDump

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1670 · prototype

```
void FbxIO::StdoutDump()
```

Комментарий исходника

```
Dump function for debugging purpose only
```

<a id="sym-1813759"></a>

## FbxIO::SetEmbeddedFileCallback

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1675 · prototype

```
void FbxIO::SetEmbeddedFileCallback(FbxEmbeddedFileCallback * pCallbackObj)
```

Комментарий исходника

```
Set the callback object to operate on the embedded data while it is processed.
\remark The same object is called while reading or writing embedded data.
```

<a id="sym-1813760"></a>

## FbxIO::GetHaveEmbeddedFileCallback

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1680 · prototype

```
bool FbxIO::GetHaveEmbeddedFileCallback() const
```

Комментарий исходника

```
Get if an EmbeddedFileCallback has been set.
return true if a callback object has been set, false otherwise
```

<a id="sym-1813761"></a>

## FbxIO::GetHaveLoadedEmbededFile

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1689 · prototype

```
bool FbxIO::GetHaveLoadedEmbededFile() const
```

Комментарий исходника

```
Get if the embedded file is currently loaded
\return true if loaded, false otherwise
\remarks  An embedded file is a file like a JPEG image used for texture or an AVI file for video.
          When files are embedded, the size of the FBX file can be very large since other files are embedded in it.
          FBX Version 6 and lower cannot embed files when saved in ASCII.
		FBX Version 7 and over can embed files even when saved in ASCII mode.
```

<a id="sym-1813762"></a>

## FbxIO::GetMemoryFileInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1695 · prototype

```
void FbxIO::GetMemoryFileInfo(void ** pMemPtr,size_t & pSize) const
```

Комментарий исходника

```
Get the maximum byte count written
\param pMemPtr The address of the memory file
\param[out] pSize Stores the maximum byte count written
```

<a id="sym-1813763"></a>

## FbxIO::IsBeforeVersion6

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1700 · prototype

```
bool FbxIO::IsBeforeVersion6() const
```

Комментарий исходника

```
Get a internal flag to manage pre FBX version 6 data format
  Used for backwards compatibility
```

<a id="sym-1813764"></a>

## FbxIO::SetIsBeforeVersion6

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1705 · prototype

```
void FbxIO::SetIsBeforeVersion6(bool pIsBeforeVersion6)
```

Комментарий исходника

```
Set a internal flag to manage pre FBX version 6 data format
  Used for backwards compatibility
```

<a id="sym-1813765"></a>

## FbxIO::ProjectOpen

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1711 · prototype

```
bool FbxIO::ProjectOpen(FbxFile * pFile,FbxReader * pReader,bool pCheckCRC=false,bool pOpenMainSection=true,FbxIOFileHeaderInfo * pFileHeaderInfo=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813766"></a>

## FbxIO::GetStatus

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1712 · function

```
FbxStatus & FbxIO::GetStatus()
```

Границы Ctags · строки 1712–1712

```
1712 Возвращает mStatus
```

<a id="sym-1813767"></a>

## FbxIO::GetTCDefinition

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1714 · prototype

```
int FbxIO::GetTCDefinition()
```

Реализация для этой записи пока не установлена.

<a id="sym-1813768"></a>

## FbxIO::NeedTCConversion

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1715 · prototype

```
bool FbxIO::NeedTCConversion()
```

Реализация для этой записи пока не установлена.

<a id="sym-1813769"></a>

## FbxIO::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1719 · prototype

```
FbxIO & FbxIO::operator =(const FbxIO & pOther)
```

Комментарий исходника

```
to resolve warning C4512: 'class' : assignment operator could not be generated
```

<a id="sym-1813770"></a>

## FbxIO::ProjectClear

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1730 · prototype

```
void FbxIO::ProjectClear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1813771"></a>

## FbxIO::ProjectReset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1731 · prototype

```
void FbxIO::ProjectReset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1813772"></a>

## FbxIO::ProjectReadHeader

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1733 · prototype

```
bool FbxIO::ProjectReadHeader(bool pCheckASCIIHeader,bool pCheckCRC,bool pOpenMainSection,FbxIOFileHeaderInfo * pFileHeaderInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813773"></a>

## FbxIO::ProjectReadExtendedHeader

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1734 · prototype

```
bool FbxIO::ProjectReadExtendedHeader(FbxInt64 & pExtendedHeaderEnd,FbxIOFileHeaderInfo * pFileHeaderInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813774"></a>

## FbxIO::BinaryReadHeader

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1735 · prototype

```
bool FbxIO::BinaryReadHeader()
```

Реализация для этой записи пока не установлена.

<a id="sym-1813775"></a>

## FbxIO::BinaryReadSectionPosition

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1736 · prototype

```
bool FbxIO::BinaryReadSectionPosition()
```

Реализация для этой записи пока не установлена.

<a id="sym-1813776"></a>

## FbxIO::ASCIIReadHeader

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1737 · prototype

```
bool FbxIO::ASCIIReadHeader()
```

Реализация для этой записи пока не установлена.

<a id="sym-1813777"></a>

## FbxIO::ASCIIReadSectionPosition

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1738 · prototype

```
bool FbxIO::ASCIIReadSectionPosition()
```

Реализация для этой записи пока не установлена.

<a id="sym-1813778"></a>

## FbxIO::ProjectWriteHeader

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1740 · prototype

```
bool FbxIO::ProjectWriteHeader(FbxIOFileHeaderInfo * pFileHeaderInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813779"></a>

## FbxIO::ProjectWriteExtendedHeader

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1741 · prototype

```
bool FbxIO::ProjectWriteExtendedHeader(FbxIOFileHeaderInfo * pFileHeaderInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813780"></a>

## FbxIO::BinaryWriteHeader

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1742 · prototype

```
void FbxIO::BinaryWriteHeader()
```

Реализация для этой записи пока не установлена.

<a id="sym-1813781"></a>

## FbxIO::ASCIIWriteHeader

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1743 · prototype

```
void FbxIO::ASCIIWriteHeader()
```

Реализация для этой записи пока не установлена.

<a id="sym-1813782"></a>

## FbxIO::ReadEncryptionKey

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1745 · prototype

```
void FbxIO::ReadEncryptionKey(char * pEncryptionKey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813783"></a>

## FbxIO::WriteEncryptionKey

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1746 · prototype

```
void FbxIO::WriteEncryptionKey(char * pEncryptionKey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813784"></a>

## FbxIO::ProjectClearSection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1750 · prototype

```
bool FbxIO::ProjectClearSection()
```

Реализация для этой записи пока не установлена.

<a id="sym-1813785"></a>

## FbxIO::ProjectOpenSection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1751 · prototype

```
bool FbxIO::ProjectOpenSection(int pSection)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813786"></a>

## FbxIO::BinaryReadSectionHeader

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1752 · prototype

```
bool FbxIO::BinaryReadSectionHeader()
```

Реализация для этой записи пока не установлена.

<a id="sym-1813787"></a>

## FbxIO::BinaryReadSectionFooter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1753 · prototype

```
FbxInt64 FbxIO::BinaryReadSectionFooter(unsigned char * pSourceCheck)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813788"></a>

## FbxIO::BinaryReadExtensionCode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1754 · prototype

```
bool FbxIO::BinaryReadExtensionCode(FbxInt64 pFollowingSectionStart,FbxInt64 & pSectionStart,FbxUInt32 & pSectionVersion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813789"></a>

## FbxIO::BinaryReadSectionPassword

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1755 · prototype

```
void FbxIO::BinaryReadSectionPassword()
```

Реализация для этой записи пока не установлена.

<a id="sym-1813790"></a>

## FbxIO::ProjectWriteSectionHeader

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1757 · prototype

```
bool FbxIO::ProjectWriteSectionHeader()
```

Реализация для этой записи пока не установлена.

<a id="sym-1813791"></a>

## FbxIO::BinaryWriteSectionFooter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1758 · prototype

```
void FbxIO::BinaryWriteSectionFooter()
```

Реализация для этой записи пока не установлена.

<a id="sym-1813792"></a>

## FbxIO::BinaryWriteExtensionCode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1759 · prototype

```
bool FbxIO::BinaryWriteExtensionCode(FbxInt64 pSectionStart,FbxUInt32 pSectionVersion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813793"></a>

## FbxIO::GetCreationTime

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1761 · prototype

```
FbxString FbxIO::GetCreationTime() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1813794"></a>

## FbxIO::GetMangledCreationTime

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1762 · prototype

```
FbxString FbxIO::GetMangledCreationTime() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1813795"></a>

## FbxIO::SetCreationTime

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1763 · prototype

```
void FbxIO::SetCreationTime(FbxString pCreationTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813796"></a>

## FbxIO::CreateSourceCheck

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1764 · prototype

```
void FbxIO::CreateSourceCheck(unsigned char * lSourceCheck)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813797"></a>

## FbxIO::TestSourceCheck

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1765 · prototype

```
bool FbxIO::TestSourceCheck(unsigned char * pSourceCheck,unsigned char * pSourceCompany)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813798"></a>

## FbxIO::EncryptSourceCheck

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1766 · prototype

```
void FbxIO::EncryptSourceCheck(unsigned char * pSourceCheck,unsigned char * pEncryptionData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813799"></a>

## FbxIO::DecryptSourceCheck

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1767 · prototype

```
void FbxIO::DecryptSourceCheck(unsigned char * pSourceCheck,const unsigned char * pEncryptionData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813800"></a>

## FbxIO::EncryptPasswordV1

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1769 · prototype

```
void FbxIO::EncryptPasswordV1(FbxString pOriginalPassword,FbxString & pEncryptedPassword)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813801"></a>

## FbxIO::DecryptPasswordV1

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1770 · prototype

```
void FbxIO::DecryptPasswordV1(FbxString pEncryptedPassword,FbxString & pDecryptedPassword)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813802"></a>

## FbxIO::CheckValidityOfFieldName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1774 · prototype

```
void FbxIO::CheckValidityOfFieldName(const char * pFieldName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813803"></a>

## FbxIO::GetUnusedEmbeddedName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1775 · prototype

```
void FbxIO::GetUnusedEmbeddedName(const FbxString & pDirectory,const FbxString & pName,FbxString & pResult,bool pCreateSubdirectory)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813804"></a>

## FbxIO::GetDirectory

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxio.h, строка 1778 · prototype

```
FbxString FbxIO::GetDirectory(bool pAutoCreate,const char * pExtension)
```

Комментарий исходника

```
! Get project media directory name
```

<a id="sym-1813805"></a>

## CreateFBXReader

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 23 · prototype

```
FbxReader * CreateFBXReader(FbxManager & pManager,FbxImporter & pImporter,int pID,FbxStatus & pStatus)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813806"></a>

## GetInfoFBXReader

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 27 · prototype

```
void GetInfoFBXReader(int * pCount,const char ** pExtensions,const char ** pDescriptions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813807"></a>

## FbxReaderFbx5::FbxReaderFbx5

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 34 · prototype

```
FbxReaderFbx5::FbxReaderFbx5(FbxManager & pManager,FbxImporter & pImporter,int pID,FbxStatus & pStatus)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813808"></a>

## FbxReaderFbx5::~FbxReaderFbx5

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 35 · prototype

```
FbxReaderFbx5::~FbxReaderFbx5()
```

Реализация для этой записи пока не установлена.

<a id="sym-1813809"></a>

## FbxReaderFbx5::FileOpen

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 37 · prototype

```
bool FbxReaderFbx5::FileOpen(char * pFileName,bool pIgnoredArg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813810"></a>

## FbxReaderFbx5::FileOpen

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 38 · function

```
bool FbxReaderFbx5::FileOpen(char * pFileName,EFileOpenSpecialFlags pFlags)
```

Возвращает результат FbxReader::FileOpen с аргументами pFileName, pFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает FbxReader::FileOpen(pFileName, pFlags)
```

<a id="sym-1813811"></a>

## FbxReaderFbx5::FileOpen

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 39 · prototype

```
bool FbxReaderFbx5::FileOpen(char * pFileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813812"></a>

## FbxReaderFbx5::FileOpen

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 40 · prototype

```
bool FbxReaderFbx5::FileOpen(FbxFile * pFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813813"></a>

## FbxReaderFbx5::FileOpen

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 41 · prototype

```
bool FbxReaderFbx5::FileOpen(FbxStream * pStream,void * pStreamData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813814"></a>

## FbxReaderFbx5::FileClose

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 42 · prototype

```
bool FbxReaderFbx5::FileClose()
```

Реализация для этой записи пока не установлена.

<a id="sym-1813815"></a>

## FbxReaderFbx5::IsFileOpen

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 43 · prototype

```
bool FbxReaderFbx5::IsFileOpen()
```

Реализация для этой записи пока не установлена.

<a id="sym-1813816"></a>

## FbxReaderFbx5::SetEmbeddingExtractionFolder

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 45 · prototype

```
void FbxReaderFbx5::SetEmbeddingExtractionFolder(const char * pExtractFolder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813817"></a>

## FbxReaderFbx5::SetEmbeddedFileCallback

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 46 · prototype

```
void FbxReaderFbx5::SetEmbeddedFileCallback(FbxEmbeddedFileCallback * pCallback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813818"></a>

## FbxReaderFbx5::GetImportMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 55 · prototype

```
EImportMode FbxReaderFbx5::GetImportMode()
```

Реализация для этой записи пока не установлена.

<a id="sym-1813819"></a>

## FbxReaderFbx5::GetVersion

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 56 · prototype

```
void FbxReaderFbx5::GetVersion(int & pMajor,int & pMinor,int & pRevision)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813820"></a>

## FbxReaderFbx5::GetReadOptions

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 58 · prototype

```
bool FbxReaderFbx5::GetReadOptions(bool pParseFileAsNeeded=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813821"></a>

## FbxReaderFbx5::Read

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 59 · prototype

```
bool FbxReaderFbx5::Read(FbxDocument * pDocument)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813822"></a>

## FbxReaderFbx5::GetReadOptions

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 61 · prototype

```
bool FbxReaderFbx5::GetReadOptions(FbxIO * pFbx,bool pParseFileAsNeeded=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813823"></a>

## FbxReaderFbx5::Read

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 62 · prototype

```
bool FbxReaderFbx5::Read(FbxScene & pScene,FbxIO * pFbx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813824"></a>

## FbxReaderFbx5::GetSceneInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 64 · function

```
FbxDocumentInfo * FbxReaderFbx5::GetSceneInfo()
```

AST · строки 64–64

```
64 Возвращает mSceneInfo
```

<a id="sym-1813825"></a>

## FbxReaderFbx5::GetTakeInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 65 · function

```
FbxArray<FbxTakeInfo * > * FbxReaderFbx5::GetTakeInfo()
```

Применяет унарный оператор & к mTakeInfo и возвращает результат.

AST · строки 65–65

```
65 Возвращает &mTakeInfo
```

<a id="sym-1813826"></a>

## FbxReaderFbx5::SupportsStreams

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 67 · function

```
bool FbxReaderFbx5::SupportsStreams() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 67–67

```
67 Возвращает true
```

<a id="sym-1813827"></a>

## FbxReaderFbx5::ReadOptionsInMainSection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 70 · prototype

```
void FbxReaderFbx5::ReadOptionsInMainSection()
```

Реализация для этой записи пока не установлена.

<a id="sym-1813828"></a>

## FbxReaderFbx5::ReadTakeOptions

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 71 · prototype

```
void FbxReaderFbx5::ReadTakeOptions()
```

Реализация для этой записи пока не установлена.

<a id="sym-1813829"></a>

## FbxReaderFbx5::ReadOptionsInExtensionSection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 72 · prototype

```
bool FbxReaderFbx5::ReadOptionsInExtensionSection(int & pSectionIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813830"></a>

## FbxReaderFbx5::ReadOptionsInGenericSection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 73 · prototype

```
void FbxReaderFbx5::ReadOptionsInGenericSection()
```

Реализация для этой записи пока не установлена.

<a id="sym-1813831"></a>

## FbxReaderFbx5::WriteOptionsInExtensionSection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 74 · prototype

```
bool FbxReaderFbx5::WriteOptionsInExtensionSection(bool pOverwriteLastExtensionSection=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813832"></a>

## FbxReaderFbx5::WriteThumbnail

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 75 · prototype

```
bool FbxReaderFbx5::WriteThumbnail(FbxThumbnail *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813833"></a>

## FbxReaderFbx5::ReadSceneInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 76 · prototype

```
FbxDocumentInfo * FbxReaderFbx5::ReadSceneInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-1813834"></a>

## FbxReaderFbx5::ReadSceneInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 77 · prototype

```
FbxDocumentInfo * FbxReaderFbx5::ReadSceneInfo(FbxString & pType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813835"></a>

## FbxReaderFbx5::WriteSceneInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 78 · prototype

```
void FbxReaderFbx5::WriteSceneInfo(FbxDocumentInfo *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813836"></a>

## FbxReaderFbx5::SetIsBeforeVersion6WithMainSection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 79 · prototype

```
void FbxReaderFbx5::SetIsBeforeVersion6WithMainSection(bool pOpenMainSection)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813837"></a>

## FbxReaderFbx5::ReadDefinitionSection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 81 · prototype

```
bool FbxReaderFbx5::ReadDefinitionSection(FbxScene & pScene,FbxArray<Fbx5ObjectTypeInfo * > & pObjectContent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813838"></a>

## FbxReaderFbx5::ReadObjectSection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 82 · prototype

```
bool FbxReaderFbx5::ReadObjectSection(FbxScene & pScene,FbxArray<Fbx5ObjectTypeInfo * > & pObjectContent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813839"></a>

## FbxReaderFbx5::ReadObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 83 · prototype

```
bool FbxReaderFbx5::ReadObject(FbxScene & pScene,FbxString & pObjectType,FbxString & pObjectSubType,FbxString & pObjectName,FbxString & pObjectUniqueId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813840"></a>

## FbxReaderFbx5::ReadNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 84 · prototype

```
bool FbxReaderFbx5::ReadNode()
```

Реализация для этой записи пока не установлена.

<a id="sym-1813841"></a>

## FbxReaderFbx5::ReadAnimation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 86 · prototype

```
bool FbxReaderFbx5::ReadAnimation(FbxScene & pScene)
```

Комментарий исходника

```
bool ReadGenericNode(FbxScene& pScene);
```

<a id="sym-1813842"></a>

## FbxReaderFbx5::ReadTakeAnimation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 87 · prototype

```
bool FbxReaderFbx5::ReadTakeAnimation(FbxScene & pScene,FbxTakeInfo * pTakeInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813843"></a>

## FbxReaderFbx5::ReadThumbnail

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 88 · prototype

```
FbxThumbnail * FbxReaderFbx5::ReadThumbnail()
```

Реализация для этой записи пока не установлена.

<a id="sym-1813844"></a>

## FbxReaderFbx5::ReadNodeAnimation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 89 · prototype

```
bool FbxReaderFbx5::ReadNodeAnimation(FbxIO & pFileObject,FbxScene & pScene,FbxTakeInfo * pTakeInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813845"></a>

## FbxReaderFbx5::TimeShiftNodeAnimation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 90 · prototype

```
bool FbxReaderFbx5::TimeShiftNodeAnimation(FbxScene & pScene,FbxTakeInfo * pTakeInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813846"></a>

## FbxReaderFbx5::ReadHierarchy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 91 · prototype

```
bool FbxReaderFbx5::ReadHierarchy(FbxNode & pRootNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813847"></a>

## FbxReaderFbx5::ResolveHierarchy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 92 · prototype

```
bool FbxReaderFbx5::ResolveHierarchy(FbxNode & pRootNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813848"></a>

## FbxReaderFbx5::ResolveLinks

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 93 · prototype

```
bool FbxReaderFbx5::ResolveLinks(FbxNode & pRootNode,FbxNode & pCurrentNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813849"></a>

## FbxReaderFbx5::ResolveTargets

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 94 · prototype

```
bool FbxReaderFbx5::ResolveTargets(FbxNode & pRootNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813850"></a>

## FbxReaderFbx5::ResolveUpNodes

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 95 · prototype

```
bool FbxReaderFbx5::ResolveUpNodes(FbxNode & pRootNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813851"></a>

## FbxReaderFbx5::ResolveCameraBackgrounds

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 96 · prototype

```
bool FbxReaderFbx5::ResolveCameraBackgrounds(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813852"></a>

## FbxReaderFbx5::RemoveDuplicateTextures

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 97 · prototype

```
void FbxReaderFbx5::RemoveDuplicateTextures(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813853"></a>

## FbxReaderFbx5::RemoveDuplicateMaterials

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 98 · prototype

```
void FbxReaderFbx5::RemoveDuplicateMaterials(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813854"></a>

## FbxReaderFbx5::ReadPose

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 100 · prototype

```
void FbxReaderFbx5::ReadPose(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813855"></a>

## FbxReaderFbx5::ReadPose

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 101 · prototype

```
bool FbxReaderFbx5::ReadPose(FbxScene & pScene,FbxPose * pPose,bool pAsBindPose)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813856"></a>

## FbxReaderFbx5::ReadCameraSwitcher

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 103 · prototype

```
void FbxReaderFbx5::ReadCameraSwitcher(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813857"></a>

## FbxReaderFbx5::ReorderCameraSwitcherIndices

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 104 · prototype

```
void FbxReaderFbx5::ReorderCameraSwitcherIndices(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813858"></a>

## FbxReaderFbx5::ReadGobo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 106 · prototype

```
void FbxReaderFbx5::ReadGobo(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813859"></a>

## FbxReaderFbx5::ReadGoboSection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 107 · prototype

```
void FbxReaderFbx5::ReadGoboSection(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813860"></a>

## FbxReaderFbx5::ReadGobo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 108 · prototype

```
void FbxReaderFbx5::ReadGobo(FbxGobo & pGobo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813861"></a>

## FbxReaderFbx5::ReadCharacter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 110 · prototype

```
void FbxReaderFbx5::ReadCharacter(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813862"></a>

## FbxReaderFbx5::ReadCharacter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 111 · prototype

```
void FbxReaderFbx5::ReadCharacter(FbxCharacter & pCharacter,int & pInputType,int & pInputIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813863"></a>

## FbxReaderFbx5::ReadCharacterLinkGroup

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 112 · prototype

```
void FbxReaderFbx5::ReadCharacterLinkGroup(FbxCharacter & pCharacter,int pCharacterGroupId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813864"></a>

## FbxReaderFbx5::ReadCharacterLink

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 113 · prototype

```
void FbxReaderFbx5::ReadCharacterLink(FbxCharacter & pCharacter,int pCharacterNodeId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813865"></a>

## FbxReaderFbx5::ReadCharacterLinkRotationSpace

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 114 · prototype

```
void FbxReaderFbx5::ReadCharacterLinkRotationSpace(FbxCharacterLink & pCharacterLink)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813866"></a>

## FbxReaderFbx5::ReadFilterSet

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 115 · prototype

```
void FbxReaderFbx5::ReadFilterSet(FbxCharacter & pCharacter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813867"></a>

## FbxReaderFbx5::ReadControlSet

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 116 · prototype

```
void FbxReaderFbx5::ReadControlSet(FbxControlSet & pControlSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813868"></a>

## FbxReaderFbx5::ReadControlSetLinkGroup

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 117 · prototype

```
void FbxReaderFbx5::ReadControlSetLinkGroup(FbxControlSet & pControlSet,int pCharacterGroupId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813869"></a>

## FbxReaderFbx5::ReadControlSetLink

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 118 · prototype

```
void FbxReaderFbx5::ReadControlSetLink(FbxControlSet & pControlSet,int pCharacterNodeId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813870"></a>

## FbxReaderFbx5::ReadEffector

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 119 · prototype

```
void FbxReaderFbx5::ReadEffector(FbxControlSet & pControlSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813871"></a>

## FbxReaderFbx5::ReadEffectorAux

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 120 · prototype

```
void FbxReaderFbx5::ReadEffectorAux(FbxControlSet & pControlSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813872"></a>

## FbxReaderFbx5::ReadCharacterPose

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 122 · prototype

```
int FbxReaderFbx5::ReadCharacterPose(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813873"></a>

## FbxReaderFbx5::ReadCharacterPose

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 123 · prototype

```
bool FbxReaderFbx5::ReadCharacterPose(FbxCharacterPose & pCharacterPose)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813874"></a>

## FbxReaderFbx5::ReadGlobalLightSettings

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 125 · prototype

```
void FbxReaderFbx5::ReadGlobalLightSettings(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813875"></a>

## FbxReaderFbx5::ReadShadowPlane

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 126 · prototype

```
void FbxReaderFbx5::ReadShadowPlane(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813876"></a>

## FbxReaderFbx5::ReadAmbientColor

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 127 · prototype

```
void FbxReaderFbx5::ReadAmbientColor(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813877"></a>

## FbxReaderFbx5::ReadFogOption

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 128 · prototype

```
void FbxReaderFbx5::ReadFogOption(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813878"></a>

## FbxReaderFbx5::ReadGlobalCameraAndTimeSettings

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 130 · prototype

```
void FbxReaderFbx5::ReadGlobalCameraAndTimeSettings(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813879"></a>

## FbxReaderFbx5::ReadGlobalTimeSettings

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 131 · prototype

```
void FbxReaderFbx5::ReadGlobalTimeSettings(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813880"></a>

## FbxReaderFbx5::ReadGlobalCameraSettings

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 133 · prototype

```
void FbxReaderFbx5::ReadGlobalCameraSettings(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813881"></a>

## FbxReaderFbx5::ReadMedia

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 135 · prototype

```
bool FbxReaderFbx5::ReadMedia(FbxScene & pScene,const char * pEmbeddedMediaDirectory="")
```

Реализация для этой записи пока не установлена.

<a id="sym-1813882"></a>

## FbxReaderFbx5::ReadMediaClip

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 136 · prototype

```
FbxString FbxReaderFbx5::ReadMediaClip(const char * pEmbeddedMediaDirectory)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813883"></a>

## FbxReaderFbx5::ReadNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 138 · prototype

```
bool FbxReaderFbx5::ReadNode(FbxNode & pNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813884"></a>

## FbxReaderFbx5::ReadGenericNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 139 · prototype

```
bool FbxReaderFbx5::ReadGenericNode(FbxGenericNode & pNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813885"></a>

## FbxReaderFbx5::ReadNodeChildrenName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 140 · prototype

```
bool FbxReaderFbx5::ReadNodeChildrenName(FbxNode & pNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813886"></a>

## FbxReaderFbx5::ReadNodeShading

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 141 · prototype

```
bool FbxReaderFbx5::ReadNodeShading(FbxNode & pNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813887"></a>

## FbxReaderFbx5::ReadNodeCullingType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 142 · prototype

```
bool FbxReaderFbx5::ReadNodeCullingType(FbxNode & pNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813888"></a>

## FbxReaderFbx5::ReadNodeLimits

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 143 · prototype

```
bool FbxReaderFbx5::ReadNodeLimits(FbxNode & pNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813889"></a>

## FbxReaderFbx5::ReadNodeTarget

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 144 · prototype

```
bool FbxReaderFbx5::ReadNodeTarget(FbxNode & pNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813890"></a>

## FbxReaderFbx5::ReadNodeAttribute

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 145 · prototype

```
bool FbxReaderFbx5::ReadNodeAttribute(FbxNode & pNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813891"></a>

## FbxReaderFbx5::ReadNodePivots

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 146 · prototype

```
bool FbxReaderFbx5::ReadNodePivots(FbxNode & pNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813892"></a>

## FbxReaderFbx5::ReadNodeDefaultAttributes

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 147 · prototype

```
bool FbxReaderFbx5::ReadNodeDefaultAttributes(FbxNode & pNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813893"></a>

## FbxReaderFbx5::ReadNodeProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 148 · prototype

```
bool FbxReaderFbx5::ReadNodeProperties(FbxNode & pNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813894"></a>

## FbxReaderFbx5::ReadGeometry

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 149 · prototype

```
bool FbxReaderFbx5::ReadGeometry(FbxGeometry & pGeometry)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813895"></a>

## FbxReaderFbx5::ReadGeometryMaterial

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 150 · prototype

```
bool FbxReaderFbx5::ReadGeometryMaterial(FbxGeometry & pGeometry)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813896"></a>

## FbxReaderFbx5::ReadGeometryTexture

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 151 · prototype

```
bool FbxReaderFbx5::ReadGeometryTexture(FbxGeometry & pGeometry)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813897"></a>

## FbxReaderFbx5::ReadGeometryLinks

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 152 · prototype

```
bool FbxReaderFbx5::ReadGeometryLinks(FbxGeometry & pGeometry)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813898"></a>

## FbxReaderFbx5::ReadGeometryShapes

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 153 · prototype

```
bool FbxReaderFbx5::ReadGeometryShapes(FbxGeometry & pGeometry)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813899"></a>

## FbxReaderFbx5::ReadGeometryLayer

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 154 · prototype

```
bool FbxReaderFbx5::ReadGeometryLayer(FbxGeometry & pGeometry)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813900"></a>

## FbxReaderFbx5::ReadGeometryTextureLayer

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 155 · prototype

```
bool FbxReaderFbx5::ReadGeometryTextureLayer(FbxGeometry & pGeometry,int pLayerIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813901"></a>

## FbxReaderFbx5::ReadNull

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 157 · prototype

```
bool FbxReaderFbx5::ReadNull(FbxNull & pNull)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813902"></a>

## FbxReaderFbx5::ReadMarker

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 159 · prototype

```
bool FbxReaderFbx5::ReadMarker(FbxMarker & pMarker)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813903"></a>

## FbxReaderFbx5::ReadCamera

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 161 · prototype

```
bool FbxReaderFbx5::ReadCamera(FbxCamera & pCamera)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813904"></a>

## FbxReaderFbx5::ReadCameraSwitcher

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 162 · prototype

```
bool FbxReaderFbx5::ReadCameraSwitcher(FbxCameraSwitcher & pCameraSwitcher)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813905"></a>

## FbxReaderFbx5::ReadLight

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 164 · prototype

```
bool FbxReaderFbx5::ReadLight(FbxLight & pLight)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813906"></a>

## FbxReaderFbx5::ReadMesh

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 166 · prototype

```
bool FbxReaderFbx5::ReadMesh(FbxMesh & pMesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813907"></a>

## FbxReaderFbx5::ReadMeshVertices

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 167 · prototype

```
bool FbxReaderFbx5::ReadMeshVertices(FbxMesh & pMesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813908"></a>

## FbxReaderFbx5::ReadMeshNormals

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 168 · prototype

```
bool FbxReaderFbx5::ReadMeshNormals(FbxMesh & pMesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813909"></a>

## FbxReaderFbx5::ReadMeshAssignation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 169 · prototype

```
bool FbxReaderFbx5::ReadMeshAssignation(FbxMesh & pMesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813910"></a>

## FbxReaderFbx5::ReadMeshPolygonIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 170 · prototype

```
bool FbxReaderFbx5::ReadMeshPolygonIndex(FbxMesh & pMesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813911"></a>

## FbxReaderFbx5::ReadMeshPolyGroupIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 171 · prototype

```
bool FbxReaderFbx5::ReadMeshPolyGroupIndex(FbxMesh & pMesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813912"></a>

## FbxReaderFbx5::ReadMeshMaterialsID

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 172 · prototype

```
bool FbxReaderFbx5::ReadMeshMaterialsID(FbxMesh & pMesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813913"></a>

## FbxReaderFbx5::ReadMeshTexturesID

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 173 · prototype

```
bool FbxReaderFbx5::ReadMeshTexturesID(FbxMesh & pMesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813914"></a>

## FbxReaderFbx5::ReadMeshTextureType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 174 · prototype

```
bool FbxReaderFbx5::ReadMeshTextureType(FbxMesh & pMesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813915"></a>

## FbxReaderFbx5::ReadMeshTextureUV

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 175 · prototype

```
bool FbxReaderFbx5::ReadMeshTextureUV(FbxMesh & pMesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813916"></a>

## FbxReaderFbx5::ReadMeshTextureIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 176 · prototype

```
bool FbxReaderFbx5::ReadMeshTextureIndex(FbxMesh & pMesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813917"></a>

## FbxReaderFbx5::ReadMeshVertexColors

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 177 · prototype

```
bool FbxReaderFbx5::ReadMeshVertexColors(FbxMesh & pMesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813918"></a>

## FbxReaderFbx5::ReadLayerElements

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 181 · prototype

```
bool FbxReaderFbx5::ReadLayerElements(FbxGeometry & pGeometry)
```

Комментарий исходника

```
Layer elements
```

<a id="sym-1813919"></a>

## FbxReaderFbx5::ReadLayerElementsMaterial

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 182 · prototype

```
bool FbxReaderFbx5::ReadLayerElementsMaterial(FbxGeometry * pGeometry,FbxArray<FbxLayerElement * > & pElementsMaterial)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813920"></a>

## FbxReaderFbx5::ReadLayerElementsNormal

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 183 · prototype

```
bool FbxReaderFbx5::ReadLayerElementsNormal(FbxGeometry * pGeometry,FbxArray<FbxLayerElement * > & pElementsNormal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813921"></a>

## FbxReaderFbx5::ReadLayerElementsVertexColor

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 184 · prototype

```
bool FbxReaderFbx5::ReadLayerElementsVertexColor(FbxGeometry * pGeometry,FbxArray<FbxLayerElement * > & pElementsVertexColor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813922"></a>

## FbxReaderFbx5::ReadLayerElementsTexture

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 185 · prototype

```
bool FbxReaderFbx5::ReadLayerElementsTexture(FbxGeometry * pGeometry,FbxArray<FbxLayerElement * > & pElementsTexture)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813923"></a>

## FbxReaderFbx5::ReadLayerElementsUV

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 186 · prototype

```
bool FbxReaderFbx5::ReadLayerElementsUV(FbxGeometry * pGeometry,FbxArray<FbxLayerElement * > & pElementsUV)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813924"></a>

## FbxReaderFbx5::ReadLayerElementsPolygonGroup

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 187 · prototype

```
bool FbxReaderFbx5::ReadLayerElementsPolygonGroup(FbxGeometry * pGeometry,FbxArray<FbxLayerElement * > & pElementsPolygonGroup)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813925"></a>

## FbxReaderFbx5::ReadNurb

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 189 · prototype

```
bool FbxReaderFbx5::ReadNurb(FbxNurbs & pNurbs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813926"></a>

## FbxReaderFbx5::ReadPatch

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 191 · prototype

```
bool FbxReaderFbx5::ReadPatch(FbxPatch & pPatch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813927"></a>

## FbxReaderFbx5::ReadPatchType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 192 · prototype

```
int FbxReaderFbx5::ReadPatchType(FbxPatch & pPatch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813928"></a>

## FbxReaderFbx5::ReadTexture

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 194 · prototype

```
bool FbxReaderFbx5::ReadTexture(FbxFileTexture & pTexture)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813929"></a>

## FbxReaderFbx5::ReadSurfaceMaterial

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 195 · prototype

```
bool FbxReaderFbx5::ReadSurfaceMaterial(FbxSurfacePhong & pMaterial)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813930"></a>

## FbxReaderFbx5::ReadLink

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 196 · prototype

```
bool FbxReaderFbx5::ReadLink(FbxCluster & pLink)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813931"></a>

## FbxReaderFbx5::ReadSkin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 197 · prototype

```
bool FbxReaderFbx5::ReadSkin(FbxSkin & pSkin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813932"></a>

## FbxReaderFbx5::ReadCluster

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 198 · prototype

```
bool FbxReaderFbx5::ReadCluster(FbxCluster & pCluster)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813933"></a>

## FbxReaderFbx5::ReadShape

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 199 · prototype

```
bool FbxReaderFbx5::ReadShape(FbxShape & pShape,FbxGeometry & pGeometry)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813934"></a>

## FbxReaderFbx5::ReadVideo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 200 · prototype

```
bool FbxReaderFbx5::ReadVideo(FbxVideo & pVideo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813935"></a>

## FbxReaderFbx5::ReadConstraint

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 201 · prototype

```
bool FbxReaderFbx5::ReadConstraint(FbxConstraint & pPosition)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813936"></a>

## FbxReaderFbx5::ReadUserProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 203 · prototype

```
bool FbxReaderFbx5::ReadUserProperties(FbxNode & pNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813937"></a>

## FbxReaderFbx5::ReadProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 204 · prototype

```
bool FbxReaderFbx5::ReadProperties(FbxObject * pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813938"></a>

## FbxReaderFbx5::ReadConnectionSection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 209 · prototype

```
bool FbxReaderFbx5::ReadConnectionSection()
```

Комментарий исходника

```

6.0 Format specific
```

<a id="sym-1813939"></a>

## FbxReaderFbx5::ReadPoses

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 210 · prototype

```
void FbxReaderFbx5::ReadPoses(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813940"></a>

## FbxReaderFbx5::ConvertCameraName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 212 · prototype

```
FbxString FbxReaderFbx5::ConvertCameraName(FbxString pCameraName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813941"></a>

## FbxReaderFbx5::GenerateParametricGeometryLayer

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 214 · prototype

```
bool FbxReaderFbx5::GenerateParametricGeometryLayer(FbxGeometry & pGeometry)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813942"></a>

## FbxReaderFbx5::CorrectTextureLayers

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 215 · prototype

```
void FbxReaderFbx5::CorrectTextureLayers(FbxMesh & pMesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813943"></a>

## FbxReaderFbx5::TransferAnimation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 217 · prototype

```
void FbxReaderFbx5::TransferAnimation(void * pRootCurveNode,FbxProperty & pRootProperty,bool pValueOnly=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813944"></a>

## FbxReaderFbx5::ReadAnimation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 218 · prototype

```
void FbxReaderFbx5::ReadAnimation(FbxIO & pFileObject,void * pCurveNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813945"></a>

## FbxReaderFbx5::ReadAnimation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 219 · prototype

```
void FbxReaderFbx5::ReadAnimation(FbxIO & pFileObject,FbxObject * pObj)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813946"></a>

## FbxReaderFbx5::ReadTimeWarps

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 221 · prototype

```
void FbxReaderFbx5::ReadTimeWarps(FbxIO & pFileObject,FbxMultiMap & pTimeWarpSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813947"></a>

## FbxReaderFbx5::DestroyTimeWarps

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 222 · prototype

```
void FbxReaderFbx5::DestroyTimeWarps(FbxMultiMap & pTimeWarpSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813948"></a>

## FbxReaderFbx5::FindNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 224 · prototype

```
FbxNode * FbxReaderFbx5::FindNode(char * pName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813949"></a>

## FbxReaderFbx5::FindString

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 225 · prototype

```
int FbxReaderFbx5::FindString(FbxString pString,FbxArray<FbxString * > & pStringArray)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813950"></a>

## FbxReaderFbx5::FindFile

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 226 · prototype

```
FbxString FbxReaderFbx5::FindFile(FbxString pFullFilePath,FbxString pRelativeFilePath="")
```

Реализация для этой записи пока не установлена.

<a id="sym-1813951"></a>

## FbxReaderFbx5::ReadPassword

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 228 · prototype

```
bool FbxReaderFbx5::ReadPassword(FbxString pPassword)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813952"></a>

## FbxReaderFbx5::ReadSceneGenericPersistenceSection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 230 · prototype

```
void FbxReaderFbx5::ReadSceneGenericPersistenceSection(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813953"></a>

## FbxReaderFbx5::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx5.h, строка 236 · function

```
FbxReaderFbx5 & FbxReaderFbx5::operator =(FbxReaderFbx5 const &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 236–236

```
236 Возвращает *this
```

<a id="sym-1813954"></a>

## Fbx6ClassTemplateMap::Fbx6ClassTemplateMap

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 37 · prototype

```
Fbx6ClassTemplateMap::Fbx6ClassTemplateMap()
```

Комментарий исходника

```
Constructor
```

<a id="sym-1813955"></a>

## Fbx6ClassTemplateMap::~Fbx6ClassTemplateMap

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 42 · prototype

```
Fbx6ClassTemplateMap::~Fbx6ClassTemplateMap()
```

Комментарий исходника

```
Destructor
```

<a id="sym-1813956"></a>

## Fbx6ClassTemplateMap::AddClassId

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 51 · prototype

```
bool Fbx6ClassTemplateMap::AddClassId(FbxClassId pId,FbxObject * pTemplateObject)
```

Комментарий исходника

```
Add the template object to template map
\param pId              Class Id
\param pTemplateObject  template object
\return if the object is successfully added return \c true, otherwise return \c false.
```

<a id="sym-1813957"></a>

## Fbx6ClassTemplateMap::MergeWithTemplate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 57 · prototype

```
bool Fbx6ClassTemplateMap::MergeWithTemplate(FbxObject * pObject) const
```

Комментарий исходника

```
Merge the properties of FbxObject with the object with the same class id
\param pObject          The FbxObject to merge
\return if the object is merged return \c true, otherwise return \c false.
```

<a id="sym-1813958"></a>

## Fbx6ClassTemplateMap::Clear

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 62 · prototype

```
void Fbx6ClassTemplateMap::Clear()
```

Комментарий исходника

```
Delete all FbxObject in template map
```

<a id="sym-1813959"></a>

## Fbx6ClassTemplateMap::HasModifiedFlags

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 72 · prototype

```
bool Fbx6ClassTemplateMap::HasModifiedFlags(FbxProperty lProp) const
```

Комментарий исходника

```
Whether the property is modified
\param lProp        The property to check
\return If the property has been modified return \c true, otherwise return \c false
```

<a id="sym-1813960"></a>

## Fbx6ClassTemplateMap::IndexToFlag

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 73 · function

```
FbxPropertyFlags::EFlags Fbx6ClassTemplateMap::IndexToFlag(int i) const
```

AST · строки 73–73

```
73 Возвращает static_cast<FbxPropertyFlags::EFlags>(1 << i)
```

<a id="sym-1813961"></a>

## FbxReaderFbx6::FbxReaderFbx6

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 92 · prototype

```
FbxReaderFbx6::FbxReaderFbx6(FbxManager & pManager,FbxImporter & pImporter,int pID,FbxStatus & pStatus)
```

Комментарий исходника

```
Constructor
\param pManager        the FbxManager Object
\param pImporter       the FbxImporter to import the SDK objects
\param pID             id for current reader
\param pStatus         the FbxStatus object to hold error codes
```

<a id="sym-1813962"></a>

## FbxReaderFbx6::~FbxReaderFbx6

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 97 · prototype

```
FbxReaderFbx6::~FbxReaderFbx6()
```

Комментарий исходника

```
Destructor
```

<a id="sym-1813963"></a>

## FbxReaderFbx6::FileOpen

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 104 · prototype

```
bool FbxReaderFbx6::FileOpen(char * pFileName,EFileOpenSpecialFlags pFlags)
```

Комментарий исходника

```
Open file with certain EFileOpenSpecialFlags
\param pFileName     name of the File to open
\param pFlags        the EFileOpenSpecialFlags to open with
\return if the file is open successfully return true, otherwise return false
```

<a id="sym-1813964"></a>

## FbxReaderFbx6::FileOpen

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 110 · prototype

```
bool FbxReaderFbx6::FileOpen(char * pFileName)
```

Комментарий исходника

```
Open file with default flag
\param pFileName     name of the File to open
\return if the file is open successfully return \c true, otherwise return \c false
```

<a id="sym-1813965"></a>

## FbxReaderFbx6::FileOpen

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 116 · prototype

```
bool FbxReaderFbx6::FileOpen(FbxFile * pFile)
```

Комментарий исходника

```
Open file with FbxFile handle
\param pFile        the FbxFile handle
\return if the file is open successfully return \c true, otherwise return \c false
```

<a id="sym-1813966"></a>

## FbxReaderFbx6::FileOpen

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 120 · prototype

```
bool FbxReaderFbx6::FileOpen(FbxStream * pStream,void * pStreamData)
```

Комментарий исходника

```
Open file from stream
```

<a id="sym-1813967"></a>

## FbxReaderFbx6::FileClose

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 125 · prototype

```
bool FbxReaderFbx6::FileClose()
```

Комментарий исходника

```
Close the file stream
\return if the file is closed successfully return \c true, otherwise return \c false
```

<a id="sym-1813968"></a>

## FbxReaderFbx6::IsFileOpen

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 130 · prototype

```
bool FbxReaderFbx6::IsFileOpen()
```

Комментарий исходника

```
Check whether the file stream is open.
\return if the file stream is open return \c true, otherwise return \c false.
```

<a id="sym-1813969"></a>

## FbxReaderFbx6::GetImportMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 145 · prototype

```
EImportMode FbxReaderFbx6::GetImportMode()
```

Комментарий исходника

```
Get current Import mode
\return return the EImportMode value
```

<a id="sym-1813970"></a>

## FbxReaderFbx6::GetVersion

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 152 · prototype

```
void FbxReaderFbx6::GetVersion(int & pMajor,int & pMinor,int & pRevision)
```

Комментарий исходника

```
Get file version
\param pMajor       Major version
\param pMinor       Minor version
\param pRevision    Revision version
```

<a id="sym-1813971"></a>

## FbxReaderFbx6::GetAxisInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 159 · prototype

```
bool FbxReaderFbx6::GetAxisInfo(FbxAxisSystem * pAxisSystem,FbxSystemUnit * pSystemUnits)
```

Комментарий исходника

```
Get axis system information from file
\param pAxisSystem      axis system in file
\param pSystemUnits     system unit in file
\return if either pAxisSystem or pSystemUnits is \c NULL return \c false, otherwise return \c true.
```

<a id="sym-1813972"></a>

## FbxReaderFbx6::GetFrameRate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 167 · prototype

```
bool FbxReaderFbx6::GetFrameRate(FbxTime::EMode & pTimeMode)
```

Комментарий исходника

```
Get FBX file time mode read from GlobalSettings in FBX 6.n and FBX 7.n
\param pTimeMode  ref to a FbxTime::EMode enum
\return     \c true on success, \c false otherwise.
\remarks    This function must be called after FbxImporter::Initialize().
            Can be used for statistics (via GlobalSettings) before loading the whole scene from the file.
```

<a id="sym-1813973"></a>

## FbxReaderFbx6::GetStatistics

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 173 · prototype

```
bool FbxReaderFbx6::GetStatistics(FbxStatistics * pStats)
```

Комментарий исходника

```
Get the statistics from file
\param pStats statistics in file
\return if fetching statistics is successfully return \c true, otherwise return \c false.
```

<a id="sym-1813974"></a>

## FbxReaderFbx6::GetReadOptions

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 179 · prototype

```
bool FbxReaderFbx6::GetReadOptions(bool pParseFileAsNeeded=true)
```

Комментарий исходника

```
Get the file stream options
\param pParseFileAsNeeded       Whether to parse file as read options
\return true on success, otherwise return false.
```

<a id="sym-1813975"></a>

## FbxReaderFbx6::Read

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 186 · prototype

```
bool FbxReaderFbx6::Read(FbxDocument * pDocument)
```

Комментарий исходника

```
Read file with stream options
\param pDocument        FbxDocument to store the file data
\return if fetching statistics is successful return \c true, otherwise return \c false.
```

<a id="sym-1813976"></a>

## FbxReaderFbx6::GetReadOptions

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 193 · prototype

```
bool FbxReaderFbx6::GetReadOptions(FbxIO * pFbx,bool pParseFileAsNeeded=true)
```

Комментарий исходника

```
Get the file options
\param pFbx                     file object to read options
\param pParseFileAsNeeded       Whether to parse file as read options
\return true on success, otherwise return false.
```

<a id="sym-1813977"></a>

## FbxReaderFbx6::Read

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 201 · prototype

```
bool FbxReaderFbx6::Read(FbxDocument * pDocument,FbxIO * pFbx)
```

Комментарий исходника

```
Read file with stream options
\param pDocument        FbxDocument to store the file data
\param pFbx             file object to read from
\return if reading the file is successful return \c true, otherwise return \c false.
```

<a id="sym-1813978"></a>

## FbxReaderFbx6::PluginReadParameters

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 207 · prototype

```
void FbxReaderFbx6::PluginReadParameters(FbxObject & pParams)
```

Комментарий исходника

```
Read all the properties and flags
\param pParams        settings to assign properties and flags
```

<a id="sym-1813979"></a>

## FbxReaderFbx6::GetSceneInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 213 · function

```
FbxDocumentInfo * FbxReaderFbx6::GetSceneInfo()
```

AST · строки 213–213

```
213 Возвращает mSceneInfo
```

<a id="sym-1813980"></a>

## FbxReaderFbx6::GetTakeInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 219 · function

```
FbxArray<FbxTakeInfo * > * FbxReaderFbx6::GetTakeInfo()
```

Применяет унарный оператор & к mTakeInfo и возвращает результат.

AST · строки 219–219

```
219 Возвращает &mTakeInfo
```

<a id="sym-1813981"></a>

## FbxReaderFbx6::SetProgressHandler

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 224 · prototype

```
void FbxReaderFbx6::SetProgressHandler(FbxProgress * pProgress)
```

Комментарий исходника

```
Pass a progress handler to the reader
\param pProgress     FbxProgress to store the progress information.
```

<a id="sym-1813982"></a>

## FbxReaderFbx6::SetEmbeddingExtractionFolder

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 226 · prototype

```
void FbxReaderFbx6::SetEmbeddingExtractionFolder(const char * pExtractFolder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813983"></a>

## FbxReaderFbx6::SetEmbeddedFileCallback

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 227 · prototype

```
void FbxReaderFbx6::SetEmbeddedFileCallback(FbxEmbeddedFileCallback * pCallback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1813984"></a>

## FbxReaderFbx6::SupportsStreams

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 228 · function

```
bool FbxReaderFbx6::SupportsStreams() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 228–228

```
228 Возвращает true
```

<a id="sym-1813985"></a>

## FbxReaderFbx6::ReadSceneInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 235 · prototype

```
FbxDocumentInfo * FbxReaderFbx6::ReadSceneInfo()
```

Комментарий исходника

```
Read scene information
\return A pointer of document info. Return \c NULL if any error exist
```

<a id="sym-1813986"></a>

## FbxReaderFbx6::ReadSceneInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 241 · prototype

```
FbxDocumentInfo * FbxReaderFbx6::ReadSceneInfo(FbxString & pType)
```

Комментарий исходника

```
Read scene information by type
\param pType        the type to read
\return A pointer of document info. Return \c NULL if any error exist
```

<a id="sym-1813987"></a>

## FbxReaderFbx6::WriteSceneInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 246 · prototype

```
void FbxReaderFbx6::WriteSceneInfo(FbxDocumentInfo *)
```

Комментарий исходника

```
Write scene information
```

<a id="sym-1813988"></a>

## FbxReaderFbx6::WriteThumbnail

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 251 · prototype

```
bool FbxReaderFbx6::WriteThumbnail(FbxThumbnail *)
```

Комментарий исходника

```
Write thumbnail
```

<a id="sym-1813989"></a>

## FbxReaderFbx6::CreateGenericObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 266 · prototype

```
FbxObject * FbxReaderFbx6::CreateGenericObject(FbxDocument * pDocument,char * pObjectType,char * pObjectSubType,char * pObjectName,FbxObject::EObjectFlag pFlags=FbxObject::eSavable)
```

Комментарий исходника

```
Create generic object and connect with FbxIO document
\param pDocument      FbxDocument to connect with the generic object 
\param pObjectType    type of generic object 
\param pObjectSubType Subtype of generic object
\param pObjectName    Name of generic object
\param pFlags         Object flag
\return A pointer of the generic object. Return \c NULL if creation fails.
```

<a id="sym-1813990"></a>

## FbxReaderFbx6::ReadDescriptionSection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 273 · prototype

```
bool FbxReaderFbx6::ReadDescriptionSection(FbxDocument * pDocument,FbxString & pDocumentName)
```

Комментарий исходника

```
Read description section and assign the document name
\param pDocument        Document to read
\param pDocumentName    Document name to assign
\return if reading description section is successful return \c true, otherwise return \c false.
```

<a id="sym-1813991"></a>

## FbxReaderFbx6::ReadReferenceSection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 280 · prototype

```
bool FbxReaderFbx6::ReadReferenceSection(FbxDocument * pDocument,Fbx6TypeReadReferences & pDocReferences)
```

Комментарий исходника

```
Read reference section and fill the external references
\param pDocument        Document to read
\param pDocReferences   External references to fill
\return if reading reference section is successful return \c true, otherwise return \c false.
```

<a id="sym-1813992"></a>

## FbxReaderFbx6::ReadDefinitionSection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 287 · prototype

```
bool FbxReaderFbx6::ReadDefinitionSection(FbxDocument * pDocument,FbxArray<Fbx6ObjectTypeInfo * > & pObjectContent)
```

Комментарий исходника

```
Read definition section and fill object type info array
\param pDocument        Document to read
\param pObjectContent   Object type info array to fill
\return if reading definition section is successful return \c true, otherwise return \c false.
```

<a id="sym-1813993"></a>

## FbxReaderFbx6::ReadObjectSection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 295 · prototype

```
bool FbxReaderFbx6::ReadObjectSection(FbxDocument * pDocument,FbxArray<Fbx6ObjectTypeInfo * > & pObjectContent,Fbx6TypeReadReferences & pDocReferences)
```

Комментарий исходника

```
Read object section and fill object type info array and external reference
\param pDocument        Document to read
\param pObjectContent   Object type info array to fill
\param pDocReferences   External references to fill
\return if reading object section is successful return \c true, otherwise return \c false.
```

<a id="sym-1813994"></a>

## FbxReaderFbx6::ReadObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 307 · prototype

```
bool FbxReaderFbx6::ReadObject(FbxDocument * pDocument,FbxString & pObjectType,FbxString & pObjectSubType,FbxString & pObjectName,FbxString & pObjectUniqueId,FbxObject * pReferencedObject,Fbx6TypeReadReferences & pDocReferences)
```

Комментарий исходника

```
Read object information from document
\param pDocument            Document to read
\param pObjectType          Object type to assign
\param pObjectSubType       Object subtype to assign
\param pObjectName          Object Name
\param pObjectUniqueId      Object unique id
\param pReferencedObject    Reference object
\param pDocReferences       External reference
\return if reading object is successful return \c true, otherwise return \c false.
```

<a id="sym-1813995"></a>

## FbxReaderFbx6::ReadConnectionSection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 313 · prototype

```
bool FbxReaderFbx6::ReadConnectionSection(FbxDocument * pDocument)
```

Комментарий исходника

```
Read the connection section from document
\param pDocument        Document to read
\return if reading connection section is successful return \c true, otherwise return \c false.
```

<a id="sym-1813996"></a>

## FbxReaderFbx6::ReadDocumentAnimation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 325 · prototype

```
bool FbxReaderFbx6::ReadDocumentAnimation(FbxDocument * pDocument)
```

Комментарий исходника

```
Read animation from document
\param pDocument        Document to read
\return if reading animation is successful return \c true, otherwise return \c false.
```

<a id="sym-1813997"></a>

## FbxReaderFbx6::ReadObjectAnimation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 333 · prototype

```
void FbxReaderFbx6::ReadObjectAnimation(FbxIO & pFileObject,FbxObject * pNode,FbxAnimStack & pAnimStack,int pExceptionFlag)
```

Комментарий исходника

```
Read object animation from file object
\param pFileObject      File object handle
\param pNode            Fill this node with animation
\param pAnimStack       Animation stack to read from
\param pExceptionFlag   Exception flag
```

<a id="sym-1813998"></a>

## FbxReaderFbx6::ReadPropertyAnimation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 340 · prototype

```
void FbxReaderFbx6::ReadPropertyAnimation(FbxIO & pFileObject,FbxProperty * pProp,FbxAnimStack & pAnimStack)
```

Комментарий исходника

```
Read property animation from file object
\param pFileObject      File object handle
\param pProp            Fill the property with animation
\param pAnimStack       Animation stack to read from
```

<a id="sym-1813999"></a>

## FbxReaderFbx6::ReadTakeAnimation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 347 · prototype

```
bool FbxReaderFbx6::ReadTakeAnimation(FbxScene & pScene,FbxTakeInfo * pTakeInfo)
```

Комментарий исходника

```
Read take animation from fbx scene
\param pScene           Scene to read animation
\param pTakeInfo        Take info to read from
\remarks This function will allocate the corresponding FbxAnimStack with the base animation layer.
```

<a id="sym-1814000"></a>

## FbxReaderFbx6::ReadNodeAnimation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 355 · prototype

```
bool FbxReaderFbx6::ReadNodeAnimation(FbxIO & pFileObject,FbxScene & pScene,FbxAnimStack & pAnimStack,FbxTakeInfo * pTakeInfo)
```

Комментарий исходника

```
Read node animation from file
\param pFileObject      File object to read
\param pScene           Scene to read animation
\param pAnimStack       The animation stack to read from
\param pTakeInfo        Take info to read from
```

