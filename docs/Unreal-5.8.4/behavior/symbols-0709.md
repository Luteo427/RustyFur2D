# Записи 708001–709000

[По модулям](README.md) · [Предыдущий том](symbols-0708.md) · [Следующий том](symbols-0710.md)

<a id="sym-708001"></a>

## cv::Mat::row

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1111 · prototype

```
Mat cv::Mat::row(int y) const
```

[Разбор связанной реализации](symbols-0709.md#sym-708747)

Комментарий исходника

```
@brief Creates a matrix header for the specified matrix row.

The method makes a new header for the specified matrix row and returns it. This is an O(1)
operation, regardless of the matrix size. The underlying data of the new matrix is shared with the
original matrix. Here is the example of one of the classical basic matrix processing operations,
axpy, used by LU and many other algorithms:
@code
inline void matrix_axpy(Mat& A, int i, int j, double alpha)
{
A.row(i) += A.row(j)*alpha;
}
@endcode
@note In the current implementation, the following code does not work as expected:
@code
Mat A;
...
A.row(i) = A.row(j); // will not work
@endcode
This happens because A.row(i) forms a temporary header that is further assigned to another header.
Remember that each of these operations is O(1), that is, no data is copied. Thus, the above
assignment is not true if you may have expected the j-th row to be copied to the i-th row. To
achieve that, you should either turn this simple assignment into an expression or use the
Mat::copyTo method:
@code
Mat A;
...
// works, but looks a bit obscure.
A.row(i) = A.row(j) + 0;
// this is a bit longer, but the recommended method.
A.row(j).copyTo(A.row(i));
@endcode
@param y A 0-based row index.
```

<a id="sym-708002"></a>

## cv::Mat::col

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1120 · prototype

```
Mat cv::Mat::col(int x) const
```

[Разбор связанной реализации](symbols-0709.md#sym-708748)

Комментарий исходника

```
@brief Creates a matrix header for the specified matrix column.

The method makes a new header for the specified matrix column and returns it. This is an O(1)
operation, regardless of the matrix size. The underlying data of the new matrix is shared with the
original matrix. See also the Mat::row description.
@param x A 0-based column index.
```

<a id="sym-708003"></a>

## cv::Mat::rowRange

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1129 · prototype

```
Mat cv::Mat::rowRange(int startrow,int endrow) const
```

[Разбор связанной реализации](symbols-0709.md#sym-708749)

Комментарий исходника

```
@brief Creates a matrix header for the specified row span.

The method makes a new header for the specified row span of the matrix. Similarly to Mat::row and
Mat::col , this is an O(1) operation.
@param startrow An inclusive 0-based start index of the row span.
@param endrow An exclusive 0-based ending index of the row span.
```

<a id="sym-708004"></a>

## cv::Mat::rowRange

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1134 · prototype

```
Mat cv::Mat::rowRange(const Range & r) const
```

[Разбор связанной реализации](symbols-0709.md#sym-708750)

Комментарий исходника

```
@overload
@param r Range structure containing both the start and the end indices.
```

<a id="sym-708005"></a>

## cv::Mat::colRange

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1143 · prototype

```
Mat cv::Mat::colRange(int startcol,int endcol) const
```

[Разбор связанной реализации](symbols-0709.md#sym-708751)

Комментарий исходника

```
@brief Creates a matrix header for the specified column span.

The method makes a new header for the specified column span of the matrix. Similarly to Mat::row and
Mat::col , this is an O(1) operation.
@param startcol An inclusive 0-based start index of the column span.
@param endcol An exclusive 0-based ending index of the column span.
```

<a id="sym-708006"></a>

## cv::Mat::colRange

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1148 · prototype

```
Mat cv::Mat::colRange(const Range & r) const
```

[Разбор связанной реализации](symbols-0709.md#sym-708752)

Комментарий исходника

```
@overload
@param r Range structure containing both the start and the end indices.
```

<a id="sym-708007"></a>

## cv::Mat::diag

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1184 · prototype

```
Mat cv::Mat::diag(int d=0) const
```

Комментарий исходника

```
@brief Extracts a diagonal from a matrix

The method makes a new header for the specified matrix diagonal. The new matrix is represented as a
single-column matrix. Similarly to Mat::row and Mat::col, this is an O(1) operation.
@param d index of the diagonal, with the following values:
- `d=0` is the main diagonal.
- `d<0` is a diagonal from the lower half. For example, d=-1 means the diagonal is set
immediately below the main one.
- `d>0` is a diagonal from the upper half. For example, d=1 means the diagonal is set
immediately above the main one.
For example:
@code
Mat m = (Mat_<int>(3,3) <<
1,2,3,
4,5,6,
7,8,9);
Mat d0 = m.diag(0);
Mat d1 = m.diag(1);
Mat d_1 = m.diag(-1);
@endcode
The resulting matrices are
@code
d0 =
[1;
5;
9]
d1 =
[2;
6]
d_1 =
[4;
8]
@endcode
```

<a id="sym-708008"></a>

## cv::Mat::diag

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1191 · prototype

```
CV_NODISCARD_STD Mat cv::Mat::diag(const Mat & d)
```

Комментарий исходника

```
@brief creates a diagonal matrix

The method creates a square diagonal matrix from specified main diagonal.
@param d One-dimensional matrix that represents the main diagonal.
```

<a id="sym-708009"></a>

## cv::Mat::clone

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1198 · prototype

```
CV_NODISCARD_STD Mat cv::Mat::clone() const
```

Комментарий исходника

```
@brief Creates a full copy of the array and the underlying data.

The method creates a full copy of the array. The original step[] is not taken into account. So, the
array copy is a continuous array occupying total()*elemSize() bytes.
```

<a id="sym-708010"></a>

## cv::Mat::copyTo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1215 · prototype

```
void cv::Mat::copyTo(OutputArray m) const
```

Комментарий исходника

```
@brief Copies the matrix to another one.

The method copies the matrix data to another matrix. Before copying the data, the method invokes :
@code
m.create(this->size(), this->type());
@endcode
so that the destination matrix is reallocated if needed. While m.copyTo(m); works flawlessly, the
function does not handle the case of a partial overlap between the source and the destination
matrices.

When the operation mask is specified, if the Mat::create call shown above reallocates the matrix,
the newly allocated matrix is initialized with all zeros before copying the data.
@param m Destination matrix. If it does not have a proper size or type before the operation, it is
reallocated.
```

<a id="sym-708011"></a>

## cv::Mat::copyTo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1223 · prototype

```
void cv::Mat::copyTo(OutputArray m,InputArray mask) const
```

Комментарий исходника

```
@overload
@param m Destination matrix. If it does not have a proper size or type before the operation, it is
reallocated.
@param mask Operation mask of the same size as \*this. Its non-zero elements indicate which matrix
elements need to be copied. The mask has to be of type CV_8U and can have 1 or multiple channels.
```

<a id="sym-708012"></a>

## cv::Mat::convertTo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1238 · prototype

```
void cv::Mat::convertTo(OutputArray m,int rtype,double alpha=1,double beta=0) const
```

Комментарий исходника

```
@brief Converts an array to another data type with optional scaling.

The method converts source pixel values to the target data type. saturate_cast\<\> is applied at
the end to avoid possible overflows:

\f[m(x,y) = saturate \_ cast<rType>( \alpha (*this)(x,y) +  \beta )\f]
@param m output matrix; if it does not have a proper size or type before the operation, it is
reallocated.
@param rtype desired output matrix type or, rather, the depth since the number of channels are the
same as the input has; if rtype is negative, the output matrix will have the same type as the input.
@param alpha optional scale factor.
@param beta optional delta added to the scaled values.
```

<a id="sym-708013"></a>

## cv::Mat::assignTo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1246 · prototype

```
void cv::Mat::assignTo(Mat & m,int type=-1) const
```

Комментарий исходника

```
@brief Provides a functional form of convertTo.

This is an internally used method called by the @ref MatrixExpressions engine.
@param m Destination array.
@param type Desired destination array depth (or -1 if it should be the same as the source type).
```

<a id="sym-708014"></a>

## cv::Mat::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1251 · prototype

```
Mat & cv::Mat::operator =(const Scalar & s)
```

Комментарий исходника

```
@brief Sets all or some of the array elements to the specified value.
@param s Assigned scalar converted to the actual array type.
```

<a id="sym-708015"></a>

## cv::Mat::setTo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1260 · prototype

```
Mat & cv::Mat::setTo(InputArray value,InputArray mask=noArray ())
```

Комментарий исходника

```
@brief Sets all or some of the array elements to the specified value.

This is an advanced variant of the Mat::operator=(const Scalar& s) operator.
@param value Assigned scalar converted to the actual array type.
@param mask Operation mask of the same size as \*this. Its non-zero elements indicate which matrix
elements need to be copied. The mask has to be of type CV_8U and can have 1 or multiple channels
```

<a id="sym-708016"></a>

## cv::Mat::reshape

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1286 · prototype

```
Mat cv::Mat::reshape(int cn,int rows=0) const
```

Комментарий исходника

```
@brief Changes the shape and/or the number of channels of a 2D matrix without copying the data.

The method makes a new matrix header for \*this elements. The new matrix may have a different size
and/or different number of channels. Any combination is possible if:
-   No extra elements are included into the new matrix and no elements are excluded. Consequently,
the product rows\*cols\*channels() must stay the same after the transformation.
-   No data is copied. That is, this is an O(1) operation. Consequently, if you change the number of
rows, or the operation changes the indices of elements row in some other way, the matrix must be
continuous. See Mat::isContinuous .

For example, if there is a set of 3D points stored as an STL vector, and you want to represent the
points as a 3xN matrix, do the following:
@code
std::vector<Point3f> vec;
...
Mat pointMat = Mat(vec). // convert vector to Mat, O(1) operation
reshape(1). // make Nx3 1-channel matrix out of Nx1 3-channel.
// Also, an O(1) operation
t(); // finally, transpose the Nx3 matrix.
// This involves copying all the elements
@endcode
@param cn New number of channels. If the parameter is 0, the number of channels remains the same.
@param rows New number of rows. If the parameter is 0, the number of rows remains the same.
```

<a id="sym-708017"></a>

## cv::Mat::reshape

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1289 · prototype

```
Mat cv::Mat::reshape(int cn,int newndims,const int * newsz) const
```

Комментарий исходника

```
@overload
```

<a id="sym-708018"></a>

## cv::Mat::reshape

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1292 · prototype

```
Mat cv::Mat::reshape(int cn,const std::vector<int> & newshape) const
```

Комментарий исходника

```
@overload
```

<a id="sym-708019"></a>

## cv::Mat::t

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1304 · prototype

```
MatExpr cv::Mat::t() const
```

Комментарий исходника

```
@brief Transposes a matrix.

The method performs matrix transposition by means of matrix expressions. It does not perform the
actual transposition but returns a temporary matrix transposition object that can be further used as
a part of more complex matrix expressions or can be assigned to a matrix:
@code
Mat A1 = A + Mat::eye(A.size(), A.type())*lambda;
Mat C = A1.t()*A1; // compute (A + lambda*I)^t * (A + lamda*I)
@endcode
```

<a id="sym-708020"></a>

## cv::Mat::inv

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1313 · prototype

```
MatExpr cv::Mat::inv(int method=DECOMP_LU) const
```

Комментарий исходника

```
@brief Inverses a matrix.

The method performs a matrix inversion by means of matrix expressions. This means that a temporary
matrix inversion object is returned by the method and can be used further as a part of more complex
matrix expressions or can be assigned to a matrix.
@param method Matrix inversion method. One of cv::DecompTypes
```

<a id="sym-708021"></a>

## cv::Mat::mul

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1327 · prototype

```
MatExpr cv::Mat::mul(InputArray m,double scale=1) const
```

Комментарий исходника

```
@brief Performs an element-wise multiplication or division of the two matrices.

The method returns a temporary object encoding per-element array multiplication, with optional
scale. Note that this is not a matrix multiplication that corresponds to a simpler "\*" operator.

Example:
@code
Mat C = A.mul(5/B); // equivalent to divide(A, B, C, 5)
@endcode
@param m Another array of the same type and the same size as \*this, or a matrix expression.
@param scale Optional scale factor.
```

<a id="sym-708022"></a>

## cv::Mat::cross

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1336 · prototype

```
Mat cv::Mat::cross(InputArray m) const
```

Комментарий исходника

```
@brief Computes a cross-product of two 3-element vectors.

The method computes a cross-product of two 3-element vectors. The vectors must be 3-element
floating-point vectors of the same shape and size. The result is another 3-element vector of the
same shape and type as operands.
@param m Another cross-product operand.
```

<a id="sym-708023"></a>

## cv::Mat::dot

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1346 · prototype

```
double cv::Mat::dot(InputArray m) const
```

Комментарий исходника

```
@brief Computes a dot-product of two vectors.

The method computes a dot-product of two matrices. If the matrices are not single-column or
single-row vectors, the top-to-bottom left-to-right scan ordering is used to treat them as 1D
vectors. The vectors must have the same size and type. If the matrices have more than one channel,
the dot products from all the channels are summed together.
@param m another dot-product operand.
```

<a id="sym-708024"></a>

## cv::Mat::zeros

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1362 · prototype

```
CV_NODISCARD_STD MatExpr cv::Mat::zeros(int rows,int cols,int type)
```

Комментарий исходника

```
@brief Returns a zero array of the specified size and type.

The method returns a Matlab-style zero array initializer. It can be used to quickly form a constant
array as a function parameter, part of a matrix expression, or as a matrix initializer:
@code
Mat A;
A = Mat::zeros(3, 3, CV_32F);
@endcode
In the example above, a new matrix is allocated only if A is not a 3x3 floating-point matrix.
Otherwise, the existing matrix A is filled with zeros.
@param rows Number of rows.
@param cols Number of columns.
@param type Created matrix type.
```

<a id="sym-708025"></a>

## cv::Mat::zeros

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1368 · prototype

```
CV_NODISCARD_STD MatExpr cv::Mat::zeros(Size size,int type)
```

Комментарий исходника

```
@overload
@param size Alternative to the matrix size specification Size(cols, rows) .
@param type Created matrix type.
```

<a id="sym-708026"></a>

## cv::Mat::zeros

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1375 · prototype

```
CV_NODISCARD_STD MatExpr cv::Mat::zeros(int ndims,const int * sz,int type)
```

Комментарий исходника

```
@overload
@param ndims Array dimensionality.
@param sz Array of integers specifying the array shape.
@param type Created matrix type.
```

<a id="sym-708027"></a>

## cv::Mat::ones

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1393 · prototype

```
CV_NODISCARD_STD MatExpr cv::Mat::ones(int rows,int cols,int type)
```

Комментарий исходника

```
@brief Returns an array of all 1's of the specified size and type.

The method returns a Matlab-style 1's array initializer, similarly to Mat::zeros. Note that using
this method you can initialize an array with an arbitrary value, using the following Matlab idiom:
@code
Mat A = Mat::ones(100, 100, CV_8U)*3; // make 100x100 matrix filled with 3.
@endcode
The above operation does not form a 100x100 matrix of 1's and then multiply it by 3. Instead, it
just remembers the scale factor (3 in this case) and use it when actually invoking the matrix
initializer.
@note In case of multi-channels type, only the first channel will be initialized with 1's, the
others will be set to 0's.
@param rows Number of rows.
@param cols Number of columns.
@param type Created matrix type.
```

<a id="sym-708028"></a>

## cv::Mat::ones

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1399 · prototype

```
CV_NODISCARD_STD MatExpr cv::Mat::ones(Size size,int type)
```

Комментарий исходника

```
@overload
@param size Alternative to the matrix size specification Size(cols, rows) .
@param type Created matrix type.
```

<a id="sym-708029"></a>

## cv::Mat::ones

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1406 · prototype

```
CV_NODISCARD_STD MatExpr cv::Mat::ones(int ndims,const int * sz,int type)
```

Комментарий исходника

```
@overload
@param ndims Array dimensionality.
@param sz Array of integers specifying the array shape.
@param type Created matrix type.
```

<a id="sym-708030"></a>

## cv::Mat::eye

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1422 · prototype

```
CV_NODISCARD_STD MatExpr cv::Mat::eye(int rows,int cols,int type)
```

Комментарий исходника

```
@brief Returns an identity matrix of the specified size and type.

The method returns a Matlab-style identity matrix initializer, similarly to Mat::zeros. Similarly to
Mat::ones, you can use a scale operation to create a scaled identity matrix efficiently:
@code
// make a 4x4 diagonal matrix with 0.1's on the diagonal.
Mat A = Mat::eye(4, 4, CV_32F)*0.1;
@endcode
@note In case of multi-channels type, identity matrix will be initialized only for the first channel,
the others will be set to 0's
@param rows Number of rows.
@param cols Number of columns.
@param type Created matrix type.
```

<a id="sym-708031"></a>

## cv::Mat::eye

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1428 · prototype

```
CV_NODISCARD_STD MatExpr cv::Mat::eye(Size size,int type)
```

Комментарий исходника

```
@overload
@param size Alternative matrix size specification as Size(cols, rows) .
@param type Created matrix type.
```

<a id="sym-708032"></a>

## cv::Mat::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1463 · prototype

```
void cv::Mat::create(int rows,int cols,int type)
```

Комментарий исходника

```
@brief Allocates new array data if needed.

This is one of the key Mat methods. Most new-style OpenCV functions and methods that produce arrays
call this method for each output array. The method uses the following algorithm:

-# If the current array shape and the type match the new ones, return immediately. Otherwise,
de-reference the previous data by calling Mat::release.
-# Initialize the new header.
-# Allocate the new data of total()\*elemSize() bytes.
-# Allocate the new, associated with the data, reference counter and set it to 1.

Such a scheme makes the memory management robust and efficient at the same time and helps avoid
extra typing for you. This means that usually there is no need to explicitly allocate output arrays.
That is, instead of writing:
@code
Mat color;
...
Mat gray(color.rows, color.cols, color.depth());
cvtColor(color, gray, COLOR_BGR2GRAY);
@endcode
you can simply write:
@code
Mat color;
...
Mat gray;
cvtColor(color, gray, COLOR_BGR2GRAY);
@endcode
because cvtColor, as well as the most of OpenCV functions, calls Mat::create() for the output array
internally.
@param rows New number of rows.
@param cols New number of columns.
@param type New matrix type.
```

<a id="sym-708033"></a>

## cv::Mat::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1469 · prototype

```
void cv::Mat::create(Size size,int type)
```

Комментарий исходника

```
@overload
@param size Alternative new matrix size specification: Size(cols, rows)
@param type New matrix type.
```

<a id="sym-708034"></a>

## cv::Mat::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1476 · prototype

```
void cv::Mat::create(int ndims,const int * sizes,int type)
```

Комментарий исходника

```
@overload
@param ndims New array dimensionality.
@param sizes Array of integers specifying a new array shape.
@param type New matrix type.
```

<a id="sym-708035"></a>

## cv::Mat::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1482 · prototype

```
void cv::Mat::create(const std::vector<int> & sizes,int type)
```

Комментарий исходника

```
@overload
@param sizes Array of integers specifying a new array shape.
@param type New matrix type.
```

<a id="sym-708036"></a>

## cv::Mat::addref

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1493 · prototype

```
void cv::Mat::addref()
```

Комментарий исходника

```
@brief Increments the reference counter.

The method increments the reference counter associated with the matrix data. If the matrix header
points to an external data set (see Mat::Mat ), the reference counter is NULL, and the method has no
effect in this case. Normally, to avoid memory leaks, the method should not be called explicitly. It
is called implicitly by the matrix assignment operator. The reference counter increment is an atomic
operation on the platforms that support it. Thus, it is safe to operate on the same matrices
asynchronously in different threads.
```

<a id="sym-708037"></a>

## cv::Mat::release

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1508 · prototype

```
void cv::Mat::release()
```

Комментарий исходника

```
@brief Decrements the reference counter and deallocates the matrix if needed.

The method decrements the reference counter associated with the matrix data. When the reference
counter reaches 0, the matrix data is deallocated and the data and the reference counter pointers
are set to NULL's. If the matrix header points to an external data set (see Mat::Mat ), the
reference counter is NULL, and the method has no effect in this case.

This method can be called manually to force the matrix data deallocation. But since this method is
automatically called in the destructor, or by any other method that changes the data pointer, it is
usually not needed. The reference counter decrement and check for 0 is an atomic operation on the
platforms that support it. Thus, it is safe to operate on the same matrices asynchronously in
different threads.
```

<a id="sym-708038"></a>

## cv::Mat::deallocate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1511 · prototype

```
void cv::Mat::deallocate()
```

Комментарий исходника

```
! internal use function, consider to use 'release' method instead; deallocates the matrix data
```

<a id="sym-708039"></a>

## cv::Mat::copySize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1513 · prototype

```
void cv::Mat::copySize(const Mat & m)
```

Комментарий исходника

```
! internal use function; properly re-allocates _size, _step arrays
```

<a id="sym-708040"></a>

## cv::Mat::reserve

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1522 · prototype

```
void cv::Mat::reserve(size_t sz)
```

Комментарий исходника

```
@brief Reserves space for the certain number of rows.

The method reserves space for sz rows. If the matrix already has enough space to store sz rows,
nothing happens. If the matrix is reallocated, the first Mat::rows rows are preserved. The method
emulates the corresponding method of the STL vector class.
@param sz Number of rows.
```

<a id="sym-708041"></a>

## cv::Mat::reserveBuffer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1530 · prototype

```
void cv::Mat::reserveBuffer(size_t sz)
```

Комментарий исходника

```
@brief Reserves space for the certain number of bytes.

The method reserves space for sz bytes. If the matrix already has enough space to store sz bytes,
nothing happens. If matrix has to be reallocated its previous content could be lost.
@param sz Number of bytes.
```

<a id="sym-708042"></a>

## cv::Mat::resize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1539 · prototype

```
void cv::Mat::resize(size_t sz)
```

Комментарий исходника

```
@brief Changes the number of matrix rows.

The methods change the number of matrix rows. If the matrix is reallocated, the first
min(Mat::rows, sz) rows are preserved. The methods emulate the corresponding methods of the STL
vector class.
@param sz New number of rows.
```

<a id="sym-708043"></a>

## cv::Mat::resize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1545 · prototype

```
void cv::Mat::resize(size_t sz,const Scalar & s)
```

Комментарий исходника

```
@overload
@param sz New number of rows.
@param s Value assigned to the newly added elements.
```

<a id="sym-708044"></a>

## cv::Mat::push_back_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1548 · prototype

```
void cv::Mat::push_back_(const void * elem)
```

Комментарий исходника

```
! internal function
```

<a id="sym-708045"></a>

## cv::Mat::push_back

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1557 · prototype

```
void cv::Mat::push_back(const _Tp & elem)
```

[Разбор связанной реализации](symbols-0709.md#sym-708810)

Комментарий исходника

```
@brief Adds elements to the bottom of the matrix.

The methods add one or more elements to the bottom of the matrix. They emulate the corresponding
method of the STL vector class. When elem is Mat , its type and the number of columns must be the
same as in the container matrix.
@param elem Added element(s).
```

<a id="sym-708046"></a>

## cv::Mat::push_back

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1562 · prototype

```
void cv::Mat::push_back(const Mat_<_Tp> & elem)
```

[Разбор связанной реализации](symbols-0709.md#sym-708811)

Комментарий исходника

```
@overload
@param elem Added element(s).
```

<a id="sym-708047"></a>

## cv::Mat::push_back

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1567 · prototype

```
void cv::Mat::push_back(const std::vector<_Tp> & elem)
```

[Разбор связанной реализации](symbols-0709.md#sym-708813)

Комментарий исходника

```
@overload
@param elem Added element(s).
```

<a id="sym-708048"></a>

## cv::Mat::push_back

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1572 · prototype

```
void cv::Mat::push_back(const Mat & m)
```

Комментарий исходника

```
@overload
@param m Added line(s).
```

<a id="sym-708049"></a>

## cv::Mat::pop_back

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1580 · prototype

```
void cv::Mat::pop_back(size_t nelems=1)
```

Комментарий исходника

```
@brief Removes elements from the bottom of the matrix.

The method removes one or more rows from the bottom of the matrix.
@param nelems Number of removed rows. If it is greater than the total number of rows, an exception
is thrown.
```

<a id="sym-708050"></a>

## cv::Mat::locateROI

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1593 · prototype

```
void cv::Mat::locateROI(Size & wholeSize,Point & ofs) const
```

Комментарий исходника

```
@brief Locates the matrix header within a parent matrix.

After you extracted a submatrix from a matrix using Mat::row, Mat::col, Mat::rowRange,
Mat::colRange, and others, the resultant submatrix points just to the part of the original big
matrix. However, each submatrix contains information (represented by datastart and dataend
fields) that helps reconstruct the original matrix size and the position of the extracted
submatrix within the original matrix. The method locateROI does exactly that.
@param wholeSize Output parameter that contains the size of the whole matrix containing *this*
as a part.
@param ofs Output parameter that contains an offset of *this* inside the whole matrix.
```

<a id="sym-708051"></a>

## cv::Mat::adjustROI

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1622 · prototype

```
Mat & cv::Mat::adjustROI(int dtop,int dbottom,int dleft,int dright)
```

Комментарий исходника

```
@brief Adjusts a submatrix size and position within the parent matrix.

The method is complimentary to Mat::locateROI . The typical use of these functions is to determine
the submatrix position within the parent matrix and then shift the position somehow. Typically, it
can be required for filtering operations when pixels outside of the ROI should be taken into
account. When all the method parameters are positive, the ROI needs to grow in all directions by the
specified amount, for example:
@code
A.adjustROI(2, 2, 2, 2);
@endcode
In this example, the matrix size is increased by 4 elements in each direction. The matrix is shifted
by 2 elements to the left and 2 elements up, which brings in all the necessary pixels for the
filtering with the 5x5 kernel.

adjustROI forces the adjusted ROI to be inside of the parent matrix that is boundaries of the
adjusted ROI are constrained by boundaries of the parent matrix. For example, if the submatrix A is
located in the first row of a parent matrix and you called A.adjustROI(2, 2, 2, 2) then A will not
be increased in the upward direction.

The function is used internally by the OpenCV filtering functions, like filter2D , morphological
operations, and so on.
@param dtop Shift of the top submatrix boundary upwards.
@param dbottom Shift of the bottom submatrix boundary downwards.
@param dleft Shift of the left submatrix boundary to the left.
@param dright Shift of the right submatrix boundary to the right.
@sa copyMakeBorder
```

<a id="sym-708052"></a>

## cv::Mat::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1635 · prototype

```
Mat cv::Mat::operator ()(Range rowRange,Range colRange) const
```

[Разбор связанной реализации](symbols-0709.md#sym-708753)

Комментарий исходника

```
@brief Extracts a rectangular submatrix.

The operators make a new header for the specified sub-array of \*this . They are the most
generalized forms of Mat::row, Mat::col, Mat::rowRange, and Mat::colRange . For example,
`A(Range(0, 10), Range::all())` is equivalent to `A.rowRange(0, 10)`. Similarly to all of the above,
the operators are O(1) operations, that is, no matrix data is copied.
@param rowRange Start and end row of the extracted submatrix. The upper boundary is not included. To
select all the rows, use Range::all().
@param colRange Start and end column of the extracted submatrix. The upper boundary is not included.
To select all the columns, use Range::all().
```

<a id="sym-708053"></a>

## cv::Mat::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1640 · prototype

```
Mat cv::Mat::operator ()(const Rect & roi) const
```

[Разбор связанной реализации](symbols-0709.md#sym-708754)

Комментарий исходника

```
@overload
@param roi Extracted submatrix specified as a rectangle.
```

<a id="sym-708054"></a>

## cv::Mat::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1645 · prototype

```
Mat cv::Mat::operator ()(const Range * ranges) const
```

[Разбор связанной реализации](symbols-0709.md#sym-708755)

Комментарий исходника

```
@overload
@param ranges Array of selected ranges along each array dimension.
```

<a id="sym-708055"></a>

## cv::Mat::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1650 · prototype

```
Mat cv::Mat::operator ()(const std::vector<Range> & ranges) const
```

[Разбор связанной реализации](symbols-0709.md#sym-708756)

Комментарий исходника

```
@overload
@param ranges Array of selected ranges along each array dimension.
```

<a id="sym-708056"></a>

## cv::Mat::operator std::vector<_Tp>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1652 · prototype

```
cv::Mat::operator std::vector<_Tp>() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708806)

<a id="sym-708057"></a>

## cv::Mat::operator Vec<_Tp,n>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1653 · prototype

```
cv::Mat::operator Vec<_Tp,n>() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708808)

<a id="sym-708058"></a>

## cv::Mat::operator Matx<_Tp,m,n>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1654 · prototype

```
cv::Mat::operator Matx<_Tp,m,n>() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708809)

<a id="sym-708059"></a>

## cv::Mat::operator std::array<_Tp,_Nm>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1656 · prototype

```
cv::Mat::operator std::array<_Tp,_Nm>() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708807)

<a id="sym-708060"></a>

## cv::Mat::isContinuous

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1732 · prototype

```
bool cv::Mat::isContinuous() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708757)

Комментарий исходника

```
@brief Reports whether the matrix is continuous or not.

The method returns true if the matrix elements are stored continuously without gaps at the end of
each row. Otherwise, it returns false. Obviously, 1x1 or 1xN matrices are always continuous.
Matrices created with Mat::create are always continuous. But if you extract a part of the matrix
using Mat::col, Mat::diag, and so on, or constructed a matrix header for externally allocated data,
such matrices may no longer have this property.

The continuity flag is stored as a bit in the Mat::flags field and is computed automatically when
you construct a matrix header. Thus, the continuity check is a very fast operation, though
theoretically it could be done as follows:
@code
// alternative implementation of Mat::isContinuous()
bool myCheckMatContinuity(const Mat& m)
{
//return (m.flags & Mat::CONTINUOUS_FLAG) != 0;
return m.rows == 1 || m.step == m.cols*m.elemSize();
}
@endcode
The method is used in quite a few of OpenCV functions. The point is that element-wise operations
(such as arithmetic and logical operations, math functions, alpha blending, color space
transformations, and others) do not depend on the image geometry. Thus, if all the input and output
arrays are continuous, the functions can process them as very long single-row vectors. The example
below illustrates how an alpha-blending function can be implemented:
@code
template<typename T>
void alphaBlendRGBA(const Mat& src1, const Mat& src2, Mat& dst)
{
const float alpha_scale = (float)std::numeric_limits<T>::max(),
inv_scale = 1.f/alpha_scale;

CV_Assert( src1.type() == src2.type() &&
src1.type() == CV_MAKETYPE(traits::Depth<T>::value, 4) &&
src1.size() == src2.size());
Size size = src1.size();
dst.create(size, src1.type());

// here is the idiom: check the arrays for continuity and,
// if this is the case,
// treat the arrays as 1D vectors
if( src1.isContinuous() && src2.isContinuous() && dst.isContinuous() )
{
size.width *= size.height;
size.height = 1;
}
size.width *= 4;

for( int i = 0; i < size.height; i++ )
{
// when the arrays are continuous,
// the outer loop is executed only once
const T* ptr1 = src1.ptr<T>(i);
const T* ptr2 = src2.ptr<T>(i);
T* dptr = dst.ptr<T>(i);

for( int j = 0; j < size.width; j += 4 )
{
float alpha = ptr1[j+3]*inv_scale, beta = ptr2[j+3]*inv_scale;
dptr[j] = saturate_cast<T>(ptr1[j]*alpha + ptr2[j]*beta);
dptr[j+1] = saturate_cast<T>(ptr1[j+1]*alpha + ptr2[j+1]*beta);
dptr[j+2] = saturate_cast<T>(ptr1[j+2]*alpha + ptr2[j+2]*beta);
dptr[j+3] = saturate_cast<T>((1 - (1-alpha)*(1-beta))*alpha_scale);
}
}
}
@endcode
This approach, while being very simple, can boost the performance of a simple element-operation by
10-20 percents, especially if the image is rather small and the operation is quite simple.

Another OpenCV idiom in this function, a call of Mat::create for the destination array, that
allocates the destination array unless it already has the proper size and type. And while the newly
allocated arrays are always continuous, you still need to check the destination array because
Mat::create does not always allocate a new matrix.
```

<a id="sym-708061"></a>

## cv::Mat::isSubmatrix

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1735 · prototype

```
bool cv::Mat::isSubmatrix() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708758)

Комментарий исходника

```
! returns true if the matrix is a submatrix of another matrix
```

<a id="sym-708062"></a>

## cv::Mat::elemSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1742 · prototype

```
size_t cv::Mat::elemSize() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708759)

Комментарий исходника

```
@brief Returns the matrix element size in bytes.

The method returns the matrix element size in bytes. For example, if the matrix type is CV_16SC3 ,
the method returns 3\*sizeof(short) or 6.
```

<a id="sym-708063"></a>

## cv::Mat::elemSize1

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1749 · prototype

```
size_t cv::Mat::elemSize1() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708760)

Комментарий исходника

```
@brief Returns the size of each matrix element channel in bytes.

The method returns the matrix element channel size in bytes, that is, it ignores the number of
channels. For example, if the matrix type is CV_16SC3 , the method returns sizeof(short) or 2.
```

<a id="sym-708064"></a>

## cv::Mat::type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1756 · prototype

```
int cv::Mat::type() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708761)

Комментарий исходника

```
@brief Returns the type of a matrix element.

The method returns a matrix element type. This is an identifier compatible with the CvMat type
system, like CV_16SC3 or 16-bit signed 3-channel array, and so on.
```

<a id="sym-708065"></a>

## cv::Mat::depth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1771 · prototype

```
int cv::Mat::depth() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708762)

Комментарий исходника

```
@brief Returns the depth of a matrix element.

The method returns the identifier of the matrix element depth (the type of each individual channel).
For example, for a 16-bit signed element array, the method returns CV_16S . A complete list of
matrix types contains the following values:
-   CV_8U - 8-bit unsigned integers ( 0..255 )
-   CV_8S - 8-bit signed integers ( -128..127 )
-   CV_16U - 16-bit unsigned integers ( 0..65535 )
-   CV_16S - 16-bit signed integers ( -32768..32767 )
-   CV_32S - 32-bit signed integers ( -2147483648..2147483647 )
-   CV_32F - 32-bit floating-point numbers ( -FLT_MAX..FLT_MAX, INF, NAN )
-   CV_64F - 64-bit floating-point numbers ( -DBL_MAX..DBL_MAX, INF, NAN )
```

<a id="sym-708066"></a>

## cv::Mat::channels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1777 · prototype

```
int cv::Mat::channels() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708763)

Комментарий исходника

```
@brief Returns the number of matrix channels.

The method returns the number of matrix channels.
```

<a id="sym-708067"></a>

## cv::Mat::step1

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1784 · prototype

```
size_t cv::Mat::step1(int i=0) const
```

Комментарий исходника

```
@brief Returns a normalized step.

The method returns a matrix step divided by Mat::elemSize1() . It can be useful to quickly access an
arbitrary matrix element.
```

<a id="sym-708068"></a>

## cv::Mat::empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1791 · prototype

```
bool cv::Mat::empty() const
```

Комментарий исходника

```
@brief Returns true if the array has no elements.

The method returns true if Mat::total() is 0 or if Mat::data is NULL. Because of pop_back() and
resize() methods `M.total() == 0` does not imply that `M.data == NULL`.
```

<a id="sym-708069"></a>

## cv::Mat::total

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1798 · prototype

```
size_t cv::Mat::total() const
```

Комментарий исходника

```
@brief Returns the total number of array elements.

The method returns the number of array elements (a number of pixels if the array represents an
image).
```

<a id="sym-708070"></a>

## cv::Mat::total

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1804 · prototype

```
size_t cv::Mat::total(int startDim,int endDim=INT_MAX) const
```

Комментарий исходника

```
@brief Returns the total number of array elements.

The method returns the number of elements within a certain sub-array slice with startDim <= dim < endDim
```

<a id="sym-708071"></a>

## cv::Mat::checkVector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1827 · prototype

```
int cv::Mat::checkVector(int elemChannels,int depth=-1,bool requireContinuous=true) const
```

Комментарий исходника

```
@param elemChannels Number of channels or number of columns the matrix should have.
                    For a 2-D matrix, when the matrix has only 1 column, then it should have
                    elemChannels channels; When the matrix has only 1 channel,
                    then it should have elemChannels columns.
                    For a 3-D matrix, it should have only one channel. Furthermore,
                    if the number of planes is not one, then the number of rows
                    within every plane has to be 1; if the number of rows within
                    every plane is not 1, then the number of planes has to be 1.
@param depth The depth the matrix should have. Set it to -1 when any depth is fine.
@param requireContinuous Set it to true to require the matrix to be continuous
@return -1 if the requirement is not satisfied.
        Otherwise, it returns the number of elements in the matrix. Note
        that an element may have multiple channels.

The following code demonstrates its usage for a 2-d matrix:
@snippet snippets/core_mat_checkVector.cpp example-2d

The following code demonstrates its usage for a 3-d matrix:
@snippet snippets/core_mat_checkVector.cpp example-3d
```

<a id="sym-708072"></a>

## cv::Mat::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1835 · prototype

```
uchar * cv::Mat::ptr(int i0=0)
```

[Разбор связанной реализации](symbols-0709.md#sym-708764)

Комментарий исходника

```
@brief Returns a pointer to the specified matrix row.

The methods return `uchar*` or typed pointer to the specified matrix row. See the sample in
Mat::isContinuous to know how to use these methods.
@param i0 A 0-based row index.
```

<a id="sym-708073"></a>

## cv::Mat::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1837 · prototype

```
const uchar * cv::Mat::ptr(int i0=0) const
```

[Разбор связанной реализации](symbols-0709.md#sym-708765)

Комментарий исходника

```
@overload
```

<a id="sym-708074"></a>

## cv::Mat::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1843 · prototype

```
uchar * cv::Mat::ptr(int row,int col)
```

[Разбор связанной реализации](symbols-0709.md#sym-708768)

Комментарий исходника

```
@overload
@param row Index along the dimension 0
@param col Index along the dimension 1
```

<a id="sym-708075"></a>

## cv::Mat::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1848 · prototype

```
const uchar * cv::Mat::ptr(int row,int col) const
```

[Разбор связанной реализации](symbols-0709.md#sym-708769)

Комментарий исходника

```
@overload
@param row Index along the dimension 0
@param col Index along the dimension 1
```

<a id="sym-708076"></a>

## cv::Mat::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1851 · prototype

```
uchar * cv::Mat::ptr(int i0,int i1,int i2)
```

[Разбор связанной реализации](symbols-0709.md#sym-708772)

Комментарий исходника

```
@overload
```

<a id="sym-708077"></a>

## cv::Mat::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1853 · prototype

```
const uchar * cv::Mat::ptr(int i0,int i1,int i2) const
```

[Разбор связанной реализации](symbols-0709.md#sym-708773)

Комментарий исходника

```
@overload
```

<a id="sym-708078"></a>

## cv::Mat::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1856 · prototype

```
uchar * cv::Mat::ptr(const int * idx)
```

[Разбор связанной реализации](symbols-0709.md#sym-708776)

Комментарий исходника

```
@overload
```

<a id="sym-708079"></a>

## cv::Mat::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1858 · prototype

```
const uchar * cv::Mat::ptr(const int * idx) const
```

[Разбор связанной реализации](symbols-0709.md#sym-708777)

Комментарий исходника

```
@overload
```

<a id="sym-708080"></a>

## cv::Mat::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1860 · prototype

```
uchar * cv::Mat::ptr(const Vec<int,n> & idx)
```

[Разбор связанной реализации](symbols-0709.md#sym-708780)

Комментарий исходника

```
@overload
```

<a id="sym-708081"></a>

## cv::Mat::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1862 · prototype

```
const uchar * cv::Mat::ptr(const Vec<int,n> & idx) const
```

[Разбор связанной реализации](symbols-0709.md#sym-708781)

Комментарий исходника

```
@overload
```

<a id="sym-708082"></a>

## cv::Mat::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1865 · prototype

```
_Tp * cv::Mat::ptr(int i0=0)
```

[Разбор связанной реализации](symbols-0709.md#sym-708766)

Комментарий исходника

```
@overload
```

<a id="sym-708083"></a>

## cv::Mat::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1867 · prototype

```
const _Tp * cv::Mat::ptr(int i0=0) const
```

[Разбор связанной реализации](symbols-0709.md#sym-708767)

Комментарий исходника

```
@overload
```

<a id="sym-708084"></a>

## cv::Mat::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1872 · prototype

```
_Tp * cv::Mat::ptr(int row,int col)
```

[Разбор связанной реализации](symbols-0709.md#sym-708770)

Комментарий исходника

```
@overload
@param row Index along the dimension 0
@param col Index along the dimension 1
```

<a id="sym-708085"></a>

## cv::Mat::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1877 · prototype

```
const _Tp * cv::Mat::ptr(int row,int col) const
```

[Разбор связанной реализации](symbols-0709.md#sym-708771)

Комментарий исходника

```
@overload
@param row Index along the dimension 0
@param col Index along the dimension 1
```

<a id="sym-708086"></a>

## cv::Mat::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1879 · prototype

```
_Tp * cv::Mat::ptr(int i0,int i1,int i2)
```

[Разбор связанной реализации](symbols-0709.md#sym-708774)

Комментарий исходника

```
@overload
```

<a id="sym-708087"></a>

## cv::Mat::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1881 · prototype

```
const _Tp * cv::Mat::ptr(int i0,int i1,int i2) const
```

[Разбор связанной реализации](symbols-0709.md#sym-708775)

Комментарий исходника

```
@overload
```

<a id="sym-708088"></a>

## cv::Mat::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1883 · prototype

```
_Tp * cv::Mat::ptr(const int * idx)
```

[Разбор связанной реализации](symbols-0709.md#sym-708778)

Комментарий исходника

```
@overload
```

<a id="sym-708089"></a>

## cv::Mat::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1885 · prototype

```
const _Tp * cv::Mat::ptr(const int * idx) const
```

[Разбор связанной реализации](symbols-0709.md#sym-708779)

Комментарий исходника

```
@overload
```

<a id="sym-708090"></a>

## cv::Mat::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1887 · prototype

```
_Tp * cv::Mat::ptr(const Vec<int,n> & idx)
```

[Разбор связанной реализации](symbols-0709.md#sym-708782)

Комментарий исходника

```
@overload
```

<a id="sym-708091"></a>

## cv::Mat::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1889 · prototype

```
const _Tp * cv::Mat::ptr(const Vec<int,n> & idx) const
```

[Разбор связанной реализации](symbols-0709.md#sym-708783)

Комментарий исходника

```
@overload
```

<a id="sym-708092"></a>

## cv::Mat::at

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1921 · prototype

```
_Tp & cv::Mat::at(int i0=0)
```

[Разбор связанной реализации](symbols-0709.md#sym-708788)

Комментарий исходника

```
@brief Returns a reference to the specified array element.

The template methods return a reference to the specified array element. For the sake of higher
performance, the index range checks are only performed in the Debug configuration.

Note that the variants with a single index (i) can be used to access elements of single-row or
single-column 2-dimensional arrays. That is, if, for example, A is a 1 x N floating-point matrix and
B is an M x 1 integer matrix, you can simply write `A.at<float>(k+4)` and `B.at<int>(2*i+1)`
instead of `A.at<float>(0,k+4)` and `B.at<int>(2*i+1,0)`, respectively.

The example below initializes a Hilbert matrix:
@code
Mat H(100, 100, CV_64F);
for(int i = 0; i < H.rows; i++)
for(int j = 0; j < H.cols; j++)
H.at<double>(i,j)=1./(i+j+1);
@endcode

Keep in mind that the size identifier used in the at operator cannot be chosen at random. It depends
on the image from which you are trying to retrieve the data. The table below gives a better insight in this:
- If matrix is of type `CV_8U` then use `Mat.at<uchar>(y,x)`.
- If matrix is of type `CV_8S` then use `Mat.at<schar>(y,x)`.
- If matrix is of type `CV_16U` then use `Mat.at<ushort>(y,x)`.
- If matrix is of type `CV_16S` then use `Mat.at<short>(y,x)`.
- If matrix is of type `CV_32S`  then use `Mat.at<int>(y,x)`.
- If matrix is of type `CV_32F`  then use `Mat.at<float>(y,x)`.
- If matrix is of type `CV_64F` then use `Mat.at<double>(y,x)`.

@param i0 Index along the dimension 0
```

<a id="sym-708093"></a>

## cv::Mat::at

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1925 · prototype

```
const _Tp & cv::Mat::at(int i0=0) const
```

[Разбор связанной реализации](symbols-0709.md#sym-708789)

Комментарий исходника

```
@overload
@param i0 Index along the dimension 0
```

<a id="sym-708094"></a>

## cv::Mat::at

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1930 · prototype

```
_Tp & cv::Mat::at(int row,int col)
```

[Разбор связанной реализации](symbols-0709.md#sym-708784)

Комментарий исходника

```
@overload
@param row Index along the dimension 0
@param col Index along the dimension 1
```

<a id="sym-708095"></a>

## cv::Mat::at

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1935 · prototype

```
const _Tp & cv::Mat::at(int row,int col) const
```

[Разбор связанной реализации](symbols-0709.md#sym-708785)

Комментарий исходника

```
@overload
@param row Index along the dimension 0
@param col Index along the dimension 1
```

<a id="sym-708096"></a>

## cv::Mat::at

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1942 · prototype

```
_Tp & cv::Mat::at(int i0,int i1,int i2)
```

[Разбор связанной реализации](symbols-0709.md#sym-708790)

Комментарий исходника

```
@overload
@param i0 Index along the dimension 0
@param i1 Index along the dimension 1
@param i2 Index along the dimension 2
```

<a id="sym-708097"></a>

## cv::Mat::at

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1948 · prototype

```
const _Tp & cv::Mat::at(int i0,int i1,int i2) const
```

[Разбор связанной реализации](symbols-0709.md#sym-708791)

Комментарий исходника

```
@overload
@param i0 Index along the dimension 0
@param i1 Index along the dimension 1
@param i2 Index along the dimension 2
```

<a id="sym-708098"></a>

## cv::Mat::at

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1953 · prototype

```
_Tp & cv::Mat::at(const int * idx)
```

[Разбор связанной реализации](symbols-0709.md#sym-708792)

Комментарий исходника

```
@overload
@param idx Array of Mat::dims indices.
```

<a id="sym-708099"></a>

## cv::Mat::at

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1957 · prototype

```
const _Tp & cv::Mat::at(const int * idx) const
```

[Разбор связанной реализации](symbols-0709.md#sym-708793)

Комментарий исходника

```
@overload
@param idx Array of Mat::dims indices.
```

<a id="sym-708100"></a>

## cv::Mat::at

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1960 · prototype

```
_Tp & cv::Mat::at(const Vec<int,n> & idx)
```

[Разбор связанной реализации](symbols-0709.md#sym-708794)

Комментарий исходника

```
@overload
```

<a id="sym-708101"></a>

## cv::Mat::at

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1962 · prototype

```
const _Tp & cv::Mat::at(const Vec<int,n> & idx) const
```

[Разбор связанной реализации](symbols-0709.md#sym-708795)

Комментарий исходника

```
@overload
```

<a id="sym-708102"></a>

## cv::Mat::at

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1968 · prototype

```
_Tp & cv::Mat::at(Point pt)
```

[Разбор связанной реализации](symbols-0709.md#sym-708786)

Комментарий исходника

```
@overload
special versions for 2D arrays (especially convenient for referencing image pixels)
@param pt Element position specified as Point(j,i) .
```

<a id="sym-708103"></a>

## cv::Mat::at

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1973 · prototype

```
const _Tp & cv::Mat::at(Point pt) const
```

[Разбор связанной реализации](symbols-0709.md#sym-708787)

Комментарий исходника

```
@overload
special versions for 2D arrays (especially convenient for referencing image pixels)
@param pt Element position specified as Point(j,i) .
```

<a id="sym-708104"></a>

## cv::Mat::begin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2011 · prototype

```
MatIterator_<_Tp> cv::Mat::begin()
```

[Разбор связанной реализации](symbols-0709.md#sym-708800)

Комментарий исходника

```
@brief Returns the matrix iterator and sets it to the first matrix element.

The methods return the matrix read-only or read-write iterators. The use of matrix iterators is very
similar to the use of bi-directional STL iterators. In the example below, the alpha blending
function is rewritten using the matrix iterators:
@code
template<typename T>
void alphaBlendRGBA(const Mat& src1, const Mat& src2, Mat& dst)
{
typedef Vec<T, 4> VT;

const float alpha_scale = (float)std::numeric_limits<T>::max(),
inv_scale = 1.f/alpha_scale;

CV_Assert( src1.type() == src2.type() &&
src1.type() == traits::Type<VT>::value &&
src1.size() == src2.size());
Size size = src1.size();
dst.create(size, src1.type());

MatConstIterator_<VT> it1 = src1.begin<VT>(), it1_end = src1.end<VT>();
MatConstIterator_<VT> it2 = src2.begin<VT>();
MatIterator_<VT> dst_it = dst.begin<VT>();

for( ; it1 != it1_end; ++it1, ++it2, ++dst_it )
{
VT pix1 = *it1, pix2 = *it2;
float alpha = pix1[3]*inv_scale, beta = pix2[3]*inv_scale;
dst_it = VT(saturate_cast<T>(pix1[0]*alpha + pix2[0]*beta),
saturate_cast<T>(pix1[1]*alpha + pix2[1]*beta),
saturate_cast<T>(pix1[2]*alpha + pix2[2]*beta),
saturate_cast<T>((1 - (1-alpha)*(1-beta))*alpha_scale));
}
}
@endcode
```

<a id="sym-708105"></a>

## cv::Mat::begin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2012 · prototype

```
MatConstIterator_<_Tp> cv::Mat::begin() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708796)

Комментарий исходника

```
@brief Returns the matrix iterator and sets it to the first matrix element.

The methods return the matrix read-only or read-write iterators. The use of matrix iterators is very
similar to the use of bi-directional STL iterators. In the example below, the alpha blending
function is rewritten using the matrix iterators:
@code
template<typename T>
void alphaBlendRGBA(const Mat& src1, const Mat& src2, Mat& dst)
{
typedef Vec<T, 4> VT;

const float alpha_scale = (float)std::numeric_limits<T>::max(),
inv_scale = 1.f/alpha_scale;

CV_Assert( src1.type() == src2.type() &&
src1.type() == traits::Type<VT>::value &&
src1.size() == src2.size());
Size size = src1.size();
dst.create(size, src1.type());

MatConstIterator_<VT> it1 = src1.begin<VT>(), it1_end = src1.end<VT>();
MatConstIterator_<VT> it2 = src2.begin<VT>();
MatIterator_<VT> dst_it = dst.begin<VT>();

for( ; it1 != it1_end; ++it1, ++it2, ++dst_it )
{
VT pix1 = *it1, pix2 = *it2;
float alpha = pix1[3]*inv_scale, beta = pix2[3]*inv_scale;
dst_it = VT(saturate_cast<T>(pix1[0]*alpha + pix2[0]*beta),
saturate_cast<T>(pix1[1]*alpha + pix2[1]*beta),
saturate_cast<T>(pix1[2]*alpha + pix2[2]*beta),
saturate_cast<T>((1 - (1-alpha)*(1-beta))*alpha_scale));
}
}
@endcode
```

<a id="sym-708106"></a>

## cv::Mat::rbegin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2016 · prototype

```
std::reverse_iterator<MatIterator_<_Tp>> cv::Mat::rbegin()
```

[Разбор связанной реализации](symbols-0709.md#sym-708801)

Комментарий исходника

```
@brief Same as begin() but for inverse traversal
```

<a id="sym-708107"></a>

## cv::Mat::rbegin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2017 · prototype

```
std::reverse_iterator<MatConstIterator_<_Tp>> cv::Mat::rbegin() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708797)

Комментарий исходника

```
@brief Same as begin() but for inverse traversal
```

<a id="sym-708108"></a>

## cv::Mat::end

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2024 · prototype

```
MatIterator_<_Tp> cv::Mat::end()
```

[Разбор связанной реализации](symbols-0709.md#sym-708802)

Комментарий исходника

```
@brief Returns the matrix iterator and sets it to the after-last matrix element.

The methods return the matrix read-only or read-write iterators, set to the point following the last
matrix element.
```

<a id="sym-708109"></a>

## cv::Mat::end

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2025 · prototype

```
MatConstIterator_<_Tp> cv::Mat::end() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708798)

Комментарий исходника

```
@brief Returns the matrix iterator and sets it to the after-last matrix element.

The methods return the matrix read-only or read-write iterators, set to the point following the last
matrix element.
```

<a id="sym-708110"></a>

## cv::Mat::rend

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2029 · prototype

```
std::reverse_iterator<MatIterator_<_Tp>> cv::Mat::rend()
```

[Разбор связанной реализации](symbols-0709.md#sym-708803)

Комментарий исходника

```
@brief Same as end() but for inverse traversal
```

<a id="sym-708111"></a>

## cv::Mat::rend

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2030 · prototype

```
std::reverse_iterator<MatConstIterator_<_Tp>> cv::Mat::rend() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708799)

Комментарий исходника

```
@brief Same as end() but for inverse traversal
```

<a id="sym-708112"></a>

## cv::Mat::forEach

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2087 · prototype

```
void cv::Mat::forEach(const Functor & operation)
```

[Разбор связанной реализации](symbols-0709.md#sym-708804)

Комментарий исходника

```
@brief Runs the given functor over all matrix elements in parallel.

The operation passed as argument has to be a function pointer, a function object or a lambda(C++11).

Example 1. All of the operations below put 0xFF the first channel of all matrix elements:
@code
Mat image(1920, 1080, CV_8UC3);
typedef cv::Point3_<uint8_t> Pixel;

// first. raw pointer access.
for (int r = 0; r < image.rows; ++r) {
Pixel* ptr = image.ptr<Pixel>(r, 0);
const Pixel* ptr_end = ptr + image.cols;
for (; ptr != ptr_end; ++ptr) {
ptr->x = 255;
}
}

// Using MatIterator. (Simple but there are a Iterator's overhead)
for (Pixel &p : cv::Mat_<Pixel>(image)) {
p.x = 255;
}

// Parallel execution with function object.
struct Operator {
void operator ()(Pixel &pixel, const int * position) {
pixel.x = 255;
}
};
image.forEach<Pixel>(Operator());

// Parallel execution using C++11 lambda.
image.forEach<Pixel>([](Pixel &p, const int * position) -> void {
p.x = 255;
});
@endcode
Example 2. Using the pixel's position:
@code
// Creating 3D matrix (255 x 255 x 255) typed uint8_t
// and initialize all elements by the value which equals elements position.
// i.e. pixels (x,y,z) = (1,2,3) is (b,g,r) = (1,2,3).

int sizes[] = { 255, 255, 255 };
typedef cv::Point3_<uint8_t> Pixel;

Mat_<Pixel> image = Mat::zeros(3, sizes, CV_8UC3);

image.forEach<Pixel>([&](Pixel& pixel, const int position[]) -> void {
pixel.x = position[0];
pixel.y = position[1];
pixel.z = position[2];
});
@endcode
```

<a id="sym-708113"></a>

## cv::Mat::forEach

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2089 · prototype

```
void cv::Mat::forEach(const Functor & operation) const
```

[Разбор связанной реализации](symbols-0709.md#sym-708805)

Комментарий исходника

```
@overload
```

<a id="sym-708114"></a>

## cv::Mat::Mat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2091 · prototype

```
cv::Mat::Mat(Mat && m)
```

Вхождение вызова · строки 2091–2091

```
2091 В теле другой функции вызывается Mat(Mat&& m). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-708115"></a>

## cv::Mat::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2092 · prototype

```
Mat & cv::Mat::operator =(Mat && m)
```

Реализация для этой записи пока не установлена.

<a id="sym-708116"></a>

## cv::Mat::getStdAllocator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2119 · prototype

```
MatAllocator * cv::Mat::getStdAllocator()
```

Комментарий исходника

```
! and the standard allocator
```

<a id="sym-708117"></a>

## cv::Mat::getDefaultAllocator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2120 · prototype

```
MatAllocator * cv::Mat::getDefaultAllocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-708118"></a>

## cv::Mat::setDefaultAllocator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2121 · prototype

```
void cv::Mat::setDefaultAllocator(MatAllocator * allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-708119"></a>

## cv::Mat::updateContinuityFlag

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2124 · prototype

```
void cv::Mat::updateContinuityFlag()
```

Комментарий исходника

```
! internal use method: updates the continuity flag
```

<a id="sym-708120"></a>

## cv::Mat::forEach_impl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2133 · prototype

```
void cv::Mat::forEach_impl(const Functor & operation)
```

[Разбор связанной реализации](symbols-0712.md#sym-711170)

<a id="sym-708121"></a>

## cv::Mat_::Mat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2209 · prototype

```
cv::Mat_::Mat_(int _rows,int _cols)
```

[Разбор связанной реализации](symbols-0709.md#sym-708828)

Комментарий исходника

```
! equivalent to Mat(_rows, _cols, DataType<_Tp>::type)
```

<a id="sym-708122"></a>

## cv::Mat_::Mat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2211 · prototype

```
cv::Mat_::Mat_(int _rows,int _cols,const _Tp & value)
```

[Разбор связанной реализации](symbols-0709.md#sym-708829)

Комментарий исходника

```
! constructor that sets each matrix element to specified value
```

<a id="sym-708123"></a>

## cv::Mat_::Mat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2213 · prototype

```
cv::Mat_::Mat_(Size _size)
```

[Разбор связанной реализации](symbols-0709.md#sym-708830)

Комментарий исходника

```
! equivalent to Mat(_size, DataType<_Tp>::type)
```

<a id="sym-708124"></a>

## cv::Mat_::Mat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2215 · prototype

```
cv::Mat_::Mat_(Size _size,const _Tp & value)
```

[Разбор связанной реализации](symbols-0709.md#sym-708831)

Комментарий исходника

```
! constructor that sets each matrix element to specified value
```

<a id="sym-708125"></a>

## cv::Mat_::Mat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2217 · prototype

```
cv::Mat_::Mat_(int _ndims,const int * _sizes)
```

[Разбор связанной реализации](symbols-0709.md#sym-708832)

Комментарий исходника

```
! n-dim array constructor
```

<a id="sym-708126"></a>

## cv::Mat_::Mat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2219 · prototype

```
cv::Mat_::Mat_(int _ndims,const int * _sizes,const _Tp & value)
```

[Разбор связанной реализации](symbols-0709.md#sym-708833)

Комментарий исходника

```
! n-dim array constructor that sets each matrix element to specified value
```

<a id="sym-708127"></a>

## cv::Mat_::Mat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2221 · prototype

```
cv::Mat_::Mat_(const Mat & m)
```

[Разбор связанной реализации](symbols-0709.md#sym-708837)

Комментарий исходника

```
! copy/conversion constructor. If m is of different type, it's converted
```

<a id="sym-708128"></a>

## cv::Mat_::Mat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2223 · prototype

```
cv::Mat_::Mat_(const Mat_ & m)
```

[Разбор связанной реализации](symbols-0709.md#sym-708838)

Комментарий исходника

```
! copy constructor
```

<a id="sym-708129"></a>

## cv::Mat_::Mat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2225 · prototype

```
cv::Mat_::Mat_(int _rows,int _cols,_Tp * _data,size_t _step=AUTO_STEP)
```

[Разбор связанной реализации](symbols-0709.md#sym-708839)

Комментарий исходника

```
! constructs a matrix on top of user-allocated data. step is in bytes(!!!), regardless of the type
```

<a id="sym-708130"></a>

## cv::Mat_::Mat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2227 · prototype

```
cv::Mat_::Mat_(int _ndims,const int * _sizes,_Tp * _data,const size_t * _steps=0)
```

[Разбор связанной реализации](symbols-0709.md#sym-708834)

Комментарий исходника

```
! constructs n-dim matrix on top of user-allocated data. steps are in bytes(!!!), regardless of the type
```

<a id="sym-708131"></a>

## cv::Mat_::Mat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2229 · prototype

```
cv::Mat_::Mat_(const Mat_ & m,const Range & rowRange,const Range & colRange=Range::all ())
```

[Разбор связанной реализации](symbols-0709.md#sym-708840)

Комментарий исходника

```
! selects a submatrix
```

<a id="sym-708132"></a>

## cv::Mat_::Mat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2231 · prototype

```
cv::Mat_::Mat_(const Mat_ & m,const Rect & roi)
```

[Разбор связанной реализации](symbols-0709.md#sym-708841)

Комментарий исходника

```
! selects a submatrix
```

<a id="sym-708133"></a>

## cv::Mat_::Mat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2233 · prototype

```
cv::Mat_::Mat_(const Mat_ & m,const Range * ranges)
```

Употребления имени в той же области · [строка 1502](symbols-0709.md#sym-708860) · [строка 1508](symbols-0709.md#sym-708861) · [строка 1514](symbols-0709.md#sym-708862) · [строка 1520](symbols-0709.md#sym-708863)

Комментарий исходника

```
! selects a submatrix, n-dim version
```

<a id="sym-708134"></a>

## cv::Mat_::Mat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2235 · prototype

```
cv::Mat_::Mat_(const Mat_ & m,const std::vector<Range> & ranges)
```

Употребления имени в той же области · [строка 1502](symbols-0709.md#sym-708860) · [строка 1508](symbols-0709.md#sym-708861) · [строка 1514](symbols-0709.md#sym-708862) · [строка 1520](symbols-0709.md#sym-708863)

Комментарий исходника

```
! selects a submatrix, n-dim version
```

<a id="sym-708135"></a>

## cv::Mat_::Mat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2237 · prototype

```
cv::Mat_::Mat_(const MatExpr & e)
```

[Разбор связанной реализации](symbols-0710.md#sym-709070)

Комментарий исходника

```
! from a matrix expression
```

<a id="sym-708136"></a>

## cv::Mat_::Mat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2239 · prototype

```
cv::Mat_::Mat_(const std::vector<_Tp> & vec,bool copyData=false)
```

[Разбор связанной реализации](symbols-0709.md#sym-708847)

Комментарий исходника

```
! makes a matrix out of Vec, std::vector, Point_ or Point3_. The matrix will have a single column
```

<a id="sym-708137"></a>

## cv::Mat_::Mat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2240 · prototype

```
cv::Mat_::Mat_(const Vec<typename DataType<_Tp>::channel_type,n> & vec,bool copyData=true)
```

[Разбор связанной реализации](symbols-0709.md#sym-708842)

<a id="sym-708138"></a>

## cv::Mat_::Mat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2241 · prototype

```
cv::Mat_::Mat_(const Matx<typename DataType<_Tp>::channel_type,m,n> & mtx,bool copyData=true)
```

[Разбор связанной реализации](symbols-0709.md#sym-708843)

<a id="sym-708139"></a>

## cv::Mat_::Mat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2242 · prototype

```
cv::Mat_::Mat_(const Point_<typename DataType<_Tp>::channel_type> & pt,bool copyData=true)
```

[Разбор связанной реализации](symbols-0709.md#sym-708844)

<a id="sym-708140"></a>

## cv::Mat_::Mat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2243 · prototype

```
cv::Mat_::Mat_(const Point3_<typename DataType<_Tp>::channel_type> & pt,bool copyData=true)
```

[Разбор связанной реализации](symbols-0709.md#sym-708845)

<a id="sym-708141"></a>

## cv::Mat_::Mat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2244 · prototype

```
cv::Mat_::Mat_(const MatCommaInitializer_<_Tp> & commaInitializer)
```

[Разбор связанной реализации](symbols-0709.md#sym-708846)

<a id="sym-708142"></a>

## cv::Mat_::Mat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2246 · prototype

```
cv::Mat_::Mat_(std::initializer_list<_Tp> values)
```

[Разбор связанной реализации](symbols-0709.md#sym-708848)

<a id="sym-708143"></a>

## cv::Mat_::Mat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2247 · prototype

```
cv::Mat_::Mat_(const std::initializer_list<int> sizes,const std::initializer_list<_Tp> values)
```

[Разбор связанной реализации](symbols-0709.md#sym-708849)

<a id="sym-708144"></a>

## cv::Mat_::Mat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2249 · prototype

```
cv::Mat_::Mat_(const std::array<_Tp,_Nm> & arr,bool copyData=false)
```

[Разбор связанной реализации](symbols-0709.md#sym-708850)

<a id="sym-708145"></a>

## cv::Mat_::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2251 · prototype

```
Mat_ & cv::Mat_::operator =(const Mat & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-708146"></a>

## cv::Mat_::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2252 · prototype

```
Mat_ & cv::Mat_::operator =(const Mat_ & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-708147"></a>

## cv::Mat_::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2254 · prototype

```
Mat_ & cv::Mat_::operator =(const _Tp & s)
```

Комментарий исходника

```
! set all the elements to s.
```

<a id="sym-708148"></a>

## cv::Mat_::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2256 · prototype

```
Mat_ & cv::Mat_::operator =(const MatExpr & e)
```

Комментарий исходника

```
! assign a matrix expression
```

<a id="sym-708149"></a>

## cv::Mat_::begin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2259 · prototype

```
iterator cv::Mat_::begin()
```

Комментарий исходника

```
! iterators; they are smart enough to skip gaps in the end of rows
```

<a id="sym-708150"></a>

## cv::Mat_::end

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2260 · prototype

```
iterator cv::Mat_::end()
```

Реализация для этой записи пока не установлена.

<a id="sym-708151"></a>

## cv::Mat_::begin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2261 · prototype

```
const_iterator cv::Mat_::begin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-708152"></a>

## cv::Mat_::end

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2262 · prototype

```
const_iterator cv::Mat_::end() const
```

Реализация для этой записи пока не установлена.

<a id="sym-708153"></a>

## cv::Mat_::rbegin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2265 · prototype

```
std::reverse_iterator<iterator> cv::Mat_::rbegin()
```

Комментарий исходника

```
reverse iterators
```

<a id="sym-708154"></a>

## cv::Mat_::rend

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2266 · prototype

```
std::reverse_iterator<iterator> cv::Mat_::rend()
```

Реализация для этой записи пока не установлена.

<a id="sym-708155"></a>

## cv::Mat_::rbegin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2267 · prototype

```
std::reverse_iterator<const_iterator> cv::Mat_::rbegin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-708156"></a>

## cv::Mat_::rend

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2268 · prototype

```
std::reverse_iterator<const_iterator> cv::Mat_::rend() const
```

Реализация для этой записи пока не установлена.

<a id="sym-708157"></a>

## cv::Mat_::forEach

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2272 · prototype

```
void cv::Mat_::forEach(const Functor & operation)
```

[Разбор связанной реализации](symbols-0709.md#sym-708902)

Комментарий исходника

```
! template methods for for operation over all matrix elements.
the operations take care of skipping gaps in the end of rows (if any)
```

<a id="sym-708158"></a>

## cv::Mat_::forEach

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2273 · prototype

```
void cv::Mat_::forEach(const Functor & operation) const
```

[Разбор связанной реализации](symbols-0709.md#sym-708903)

Комментарий исходника

```
! template methods for for operation over all matrix elements.
the operations take care of skipping gaps in the end of rows (if any)
```

<a id="sym-708159"></a>

## cv::Mat_::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2276 · prototype

```
void cv::Mat_::create(int _rows,int _cols)
```

[Разбор связанной реализации](symbols-0709.md#sym-708854)

Комментарий исходника

```
! equivalent to Mat::create(_rows, _cols, DataType<_Tp>::type)
```

<a id="sym-708160"></a>

## cv::Mat_::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2278 · prototype

```
void cv::Mat_::create(Size _size)
```

[Разбор связанной реализации](symbols-0709.md#sym-708855)

Комментарий исходника

```
! equivalent to Mat::create(_size, DataType<_Tp>::type)
```

<a id="sym-708161"></a>

## cv::Mat_::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2280 · prototype

```
void cv::Mat_::create(int _ndims,const int * _sizes)
```

[Разбор связанной реализации](symbols-0709.md#sym-708856)

Комментарий исходника

```
! equivalent to Mat::create(_ndims, _sizes, DatType<_Tp>::type)
```

<a id="sym-708162"></a>

## cv::Mat_::release

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2282 · prototype

```
void cv::Mat_::release()
```

[Разбор связанной реализации](symbols-0709.md#sym-708857)

Комментарий исходника

```
! equivalent to Mat::release()
```

<a id="sym-708163"></a>

## cv::Mat_::cross

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2284 · prototype

```
Mat_ cv::Mat_::cross(const Mat_ & m) const
```

Комментарий исходника

```
! cross-product
```

<a id="sym-708164"></a>

## cv::Mat_::operator Mat_<T2>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2286 · prototype

```
cv::Mat_::operator Mat_<T2>() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708859)

Комментарий исходника

```
! data type conversion
```

<a id="sym-708165"></a>

## cv::Mat_::row

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2288 · prototype

```
Mat_ cv::Mat_::row(int y) const
```

Комментарий исходника

```
! overridden forms of Mat::row() etc.
```

<a id="sym-708166"></a>

## cv::Mat_::col

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2289 · prototype

```
Mat_ cv::Mat_::col(int x) const
```

Реализация для этой записи пока не установлена.

<a id="sym-708167"></a>

## cv::Mat_::diag

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2290 · prototype

```
Mat_ cv::Mat_::diag(int d=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-708168"></a>

## cv::Mat_::clone

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2291 · prototype

```
CV_NODISCARD_STD Mat_ cv::Mat_::clone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-708169"></a>

## cv::Mat_::elemSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2294 · prototype

```
size_t cv::Mat_::elemSize() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708864)

Комментарий исходника

```
! overridden forms of Mat::elemSize() etc.
```

<a id="sym-708170"></a>

## cv::Mat_::elemSize1

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2295 · prototype

```
size_t cv::Mat_::elemSize1() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708865)

<a id="sym-708171"></a>

## cv::Mat_::type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2296 · prototype

```
int cv::Mat_::type() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708866)

<a id="sym-708172"></a>

## cv::Mat_::depth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2297 · prototype

```
int cv::Mat_::depth() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708867)

<a id="sym-708173"></a>

## cv::Mat_::channels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2298 · prototype

```
int cv::Mat_::channels() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708868)

<a id="sym-708174"></a>

## cv::Mat_::step1

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2299 · prototype

```
size_t cv::Mat_::step1(int i=0) const
```

[Разбор связанной реализации](symbols-0709.md#sym-708870)

<a id="sym-708175"></a>

## cv::Mat_::stepT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2301 · prototype

```
size_t cv::Mat_::stepT(int i=0) const
```

[Разбор связанной реализации](symbols-0709.md#sym-708869)

Комментарий исходника

```
! returns step()/sizeof(_Tp)
```

<a id="sym-708176"></a>

## cv::Mat_::zeros

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2304 · prototype

```
CV_NODISCARD_STD MatExpr cv::Mat_::zeros(int rows,int cols)
```

Комментарий исходника

```
! overridden forms of Mat::zeros() etc. Data type is omitted, of course
```

<a id="sym-708177"></a>

## cv::Mat_::zeros

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2305 · prototype

```
CV_NODISCARD_STD MatExpr cv::Mat_::zeros(Size size)
```

Реализация для этой записи пока не установлена.

<a id="sym-708178"></a>

## cv::Mat_::zeros

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2306 · prototype

```
CV_NODISCARD_STD MatExpr cv::Mat_::zeros(int _ndims,const int * _sizes)
```

Реализация для этой записи пока не установлена.

<a id="sym-708179"></a>

## cv::Mat_::ones

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2307 · prototype

```
CV_NODISCARD_STD MatExpr cv::Mat_::ones(int rows,int cols)
```

Реализация для этой записи пока не установлена.

<a id="sym-708180"></a>

## cv::Mat_::ones

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2308 · prototype

```
CV_NODISCARD_STD MatExpr cv::Mat_::ones(Size size)
```

Реализация для этой записи пока не установлена.

<a id="sym-708181"></a>

## cv::Mat_::ones

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2309 · prototype

```
CV_NODISCARD_STD MatExpr cv::Mat_::ones(int _ndims,const int * _sizes)
```

Реализация для этой записи пока не установлена.

<a id="sym-708182"></a>

## cv::Mat_::eye

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2310 · prototype

```
CV_NODISCARD_STD MatExpr cv::Mat_::eye(int rows,int cols)
```

Реализация для этой записи пока не установлена.

<a id="sym-708183"></a>

## cv::Mat_::eye

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2311 · prototype

```
CV_NODISCARD_STD MatExpr cv::Mat_::eye(Size size)
```

Реализация для этой записи пока не установлена.

<a id="sym-708184"></a>

## cv::Mat_::adjustROI

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2314 · prototype

```
Mat_ & cv::Mat_::adjustROI(int dtop,int dbottom,int dleft,int dright)
```

Комментарий исходника

```
! some more overridden methods
```

<a id="sym-708185"></a>

## cv::Mat_::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2315 · prototype

```
Mat_ cv::Mat_::operator ()(const Range & rowRange,const Range & colRange) const
```

Реализация для этой записи пока не установлена.

<a id="sym-708186"></a>

## cv::Mat_::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2316 · prototype

```
Mat_ cv::Mat_::operator ()(const Rect & roi) const
```

Реализация для этой записи пока не установлена.

<a id="sym-708187"></a>

## cv::Mat_::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2317 · prototype

```
Mat_ cv::Mat_::operator ()(const Range * ranges) const
```

Реализация для этой записи пока не установлена.

<a id="sym-708188"></a>

## cv::Mat_::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2318 · prototype

```
Mat_ cv::Mat_::operator ()(const std::vector<Range> & ranges) const
```

Реализация для этой записи пока не установлена.

<a id="sym-708189"></a>

## cv::Mat_::operator []

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2321 · prototype

```
_Tp * cv::Mat_::operator [](int y)
```

[Разбор связанной реализации](symbols-0709.md#sym-708876)

Комментарий исходника

```
! more convenient forms of row and element access operators
```

<a id="sym-708190"></a>

## cv::Mat_::operator []

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2322 · prototype

```
const _Tp * cv::Mat_::operator [](int y) const
```

[Разбор связанной реализации](symbols-0709.md#sym-708877)

<a id="sym-708191"></a>

## cv::Mat_::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2325 · prototype

```
_Tp & cv::Mat_::operator ()(const int * idx)
```

[Разбор связанной реализации](symbols-0709.md#sym-708882)

Комментарий исходника

```
! returns reference to the specified element
```

<a id="sym-708192"></a>

## cv::Mat_::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2327 · prototype

```
const _Tp & cv::Mat_::operator ()(const int * idx) const
```

[Разбор связанной реализации](symbols-0709.md#sym-708883)

Комментарий исходника

```
! returns read-only reference to the specified element
```

<a id="sym-708193"></a>

## cv::Mat_::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2330 · prototype

```
_Tp & cv::Mat_::operator ()(const Vec<int,n> & idx)
```

[Разбор связанной реализации](symbols-0709.md#sym-708884)

Комментарий исходника

```
! returns reference to the specified element
```

<a id="sym-708194"></a>

## cv::Mat_::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2332 · prototype

```
const _Tp & cv::Mat_::operator ()(const Vec<int,n> & idx) const
```

[Разбор связанной реализации](symbols-0709.md#sym-708885)

Комментарий исходника

```
! returns read-only reference to the specified element
```

<a id="sym-708195"></a>

## cv::Mat_::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2335 · prototype

```
_Tp & cv::Mat_::operator ()(int idx0)
```

[Разбор связанной реализации](symbols-0709.md#sym-708886)

Комментарий исходника

```
! returns reference to the specified element (1D case)
```

<a id="sym-708196"></a>

## cv::Mat_::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2337 · prototype

```
const _Tp & cv::Mat_::operator ()(int idx0) const
```

[Разбор связанной реализации](symbols-0709.md#sym-708887)

Комментарий исходника

```
! returns read-only reference to the specified element (1D case)
```

<a id="sym-708197"></a>

## cv::Mat_::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2339 · prototype

```
_Tp & cv::Mat_::operator ()(int row,int col)
```

[Разбор связанной реализации](symbols-0709.md#sym-708878)

Комментарий исходника

```
! returns reference to the specified element (2D case)
```

<a id="sym-708198"></a>

## cv::Mat_::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2341 · prototype

```
const _Tp & cv::Mat_::operator ()(int row,int col) const
```

[Разбор связанной реализации](symbols-0709.md#sym-708879)

Комментарий исходника

```
! returns read-only reference to the specified element (2D case)
```

<a id="sym-708199"></a>

## cv::Mat_::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2343 · prototype

```
_Tp & cv::Mat_::operator ()(int idx0,int idx1,int idx2)
```

[Разбор связанной реализации](symbols-0709.md#sym-708888)

Комментарий исходника

```
! returns reference to the specified element (3D case)
```

<a id="sym-708200"></a>

## cv::Mat_::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2345 · prototype

```
const _Tp & cv::Mat_::operator ()(int idx0,int idx1,int idx2) const
```

[Разбор связанной реализации](symbols-0709.md#sym-708889)

Комментарий исходника

```
! returns read-only reference to the specified element (3D case)
```

<a id="sym-708201"></a>

## cv::Mat_::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2347 · prototype

```
_Tp & cv::Mat_::operator ()(Point pt)
```

[Разбор связанной реализации](symbols-0709.md#sym-708880)

<a id="sym-708202"></a>

## cv::Mat_::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2348 · prototype

```
const _Tp & cv::Mat_::operator ()(Point pt) const
```

[Разбор связанной реализации](symbols-0709.md#sym-708881)

<a id="sym-708203"></a>

## cv::Mat_::operator std::vector<_Tp>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2351 · prototype

```
cv::Mat_::operator std::vector<_Tp>() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708890)

Комментарий исходника

```
! conversion to vector.
```

<a id="sym-708204"></a>

## cv::Mat_::operator std::array<_Tp,_Nm>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2354 · prototype

```
cv::Mat_::operator std::array<_Tp,_Nm>() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708891)

Комментарий исходника

```
! conversion to array.
```

<a id="sym-708205"></a>

## cv::Mat_::operator Vec<typename DataType<_Tp>::channel_type,n>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2357 · prototype

```
cv::Mat_::operator Vec<typename DataType<_Tp>::channel_type,n>() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708892)

Комментарий исходника

```
! conversion to Vec
```

<a id="sym-708206"></a>

## cv::Mat_::operator Matx<typename DataType<_Tp>::channel_type,m,n>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2359 · prototype

```
cv::Mat_::operator Matx<typename DataType<_Tp>::channel_type,m,n>() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708893)

Комментарий исходника

```
! conversion to Matx
```

<a id="sym-708207"></a>

## cv::Mat_::Mat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2361 · prototype

```
cv::Mat_::Mat_(Mat_ && m)
```

[Разбор связанной реализации](symbols-0709.md#sym-708904)

<a id="sym-708208"></a>

## cv::Mat_::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2362 · prototype

```
Mat_ & cv::Mat_::operator =(Mat_ && m)
```

Реализация для этой записи пока не установлена.

<a id="sym-708209"></a>

## cv::Mat_::Mat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2364 · prototype

```
cv::Mat_::Mat_(Mat && m)
```

[Разбор связанной реализации](symbols-0709.md#sym-708906)

<a id="sym-708210"></a>

## cv::Mat_::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2365 · prototype

```
Mat_ & cv::Mat_::operator =(Mat && m)
```

Реализация для этой записи пока не установлена.

<a id="sym-708211"></a>

## cv::Mat_::Mat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2367 · prototype

```
cv::Mat_::Mat_(MatExpr && e)
```

[Разбор связанной реализации](symbols-0709.md#sym-708908)

<a id="sym-708212"></a>

## cv::UMat::UMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2408 · prototype

```
cv::UMat::UMat(int rows,int cols,int type,UMatUsageFlags usageFlags=USAGE_DEFAULT)
```

Употребления имени в той же области · [строка 3268](symbols-0710.md#sym-709106) · [строка 3274](symbols-0710.md#sym-709107) · [строка 3280](symbols-0710.md#sym-709108) · [строка 3286](symbols-0710.md#sym-709109)

Комментарий исходника

```
! constructs 2D matrix of the specified size and type
(_type is CV_8UC1, CV_64FC3, CV_32SC(12) etc.)
```

<a id="sym-708213"></a>

## cv::UMat::UMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2409 · prototype

```
cv::UMat::UMat(Size size,int type,UMatUsageFlags usageFlags=USAGE_DEFAULT)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 3268](symbols-0710.md#sym-709106) · [строка 3274](symbols-0710.md#sym-709107) · [строка 3280](symbols-0710.md#sym-709108) · [строка 3286](symbols-0710.md#sym-709109)

<a id="sym-708214"></a>

## cv::UMat::UMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2411 · prototype

```
cv::UMat::UMat(int rows,int cols,int type,const Scalar & s,UMatUsageFlags usageFlags=USAGE_DEFAULT)
```

Употребления имени в той же области · [строка 3268](symbols-0710.md#sym-709106) · [строка 3274](symbols-0710.md#sym-709107) · [строка 3280](symbols-0710.md#sym-709108) · [строка 3286](symbols-0710.md#sym-709109)

Комментарий исходника

```
! constructs 2D matrix and fills it with the specified value _s.
```

<a id="sym-708215"></a>

## cv::UMat::UMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2412 · prototype

```
cv::UMat::UMat(Size size,int type,const Scalar & s,UMatUsageFlags usageFlags=USAGE_DEFAULT)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 3268](symbols-0710.md#sym-709106) · [строка 3274](symbols-0710.md#sym-709107) · [строка 3280](symbols-0710.md#sym-709108) · [строка 3286](symbols-0710.md#sym-709109)

<a id="sym-708216"></a>

## cv::UMat::UMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2415 · prototype

```
cv::UMat::UMat(int ndims,const int * sizes,int type,UMatUsageFlags usageFlags=USAGE_DEFAULT)
```

Употребления имени в той же области · [строка 3268](symbols-0710.md#sym-709106) · [строка 3274](symbols-0710.md#sym-709107) · [строка 3280](symbols-0710.md#sym-709108) · [строка 3286](symbols-0710.md#sym-709109)

Комментарий исходника

```
! constructs n-dimensional matrix
```

<a id="sym-708217"></a>

## cv::UMat::UMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2416 · prototype

```
cv::UMat::UMat(int ndims,const int * sizes,int type,const Scalar & s,UMatUsageFlags usageFlags=USAGE_DEFAULT)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 3268](symbols-0710.md#sym-709106) · [строка 3274](symbols-0710.md#sym-709107) · [строка 3280](symbols-0710.md#sym-709108) · [строка 3286](symbols-0710.md#sym-709109)

<a id="sym-708218"></a>

## cv::UMat::UMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2419 · prototype

```
cv::UMat::UMat(const UMat & m)
```

Употребления имени в той же области · [строка 3268](symbols-0710.md#sym-709106) · [строка 3274](symbols-0710.md#sym-709107) · [строка 3280](symbols-0710.md#sym-709108) · [строка 3286](symbols-0710.md#sym-709109)

Комментарий исходника

```
! copy constructor
```

<a id="sym-708219"></a>

## cv::UMat::UMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2422 · prototype

```
cv::UMat::UMat(const UMat & m,const Range & rowRange,const Range & colRange=Range::all ())
```

Употребления имени в той же области · [строка 3268](symbols-0710.md#sym-709106) · [строка 3274](symbols-0710.md#sym-709107) · [строка 3280](symbols-0710.md#sym-709108) · [строка 3286](symbols-0710.md#sym-709109)

Комментарий исходника

```
! creates a matrix header for a part of the bigger matrix
```

<a id="sym-708220"></a>

## cv::UMat::UMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2423 · prototype

```
cv::UMat::UMat(const UMat & m,const Rect & roi)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 3268](symbols-0710.md#sym-709106) · [строка 3274](symbols-0710.md#sym-709107) · [строка 3280](symbols-0710.md#sym-709108) · [строка 3286](symbols-0710.md#sym-709109)

<a id="sym-708221"></a>

## cv::UMat::UMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2424 · prototype

```
cv::UMat::UMat(const UMat & m,const Range * ranges)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 3268](symbols-0710.md#sym-709106) · [строка 3274](symbols-0710.md#sym-709107) · [строка 3280](symbols-0710.md#sym-709108) · [строка 3286](symbols-0710.md#sym-709109)

<a id="sym-708222"></a>

## cv::UMat::UMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2425 · prototype

```
cv::UMat::UMat(const UMat & m,const std::vector<Range> & ranges)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 3268](symbols-0710.md#sym-709106) · [строка 3274](symbols-0710.md#sym-709107) · [строка 3280](symbols-0710.md#sym-709108) · [строка 3286](symbols-0710.md#sym-709109)

<a id="sym-708223"></a>

## cv::UMat::UMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2429 · prototype

```
cv::UMat::UMat(const std::vector<_Tp> & vec,bool copyData=false)
```

[Разбор связанной реализации](symbols-0710.md#sym-709105)

Комментарий исходника

```
FIXIT copyData=false is not implemented, drop this in favor of cv::Mat (OpenCV 5.0)
! builds matrix from std::vector with or without copying the data
```

<a id="sym-708224"></a>

## cv::UMat::~UMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2432 · prototype

```
cv::UMat::~UMat()
```

Комментарий исходника

```
! destructor - calls release()
```

<a id="sym-708225"></a>

## cv::UMat::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2434 · prototype

```
UMat & cv::UMat::operator =(const UMat & m)
```

Комментарий исходника

```
! assignment operators
```

<a id="sym-708226"></a>

## cv::UMat::getMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2436 · prototype

```
Mat cv::UMat::getMat(AccessFlag flags) const
```

Реализация для этой записи пока не установлена.

<a id="sym-708227"></a>

## cv::UMat::row

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2439 · prototype

```
UMat cv::UMat::row(int y) const
```

[Разбор связанной реализации](symbols-0710.md#sym-709106)

Комментарий исходника

```
! returns a new matrix header for the specified row
```

<a id="sym-708228"></a>

## cv::UMat::col

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2441 · prototype

```
UMat cv::UMat::col(int x) const
```

[Разбор связанной реализации](symbols-0710.md#sym-709107)

Комментарий исходника

```
! returns a new matrix header for the specified column
```

<a id="sym-708229"></a>

## cv::UMat::rowRange

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2443 · prototype

```
UMat cv::UMat::rowRange(int startrow,int endrow) const
```

[Разбор связанной реализации](symbols-0710.md#sym-709108)

Комментарий исходника

```
! ... for the specified row span
```

<a id="sym-708230"></a>

## cv::UMat::rowRange

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2444 · prototype

```
UMat cv::UMat::rowRange(const Range & r) const
```

[Разбор связанной реализации](symbols-0710.md#sym-709109)

<a id="sym-708231"></a>

## cv::UMat::colRange

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2446 · prototype

```
UMat cv::UMat::colRange(int startcol,int endcol) const
```

[Разбор связанной реализации](symbols-0710.md#sym-709110)

Комментарий исходника

```
! ... for the specified column span
```

<a id="sym-708232"></a>

## cv::UMat::colRange

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2447 · prototype

```
UMat cv::UMat::colRange(const Range & r) const
```

[Разбор связанной реализации](symbols-0710.md#sym-709111)

<a id="sym-708233"></a>

## cv::UMat::diag

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2452 · prototype

```
UMat cv::UMat::diag(int d=0) const
```

Комментарий исходника

```
! ... for the specified diagonal
! (d=0 - the main diagonal,
!  >0 - a diagonal from the upper half,
!  <0 - a diagonal from the lower half)
```

<a id="sym-708234"></a>

## cv::UMat::diag

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2454 · prototype

```
CV_NODISCARD_STD UMat cv::UMat::diag(const UMat & d,UMatUsageFlags usageFlags)
```

Комментарий исходника

```
! constructs a square diagonal matrix which main diagonal is vector "d"
```

<a id="sym-708235"></a>

## cv::UMat::diag

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2455 · function

```
CV_NODISCARD_STD UMat cv::UMat::diag(const UMat & d)
```

Возвращает результат diag с аргументами d, USAGE_DEFAULT. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2455–2455

```
2455 Возвращает diag(d, USAGE_DEFAULT)
```

<a id="sym-708236"></a>

## cv::UMat::clone

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2458 · prototype

```
CV_NODISCARD_STD UMat cv::UMat::clone() const
```

Комментарий исходника

```
! returns deep copy of the matrix, i.e. the data is copied
```

<a id="sym-708237"></a>

## cv::UMat::copyTo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2461 · prototype

```
void cv::UMat::copyTo(OutputArray m) const
```

Комментарий исходника

```
! copies the matrix content to "m".
It calls m.create(this->size(), this->type()).
```

<a id="sym-708238"></a>

## cv::UMat::copyTo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2463 · prototype

```
void cv::UMat::copyTo(OutputArray m,InputArray mask) const
```

Комментарий исходника

```
! copies those matrix elements to "m" that are marked with non-zero mask elements.
```

<a id="sym-708239"></a>

## cv::UMat::convertTo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2465 · prototype

```
void cv::UMat::convertTo(OutputArray m,int rtype,double alpha=1,double beta=0) const
```

Комментарий исходника

```
! converts matrix to another datatype with optional scaling. See cvConvertScale.
```

<a id="sym-708240"></a>

## cv::UMat::assignTo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2467 · prototype

```
void cv::UMat::assignTo(UMat & m,int type=-1) const
```

Реализация для этой записи пока не установлена.

<a id="sym-708241"></a>

## cv::UMat::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2470 · prototype

```
UMat & cv::UMat::operator =(const Scalar & s)
```

Комментарий исходника

```
! sets every matrix element to s
```

<a id="sym-708242"></a>

## cv::UMat::setTo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2472 · prototype

```
UMat & cv::UMat::setTo(InputArray value,InputArray mask=noArray ())
```

Комментарий исходника

```
! sets some of the matrix elements to s, according to the mask
```

<a id="sym-708243"></a>

## cv::UMat::reshape

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2475 · prototype

```
UMat cv::UMat::reshape(int cn,int rows=0) const
```

Комментарий исходника

```
! creates alternative matrix header for the same data, with different
number of channels and/or different number of rows. see cvReshape.
```

<a id="sym-708244"></a>

## cv::UMat::reshape

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2476 · prototype

```
UMat cv::UMat::reshape(int cn,int newndims,const int * newsz) const
```

Реализация для этой записи пока не установлена.

<a id="sym-708245"></a>

## cv::UMat::t

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2479 · prototype

```
UMat cv::UMat::t() const
```

Комментарий исходника

```
! matrix transposition by means of matrix expressions
```

<a id="sym-708246"></a>

## cv::UMat::inv

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2481 · prototype

```
UMat cv::UMat::inv(int method=DECOMP_LU) const
```

Комментарий исходника

```
! matrix inversion by means of matrix expressions
```

<a id="sym-708247"></a>

## cv::UMat::mul

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2483 · prototype

```
UMat cv::UMat::mul(InputArray m,double scale=1) const
```

Комментарий исходника

```
! per-element matrix multiplication by means of matrix expressions
```

<a id="sym-708248"></a>

## cv::UMat::dot

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2486 · prototype

```
double cv::UMat::dot(InputArray m) const
```

Комментарий исходника

```
! computes dot-product
```

<a id="sym-708249"></a>

## cv::UMat::zeros

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2489 · prototype

```
CV_NODISCARD_STD UMat cv::UMat::zeros(int rows,int cols,int type,UMatUsageFlags usageFlags)
```

Комментарий исходника

```
! Matlab-style matrix initialization
```

<a id="sym-708250"></a>

## cv::UMat::zeros

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2490 · prototype

```
CV_NODISCARD_STD UMat cv::UMat::zeros(Size size,int type,UMatUsageFlags usageFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-708251"></a>

## cv::UMat::zeros

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2491 · prototype

```
CV_NODISCARD_STD UMat cv::UMat::zeros(int ndims,const int * sz,int type,UMatUsageFlags usageFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-708252"></a>

## cv::UMat::zeros

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2492 · function

```
CV_NODISCARD_STD UMat cv::UMat::zeros(int rows,int cols,int type)
```

Возвращает результат zeros с аргументами rows, cols, type, USAGE_DEFAULT. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2492–2492

```
2492 Возвращает zeros(rows, cols, type, USAGE_DEFAULT)
```

<a id="sym-708253"></a>

## cv::UMat::zeros

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2493 · function

```
CV_NODISCARD_STD UMat cv::UMat::zeros(Size size,int type)
```

Возвращает результат zeros с аргументами size, type, USAGE_DEFAULT. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2493–2493

```
2493 Возвращает zeros(size, type, USAGE_DEFAULT)
```

<a id="sym-708254"></a>

## cv::UMat::zeros

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2494 · function

```
CV_NODISCARD_STD UMat cv::UMat::zeros(int ndims,const int * sz,int type)
```

Возвращает результат zeros с аргументами ndims, sz, type, USAGE_DEFAULT. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2494–2494

```
2494 Возвращает zeros(ndims, sz, type, USAGE_DEFAULT)
```

<a id="sym-708255"></a>

## cv::UMat::ones

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2495 · prototype

```
CV_NODISCARD_STD UMat cv::UMat::ones(int rows,int cols,int type,UMatUsageFlags usageFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-708256"></a>

## cv::UMat::ones

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2496 · prototype

```
CV_NODISCARD_STD UMat cv::UMat::ones(Size size,int type,UMatUsageFlags usageFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-708257"></a>

## cv::UMat::ones

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2497 · prototype

```
CV_NODISCARD_STD UMat cv::UMat::ones(int ndims,const int * sz,int type,UMatUsageFlags usageFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-708258"></a>

## cv::UMat::ones

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2498 · function

```
CV_NODISCARD_STD UMat cv::UMat::ones(int rows,int cols,int type)
```

Возвращает результат ones с аргументами rows, cols, type, USAGE_DEFAULT. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2498–2498

```
2498 Возвращает ones(rows, cols, type, USAGE_DEFAULT)
```

<a id="sym-708259"></a>

## cv::UMat::ones

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2499 · function

```
CV_NODISCARD_STD UMat cv::UMat::ones(Size size,int type)
```

Возвращает результат ones с аргументами size, type, USAGE_DEFAULT. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2499–2499

```
2499 Возвращает ones(size, type, USAGE_DEFAULT)
```

<a id="sym-708260"></a>

## cv::UMat::ones

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2500 · function

```
CV_NODISCARD_STD UMat cv::UMat::ones(int ndims,const int * sz,int type)
```

Возвращает результат ones с аргументами ndims, sz, type, USAGE_DEFAULT. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2500–2500

```
2500 Возвращает ones(ndims, sz, type, USAGE_DEFAULT)
```

<a id="sym-708261"></a>

## cv::UMat::eye

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2501 · prototype

```
CV_NODISCARD_STD UMat cv::UMat::eye(int rows,int cols,int type,UMatUsageFlags usageFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-708262"></a>

## cv::UMat::eye

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2502 · prototype

```
CV_NODISCARD_STD UMat cv::UMat::eye(Size size,int type,UMatUsageFlags usageFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-708263"></a>

## cv::UMat::eye

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2503 · function

```
CV_NODISCARD_STD UMat cv::UMat::eye(int rows,int cols,int type)
```

Возвращает результат eye с аргументами rows, cols, type, USAGE_DEFAULT. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2503–2503

```
2503 Возвращает eye(rows, cols, type, USAGE_DEFAULT)
```

<a id="sym-708264"></a>

## cv::UMat::eye

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2504 · function

```
CV_NODISCARD_STD UMat cv::UMat::eye(Size size,int type)
```

Возвращает результат eye с аргументами size, type, USAGE_DEFAULT. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2504–2504

```
2504 Возвращает eye(size, type, USAGE_DEFAULT)
```

<a id="sym-708265"></a>

## cv::UMat::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2508 · prototype

```
void cv::UMat::create(int rows,int cols,int type,UMatUsageFlags usageFlags=USAGE_DEFAULT)
```

Комментарий исходника

```
! allocates new matrix data unless the matrix already has specified size and type.
previous data is unreferenced if needed.
```

<a id="sym-708266"></a>

## cv::UMat::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2509 · prototype

```
void cv::UMat::create(Size size,int type,UMatUsageFlags usageFlags=USAGE_DEFAULT)
```

Реализация для этой записи пока не установлена.

<a id="sym-708267"></a>

## cv::UMat::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2510 · prototype

```
void cv::UMat::create(int ndims,const int * sizes,int type,UMatUsageFlags usageFlags=USAGE_DEFAULT)
```

Реализация для этой записи пока не установлена.

<a id="sym-708268"></a>

## cv::UMat::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2511 · prototype

```
void cv::UMat::create(const std::vector<int> & sizes,int type,UMatUsageFlags usageFlags=USAGE_DEFAULT)
```

Реализация для этой записи пока не установлена.

<a id="sym-708269"></a>

## cv::UMat::addref

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2514 · prototype

```
void cv::UMat::addref()
```

Комментарий исходника

```
! increases the reference counter; use with care to avoid memleaks
```

<a id="sym-708270"></a>

## cv::UMat::release

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2517 · prototype

```
void cv::UMat::release()
```

Комментарий исходника

```
! decreases reference counter;
deallocates the data when reference counter reaches 0.
```

<a id="sym-708271"></a>

## cv::UMat::deallocate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2520 · prototype

```
void cv::UMat::deallocate()
```

Комментарий исходника

```
! deallocates the matrix data
```

<a id="sym-708272"></a>

## cv::UMat::copySize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2522 · prototype

```
void cv::UMat::copySize(const UMat & m)
```

Комментарий исходника

```
! internal use function; properly re-allocates _size, _step arrays
```

<a id="sym-708273"></a>

## cv::UMat::locateROI

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2525 · prototype

```
void cv::UMat::locateROI(Size & wholeSize,Point & ofs) const
```

Комментарий исходника

```
! locates matrix header within a parent matrix. See below
```

<a id="sym-708274"></a>

## cv::UMat::adjustROI

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2527 · prototype

```
UMat & cv::UMat::adjustROI(int dtop,int dbottom,int dleft,int dright)
```

Комментарий исходника

```
! moves/resizes the current matrix ROI inside the parent matrix.
```

<a id="sym-708275"></a>

## cv::UMat::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2530 · prototype

```
UMat cv::UMat::operator ()(Range rowRange,Range colRange) const
```

[Разбор связанной реализации](symbols-0710.md#sym-709112)

Комментарий исходника

```
! extracts a rectangular sub-matrix
(this is a generalized form of row, rowRange etc.)
```

<a id="sym-708276"></a>

## cv::UMat::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2531 · prototype

```
UMat cv::UMat::operator ()(const Rect & roi) const
```

[Разбор связанной реализации](symbols-0710.md#sym-709113)

<a id="sym-708277"></a>

## cv::UMat::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2532 · prototype

```
UMat cv::UMat::operator ()(const Range * ranges) const
```

[Разбор связанной реализации](symbols-0710.md#sym-709114)

<a id="sym-708278"></a>

## cv::UMat::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2533 · prototype

```
UMat cv::UMat::operator ()(const std::vector<Range> & ranges) const
```

[Разбор связанной реализации](symbols-0710.md#sym-709115)

<a id="sym-708279"></a>

## cv::UMat::isContinuous

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2538 · prototype

```
bool cv::UMat::isContinuous() const
```

[Разбор связанной реализации](symbols-0710.md#sym-709116)

Комментарий исходника

```
! returns true iff the matrix data is continuous
(i.e. when there are no gaps between successive rows).
similar to CV_IS_MAT_CONT(cvmat->type)
```

<a id="sym-708280"></a>

## cv::UMat::isSubmatrix

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2541 · prototype

```
bool cv::UMat::isSubmatrix() const
```

[Разбор связанной реализации](symbols-0710.md#sym-709117)

Комментарий исходника

```
! returns true if the matrix is a submatrix of another matrix
```

<a id="sym-708281"></a>

## cv::UMat::elemSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2545 · prototype

```
size_t cv::UMat::elemSize() const
```

[Разбор связанной реализации](symbols-0710.md#sym-709118)

Комментарий исходника

```
! returns element size in bytes,
similar to CV_ELEM_SIZE(cvmat->type)
```

<a id="sym-708282"></a>

## cv::UMat::elemSize1

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2547 · prototype

```
size_t cv::UMat::elemSize1() const
```

[Разбор связанной реализации](symbols-0710.md#sym-709119)

Комментарий исходника

```
! returns the size of element channel in bytes.
```

<a id="sym-708283"></a>

## cv::UMat::type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2549 · prototype

```
int cv::UMat::type() const
```

[Разбор связанной реализации](symbols-0710.md#sym-709120)

Комментарий исходника

```
! returns element type, similar to CV_MAT_TYPE(cvmat->type)
```

<a id="sym-708284"></a>

## cv::UMat::depth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2551 · prototype

```
int cv::UMat::depth() const
```

[Разбор связанной реализации](symbols-0710.md#sym-709121)

Комментарий исходника

```
! returns element type, similar to CV_MAT_DEPTH(cvmat->type)
```

<a id="sym-708285"></a>

## cv::UMat::channels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2553 · prototype

```
int cv::UMat::channels() const
```

[Разбор связанной реализации](symbols-0710.md#sym-709122)

Комментарий исходника

```
! returns element type, similar to CV_MAT_CN(cvmat->type)
```

<a id="sym-708286"></a>

## cv::UMat::step1

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2555 · prototype

```
size_t cv::UMat::step1(int i=0) const
```

[Разбор связанной реализации](symbols-0710.md#sym-709123)

Комментарий исходника

```
! returns step/elemSize1()
```

<a id="sym-708287"></a>

## cv::UMat::empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2557 · prototype

```
bool cv::UMat::empty() const
```

Комментарий исходника

```
! returns true if matrix data is NULL
```

<a id="sym-708288"></a>

## cv::UMat::total

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2559 · prototype

```
size_t cv::UMat::total() const
```

Комментарий исходника

```
! returns the total number of matrix elements
```

<a id="sym-708289"></a>

## cv::UMat::checkVector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2562 · prototype

```
int cv::UMat::checkVector(int elemChannels,int depth=-1,bool requireContinuous=true) const
```

Комментарий исходника

```
! returns N if the matrix is 1-channel (N x ptdim) or ptdim-channel (1 x N) or (N x 1); negative number otherwise
```

<a id="sym-708290"></a>

## cv::UMat::UMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2564 · prototype

```
cv::UMat::UMat(UMat && m)
```

Вхождение вызова · строки 2564–2564

```
2564 В теле другой функции вызывается UMat(UMat&& m). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-708291"></a>

## cv::UMat::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2565 · prototype

```
UMat & cv::UMat::operator =(UMat && m)
```

Реализация для этой записи пока не установлена.

<a id="sym-708292"></a>

## cv::UMat::handle

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2571 · prototype

```
void * cv::UMat::handle(AccessFlag accessFlags) const
```

Комментарий исходника

```
! Returns the OpenCL buffer handle on which UMat operates on.
The UMat instance should be kept alive during the use of the handle to prevent the buffer to be
returned to the OpenCV buffer pool.
```

<a id="sym-708293"></a>

## cv::UMat::ndoffset

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2572 · prototype

```
void cv::UMat::ndoffset(size_t * ofs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-708294"></a>

## cv::UMat::getStdAllocator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2601 · prototype

```
MatAllocator * cv::UMat::getStdAllocator()
```

Комментарий исходника

```
! and the standard allocator
```

<a id="sym-708295"></a>

## cv::UMat::updateContinuityFlag

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2604 · prototype

```
void cv::UMat::updateContinuityFlag()
```

Комментарий исходника

```
! internal use method: updates the continuity flag
```

<a id="sym-708296"></a>

## cv::SparseMat::Hdr::Hdr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2714 · prototype

```
cv::SparseMat::Hdr::Hdr(int _dims,const int * _sizes,int _type)
```

Реализация для этой записи пока не установлена.

<a id="sym-708297"></a>

## cv::SparseMat::Hdr::clear

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2715 · prototype

```
void cv::SparseMat::Hdr::clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-708298"></a>

## cv::SparseMat::SparseMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2740 · prototype

```
cv::SparseMat::SparseMat()
```

Комментарий исходника

```
@brief Various SparseMat constructors.
```

<a id="sym-708299"></a>

## cv::SparseMat::SparseMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2747 · prototype

```
cv::SparseMat::SparseMat(int dims,const int * _sizes,int _type)
```

Комментарий исходника

```
@overload
@param dims Array dimensionality.
@param _sizes Sparce matrix size on all dementions.
@param _type Sparse matrix data type.
```

<a id="sym-708300"></a>

## cv::SparseMat::SparseMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2753 · prototype

```
cv::SparseMat::SparseMat(const SparseMat & m)
```

Комментарий исходника

```
@overload
@param m Source matrix for copy constructor. If m is dense matrix (ocvMat) then it will be converted
to sparse representation.
```

<a id="sym-708301"></a>

## cv::SparseMat::SparseMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2759 · prototype

```
cv::SparseMat::SparseMat(const Mat & m)
```

Комментарий исходника

```
@overload
@param m Source matrix for copy constructor. If m is dense matrix (ocvMat) then it will be converted
to sparse representation.
```

<a id="sym-708302"></a>

## cv::SparseMat::~SparseMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2762 · prototype

```
cv::SparseMat::~SparseMat()
```

Комментарий исходника

```
! the destructor
```

<a id="sym-708303"></a>

## cv::SparseMat::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2765 · prototype

```
SparseMat & cv::SparseMat::operator =(const SparseMat & m)
```

Комментарий исходника

```
! assignment operator. This is O(1) operation, i.e. no data is copied
```

<a id="sym-708304"></a>

## cv::SparseMat::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2767 · prototype

```
SparseMat & cv::SparseMat::operator =(const Mat & m)
```

Комментарий исходника

```
! equivalent to the corresponding constructor
```

<a id="sym-708305"></a>

## cv::SparseMat::clone

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2770 · prototype

```
CV_NODISCARD_STD SparseMat cv::SparseMat::clone() const
```

Комментарий исходника

```
! creates full copy of the matrix
```

<a id="sym-708306"></a>

## cv::SparseMat::copyTo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2773 · prototype

```
void cv::SparseMat::copyTo(SparseMat & m) const
```

Комментарий исходника

```
! copies all the data to the destination matrix. All the previous content of m is erased
```

<a id="sym-708307"></a>

## cv::SparseMat::copyTo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2775 · prototype

```
void cv::SparseMat::copyTo(Mat & m) const
```

Комментарий исходника

```
! converts sparse matrix to dense matrix.
```

<a id="sym-708308"></a>

## cv::SparseMat::convertTo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2777 · prototype

```
void cv::SparseMat::convertTo(SparseMat & m,int rtype,double alpha=1) const
```

Комментарий исходника

```
! multiplies all the matrix elements by the specified scale factor alpha and converts the results to the specified data type
```

<a id="sym-708309"></a>

## cv::SparseMat::convertTo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2788 · prototype

```
void cv::SparseMat::convertTo(Mat & m,int rtype,double alpha=1,double beta=0) const
```

Комментарий исходника

```
!
@param [out] m - output matrix; if it does not have a proper size or type before the operation,
it is reallocated
@param [in] rtype - desired output matrix type or, rather, the depth since the number of channels
are the same as the input has; if rtype is negative, the output matrix will have the
same type as the input.
@param [in] alpha - optional scale factor
@param [in] beta - optional delta added to the scaled values
```

<a id="sym-708310"></a>

## cv::SparseMat::assignTo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2791 · prototype

```
void cv::SparseMat::assignTo(SparseMat & m,int type=-1) const
```

Комментарий исходника

```
not used now
```

<a id="sym-708311"></a>

## cv::SparseMat::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2799 · prototype

```
void cv::SparseMat::create(int dims,const int * _sizes,int _type)
```

Комментарий исходника

```
!
If the matrix already had the proper size and type,
it is simply cleared with clear(), otherwise,
the old matrix is released (using release()) and the new one is allocated.
```

<a id="sym-708312"></a>

## cv::SparseMat::clear

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2801 · prototype

```
void cv::SparseMat::clear()
```

Комментарий исходника

```
! sets all the sparse matrix elements to 0, which means clearing the hash table.
```

<a id="sym-708313"></a>

## cv::SparseMat::addref

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2803 · prototype

```
void cv::SparseMat::addref()
```

Комментарий исходника

```
! manually increments the reference counter to the header.
```

<a id="sym-708314"></a>

## cv::SparseMat::release

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2805 · prototype

```
void cv::SparseMat::release()
```

Комментарий исходника

```
decrements the header reference counter. When the counter reaches 0, the header and all the underlying data are deallocated.
```

<a id="sym-708315"></a>

## cv::SparseMat::elemSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2810 · prototype

```
size_t cv::SparseMat::elemSize() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708910)

Комментарий исходника

```
! converts sparse matrix to the old-style representation; all the elements are copied.
operator CvSparseMat*() const;
! returns the size of each element in bytes (not including the overhead - the space occupied by SparseMat::Node elements)
```

<a id="sym-708316"></a>

## cv::SparseMat::elemSize1

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2812 · prototype

```
size_t cv::SparseMat::elemSize1() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708911)

Комментарий исходника

```
! returns elemSize()/channels()
```

<a id="sym-708317"></a>

## cv::SparseMat::type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2815 · prototype

```
int cv::SparseMat::type() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708912)

Комментарий исходника

```
! returns type of sparse matrix elements
```

<a id="sym-708318"></a>

## cv::SparseMat::depth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2817 · prototype

```
int cv::SparseMat::depth() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708913)

Комментарий исходника

```
! returns the depth of sparse matrix elements
```

<a id="sym-708319"></a>

## cv::SparseMat::channels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2819 · prototype

```
int cv::SparseMat::channels() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708914)

Комментарий исходника

```
! returns the number of channels
```

<a id="sym-708320"></a>

## cv::SparseMat::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2822 · prototype

```
const int * cv::SparseMat::size() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708915)

Комментарий исходника

```
! returns the array of sizes, or NULL if the matrix is not allocated
```

<a id="sym-708321"></a>

## cv::SparseMat::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2824 · prototype

```
int cv::SparseMat::size(int i) const
```

[Разбор связанной реализации](symbols-0709.md#sym-708916)

Комментарий исходника

```
! returns the size of i-th matrix dimension (or 0)
```

<a id="sym-708322"></a>

## cv::SparseMat::dims

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2826 · prototype

```
int cv::SparseMat::dims() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708917)

Комментарий исходника

```
! returns the matrix dimensionality
```

<a id="sym-708323"></a>

## cv::SparseMat::nzcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2828 · prototype

```
size_t cv::SparseMat::nzcount() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708918)

Комментарий исходника

```
! returns the number of non-zero elements (=the number of hash table nodes)
```

<a id="sym-708324"></a>

## cv::SparseMat::hash

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2831 · prototype

```
size_t cv::SparseMat::hash(int i0) const
```

Комментарий исходника

```
! computes the element hash value (1D case)
```

<a id="sym-708325"></a>

## cv::SparseMat::hash

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2833 · prototype

```
size_t cv::SparseMat::hash(int i0,int i1) const
```

Комментарий исходника

```
! computes the element hash value (2D case)
```

<a id="sym-708326"></a>

## cv::SparseMat::hash

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2835 · prototype

```
size_t cv::SparseMat::hash(int i0,int i1,int i2) const
```

Комментарий исходника

```
! computes the element hash value (3D case)
```

<a id="sym-708327"></a>

## cv::SparseMat::hash

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2837 · prototype

```
size_t cv::SparseMat::hash(const int * idx) const
```

Комментарий исходника

```
! computes the element hash value (nD case)
```

<a id="sym-708328"></a>

## cv::SparseMat::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2851 · prototype

```
uchar * cv::SparseMat::ptr(int i0,bool createMissing,size_t * hashval=0)
```

Комментарий исходника

```
! returns pointer to the specified element (1D case)
```

<a id="sym-708329"></a>

## cv::SparseMat::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2853 · prototype

```
uchar * cv::SparseMat::ptr(int i0,int i1,bool createMissing,size_t * hashval=0)
```

Комментарий исходника

```
! returns pointer to the specified element (2D case)
```

<a id="sym-708330"></a>

## cv::SparseMat::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2855 · prototype

```
uchar * cv::SparseMat::ptr(int i0,int i1,int i2,bool createMissing,size_t * hashval=0)
```

Комментарий исходника

```
! returns pointer to the specified element (3D case)
```

<a id="sym-708331"></a>

## cv::SparseMat::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2857 · prototype

```
uchar * cv::SparseMat::ptr(const int * idx,bool createMissing,size_t * hashval=0)
```

Комментарий исходника

```
! returns pointer to the specified element (nD case)
```

<a id="sym-708332"></a>

## cv::SparseMat::ref

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2869 · prototype

```
_Tp & cv::SparseMat::ref(int i0,size_t * hashval=0)
```

[Разбор связанной реализации](symbols-0709.md#sym-708919)

Комментарий исходника

```
! returns reference to the specified element (1D case)
```

<a id="sym-708333"></a>

## cv::SparseMat::ref

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2871 · prototype

```
_Tp & cv::SparseMat::ref(int i0,int i1,size_t * hashval=0)
```

[Разбор связанной реализации](symbols-0709.md#sym-708920)

Комментарий исходника

```
! returns reference to the specified element (2D case)
```

<a id="sym-708334"></a>

## cv::SparseMat::ref

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2873 · prototype

```
_Tp & cv::SparseMat::ref(int i0,int i1,int i2,size_t * hashval=0)
```

[Разбор связанной реализации](symbols-0709.md#sym-708921)

Комментарий исходника

```
! returns reference to the specified element (3D case)
```

<a id="sym-708335"></a>

## cv::SparseMat::ref

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2875 · prototype

```
_Tp & cv::SparseMat::ref(const int * idx,size_t * hashval=0)
```

[Разбор связанной реализации](symbols-0709.md#sym-708922)

Комментарий исходника

```
! returns reference to the specified element (nD case)
```

<a id="sym-708336"></a>

## cv::SparseMat::value

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2890 · prototype

```
_Tp cv::SparseMat::value(int i0,size_t * hashval=0) const
```

[Разбор связанной реализации](symbols-0709.md#sym-708923)

Комментарий исходника

```
! returns value of the specified element (1D case)
```

<a id="sym-708337"></a>

## cv::SparseMat::value

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2892 · prototype

```
_Tp cv::SparseMat::value(int i0,int i1,size_t * hashval=0) const
```

[Разбор связанной реализации](symbols-0709.md#sym-708924)

Комментарий исходника

```
! returns value of the specified element (2D case)
```

<a id="sym-708338"></a>

## cv::SparseMat::value

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2894 · prototype

```
_Tp cv::SparseMat::value(int i0,int i1,int i2,size_t * hashval=0) const
```

[Разбор связанной реализации](symbols-0709.md#sym-708925)

Комментарий исходника

```
! returns value of the specified element (3D case)
```

<a id="sym-708339"></a>

## cv::SparseMat::value

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2896 · prototype

```
_Tp cv::SparseMat::value(const int * idx,size_t * hashval=0) const
```

[Разбор связанной реализации](symbols-0709.md#sym-708926)

Комментарий исходника

```
! returns value of the specified element (nD case)
```

<a id="sym-708340"></a>

## cv::SparseMat::find

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2908 · prototype

```
const _Tp * cv::SparseMat::find(int i0,size_t * hashval=0) const
```

[Разбор связанной реализации](symbols-0709.md#sym-708927)

Комментарий исходника

```
! returns pointer to the specified element (1D case)
```

<a id="sym-708341"></a>

## cv::SparseMat::find

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2910 · prototype

```
const _Tp * cv::SparseMat::find(int i0,int i1,size_t * hashval=0) const
```

[Разбор связанной реализации](symbols-0709.md#sym-708928)

Комментарий исходника

```
! returns pointer to the specified element (2D case)
```

<a id="sym-708342"></a>

## cv::SparseMat::find

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2912 · prototype

```
const _Tp * cv::SparseMat::find(int i0,int i1,int i2,size_t * hashval=0) const
```

[Разбор связанной реализации](symbols-0709.md#sym-708929)

Комментарий исходника

```
! returns pointer to the specified element (3D case)
```

<a id="sym-708343"></a>

## cv::SparseMat::find

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2914 · prototype

```
const _Tp * cv::SparseMat::find(const int * idx,size_t * hashval=0) const
```

[Разбор связанной реализации](symbols-0709.md#sym-708930)

Комментарий исходника

```
! returns pointer to the specified element (nD case)
```

<a id="sym-708344"></a>

## cv::SparseMat::erase

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2918 · prototype

```
void cv::SparseMat::erase(int i0,int i1,size_t * hashval=0)
```

Комментарий исходника

```
! erases the specified element (2D case)
```

<a id="sym-708345"></a>

## cv::SparseMat::erase

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2920 · prototype

```
void cv::SparseMat::erase(int i0,int i1,int i2,size_t * hashval=0)
```

Комментарий исходника

```
! erases the specified element (3D case)
```

<a id="sym-708346"></a>

## cv::SparseMat::erase

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2922 · prototype

```
void cv::SparseMat::erase(const int * idx,size_t * hashval=0)
```

Комментарий исходника

```
! erases the specified element (nD case)
```

<a id="sym-708347"></a>

## cv::SparseMat::begin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2929 · prototype

```
SparseMatIterator cv::SparseMat::begin()
```

[Разбор связанной реализации](symbols-0709.md#sym-708935)

Комментарий исходника

```
! returns the sparse matrix iterator at the matrix beginning
```

<a id="sym-708348"></a>

## cv::SparseMat::begin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2931 · prototype

```
SparseMatIterator_<_Tp> cv::SparseMat::begin()
```

[Разбор связанной реализации](symbols-0709.md#sym-708939)

Комментарий исходника

```
! returns the sparse matrix iterator at the matrix beginning
```

<a id="sym-708349"></a>

## cv::SparseMat::begin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2933 · prototype

```
SparseMatConstIterator cv::SparseMat::begin() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708936)

Комментарий исходника

```
! returns the read-only sparse matrix iterator at the matrix beginning
```

<a id="sym-708350"></a>

## cv::SparseMat::begin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2935 · prototype

```
SparseMatConstIterator_<_Tp> cv::SparseMat::begin() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708940)

Комментарий исходника

```
! returns the read-only sparse matrix iterator at the matrix beginning
```

<a id="sym-708351"></a>

## cv::SparseMat::end

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2941 · prototype

```
SparseMatIterator cv::SparseMat::end()
```

[Разбор связанной реализации](symbols-0709.md#sym-708937)

Комментарий исходника

```
! returns the sparse matrix iterator at the matrix end
```

<a id="sym-708352"></a>

## cv::SparseMat::end

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2943 · prototype

```
SparseMatConstIterator cv::SparseMat::end() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708938)

Комментарий исходника

```
! returns the read-only sparse matrix iterator at the matrix end
```

<a id="sym-708353"></a>

## cv::SparseMat::end

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2945 · prototype

```
SparseMatIterator_<_Tp> cv::SparseMat::end()
```

[Разбор связанной реализации](symbols-0709.md#sym-708941)

Комментарий исходника

```
! returns the typed sparse matrix iterator at the matrix end
```

<a id="sym-708354"></a>

## cv::SparseMat::end

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2947 · prototype

```
SparseMatConstIterator_<_Tp> cv::SparseMat::end() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708942)

Комментарий исходника

```
! returns the typed read-only sparse matrix iterator at the matrix end
```

<a id="sym-708355"></a>

## cv::SparseMat::value

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2950 · prototype

```
_Tp & cv::SparseMat::value(Node * n)
```

[Разбор связанной реализации](symbols-0709.md#sym-708931)

Комментарий исходника

```
! returns the value stored in the sparse martix node
```

<a id="sym-708356"></a>

## cv::SparseMat::value

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2952 · prototype

```
const _Tp & cv::SparseMat::value(const Node * n) const
```

[Разбор связанной реализации](symbols-0709.md#sym-708932)

Комментарий исходника

```
! returns the value stored in the sparse martix node
```

<a id="sym-708357"></a>

## cv::SparseMat::node

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2955 · prototype

```
Node * cv::SparseMat::node(size_t nidx)
```

[Разбор связанной реализации](symbols-0709.md#sym-708933)

Комментарий исходника

```
some internal-use methods ///////////////
```

<a id="sym-708358"></a>

## cv::SparseMat::node

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2956 · prototype

```
const Node * cv::SparseMat::node(size_t nidx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-708359"></a>

## cv::SparseMat::newNode

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2958 · prototype

```
uchar * cv::SparseMat::newNode(const int * idx,size_t hashval)
```

Реализация для этой записи пока не установлена.

<a id="sym-708360"></a>

## cv::SparseMat::removeNode

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2959 · prototype

```
void cv::SparseMat::removeNode(size_t hidx,size_t nidx,size_t previdx)
```

Реализация для этой записи пока не установлена.

<a id="sym-708361"></a>

## cv::SparseMat::resizeHashTab

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2960 · prototype

```
void cv::SparseMat::resizeHashTab(size_t newsize)
```

Реализация для этой записи пока не установлена.

<a id="sym-708362"></a>

## cv::SparseMat_::SparseMat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2988 · prototype

```
cv::SparseMat_::SparseMat_()
```

[Разбор связанной реализации](symbols-0709.md#sym-708943)

Комментарий исходника

```
! the default constructor
```

<a id="sym-708363"></a>

## cv::SparseMat_::SparseMat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2990 · prototype

```
cv::SparseMat_::SparseMat_(int dims,const int * _sizes)
```

[Разбор связанной реализации](symbols-0709.md#sym-708944)

Комментарий исходника

```
! the full constructor equivalent to SparseMat(dims, _sizes, DataType<_Tp>::type)
```

<a id="sym-708364"></a>

## cv::SparseMat_::SparseMat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2992 · prototype

```
cv::SparseMat_::SparseMat_(const SparseMat & m)
```

[Разбор связанной реализации](symbols-0709.md#sym-708945)

Комментарий исходника

```
! the copy constructor. If DataType<_Tp>.type != m.type(), the m elements are converted
```

<a id="sym-708365"></a>

## cv::SparseMat_::SparseMat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2994 · prototype

```
cv::SparseMat_::SparseMat_(const SparseMat_ & m)
```

Комментарий исходника

```
! the copy constructor. This is O(1) operation - no data is copied
```

<a id="sym-708366"></a>

## cv::SparseMat_::SparseMat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 2996 · prototype

```
cv::SparseMat_::SparseMat_(const Mat & m)
```

[Разбор связанной реализации](symbols-0709.md#sym-708947)

Комментарий исходника

```
! converts dense matrix to the sparse form
```

<a id="sym-708367"></a>

## cv::SparseMat_::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3000 · prototype

```
SparseMat_ & cv::SparseMat_::operator =(const SparseMat & m)
```

Комментарий исходника

```
! converts the old-style sparse matrix to the C++ class. All the elements are copied
SparseMat_(const CvSparseMat* m);
! the assignment operator. If DataType<_Tp>.type != m.type(), the m elements are converted
```

<a id="sym-708368"></a>

## cv::SparseMat_::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3002 · prototype

```
SparseMat_ & cv::SparseMat_::operator =(const SparseMat_ & m)
```

Комментарий исходника

```
! the assignment operator. This is O(1) operation - no data is copied
```

<a id="sym-708369"></a>

## cv::SparseMat_::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3004 · prototype

```
SparseMat_ & cv::SparseMat_::operator =(const Mat & m)
```

Комментарий исходника

```
! converts dense matrix to the sparse form
```

<a id="sym-708370"></a>

## cv::SparseMat_::clone

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3007 · prototype

```
CV_NODISCARD_STD SparseMat_ cv::SparseMat_::clone() const
```

Комментарий исходника

```
! makes full copy of the matrix. All the elements are duplicated
```

<a id="sym-708371"></a>

## cv::SparseMat_::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3009 · prototype

```
void cv::SparseMat_::create(int dims,const int * _sizes)
```

[Разбор связанной реализации](symbols-0709.md#sym-708952)

Комментарий исходника

```
! equivalent to cv::SparseMat::create(dims, _sizes, DataType<_Tp>::type)
```

<a id="sym-708372"></a>

## cv::SparseMat_::type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3014 · prototype

```
int cv::SparseMat_::type() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708953)

Комментарий исходника

```
! returns type of the matrix elements
```

<a id="sym-708373"></a>

## cv::SparseMat_::depth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3016 · prototype

```
int cv::SparseMat_::depth() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708954)

Комментарий исходника

```
! returns depth of the matrix elements
```

<a id="sym-708374"></a>

## cv::SparseMat_::channels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3018 · prototype

```
int cv::SparseMat_::channels() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708955)

Комментарий исходника

```
! returns the number of channels in each matrix element
```

<a id="sym-708375"></a>

## cv::SparseMat_::ref

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3021 · prototype

```
_Tp & cv::SparseMat_::ref(int i0,size_t * hashval=0)
```

[Разбор связанной реализации](symbols-0709.md#sym-708956)

Комментарий исходника

```
! equivalent to SparseMat::ref<_Tp>(i0, hashval)
```

<a id="sym-708376"></a>

## cv::SparseMat_::ref

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3023 · prototype

```
_Tp & cv::SparseMat_::ref(int i0,int i1,size_t * hashval=0)
```

[Разбор связанной реализации](symbols-0709.md#sym-708958)

Комментарий исходника

```
! equivalent to SparseMat::ref<_Tp>(i0, i1, hashval)
```

<a id="sym-708377"></a>

## cv::SparseMat_::ref

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3025 · prototype

```
_Tp & cv::SparseMat_::ref(int i0,int i1,int i2,size_t * hashval=0)
```

[Разбор связанной реализации](symbols-0709.md#sym-708960)

Комментарий исходника

```
! equivalent to SparseMat::ref<_Tp>(i0, i1, i2, hashval)
```

<a id="sym-708378"></a>

## cv::SparseMat_::ref

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3027 · prototype

```
_Tp & cv::SparseMat_::ref(const int * idx,size_t * hashval=0)
```

[Разбор связанной реализации](symbols-0709.md#sym-708962)

Комментарий исходника

```
! equivalent to SparseMat::ref<_Tp>(idx, hashval)
```

<a id="sym-708379"></a>

## cv::SparseMat_::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3030 · prototype

```
_Tp cv::SparseMat_::operator ()(int i0,size_t * hashval=0) const
```

[Разбор связанной реализации](symbols-0709.md#sym-708957)

Комментарий исходника

```
! equivalent to SparseMat::value<_Tp>(i0, hashval)
```

<a id="sym-708380"></a>

## cv::SparseMat_::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3032 · prototype

```
_Tp cv::SparseMat_::operator ()(int i0,int i1,size_t * hashval=0) const
```

[Разбор связанной реализации](symbols-0709.md#sym-708959)

Комментарий исходника

```
! equivalent to SparseMat::value<_Tp>(i0, i1, hashval)
```

<a id="sym-708381"></a>

## cv::SparseMat_::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3034 · prototype

```
_Tp cv::SparseMat_::operator ()(int i0,int i1,int i2,size_t * hashval=0) const
```

[Разбор связанной реализации](symbols-0709.md#sym-708961)

Комментарий исходника

```
! equivalent to SparseMat::value<_Tp>(i0, i1, i2, hashval)
```

<a id="sym-708382"></a>

## cv::SparseMat_::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3036 · prototype

```
_Tp cv::SparseMat_::operator ()(const int * idx,size_t * hashval=0) const
```

[Разбор связанной реализации](symbols-0709.md#sym-708963)

Комментарий исходника

```
! equivalent to SparseMat::value<_Tp>(idx, hashval)
```

<a id="sym-708383"></a>

## cv::SparseMat_::begin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3039 · prototype

```
SparseMatIterator_<_Tp> cv::SparseMat_::begin()
```

[Разбор связанной реализации](symbols-0709.md#sym-708964)

Комментарий исходника

```
! returns sparse matrix iterator pointing to the first sparse matrix element
```

<a id="sym-708384"></a>

## cv::SparseMat_::begin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3041 · prototype

```
SparseMatConstIterator_<_Tp> cv::SparseMat_::begin() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708965)

Комментарий исходника

```
! returns read-only sparse matrix iterator pointing to the first sparse matrix element
```

<a id="sym-708385"></a>

## cv::SparseMat_::end

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3043 · prototype

```
SparseMatIterator_<_Tp> cv::SparseMat_::end()
```

[Разбор связанной реализации](symbols-0709.md#sym-708966)

Комментарий исходника

```
! returns sparse matrix iterator pointing to the element following the last sparse matrix element
```

<a id="sym-708386"></a>

## cv::SparseMat_::end

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3045 · prototype

```
SparseMatConstIterator_<_Tp> cv::SparseMat_::end() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708967)

Комментарий исходника

```
! returns read-only sparse matrix iterator pointing to the element following the last sparse matrix element
```

<a id="sym-708387"></a>

## cv::MatConstIterator::MatConstIterator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3063 · prototype

```
cv::MatConstIterator::MatConstIterator()
```

[Разбор связанной реализации](symbols-0709.md#sym-708968)

Комментарий исходника

```
! default constructor
```

<a id="sym-708388"></a>

## cv::MatConstIterator::MatConstIterator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3065 · prototype

```
cv::MatConstIterator::MatConstIterator(const Mat * _m)
```

[Разбор связанной реализации](symbols-0709.md#sym-708969)

Комментарий исходника

```
! constructor that sets the iterator to the beginning of the matrix
```

<a id="sym-708389"></a>

## cv::MatConstIterator::MatConstIterator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3067 · prototype

```
cv::MatConstIterator::MatConstIterator(const Mat * _m,int _row,int _col=0)
```

[Разбор связанной реализации](symbols-0709.md#sym-708970)

Комментарий исходника

```
! constructor that sets the iterator to the specified element of the matrix
```

<a id="sym-708390"></a>

## cv::MatConstIterator::MatConstIterator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3069 · prototype

```
cv::MatConstIterator::MatConstIterator(const Mat * _m,Point _pt)
```

[Разбор связанной реализации](symbols-0709.md#sym-708971)

Комментарий исходника

```
! constructor that sets the iterator to the specified element of the matrix
```

<a id="sym-708391"></a>

## cv::MatConstIterator::MatConstIterator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3071 · prototype

```
cv::MatConstIterator::MatConstIterator(const Mat * _m,const int * _idx)
```

Комментарий исходника

```
! constructor that sets the iterator to the specified element of the matrix
```

<a id="sym-708392"></a>

## cv::MatConstIterator::MatConstIterator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3073 · prototype

```
cv::MatConstIterator::MatConstIterator(const MatConstIterator & it)
```

[Разбор связанной реализации](symbols-0709.md#sym-708972)

Комментарий исходника

```
! copy constructor
```

<a id="sym-708393"></a>

## cv::MatConstIterator::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3076 · prototype

```
MatConstIterator & cv::MatConstIterator::operator =(const MatConstIterator & it)
```

[Разбор связанной реализации](symbols-0709.md#sym-708973)

Комментарий исходника

```
! copy operator
```

<a id="sym-708394"></a>

## cv::MatConstIterator::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3078 · prototype

```
const uchar * cv::MatConstIterator::operator *() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708974)

Комментарий исходника

```
! returns the current matrix element
```

<a id="sym-708395"></a>

## cv::MatConstIterator::operator []

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3080 · prototype

```
const uchar * cv::MatConstIterator::operator [](ptrdiff_t i) const
```

[Разбор связанной реализации](symbols-0709.md#sym-708991)

Комментарий исходника

```
! returns the i-th matrix element, relative to the current
```

<a id="sym-708396"></a>

## cv::MatConstIterator::operator +=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3083 · prototype

```
MatConstIterator & cv::MatConstIterator::operator +=(ptrdiff_t ofs)
```

[Разбор связанной реализации](symbols-0709.md#sym-708975)

Комментарий исходника

```
! shifts the iterator forward by the specified number of elements
```

<a id="sym-708397"></a>

## cv::MatConstIterator::operator -=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3085 · prototype

```
MatConstIterator & cv::MatConstIterator::operator -=(ptrdiff_t ofs)
```

[Разбор связанной реализации](symbols-0709.md#sym-708976)

Комментарий исходника

```
! shifts the iterator backward by the specified number of elements
```

<a id="sym-708398"></a>

## cv::MatConstIterator::operator --

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3087 · prototype

```
MatConstIterator & cv::MatConstIterator::operator --()
```

[Разбор связанной реализации](symbols-0709.md#sym-708977)

Комментарий исходника

```
! decrements the iterator
```

<a id="sym-708399"></a>

## cv::MatConstIterator::operator --

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3089 · prototype

```
MatConstIterator cv::MatConstIterator::operator --(int)
```

[Разбор связанной реализации](symbols-0709.md#sym-708978)

Комментарий исходника

```
! decrements the iterator
```

<a id="sym-708400"></a>

## cv::MatConstIterator::operator ++

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3091 · prototype

```
MatConstIterator & cv::MatConstIterator::operator ++()
```

[Разбор связанной реализации](symbols-0709.md#sym-708979)

Комментарий исходника

```
! increments the iterator
```

<a id="sym-708401"></a>

## cv::MatConstIterator::operator ++

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3093 · prototype

```
MatConstIterator cv::MatConstIterator::operator ++(int)
```

[Разбор связанной реализации](symbols-0709.md#sym-708980)

Комментарий исходника

```
! increments the iterator
```

<a id="sym-708402"></a>

## cv::MatConstIterator::pos

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3095 · prototype

```
Point cv::MatConstIterator::pos() const
```

Комментарий исходника

```
! returns the current iterator position
```

<a id="sym-708403"></a>

## cv::MatConstIterator::pos

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3097 · prototype

```
void cv::MatConstIterator::pos(int * _idx) const
```

Комментарий исходника

```
! returns the current iterator position
```

<a id="sym-708404"></a>

## cv::MatConstIterator::lpos

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3099 · prototype

```
ptrdiff_t cv::MatConstIterator::lpos() const
```

Реализация для этой записи пока не установлена.

<a id="sym-708405"></a>

## cv::MatConstIterator::seek

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3100 · prototype

```
void cv::MatConstIterator::seek(ptrdiff_t ofs,bool relative=false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2281](symbols-0709.md#sym-708969) · [строка 2296](symbols-0709.md#sym-708970) · [строка 2311](symbols-0709.md#sym-708971) · [строка 2342](symbols-0709.md#sym-708975)

<a id="sym-708406"></a>

## cv::MatConstIterator::seek

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3101 · prototype

```
void cv::MatConstIterator::seek(const int * _idx,bool relative=false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2281](symbols-0709.md#sym-708969) · [строка 2296](symbols-0709.md#sym-708970) · [строка 2311](symbols-0709.md#sym-708971) · [строка 2342](symbols-0709.md#sym-708975)

<a id="sym-708407"></a>

## cv::MatConstIterator_::MatConstIterator_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3128 · prototype

```
cv::MatConstIterator_::MatConstIterator_()
```

[Разбор связанной реализации](symbols-0709.md#sym-708992)

Комментарий исходника

```
! default constructor
```

<a id="sym-708408"></a>

## cv::MatConstIterator_::MatConstIterator_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3130 · prototype

```
cv::MatConstIterator_::MatConstIterator_(const Mat_<_Tp> * _m)
```

[Разбор связанной реализации](symbols-0709.md#sym-708993)

Комментарий исходника

```
! constructor that sets the iterator to the beginning of the matrix
```

<a id="sym-708409"></a>

## cv::MatConstIterator_::MatConstIterator_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3132 · prototype

```
cv::MatConstIterator_::MatConstIterator_(const Mat_<_Tp> * _m,int _row,int _col=0)
```

[Разбор связанной реализации](symbols-0709.md#sym-708994)

Комментарий исходника

```
! constructor that sets the iterator to the specified element of the matrix
```

<a id="sym-708410"></a>

## cv::MatConstIterator_::MatConstIterator_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3134 · prototype

```
cv::MatConstIterator_::MatConstIterator_(const Mat_<_Tp> * _m,Point _pt)
```

[Разбор связанной реализации](symbols-0709.md#sym-708995)

Комментарий исходника

```
! constructor that sets the iterator to the specified element of the matrix
```

<a id="sym-708411"></a>

## cv::MatConstIterator_::MatConstIterator_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3136 · prototype

```
cv::MatConstIterator_::MatConstIterator_(const Mat_<_Tp> * _m,const int * _idx)
```

Комментарий исходника

```
! constructor that sets the iterator to the specified element of the matrix
```

<a id="sym-708412"></a>

## cv::MatConstIterator_::MatConstIterator_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3138 · prototype

```
cv::MatConstIterator_::MatConstIterator_(const MatConstIterator_ & it)
```

[Разбор связанной реализации](symbols-0709.md#sym-708996)

Комментарий исходника

```
! copy constructor
```

<a id="sym-708413"></a>

## cv::MatConstIterator_::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3141 · prototype

```
MatConstIterator_ & cv::MatConstIterator_::operator =(const MatConstIterator_ & it)
```

Комментарий исходника

```
! copy operator
```

<a id="sym-708414"></a>

## cv::MatConstIterator_::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3143 · prototype

```
const _Tp & cv::MatConstIterator_::operator *() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708998)

Комментарий исходника

```
! returns the current matrix element
```

<a id="sym-708415"></a>

## cv::MatConstIterator_::operator []

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3145 · prototype

```
const _Tp & cv::MatConstIterator_::operator [](ptrdiff_t i) const
```

[Разбор связанной реализации](symbols-0710.md#sym-709011)

Комментарий исходника

```
! returns the i-th matrix element, relative to the current
```

<a id="sym-708416"></a>

## cv::MatConstIterator_::operator +=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3148 · prototype

```
MatConstIterator_ & cv::MatConstIterator_::operator +=(ptrdiff_t ofs)
```

Комментарий исходника

```
! shifts the iterator forward by the specified number of elements
```

<a id="sym-708417"></a>

## cv::MatConstIterator_::operator -=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3150 · prototype

```
MatConstIterator_ & cv::MatConstIterator_::operator -=(ptrdiff_t ofs)
```

Комментарий исходника

```
! shifts the iterator backward by the specified number of elements
```

<a id="sym-708418"></a>

## cv::MatConstIterator_::operator --

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3152 · prototype

```
MatConstIterator_ & cv::MatConstIterator_::operator --()
```

Комментарий исходника

```
! decrements the iterator
```

<a id="sym-708419"></a>

## cv::MatConstIterator_::operator --

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3154 · prototype

```
MatConstIterator_ cv::MatConstIterator_::operator --(int)
```

Комментарий исходника

```
! decrements the iterator
```

<a id="sym-708420"></a>

## cv::MatConstIterator_::operator ++

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3156 · prototype

```
MatConstIterator_ & cv::MatConstIterator_::operator ++()
```

Комментарий исходника

```
! increments the iterator
```

<a id="sym-708421"></a>

## cv::MatConstIterator_::operator ++

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3158 · prototype

```
MatConstIterator_ cv::MatConstIterator_::operator ++(int)
```

Комментарий исходника

```
! increments the iterator
```

<a id="sym-708422"></a>

## cv::MatConstIterator_::pos

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3160 · prototype

```
Point cv::MatConstIterator_::pos() const
```

[Разбор связанной реализации](symbols-0710.md#sym-709005)

Комментарий исходника

```
! returns the current iterator position
```

<a id="sym-708423"></a>

## cv::MatIterator_::MatIterator_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3179 · prototype

```
cv::MatIterator_::MatIterator_()
```

[Разбор связанной реализации](symbols-0710.md#sym-709012)

Комментарий исходника

```
! the default constructor
```

<a id="sym-708424"></a>

## cv::MatIterator_::MatIterator_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3181 · prototype

```
cv::MatIterator_::MatIterator_(Mat_<_Tp> * _m)
```

[Разбор связанной реализации](symbols-0710.md#sym-709013)

Комментарий исходника

```
! constructor that sets the iterator to the beginning of the matrix
```

<a id="sym-708425"></a>

## cv::MatIterator_::MatIterator_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3183 · prototype

```
cv::MatIterator_::MatIterator_(Mat_<_Tp> * _m,int _row,int _col=0)
```

[Разбор связанной реализации](symbols-0710.md#sym-709014)

Комментарий исходника

```
! constructor that sets the iterator to the specified element of the matrix
```

<a id="sym-708426"></a>

## cv::MatIterator_::MatIterator_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3185 · prototype

```
cv::MatIterator_::MatIterator_(Mat_<_Tp> * _m,Point _pt)
```

[Разбор связанной реализации](symbols-0710.md#sym-709015)

Комментарий исходника

```
! constructor that sets the iterator to the specified element of the matrix
```

<a id="sym-708427"></a>

## cv::MatIterator_::MatIterator_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3187 · prototype

```
cv::MatIterator_::MatIterator_(Mat_<_Tp> * _m,const int * _idx)
```

[Разбор связанной реализации](symbols-0710.md#sym-709016)

Комментарий исходника

```
! constructor that sets the iterator to the specified element of the matrix
```

<a id="sym-708428"></a>

## cv::MatIterator_::MatIterator_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3189 · prototype

```
cv::MatIterator_::MatIterator_(const MatIterator_ & it)
```

[Разбор связанной реализации](symbols-0710.md#sym-709017)

Комментарий исходника

```
! copy constructor
```

<a id="sym-708429"></a>

## cv::MatIterator_::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3191 · prototype

```
MatIterator_ & cv::MatIterator_::operator =(const MatIterator_<_Tp> & it)
```

Комментарий исходника

```
! copy operator
```

<a id="sym-708430"></a>

## cv::MatIterator_::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3194 · prototype

```
_Tp & cv::MatIterator_::operator *() const
```

[Разбор связанной реализации](symbols-0710.md#sym-709019)

Комментарий исходника

```
! returns the current matrix element
```

<a id="sym-708431"></a>

## cv::MatIterator_::operator []

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3196 · prototype

```
_Tp & cv::MatIterator_::operator [](ptrdiff_t i) const
```

[Разбор связанной реализации](symbols-0710.md#sym-709026)

Комментарий исходника

```
! returns the i-th matrix element, relative to the current
```

<a id="sym-708432"></a>

## cv::MatIterator_::operator +=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3199 · prototype

```
MatIterator_ & cv::MatIterator_::operator +=(ptrdiff_t ofs)
```

Комментарий исходника

```
! shifts the iterator forward by the specified number of elements
```

<a id="sym-708433"></a>

## cv::MatIterator_::operator -=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3201 · prototype

```
MatIterator_ & cv::MatIterator_::operator -=(ptrdiff_t ofs)
```

Комментарий исходника

```
! shifts the iterator backward by the specified number of elements
```

<a id="sym-708434"></a>

## cv::MatIterator_::operator --

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3203 · prototype

```
MatIterator_ & cv::MatIterator_::operator --()
```

Комментарий исходника

```
! decrements the iterator
```

<a id="sym-708435"></a>

## cv::MatIterator_::operator --

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3205 · prototype

```
MatIterator_ cv::MatIterator_::operator --(int)
```

Комментарий исходника

```
! decrements the iterator
```

<a id="sym-708436"></a>

## cv::MatIterator_::operator ++

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3207 · prototype

```
MatIterator_ & cv::MatIterator_::operator ++()
```

Комментарий исходника

```
! increments the iterator
```

<a id="sym-708437"></a>

## cv::MatIterator_::operator ++

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3209 · prototype

```
MatIterator_ cv::MatIterator_::operator ++(int)
```

Комментарий исходника

```
! increments the iterator
```

<a id="sym-708438"></a>

## cv::SparseMatConstIterator::SparseMatConstIterator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3232 · prototype

```
cv::SparseMatConstIterator::SparseMatConstIterator()
```

[Разбор связанной реализации](symbols-0710.md#sym-709032)

Комментарий исходника

```
! the default constructor
```

<a id="sym-708439"></a>

## cv::SparseMatConstIterator::SparseMatConstIterator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3234 · prototype

```
cv::SparseMatConstIterator::SparseMatConstIterator(const SparseMat * _m)
```

Комментарий исходника

```
! the full constructor setting the iterator to the first sparse matrix element
```

<a id="sym-708440"></a>

## cv::SparseMatConstIterator::SparseMatConstIterator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3236 · prototype

```
cv::SparseMatConstIterator::SparseMatConstIterator(const SparseMatConstIterator & it)
```

[Разбор связанной реализации](symbols-0710.md#sym-709033)

Комментарий исходника

```
! the copy constructor
```

<a id="sym-708441"></a>

## cv::SparseMatConstIterator::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3239 · prototype

```
SparseMatConstIterator & cv::SparseMatConstIterator::operator =(const SparseMatConstIterator & it)
```

[Разбор связанной реализации](symbols-0710.md#sym-709034)

Комментарий исходника

```
! the assignment operator
```

<a id="sym-708442"></a>

## cv::SparseMatConstIterator::value

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3242 · prototype

```
const _Tp & cv::SparseMatConstIterator::value() const
```

[Разбор связанной реализации](symbols-0710.md#sym-709035)

Комментарий исходника

```
! template method returning the current matrix element
```

<a id="sym-708443"></a>

## cv::SparseMatConstIterator::node

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3244 · prototype

```
const SparseMat::Node * cv::SparseMatConstIterator::node() const
```

[Разбор связанной реализации](symbols-0710.md#sym-709036)

Комментарий исходника

```
! returns the current node of the sparse matrix. it.node->idx is the current element index
```

<a id="sym-708444"></a>

## cv::SparseMatConstIterator::operator --

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3247 · prototype

```
SparseMatConstIterator & cv::SparseMatConstIterator::operator --()
```

Комментарий исходника

```
! moves iterator to the previous element
```

<a id="sym-708445"></a>

## cv::SparseMatConstIterator::operator --

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3249 · prototype

```
SparseMatConstIterator cv::SparseMatConstIterator::operator --(int)
```

Комментарий исходника

```
! moves iterator to the previous element
```

<a id="sym-708446"></a>

## cv::SparseMatConstIterator::operator ++

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3251 · prototype

```
SparseMatConstIterator & cv::SparseMatConstIterator::operator ++()
```

Комментарий исходника

```
! moves iterator to the next element
```

<a id="sym-708447"></a>

## cv::SparseMatConstIterator::operator ++

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3253 · prototype

```
SparseMatConstIterator cv::SparseMatConstIterator::operator ++(int)
```

[Разбор связанной реализации](symbols-0710.md#sym-709037)

Комментарий исходника

```
! moves iterator to the next element
```

<a id="sym-708448"></a>

## cv::SparseMatConstIterator::seekEnd

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3256 · prototype

```
void cv::SparseMatConstIterator::seekEnd()
```

[Разбор связанной реализации](symbols-0710.md#sym-709038)

Комментарий исходника

```
! moves iterator to the element after the last element
```

<a id="sym-708449"></a>

## cv::SparseMatIterator::SparseMatIterator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3276 · prototype

```
cv::SparseMatIterator::SparseMatIterator()
```

[Разбор связанной реализации](symbols-0710.md#sym-709041)

Комментарий исходника

```
! the default constructor
```

<a id="sym-708450"></a>

## cv::SparseMatIterator::SparseMatIterator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3278 · prototype

```
cv::SparseMatIterator::SparseMatIterator(SparseMat * _m)
```

[Разбор связанной реализации](symbols-0710.md#sym-709042)

Комментарий исходника

```
! the full constructor setting the iterator to the first sparse matrix element
```

<a id="sym-708451"></a>

## cv::SparseMatIterator::SparseMatIterator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3280 · prototype

```
cv::SparseMatIterator::SparseMatIterator(SparseMat * _m,const int * idx)
```

Комментарий исходника

```
! the full constructor setting the iterator to the specified sparse matrix element
```

<a id="sym-708452"></a>

## cv::SparseMatIterator::SparseMatIterator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3282 · prototype

```
cv::SparseMatIterator::SparseMatIterator(const SparseMatIterator & it)
```

[Разбор связанной реализации](symbols-0710.md#sym-709043)

Комментарий исходника

```
! the copy constructor
```

<a id="sym-708453"></a>

## cv::SparseMatIterator::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3285 · prototype

```
SparseMatIterator & cv::SparseMatIterator::operator =(const SparseMatIterator & it)
```

[Разбор связанной реализации](symbols-0710.md#sym-709044)

Комментарий исходника

```
! the assignment operator
```

<a id="sym-708454"></a>

## cv::SparseMatIterator::value

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3287 · prototype

```
_Tp & cv::SparseMatIterator::value() const
```

[Разбор связанной реализации](symbols-0710.md#sym-709045)

Комментарий исходника

```
! returns read-write reference to the current sparse matrix element
```

<a id="sym-708455"></a>

## cv::SparseMatIterator::node

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3289 · prototype

```
SparseMat::Node * cv::SparseMatIterator::node() const
```

[Разбор связанной реализации](symbols-0710.md#sym-709046)

Комментарий исходника

```
! returns pointer to the current sparse matrix node. it.node->idx is the index of the current element (do not modify it!)
```

<a id="sym-708456"></a>

## cv::SparseMatIterator::operator ++

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3292 · prototype

```
SparseMatIterator & cv::SparseMatIterator::operator ++()
```

[Разбор связанной реализации](symbols-0710.md#sym-709047)

Комментарий исходника

```
! moves iterator to the next element
```

<a id="sym-708457"></a>

## cv::SparseMatIterator::operator ++

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3294 · prototype

```
SparseMatIterator cv::SparseMatIterator::operator ++(int)
```

[Разбор связанной реализации](symbols-0710.md#sym-709048)

Комментарий исходника

```
! moves iterator to the next element
```

<a id="sym-708458"></a>

## cv::SparseMatConstIterator_::SparseMatConstIterator_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3313 · prototype

```
cv::SparseMatConstIterator_::SparseMatConstIterator_()
```

[Разбор связанной реализации](symbols-0710.md#sym-709049)

Комментарий исходника

```
! the default constructor
```

<a id="sym-708459"></a>

## cv::SparseMatConstIterator_::SparseMatConstIterator_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3315 · prototype

```
cv::SparseMatConstIterator_::SparseMatConstIterator_(const SparseMat_<_Tp> * _m)
```

[Разбор связанной реализации](symbols-0710.md#sym-709050)

Комментарий исходника

```
! the full constructor setting the iterator to the first sparse matrix element
```

<a id="sym-708460"></a>

## cv::SparseMatConstIterator_::SparseMatConstIterator_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3316 · prototype

```
cv::SparseMatConstIterator_::SparseMatConstIterator_(const SparseMat * _m)
```

[Разбор связанной реализации](symbols-0710.md#sym-709051)

<a id="sym-708461"></a>

## cv::SparseMatConstIterator_::SparseMatConstIterator_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3318 · prototype

```
cv::SparseMatConstIterator_::SparseMatConstIterator_(const SparseMatConstIterator_ & it)
```

Комментарий исходника

```
! the copy constructor
```

<a id="sym-708462"></a>

## cv::SparseMatConstIterator_::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3321 · prototype

```
SparseMatConstIterator_ & cv::SparseMatConstIterator_::operator =(const SparseMatConstIterator_ & it)
```

Комментарий исходника

```
! the assignment operator
```

<a id="sym-708463"></a>

## cv::SparseMatConstIterator_::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3323 · prototype

```
const _Tp & cv::SparseMatConstIterator_::operator *() const
```

[Разбор связанной реализации](symbols-0710.md#sym-709054)

Комментарий исходника

```
! the element access operator
```

<a id="sym-708464"></a>

## cv::SparseMatConstIterator_::operator ++

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3326 · prototype

```
SparseMatConstIterator_ & cv::SparseMatConstIterator_::operator ++()
```

Комментарий исходника

```
! moves iterator to the next element
```

<a id="sym-708465"></a>

## cv::SparseMatConstIterator_::operator ++

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3328 · prototype

```
SparseMatConstIterator_ cv::SparseMatConstIterator_::operator ++(int)
```

Комментарий исходника

```
! moves iterator to the next element
```

<a id="sym-708466"></a>

## cv::SparseMatIterator_::SparseMatIterator_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3347 · prototype

```
cv::SparseMatIterator_::SparseMatIterator_()
```

[Разбор связанной реализации](symbols-0710.md#sym-709057)

Комментарий исходника

```
! the default constructor
```

<a id="sym-708467"></a>

## cv::SparseMatIterator_::SparseMatIterator_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3349 · prototype

```
cv::SparseMatIterator_::SparseMatIterator_(SparseMat_<_Tp> * _m)
```

[Разбор связанной реализации](symbols-0710.md#sym-709058)

Комментарий исходника

```
! the full constructor setting the iterator to the first sparse matrix element
```

<a id="sym-708468"></a>

## cv::SparseMatIterator_::SparseMatIterator_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3350 · prototype

```
cv::SparseMatIterator_::SparseMatIterator_(SparseMat * _m)
```

[Разбор связанной реализации](symbols-0710.md#sym-709059)

<a id="sym-708469"></a>

## cv::SparseMatIterator_::SparseMatIterator_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3352 · prototype

```
cv::SparseMatIterator_::SparseMatIterator_(const SparseMatIterator_ & it)
```

Комментарий исходника

```
! the copy constructor
```

<a id="sym-708470"></a>

## cv::SparseMatIterator_::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3355 · prototype

```
SparseMatIterator_ & cv::SparseMatIterator_::operator =(const SparseMatIterator_ & it)
```

Комментарий исходника

```
! the assignment operator
```

<a id="sym-708471"></a>

## cv::SparseMatIterator_::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3357 · prototype

```
_Tp & cv::SparseMatIterator_::operator *() const
```

[Разбор связанной реализации](symbols-0710.md#sym-709062)

Комментарий исходника

```
! returns the reference to the current element
```

<a id="sym-708472"></a>

## cv::SparseMatIterator_::operator ++

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3360 · prototype

```
SparseMatIterator_ & cv::SparseMatIterator_::operator ++()
```

Комментарий исходника

```
! moves the iterator to the next element
```

<a id="sym-708473"></a>

## cv::SparseMatIterator_::operator ++

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3362 · prototype

```
SparseMatIterator_ cv::SparseMatIterator_::operator ++(int)
```

Комментарий исходника

```
! moves the iterator to the next element
```

<a id="sym-708474"></a>

## cv::NAryMatIterator::NAryMatIterator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3433 · prototype

```
cv::NAryMatIterator::NAryMatIterator()
```

Комментарий исходника

```
! the default constructor
```

<a id="sym-708475"></a>

## cv::NAryMatIterator::NAryMatIterator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3435 · prototype

```
cv::NAryMatIterator::NAryMatIterator(const Mat ** arrays,uchar ** ptrs,int narrays=-1)
```

Комментарий исходника

```
! the full constructor taking arbitrary number of n-dim matrices
```

<a id="sym-708476"></a>

## cv::NAryMatIterator::NAryMatIterator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3437 · prototype

```
cv::NAryMatIterator::NAryMatIterator(const Mat ** arrays,Mat * planes,int narrays=-1)
```

Комментарий исходника

```
! the full constructor taking arbitrary number of n-dim matrices
```

<a id="sym-708477"></a>

## cv::NAryMatIterator::init

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3439 · prototype

```
void cv::NAryMatIterator::init(const Mat ** arrays,Mat * planes,uchar ** ptrs,int narrays=-1)
```

Комментарий исходника

```
! the separate iterator initialization method
```

<a id="sym-708478"></a>

## cv::NAryMatIterator::operator ++

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3442 · prototype

```
NAryMatIterator & cv::NAryMatIterator::operator ++()
```

Комментарий исходника

```
! proceeds to the next plane of every iterated matrix
```

<a id="sym-708479"></a>

## cv::NAryMatIterator::operator ++

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3444 · prototype

```
NAryMatIterator cv::NAryMatIterator::operator ++(int)
```

Комментарий исходника

```
! proceeds to the next plane of every iterated matrix (postfix increment operator)
```

<a id="sym-708480"></a>

## cv::MatOp::MatOp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3470 · prototype

```
cv::MatOp::MatOp()
```

Вхождение вызова · строки 3470–3470

```
3470 В теле другой функции вызывается MatOp(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-708481"></a>

## cv::MatOp::~MatOp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3471 · prototype

```
cv::MatOp::~MatOp()
```

Реализация для этой записи пока не установлена.

<a id="sym-708482"></a>

## cv::MatOp::elementWise

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3473 · prototype

```
bool cv::MatOp::elementWise(const MatExpr & expr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-708483"></a>

## cv::MatOp::assign

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3474 · prototype

```
void cv::MatOp::assign(const MatExpr & expr,Mat & m,int type=-1) const
```

Явное объявление · строки 3474–3474

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-708484"></a>

## cv::MatOp::roi

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3475 · prototype

```
void cv::MatOp::roi(const MatExpr & expr,const Range & rowRange,const Range & colRange,MatExpr & res) const
```

Реализация для этой записи пока не установлена.

<a id="sym-708485"></a>

## cv::MatOp::diag

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3477 · prototype

```
void cv::MatOp::diag(const MatExpr & expr,int d,MatExpr & res) const
```

Реализация для этой записи пока не установлена.

<a id="sym-708486"></a>

## cv::MatOp::augAssignAdd

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3478 · prototype

```
void cv::MatOp::augAssignAdd(const MatExpr & expr,Mat & m) const
```

Реализация для этой записи пока не установлена.

<a id="sym-708487"></a>

## cv::MatOp::augAssignSubtract

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3479 · prototype

```
void cv::MatOp::augAssignSubtract(const MatExpr & expr,Mat & m) const
```

Реализация для этой записи пока не установлена.

<a id="sym-708488"></a>

## cv::MatOp::augAssignMultiply

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3480 · prototype

```
void cv::MatOp::augAssignMultiply(const MatExpr & expr,Mat & m) const
```

Реализация для этой записи пока не установлена.

<a id="sym-708489"></a>

## cv::MatOp::augAssignDivide

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3481 · prototype

```
void cv::MatOp::augAssignDivide(const MatExpr & expr,Mat & m) const
```

Реализация для этой записи пока не установлена.

<a id="sym-708490"></a>

## cv::MatOp::augAssignAnd

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3482 · prototype

```
void cv::MatOp::augAssignAnd(const MatExpr & expr,Mat & m) const
```

Реализация для этой записи пока не установлена.

<a id="sym-708491"></a>

## cv::MatOp::augAssignOr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3483 · prototype

```
void cv::MatOp::augAssignOr(const MatExpr & expr,Mat & m) const
```

Реализация для этой записи пока не установлена.

<a id="sym-708492"></a>

## cv::MatOp::augAssignXor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3484 · prototype

```
void cv::MatOp::augAssignXor(const MatExpr & expr,Mat & m) const
```

Реализация для этой записи пока не установлена.

<a id="sym-708493"></a>

## cv::MatOp::add

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3486 · prototype

```
void cv::MatOp::add(const MatExpr & expr1,const MatExpr & expr2,MatExpr & res) const
```

Реализация для этой записи пока не установлена.

<a id="sym-708494"></a>

## cv::MatOp::add

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3487 · prototype

```
void cv::MatOp::add(const MatExpr & expr1,const Scalar & s,MatExpr & res) const
```

Реализация для этой записи пока не установлена.

<a id="sym-708495"></a>

## cv::MatOp::subtract

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3489 · prototype

```
void cv::MatOp::subtract(const MatExpr & expr1,const MatExpr & expr2,MatExpr & res) const
```

Реализация для этой записи пока не установлена.

<a id="sym-708496"></a>

## cv::MatOp::subtract

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3490 · prototype

```
void cv::MatOp::subtract(const Scalar & s,const MatExpr & expr,MatExpr & res) const
```

Реализация для этой записи пока не установлена.

<a id="sym-708497"></a>

## cv::MatOp::multiply

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3492 · prototype

```
void cv::MatOp::multiply(const MatExpr & expr1,const MatExpr & expr2,MatExpr & res,double scale=1) const
```

Реализация для этой записи пока не установлена.

<a id="sym-708498"></a>

## cv::MatOp::multiply

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3493 · prototype

```
void cv::MatOp::multiply(const MatExpr & expr1,double s,MatExpr & res) const
```

Реализация для этой записи пока не установлена.

<a id="sym-708499"></a>

## cv::MatOp::divide

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3495 · prototype

```
void cv::MatOp::divide(const MatExpr & expr1,const MatExpr & expr2,MatExpr & res,double scale=1) const
```

Реализация для этой записи пока не установлена.

<a id="sym-708500"></a>

## cv::MatOp::divide

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3496 · prototype

```
void cv::MatOp::divide(double s,const MatExpr & expr,MatExpr & res) const
```

Реализация для этой записи пока не установлена.

<a id="sym-708501"></a>

## cv::MatOp::abs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3498 · prototype

```
void cv::MatOp::abs(const MatExpr & expr,MatExpr & res) const
```

Реализация для этой записи пока не установлена.

<a id="sym-708502"></a>

## cv::MatOp::transpose

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3500 · prototype

```
void cv::MatOp::transpose(const MatExpr & expr,MatExpr & res) const
```

Реализация для этой записи пока не установлена.

<a id="sym-708503"></a>

## cv::MatOp::matmul

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3501 · prototype

```
void cv::MatOp::matmul(const MatExpr & expr1,const MatExpr & expr2,MatExpr & res) const
```

Реализация для этой записи пока не установлена.

<a id="sym-708504"></a>

## cv::MatOp::invert

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3502 · prototype

```
void cv::MatOp::invert(const MatExpr & expr,int method,MatExpr & res) const
```

Реализация для этой записи пока не установлена.

<a id="sym-708505"></a>

## cv::MatOp::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3504 · prototype

```
Size cv::MatOp::size(const MatExpr & expr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-708506"></a>

## cv::MatOp::type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3505 · prototype

```
int cv::MatOp::type(const MatExpr & expr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-708507"></a>

## cv::MatExpr::MatExpr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3557 · prototype

```
cv::MatExpr::MatExpr()
```

[Разбор связанной реализации](symbols-0710.md#sym-709078)

<a id="sym-708508"></a>

## cv::MatExpr::MatExpr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3558 · prototype

```
cv::MatExpr::MatExpr(const Mat & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-708509"></a>

## cv::MatExpr::MatExpr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3560 · prototype

```
cv::MatExpr::MatExpr(const MatOp * _op,int _flags,const Mat & _a=Mat (),const Mat & _b=Mat (),const Mat & _c=Mat (),double _alpha=1,double _beta=1,const Scalar & _s=Scalar ())
```

[Разбор связанной реализации](symbols-0710.md#sym-709079)

<a id="sym-708510"></a>

## cv::MatExpr::operator Mat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3563 · prototype

```
cv::MatExpr::operator Mat() const
```

[Разбор связанной реализации](symbols-0710.md#sym-709080)

<a id="sym-708511"></a>

## cv::MatExpr::operator Mat_<_Tp>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3564 · prototype

```
cv::MatExpr::operator Mat_<_Tp>() const
```

[Разбор связанной реализации](symbols-0710.md#sym-709081)

<a id="sym-708512"></a>

## cv::MatExpr::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3566 · prototype

```
Size cv::MatExpr::size() const
```

Реализация для этой записи пока не установлена.

<a id="sym-708513"></a>

## cv::MatExpr::type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3567 · prototype

```
int cv::MatExpr::type() const
```

Реализация для этой записи пока не установлена.

<a id="sym-708514"></a>

## cv::MatExpr::row

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3569 · prototype

```
MatExpr cv::MatExpr::row(int y) const
```

Реализация для этой записи пока не установлена.

<a id="sym-708515"></a>

## cv::MatExpr::col

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3570 · prototype

```
MatExpr cv::MatExpr::col(int x) const
```

Реализация для этой записи пока не установлена.

<a id="sym-708516"></a>

## cv::MatExpr::diag

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3571 · prototype

```
MatExpr cv::MatExpr::diag(int d=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-708517"></a>

## cv::MatExpr::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3572 · prototype

```
MatExpr cv::MatExpr::operator ()(const Range & rowRange,const Range & colRange) const
```

Реализация для этой записи пока не установлена.

<a id="sym-708518"></a>

## cv::MatExpr::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3573 · prototype

```
MatExpr cv::MatExpr::operator ()(const Rect & roi) const
```

Реализация для этой записи пока не установлена.

<a id="sym-708519"></a>

## cv::MatExpr::t

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3575 · prototype

```
MatExpr cv::MatExpr::t() const
```

Реализация для этой записи пока не установлена.

<a id="sym-708520"></a>

## cv::MatExpr::inv

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3576 · prototype

```
MatExpr cv::MatExpr::inv(int method=DECOMP_LU) const
```

Реализация для этой записи пока не установлена.

<a id="sym-708521"></a>

## cv::MatExpr::mul

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3577 · prototype

```
MatExpr cv::MatExpr::mul(const MatExpr & e,double scale=1) const
```

Реализация для этой записи пока не установлена.

<a id="sym-708522"></a>

## cv::MatExpr::mul

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3578 · prototype

```
MatExpr cv::MatExpr::mul(const Mat & m,double scale=1) const
```

Реализация для этой записи пока не установлена.

<a id="sym-708523"></a>

## cv::MatExpr::cross

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3580 · prototype

```
Mat cv::MatExpr::cross(const Mat & m) const
```

Реализация для этой записи пока не установлена.

<a id="sym-708524"></a>

## cv::MatExpr::dot

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3581 · prototype

```
double cv::MatExpr::dot(const Mat & m) const
```

Реализация для этой записи пока не установлена.

<a id="sym-708525"></a>

## cv::MatExpr::swap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3583 · prototype

```
void cv::MatExpr::swap(MatExpr & b)
```

Реализация для этой записи пока не установлена.

<a id="sym-708526"></a>

## cv::operator +

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3597 · prototype

```
CV_EXPORTS MatExpr cv::operator +(const Mat & a,const Mat & b)
```

Комментарий исходника

```
! @relates cv::MatExpr
! @{
```

<a id="sym-708527"></a>

## cv::operator +

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3598 · prototype

```
CV_EXPORTS MatExpr cv::operator +(const Mat & a,const Scalar & s)
```

Реализация для этой записи пока не установлена.

<a id="sym-708528"></a>

## cv::operator +

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3599 · prototype

```
CV_EXPORTS MatExpr cv::operator +(const Scalar & s,const Mat & a)
```

Реализация для этой записи пока не установлена.

<a id="sym-708529"></a>

## cv::operator +

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3600 · prototype

```
CV_EXPORTS MatExpr cv::operator +(const MatExpr & e,const Mat & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-708530"></a>

## cv::operator +

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3601 · prototype

```
CV_EXPORTS MatExpr cv::operator +(const Mat & m,const MatExpr & e)
```

Реализация для этой записи пока не установлена.

<a id="sym-708531"></a>

## cv::operator +

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3602 · prototype

```
CV_EXPORTS MatExpr cv::operator +(const MatExpr & e,const Scalar & s)
```

Реализация для этой записи пока не установлена.

<a id="sym-708532"></a>

## cv::operator +

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3603 · prototype

```
CV_EXPORTS MatExpr cv::operator +(const Scalar & s,const MatExpr & e)
```

Реализация для этой записи пока не установлена.

<a id="sym-708533"></a>

## cv::operator +

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3604 · prototype

```
CV_EXPORTS MatExpr cv::operator +(const MatExpr & e1,const MatExpr & e2)
```

Реализация для этой записи пока не установлена.

<a id="sym-708534"></a>

## cv::operator +

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3606 · function

```
MatExpr cv::operator +(const Mat & a,const Matx<_Tp,m,n> & b)
```

AST · строки 3606–3606

```
3606 Возвращает a + Mat(b)
```

<a id="sym-708535"></a>

## cv::operator +

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3608 · function

```
MatExpr cv::operator +(const Matx<_Tp,m,n> & a,const Mat & b)
```

AST · строки 3608–3608

```
3608 Возвращает Mat(a) + b
```

<a id="sym-708536"></a>

## cv::operator -

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3610 · prototype

```
CV_EXPORTS MatExpr cv::operator -(const Mat & a,const Mat & b)
```

Реализация для этой записи пока не установлена.

<a id="sym-708537"></a>

## cv::operator -

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3611 · prototype

```
CV_EXPORTS MatExpr cv::operator -(const Mat & a,const Scalar & s)
```

Реализация для этой записи пока не установлена.

<a id="sym-708538"></a>

## cv::operator -

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3612 · prototype

```
CV_EXPORTS MatExpr cv::operator -(const Scalar & s,const Mat & a)
```

Реализация для этой записи пока не установлена.

<a id="sym-708539"></a>

## cv::operator -

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3613 · prototype

```
CV_EXPORTS MatExpr cv::operator -(const MatExpr & e,const Mat & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-708540"></a>

## cv::operator -

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3614 · prototype

```
CV_EXPORTS MatExpr cv::operator -(const Mat & m,const MatExpr & e)
```

Реализация для этой записи пока не установлена.

<a id="sym-708541"></a>

## cv::operator -

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3615 · prototype

```
CV_EXPORTS MatExpr cv::operator -(const MatExpr & e,const Scalar & s)
```

Реализация для этой записи пока не установлена.

<a id="sym-708542"></a>

## cv::operator -

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3616 · prototype

```
CV_EXPORTS MatExpr cv::operator -(const Scalar & s,const MatExpr & e)
```

Реализация для этой записи пока не установлена.

<a id="sym-708543"></a>

## cv::operator -

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3617 · prototype

```
CV_EXPORTS MatExpr cv::operator -(const MatExpr & e1,const MatExpr & e2)
```

Реализация для этой записи пока не установлена.

<a id="sym-708544"></a>

## cv::operator -

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3619 · function

```
MatExpr cv::operator -(const Mat & a,const Matx<_Tp,m,n> & b)
```

AST · строки 3619–3619

```
3619 Возвращает a - Mat(b)
```

<a id="sym-708545"></a>

## cv::operator -

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3621 · function

```
MatExpr cv::operator -(const Matx<_Tp,m,n> & a,const Mat & b)
```

AST · строки 3621–3621

```
3621 Возвращает Mat(a) - b
```

<a id="sym-708546"></a>

## cv::operator -

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3623 · prototype

```
CV_EXPORTS MatExpr cv::operator -(const Mat & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-708547"></a>

## cv::operator -

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3624 · prototype

```
CV_EXPORTS MatExpr cv::operator -(const MatExpr & e)
```

Реализация для этой записи пока не установлена.

<a id="sym-708548"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3626 · prototype

```
CV_EXPORTS MatExpr cv::operator *(const Mat & a,const Mat & b)
```

Реализация для этой записи пока не установлена.

<a id="sym-708549"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3627 · prototype

```
CV_EXPORTS MatExpr cv::operator *(const Mat & a,double s)
```

Реализация для этой записи пока не установлена.

<a id="sym-708550"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3628 · prototype

```
CV_EXPORTS MatExpr cv::operator *(double s,const Mat & a)
```

Реализация для этой записи пока не установлена.

<a id="sym-708551"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3629 · prototype

```
CV_EXPORTS MatExpr cv::operator *(const MatExpr & e,const Mat & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-708552"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3630 · prototype

```
CV_EXPORTS MatExpr cv::operator *(const Mat & m,const MatExpr & e)
```

Реализация для этой записи пока не установлена.

<a id="sym-708553"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3631 · prototype

```
CV_EXPORTS MatExpr cv::operator *(const MatExpr & e,double s)
```

Реализация для этой записи пока не установлена.

<a id="sym-708554"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3632 · prototype

```
CV_EXPORTS MatExpr cv::operator *(double s,const MatExpr & e)
```

Реализация для этой записи пока не установлена.

<a id="sym-708555"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3633 · prototype

```
CV_EXPORTS MatExpr cv::operator *(const MatExpr & e1,const MatExpr & e2)
```

Реализация для этой записи пока не установлена.

<a id="sym-708556"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3635 · function

```
MatExpr cv::operator *(const Mat & a,const Matx<_Tp,m,n> & b)
```

AST · строки 3635–3635

```
3635 Возвращает a * Mat(b)
```

<a id="sym-708557"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3637 · function

```
MatExpr cv::operator *(const Matx<_Tp,m,n> & a,const Mat & b)
```

AST · строки 3637–3637

```
3637 Возвращает Mat(a) * b
```

<a id="sym-708558"></a>

## cv::operator /

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3639 · prototype

```
CV_EXPORTS MatExpr cv::operator /(const Mat & a,const Mat & b)
```

Реализация для этой записи пока не установлена.

<a id="sym-708559"></a>

## cv::operator /

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3640 · prototype

```
CV_EXPORTS MatExpr cv::operator /(const Mat & a,double s)
```

Реализация для этой записи пока не установлена.

<a id="sym-708560"></a>

## cv::operator /

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3641 · prototype

```
CV_EXPORTS MatExpr cv::operator /(double s,const Mat & a)
```

Реализация для этой записи пока не установлена.

<a id="sym-708561"></a>

## cv::operator /

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3642 · prototype

```
CV_EXPORTS MatExpr cv::operator /(const MatExpr & e,const Mat & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-708562"></a>

## cv::operator /

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3643 · prototype

```
CV_EXPORTS MatExpr cv::operator /(const Mat & m,const MatExpr & e)
```

Реализация для этой записи пока не установлена.

<a id="sym-708563"></a>

## cv::operator /

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3644 · prototype

```
CV_EXPORTS MatExpr cv::operator /(const MatExpr & e,double s)
```

Реализация для этой записи пока не установлена.

<a id="sym-708564"></a>

## cv::operator /

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3645 · prototype

```
CV_EXPORTS MatExpr cv::operator /(double s,const MatExpr & e)
```

Реализация для этой записи пока не установлена.

<a id="sym-708565"></a>

## cv::operator /

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3646 · prototype

```
CV_EXPORTS MatExpr cv::operator /(const MatExpr & e1,const MatExpr & e2)
```

Реализация для этой записи пока не установлена.

<a id="sym-708566"></a>

## cv::operator /

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3648 · function

```
MatExpr cv::operator /(const Mat & a,const Matx<_Tp,m,n> & b)
```

AST · строки 3648–3648

```
3648 Возвращает a / Mat(b)
```

<a id="sym-708567"></a>

## cv::operator /

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3650 · function

```
MatExpr cv::operator /(const Matx<_Tp,m,n> & a,const Mat & b)
```

AST · строки 3650–3650

```
3650 Возвращает Mat(a) / b
```

<a id="sym-708568"></a>

## cv::operator <

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3652 · prototype

```
CV_EXPORTS MatExpr cv::operator <(const Mat & a,const Mat & b)
```

Реализация для этой записи пока не установлена.

<a id="sym-708569"></a>

## cv::operator <

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3653 · prototype

```
CV_EXPORTS MatExpr cv::operator <(const Mat & a,double s)
```

Реализация для этой записи пока не установлена.

<a id="sym-708570"></a>

## cv::operator <

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3654 · prototype

```
CV_EXPORTS MatExpr cv::operator <(double s,const Mat & a)
```

Реализация для этой записи пока не установлена.

<a id="sym-708571"></a>

## cv::operator <

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3656 · function

```
MatExpr cv::operator <(const Mat & a,const Matx<_Tp,m,n> & b)
```

AST · строки 3656–3656

```
3656 Возвращает a < Mat(b)
```

<a id="sym-708572"></a>

## cv::operator <

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3658 · function

```
MatExpr cv::operator <(const Matx<_Tp,m,n> & a,const Mat & b)
```

AST · строки 3658–3658

```
3658 Возвращает Mat(a) < b
```

<a id="sym-708573"></a>

## cv::operator <=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3660 · prototype

```
CV_EXPORTS MatExpr cv::operator <=(const Mat & a,const Mat & b)
```

Реализация для этой записи пока не установлена.

<a id="sym-708574"></a>

## cv::operator <=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3661 · prototype

```
CV_EXPORTS MatExpr cv::operator <=(const Mat & a,double s)
```

Реализация для этой записи пока не установлена.

<a id="sym-708575"></a>

## cv::operator <=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3662 · prototype

```
CV_EXPORTS MatExpr cv::operator <=(double s,const Mat & a)
```

Реализация для этой записи пока не установлена.

<a id="sym-708576"></a>

## cv::operator <=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3664 · function

```
MatExpr cv::operator <=(const Mat & a,const Matx<_Tp,m,n> & b)
```

AST · строки 3664–3664

```
3664 Возвращает a <= Mat(b)
```

<a id="sym-708577"></a>

## cv::operator <=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3666 · function

```
MatExpr cv::operator <=(const Matx<_Tp,m,n> & a,const Mat & b)
```

AST · строки 3666–3666

```
3666 Возвращает Mat(a) <= b
```

<a id="sym-708578"></a>

## cv::operator ==

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3668 · prototype

```
CV_EXPORTS MatExpr cv::operator ==(const Mat & a,const Mat & b)
```

Реализация для этой записи пока не установлена.

<a id="sym-708579"></a>

## cv::operator ==

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3669 · prototype

```
CV_EXPORTS MatExpr cv::operator ==(const Mat & a,double s)
```

Реализация для этой записи пока не установлена.

<a id="sym-708580"></a>

## cv::operator ==

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3670 · prototype

```
CV_EXPORTS MatExpr cv::operator ==(double s,const Mat & a)
```

Реализация для этой записи пока не установлена.

<a id="sym-708581"></a>

## cv::operator ==

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3672 · function

```
MatExpr cv::operator ==(const Mat & a,const Matx<_Tp,m,n> & b)
```

AST · строки 3672–3672

```
3672 Возвращает a == Mat(b)
```

<a id="sym-708582"></a>

## cv::operator ==

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3674 · function

```
MatExpr cv::operator ==(const Matx<_Tp,m,n> & a,const Mat & b)
```

AST · строки 3674–3674

```
3674 Возвращает Mat(a) == b
```

<a id="sym-708583"></a>

## cv::operator !=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3676 · prototype

```
CV_EXPORTS MatExpr cv::operator !=(const Mat & a,const Mat & b)
```

Реализация для этой записи пока не установлена.

<a id="sym-708584"></a>

## cv::operator !=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3677 · prototype

```
CV_EXPORTS MatExpr cv::operator !=(const Mat & a,double s)
```

Реализация для этой записи пока не установлена.

<a id="sym-708585"></a>

## cv::operator !=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3678 · prototype

```
CV_EXPORTS MatExpr cv::operator !=(double s,const Mat & a)
```

Реализация для этой записи пока не установлена.

<a id="sym-708586"></a>

## cv::operator !=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3680 · function

```
MatExpr cv::operator !=(const Mat & a,const Matx<_Tp,m,n> & b)
```

AST · строки 3680–3680

```
3680 Возвращает a != Mat(b)
```

<a id="sym-708587"></a>

## cv::operator !=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3682 · function

```
MatExpr cv::operator !=(const Matx<_Tp,m,n> & a,const Mat & b)
```

AST · строки 3682–3682

```
3682 Возвращает Mat(a) != b
```

<a id="sym-708588"></a>

## cv::operator >=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3684 · prototype

```
CV_EXPORTS MatExpr cv::operator >=(const Mat & a,const Mat & b)
```

Реализация для этой записи пока не установлена.

<a id="sym-708589"></a>

## cv::operator >=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3685 · prototype

```
CV_EXPORTS MatExpr cv::operator >=(const Mat & a,double s)
```

Реализация для этой записи пока не установлена.

<a id="sym-708590"></a>

## cv::operator >=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3686 · prototype

```
CV_EXPORTS MatExpr cv::operator >=(double s,const Mat & a)
```

Реализация для этой записи пока не установлена.

<a id="sym-708591"></a>

## cv::operator >=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3688 · function

```
MatExpr cv::operator >=(const Mat & a,const Matx<_Tp,m,n> & b)
```

AST · строки 3688–3688

```
3688 Возвращает a >= Mat(b)
```

<a id="sym-708592"></a>

## cv::operator >=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3690 · function

```
MatExpr cv::operator >=(const Matx<_Tp,m,n> & a,const Mat & b)
```

AST · строки 3690–3690

```
3690 Возвращает Mat(a) >= b
```

<a id="sym-708593"></a>

## cv::operator >

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3692 · prototype

```
CV_EXPORTS MatExpr cv::operator >(const Mat & a,const Mat & b)
```

Реализация для этой записи пока не установлена.

<a id="sym-708594"></a>

## cv::operator >

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3693 · prototype

```
CV_EXPORTS MatExpr cv::operator >(const Mat & a,double s)
```

Реализация для этой записи пока не установлена.

<a id="sym-708595"></a>

## cv::operator >

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3694 · prototype

```
CV_EXPORTS MatExpr cv::operator >(double s,const Mat & a)
```

Реализация для этой записи пока не установлена.

<a id="sym-708596"></a>

## cv::operator >

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3696 · function

```
MatExpr cv::operator >(const Mat & a,const Matx<_Tp,m,n> & b)
```

AST · строки 3696–3696

```
3696 Возвращает a > Mat(b)
```

<a id="sym-708597"></a>

## cv::operator >

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3698 · function

```
MatExpr cv::operator >(const Matx<_Tp,m,n> & a,const Mat & b)
```

AST · строки 3698–3698

```
3698 Возвращает Mat(a) > b
```

<a id="sym-708598"></a>

## cv::operator &

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3700 · prototype

```
CV_EXPORTS MatExpr cv::operator &(const Mat & a,const Mat & b)
```

Реализация для этой записи пока не установлена.

<a id="sym-708599"></a>

## cv::operator &

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3701 · prototype

```
CV_EXPORTS MatExpr cv::operator &(const Mat & a,const Scalar & s)
```

Реализация для этой записи пока не установлена.

<a id="sym-708600"></a>

## cv::operator &

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3702 · prototype

```
CV_EXPORTS MatExpr cv::operator &(const Scalar & s,const Mat & a)
```

Реализация для этой записи пока не установлена.

<a id="sym-708601"></a>

## cv::operator &

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3704 · function

```
MatExpr cv::operator &(const Mat & a,const Matx<_Tp,m,n> & b)
```

AST · строки 3704–3704

```
3704 Возвращает a & Mat(b)
```

<a id="sym-708602"></a>

## cv::operator &

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3706 · function

```
MatExpr cv::operator &(const Matx<_Tp,m,n> & a,const Mat & b)
```

AST · строки 3706–3706

```
3706 Возвращает Mat(a) & b
```

<a id="sym-708603"></a>

## cv::operator |

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3708 · prototype

```
CV_EXPORTS MatExpr cv::operator |(const Mat & a,const Mat & b)
```

Реализация для этой записи пока не установлена.

<a id="sym-708604"></a>

## cv::operator |

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3709 · prototype

```
CV_EXPORTS MatExpr cv::operator |(const Mat & a,const Scalar & s)
```

Реализация для этой записи пока не установлена.

<a id="sym-708605"></a>

## cv::operator |

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3710 · prototype

```
CV_EXPORTS MatExpr cv::operator |(const Scalar & s,const Mat & a)
```

Реализация для этой записи пока не установлена.

<a id="sym-708606"></a>

## cv::operator |

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3712 · function

```
MatExpr cv::operator |(const Mat & a,const Matx<_Tp,m,n> & b)
```

AST · строки 3712–3712

```
3712 Возвращает a | Mat(b)
```

<a id="sym-708607"></a>

## cv::operator |

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3714 · function

```
MatExpr cv::operator |(const Matx<_Tp,m,n> & a,const Mat & b)
```

AST · строки 3714–3714

```
3714 Возвращает Mat(a) | b
```

<a id="sym-708608"></a>

## cv::operator ^

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3716 · prototype

```
CV_EXPORTS MatExpr cv::operator ^(const Mat & a,const Mat & b)
```

Реализация для этой записи пока не установлена.

<a id="sym-708609"></a>

## cv::operator ^

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3717 · prototype

```
CV_EXPORTS MatExpr cv::operator ^(const Mat & a,const Scalar & s)
```

Реализация для этой записи пока не установлена.

<a id="sym-708610"></a>

## cv::operator ^

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3718 · prototype

```
CV_EXPORTS MatExpr cv::operator ^(const Scalar & s,const Mat & a)
```

Реализация для этой записи пока не установлена.

<a id="sym-708611"></a>

## cv::operator ^

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3720 · function

```
MatExpr cv::operator ^(const Mat & a,const Matx<_Tp,m,n> & b)
```

AST · строки 3720–3720

```
3720 Возвращает a ^ Mat(b)
```

<a id="sym-708612"></a>

## cv::operator ^

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3722 · function

```
MatExpr cv::operator ^(const Matx<_Tp,m,n> & a,const Mat & b)
```

AST · строки 3722–3722

```
3722 Возвращает Mat(a) ^ b
```

<a id="sym-708613"></a>

## cv::operator ~

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3724 · prototype

```
CV_EXPORTS MatExpr cv::operator ~(const Mat & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-708614"></a>

## cv::min

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3726 · prototype

```
CV_EXPORTS MatExpr cv::min(const Mat & a,const Mat & b)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 81](symbols-0716.md#sym-715766)

<a id="sym-708615"></a>

## cv::min

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3727 · prototype

```
CV_EXPORTS MatExpr cv::min(const Mat & a,double s)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 81](symbols-0716.md#sym-715766)

<a id="sym-708616"></a>

## cv::min

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3728 · prototype

```
CV_EXPORTS MatExpr cv::min(double s,const Mat & a)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 81](symbols-0716.md#sym-715766)

<a id="sym-708617"></a>

## cv::min

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3730 · function

```
MatExpr cv::min(const Mat & a,const Matx<_Tp,m,n> & b)
```

AST · строки 3730–3730

```
3730 Возвращает min(a, Mat(b))
```

<a id="sym-708618"></a>

## cv::min

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3732 · function

```
MatExpr cv::min(const Matx<_Tp,m,n> & a,const Mat & b)
```

AST · строки 3732–3732

```
3732 Возвращает min(Mat(a), b)
```

<a id="sym-708619"></a>

## cv::max

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3734 · prototype

```
CV_EXPORTS MatExpr cv::max(const Mat & a,const Mat & b)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 138](symbols-0705.md#sym-704401) · [строка 82](symbols-0716.md#sym-715766)

<a id="sym-708620"></a>

## cv::max

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3735 · prototype

```
CV_EXPORTS MatExpr cv::max(const Mat & a,double s)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 138](symbols-0705.md#sym-704401) · [строка 82](symbols-0716.md#sym-715766)

<a id="sym-708621"></a>

## cv::max

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3736 · prototype

```
CV_EXPORTS MatExpr cv::max(double s,const Mat & a)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 138](symbols-0705.md#sym-704401) · [строка 82](symbols-0716.md#sym-715766)

<a id="sym-708622"></a>

## cv::max

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3738 · function

```
MatExpr cv::max(const Mat & a,const Matx<_Tp,m,n> & b)
```

AST · строки 3738–3738

```
3738 Возвращает max(a, Mat(b))
```

<a id="sym-708623"></a>

## cv::max

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3740 · function

```
MatExpr cv::max(const Matx<_Tp,m,n> & a,const Mat & b)
```

AST · строки 3740–3740

```
3740 Возвращает max(Mat(a), b)
```

<a id="sym-708624"></a>

## cv::abs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3755 · prototype

```
CV_EXPORTS MatExpr cv::abs(const Mat & m)
```

Комментарий исходника

```
@brief Calculates an absolute value of each matrix element.

abs is a meta-function that is expanded to one of absdiff or convertScaleAbs forms:
- C = abs(A-B) is equivalent to `absdiff(A, B, C)`
- C = abs(A) is equivalent to `absdiff(A, Scalar::all(0), C)`
- C = `Mat_<Vec<uchar,n> >(abs(A*alpha + beta))` is equivalent to `convertScaleAbs(A, C, alpha,
beta)`

The output matrix has the same size and the same type as the input one except for the last case,
where C is depth=CV_8U .
@param m matrix.
@sa @ref MatrixExpressions, absdiff, convertScaleAbs
```

<a id="sym-708625"></a>

## cv::abs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 3759 · prototype

```
CV_EXPORTS MatExpr cv::abs(const MatExpr & e)
```

Комментарий исходника

```
@overload
@param e matrix expression.
```

<a id="sym-708626"></a>

## cv::rawType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 82 · function

```
CV__DEBUG_NS_BEGIN int cv::rawType()
```

AST · строки 82–87

```
84 Вызывает CV_StaticAssert(sizeof(_Tp) <= CV_CN_MAX, "sizeof(_Tp) is too large")
85 Объявляет — const int elemSize = sizeof(_Tp);
86 Возвращает (int)CV_MAKETYPE(CV_8U, elemSize)
```

<a id="sym-708627"></a>

## cv::_InputArray::init

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 91 · function

```
void cv::_InputArray::init(int _flags,const void * _obj)
```

AST · строки 91–92

```
92 Записывает в flags значение _flags
92 Записывает в obj значение (void*)_obj
```

<a id="sym-708628"></a>

## cv::_InputArray::init

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 94 · function

```
void cv::_InputArray::init(int _flags,const void * _obj,Size _sz)
```

AST · строки 94–95

```
95 Записывает в flags значение _flags
95 Записывает в obj значение (void*)_obj
95 Записывает в sz значение _sz
```

<a id="sym-708629"></a>

## cv::_InputArray::getObj

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 97 · function

```
void * cv::_InputArray::getObj() const
```

AST · строки 97–97

```
97 Возвращает obj
```

<a id="sym-708630"></a>

## cv::_InputArray::getFlags

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 98 · function

```
int cv::_InputArray::getFlags() const
```

AST · строки 98–98

```
98 Возвращает flags
```

<a id="sym-708631"></a>

## cv::_InputArray::getSz

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 99 · function

```
Size cv::_InputArray::getSz() const
```

AST · строки 99–99

```
99 Возвращает sz
```

<a id="sym-708632"></a>

## cv::_InputArray::_InputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 101 · function

```
cv::_InputArray::_InputArray()
```

Передаёт управление init с аргументами 0 + NONE, 0. Сам вызов записан как отдельная инструкция.

AST · строки 101–101

```
101 Вызывает init(0 + NONE, 0)
```

<a id="sym-708633"></a>

## cv::_InputArray::_InputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 102 · function

```
cv::_InputArray::_InputArray(int _flags,void * _obj)
```

Передаёт управление init с аргументами _flags, _obj. Сам вызов записан как отдельная инструкция.

AST · строки 102–102

```
102 Вызывает init(_flags, _obj)
```

<a id="sym-708634"></a>

## cv::_InputArray::_InputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 103 · function

```
cv::_InputArray::_InputArray(const Mat & m)
```

Передаёт управление init с аргументами MAT+ACCESS_READ, &m. Сам вызов записан как отдельная инструкция.

AST · строки 103–103

```
103 Вызывает init(MAT+ACCESS_READ, &m)
```

<a id="sym-708635"></a>

## cv::_InputArray::_InputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 104 · function

```
cv::_InputArray::_InputArray(const std::vector<Mat> & vec)
```

Передаёт управление init с аргументами STD_VECTOR_MAT+ACCESS_READ, &vec. Сам вызов записан как отдельная инструкция.

AST · строки 104–104

```
104 Вызывает init(STD_VECTOR_MAT+ACCESS_READ, &vec)
```

<a id="sym-708636"></a>

## cv::_InputArray::_InputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 105 · function

```
cv::_InputArray::_InputArray(const UMat & m)
```

Передаёт управление init с аргументами UMAT+ACCESS_READ, &m. Сам вызов записан как отдельная инструкция.

AST · строки 105–105

```
105 Вызывает init(UMAT+ACCESS_READ, &m)
```

<a id="sym-708637"></a>

## cv::_InputArray::_InputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 106 · function

```
cv::_InputArray::_InputArray(const std::vector<UMat> & vec)
```

Передаёт управление init с аргументами STD_VECTOR_UMAT+ACCESS_READ, &vec. Сам вызов записан как отдельная инструкция.

AST · строки 106–106

```
106 Вызывает init(STD_VECTOR_UMAT+ACCESS_READ, &vec)
```

<a id="sym-708638"></a>

## cv::_InputArray::_InputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 109 · function

```
cv::_InputArray::_InputArray(const std::vector<_Tp> & vec)
```

Передаёт управление init с аргументами FIXED_TYPE + STD_VECTOR + traits::Type<_Tp>::value + ACCESS_READ, &vec. Сам вызов записан как отдельная инструкция.

AST · строки 109–110

```
110 Вызывает init(FIXED_TYPE + STD_VECTOR + traits::Type<_Tp>::value + ACCESS_READ, &vec)
```

<a id="sym-708639"></a>

## cv::_InputArray::_InputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 113 · function

```
cv::_InputArray::_InputArray(const std::array<_Tp,_Nm> & arr)
```

AST · строки 113–114

```
114 Вызывает init(FIXED_TYPE + FIXED_SIZE + MATX + traits::Type<_Tp>::value + ACCESS_READ, arr.data(), Size(1, _Nm))
```

<a id="sym-708640"></a>

## cv::_InputArray::_InputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 117 · function

```
cv::_InputArray::_InputArray(const std::array<Mat,_Nm> & arr)
```

AST · строки 117–118

```
118 Вызывает init(STD_ARRAY_MAT + ACCESS_READ, arr.data(), Size(1, _Nm))
```

<a id="sym-708641"></a>

## cv::_InputArray::_InputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 121 · function

```
cv::_InputArray::_InputArray(const std::vector<bool> & vec)
```

Передаёт управление init с аргументами FIXED_TYPE + STD_BOOL_VECTOR + traits::Type<bool>::value + ACCESS_READ, &vec. Сам вызов записан как отдельная инструкция.

AST · строки 121–122

```
122 Вызывает init(FIXED_TYPE + STD_BOOL_VECTOR + traits::Type<bool>::value + ACCESS_READ, &vec)
```

<a id="sym-708642"></a>

## cv::_InputArray::_InputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 125 · function

```
cv::_InputArray::_InputArray(const std::vector<std::vector<_Tp>> & vec)
```

Передаёт управление init с аргументами FIXED_TYPE + STD_VECTOR_VECTOR + traits::Type<_Tp>::value + ACCESS_READ, &vec. Сам вызов записан как отдельная инструкция.

AST · строки 125–126

```
126 Вызывает init(FIXED_TYPE + STD_VECTOR_VECTOR + traits::Type<_Tp>::value + ACCESS_READ, &vec)
```

<a id="sym-708643"></a>

## cv::_InputArray::_InputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 129 · function

```
cv::_InputArray::_InputArray(const std::vector<Mat_<_Tp>> & vec)
```

Передаёт управление init с аргументами FIXED_TYPE + STD_VECTOR_MAT + traits::Type<_Tp>::value + ACCESS_READ, &vec. Сам вызов записан как отдельная инструкция.

AST · строки 129–130

```
130 Вызывает init(FIXED_TYPE + STD_VECTOR_MAT + traits::Type<_Tp>::value + ACCESS_READ, &vec)
```

<a id="sym-708644"></a>

## cv::_InputArray::_InputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 133 · function

```
cv::_InputArray::_InputArray(const Matx<_Tp,m,n> & mtx)
```

AST · строки 133–134

```
134 Вызывает init(FIXED_TYPE + FIXED_SIZE + MATX + traits::Type<_Tp>::value + ACCESS_READ, &mtx, Size(n, m))
```

<a id="sym-708645"></a>

## cv::_InputArray::_InputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 137 · function

```
cv::_InputArray::_InputArray(const _Tp * vec,int n)
```

AST · строки 137–138

```
138 Вызывает init(FIXED_TYPE + FIXED_SIZE + MATX + traits::Type<_Tp>::value + ACCESS_READ, vec, Size(n, 1))
```

<a id="sym-708646"></a>

## cv::_InputArray::_InputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 141 · function

```
cv::_InputArray::_InputArray(const Mat_<_Tp> & m)
```

Передаёт управление init с аргументами FIXED_TYPE + MAT + traits::Type<_Tp>::value + ACCESS_READ, &m. Сам вызов записан как отдельная инструкция.

AST · строки 141–142

```
142 Вызывает init(FIXED_TYPE + MAT + traits::Type<_Tp>::value + ACCESS_READ, &m)
```

<a id="sym-708647"></a>

## cv::_InputArray::_InputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 144 · function

```
cv::_InputArray::_InputArray(const double & val)
```

AST · строки 144–145

```
145 Вызывает init(FIXED_TYPE + FIXED_SIZE + MATX + CV_64F + ACCESS_READ, &val, Size(1,1))
```

<a id="sym-708648"></a>

## cv::_InputArray::_InputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 147 · function

```
cv::_InputArray::_InputArray(const cuda::GpuMat & d_mat)
```

Передаёт управление init с аргументами CUDA_GPU_MAT + ACCESS_READ, &d_mat. Сам вызов записан как отдельная инструкция.

AST · строки 147–148

```
148 Вызывает init(CUDA_GPU_MAT + ACCESS_READ, &d_mat)
```

<a id="sym-708649"></a>

## cv::_InputArray::_InputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 150 · function

```
cv::_InputArray::_InputArray(const std::vector<cuda::GpuMat> & d_mat)
```

Передаёт управление init с аргументами STD_VECTOR_CUDA_GPU_MAT + ACCESS_READ, &d_mat. Сам вызов записан как отдельная инструкция.

AST · строки 150–151

```
151 Вызывает init(STD_VECTOR_CUDA_GPU_MAT + ACCESS_READ, &d_mat)
```

<a id="sym-708650"></a>

## cv::_InputArray::_InputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 153 · function

```
cv::_InputArray::_InputArray(const ogl::Buffer & buf)
```

Передаёт управление init с аргументами OPENGL_BUFFER + ACCESS_READ, &buf. Сам вызов записан как отдельная инструкция.

AST · строки 153–154

```
154 Вызывает init(OPENGL_BUFFER + ACCESS_READ, &buf)
```

<a id="sym-708651"></a>

## cv::_InputArray::_InputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 156 · function

```
cv::_InputArray::_InputArray(const cuda::HostMem & cuda_mem)
```

Передаёт управление init с аргументами CUDA_HOST_MEM + ACCESS_READ, &cuda_mem. Сам вызов записан как отдельная инструкция.

AST · строки 156–157

```
157 Вызывает init(CUDA_HOST_MEM + ACCESS_READ, &cuda_mem)
```

<a id="sym-708652"></a>

## cv::_InputArray::rawIn

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 160 · function

```
_InputArray cv::_InputArray::rawIn(const std::vector<_Tp> & vec)
```

AST · строки 160–166

```
162 Объявляет — _InputArray v;
163 Записывает в v.flags значение _InputArray::FIXED_TYPE + _InputArray::STD_VECTOR + rawType<_Tp>() + ACCESS_READ
164 Записывает в v.obj значение (void*)&vec
165 Возвращает v
```

<a id="sym-708653"></a>

## cv::_InputArray::rawIn

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 169 · function

```
_InputArray cv::_InputArray::rawIn(const std::array<_Tp,_Nm> & arr)
```

AST · строки 169–176

```
171 Объявляет — _InputArray v;
172 Записывает в v.flags значение FIXED_TYPE + FIXED_SIZE + MATX + traits::Type<_Tp>::value + ACCESS_READ
173 Записывает в v.obj значение (void*)arr.data()
174 Записывает в v.sz значение Size(1, _Nm)
175 Возвращает v
```

<a id="sym-708654"></a>

## cv::_InputArray::~_InputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 178 · function

```
cv::_InputArray::~_InputArray()
```

AST · строки 178–178

```
178 Пустое тело функции.
```

<a id="sym-708655"></a>

## cv::_InputArray::getMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 180 · function

```
Mat cv::_InputArray::getMat(int i) const
```

AST · строки 180–185

```
182 Если ( kind() == MAT && i < 0 )
183   Возвращает *(const Mat*)obj
184 Возвращает getMat_(i)
```

<a id="sym-708656"></a>

## cv::_InputArray::isMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 187 · function

```
bool cv::_InputArray::isMat() const
```

AST · строки 187–187

```
187 Возвращает kind() == _InputArray::MAT
```

<a id="sym-708657"></a>

## cv::_InputArray::isUMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 188 · function

```
bool cv::_InputArray::isUMat() const
```

AST · строки 188–188

```
188 Возвращает kind() == _InputArray::UMAT
```

<a id="sym-708658"></a>

## cv::_InputArray::isMatVector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 189 · function

```
bool cv::_InputArray::isMatVector() const
```

AST · строки 189–189

```
189 Возвращает kind() == _InputArray::STD_VECTOR_MAT
```

<a id="sym-708659"></a>

## cv::_InputArray::isUMatVector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 190 · function

```
bool cv::_InputArray::isUMatVector() const
```

AST · строки 190–190

```
190 Возвращает kind() == _InputArray::STD_VECTOR_UMAT
```

<a id="sym-708660"></a>

## cv::_InputArray::isMatx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 191 · function

```
bool cv::_InputArray::isMatx() const
```

AST · строки 191–191

```
191 Возвращает kind() == _InputArray::MATX
```

<a id="sym-708661"></a>

## cv::_InputArray::isVector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 192 · function

```
bool cv::_InputArray::isVector() const
```

AST · строки 192–194

```
192 Возвращает kind() == _InputArray::STD_VECTOR || kind() == _InputArray::STD_BOOL_VECTOR || (kind() == _InputArray::MATX && (sz.width <= 1 || sz.height <= 1))
```

<a id="sym-708662"></a>

## cv::_InputArray::isGpuMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 195 · function

```
bool cv::_InputArray::isGpuMat() const
```

AST · строки 195–195

```
195 Возвращает kind() == _InputArray::CUDA_GPU_MAT
```

<a id="sym-708663"></a>

## cv::_InputArray::isGpuMatVector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 196 · function

```
bool cv::_InputArray::isGpuMatVector() const
```

AST · строки 196–196

```
196 Возвращает kind() == _InputArray::STD_VECTOR_CUDA_GPU_MAT
```

<a id="sym-708664"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 200 · function

```
cv::_OutputArray::_OutputArray()
```

Передаёт управление init с аргументами NONE + ACCESS_WRITE, 0. Сам вызов записан как отдельная инструкция.

AST · строки 200–200

```
200 Вызывает init(NONE + ACCESS_WRITE, 0)
```

<a id="sym-708665"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 201 · function

```
cv::_OutputArray::_OutputArray(int _flags,void * _obj)
```

Передаёт управление init с аргументами _flags + ACCESS_WRITE, _obj. Сам вызов записан как отдельная инструкция.

AST · строки 201–201

```
201 Вызывает init(_flags + ACCESS_WRITE, _obj)
```

<a id="sym-708666"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 202 · function

```
cv::_OutputArray::_OutputArray(Mat & m)
```

Передаёт управление init с аргументами MAT+ACCESS_WRITE, &m. Сам вызов записан как отдельная инструкция.

AST · строки 202–202

```
202 Вызывает init(MAT+ACCESS_WRITE, &m)
```

<a id="sym-708667"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 203 · function

```
cv::_OutputArray::_OutputArray(std::vector<Mat> & vec)
```

Передаёт управление init с аргументами STD_VECTOR_MAT + ACCESS_WRITE, &vec. Сам вызов записан как отдельная инструкция.

AST · строки 203–203

```
203 Вызывает init(STD_VECTOR_MAT + ACCESS_WRITE, &vec)
```

<a id="sym-708668"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 204 · function

```
cv::_OutputArray::_OutputArray(UMat & m)
```

Передаёт управление init с аргументами UMAT + ACCESS_WRITE, &m. Сам вызов записан как отдельная инструкция.

AST · строки 204–204

```
204 Вызывает init(UMAT + ACCESS_WRITE, &m)
```

<a id="sym-708669"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 205 · function

```
cv::_OutputArray::_OutputArray(std::vector<UMat> & vec)
```

Передаёт управление init с аргументами STD_VECTOR_UMAT + ACCESS_WRITE, &vec. Сам вызов записан как отдельная инструкция.

AST · строки 205–205

```
205 Вызывает init(STD_VECTOR_UMAT + ACCESS_WRITE, &vec)
```

<a id="sym-708670"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 208 · function

```
cv::_OutputArray::_OutputArray(std::vector<_Tp> & vec)
```

Передаёт управление init с аргументами FIXED_TYPE + STD_VECTOR + traits::Type<_Tp>::value + ACCESS_WRITE, &vec. Сам вызов записан как отдельная инструкция.

AST · строки 208–209

```
209 Вызывает init(FIXED_TYPE + STD_VECTOR + traits::Type<_Tp>::value + ACCESS_WRITE, &vec)
```

<a id="sym-708671"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 212 · function

```
cv::_OutputArray::_OutputArray(std::array<_Tp,_Nm> & arr)
```

AST · строки 212–213

```
213 Вызывает init(FIXED_TYPE + FIXED_SIZE + MATX + traits::Type<_Tp>::value + ACCESS_WRITE, arr.data(), Size(1, _Nm))
```

<a id="sym-708672"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 216 · function

```
cv::_OutputArray::_OutputArray(std::array<Mat,_Nm> & arr)
```

AST · строки 216–217

```
217 Вызывает init(STD_ARRAY_MAT + ACCESS_WRITE, arr.data(), Size(1, _Nm))
```

<a id="sym-708673"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 220 · function

```
cv::_OutputArray::_OutputArray(std::vector<std::vector<_Tp>> & vec)
```

Передаёт управление init с аргументами FIXED_TYPE + STD_VECTOR_VECTOR + traits::Type<_Tp>::value + ACCESS_WRITE, &vec. Сам вызов записан как отдельная инструкция.

AST · строки 220–221

```
221 Вызывает init(FIXED_TYPE + STD_VECTOR_VECTOR + traits::Type<_Tp>::value + ACCESS_WRITE, &vec)
```

<a id="sym-708674"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 224 · function

```
cv::_OutputArray::_OutputArray(std::vector<Mat_<_Tp>> & vec)
```

Передаёт управление init с аргументами FIXED_TYPE + STD_VECTOR_MAT + traits::Type<_Tp>::value + ACCESS_WRITE, &vec. Сам вызов записан как отдельная инструкция.

AST · строки 224–225

```
225 Вызывает init(FIXED_TYPE + STD_VECTOR_MAT + traits::Type<_Tp>::value + ACCESS_WRITE, &vec)
```

<a id="sym-708675"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 228 · function

```
cv::_OutputArray::_OutputArray(Mat_<_Tp> & m)
```

Передаёт управление init с аргументами FIXED_TYPE + MAT + traits::Type<_Tp>::value + ACCESS_WRITE, &m. Сам вызов записан как отдельная инструкция.

AST · строки 228–229

```
229 Вызывает init(FIXED_TYPE + MAT + traits::Type<_Tp>::value + ACCESS_WRITE, &m)
```

<a id="sym-708676"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 232 · function

```
cv::_OutputArray::_OutputArray(Matx<_Tp,m,n> & mtx)
```

AST · строки 232–233

```
233 Вызывает init(FIXED_TYPE + FIXED_SIZE + MATX + traits::Type<_Tp>::value + ACCESS_WRITE, &mtx, Size(n, m))
```

<a id="sym-708677"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 236 · function

```
cv::_OutputArray::_OutputArray(_Tp * vec,int n)
```

AST · строки 236–237

```
237 Вызывает init(FIXED_TYPE + FIXED_SIZE + MATX + traits::Type<_Tp>::value + ACCESS_WRITE, vec, Size(n, 1))
```

<a id="sym-708678"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 240 · function

```
cv::_OutputArray::_OutputArray(const std::vector<_Tp> & vec)
```

Передаёт управление init с аргументами FIXED_TYPE + FIXED_SIZE + STD_VECTOR + traits::Type<_Tp>::value + ACCESS_WRITE, &vec. Сам вызов записан как отдельная инструкция.

AST · строки 240–241

```
241 Вызывает init(FIXED_TYPE + FIXED_SIZE + STD_VECTOR + traits::Type<_Tp>::value + ACCESS_WRITE, &vec)
```

<a id="sym-708679"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 244 · function

```
cv::_OutputArray::_OutputArray(const std::array<_Tp,_Nm> & arr)
```

AST · строки 244–245

```
245 Вызывает init(FIXED_TYPE + FIXED_SIZE + MATX + traits::Type<_Tp>::value + ACCESS_WRITE, arr.data(), Size(1, _Nm))
```

<a id="sym-708680"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 248 · function

```
cv::_OutputArray::_OutputArray(const std::array<Mat,_Nm> & arr)
```

AST · строки 248–249

```
249 Вызывает init(FIXED_SIZE + STD_ARRAY_MAT + ACCESS_WRITE, arr.data(), Size(1, _Nm))
```

<a id="sym-708681"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 252 · function

```
cv::_OutputArray::_OutputArray(const std::vector<std::vector<_Tp>> & vec)
```

Передаёт управление init с аргументами FIXED_TYPE + FIXED_SIZE + STD_VECTOR_VECTOR + traits::Type<_Tp>::value + ACCESS_WRITE, &vec. Сам вызов записан как отдельная инструкция.

AST · строки 252–253

```
253 Вызывает init(FIXED_TYPE + FIXED_SIZE + STD_VECTOR_VECTOR + traits::Type<_Tp>::value + ACCESS_WRITE, &vec)
```

<a id="sym-708682"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 256 · function

```
cv::_OutputArray::_OutputArray(const std::vector<Mat_<_Tp>> & vec)
```

Передаёт управление init с аргументами FIXED_TYPE + FIXED_SIZE + STD_VECTOR_MAT + traits::Type<_Tp>::value + ACCESS_WRITE, &vec. Сам вызов записан как отдельная инструкция.

AST · строки 256–257

```
257 Вызывает init(FIXED_TYPE + FIXED_SIZE + STD_VECTOR_MAT + traits::Type<_Tp>::value + ACCESS_WRITE, &vec)
```

<a id="sym-708683"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 260 · function

```
cv::_OutputArray::_OutputArray(const Mat_<_Tp> & m)
```

Передаёт управление init с аргументами FIXED_TYPE + FIXED_SIZE + MAT + traits::Type<_Tp>::value + ACCESS_WRITE, &m. Сам вызов записан как отдельная инструкция.

AST · строки 260–261

```
261 Вызывает init(FIXED_TYPE + FIXED_SIZE + MAT + traits::Type<_Tp>::value + ACCESS_WRITE, &m)
```

<a id="sym-708684"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 264 · function

```
cv::_OutputArray::_OutputArray(const Matx<_Tp,m,n> & mtx)
```

AST · строки 264–265

```
265 Вызывает init(FIXED_TYPE + FIXED_SIZE + MATX + traits::Type<_Tp>::value + ACCESS_WRITE, &mtx, Size(n, m))
```

<a id="sym-708685"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 268 · function

```
cv::_OutputArray::_OutputArray(const _Tp * vec,int n)
```

AST · строки 268–269

```
269 Вызывает init(FIXED_TYPE + FIXED_SIZE + MATX + traits::Type<_Tp>::value + ACCESS_WRITE, vec, Size(n, 1))
```

<a id="sym-708686"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 271 · function

```
cv::_OutputArray::_OutputArray(cuda::GpuMat & d_mat)
```

Передаёт управление init с аргументами CUDA_GPU_MAT + ACCESS_WRITE, &d_mat. Сам вызов записан как отдельная инструкция.

AST · строки 271–272

```
272 Вызывает init(CUDA_GPU_MAT + ACCESS_WRITE, &d_mat)
```

<a id="sym-708687"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 274 · function

```
cv::_OutputArray::_OutputArray(std::vector<cuda::GpuMat> & d_mat)
```

Передаёт управление init с аргументами STD_VECTOR_CUDA_GPU_MAT + ACCESS_WRITE, &d_mat. Сам вызов записан как отдельная инструкция.

AST · строки 274–275

```
275 Вызывает init(STD_VECTOR_CUDA_GPU_MAT + ACCESS_WRITE, &d_mat)
```

<a id="sym-708688"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 277 · function

```
cv::_OutputArray::_OutputArray(ogl::Buffer & buf)
```

Передаёт управление init с аргументами OPENGL_BUFFER + ACCESS_WRITE, &buf. Сам вызов записан как отдельная инструкция.

AST · строки 277–278

```
278 Вызывает init(OPENGL_BUFFER + ACCESS_WRITE, &buf)
```

<a id="sym-708689"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 280 · function

```
cv::_OutputArray::_OutputArray(cuda::HostMem & cuda_mem)
```

Передаёт управление init с аргументами CUDA_HOST_MEM + ACCESS_WRITE, &cuda_mem. Сам вызов записан как отдельная инструкция.

AST · строки 280–281

```
281 Вызывает init(CUDA_HOST_MEM + ACCESS_WRITE, &cuda_mem)
```

<a id="sym-708690"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 283 · function

```
cv::_OutputArray::_OutputArray(const Mat & m)
```

Передаёт управление init с аргументами FIXED_TYPE + FIXED_SIZE + MAT + ACCESS_WRITE, &m. Сам вызов записан как отдельная инструкция.

AST · строки 283–284

```
284 Вызывает init(FIXED_TYPE + FIXED_SIZE + MAT + ACCESS_WRITE, &m)
```

<a id="sym-708691"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 286 · function

```
cv::_OutputArray::_OutputArray(const std::vector<Mat> & vec)
```

Передаёт управление init с аргументами FIXED_SIZE + STD_VECTOR_MAT + ACCESS_WRITE, &vec. Сам вызов записан как отдельная инструкция.

AST · строки 286–287

```
287 Вызывает init(FIXED_SIZE + STD_VECTOR_MAT + ACCESS_WRITE, &vec)
```

<a id="sym-708692"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 289 · function

```
cv::_OutputArray::_OutputArray(const UMat & m)
```

Передаёт управление init с аргументами FIXED_TYPE + FIXED_SIZE + UMAT + ACCESS_WRITE, &m. Сам вызов записан как отдельная инструкция.

AST · строки 289–290

```
290 Вызывает init(FIXED_TYPE + FIXED_SIZE + UMAT + ACCESS_WRITE, &m)
```

<a id="sym-708693"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 292 · function

```
cv::_OutputArray::_OutputArray(const std::vector<UMat> & vec)
```

Передаёт управление init с аргументами FIXED_SIZE + STD_VECTOR_UMAT + ACCESS_WRITE, &vec. Сам вызов записан как отдельная инструкция.

AST · строки 292–293

```
293 Вызывает init(FIXED_SIZE + STD_VECTOR_UMAT + ACCESS_WRITE, &vec)
```

<a id="sym-708694"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 295 · function

```
cv::_OutputArray::_OutputArray(const cuda::GpuMat & d_mat)
```

Передаёт управление init с аргументами FIXED_TYPE + FIXED_SIZE + CUDA_GPU_MAT + ACCESS_WRITE, &d_mat. Сам вызов записан как отдельная инструкция.

AST · строки 295–296

```
296 Вызывает init(FIXED_TYPE + FIXED_SIZE + CUDA_GPU_MAT + ACCESS_WRITE, &d_mat)
```

<a id="sym-708695"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 299 · function

```
cv::_OutputArray::_OutputArray(const ogl::Buffer & buf)
```

Передаёт управление init с аргументами FIXED_TYPE + FIXED_SIZE + OPENGL_BUFFER + ACCESS_WRITE, &buf. Сам вызов записан как отдельная инструкция.

AST · строки 299–300

```
300 Вызывает init(FIXED_TYPE + FIXED_SIZE + OPENGL_BUFFER + ACCESS_WRITE, &buf)
```

<a id="sym-708696"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 302 · function

```
cv::_OutputArray::_OutputArray(const cuda::HostMem & cuda_mem)
```

Передаёт управление init с аргументами FIXED_TYPE + FIXED_SIZE + CUDA_HOST_MEM + ACCESS_WRITE, &cuda_mem. Сам вызов записан как отдельная инструкция.

AST · строки 302–303

```
303 Вызывает init(FIXED_TYPE + FIXED_SIZE + CUDA_HOST_MEM + ACCESS_WRITE, &cuda_mem)
```

<a id="sym-708697"></a>

## cv::_OutputArray::rawOut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 306 · function

```
_OutputArray cv::_OutputArray::rawOut(std::vector<_Tp> & vec)
```

AST · строки 306–312

```
308 Объявляет — _OutputArray v;
309 Записывает в v.flags значение _InputArray::FIXED_TYPE + _InputArray::STD_VECTOR + rawType<_Tp>() + ACCESS_WRITE
310 Записывает в v.obj значение (void*)&vec
311 Возвращает v
```

<a id="sym-708698"></a>

## cv::_OutputArray::rawOut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 315 · function

```
_OutputArray cv::_OutputArray::rawOut(std::array<_Tp,_Nm> & arr)
```

AST · строки 315–322

```
317 Объявляет — _OutputArray v;
318 Записывает в v.flags значение FIXED_TYPE + FIXED_SIZE + MATX + traits::Type<_Tp>::value + ACCESS_WRITE
319 Записывает в v.obj значение (void*)arr.data()
320 Записывает в v.sz значение Size(1, _Nm)
321 Возвращает v
```

<a id="sym-708699"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 326 · function

```
cv::_InputOutputArray::_InputOutputArray()
```

Передаёт управление init с аргументами 0+ACCESS_RW, 0. Сам вызов записан как отдельная инструкция.

AST · строки 326–326

```
326 Вызывает init(0+ACCESS_RW, 0)
```

<a id="sym-708700"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 327 · function

```
cv::_InputOutputArray::_InputOutputArray(int _flags,void * _obj)
```

Передаёт управление init с аргументами _flags+ACCESS_RW, _obj. Сам вызов записан как отдельная инструкция.

AST · строки 327–327

```
327 Вызывает init(_flags+ACCESS_RW, _obj)
```

<a id="sym-708701"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 328 · function

```
cv::_InputOutputArray::_InputOutputArray(Mat & m)
```

Передаёт управление init с аргументами MAT+ACCESS_RW, &m. Сам вызов записан как отдельная инструкция.

AST · строки 328–328

```
328 Вызывает init(MAT+ACCESS_RW, &m)
```

<a id="sym-708702"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 329 · function

```
cv::_InputOutputArray::_InputOutputArray(std::vector<Mat> & vec)
```

Передаёт управление init с аргументами STD_VECTOR_MAT+ACCESS_RW, &vec. Сам вызов записан как отдельная инструкция.

AST · строки 329–329

```
329 Вызывает init(STD_VECTOR_MAT+ACCESS_RW, &vec)
```

<a id="sym-708703"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 330 · function

```
cv::_InputOutputArray::_InputOutputArray(UMat & m)
```

Передаёт управление init с аргументами UMAT+ACCESS_RW, &m. Сам вызов записан как отдельная инструкция.

AST · строки 330–330

```
330 Вызывает init(UMAT+ACCESS_RW, &m)
```

<a id="sym-708704"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 331 · function

```
cv::_InputOutputArray::_InputOutputArray(std::vector<UMat> & vec)
```

Передаёт управление init с аргументами STD_VECTOR_UMAT+ACCESS_RW, &vec. Сам вызов записан как отдельная инструкция.

AST · строки 331–331

```
331 Вызывает init(STD_VECTOR_UMAT+ACCESS_RW, &vec)
```

<a id="sym-708705"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 334 · function

```
cv::_InputOutputArray::_InputOutputArray(std::vector<_Tp> & vec)
```

Передаёт управление init с аргументами FIXED_TYPE + STD_VECTOR + traits::Type<_Tp>::value + ACCESS_RW, &vec. Сам вызов записан как отдельная инструкция.

AST · строки 334–335

```
335 Вызывает init(FIXED_TYPE + STD_VECTOR + traits::Type<_Tp>::value + ACCESS_RW, &vec)
```

<a id="sym-708706"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 338 · function

```
cv::_InputOutputArray::_InputOutputArray(std::array<_Tp,_Nm> & arr)
```

AST · строки 338–339

```
339 Вызывает init(FIXED_TYPE + FIXED_SIZE + MATX + traits::Type<_Tp>::value + ACCESS_RW, arr.data(), Size(1, _Nm))
```

<a id="sym-708707"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 342 · function

```
cv::_InputOutputArray::_InputOutputArray(std::array<Mat,_Nm> & arr)
```

AST · строки 342–343

```
343 Вызывает init(STD_ARRAY_MAT + ACCESS_RW, arr.data(), Size(1, _Nm))
```

<a id="sym-708708"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 346 · function

```
cv::_InputOutputArray::_InputOutputArray(std::vector<std::vector<_Tp>> & vec)
```

Передаёт управление init с аргументами FIXED_TYPE + STD_VECTOR_VECTOR + traits::Type<_Tp>::value + ACCESS_RW, &vec. Сам вызов записан как отдельная инструкция.

AST · строки 346–347

```
347 Вызывает init(FIXED_TYPE + STD_VECTOR_VECTOR + traits::Type<_Tp>::value + ACCESS_RW, &vec)
```

<a id="sym-708709"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 350 · function

```
cv::_InputOutputArray::_InputOutputArray(std::vector<Mat_<_Tp>> & vec)
```

Передаёт управление init с аргументами FIXED_TYPE + STD_VECTOR_MAT + traits::Type<_Tp>::value + ACCESS_RW, &vec. Сам вызов записан как отдельная инструкция.

AST · строки 350–351

```
351 Вызывает init(FIXED_TYPE + STD_VECTOR_MAT + traits::Type<_Tp>::value + ACCESS_RW, &vec)
```

<a id="sym-708710"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 354 · function

```
cv::_InputOutputArray::_InputOutputArray(Mat_<_Tp> & m)
```

Передаёт управление init с аргументами FIXED_TYPE + MAT + traits::Type<_Tp>::value + ACCESS_RW, &m. Сам вызов записан как отдельная инструкция.

AST · строки 354–355

```
355 Вызывает init(FIXED_TYPE + MAT + traits::Type<_Tp>::value + ACCESS_RW, &m)
```

<a id="sym-708711"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 358 · function

```
cv::_InputOutputArray::_InputOutputArray(Matx<_Tp,m,n> & mtx)
```

AST · строки 358–359

```
359 Вызывает init(FIXED_TYPE + FIXED_SIZE + MATX + traits::Type<_Tp>::value + ACCESS_RW, &mtx, Size(n, m))
```

<a id="sym-708712"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 362 · function

```
cv::_InputOutputArray::_InputOutputArray(_Tp * vec,int n)
```

AST · строки 362–363

```
363 Вызывает init(FIXED_TYPE + FIXED_SIZE + MATX + traits::Type<_Tp>::value + ACCESS_RW, vec, Size(n, 1))
```

<a id="sym-708713"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 366 · function

```
cv::_InputOutputArray::_InputOutputArray(const std::vector<_Tp> & vec)
```

Передаёт управление init с аргументами FIXED_TYPE + FIXED_SIZE + STD_VECTOR + traits::Type<_Tp>::value + ACCESS_RW, &vec. Сам вызов записан как отдельная инструкция.

AST · строки 366–367

```
367 Вызывает init(FIXED_TYPE + FIXED_SIZE + STD_VECTOR + traits::Type<_Tp>::value + ACCESS_RW, &vec)
```

<a id="sym-708714"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 370 · function

```
cv::_InputOutputArray::_InputOutputArray(const std::array<_Tp,_Nm> & arr)
```

AST · строки 370–371

```
371 Вызывает init(FIXED_TYPE + FIXED_SIZE + MATX + traits::Type<_Tp>::value + ACCESS_RW, arr.data(), Size(1, _Nm))
```

<a id="sym-708715"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 374 · function

```
cv::_InputOutputArray::_InputOutputArray(const std::array<Mat,_Nm> & arr)
```

AST · строки 374–375

```
375 Вызывает init(FIXED_SIZE + STD_ARRAY_MAT + ACCESS_RW, arr.data(), Size(1, _Nm))
```

<a id="sym-708716"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 378 · function

```
cv::_InputOutputArray::_InputOutputArray(const std::vector<std::vector<_Tp>> & vec)
```

Передаёт управление init с аргументами FIXED_TYPE + FIXED_SIZE + STD_VECTOR_VECTOR + traits::Type<_Tp>::value + ACCESS_RW, &vec. Сам вызов записан как отдельная инструкция.

AST · строки 378–379

```
379 Вызывает init(FIXED_TYPE + FIXED_SIZE + STD_VECTOR_VECTOR + traits::Type<_Tp>::value + ACCESS_RW, &vec)
```

<a id="sym-708717"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 382 · function

```
cv::_InputOutputArray::_InputOutputArray(const std::vector<Mat_<_Tp>> & vec)
```

Передаёт управление init с аргументами FIXED_TYPE + FIXED_SIZE + STD_VECTOR_MAT + traits::Type<_Tp>::value + ACCESS_RW, &vec. Сам вызов записан как отдельная инструкция.

AST · строки 382–383

```
383 Вызывает init(FIXED_TYPE + FIXED_SIZE + STD_VECTOR_MAT + traits::Type<_Tp>::value + ACCESS_RW, &vec)
```

<a id="sym-708718"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 386 · function

```
cv::_InputOutputArray::_InputOutputArray(const Mat_<_Tp> & m)
```

Передаёт управление init с аргументами FIXED_TYPE + FIXED_SIZE + MAT + traits::Type<_Tp>::value + ACCESS_RW, &m. Сам вызов записан как отдельная инструкция.

AST · строки 386–387

```
387 Вызывает init(FIXED_TYPE + FIXED_SIZE + MAT + traits::Type<_Tp>::value + ACCESS_RW, &m)
```

<a id="sym-708719"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 390 · function

```
cv::_InputOutputArray::_InputOutputArray(const Matx<_Tp,m,n> & mtx)
```

AST · строки 390–391

```
391 Вызывает init(FIXED_TYPE + FIXED_SIZE + MATX + traits::Type<_Tp>::value + ACCESS_RW, &mtx, Size(n, m))
```

<a id="sym-708720"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 394 · function

```
cv::_InputOutputArray::_InputOutputArray(const _Tp * vec,int n)
```

AST · строки 394–395

```
395 Вызывает init(FIXED_TYPE + FIXED_SIZE + MATX + traits::Type<_Tp>::value + ACCESS_RW, vec, Size(n, 1))
```

<a id="sym-708721"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 397 · function

```
cv::_InputOutputArray::_InputOutputArray(cuda::GpuMat & d_mat)
```

Передаёт управление init с аргументами CUDA_GPU_MAT + ACCESS_RW, &d_mat. Сам вызов записан как отдельная инструкция.

AST · строки 397–398

```
398 Вызывает init(CUDA_GPU_MAT + ACCESS_RW, &d_mat)
```

<a id="sym-708722"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 400 · function

```
cv::_InputOutputArray::_InputOutputArray(ogl::Buffer & buf)
```

Передаёт управление init с аргументами OPENGL_BUFFER + ACCESS_RW, &buf. Сам вызов записан как отдельная инструкция.

AST · строки 400–401

```
401 Вызывает init(OPENGL_BUFFER + ACCESS_RW, &buf)
```

<a id="sym-708723"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 403 · function

```
cv::_InputOutputArray::_InputOutputArray(cuda::HostMem & cuda_mem)
```

Передаёт управление init с аргументами CUDA_HOST_MEM + ACCESS_RW, &cuda_mem. Сам вызов записан как отдельная инструкция.

AST · строки 403–404

```
404 Вызывает init(CUDA_HOST_MEM + ACCESS_RW, &cuda_mem)
```

<a id="sym-708724"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 406 · function

```
cv::_InputOutputArray::_InputOutputArray(const Mat & m)
```

Передаёт управление init с аргументами FIXED_TYPE + FIXED_SIZE + MAT + ACCESS_RW, &m. Сам вызов записан как отдельная инструкция.

AST · строки 406–407

```
407 Вызывает init(FIXED_TYPE + FIXED_SIZE + MAT + ACCESS_RW, &m)
```

<a id="sym-708725"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 409 · function

```
cv::_InputOutputArray::_InputOutputArray(const std::vector<Mat> & vec)
```

Передаёт управление init с аргументами FIXED_SIZE + STD_VECTOR_MAT + ACCESS_RW, &vec. Сам вызов записан как отдельная инструкция.

AST · строки 409–410

```
410 Вызывает init(FIXED_SIZE + STD_VECTOR_MAT + ACCESS_RW, &vec)
```

<a id="sym-708726"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 412 · function

```
cv::_InputOutputArray::_InputOutputArray(const UMat & m)
```

Передаёт управление init с аргументами FIXED_TYPE + FIXED_SIZE + UMAT + ACCESS_RW, &m. Сам вызов записан как отдельная инструкция.

AST · строки 412–413

```
413 Вызывает init(FIXED_TYPE + FIXED_SIZE + UMAT + ACCESS_RW, &m)
```

<a id="sym-708727"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 415 · function

```
cv::_InputOutputArray::_InputOutputArray(const std::vector<UMat> & vec)
```

Передаёт управление init с аргументами FIXED_SIZE + STD_VECTOR_UMAT + ACCESS_RW, &vec. Сам вызов записан как отдельная инструкция.

AST · строки 415–416

```
416 Вызывает init(FIXED_SIZE + STD_VECTOR_UMAT + ACCESS_RW, &vec)
```

<a id="sym-708728"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 418 · function

```
cv::_InputOutputArray::_InputOutputArray(const cuda::GpuMat & d_mat)
```

Передаёт управление init с аргументами FIXED_TYPE + FIXED_SIZE + CUDA_GPU_MAT + ACCESS_RW, &d_mat. Сам вызов записан как отдельная инструкция.

AST · строки 418–419

```
419 Вызывает init(FIXED_TYPE + FIXED_SIZE + CUDA_GPU_MAT + ACCESS_RW, &d_mat)
```

<a id="sym-708729"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 421 · function

```
cv::_InputOutputArray::_InputOutputArray(const std::vector<cuda::GpuMat> & d_mat)
```

Передаёт управление init с аргументами FIXED_TYPE + FIXED_SIZE + STD_VECTOR_CUDA_GPU_MAT + ACCESS_RW, &d_mat. Сам вызов записан как отдельная инструкция.

AST · строки 421–422

```
422 Вызывает init(FIXED_TYPE + FIXED_SIZE + STD_VECTOR_CUDA_GPU_MAT + ACCESS_RW, &d_mat)
```

<a id="sym-708730"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 424 · function

```
cv::_InputOutputArray::_InputOutputArray(std::vector<cuda::GpuMat> & d_mat)
```

Передаёт управление init с аргументами FIXED_TYPE + FIXED_SIZE + STD_VECTOR_CUDA_GPU_MAT + ACCESS_RW, &d_mat. Сам вызов записан как отдельная инструкция.

AST · строки 424–425

```
425 Вызывает init(FIXED_TYPE + FIXED_SIZE + STD_VECTOR_CUDA_GPU_MAT + ACCESS_RW, &d_mat)
```

<a id="sym-708731"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 427 · function

```
cv::_InputOutputArray::_InputOutputArray(const ogl::Buffer & buf)
```

Передаёт управление init с аргументами FIXED_TYPE + FIXED_SIZE + OPENGL_BUFFER + ACCESS_RW, &buf. Сам вызов записан как отдельная инструкция.

AST · строки 427–428

```
428 Вызывает init(FIXED_TYPE + FIXED_SIZE + OPENGL_BUFFER + ACCESS_RW, &buf)
```

<a id="sym-708732"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 430 · function

```
cv::_InputOutputArray::_InputOutputArray(const cuda::HostMem & cuda_mem)
```

Передаёт управление init с аргументами FIXED_TYPE + FIXED_SIZE + CUDA_HOST_MEM + ACCESS_RW, &cuda_mem. Сам вызов записан как отдельная инструкция.

AST · строки 430–431

```
431 Вызывает init(FIXED_TYPE + FIXED_SIZE + CUDA_HOST_MEM + ACCESS_RW, &cuda_mem)
```

<a id="sym-708733"></a>

## cv::_InputOutputArray::rawInOut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 434 · function

```
_InputOutputArray cv::_InputOutputArray::rawInOut(std::vector<_Tp> & vec)
```

AST · строки 434–440

```
436 Объявляет — _InputOutputArray v;
437 Записывает в v.flags значение _InputArray::FIXED_TYPE + _InputArray::STD_VECTOR + rawType<_Tp>() + ACCESS_RW
438 Записывает в v.obj значение (void*)&vec
439 Возвращает v
```

<a id="sym-708734"></a>

## cv::_InputOutputArray::rawInOut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 443 · function

```
_InputOutputArray cv::_InputOutputArray::rawInOut(std::array<_Tp,_Nm> & arr)
```

AST · строки 443–450

```
445 Объявляет — _InputOutputArray v;
446 Записывает в v.flags значение FIXED_TYPE + FIXED_SIZE + MATX + traits::Type<_Tp>::value + ACCESS_RW
447 Записывает в v.obj значение (void*)arr.data()
448 Записывает в v.sz значение Size(1, _Nm)
449 Возвращает v
```

<a id="sym-708735"></a>

## cv::rawIn

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 453 · function

```
_InputArray cv::rawIn(_Tp & v)
```

Возвращает результат _InputArray::rawIn с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 453–453

```
453 Возвращает _InputArray::rawIn(v)
```

<a id="sym-708736"></a>

## cv::rawOut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 454 · function

```
_OutputArray cv::rawOut(_Tp & v)
```

Возвращает результат _OutputArray::rawOut с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 454–454

```
454 Возвращает _OutputArray::rawOut(v)
```

<a id="sym-708737"></a>

## cv::rawInOut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 455 · function

```
_InputOutputArray cv::rawInOut(_Tp & v)
```

Возвращает результат _InputOutputArray::rawInOut с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 455–455

```
455 Возвращает _InputOutputArray::rawInOut(v)
```

<a id="sym-708738"></a>

## cv::Mat::Mat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 462 · function

```
CV__DEBUG_NS_END cv::Mat::Mat(const std::vector<_Tp> & vec,bool copyData)
```

AST · строки 462–476

```
463 Инициализирует — : flags(MAGIC_VAL + traits::Type<_Tp>::value + CV_MAT_CONT_FLAG), dims(2), rows((int)vec.size()), cols(1), data(0), datastart(0), dataend(0), datalimit(0), allocator(0), u(0), size(&rows), step(0)
466 Если (vec.empty())
467   Завершает вызов без значения
468 Если ( !copyData )
470   Записывает в step[0] значение step[1] = sizeof(_Tp)
471   Записывает в datastart значение data = (uchar*)&vec[0]
472   Записывает в datalimit значение dataend = datastart + rows * step[0]
474 Иначе
475   Вызывает Mat((int)vec.size(), 1, traits::Type<_Tp>::value, (uchar*)&vec[0]).copyTo(*this)
```

<a id="sym-708739"></a>

## cv::Mat::Mat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 479 · function

```
cv::Mat::Mat(const std::initializer_list<_Tp> list)
```

AST · строки 479–484

```
480 Инициализирует — : Mat()
482 Вызывает CV_Assert(list.size() != 0)
483 Вызывает Mat((int)list.size(), 1, traits::Type<_Tp>::value, (uchar*)list.begin()).copyTo(*this)
```

<a id="sym-708740"></a>

## cv::Mat::Mat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 487 · function

```
cv::Mat::Mat(const std::initializer_list<int> sizes,const std::initializer_list<_Tp> list)
```

AST · строки 487–496

```
488 Инициализирует — : Mat()
490 Объявляет — size_t size_total = 1;
491 Перебор — for(auto s : sizes)
492   Обновляет size_total операцией *= с s
493 Вызывает CV_Assert(list.size() != 0)
494 Вызывает CV_Assert(size_total == list.size())
495 Вызывает Mat((int)sizes.size(), (int*)sizes.begin(), traits::Type<_Tp>::value, (uchar*)list.begin()).copyTo(*this)
```

<a id="sym-708741"></a>

## cv::Mat::Mat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 499 · function

```
cv::Mat::Mat(const std::array<_Tp,_Nm> & arr,bool copyData)
```

AST · строки 499–513

```
500 Инициализирует — : flags(MAGIC_VAL + traits::Type<_Tp>::value + CV_MAT_CONT_FLAG), dims(2), rows((int)arr.size()), cols(1), data(0), datastart(0), dataend(0), datalimit(0), allocator(0), u(0), size(&rows), step(0)
503 Если (arr.empty())
504   Завершает вызов без значения
505 Если ( !copyData )
507   Записывает в step[0] значение step[1] = sizeof(_Tp)
508   Записывает в datastart значение data = (uchar*)arr.data()
509   Записывает в datalimit значение dataend = datastart + rows * step[0]
511 Иначе
512   Вызывает Mat((int)arr.size(), 1, traits::Type<_Tp>::value, (uchar*)arr.data()).copyTo(*this)
```

<a id="sym-708742"></a>

## cv::Mat::Mat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 516 · function

```
cv::Mat::Mat(const Vec<_Tp,n> & vec,bool copyData)
```

AST · строки 516–528

```
517 Инициализирует — : flags(MAGIC_VAL + traits::Type<_Tp>::value + CV_MAT_CONT_FLAG), dims(2), rows(n), cols(1), data(0), datastart(0), dataend(0), datalimit(0), allocator(0), u(0), size(&rows), step(0)
520 Если ( !copyData )
522   Записывает в step[0] значение step[1] = sizeof(_Tp)
523   Записывает в datastart значение data = (uchar*)vec.val
524   Записывает в datalimit значение dataend = datastart + rows * step[0]
526 Иначе
527   Вызывает Mat(n, 1, traits::Type<_Tp>::value, (void*)vec.val).copyTo(*this)
```

<a id="sym-708743"></a>

## cv::Mat::Mat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 532 · function

```
cv::Mat::Mat(const Matx<_Tp,m,n> & M,bool copyData)
```

AST · строки 532–545

```
533 Инициализирует — : flags(MAGIC_VAL + traits::Type<_Tp>::value + CV_MAT_CONT_FLAG), dims(2), rows(m), cols(n), data(0), datastart(0), dataend(0), datalimit(0), allocator(0), u(0), size(&rows), step(0)
536 Если ( !copyData )
538   Записывает в step[0] значение cols * sizeof(_Tp)
539   Записывает в step[1] значение sizeof(_Tp)
540   Записывает в datastart значение data = (uchar*)M.val
541   Записывает в datalimit значение dataend = datastart + rows * step[0]
543 Иначе
544   Вызывает Mat(m, n, traits::Type<_Tp>::value, (uchar*)M.val).copyTo(*this)
```

<a id="sym-708744"></a>

## cv::Mat::Mat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 548 · function

```
cv::Mat::Mat(const Point_<_Tp> & pt,bool copyData)
```

AST · строки 548–564

```
549 Инициализирует — : flags(MAGIC_VAL + traits::Type<_Tp>::value + CV_MAT_CONT_FLAG), dims(2), rows(2), cols(1), data(0), datastart(0), dataend(0), datalimit(0), allocator(0), u(0), size(&rows), step(0)
552 Если ( !copyData )
554   Записывает в step[0] значение step[1] = sizeof(_Tp)
555   Записывает в datastart значение data = (uchar*)&pt.x
556   Записывает в datalimit значение dataend = datastart + rows * step[0]
558 Иначе
560   Вызывает create(2, 1, traits::Type<_Tp>::value)
561   Записывает в ((_Tp*)data)[0] значение pt.x
562   Записывает в ((_Tp*)data)[1] значение pt.y
```

<a id="sym-708745"></a>

## cv::Mat::Mat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 567 · function

```
cv::Mat::Mat(const Point3_<_Tp> & pt,bool copyData)
```

AST · строки 567–584

```
568 Инициализирует — : flags(MAGIC_VAL + traits::Type<_Tp>::value + CV_MAT_CONT_FLAG), dims(2), rows(3), cols(1), data(0), datastart(0), dataend(0), datalimit(0), allocator(0), u(0), size(&rows), step(0)
571 Если ( !copyData )
573   Записывает в step[0] значение step[1] = sizeof(_Tp)
574   Записывает в datastart значение data = (uchar*)&pt.x
575   Записывает в datalimit значение dataend = datastart + rows * step[0]
577 Иначе
579   Вызывает create(3, 1, traits::Type<_Tp>::value)
580   Записывает в ((_Tp*)data)[0] значение pt.x
581   Записывает в ((_Tp*)data)[1] значение pt.y
582   Записывает в ((_Tp*)data)[2] значение pt.z
```

<a id="sym-708746"></a>

## cv::Mat::Mat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 587 · function

```
cv::Mat::Mat(const MatCommaInitializer_<_Tp> & commaInitializer)
```

AST с фрагментами · строки 587–592

```
588 Инициализирует — : flags(MAGIC_VAL + traits::Type<_Tp>::value + CV_MAT_CONT_FLAG), dims(0), rows(0), cols(0), data(0), datastart(0), dataend(0), allocator(0), u(0), size(&rows)
591 Записывает в *this значение commaInitializer.operator Mat_<_Tp>()
```

<a id="sym-708747"></a>

## cv::Mat::row

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 595 · function

```
Mat cv::Mat::row(int y) const
```

AST · строки 595–598

```
597 Возвращает Mat(*this, Range(y, y + 1), Range::all())
```

<a id="sym-708748"></a>

## cv::Mat::col

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 601 · function

```
Mat cv::Mat::col(int x) const
```

AST · строки 601–604

```
603 Возвращает Mat(*this, Range::all(), Range(x, x + 1))
```

<a id="sym-708749"></a>

## cv::Mat::rowRange

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 607 · function

```
Mat cv::Mat::rowRange(int startrow,int endrow) const
```

AST · строки 607–610

```
609 Возвращает Mat(*this, Range(startrow, endrow), Range::all())
```

<a id="sym-708750"></a>

## cv::Mat::rowRange

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 613 · function

```
Mat cv::Mat::rowRange(const Range & r) const
```

AST · строки 613–616

```
615 Возвращает Mat(*this, r, Range::all())
```

<a id="sym-708751"></a>

## cv::Mat::colRange

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 619 · function

```
Mat cv::Mat::colRange(int startcol,int endcol) const
```

AST · строки 619–622

```
621 Возвращает Mat(*this, Range::all(), Range(startcol, endcol))
```

<a id="sym-708752"></a>

## cv::Mat::colRange

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 625 · function

```
Mat cv::Mat::colRange(const Range & r) const
```

AST · строки 625–628

```
627 Возвращает Mat(*this, Range::all(), r)
```

<a id="sym-708753"></a>

## cv::Mat::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 631 · function

```
Mat cv::Mat::operator ()(Range _rowRange,Range _colRange) const
```

Возвращает результат Mat с аргументами *this, _rowRange, _colRange. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 631–634

```
633 Возвращает Mat(*this, _rowRange, _colRange)
```

<a id="sym-708754"></a>

## cv::Mat::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 637 · function

```
Mat cv::Mat::operator ()(const Rect & roi) const
```

Возвращает результат Mat с аргументами *this, roi. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 637–640

```
639 Возвращает Mat(*this, roi)
```

<a id="sym-708755"></a>

## cv::Mat::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 643 · function

```
Mat cv::Mat::operator ()(const Range * ranges) const
```

Возвращает результат Mat с аргументами *this, ranges. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 643–646

```
645 Возвращает Mat(*this, ranges)
```

<a id="sym-708756"></a>

## cv::Mat::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 649 · function

```
Mat cv::Mat::operator ()(const std::vector<Range> & ranges) const
```

Возвращает результат Mat с аргументами *this, ranges. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 649–652

```
651 Возвращает Mat(*this, ranges)
```

<a id="sym-708757"></a>

## cv::Mat::isContinuous

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 655 · function

```
bool cv::Mat::isContinuous() const
```

AST · строки 655–658

```
657 Возвращает (flags & CONTINUOUS_FLAG) != 0
```

<a id="sym-708758"></a>

## cv::Mat::isSubmatrix

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 661 · function

```
bool cv::Mat::isSubmatrix() const
```

AST · строки 661–664

```
663 Возвращает (flags & SUBMATRIX_FLAG) != 0
```

<a id="sym-708759"></a>

## cv::Mat::elemSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 667 · function

```
size_t cv::Mat::elemSize() const
```

AST · строки 667–672

```
669 Объявляет — size_t res = dims > 0 ? step.p[dims - 1] : 0;
670 Вызывает CV_DbgAssert(res != 0)
671 Возвращает res
```

<a id="sym-708760"></a>

## cv::Mat::elemSize1

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 675 · function

```
size_t cv::Mat::elemSize1() const
```

Возвращает результат CV_ELEM_SIZE1 с аргументами flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 675–678

```
677 Возвращает CV_ELEM_SIZE1(flags)
```

<a id="sym-708761"></a>

## cv::Mat::type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 681 · function

```
int cv::Mat::type() const
```

Возвращает результат CV_MAT_TYPE с аргументами flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 681–684

```
683 Возвращает CV_MAT_TYPE(flags)
```

<a id="sym-708762"></a>

## cv::Mat::depth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 687 · function

```
int cv::Mat::depth() const
```

Возвращает результат CV_MAT_DEPTH с аргументами flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 687–690

```
689 Возвращает CV_MAT_DEPTH(flags)
```

<a id="sym-708763"></a>

## cv::Mat::channels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 693 · function

```
int cv::Mat::channels() const
```

Возвращает результат CV_MAT_CN с аргументами flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 693–696

```
695 Возвращает CV_MAT_CN(flags)
```

<a id="sym-708764"></a>

## cv::Mat::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 699 · function

```
uchar * cv::Mat::ptr(int y)
```

AST · строки 699–703

```
701 Вызывает CV_DbgAssert( y == 0 || (data && dims >= 1 && (unsigned)y < (unsigned)size.p[0]) )
702 Возвращает data + step.p[0] * y
```

<a id="sym-708765"></a>

## cv::Mat::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 706 · function

```
const uchar * cv::Mat::ptr(int y) const
```

AST · строки 706–710

```
708 Вызывает CV_DbgAssert( y == 0 || (data && dims >= 1 && (unsigned)y < (unsigned)size.p[0]) )
709 Возвращает data + step.p[0] * y
```

<a id="sym-708766"></a>

## cv::Mat::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 713 · function

```
_Tp * cv::Mat::ptr(int y)
```

AST · строки 713–717

```
715 Вызывает CV_DbgAssert( y == 0 || (data && dims >= 1 && (unsigned)y < (unsigned)size.p[0]) )
716 Возвращает (_Tp*)(data + step.p[0] * y)
```

<a id="sym-708767"></a>

## cv::Mat::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 720 · function

```
const _Tp * cv::Mat::ptr(int y) const
```

AST · строки 720–724

```
722 Вызывает CV_DbgAssert( y == 0 || (data && dims >= 1 && (unsigned)y < (unsigned)size.p[0]) )
723 Возвращает (const _Tp*)(data + step.p[0] * y)
```

<a id="sym-708768"></a>

## cv::Mat::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 727 · function

```
uchar * cv::Mat::ptr(int i0,int i1)
```

AST · строки 727–734

```
729 Вызывает CV_DbgAssert(dims >= 2)
730 Вызывает CV_DbgAssert(data)
731 Вызывает CV_DbgAssert((unsigned)i0 < (unsigned)size.p[0])
732 Вызывает CV_DbgAssert((unsigned)i1 < (unsigned)size.p[1])
733 Возвращает data + i0 * step.p[0] + i1 * step.p[1]
```

<a id="sym-708769"></a>

## cv::Mat::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 737 · function

```
const uchar * cv::Mat::ptr(int i0,int i1) const
```

AST · строки 737–744

```
739 Вызывает CV_DbgAssert(dims >= 2)
740 Вызывает CV_DbgAssert(data)
741 Вызывает CV_DbgAssert((unsigned)i0 < (unsigned)size.p[0])
742 Вызывает CV_DbgAssert((unsigned)i1 < (unsigned)size.p[1])
743 Возвращает data + i0 * step.p[0] + i1 * step.p[1]
```

<a id="sym-708770"></a>

## cv::Mat::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 747 · function

```
_Tp * cv::Mat::ptr(int i0,int i1)
```

AST · строки 747–754

```
749 Вызывает CV_DbgAssert(dims >= 2)
750 Вызывает CV_DbgAssert(data)
751 Вызывает CV_DbgAssert((unsigned)i0 < (unsigned)size.p[0])
752 Вызывает CV_DbgAssert((unsigned)i1 < (unsigned)size.p[1])
753 Возвращает (_Tp*)(data + i0 * step.p[0] + i1 * step.p[1])
```

<a id="sym-708771"></a>

## cv::Mat::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 757 · function

```
const _Tp * cv::Mat::ptr(int i0,int i1) const
```

AST · строки 757–764

```
759 Вызывает CV_DbgAssert(dims >= 2)
760 Вызывает CV_DbgAssert(data)
761 Вызывает CV_DbgAssert((unsigned)i0 < (unsigned)size.p[0])
762 Вызывает CV_DbgAssert((unsigned)i1 < (unsigned)size.p[1])
763 Возвращает (const _Tp*)(data + i0 * step.p[0] + i1 * step.p[1])
```

<a id="sym-708772"></a>

## cv::Mat::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 767 · function

```
uchar * cv::Mat::ptr(int i0,int i1,int i2)
```

AST · строки 767–775

```
769 Вызывает CV_DbgAssert(dims >= 3)
770 Вызывает CV_DbgAssert(data)
771 Вызывает CV_DbgAssert((unsigned)i0 < (unsigned)size.p[0])
772 Вызывает CV_DbgAssert((unsigned)i1 < (unsigned)size.p[1])
773 Вызывает CV_DbgAssert((unsigned)i2 < (unsigned)size.p[2])
774 Возвращает data + i0 * step.p[0] + i1 * step.p[1] + i2 * step.p[2]
```

<a id="sym-708773"></a>

## cv::Mat::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 778 · function

```
const uchar * cv::Mat::ptr(int i0,int i1,int i2) const
```

AST · строки 778–786

```
780 Вызывает CV_DbgAssert(dims >= 3)
781 Вызывает CV_DbgAssert(data)
782 Вызывает CV_DbgAssert((unsigned)i0 < (unsigned)size.p[0])
783 Вызывает CV_DbgAssert((unsigned)i1 < (unsigned)size.p[1])
784 Вызывает CV_DbgAssert((unsigned)i2 < (unsigned)size.p[2])
785 Возвращает data + i0 * step.p[0] + i1 * step.p[1] + i2 * step.p[2]
```

<a id="sym-708774"></a>

## cv::Mat::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 789 · function

```
_Tp * cv::Mat::ptr(int i0,int i1,int i2)
```

AST · строки 789–797

```
791 Вызывает CV_DbgAssert(dims >= 3)
792 Вызывает CV_DbgAssert(data)
793 Вызывает CV_DbgAssert((unsigned)i0 < (unsigned)size.p[0])
794 Вызывает CV_DbgAssert((unsigned)i1 < (unsigned)size.p[1])
795 Вызывает CV_DbgAssert((unsigned)i2 < (unsigned)size.p[2])
796 Возвращает (_Tp*)(data + i0 * step.p[0] + i1 * step.p[1] + i2 * step.p[2])
```

<a id="sym-708775"></a>

## cv::Mat::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 800 · function

```
const _Tp * cv::Mat::ptr(int i0,int i1,int i2) const
```

AST · строки 800–808

```
802 Вызывает CV_DbgAssert(dims >= 3)
803 Вызывает CV_DbgAssert(data)
804 Вызывает CV_DbgAssert((unsigned)i0 < (unsigned)size.p[0])
805 Вызывает CV_DbgAssert((unsigned)i1 < (unsigned)size.p[1])
806 Вызывает CV_DbgAssert((unsigned)i2 < (unsigned)size.p[2])
807 Возвращает (const _Tp*)(data + i0 * step.p[0] + i1 * step.p[1] + i2 * step.p[2])
```

<a id="sym-708776"></a>

## cv::Mat::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 811 · function

```
uchar * cv::Mat::ptr(const int * idx)
```

AST · строки 811–822

```
813 Объявляет — int i, d = dims;
814 Объявляет — uchar* p = data;
815 Вызывает CV_DbgAssert( d >= 1 && p )
816 Цикл — for( i = 0; i < d; i++ )
818   Вызывает CV_DbgAssert( (unsigned)idx[i] < (unsigned)size.p[i] )
819   Обновляет p операцией += с idx[i] * step.p[i]
821 Возвращает p
```

<a id="sym-708777"></a>

## cv::Mat::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 825 · function

```
const uchar * cv::Mat::ptr(const int * idx) const
```

AST · строки 825–836

```
827 Объявляет — int i, d = dims;
828 Объявляет — uchar* p = data;
829 Вызывает CV_DbgAssert( d >= 1 && p )
830 Цикл — for( i = 0; i < d; i++ )
832   Вызывает CV_DbgAssert( (unsigned)idx[i] < (unsigned)size.p[i] )
833   Обновляет p операцией += с idx[i] * step.p[i]
835 Возвращает p
```

<a id="sym-708778"></a>

## cv::Mat::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 839 · function

```
_Tp * cv::Mat::ptr(const int * idx)
```

AST · строки 839–850

```
841 Объявляет — int i, d = dims;
842 Объявляет — uchar* p = data;
843 Вызывает CV_DbgAssert( d >= 1 && p )
844 Цикл — for( i = 0; i < d; i++ )
846   Вызывает CV_DbgAssert( (unsigned)idx[i] < (unsigned)size.p[i] )
847   Обновляет p операцией += с idx[i] * step.p[i]
849 Возвращает (_Tp*)p
```

<a id="sym-708779"></a>

## cv::Mat::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 853 · function

```
const _Tp * cv::Mat::ptr(const int * idx) const
```

AST · строки 853–864

```
855 Объявляет — int i, d = dims;
856 Объявляет — uchar* p = data;
857 Вызывает CV_DbgAssert( d >= 1 && p )
858 Цикл — for( i = 0; i < d; i++ )
860   Вызывает CV_DbgAssert( (unsigned)idx[i] < (unsigned)size.p[i] )
861   Обновляет p операцией += с idx[i] * step.p[i]
863 Возвращает (const _Tp*)p
```

<a id="sym-708780"></a>

## cv::Mat::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 867 · function

```
uchar * cv::Mat::ptr(const Vec<int,n> & idx)
```

Возвращает результат Mat::ptr с аргументами idx.val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 867–870

```
869 Возвращает Mat::ptr(idx.val)
```

<a id="sym-708781"></a>

## cv::Mat::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 873 · function

```
const uchar * cv::Mat::ptr(const Vec<int,n> & idx) const
```

Возвращает результат Mat::ptr с аргументами idx.val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 873–876

```
875 Возвращает Mat::ptr(idx.val)
```

<a id="sym-708782"></a>

## cv::Mat::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 879 · function

```
_Tp * cv::Mat::ptr(const Vec<int,n> & idx)
```

AST · строки 879–883

```
881 Вызывает CV_DbgAssert( elemSize() == sizeof(_Tp) )
882 Возвращает Mat::ptr<_Tp>(idx.val)
```

<a id="sym-708783"></a>

## cv::Mat::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 886 · function

```
const _Tp * cv::Mat::ptr(const Vec<int,n> & idx) const
```

AST · строки 886–890

```
888 Вызывает CV_DbgAssert( elemSize() == sizeof(_Tp) )
889 Возвращает Mat::ptr<_Tp>(idx.val)
```

<a id="sym-708784"></a>

## cv::Mat::at

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 894 · function

```
_Tp & cv::Mat::at(int i0,int i1)
```

Границы Ctags · строки 894–902

```
896 Вызывает CV_DbgAssert(dims <= 2)
897 Вызывает CV_DbgAssert(data)
898 Вызывает CV_DbgAssert((unsigned)i0 < (unsigned)size.p[0])
899 Вызывает CV_DbgAssert((unsigned)(i1 * DataType<_Tp>::channels) < (unsigned)(size.p[1] * channels()))
900 Вызывает CV_DbgAssert(CV_ELEM_SIZE1(traits::Depth<_Tp>::value) == elemSize1())
901 Возвращает ((_Tp*)(data + step.p[0] * i0))[i1]
```

<a id="sym-708785"></a>

## cv::Mat::at

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 905 · function

```
const _Tp & cv::Mat::at(int i0,int i1) const
```

Границы Ctags · строки 905–913

```
907 Вызывает CV_DbgAssert(dims <= 2)
908 Вызывает CV_DbgAssert(data)
909 Вызывает CV_DbgAssert((unsigned)i0 < (unsigned)size.p[0])
910 Вызывает CV_DbgAssert((unsigned)(i1 * DataType<_Tp>::channels) < (unsigned)(size.p[1] * channels()))
911 Вызывает CV_DbgAssert(CV_ELEM_SIZE1(traits::Depth<_Tp>::value) == elemSize1())
912 Возвращает ((const _Tp*)(data + step.p[0] * i0))[i1]
```

<a id="sym-708786"></a>

## cv::Mat::at

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 916 · function

```
_Tp & cv::Mat::at(Point pt)
```

Границы Ctags · строки 916–924

```
918 Вызывает CV_DbgAssert(dims <= 2)
919 Вызывает CV_DbgAssert(data)
920 Вызывает CV_DbgAssert((unsigned)pt.y < (unsigned)size.p[0])
921 Вызывает CV_DbgAssert((unsigned)(pt.x * DataType<_Tp>::channels) < (unsigned)(size.p[1] * channels()))
922 Вызывает CV_DbgAssert(CV_ELEM_SIZE1(traits::Depth<_Tp>::value) == elemSize1())
923 Возвращает ((_Tp*)(data + step.p[0] * pt.y))[pt.x]
```

<a id="sym-708787"></a>

## cv::Mat::at

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 927 · function

```
const _Tp & cv::Mat::at(Point pt) const
```

Границы Ctags · строки 927–935

```
929 Вызывает CV_DbgAssert(dims <= 2)
930 Вызывает CV_DbgAssert(data)
931 Вызывает CV_DbgAssert((unsigned)pt.y < (unsigned)size.p[0])
932 Вызывает CV_DbgAssert((unsigned)(pt.x * DataType<_Tp>::channels) < (unsigned)(size.p[1] * channels()))
933 Вызывает CV_DbgAssert(CV_ELEM_SIZE1(traits::Depth<_Tp>::value) == elemSize1())
934 Возвращает ((const _Tp*)(data + step.p[0] * pt.y))[pt.x]
```

<a id="sym-708788"></a>

## cv::Mat::at

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 938 · function

```
_Tp & cv::Mat::at(int i0)
```

Границы Ctags · строки 938–950

```
940 Вызывает CV_DbgAssert(dims <= 2)
941 Вызывает CV_DbgAssert(data)
942 Вызывает CV_DbgAssert((unsigned)i0 < (unsigned)(size.p[0] * size.p[1]))
943 Вызывает CV_DbgAssert(elemSize() == sizeof(_Tp))
944 Если ( isContinuous() || size.p[0] == 1 )
945   Возвращает ((_Tp*)data)[i0]
946 Если ( size.p[1] == 1 )
947   Возвращает *(_Tp*)(data + step.p[0] * i0)
948 Объявляет — int i = i0 / cols, j = i0 - i * cols;
949 Возвращает ((_Tp*)(data + step.p[0] * i))[j]
```

<a id="sym-708789"></a>

## cv::Mat::at

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 953 · function

```
const _Tp & cv::Mat::at(int i0) const
```

Границы Ctags · строки 953–965

```
955 Вызывает CV_DbgAssert(dims <= 2)
956 Вызывает CV_DbgAssert(data)
957 Вызывает CV_DbgAssert((unsigned)i0 < (unsigned)(size.p[0] * size.p[1]))
958 Вызывает CV_DbgAssert(elemSize() == sizeof(_Tp))
959 Если ( isContinuous() || size.p[0] == 1 )
960   Возвращает ((const _Tp*)data)[i0]
961 Если ( size.p[1] == 1 )
962   Возвращает *(const _Tp*)(data + step.p[0] * i0)
963 Объявляет — int i = i0 / cols, j = i0 - i * cols;
964 Возвращает ((const _Tp*)(data + step.p[0] * i))[j]
```

<a id="sym-708790"></a>

## cv::Mat::at

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 968 · function

```
_Tp & cv::Mat::at(int i0,int i1,int i2)
```

Границы Ctags · строки 968–972

```
970 Вызывает CV_DbgAssert( elemSize() == sizeof(_Tp) )
971 Возвращает *(_Tp*)ptr(i0, i1, i2)
```

<a id="sym-708791"></a>

## cv::Mat::at

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 975 · function

```
const _Tp & cv::Mat::at(int i0,int i1,int i2) const
```

Границы Ctags · строки 975–979

```
977 Вызывает CV_DbgAssert( elemSize() == sizeof(_Tp) )
978 Возвращает *(const _Tp*)ptr(i0, i1, i2)
```

<a id="sym-708792"></a>

## cv::Mat::at

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 982 · function

```
_Tp & cv::Mat::at(const int * idx)
```

Границы Ctags · строки 982–986

```
984 Вызывает CV_DbgAssert( elemSize() == sizeof(_Tp) )
985 Возвращает *(_Tp*)ptr(idx)
```

<a id="sym-708793"></a>

## cv::Mat::at

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 989 · function

```
const _Tp & cv::Mat::at(const int * idx) const
```

Границы Ctags · строки 989–993

```
991 Вызывает CV_DbgAssert( elemSize() == sizeof(_Tp) )
992 Возвращает *(const _Tp*)ptr(idx)
```

<a id="sym-708794"></a>

## cv::Mat::at

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 996 · function

```
_Tp & cv::Mat::at(const Vec<int,n> & idx)
```

Границы Ctags · строки 996–1000

```
998 Вызывает CV_DbgAssert( elemSize() == sizeof(_Tp) )
999 Возвращает *(_Tp*)ptr(idx.val)
```

<a id="sym-708795"></a>

## cv::Mat::at

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1003 · function

```
const _Tp & cv::Mat::at(const Vec<int,n> & idx) const
```

Границы Ctags · строки 1003–1007

```
1005 Вызывает CV_DbgAssert( elemSize() == sizeof(_Tp) )
1006 Возвращает *(const _Tp*)ptr(idx.val)
```

<a id="sym-708796"></a>

## cv::Mat::begin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1010 · function

```
MatConstIterator_<_Tp> cv::Mat::begin() const
```

AST · строки 1010–1016

```
1012 Если (empty())
1013   Возвращает MatConstIterator_<_Tp>()
1014 Вызывает CV_DbgAssert( elemSize() == sizeof(_Tp) )
1015 Возвращает MatConstIterator_<_Tp>((const Mat_<_Tp>*)this)
```

<a id="sym-708797"></a>

## cv::Mat::rbegin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1019 · function

```
std::reverse_iterator<MatConstIterator_<_Tp>> cv::Mat::rbegin() const
```

AST · строки 1019–1027

```
1021 Если (empty())
1022   Возвращает std::reverse_iterator<MatConstIterator_<_Tp>>()
1023 Вызывает CV_DbgAssert( elemSize() == sizeof(_Tp) )
1024 Объявляет — MatConstIterator_<_Tp> it((const Mat_<_Tp>*)this);
1025 Обновляет it операцией += с total()
1026 Возвращает std::reverse_iterator<MatConstIterator_<_Tp>> (it)
```

<a id="sym-708798"></a>

## cv::Mat::end

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1030 · function

```
MatConstIterator_<_Tp> cv::Mat::end() const
```

AST · строки 1030–1038

```
1032 Если (empty())
1033   Возвращает MatConstIterator_<_Tp>()
1034 Вызывает CV_DbgAssert( elemSize() == sizeof(_Tp) )
1035 Объявляет — MatConstIterator_<_Tp> it((const Mat_<_Tp>*)this);
1036 Обновляет it операцией += с total()
1037 Возвращает it
```

<a id="sym-708799"></a>

## cv::Mat::rend

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1041 · function

```
std::reverse_iterator<MatConstIterator_<_Tp>> cv::Mat::rend() const
```

AST · строки 1041–1047

```
1043 Если (empty())
1044   Возвращает std::reverse_iterator<MatConstIterator_<_Tp>>()
1045 Вызывает CV_DbgAssert( elemSize() == sizeof(_Tp) )
1046 Возвращает std::reverse_iterator<MatConstIterator_<_Tp>>((const Mat_<_Tp>*)this)
```

<a id="sym-708800"></a>

## cv::Mat::begin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1050 · function

```
MatIterator_<_Tp> cv::Mat::begin()
```

AST · строки 1050–1056

```
1052 Если (empty())
1053   Возвращает MatIterator_<_Tp>()
1054 Вызывает CV_DbgAssert( elemSize() == sizeof(_Tp) )
1055 Возвращает MatIterator_<_Tp>((Mat_<_Tp>*)this)
```

<a id="sym-708801"></a>

## cv::Mat::rbegin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1059 · function

```
std::reverse_iterator<MatIterator_<_Tp>> cv::Mat::rbegin()
```

AST · строки 1059–1067

```
1061 Если (empty())
1062   Возвращает std::reverse_iterator<MatIterator_<_Tp>>()
1063 Вызывает CV_DbgAssert( elemSize() == sizeof(_Tp) )
1064 Объявляет — MatIterator_<_Tp> it((Mat_<_Tp>*)this);
1065 Обновляет it операцией += с total()
1066 Возвращает std::reverse_iterator<MatIterator_<_Tp>>(it)
```

<a id="sym-708802"></a>

## cv::Mat::end

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1070 · function

```
MatIterator_<_Tp> cv::Mat::end()
```

AST · строки 1070–1078

```
1072 Если (empty())
1073   Возвращает MatIterator_<_Tp>()
1074 Вызывает CV_DbgAssert( elemSize() == sizeof(_Tp) )
1075 Объявляет — MatIterator_<_Tp> it((Mat_<_Tp>*)this);
1076 Обновляет it операцией += с total()
1077 Возвращает it
```

<a id="sym-708803"></a>

## cv::Mat::rend

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1081 · function

```
std::reverse_iterator<MatIterator_<_Tp>> cv::Mat::rend()
```

AST · строки 1081–1087

```
1083 Если (empty())
1084   Возвращает std::reverse_iterator<MatIterator_<_Tp>>()
1085 Вызывает CV_DbgAssert( elemSize() == sizeof(_Tp) )
1086 Возвращает std::reverse_iterator<MatIterator_<_Tp>>(MatIterator_<_Tp>((Mat_<_Tp>*)this))
```

<a id="sym-708804"></a>

## cv::Mat::forEach

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1090 · function

```
void cv::Mat::forEach(const Functor & operation)
```

AST · строки 1090–1092

```
1091 Вызывает this->forEach_impl<_Tp>(operation)
```

<a id="sym-708805"></a>

## cv::Mat::forEach

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1095 · function

```
void cv::Mat::forEach(const Functor & operation) const
```

AST · строки 1095–1098

```
1097 Вызывает (const_cast<Mat*>(this))->forEach<_Tp>(operation)
```

<a id="sym-708806"></a>

## cv::Mat::operator std::vector<_Tp>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1101 · function

```
cv::Mat::operator std::vector<_Tp>() const
```

Границы Ctags · строки 1101–1106

```
1103 Объявляет — std::vector<_Tp> v;
1104 Вызывает copyTo(v)
1105 Возвращает v
```

<a id="sym-708807"></a>

## cv::Mat::operator std::array<_Tp,_Nm>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1109 · function

```
cv::Mat::operator std::array<_Tp,_Nm>() const
```

Границы Ctags · строки 1109–1114

```
1111 Объявляет — std::array<_Tp, _Nm> v;
1112 Вызывает copyTo(v)
1113 Возвращает v
```

<a id="sym-708808"></a>

## cv::Mat::operator Vec<_Tp,n>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1117 · function

```
cv::Mat::operator Vec<_Tp,n>() const
```

Границы Ctags · строки 1117–1128

```
1119 Вызывает CV_Assert( data && dims <= 2 && (rows == 1 || cols == 1) && rows + cols - 1 == n && channels() == 1 )
1122 Если ( isContinuous() && type() == traits::Type<_Tp>::value )
1123   Возвращает Vec<_Tp, n>((_Tp*)data)
1124 Объявляет — Vec<_Tp, n> v;
1125 Объявляет — Mat tmp(rows, cols, traits::Type<_Tp>::value, v.val);
1126 Вызывает convertTo(tmp, tmp.type())
1127 Возвращает v
```

<a id="sym-708809"></a>

## cv::Mat::operator Matx<_Tp,m,n>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1131 · function

```
cv::Mat::operator Matx<_Tp,m,n>() const
```

Границы Ctags · строки 1131–1141

```
1133 Вызывает CV_Assert( data && dims <= 2 && rows == m && cols == n && channels() == 1 )
1135 Если ( isContinuous() && type() == traits::Type<_Tp>::value )
1136   Возвращает Matx<_Tp, m, n>((_Tp*)data)
1137 Объявляет — Matx<_Tp, m, n> mtx;
1138 Объявляет — Mat tmp(rows, cols, traits::Type<_Tp>::value, mtx.val);
1139 Вызывает convertTo(tmp, tmp.type())
1140 Возвращает mtx
```

<a id="sym-708810"></a>

## cv::Mat::push_back

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1144 · function

```
void cv::Mat::push_back(const _Tp & elem)
```

AST · строки 1144–1161

```
1146 Если ( !data )
1148   Записывает в *this значение Mat(1, 1, traits::Type<_Tp>::value, (void*)&elem).clone()
1149   Завершает вызов без значения
1151 Вызывает CV_Assert(traits::Type<_Tp>::value == type() && cols == 1 /* && dims == 2 (cols == 1 implies dims == 2) */)
1153 Объявляет — const uchar* tmp = dataend + step[0];
1154 Если ( !isSubmatrix() && isContinuous() && tmp <= datalimit )
1156   Записывает в *(_Tp*)(data + (size.p[0]++) * step.p[0]) значение elem
1157   Записывает в dataend значение tmp
1159 Иначе
1160   Вызывает push_back_(&elem)
```

<a id="sym-708811"></a>

## cv::Mat::push_back

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1164 · function

```
void cv::Mat::push_back(const Mat_<_Tp> & m)
```

AST · строки 1164–1167

```
1166 Вызывает push_back((const Mat&)m)
```

<a id="sym-708812"></a>

## cv::Mat::push_back

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1170 · function

```
void cv::Mat::push_back(const MatExpr & expr)
```

AST · строки 1170–1173

```
1172 Вызывает push_back(static_cast<Mat>(expr))
```

<a id="sym-708813"></a>

## cv::Mat::push_back

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1177 · function

```
void cv::Mat::push_back(const std::vector<_Tp> & v)
```

AST · строки 1177–1180

```
1179 Вызывает push_back(Mat(v))
```

<a id="sym-708814"></a>

## cv::MatSize::MatSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1186 · function

```
cv::MatSize::MatSize(int * _p)
```

AST · строки 1186–1187

```
1187 Инициализирует — : p(_p)
1187 Пустое тело функции.
```

<a id="sym-708815"></a>

## cv::MatSize::dims

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1190 · function

```
int cv::MatSize::dims() const
```

AST · строки 1190–1193

```
1192 Возвращает (p - 1)[0]
```

<a id="sym-708816"></a>

## cv::MatSize::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1196 · function

```
Size cv::MatSize::operator ()() const
```

AST · строки 1196–1200

```
1198 Вызывает CV_DbgAssert(dims() <= 2)
1199 Возвращает Size(p[1], p[0])
```

<a id="sym-708817"></a>

## cv::MatSize::operator []

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1203 · function

```
const int & cv::MatSize::operator [](int i) const
```

Границы Ctags · строки 1203–1210

```
1205 Вызывает CV_DbgAssert(i < dims())
1206 Ветка препроцессора — #ifdef __OPENCV_BUILD
1207   Вызывает CV_DbgAssert(i >= 0)
1209 Возвращает p[i]
```

<a id="sym-708818"></a>

## cv::MatSize::operator []

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1213 · function

```
int & cv::MatSize::operator [](int i)
```

Границы Ctags · строки 1213–1220

```
1215 Вызывает CV_DbgAssert(i < dims())
1216 Ветка препроцессора — #ifdef __OPENCV_BUILD
1217   Вызывает CV_DbgAssert(i >= 0)
1219 Возвращает p[i]
```

<a id="sym-708819"></a>

## cv::MatSize::operator const int*

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1223 · function

```
cv::MatSize::operator const int*() const
```

Границы Ctags · строки 1223–1226

```
1225 Возвращает p
```

<a id="sym-708820"></a>

## cv::MatSize::operator !=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1229 · function

```
bool cv::MatSize::operator !=(const MatSize & sz) const
```

AST · строки 1229–1232

```
1231 Возвращает !(*this == sz)
```

<a id="sym-708821"></a>

## cv::MatStep::MatStep

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1239 · function

```
cv::MatStep::MatStep()
```

Границы Ctags · строки 1239–1242

```
1241 Записывает в p значение buf
1241 Записывает в p[0] значение p[1] = 0
```

<a id="sym-708822"></a>

## cv::MatStep::MatStep

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1245 · function

```
cv::MatStep::MatStep(size_t s)
```

AST · строки 1245–1248

```
1247 Записывает в p значение buf
1247 Записывает в p[0] значение s
1247 Записывает в p[1] значение 0
```

<a id="sym-708823"></a>

## cv::MatStep::operator []

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1251 · function

```
const size_t & cv::MatStep::operator [](int i) const
```

Возвращает результат индексирования p значением i. Проверка допустимости индекса внутри оператора [] зависит от типа p.

Границы Ctags · строки 1251–1254

```
1253 Возвращает p[i]
```

<a id="sym-708824"></a>

## cv::MatStep::operator []

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1257 · function

```
size_t & cv::MatStep::operator [](int i)
```

Возвращает результат индексирования p значением i. Проверка допустимости индекса внутри оператора [] зависит от типа p.

Границы Ctags · строки 1257–1260

```
1259 Возвращает p[i]
```

<a id="sym-708825"></a>

## cv::MatStep::operator size_t

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1262 · function

```
cv::MatStep::operator size_t() const
```

Границы Ctags · строки 1262–1266

```
1264 Вызывает CV_DbgAssert( p == buf )
1265 Возвращает buf[0]
```

<a id="sym-708826"></a>

## cv::MatStep::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1268 · function

```
MatStep & cv::MatStep::operator =(size_t s)
```

Границы Ctags · строки 1268–1273

```
1270 Вызывает CV_DbgAssert( p == buf )
1271 Записывает в buf[0] значение s
1272 Возвращает *this
```

<a id="sym-708827"></a>

## cv::Mat_::Mat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1280 · function

```
cv::Mat_::Mat_()
```

AST · строки 1280–1284

```
1281 Инициализирует — : Mat()
1283 Записывает в flags значение (flags & ~CV_MAT_TYPE_MASK) + traits::Type<_Tp>::value
```

<a id="sym-708828"></a>

## cv::Mat_::Mat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1287 · function

```
cv::Mat_::Mat_(int _rows,int _cols)
```

AST · строки 1287–1290

```
1288 Инициализирует — : Mat(_rows, _cols, traits::Type<_Tp>::value)
1289 Пустое тело функции.
```

<a id="sym-708829"></a>

## cv::Mat_::Mat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1293 · function

```
cv::Mat_::Mat_(int _rows,int _cols,const _Tp & value)
```

AST · строки 1293–1297

```
1294 Инициализирует — : Mat(_rows, _cols, traits::Type<_Tp>::value)
1296 Записывает в *this значение value
```

<a id="sym-708830"></a>

## cv::Mat_::Mat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1300 · function

```
cv::Mat_::Mat_(Size _sz)
```

AST · строки 1300–1302

```
1301 Инициализирует — : Mat(_sz.height, _sz.width, traits::Type<_Tp>::value)
1302 Пустое тело функции.
```

<a id="sym-708831"></a>

## cv::Mat_::Mat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1305 · function

```
cv::Mat_::Mat_(Size _sz,const _Tp & value)
```

AST · строки 1305–1309

```
1306 Инициализирует — : Mat(_sz.height, _sz.width, traits::Type<_Tp>::value)
1308 Записывает в *this значение value
```

<a id="sym-708832"></a>

## cv::Mat_::Mat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1312 · function

```
cv::Mat_::Mat_(int _dims,const int * _sz)
```

AST · строки 1312–1314

```
1313 Инициализирует — : Mat(_dims, _sz, traits::Type<_Tp>::value)
1314 Пустое тело функции.
```

<a id="sym-708833"></a>

## cv::Mat_::Mat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1317 · function

```
cv::Mat_::Mat_(int _dims,const int * _sz,const _Tp & _s)
```

AST · строки 1317–1319

```
1318 Инициализирует — : Mat(_dims, _sz, traits::Type<_Tp>::value, Scalar(_s))
1319 Пустое тело функции.
```

<a id="sym-708834"></a>

## cv::Mat_::Mat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1322 · function

```
cv::Mat_::Mat_(int _dims,const int * _sz,_Tp * _data,const size_t * _steps)
```

AST · строки 1322–1324

```
1323 Инициализирует — : Mat(_dims, _sz, traits::Type<_Tp>::value, _data, _steps)
1324 Пустое тело функции.
```

<a id="sym-708835"></a>

## cv::Mat_::Mat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1327 · function

```
cv::Mat_::Mat_(const Mat_<_Tp> & m,const Range * ranges)
```

AST · строки 1327–1329

```
1328 Инициализирует — : Mat(m, ranges)
1329 Пустое тело функции.
```

<a id="sym-708836"></a>

## cv::Mat_::Mat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1332 · function

```
cv::Mat_::Mat_(const Mat_<_Tp> & m,const std::vector<Range> & ranges)
```

AST · строки 1332–1334

```
1333 Инициализирует — : Mat(m, ranges)
1334 Пустое тело функции.
```

<a id="sym-708837"></a>

## cv::Mat_::Mat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1337 · function

```
cv::Mat_::Mat_(const Mat & m)
```

AST · строки 1337–1342

```
1338 Инициализирует — : Mat()
1340 Записывает в flags значение (flags & ~CV_MAT_TYPE_MASK) + traits::Type<_Tp>::value
1341 Записывает в *this значение m
```

<a id="sym-708838"></a>

## cv::Mat_::Mat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1345 · function

```
cv::Mat_::Mat_(const Mat_ & m)
```

AST · строки 1345–1347

```
1346 Инициализирует — : Mat(m)
1347 Пустое тело функции.
```

<a id="sym-708839"></a>

## cv::Mat_::Mat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1350 · function

```
cv::Mat_::Mat_(int _rows,int _cols,_Tp * _data,size_t steps)
```

AST · строки 1350–1352

```
1351 Инициализирует — : Mat(_rows, _cols, traits::Type<_Tp>::value, _data, steps)
1352 Пустое тело функции.
```

<a id="sym-708840"></a>

## cv::Mat_::Mat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1355 · function

```
cv::Mat_::Mat_(const Mat_ & m,const Range & _rowRange,const Range & _colRange)
```

AST · строки 1355–1357

```
1356 Инициализирует — : Mat(m, _rowRange, _colRange)
1357 Пустое тело функции.
```

<a id="sym-708841"></a>

## cv::Mat_::Mat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1360 · function

```
cv::Mat_::Mat_(const Mat_ & m,const Rect & roi)
```

AST · строки 1360–1362

```
1361 Инициализирует — : Mat(m, roi)
1362 Пустое тело функции.
```

<a id="sym-708842"></a>

## cv::Mat_::Mat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1365 · function

```
cv::Mat_::Mat_(const Vec<typename DataType<_Tp>::channel_type,n> & vec,bool copyData)
```

AST · строки 1365–1371

```
1366 Инициализирует — : Mat(n / DataType<_Tp>::channels, 1, traits::Type<_Tp>::value, (void*)&vec)
1368 Вызывает CV_Assert(n%DataType<_Tp>::channels == 0)
1369 Если ( copyData )
1370   Записывает в *this значение clone()
```

<a id="sym-708843"></a>

## cv::Mat_::Mat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1374 · function

```
cv::Mat_::Mat_(const Matx<typename DataType<_Tp>::channel_type,m,n> & M,bool copyData)
```

AST · строки 1374–1380

```
1375 Инициализирует — : Mat(m, n / DataType<_Tp>::channels, traits::Type<_Tp>::value, (void*)&M)
1377 Вызывает CV_Assert(n % DataType<_Tp>::channels == 0)
1378 Если ( copyData )
1379   Записывает в *this значение clone()
```

<a id="sym-708844"></a>

## cv::Mat_::Mat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1383 · function

```
cv::Mat_::Mat_(const Point_<typename DataType<_Tp>::channel_type> & pt,bool copyData)
```

AST · строки 1383–1389

```
1384 Инициализирует — : Mat(2 / DataType<_Tp>::channels, 1, traits::Type<_Tp>::value, (void*)&pt)
1386 Вызывает CV_Assert(2 % DataType<_Tp>::channels == 0)
1387 Если ( copyData )
1388   Записывает в *this значение clone()
```

<a id="sym-708845"></a>

## cv::Mat_::Mat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1392 · function

```
cv::Mat_::Mat_(const Point3_<typename DataType<_Tp>::channel_type> & pt,bool copyData)
```

AST · строки 1392–1398

```
1393 Инициализирует — : Mat(3 / DataType<_Tp>::channels, 1, traits::Type<_Tp>::value, (void*)&pt)
1395 Вызывает CV_Assert(3 % DataType<_Tp>::channels == 0)
1396 Если ( copyData )
1397   Записывает в *this значение clone()
```

<a id="sym-708846"></a>

## cv::Mat_::Mat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1401 · function

```
cv::Mat_::Mat_(const MatCommaInitializer_<_Tp> & commaInitializer)
```

AST · строки 1401–1403

```
1402 Инициализирует — : Mat(commaInitializer)
1403 Пустое тело функции.
```

<a id="sym-708847"></a>

## cv::Mat_::Mat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1406 · function

```
cv::Mat_::Mat_(const std::vector<_Tp> & vec,bool copyData)
```

AST · строки 1406–1408

```
1407 Инициализирует — : Mat(vec, copyData)
1408 Пустое тело функции.
```

<a id="sym-708848"></a>

## cv::Mat_::Mat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1411 · function

```
cv::Mat_::Mat_(std::initializer_list<_Tp> list)
```

AST · строки 1411–1413

```
1412 Инициализирует — : Mat(list)
1413 Пустое тело функции.
```

<a id="sym-708849"></a>

## cv::Mat_::Mat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1416 · function

```
cv::Mat_::Mat_(const std::initializer_list<int> sizes,std::initializer_list<_Tp> list)
```

AST · строки 1416–1418

```
1417 Инициализирует — : Mat(sizes, list)
1418 Пустое тело функции.
```

<a id="sym-708850"></a>

## cv::Mat_::Mat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1421 · function

```
cv::Mat_::Mat_(const std::array<_Tp,_Nm> & arr,bool copyData)
```

AST · строки 1421–1423

```
1422 Инициализирует — : Mat(arr, copyData)
1423 Пустое тело функции.
```

<a id="sym-708851"></a>

## cv::Mat_::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1426 · function

```
Mat_<_Tp> & cv::Mat_::operator =(const Mat & m)
```

Границы Ctags · строки 1426–1445

```
1428 Если (m.empty())
1430   Вызывает release()
1431   Возвращает *this
1433 Если ( traits::Type<_Tp>::value == m.type() )
1435   Вызывает Mat::operator = (m)
1436   Возвращает *this
1438 Если ( traits::Depth<_Tp>::value == m.depth() )
1440   Возвращает (*this = m.reshape(DataType<_Tp>::channels, m.dims, 0))
1442 Вызывает CV_Assert(DataType<_Tp>::channels == m.channels() || m.empty())
1443 Вызывает m.convertTo(*this, type())
1444 Возвращает *this
```

<a id="sym-708852"></a>

## cv::Mat_::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1448 · function

```
Mat_<_Tp> & cv::Mat_::operator =(const Mat_ & m)
```

Границы Ctags · строки 1448–1452

```
1450 Вызывает Mat::operator=(m)
1451 Возвращает *this
```

<a id="sym-708853"></a>

## cv::Mat_::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1455 · function

```
Mat_<_Tp> & cv::Mat_::operator =(const _Tp & s)
```

Границы Ctags · строки 1455–1460

```
1457 Операция — typedef typename DataType<_Tp>::vec_type VT;
1458 Вызывает Mat::operator=(Scalar((const VT&)s))
1459 Возвращает *this
```

<a id="sym-708854"></a>

## cv::Mat_::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1463 · function

```
void cv::Mat_::create(int _rows,int _cols)
```

Передаёт управление Mat::create с аргументами _rows, _cols, traits::Type<_Tp>::value. Сам вызов записан как отдельная инструкция.

AST · строки 1463–1466

```
1465 Вызывает Mat::create(_rows, _cols, traits::Type<_Tp>::value)
```

<a id="sym-708855"></a>

## cv::Mat_::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1469 · function

```
void cv::Mat_::create(Size _sz)
```

Передаёт управление Mat::create с аргументами _sz, traits::Type<_Tp>::value. Сам вызов записан как отдельная инструкция.

AST · строки 1469–1472

```
1471 Вызывает Mat::create(_sz, traits::Type<_Tp>::value)
```

<a id="sym-708856"></a>

## cv::Mat_::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1475 · function

```
void cv::Mat_::create(int _dims,const int * _sz)
```

Передаёт управление Mat::create с аргументами _dims, _sz, traits::Type<_Tp>::value. Сам вызов записан как отдельная инструкция.

AST · строки 1475–1478

```
1477 Вызывает Mat::create(_dims, _sz, traits::Type<_Tp>::value)
```

<a id="sym-708857"></a>

## cv::Mat_::release

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1481 · function

```
void cv::Mat_::release()
```

AST · строки 1481–1485

```
1483 Вызывает Mat::release()
1484 Записывает в flags значение (flags & ~CV_MAT_TYPE_MASK) + traits::Type<_Tp>::value
```

<a id="sym-708858"></a>

## cv::Mat_::cross

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1488 · function

```
Mat_<_Tp> cv::Mat_::cross(const Mat_ & m) const
```

AST · строки 1488–1491

```
1490 Возвращает Mat_<_Tp>(Mat::cross(m))
```

<a id="sym-708859"></a>

## cv::Mat_::operator Mat_<T2>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1494 · function

```
cv::Mat_::operator Mat_<T2>() const
```

Границы Ctags · строки 1494–1497

```
1496 Возвращает Mat_<T2>(static_cast<const Mat&>(*this))
```

<a id="sym-708860"></a>

## cv::Mat_::row

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1500 · function

```
Mat_<_Tp> cv::Mat_::row(int y) const
```

AST · строки 1500–1503

```
1502 Возвращает Mat_(*this, Range(y, y+1), Range::all())
```

<a id="sym-708861"></a>

## cv::Mat_::col

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1506 · function

```
Mat_<_Tp> cv::Mat_::col(int x) const
```

AST · строки 1506–1509

```
1508 Возвращает Mat_(*this, Range::all(), Range(x, x+1))
```

<a id="sym-708862"></a>

## cv::Mat_::diag

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1512 · function

```
Mat_<_Tp> cv::Mat_::diag(int d) const
```

AST · строки 1512–1515

```
1514 Возвращает Mat_(Mat::diag(d))
```

<a id="sym-708863"></a>

## cv::Mat_::clone

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1518 · function

```
Mat_<_Tp> cv::Mat_::clone() const
```

AST · строки 1518–1521

```
1520 Возвращает Mat_(Mat::clone())
```

<a id="sym-708864"></a>

## cv::Mat_::elemSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1524 · function

```
size_t cv::Mat_::elemSize() const
```

AST · строки 1524–1528

```
1526 Вызывает CV_DbgAssert( Mat::elemSize() == sizeof(_Tp) )
1527 Возвращает sizeof(_Tp)
```

<a id="sym-708865"></a>

## cv::Mat_::elemSize1

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1531 · function

```
size_t cv::Mat_::elemSize1() const
```

AST · строки 1531–1535

```
1533 Вызывает CV_DbgAssert( Mat::elemSize1() == sizeof(_Tp) / DataType<_Tp>::channels )
1534 Возвращает sizeof(_Tp) / DataType<_Tp>::channels
```

<a id="sym-708866"></a>

## cv::Mat_::type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1538 · function

```
int cv::Mat_::type() const
```

AST · строки 1538–1542

```
1540 Вызывает CV_DbgAssert( Mat::type() == traits::Type<_Tp>::value )
1541 Возвращает traits::Type<_Tp>::value
```

<a id="sym-708867"></a>

## cv::Mat_::depth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1545 · function

```
int cv::Mat_::depth() const
```

AST · строки 1545–1549

```
1547 Вызывает CV_DbgAssert( Mat::depth() == traits::Depth<_Tp>::value )
1548 Возвращает traits::Depth<_Tp>::value
```

<a id="sym-708868"></a>

## cv::Mat_::channels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1552 · function

```
int cv::Mat_::channels() const
```

AST · строки 1552–1556

```
1554 Вызывает CV_DbgAssert( Mat::channels() == DataType<_Tp>::channels )
1555 Возвращает DataType<_Tp>::channels
```

<a id="sym-708869"></a>

## cv::Mat_::stepT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1559 · function

```
size_t cv::Mat_::stepT(int i) const
```

AST · строки 1559–1562

```
1561 Возвращает step.p[i] / elemSize()
```

<a id="sym-708870"></a>

## cv::Mat_::step1

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1565 · function

```
size_t cv::Mat_::step1(int i) const
```

AST · строки 1565–1568

```
1567 Возвращает step.p[i] / elemSize1()
```

<a id="sym-708871"></a>

## cv::Mat_::adjustROI

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1571 · function

```
Mat_<_Tp> & cv::Mat_::adjustROI(int dtop,int dbottom,int dleft,int dright)
```

Границы Ctags · строки 1571–1574

```
1573 Возвращает (Mat_<_Tp>&)(Mat::adjustROI(dtop, dbottom, dleft, dright))
```

<a id="sym-708872"></a>

## cv::Mat_::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1577 · function

```
Mat_<_Tp> cv::Mat_::operator ()(const Range & _rowRange,const Range & _colRange) const
```

AST · строки 1577–1580

```
1579 Возвращает Mat_<_Tp>(*this, _rowRange, _colRange)
```

<a id="sym-708873"></a>

## cv::Mat_::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1583 · function

```
Mat_<_Tp> cv::Mat_::operator ()(const Rect & roi) const
```

AST · строки 1583–1586

```
1585 Возвращает Mat_<_Tp>(*this, roi)
```

<a id="sym-708874"></a>

## cv::Mat_::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1589 · function

```
Mat_<_Tp> cv::Mat_::operator ()(const Range * ranges) const
```

AST · строки 1589–1592

```
1591 Возвращает Mat_<_Tp>(*this, ranges)
```

<a id="sym-708875"></a>

## cv::Mat_::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1595 · function

```
Mat_<_Tp> cv::Mat_::operator ()(const std::vector<Range> & ranges) const
```

AST · строки 1595–1598

```
1597 Возвращает Mat_<_Tp>(*this, ranges)
```

<a id="sym-708876"></a>

## cv::Mat_::operator []

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1601 · function

```
_Tp * cv::Mat_::operator [](int y)
```

AST · строки 1601–1605

```
1603 Вызывает CV_DbgAssert( 0 <= y && y < size.p[0] )
1604 Возвращает (_Tp*)(data + y*step.p[0])
```

<a id="sym-708877"></a>

## cv::Mat_::operator []

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1608 · function

```
const _Tp * cv::Mat_::operator [](int y) const
```

AST · строки 1608–1612

```
1610 Вызывает CV_DbgAssert( 0 <= y && y < size.p[0] )
1611 Возвращает (const _Tp*)(data + y*step.p[0])
```

<a id="sym-708878"></a>

## cv::Mat_::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1615 · function

```
_Tp & cv::Mat_::operator ()(int i0,int i1)
```

Границы Ctags · строки 1615–1623

```
1617 Вызывает CV_DbgAssert(dims <= 2)
1618 Вызывает CV_DbgAssert(data)
1619 Вызывает CV_DbgAssert((unsigned)i0 < (unsigned)size.p[0])
1620 Вызывает CV_DbgAssert((unsigned)i1 < (unsigned)size.p[1])
1621 Вызывает CV_DbgAssert(type() == traits::Type<_Tp>::value)
1622 Возвращает ((_Tp*)(data + step.p[0] * i0))[i1]
```

<a id="sym-708879"></a>

## cv::Mat_::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1626 · function

```
const _Tp & cv::Mat_::operator ()(int i0,int i1) const
```

Границы Ctags · строки 1626–1634

```
1628 Вызывает CV_DbgAssert(dims <= 2)
1629 Вызывает CV_DbgAssert(data)
1630 Вызывает CV_DbgAssert((unsigned)i0 < (unsigned)size.p[0])
1631 Вызывает CV_DbgAssert((unsigned)i1 < (unsigned)size.p[1])
1632 Вызывает CV_DbgAssert(type() == traits::Type<_Tp>::value)
1633 Возвращает ((const _Tp*)(data + step.p[0] * i0))[i1]
```

<a id="sym-708880"></a>

## cv::Mat_::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1637 · function

```
_Tp & cv::Mat_::operator ()(Point pt)
```

Границы Ctags · строки 1637–1645

```
1639 Вызывает CV_DbgAssert(dims <= 2)
1640 Вызывает CV_DbgAssert(data)
1641 Вызывает CV_DbgAssert((unsigned)pt.y < (unsigned)size.p[0])
1642 Вызывает CV_DbgAssert((unsigned)pt.x < (unsigned)size.p[1])
1643 Вызывает CV_DbgAssert(type() == traits::Type<_Tp>::value)
1644 Возвращает ((_Tp*)(data + step.p[0] * pt.y))[pt.x]
```

<a id="sym-708881"></a>

## cv::Mat_::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1648 · function

```
const _Tp & cv::Mat_::operator ()(Point pt) const
```

Границы Ctags · строки 1648–1656

```
1650 Вызывает CV_DbgAssert(dims <= 2)
1651 Вызывает CV_DbgAssert(data)
1652 Вызывает CV_DbgAssert((unsigned)pt.y < (unsigned)size.p[0])
1653 Вызывает CV_DbgAssert((unsigned)pt.x < (unsigned)size.p[1])
1654 Вызывает CV_DbgAssert(type() == traits::Type<_Tp>::value)
1655 Возвращает ((const _Tp*)(data + step.p[0] * pt.y))[pt.x]
```

<a id="sym-708882"></a>

## cv::Mat_::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1659 · function

```
_Tp & cv::Mat_::operator ()(const int * idx)
```

Границы Ctags · строки 1659–1662

```
1661 Возвращает Mat::at<_Tp>(idx)
```

<a id="sym-708883"></a>

## cv::Mat_::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1665 · function

```
const _Tp & cv::Mat_::operator ()(const int * idx) const
```

Границы Ctags · строки 1665–1668

```
1667 Возвращает Mat::at<_Tp>(idx)
```

<a id="sym-708884"></a>

## cv::Mat_::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1671 · function

```
_Tp & cv::Mat_::operator ()(const Vec<int,n> & idx)
```

Границы Ctags · строки 1671–1674

```
1673 Возвращает Mat::at<_Tp>(idx)
```

<a id="sym-708885"></a>

## cv::Mat_::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1677 · function

```
const _Tp & cv::Mat_::operator ()(const Vec<int,n> & idx) const
```

Границы Ctags · строки 1677–1680

```
1679 Возвращает Mat::at<_Tp>(idx)
```

<a id="sym-708886"></a>

## cv::Mat_::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1683 · function

```
_Tp & cv::Mat_::operator ()(int i0)
```

Границы Ctags · строки 1683–1686

```
1685 Возвращает this->at<_Tp>(i0)
```

<a id="sym-708887"></a>

## cv::Mat_::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1689 · function

```
const _Tp & cv::Mat_::operator ()(int i0) const
```

Границы Ctags · строки 1689–1692

```
1691 Возвращает this->at<_Tp>(i0)
```

<a id="sym-708888"></a>

## cv::Mat_::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1695 · function

```
_Tp & cv::Mat_::operator ()(int i0,int i1,int i2)
```

Границы Ctags · строки 1695–1698

```
1697 Возвращает this->at<_Tp>(i0, i1, i2)
```

<a id="sym-708889"></a>

## cv::Mat_::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1701 · function

```
const _Tp & cv::Mat_::operator ()(int i0,int i1,int i2) const
```

Границы Ctags · строки 1701–1704

```
1703 Возвращает this->at<_Tp>(i0, i1, i2)
```

<a id="sym-708890"></a>

## cv::Mat_::operator std::vector<_Tp>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1707 · function

```
cv::Mat_::operator std::vector<_Tp>() const
```

Границы Ctags · строки 1707–1712

```
1709 Объявляет — std::vector<_Tp> v;
1710 Вызывает copyTo(v)
1711 Возвращает v
```

<a id="sym-708891"></a>

## cv::Mat_::operator std::array<_Tp,_Nm>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1715 · function

```
cv::Mat_::operator std::array<_Tp,_Nm>() const
```

Границы Ctags · строки 1715–1720

```
1717 Объявляет — std::array<_Tp, _Nm> a;
1718 Вызывает copyTo(a)
1719 Возвращает a
```

<a id="sym-708892"></a>

## cv::Mat_::operator Vec<typename DataType<_Tp>::channel_type,n>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1723 · function

```
cv::Mat_::operator Vec<typename DataType<_Tp>::channel_type,n>() const
```

Границы Ctags с фрагментами · строки 1723–1733

```
1725 Вызывает CV_Assert(n % DataType<_Tp>::channels == 0)
1727 Ветка препроцессора — #if defined _MSC_VER
1728   Объявляет — const Mat* pMat = (const Mat*)this;
1729   Возвращает pMat->operator Vec<typename DataType<_Tp>::channel_type, n>()
1730   Ветка препроцессора — #else
1731     Возвращает this->Mat::operator Vec<typename DataType<_Tp>::channel_type, n>()
```

<a id="sym-708893"></a>

## cv::Mat_::operator Matx<typename DataType<_Tp>::channel_type,m,n>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1736 · function

```
cv::Mat_::operator Matx<typename DataType<_Tp>::channel_type,m,n>() const
```

Границы Ctags с фрагментами · строки 1736–1748

```
1738 Вызывает CV_Assert(n % DataType<_Tp>::channels == 0)
1740 Ветка препроцессора — #if defined _MSC_VER
1741   Объявляет — const Mat* pMat = (const Mat*)this;
1742   Объявляет — Matx<typename DataType<_Tp>::channel_type, m, n> res = pMat->operator Matx<typename DataType<_Tp>::channel_type, m, n>();
1743   Возвращает res
1744   Ветка препроцессора — #else
1745     Объявляет — Matx<typename DataType<_Tp>::channel_type, m, n> res = this->Mat::operator Matx<typename DataType<_Tp>::channel_type, m, n>();
1746     Возвращает res
```

<a id="sym-708894"></a>

## cv::Mat_::begin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1751 · function

```
MatConstIterator_<_Tp> cv::Mat_::begin() const
```

AST · строки 1751–1754

```
1753 Возвращает Mat::begin<_Tp>()
```

<a id="sym-708895"></a>

## cv::Mat_::rbegin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1757 · function

```
std::reverse_iterator<MatConstIterator_<_Tp>> cv::Mat_::rbegin() const
```

AST · строки 1757–1760

```
1759 Возвращает Mat::rbegin<_Tp>()
```

<a id="sym-708896"></a>

## cv::Mat_::end

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1763 · function

```
MatConstIterator_<_Tp> cv::Mat_::end() const
```

AST · строки 1763–1766

```
1765 Возвращает Mat::end<_Tp>()
```

<a id="sym-708897"></a>

## cv::Mat_::rend

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1769 · function

```
std::reverse_iterator<MatConstIterator_<_Tp>> cv::Mat_::rend() const
```

AST · строки 1769–1772

```
1771 Возвращает Mat::rend<_Tp>()
```

<a id="sym-708898"></a>

## cv::Mat_::begin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1775 · function

```
MatIterator_<_Tp> cv::Mat_::begin()
```

AST · строки 1775–1778

```
1777 Возвращает Mat::begin<_Tp>()
```

<a id="sym-708899"></a>

## cv::Mat_::rbegin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1781 · function

```
std::reverse_iterator<MatIterator_<_Tp>> cv::Mat_::rbegin()
```

AST · строки 1781–1784

```
1783 Возвращает Mat::rbegin<_Tp>()
```

<a id="sym-708900"></a>

## cv::Mat_::end

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1787 · function

```
MatIterator_<_Tp> cv::Mat_::end()
```

AST · строки 1787–1790

```
1789 Возвращает Mat::end<_Tp>()
```

<a id="sym-708901"></a>

## cv::Mat_::rend

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1793 · function

```
std::reverse_iterator<MatIterator_<_Tp>> cv::Mat_::rend()
```

AST · строки 1793–1796

```
1795 Возвращает Mat::rend<_Tp>()
```

<a id="sym-708902"></a>

## cv::Mat_::forEach

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1799 · function

```
void cv::Mat_::forEach(const Functor & operation)
```

AST · строки 1799–1801

```
1800 Вызывает Mat::forEach<_Tp, Functor>(operation)
```

<a id="sym-708903"></a>

## cv::Mat_::forEach

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1804 · function

```
void cv::Mat_::forEach(const Functor & operation) const
```

AST · строки 1804–1806

```
1805 Вызывает Mat::forEach<_Tp, Functor>(operation)
```

<a id="sym-708904"></a>

## cv::Mat_::Mat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1809 · function

```
cv::Mat_::Mat_(Mat_ && m)
```

AST · строки 1809–1812

```
1810 Инициализирует — : Mat(std::move(m))
1811 Пустое тело функции.
```

<a id="sym-708905"></a>

## cv::Mat_::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1815 · function

```
Mat_<_Tp> & cv::Mat_::operator =(Mat_ && m)
```

Границы Ctags · строки 1815–1819

```
1817 Вызывает Mat::operator = (std::move(m))
1818 Возвращает *this
```

<a id="sym-708906"></a>

## cv::Mat_::Mat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1822 · function

```
cv::Mat_::Mat_(Mat && m)
```

AST · строки 1822–1827

```
1823 Инициализирует — : Mat()
1825 Записывает в flags значение (flags & ~CV_MAT_TYPE_MASK) + traits::Type<_Tp>::value
1826 Записывает в *this значение std::move(m)
```

<a id="sym-708907"></a>

## cv::Mat_::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1830 · function

```
Mat_<_Tp> & cv::Mat_::operator =(Mat && m)
```

Границы Ctags · строки 1830–1850

```
1832 Если (m.empty())
1834   Вызывает release()
1835   Возвращает *this
1837 Если ( traits::Type<_Tp>::value == m.type() )
1839   Вызывает Mat::operator = ((Mat&&)m)
1840   Возвращает *this
1842 Если ( traits::Depth<_Tp>::value == m.depth() )
1844   Вызывает Mat::operator = ((Mat&&)m.reshape(DataType<_Tp>::channels, m.dims, 0))
1845   Возвращает *this
1847 Вызывает CV_DbgAssert(DataType<_Tp>::channels == m.channels())
1848 Вызывает m.convertTo(*this, type())
1849 Возвращает *this
```

<a id="sym-708908"></a>

## cv::Mat_::Mat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1853 · function

```
cv::Mat_::Mat_(MatExpr && e)
```

AST · строки 1853–1858

```
1854 Инициализирует — : Mat()
1856 Записывает в flags значение (flags & ~CV_MAT_TYPE_MASK) + traits::Type<_Tp>::value
1857 Записывает в *this значение Mat(e)
```

<a id="sym-708909"></a>

## cv::SparseMat::clone

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1864 · function

```
SparseMat cv::SparseMat::clone() const
```

AST · строки 1864–1869

```
1866 Объявляет — SparseMat temp;
1867 Вызывает this->copyTo(temp)
1868 Возвращает temp
```

<a id="sym-708910"></a>

## cv::SparseMat::elemSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1872 · function

```
size_t cv::SparseMat::elemSize() const
```

Возвращает результат CV_ELEM_SIZE с аргументами flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1872–1875

```
1874 Возвращает CV_ELEM_SIZE(flags)
```

<a id="sym-708911"></a>

## cv::SparseMat::elemSize1

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1878 · function

```
size_t cv::SparseMat::elemSize1() const
```

Возвращает результат CV_ELEM_SIZE1 с аргументами flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1878–1881

```
1880 Возвращает CV_ELEM_SIZE1(flags)
```

<a id="sym-708912"></a>

## cv::SparseMat::type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1884 · function

```
int cv::SparseMat::type() const
```

Возвращает результат CV_MAT_TYPE с аргументами flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1884–1887

```
1886 Возвращает CV_MAT_TYPE(flags)
```

<a id="sym-708913"></a>

## cv::SparseMat::depth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1890 · function

```
int cv::SparseMat::depth() const
```

Возвращает результат CV_MAT_DEPTH с аргументами flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1890–1893

```
1892 Возвращает CV_MAT_DEPTH(flags)
```

<a id="sym-708914"></a>

## cv::SparseMat::channels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1896 · function

```
int cv::SparseMat::channels() const
```

Возвращает результат CV_MAT_CN с аргументами flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1896–1899

```
1898 Возвращает CV_MAT_CN(flags)
```

<a id="sym-708915"></a>

## cv::SparseMat::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1902 · function

```
const int * cv::SparseMat::size() const
```

Выбирает возвращаемое выражение по условию hdr. При истинном условии вычисляется hdr->size, при ложном — 0.

AST · строки 1902–1905

```
1904 Возвращает hdr ? hdr->size : 0
```

<a id="sym-708916"></a>

## cv::SparseMat::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1908 · function

```
int cv::SparseMat::size(int i) const
```

AST · строки 1908–1916

```
1910 Если ( hdr )
1912   Вызывает CV_DbgAssert((unsigned)i < (unsigned)hdr->dims)
1913   Возвращает hdr->size[i]
1915 Возвращает 0
```

<a id="sym-708917"></a>

## cv::SparseMat::dims

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1919 · function

```
int cv::SparseMat::dims() const
```

Выбирает возвращаемое выражение по условию hdr. При истинном условии вычисляется hdr->dims, при ложном — 0.

AST · строки 1919–1922

```
1921 Возвращает hdr ? hdr->dims : 0
```

<a id="sym-708918"></a>

## cv::SparseMat::nzcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1925 · function

```
size_t cv::SparseMat::nzcount() const
```

Выбирает возвращаемое выражение по условию hdr. При истинном условии вычисляется hdr->nodeCount, при ложном — 0.

AST · строки 1925–1928

```
1927 Возвращает hdr ? hdr->nodeCount : 0
```

<a id="sym-708919"></a>

## cv::SparseMat::ref

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1931 · function

```
_Tp & cv::SparseMat::ref(int i0,size_t * hashval)
```

Границы Ctags · строки 1931–1934

```
1933 Возвращает *(_Tp*)((SparseMat*)this)->ptr(i0, true, hashval)
```

<a id="sym-708920"></a>

## cv::SparseMat::ref

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1937 · function

```
_Tp & cv::SparseMat::ref(int i0,int i1,size_t * hashval)
```

Границы Ctags · строки 1937–1940

```
1939 Возвращает *(_Tp*)((SparseMat*)this)->ptr(i0, i1, true, hashval)
```

<a id="sym-708921"></a>

## cv::SparseMat::ref

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1943 · function

```
_Tp & cv::SparseMat::ref(int i0,int i1,int i2,size_t * hashval)
```

Границы Ctags · строки 1943–1946

```
1945 Возвращает *(_Tp*)((SparseMat*)this)->ptr(i0, i1, i2, true, hashval)
```

<a id="sym-708922"></a>

## cv::SparseMat::ref

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1949 · function

```
_Tp & cv::SparseMat::ref(const int * idx,size_t * hashval)
```

Границы Ctags · строки 1949–1952

```
1951 Возвращает *(_Tp*)((SparseMat*)this)->ptr(idx, true, hashval)
```

<a id="sym-708923"></a>

## cv::SparseMat::value

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1955 · function

```
_Tp cv::SparseMat::value(int i0,size_t * hashval) const
```

AST · строки 1955–1959

```
1957 Объявляет — const _Tp* p = (const _Tp*)((SparseMat*)this)->ptr(i0, false, hashval);
1958 Возвращает p ? *p : _Tp()
```

<a id="sym-708924"></a>

## cv::SparseMat::value

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1962 · function

```
_Tp cv::SparseMat::value(int i0,int i1,size_t * hashval) const
```

AST · строки 1962–1966

```
1964 Объявляет — const _Tp* p = (const _Tp*)((SparseMat*)this)->ptr(i0, i1, false, hashval);
1965 Возвращает p ? *p : _Tp()
```

<a id="sym-708925"></a>

## cv::SparseMat::value

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1969 · function

```
_Tp cv::SparseMat::value(int i0,int i1,int i2,size_t * hashval) const
```

AST · строки 1969–1973

```
1971 Объявляет — const _Tp* p = (const _Tp*)((SparseMat*)this)->ptr(i0, i1, i2, false, hashval);
1972 Возвращает p ? *p : _Tp()
```

<a id="sym-708926"></a>

## cv::SparseMat::value

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1976 · function

```
_Tp cv::SparseMat::value(const int * idx,size_t * hashval) const
```

AST · строки 1976–1980

```
1978 Объявляет — const _Tp* p = (const _Tp*)((SparseMat*)this)->ptr(idx, false, hashval);
1979 Возвращает p ? *p : _Tp()
```

<a id="sym-708927"></a>

## cv::SparseMat::find

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1983 · function

```
const _Tp * cv::SparseMat::find(int i0,size_t * hashval) const
```

AST · строки 1983–1986

```
1985 Возвращает (const _Tp*)((SparseMat*)this)->ptr(i0, false, hashval)
```

<a id="sym-708928"></a>

## cv::SparseMat::find

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1989 · function

```
const _Tp * cv::SparseMat::find(int i0,int i1,size_t * hashval) const
```

AST · строки 1989–1992

```
1991 Возвращает (const _Tp*)((SparseMat*)this)->ptr(i0, i1, false, hashval)
```

<a id="sym-708929"></a>

## cv::SparseMat::find

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 1995 · function

```
const _Tp * cv::SparseMat::find(int i0,int i1,int i2,size_t * hashval) const
```

AST · строки 1995–1998

```
1997 Возвращает (const _Tp*)((SparseMat*)this)->ptr(i0, i1, i2, false, hashval)
```

<a id="sym-708930"></a>

## cv::SparseMat::find

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2001 · function

```
const _Tp * cv::SparseMat::find(const int * idx,size_t * hashval) const
```

AST · строки 2001–2004

```
2003 Возвращает (const _Tp*)((SparseMat*)this)->ptr(idx, false, hashval)
```

<a id="sym-708931"></a>

## cv::SparseMat::value

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2007 · function

```
_Tp & cv::SparseMat::value(Node * n)
```

Границы Ctags · строки 2007–2010

```
2009 Возвращает *(_Tp*)((uchar*)n + hdr->valueOffset)
```

<a id="sym-708932"></a>

## cv::SparseMat::value

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2013 · function

```
const _Tp & cv::SparseMat::value(const Node * n) const
```

Границы Ctags · строки 2013–2016

```
2015 Возвращает *(const _Tp*)((const uchar*)n + hdr->valueOffset)
```

<a id="sym-708933"></a>

## cv::SparseMat::node

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2019 · function

```
SparseMat::Node * cv::SparseMat::node(size_t nidx)
```

AST · строки 2019–2022

```
2021 Возвращает (Node*)(void*)&hdr->pool[nidx]
```

<a id="sym-708934"></a>

## cv::SparseMat::node

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2025 · function

```
const SparseMat::Node * cv::SparseMat::node(size_t nidx) const
```

AST · строки 2025–2028

```
2027 Возвращает (const Node*)(const void*)&hdr->pool[nidx]
```

<a id="sym-708935"></a>

## cv::SparseMat::begin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2031 · function

```
SparseMatIterator cv::SparseMat::begin()
```

Возвращает результат SparseMatIterator с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2031–2034

```
2033 Возвращает SparseMatIterator(this)
```

<a id="sym-708936"></a>

## cv::SparseMat::begin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2037 · function

```
SparseMatConstIterator cv::SparseMat::begin() const
```

Возвращает результат SparseMatConstIterator с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2037–2040

```
2039 Возвращает SparseMatConstIterator(this)
```

<a id="sym-708937"></a>

## cv::SparseMat::end

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2043 · function

```
SparseMatIterator cv::SparseMat::end()
```

AST · строки 2043–2048

```
2045 Объявляет — SparseMatIterator it(this);
2046 Вызывает it.seekEnd()
2047 Возвращает it
```

<a id="sym-708938"></a>

## cv::SparseMat::end

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2051 · function

```
SparseMatConstIterator cv::SparseMat::end() const
```

AST · строки 2051–2056

```
2053 Объявляет — SparseMatConstIterator it(this);
2054 Вызывает it.seekEnd()
2055 Возвращает it
```

<a id="sym-708939"></a>

## cv::SparseMat::begin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2059 · function

```
SparseMatIterator_<_Tp> cv::SparseMat::begin()
```

AST · строки 2059–2062

```
2061 Возвращает SparseMatIterator_<_Tp>(this)
```

<a id="sym-708940"></a>

## cv::SparseMat::begin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2065 · function

```
SparseMatConstIterator_<_Tp> cv::SparseMat::begin() const
```

AST · строки 2065–2068

```
2067 Возвращает SparseMatConstIterator_<_Tp>(this)
```

<a id="sym-708941"></a>

## cv::SparseMat::end

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2071 · function

```
SparseMatIterator_<_Tp> cv::SparseMat::end()
```

AST · строки 2071–2076

```
2073 Объявляет — SparseMatIterator_<_Tp> it(this);
2074 Вызывает it.seekEnd()
2075 Возвращает it
```

<a id="sym-708942"></a>

## cv::SparseMat::end

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2079 · function

```
SparseMatConstIterator_<_Tp> cv::SparseMat::end() const
```

AST · строки 2079–2084

```
2081 Объявляет — SparseMatConstIterator_<_Tp> it(this);
2082 Вызывает it.seekEnd()
2083 Возвращает it
```

<a id="sym-708943"></a>

## cv::SparseMat_::SparseMat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2091 · function

```
cv::SparseMat_::SparseMat_()
```

AST · строки 2091–2094

```
2093 Записывает в flags значение MAGIC_VAL + traits::Type<_Tp>::value
```

<a id="sym-708944"></a>

## cv::SparseMat_::SparseMat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2097 · function

```
cv::SparseMat_::SparseMat_(int _dims,const int * _sizes)
```

AST · строки 2097–2099

```
2098 Инициализирует — : SparseMat(_dims, _sizes, traits::Type<_Tp>::value)
2099 Пустое тело функции.
```

<a id="sym-708945"></a>

## cv::SparseMat_::SparseMat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2102 · function

```
cv::SparseMat_::SparseMat_(const SparseMat & m)
```

AST · строки 2102–2108

```
2104 Если ( m.type() == traits::Type<_Tp>::value )
2105   Записывает в *this значение (const SparseMat_<_Tp>&)m
2106 Иначе
2107   Вызывает m.convertTo(*this, traits::Type<_Tp>::value)
```

<a id="sym-708946"></a>

## cv::SparseMat_::SparseMat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2111 · function

```
cv::SparseMat_::SparseMat_(const SparseMat_<_Tp> & m)
```

AST · строки 2111–2117

```
2113 Записывает в this->flags значение m.flags
2114 Записывает в this->hdr значение m.hdr
2115 Если ( this->hdr )
2116   Вызывает CV_XADD(&this->hdr->refcount, 1)
```

<a id="sym-708947"></a>

## cv::SparseMat_::SparseMat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2120 · function

```
cv::SparseMat_::SparseMat_(const Mat & m)
```

AST · строки 2120–2124

```
2122 Объявляет — SparseMat sm(m);
2123 Записывает в *this значение sm
```

<a id="sym-708948"></a>

## cv::SparseMat_::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2127 · function

```
SparseMat_<_Tp> & cv::SparseMat_::operator =(const SparseMat_<_Tp> & m)
```

Границы Ctags · строки 2127–2137

```
2129 Если ( this != &m )
2131   Если ( m.hdr )
2131     Вызывает CV_XADD(&m.hdr->refcount, 1)
2132   Вызывает release()
2133   Записывает в flags значение m.flags
2134   Записывает в hdr значение m.hdr
2136 Возвращает *this
```

<a id="sym-708949"></a>

## cv::SparseMat_::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2140 · function

```
SparseMat_<_Tp> & cv::SparseMat_::operator =(const SparseMat & m)
```

Границы Ctags · строки 2140–2146

```
2142 Если ( m.type() == traits::Type<_Tp>::value )
2143   Возвращает (*this = (const SparseMat_<_Tp>&)m)
2144 Вызывает m.convertTo(*this, traits::Type<_Tp>::value)
2145 Возвращает *this
```

<a id="sym-708950"></a>

## cv::SparseMat_::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2149 · function

```
SparseMat_<_Tp> & cv::SparseMat_::operator =(const Mat & m)
```

Границы Ctags · строки 2149–2152

```
2151 Возвращает (*this = SparseMat(m))
```

<a id="sym-708951"></a>

## cv::SparseMat_::clone

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2155 · function

```
SparseMat_<_Tp> cv::SparseMat_::clone() const
```

AST · строки 2155–2160

```
2157 Объявляет — SparseMat_<_Tp> m;
2158 Вызывает this->copyTo(m)
2159 Возвращает m
```

<a id="sym-708952"></a>

## cv::SparseMat_::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2163 · function

```
void cv::SparseMat_::create(int _dims,const int * _sizes)
```

Передаёт управление SparseMat::create с аргументами _dims, _sizes, traits::Type<_Tp>::value. Сам вызов записан как отдельная инструкция.

AST · строки 2163–2166

```
2165 Вызывает SparseMat::create(_dims, _sizes, traits::Type<_Tp>::value)
```

<a id="sym-708953"></a>

## cv::SparseMat_::type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2169 · function

```
int cv::SparseMat_::type() const
```

AST · строки 2169–2172

```
2171 Возвращает traits::Type<_Tp>::value
```

<a id="sym-708954"></a>

## cv::SparseMat_::depth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2175 · function

```
int cv::SparseMat_::depth() const
```

AST · строки 2175–2178

```
2177 Возвращает traits::Depth<_Tp>::value
```

<a id="sym-708955"></a>

## cv::SparseMat_::channels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2181 · function

```
int cv::SparseMat_::channels() const
```

AST · строки 2181–2184

```
2183 Возвращает DataType<_Tp>::channels
```

<a id="sym-708956"></a>

## cv::SparseMat_::ref

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2187 · function

```
_Tp & cv::SparseMat_::ref(int i0,size_t * hashval)
```

Границы Ctags · строки 2187–2190

```
2189 Возвращает SparseMat::ref<_Tp>(i0, hashval)
```

<a id="sym-708957"></a>

## cv::SparseMat_::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2193 · function

```
_Tp cv::SparseMat_::operator ()(int i0,size_t * hashval) const
```

AST · строки 2193–2196

```
2195 Возвращает SparseMat::value<_Tp>(i0, hashval)
```

<a id="sym-708958"></a>

## cv::SparseMat_::ref

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2199 · function

```
_Tp & cv::SparseMat_::ref(int i0,int i1,size_t * hashval)
```

Границы Ctags · строки 2199–2202

```
2201 Возвращает SparseMat::ref<_Tp>(i0, i1, hashval)
```

<a id="sym-708959"></a>

## cv::SparseMat_::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2205 · function

```
_Tp cv::SparseMat_::operator ()(int i0,int i1,size_t * hashval) const
```

AST · строки 2205–2208

```
2207 Возвращает SparseMat::value<_Tp>(i0, i1, hashval)
```

<a id="sym-708960"></a>

## cv::SparseMat_::ref

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2211 · function

```
_Tp & cv::SparseMat_::ref(int i0,int i1,int i2,size_t * hashval)
```

Границы Ctags · строки 2211–2214

```
2213 Возвращает SparseMat::ref<_Tp>(i0, i1, i2, hashval)
```

<a id="sym-708961"></a>

## cv::SparseMat_::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2217 · function

```
_Tp cv::SparseMat_::operator ()(int i0,int i1,int i2,size_t * hashval) const
```

AST · строки 2217–2220

```
2219 Возвращает SparseMat::value<_Tp>(i0, i1, i2, hashval)
```

<a id="sym-708962"></a>

## cv::SparseMat_::ref

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2223 · function

```
_Tp & cv::SparseMat_::ref(const int * idx,size_t * hashval)
```

Границы Ctags · строки 2223–2226

```
2225 Возвращает SparseMat::ref<_Tp>(idx, hashval)
```

<a id="sym-708963"></a>

## cv::SparseMat_::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2229 · function

```
_Tp cv::SparseMat_::operator ()(const int * idx,size_t * hashval) const
```

AST · строки 2229–2232

```
2231 Возвращает SparseMat::value<_Tp>(idx, hashval)
```

<a id="sym-708964"></a>

## cv::SparseMat_::begin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2235 · function

```
SparseMatIterator_<_Tp> cv::SparseMat_::begin()
```

AST · строки 2235–2238

```
2237 Возвращает SparseMatIterator_<_Tp>(this)
```

<a id="sym-708965"></a>

## cv::SparseMat_::begin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2241 · function

```
SparseMatConstIterator_<_Tp> cv::SparseMat_::begin() const
```

AST · строки 2241–2244

```
2243 Возвращает SparseMatConstIterator_<_Tp>(this)
```

<a id="sym-708966"></a>

## cv::SparseMat_::end

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2247 · function

```
SparseMatIterator_<_Tp> cv::SparseMat_::end()
```

AST · строки 2247–2252

```
2249 Объявляет — SparseMatIterator_<_Tp> it(this);
2250 Вызывает it.seekEnd()
2251 Возвращает it
```

<a id="sym-708967"></a>

## cv::SparseMat_::end

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2255 · function

```
SparseMatConstIterator_<_Tp> cv::SparseMat_::end() const
```

AST · строки 2255–2260

```
2257 Объявляет — SparseMatConstIterator_<_Tp> it(this);
2258 Вызывает it.seekEnd()
2259 Возвращает it
```

<a id="sym-708968"></a>

## cv::MatConstIterator::MatConstIterator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2267 · function

```
cv::MatConstIterator::MatConstIterator()
```

AST · строки 2267–2269

```
2268 Инициализирует — : m(0), elemSize(0), ptr(0), sliceStart(0), sliceEnd(0)
2269 Пустое тело функции.
```

<a id="sym-708969"></a>

## cv::MatConstIterator::MatConstIterator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2272 · function

```
cv::MatConstIterator::MatConstIterator(const Mat * _m)
```

AST · строки 2272–2282

```
2273 Инициализирует — : m(_m), elemSize(_m->elemSize()), ptr(0), sliceStart(0), sliceEnd(0)
2275 Если ( m && m->isContinuous() )
2277   Вызывает CV_Assert(!m->empty())
2278   Записывает в sliceStart значение m->ptr()
2279   Записывает в sliceEnd значение sliceStart + m->total()*elemSize
2281 Вызывает seek((const int*)0)
```

<a id="sym-708970"></a>

## cv::MatConstIterator::MatConstIterator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2285 · function

```
cv::MatConstIterator::MatConstIterator(const Mat * _m,int _row,int _col)
```

AST · строки 2285–2297

```
2286 Инициализирует — : m(_m), elemSize(_m->elemSize()), ptr(0), sliceStart(0), sliceEnd(0)
2288 Вызывает CV_Assert(m && m->dims <= 2)
2289 Если ( m->isContinuous() )
2291   Вызывает CV_Assert(!m->empty())
2292   Записывает в sliceStart значение m->ptr()
2293   Записывает в sliceEnd значение sliceStart + m->total()*elemSize
2295 Объявляет — int idx[] = {_row, _col};
2296 Вызывает seek(idx)
```

<a id="sym-708971"></a>

## cv::MatConstIterator::MatConstIterator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2300 · function

```
cv::MatConstIterator::MatConstIterator(const Mat * _m,Point _pt)
```

AST · строки 2300–2312

```
2301 Инициализирует — : m(_m), elemSize(_m->elemSize()), ptr(0), sliceStart(0), sliceEnd(0)
2303 Вызывает CV_Assert(m && m->dims <= 2)
2304 Если ( m->isContinuous() )
2306   Вызывает CV_Assert(!m->empty())
2307   Записывает в sliceStart значение m->ptr()
2308   Записывает в sliceEnd значение sliceStart + m->total()*elemSize
2310 Объявляет — int idx[] = {_pt.y, _pt.x};
2311 Вызывает seek(idx)
```

<a id="sym-708972"></a>

## cv::MatConstIterator::MatConstIterator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2315 · function

```
cv::MatConstIterator::MatConstIterator(const MatConstIterator & it)
```

AST · строки 2315–2317

```
2316 Инициализирует — : m(it.m), elemSize(it.elemSize), ptr(it.ptr), sliceStart(it.sliceStart), sliceEnd(it.sliceEnd)
2317 Пустое тело функции.
```

<a id="sym-708973"></a>

## cv::MatConstIterator::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2320 · function

```
MatConstIterator & cv::MatConstIterator::operator =(const MatConstIterator & it)
```

Границы Ctags · строки 2320–2325

```
2322 Записывает в m значение it.m
2322 Записывает в elemSize значение it.elemSize
2322 Записывает в ptr значение it.ptr
2323 Записывает в sliceStart значение it.sliceStart
2323 Записывает в sliceEnd значение it.sliceEnd
2324 Возвращает *this
```

<a id="sym-708974"></a>

## cv::MatConstIterator::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2328 · function

```
const uchar * cv::MatConstIterator::operator *() const
```

AST · строки 2328–2331

```
2330 Возвращает ptr
```

<a id="sym-708975"></a>

## cv::MatConstIterator::operator +=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2333 · function

```
MatConstIterator & cv::MatConstIterator::operator +=(ptrdiff_t ofs)
```

Границы Ctags · строки 2333–2345

```
2335 Если ( !m || ofs == 0 )
2336   Возвращает *this
2337 Объявляет — ptrdiff_t ofsb = ofs*elemSize;
2338 Обновляет ptr операцией += с ofsb
2339 Если ( ptr < sliceStart || sliceEnd <= ptr )
2341   Обновляет ptr операцией -= с ofsb
2342   Вызывает seek(ofs, true)
2344 Возвращает *this
```

<a id="sym-708976"></a>

## cv::MatConstIterator::operator -=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2348 · function

```
MatConstIterator & cv::MatConstIterator::operator -=(ptrdiff_t ofs)
```

Границы Ctags · строки 2348–2351

```
2350 Возвращает (*this += -ofs)
```

<a id="sym-708977"></a>

## cv::MatConstIterator::operator --

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2354 · function

```
MatConstIterator & cv::MatConstIterator::operator --()
```

Границы Ctags · строки 2354–2362

```
2356 Если ( m && (ptr -= elemSize) < sliceStart )
2358   Обновляет ptr операцией += с elemSize
2359   Вызывает seek(-1, true)
2361 Возвращает *this
```

<a id="sym-708978"></a>

## cv::MatConstIterator::operator --

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2365 · function

```
MatConstIterator cv::MatConstIterator::operator --(int)
```

AST · строки 2365–2370

```
2367 Объявляет — MatConstIterator b = *this;
2368 Обновляет *this операцией += с -1
2369 Возвращает b
```

<a id="sym-708979"></a>

## cv::MatConstIterator::operator ++

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2373 · function

```
MatConstIterator & cv::MatConstIterator::operator ++()
```

Границы Ctags · строки 2373–2381

```
2375 Если ( m && (ptr += elemSize) >= sliceEnd )
2377   Обновляет ptr операцией -= с elemSize
2378   Вызывает seek(1, true)
2380 Возвращает *this
```

<a id="sym-708980"></a>

## cv::MatConstIterator::operator ++

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2383 · function

```
MatConstIterator cv::MatConstIterator::operator ++(int)
```

AST · строки 2383–2388

```
2385 Объявляет — MatConstIterator b = *this;
2386 Обновляет *this операцией += с 1
2387 Возвращает b
```

<a id="sym-708981"></a>

## cv::operator ==

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2392 · function

```
bool cv::operator ==(const MatConstIterator & a,const MatConstIterator & b)
```

AST · строки 2392–2395

```
2394 Возвращает a.m == b.m && a.ptr == b.ptr
```

<a id="sym-708982"></a>

## cv::operator !=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2398 · function

```
bool cv::operator !=(const MatConstIterator & a,const MatConstIterator & b)
```

AST · строки 2398–2401

```
2400 Возвращает !(a == b)
```

<a id="sym-708983"></a>

## cv::operator <

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2404 · function

```
bool cv::operator <(const MatConstIterator & a,const MatConstIterator & b)
```

Результат определяет оператор < для левого операнда a.ptr и правого операнда b.ptr.

AST · строки 2404–2407

```
2406 Возвращает a.ptr < b.ptr
```

<a id="sym-708984"></a>

## cv::operator >

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2410 · function

```
bool cv::operator >(const MatConstIterator & a,const MatConstIterator & b)
```

Результат определяет оператор > для левого операнда a.ptr и правого операнда b.ptr.

AST · строки 2410–2413

```
2412 Возвращает a.ptr > b.ptr
```

<a id="sym-708985"></a>

## cv::operator <=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2416 · function

```
bool cv::operator <=(const MatConstIterator & a,const MatConstIterator & b)
```

Результат определяет оператор <= для левого операнда a.ptr и правого операнда b.ptr.

AST · строки 2416–2419

```
2418 Возвращает a.ptr <= b.ptr
```

<a id="sym-708986"></a>

## cv::operator >=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2422 · function

```
bool cv::operator >=(const MatConstIterator & a,const MatConstIterator & b)
```

Результат определяет оператор >= для левого операнда a.ptr и правого операнда b.ptr.

AST · строки 2422–2425

```
2424 Возвращает a.ptr >= b.ptr
```

<a id="sym-708987"></a>

## cv::operator -

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2428 · function

```
ptrdiff_t cv::operator -(const MatConstIterator & b,const MatConstIterator & a)
```

AST · строки 2428–2436

```
2430 Если ( a.m != b.m )
2431   Возвращает ((size_t)(-1) >> 1)
2432 Если ( a.sliceEnd == b.sliceEnd )
2433   Возвращает (b.ptr - a.ptr)/static_cast<ptrdiff_t>(b.elemSize)
2435 Возвращает b.lpos() - a.lpos()
```

<a id="sym-708988"></a>

## cv::operator +

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2439 · function

```
MatConstIterator cv::operator +(const MatConstIterator & a,ptrdiff_t ofs)
```

AST · строки 2439–2443

```
2441 Объявляет — MatConstIterator b = a;
2442 Возвращает b += ofs
```

<a id="sym-708989"></a>

## cv::operator +

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2446 · function

```
MatConstIterator cv::operator +(ptrdiff_t ofs,const MatConstIterator & a)
```

AST · строки 2446–2450

```
2448 Объявляет — MatConstIterator b = a;
2449 Возвращает b += ofs
```

<a id="sym-708990"></a>

## cv::operator -

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2453 · function

```
MatConstIterator cv::operator -(const MatConstIterator & a,ptrdiff_t ofs)
```

AST · строки 2453–2457

```
2455 Объявляет — MatConstIterator b = a;
2456 Возвращает b += -ofs
```

<a id="sym-708991"></a>

## cv::MatConstIterator::operator []

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2461 · function

```
const uchar * cv::MatConstIterator::operator [](ptrdiff_t i) const
```

AST · строки 2461–2464

```
2463 Возвращает *(*this + i)
```

<a id="sym-708992"></a>

## cv::MatConstIterator_::MatConstIterator_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2471 · function

```
cv::MatConstIterator_::MatConstIterator_()
```

AST · строки 2471–2472

```
2472 Пустое тело функции.
```

<a id="sym-708993"></a>

## cv::MatConstIterator_::MatConstIterator_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2475 · function

```
cv::MatConstIterator_::MatConstIterator_(const Mat_<_Tp> * _m)
```

AST · строки 2475–2477

```
2476 Инициализирует — : MatConstIterator(_m)
2477 Пустое тело функции.
```

<a id="sym-708994"></a>

## cv::MatConstIterator_::MatConstIterator_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2480 · function

```
cv::MatConstIterator_::MatConstIterator_(const Mat_<_Tp> * _m,int _row,int _col)
```

AST · строки 2480–2482

```
2481 Инициализирует — : MatConstIterator(_m, _row, _col)
2482 Пустое тело функции.
```

<a id="sym-708995"></a>

## cv::MatConstIterator_::MatConstIterator_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2485 · function

```
cv::MatConstIterator_::MatConstIterator_(const Mat_<_Tp> * _m,Point _pt)
```

AST · строки 2485–2487

```
2486 Инициализирует — : MatConstIterator(_m, _pt)
2487 Пустое тело функции.
```

<a id="sym-708996"></a>

## cv::MatConstIterator_::MatConstIterator_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2490 · function

```
cv::MatConstIterator_::MatConstIterator_(const MatConstIterator_ & it)
```

AST · строки 2490–2492

```
2491 Инициализирует — : MatConstIterator(it)
2492 Пустое тело функции.
```

<a id="sym-708997"></a>

## cv::MatConstIterator_::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2495 · function

```
MatConstIterator_<_Tp> & cv::MatConstIterator_::operator =(const MatConstIterator_ & it)
```

Границы Ctags · строки 2495–2499

```
2497 Вызывает MatConstIterator::operator = (it)
2498 Возвращает *this
```

<a id="sym-708998"></a>

## cv::MatConstIterator_::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2502 · function

```
const _Tp & cv::MatConstIterator_::operator *() const
```

Границы Ctags · строки 2502–2505

```
2504 Возвращает *(_Tp*)(this->ptr)
```

<a id="sym-708999"></a>

## cv::MatConstIterator_::operator +=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2508 · function

```
MatConstIterator_<_Tp> & cv::MatConstIterator_::operator +=(ptrdiff_t ofs)
```

Границы Ctags · строки 2508–2512

```
2510 Вызывает MatConstIterator::operator += (ofs)
2511 Возвращает *this
```

<a id="sym-709000"></a>

## cv::MatConstIterator_::operator -=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2515 · function

```
MatConstIterator_<_Tp> & cv::MatConstIterator_::operator -=(ptrdiff_t ofs)
```

Границы Ctags · строки 2515–2518

```
2517 Возвращает (*this += -ofs)
```

