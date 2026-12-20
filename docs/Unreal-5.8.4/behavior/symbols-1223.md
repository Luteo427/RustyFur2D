# Записи 1222001–1223000

[По модулям](README.md) · [Предыдущий том](symbols-1222.md) · [Следующий том](symbols-1224.md)

<a id="sym-1222001"></a>

## FMath::LineBoxIntersection2D

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1932 · prototype

```
bool FMath::LineBoxIntersection2D(const UE::Math::TBox2<FReal> & Box,const UE::Math::TVector2<FReal> & Start,const UE::Math::TVector2<FReal> & End)
```

[Разбор связанной реализации](symbols-1219.md#sym-1218630)

Комментарий исходника

```
Determines whether a line intersects a 2D box.
```

<a id="sym-1222002"></a>

## FMath::LineExtentBoxIntersection

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1935 · prototype

```
bool FMath::LineExtentBoxIntersection(const FBox & inBox,const FVector & Start,const FVector & End,const FVector & Extent,FVector & HitLocation,FVector & HitNormal,float & HitTime)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197385)

Комментарий исходника

```
Swept-Box vs Box test
```

<a id="sym-1222003"></a>

## FMath::LineSphereIntersection

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1939 · prototype

```
bool FMath::LineSphereIntersection(const UE::Math::TVector<FReal> & Start,const UE::Math::TVector<FReal> & Dir,FReal Length,const UE::Math::TVector<FReal> & Origin,FReal Radius)
```

Комментарий исходника

```
Determines whether a line intersects a sphere.
```

<a id="sym-1222004"></a>

## FMath::SphereConeIntersection

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1945 · prototype

```
bool FMath::SphereConeIntersection(const FVector & SphereCenter,float SphereRadius,const FVector & ConeAxis,float ConeAngleSin,float ConeAngleCos)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197423)

Комментарий исходника

```
Assumes the cone tip is at 0,0,0 (means the SphereCenter is relative to the cone tip)
@return true: cone and sphere do intersect, false otherwise
```

<a id="sym-1222005"></a>

## FMath::ClosestPointOnLine

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1949 · prototype

```
UE::Math::TVector<T> FMath::ClosestPointOnLine(const UE::Math::TVector<T> & LineStart,const UE::Math::TVector<T> & LineEnd,const UE::Math::TVector<T> & Point)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197361)

Комментарий исходника

```
Find the point on the line segment from LineStart to LineEnd which is closest to Point
```

<a id="sym-1222006"></a>

## FMath::ClosestPointOnInfiniteLine

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1952 · prototype

```
FVector FMath::ClosestPointOnInfiniteLine(const FVector & LineStart,const FVector & LineEnd,const FVector & Point)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197362)

Комментарий исходника

```
Find the point on the infinite line between two points (LineStart, LineEnd) which is closest to Point
```

<a id="sym-1222007"></a>

## FMath::IntersectPlanes3

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1956 · prototype

```
bool FMath::IntersectPlanes3(UE::Math::TVector<FReal> & I,const UE::Math::TPlane<FReal> & P1,const UE::Math::TPlane<FReal> & P2,const UE::Math::TPlane<FReal> & P3)
```

Комментарий исходника

```
Compute intersection point of three planes. Return 1 if valid, 0 if infinite.
```

<a id="sym-1222008"></a>

## FMath::IntersectPlanes2

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1963 · prototype

```
bool FMath::IntersectPlanes2(UE::Math::TVector<FReal> & I,UE::Math::TVector<FReal> & D,const UE::Math::TPlane<FReal> & P1,const UE::Math::TPlane<FReal> & P2)
```

Комментарий исходника

```
Compute intersection point and direction of line joining two planes.
Return 1 if valid, 0 if infinite.
```

<a id="sym-1222009"></a>

## FMath::PointDistToLine

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1976 · prototype

```
float FMath::PointDistToLine(const FVector & Point,const FVector & Direction,const FVector & Origin,FVector & OutClosestPoint)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197405)

Комментарий исходника

```
Calculates the distance of a given Point in world space to a given line,
defined by the vector couple (Origin, Direction).

@param	Point				Point to check distance to line
@param	Direction			Vector indicating the direction of the line. Not required to be normalized.
@param	Origin				Point of reference used to calculate distance
@param	OutClosestPoint	optional point that represents the closest point projected onto Axis

@return	distance of Point from line defined by (Origin, Direction)
```

<a id="sym-1222010"></a>

## FMath::PointDistToLine

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1977 · prototype

```
float FMath::PointDistToLine(const FVector & Point,const FVector & Direction,const FVector & Origin)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197406)

<a id="sym-1222011"></a>

## FMath::ClosestPointOnSegment

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1991 · prototype

```
UE::Math::TVector<T> FMath::ClosestPointOnSegment(const UE::Math::TVector<T> & Point,const UE::Math::TVector<T> & StartPoint,const UE::Math::TVector<T> & EndPoint)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197407)

Комментарий исходника

```
Returns closest point on a segment to a given point.
The idea is to project point on line formed by segment.
Then we see if the closest point on the line is outside of segment or inside.

@param	Point			point for which we find the closest point on the segment
@param	StartPoint		StartPoint of segment
@param	EndPoint		EndPoint of segment

@return	point on the segment defined by (StartPoint, EndPoint) that is closest to Point.
```

<a id="sym-1222012"></a>

## FMath::ClosestPointOnSegment2D

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2006 · prototype

```
UE::Math::TVector2<T> FMath::ClosestPointOnSegment2D(const UE::Math::TVector2<T> & Point,const UE::Math::TVector2<T> & StartPoint,const UE::Math::TVector2<T> & EndPoint)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197408)

Комментарий исходника

```
FVector2D version of ClosestPointOnSegment.
Returns closest point on a segment to a given 2D point.
The idea is to project point on line formed by segment.
Then we see if the closest point on the line is outside of segment or inside.

@param	Point			point for which we find the closest point on the segment
@param	StartPoint		StartPoint of segment
@param	EndPoint		EndPoint of segment

@return	point on the segment defined by (StartPoint, EndPoint) that is closest to Point.
```

<a id="sym-1222013"></a>

## FMath::PointDistToSegment

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2017 · prototype

```
float FMath::PointDistToSegment(const FVector & Point,const FVector & StartPoint,const FVector & EndPoint)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197409)

Комментарий исходника

```
Returns distance from a point to the closest point on a segment.

@param	Point			point to check distance for
@param	StartPoint		StartPoint of segment
@param	EndPoint		EndPoint of segment

@return	closest distance from Point to segment defined by (StartPoint, EndPoint).
```

<a id="sym-1222014"></a>

## FMath::PointDistToSegmentSquared

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2028 · prototype

```
float FMath::PointDistToSegmentSquared(const FVector & Point,const FVector & StartPoint,const FVector & EndPoint)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197410)

Комментарий исходника

```
Returns square of the distance from a point to the closest point on a segment.

@param	Point			point to check distance for
@param	StartPoint		StartPoint of segment
@param	EndPoint		EndPoint of segment

@return	square of the closest distance from Point to segment defined by (StartPoint, EndPoint).
```

<a id="sym-1222015"></a>

## FMath::SegmentDistToSegment

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2040 · prototype

```
void FMath::SegmentDistToSegment(FVector A1,FVector B1,FVector A2,FVector B2,FVector & OutP1,FVector & OutP2)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197414)

Комментарий исходника

```
Find closest points between 2 segments.

If either segment may have a length of 0, use SegmentDistToSegmentSafe instance.

@param	(A1, B1)	defines the first segment.
@param	(A2, B2)	defines the second segment.
@param	OutP1		Closest point on segment 1 to segment 2.
@param	OutP2		Closest point on segment 2 to segment 1.
```

<a id="sym-1222016"></a>

## FMath::SegmentDistToSegmentSafe

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2054 · prototype

```
void FMath::SegmentDistToSegmentSafe(UE::Math::TVector<T> A1,UE::Math::TVector<T> B1,UE::Math::TVector<T> A2,UE::Math::TVector<T> B2,UE::Math::TVector<T> & OutP1,UE::Math::TVector<T> & OutP2)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197413)

Комментарий исходника

```
Find closest points between 2 segments.

This is the safe version, and will check both segments' lengths.
Use this if either (or both) of the segments lengths may be 0.

@param	(A1, B1)	defines the first segment.
@param	(A2, B2)	defines the second segment.
@param	OutP1		Closest point on segment 1 to segment 2.
@param	OutP2		Closest point on segment 2 to segment 1.
```

<a id="sym-1222017"></a>

## FMath::GetTForSegmentPlaneIntersect

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2063 · prototype

```
float FMath::GetTForSegmentPlaneIntersect(const FVector & StartPoint,const FVector & EndPoint,const FPlane & Plane)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197415)

Комментарий исходника

```
returns the time (t) of the intersection of the passed segment and a plane (could be <0 or >1)
@param StartPoint - start point of segment
@param EndPoint   - end point of segment
@param Plane		- plane to intersect with
@return time(T) of intersection
```

<a id="sym-1222018"></a>

## FMath::SegmentPlaneIntersection

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2074 · prototype

```
bool FMath::SegmentPlaneIntersection(const FVector & StartPoint,const FVector & EndPoint,const FPlane & Plane,FVector & out_IntersectionPoint)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197416)

Комментарий исходника

```
Returns true if there is an intersection between the segment specified by StartPoint and Endpoint, and
the plane on which polygon Plane lies. If there is an intersection, the point is placed in out_IntersectionPoint
@param StartPoint - start point of segment
@param EndPoint   - end point of segment
@param Plane		- plane to intersect with
@param out_IntersectionPoint - out var for the point on the segment that intersects the mesh (if any)
@return true if intersection occurred
```

<a id="sym-1222019"></a>

## FMath::SegmentTriangleIntersection

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2087 · prototype

```
bool FMath::SegmentTriangleIntersection(const FVector & StartPoint,const FVector & EndPoint,const FVector & A,const FVector & B,const FVector & C,FVector & OutIntersectPoint,FVector & OutTriangleNormal)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197417)

Комментарий исходника

```
Returns true if there is an intersection between the segment specified by StartPoint and Endpoint, and
the Triangle defined by A, B and C. If there is an intersection, the point is placed in out_IntersectionPoint
@param StartPoint - start point of segment
@param EndPoint   - end point of segment
@param A, B, C	- points defining the triangle 
@param OutIntersectPoint - out var for the point on the segment that intersects the triangle (if any)
@param OutTriangleNormal - out var for the triangle normal
@return true if intersection occurred
```

<a id="sym-1222020"></a>

## FMath::SegmentIntersection2D

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2099 · prototype

```
bool FMath::SegmentIntersection2D(const FVector & SegmentStartA,const FVector & SegmentEndA,const FVector & SegmentStartB,const FVector & SegmentEndB,FVector & out_IntersectionPoint)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197418)

Комментарий исходника

```
Returns true if there is an intersection between the segment specified by SegmentStartA and SegmentEndA, and
the segment specified by SegmentStartB and SegmentEndB, in 2D space. If there is an intersection, the point is placed in out_IntersectionPoint
@param SegmentStartA - start point of first segment
@param SegmentEndA   - end point of first segment
@param SegmentStartB - start point of second segment
@param SegmentEndB   - end point of second segment
@param out_IntersectionPoint - out var for the intersection point (if any)
@return true if intersection occurred
```

<a id="sym-1222021"></a>

## FMath::ClosestPointOnTriangleToPoint

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2112 · prototype

```
FVector FMath::ClosestPointOnTriangleToPoint(const FVector & Point,const FVector & A,const FVector & B,const FVector & C)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197424)

Комментарий исходника

```
Returns closest point on a triangle to a point.
The idea is to identify the halfplanes that the point is
in relative to each triangle segment "plane"

@param	Point			point to check distance for
@param	A,B,C			counter clockwise ordering of points defining a triangle

@return	Point on triangle ABC closest to given point
```

<a id="sym-1222022"></a>

## FMath::ClosestPointOnTetrahedronToPoint

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2124 · prototype

```
FVector FMath::ClosestPointOnTetrahedronToPoint(const FVector & Point,const FVector & A,const FVector & B,const FVector & C,const FVector & D)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197430)

Комментарий исходника

```
Returns closest point on a tetrahedron to a point.
The idea is to identify the halfplanes that the point is
in relative to each face of the tetrahedron

@param	Point			point to check distance for
@param	A,B,C,D			four points defining a tetrahedron

@return	Point on tetrahedron ABCD closest to given point
```

<a id="sym-1222023"></a>

## FMath::SphereDistToLine

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2135 · prototype

```
void FMath::SphereDistToLine(FVector SphereOrigin,float SphereRadius,FVector LineOrigin,FVector LineDir,FVector & OutClosestPoint)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197431)

Комментарий исходника

```
Find closest point on a Sphere to a Line.
When line intersects		Sphere, then closest point to LineOrigin is returned.
@param SphereOrigin		Origin of Sphere
@param SphereRadius		Radius of Sphere
@param LineOrigin		Origin of line
@param LineDir			Direction of line. Needs to be normalized!!
@param OutClosestPoint	Closest point on sphere to given line.
```

<a id="sym-1222024"></a>

## FMath::GetDistanceWithinConeSegment

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2149 · prototype

```
bool FMath::GetDistanceWithinConeSegment(FVector Point,FVector ConeStartPoint,FVector ConeLine,float RadiusAtStart,float RadiusAtEnd,float & PercentageOut)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197432)

Комментарий исходника

```
Calculates whether a Point is within a cone segment, and also what percentage within the cone (100% is along the center line, whereas 0% is along the edge)

@param Point - The Point in question
@param ConeStartPoint - the beginning of the cone (with the smallest radius)
@param ConeLine - the line out from the start point that ends at the largest radius point of the cone
@param RadiusAtStart - the radius at the ConeStartPoint (0 for a 'proper' cone)
@param RadiusAtEnd - the largest radius of the cone
@param PercentageOut - output variable the holds how much within the cone the point is (1 = on center line, 0 = on exact edge or outside cone).

@return true if the point is within the cone, false otherwise.
```

<a id="sym-1222025"></a>

## FMath::PointsAreCoplanar

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2159 · prototype

```
bool FMath::PointsAreCoplanar(const TArray<FVector> & Points,const float Tolerance=0.1f)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197433)

Комментарий исходника

```
Determines whether a given set of points are coplanar, with a tolerance. Any three points or less are always coplanar.

@param Points - The set of points to determine coplanarity for.
@param Tolerance - Larger numbers means more variance is allowed.

@return Whether the points are relatively coplanar, based on the tolerance
```

<a id="sym-1222026"></a>

## FMath::TruncateToHalfIfClose

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2167 · prototype

```
float FMath::TruncateToHalfIfClose(float F,float Tolerance=UE_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197456)

Комментарий исходника

```
Truncates a floating point number to half if closer than the given tolerance.
@param F					Floating point number to truncate
@param Tolerance			Maximum allowed difference to 0.5 in order to truncate
@return					The truncated value
```

<a id="sym-1222027"></a>

## FMath::TruncateToHalfIfClose

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2168 · prototype

```
double FMath::TruncateToHalfIfClose(double F,double Tolerance=UE_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197457)

Комментарий исходника

```
Truncates a floating point number to half if closer than the given tolerance.
@param F					Floating point number to truncate
@param Tolerance			Maximum allowed difference to 0.5 in order to truncate
@return					The truncated value
```

<a id="sym-1222028"></a>

## FMath::RoundHalfToEven

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2175 · prototype

```
float FMath::RoundHalfToEven(float F)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197458)

Комментарий исходника

```
Converts a floating point number to the nearest integer, equidistant ties go to the value which is closest to an even value: 1.5 becomes 2, 0.5 becomes 0
@param F		Floating point value to convert
@return		The rounded integer
```

<a id="sym-1222029"></a>

## FMath::RoundHalfToEven

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2176 · prototype

```
double FMath::RoundHalfToEven(double F)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197459)

Комментарий исходника

```
Converts a floating point number to the nearest integer, equidistant ties go to the value which is closest to an even value: 1.5 becomes 2, 0.5 becomes 0
@param F		Floating point value to convert
@return		The rounded integer
```

<a id="sym-1222030"></a>

## FMath::RoundHalfFromZero

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2183 · prototype

```
float FMath::RoundHalfFromZero(float F)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197460)

Комментарий исходника

```
Converts a floating point number to the nearest integer, equidistant ties go to the value which is further from zero: -0.5 becomes -1.0, 0.5 becomes 1.0
@param F		Floating point value to convert
@return		The rounded integer
```

<a id="sym-1222031"></a>

## FMath::RoundHalfFromZero

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2184 · prototype

```
double FMath::RoundHalfFromZero(double F)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197461)

Комментарий исходника

```
Converts a floating point number to the nearest integer, equidistant ties go to the value which is further from zero: -0.5 becomes -1.0, 0.5 becomes 1.0
@param F		Floating point value to convert
@return		The rounded integer
```

<a id="sym-1222032"></a>

## FMath::RoundHalfToZero

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2191 · prototype

```
float FMath::RoundHalfToZero(float F)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197462)

Комментарий исходника

```
Converts a floating point number to the nearest integer, equidistant ties go to the value which is closer to zero: -0.5 becomes 0, 0.5 becomes 0
@param F		Floating point value to convert
@return		The rounded integer
```

<a id="sym-1222033"></a>

## FMath::RoundHalfToZero

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2192 · prototype

```
double FMath::RoundHalfToZero(double F)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197463)

Комментарий исходника

```
Converts a floating point number to the nearest integer, equidistant ties go to the value which is closer to zero: -0.5 becomes 0, 0.5 becomes 0
@param F		Floating point value to convert
@return		The rounded integer
```

<a id="sym-1222034"></a>

## FMath::RoundFromZero

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2199 · function

```
UE_FORCEINLINE_HINT float FMath::RoundFromZero(float F)
```

AST · строки 2199–2202

```
2201 Возвращает (F < 0.0f) ? FloorToFloat(F) : CeilToFloat(F)
```

<a id="sym-1222035"></a>

## FMath::RoundFromZero

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2204 · function

```
UE_FORCEINLINE_HINT double FMath::RoundFromZero(double F)
```

AST · строки 2204–2207

```
2206 Возвращает (F < 0.0) ? FloorToDouble(F) : CeilToDouble(F)
```

<a id="sym-1222036"></a>

## FMath::RoundToZero

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2214 · function

```
UE_FORCEINLINE_HINT float FMath::RoundToZero(float F)
```

AST · строки 2214–2217

```
2216 Возвращает (F < 0.0f) ? CeilToFloat(F) : FloorToFloat(F)
```

<a id="sym-1222037"></a>

## FMath::RoundToZero

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2219 · function

```
UE_FORCEINLINE_HINT double FMath::RoundToZero(double F)
```

AST · строки 2219–2222

```
2221 Возвращает (F < 0.0) ? CeilToDouble(F) : FloorToDouble(F)
```

<a id="sym-1222038"></a>

## FMath::RoundToNegativeInfinity

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2229 · function

```
UE_FORCEINLINE_HINT float FMath::RoundToNegativeInfinity(float F)
```

Возвращает результат FloorToFloat с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2229–2232

```
2231 Возвращает FloorToFloat(F)
```

<a id="sym-1222039"></a>

## FMath::RoundToNegativeInfinity

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2234 · function

```
UE_FORCEINLINE_HINT double FMath::RoundToNegativeInfinity(double F)
```

Возвращает результат FloorToDouble с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2234–2237

```
2236 Возвращает FloorToDouble(F)
```

<a id="sym-1222040"></a>

## FMath::RoundToPositiveInfinity

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2244 · function

```
UE_FORCEINLINE_HINT float FMath::RoundToPositiveInfinity(float F)
```

Возвращает результат CeilToFloat с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2244–2247

```
2246 Возвращает CeilToFloat(F)
```

<a id="sym-1222041"></a>

## FMath::RoundToPositiveInfinity

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2249 · function

```
UE_FORCEINLINE_HINT double FMath::RoundToPositiveInfinity(double F)
```

Возвращает результат CeilToDouble с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2249–2252

```
2251 Возвращает CeilToDouble(F)
```

<a id="sym-1222042"></a>

## FMath::FormatIntToHumanReadable

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2263 · prototype

```
FString FMath::FormatIntToHumanReadable(int32 Val)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197464)

Комментарий исходника

```
Formats an integer value into a human readable string (i.e. 12345 becomes "12,345")

@param	Val		The value to use
@return	FString	The human readable string
```

<a id="sym-1222043"></a>

## FMath::MemoryTest

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2275 · prototype

```
bool FMath::MemoryTest(void * BaseAddress,uint32 NumBytes)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197465)

Комментарий исходника

```
Tests a memory region to see that it's working properly.

@param BaseAddress	Starting address
@param NumBytes		Number of bytes to test (will be rounded down to a multiple of 4)
@return				true if the memory region passed the test
```

<a id="sym-1222044"></a>

## FMath::Eval

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2289 · prototype

```
bool FMath::Eval(FString Str,float & OutValue)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197469)

Комментарий исходника

```
Evaluates a numerical equation.

Operators and precedence: 1:+- 2:/% 3:* 4:^ 5:&|
Unary: -
Types: Numbers (0-9.), Hex ($0-$f)
Grouping: ( )

@param	Str			String containing the equation.
@param	OutValue		Pointer to storage for the result.
@return				1 if successful, 0 if equation fails.
```

<a id="sym-1222045"></a>

## FMath::GetBaryCentric2D

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2300 · prototype

```
FVector FMath::GetBaryCentric2D(const FVector & Point,const FVector & A,const FVector & B,const FVector & C)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197425)

Комментарий исходника

```
Computes the barycentric coordinates for a given point in a triangle, only considering the XY coordinates - simpler than the Compute versions

@param	Point			point to convert to barycentric coordinates (in plane of ABC)
@param	A,B,C			three non-collinear points defining a triangle in CCW

@return Vector containing the three weights a,b,c such that Point = a*A + b*B + c*C
						                                or Point = A + b*(B-A) + c*(C-A) = (1-b-c)*A + b*B + c*C
```

<a id="sym-1222046"></a>

## FMath::GetBaryCentric2D

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2311 · prototype

```
FVector FMath::GetBaryCentric2D(const FVector2D & Point,const FVector2D & A,const FVector2D & B,const FVector2D & C)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197426)

Комментарий исходника

```
Computes the barycentric coordinates for a given point in a triangle - simpler than the Compute versions

@param	Point			point to convert to barycentric coordinates (in plane of ABC)
@param	A,B,C			three non-collinear points defining a triangle in CCW

@return Vector containing the three weights a,b,c such that Point = a*A + b*B + c*C
						                                or Point = A + b*(B-A) + c*(C-A) = (1-b-c)*A + b*B + c*C
```

<a id="sym-1222047"></a>

## FMath::ComputeBaryCentric2D

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2323 · prototype

```
FVector FMath::ComputeBaryCentric2D(const FVector & Point,const FVector & A,const FVector & B,const FVector & C)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197428)

Комментарий исходника

```
Computes the barycentric coordinates for a given point in a 3D triangle.
Note: Prefer the more accurately-named ComputeBarycentricTri instead.

@param	Point			point to convert to barycentric coordinates (in plane of ABC)
@param	A,B,C			three non-collinear points defining a triangle in CCW

@return Vector containing the three weights a,b,c such that Point = a*A + b*B + c*C
						                               or Point = A + b*(B-A) + c*(C-A) = (1-b-c)*A + b*B + c*C
```

<a id="sym-1222048"></a>

## FMath::ComputeBarycentricTri

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2336 · prototype

```
bool FMath::ComputeBarycentricTri(const FVector & Point,const FVector & A,const FVector & B,const FVector & C,FVector & OutBarycentric,double Tolerance=UE_DOUBLE_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197427)

Комментарий исходника

```
Computes the barycentric coordinates for a given point in a triangle

@param	Point			point to convert to barycentric coordinates (in plane of ABC)
@param	A,B,C			three non-collinear points defining a triangle in CCW
@param	OutBarycentric	Vector containing the three weights a,b,c such that Point = a*A + b*B + c*C
						                               or Point = A + b*(B-A) + c*(C-A) = (1-b-c)*A + b*B + c*C
@param	Tolerance		Tolerance for ignoring too-small triangles

@return false if the result could not be computed (occurs when the triangle area is too small)
```

<a id="sym-1222049"></a>

## FMath::ComputeBaryCentric3D

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2346 · prototype

```
FVector4 FMath::ComputeBaryCentric3D(const FVector & Point,const FVector & A,const FVector & B,const FVector & C,const FVector & D)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197429)

Комментарий исходника

```
Computes the barycentric coordinates for a given point on a tetrahedron (3D)

@param	Point			point to convert to barycentric coordinates
@param	A,B,C,D			four points defining a tetrahedron

@return Vector containing the four weights a,b,c,d such that Point = a*A + b*B + c*C + d*D
```

<a id="sym-1222050"></a>

## FMath::SmoothStep

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2362 · function

```
T FMath::SmoothStep(T A,T B,T X)
```

AST · строки 2362–2374

```
2364 Если (X < A)
2366   Возвращает 0
2368 Иначе
2368   Если (X >= B)
2370     Возвращает 1
2372 Объявляет — const T InterpFraction = (X - A) / (B - A);
2373 Возвращает InterpFraction * InterpFraction * (3.0f - 2.0f * InterpFraction)
```

<a id="sym-1222051"></a>

## FMath::ExtractBoolFromBitfield

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2380 · function

```
bool FMath::ExtractBoolFromBitfield(const uint8 * Ptr,uint32 Index)
```

AST · строки 2380–2386

```
2382 Объявляет — const uint8* BytePtr = Ptr + Index / 8;
2383 Объявляет — uint8 Mask = (uint8)(1 << (Index & 0x7));
2385 Возвращает (*BytePtr & Mask) != 0
```

<a id="sym-1222052"></a>

## FMath::SetBoolInBitField

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2392 · function

```
void FMath::SetBoolInBitField(uint8 * Ptr,uint32 Index,bool bSet)
```

AST · строки 2392–2405

```
2394 Объявляет — uint8* BytePtr = Ptr + Index / 8;
2395 Объявляет — uint8 Mask = (uint8)(1 << (Index & 0x7));
2397 Если (bSet)
2399   Обновляет *BytePtr операцией |= с Mask
2401 Иначе
2403   Обновляет *BytePtr операцией &= с ~Mask
```

<a id="sym-1222053"></a>

## FMath::ApplyScaleToFloat

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2411 · prototype

```
void FMath::ApplyScaleToFloat(float & Dst,const FVector & DeltaScale,float Magnitude=1.0f)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197473)

Комментарий исходника

```
Handy to apply scaling in the editor
@param Dst in and out
```

<a id="sym-1222054"></a>

## FMath::Quantize8UnsignedByte

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2415 · function

```
uint8 FMath::Quantize8UnsignedByte(float x)
```

AST · строки 2415–2424

```
2418 Объявляет — int32 Ret = (int32)(x * 255.f + 0.5f);
2420 Вызывает check(Ret >= 0)
2421 Вызывает check(Ret <= 255)
2423 Возвращает (uint8)Ret
```

<a id="sym-1222055"></a>

## FMath::Quantize8SignedByte

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2428 · function

```
uint8 FMath::Quantize8SignedByte(float x)
```

AST · строки 2428–2434

```
2431 Объявляет — float y = x * 0.5f + 0.5f;
2433 Возвращает Quantize8UnsignedByte(y)
```

<a id="sym-1222056"></a>

## FMath::GreatestCommonDivisor

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2437 · function

```
int32 FMath::GreatestCommonDivisor(int32 a,int32 b)
```

AST · строки 2437–2446

```
2439 Цикл с условием — while (b != 0)
2441   Объявляет — int32 t = b;
2442   Записывает в b значение a % b
2443   Записывает в a значение t
2445 Возвращает a
```

<a id="sym-1222057"></a>

## FMath::LeastCommonMultiplier

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2450 · function

```
int32 FMath::LeastCommonMultiplier(int32 a,int32 b)
```

AST · строки 2450–2454

```
2452 Объявляет — int32 CurrentGcd = GreatestCommonDivisor(a, b);
2453 Возвращает CurrentGcd == 0 ? 0 : (a / CurrentGcd) * b
```

<a id="sym-1222058"></a>

## FMath::PerlinNoise1D

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2463 · prototype

```
float FMath::PerlinNoise1D(float Value)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197478)

Комментарий исходника

```
Generates a 1D Perlin noise from the given value.  Returns a continuous random value between -1.0 and 1.0.

@param	Value	The input value that Perlin noise will be generated from.  This is usually a steadily incrementing time value.

@return	Perlin noise in the range of -1.0 to 1.0
```

<a id="sym-1222059"></a>

## FMath::PerlinNoise2D

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2472 · prototype

```
float FMath::PerlinNoise2D(const FVector2D & Location)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197479)

Комментарий исходника

```
Generates a 2D Perlin noise sample at the given location.  Returns a continuous random value between -1.0 and 1.0.

@param	Location	Where to sample

@return	Perlin noise in the range of -1.0 to 1.0
```

<a id="sym-1222060"></a>

## FMath::PerlinNoise3D

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2482 · prototype

```
float FMath::PerlinNoise3D(const FVector & Location)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197480)

Комментарий исходника

```
Generates a 3D Perlin noise sample at the given location.  Returns a continuous random value between -1.0 and 1.0.

@param	Location	Where to sample

@return	Perlin noise in the range of -1.0 to 1.0
```

<a id="sym-1222061"></a>

## FMath::WeightedMovingAverage

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2494 · function

```
T FMath::WeightedMovingAverage(T CurrentSample,T PreviousSample,T Weight)
```

AST · строки 2494–2499

```
2496 Записывает в Weight значение Clamp<T>(Weight, 0.f, 1.f)
2497 Объявляет — T WAvg = (CurrentSample * Weight) + (PreviousSample * (1.f - Weight));
2498 Возвращает WAvg
```

<a id="sym-1222062"></a>

## FMath::DynamicWeightedMovingAverage

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2515 · function

```
T FMath::DynamicWeightedMovingAverage(T CurrentSample,T PreviousSample,T MaxDistance,T MinWeight,T MaxWeight)
```

AST · строки 2515–2527

```
2518 Объявляет — const T Distance = Abs<T>(CurrentSample - PreviousSample);
2519 Объявляет — T Weight = MinWeight;
2520 Если (MaxDistance > 0)
2523   Объявляет — const T LerpAlpha = Clamp<T>(Distance / MaxDistance, 0.f, 1.f);
2524   Записывает в Weight значение Lerp<T>(MinWeight, MaxWeight, LerpAlpha)
2526 Возвращает WeightedMovingAverage(CurrentSample, PreviousSample, Weight)
```

<a id="sym-1222063"></a>

## FMath::MatrixInverse

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2539 · prototype

```
bool FMath::MatrixInverse(FMatrix44f * DstMatrix,const FMatrix44f * SrcMatrix)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197384)

Комментарий исходника

```
Calculate the inverse of an FMatrix44.  Src == Dst is allowed

@param DstMatrix		FMatrix44 pointer to where the result should be stored
@param SrcMatrix		FMatrix44 pointer to the Matrix to be inversed
@return bool			returns false if matrix is not invertable and stores identity 

Do not call this directly, use VectorMatrixInverse or Matrix::Inverse
this is the fallback scalar implementation used by VectorMatrixInverse
```

<a id="sym-1222064"></a>

## FMath::MatrixInverse

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2540 · prototype

```
bool FMath::MatrixInverse(FMatrix44d * DstMatrix,const FMatrix44d * SrcMatrix)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197383)

Комментарий исходника

```
Calculate the inverse of an FMatrix44.  Src == Dst is allowed

@param DstMatrix		FMatrix44 pointer to where the result should be stored
@param SrcMatrix		FMatrix44 pointer to the Matrix to be inversed
@return bool			returns false if matrix is not invertable and stores identity 

Do not call this directly, use VectorMatrixInverse or Matrix::Inverse
this is the fallback scalar implementation used by VectorMatrixInverse
```

<a id="sym-1222065"></a>

## UE::LWC::ConvertArrayType

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2552 · function

```
TArray<TDest,InAllocatorType> UE::LWC::ConvertArrayType(const TArray<TSrc,InAllocatorType> & From)
```

AST · строки 2552–2569

```
2555 Если (std::is_same_v<TDest, TSrc>)
2557   Возвращает From
2559 Иначе
2561   Объявляет — TArray<TDest, InAllocatorType> Converted;
2562   Вызывает Converted.Reserve(From.Num())
2563   Перебор — for (const TSrc& Item : From)
2565     Вызывает Converted.Add(static_cast<TDest>(Item))
2567   Возвращает Converted
```

<a id="sym-1222066"></a>

## UE::LWC::ConvertArrayTypeClampMax

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2573 · function

```
TArray<TDest,InAllocatorType> UE::LWC::ConvertArrayTypeClampMax(const TArray<TSrc,InAllocatorType> & From)
```

AST · строки 2573–2590

```
2576 Если (std::is_same_v<TDest, TSrc>)
2578   Возвращает From
2580 Иначе
2582   Объявляет — TArray<TDest, InAllocatorType> Converted;
2583   Вызывает Converted.Reserve(From.Num())
2584   Перебор — for (const TSrc& Item : From)
2586     Вызывает Converted.Add(FMath::Min(TNumericLimits<TDest>::Max(), static_cast<TDest>(Item)))
2588   Возвращает Converted
```

<a id="sym-1222067"></a>

## UE::LWC::FloatToIntCastChecked

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2598 · function

```
OutIntType UE::LWC::FloatToIntCastChecked(InFloatType FloatValue)
```

AST · строки 2598–2601

```
2600 Возвращает (OutIntType)(FloatValue)
```

<a id="sym-1222068"></a>

## UE::LWC::FloatToIntCastChecked

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2605 · function

```
int32 UE::LWC::FloatToIntCastChecked(float FloatValue)
```

AST · строки 2605–2610

```
2608 Вызывает checkf(FloatValue >= float(TNumericLimits<int32>::Lowest()) && FloatValue <= float(TNumericLimits<int32>::Max() - 64), TEXT("Input value %f will exceed int32 limits"), FloatValue)
2609 Возвращает FMath::TruncToInt32(FloatValue)
```

<a id="sym-1222069"></a>

## UE::LWC::FloatToIntCastChecked

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2614 · function

```
int64 UE::LWC::FloatToIntCastChecked(float FloatValue)
```

AST · строки 2614–2619

```
2617 Вызывает checkf(FloatValue >= float(TNumericLimits<int64>::Lowest()) && FloatValue <= float(TNumericLimits<int64>::Max() - (int64)549755813888), TEXT("Input value %f will exceed int64 limits"), FloatValue)
2618 Возвращает FMath::TruncToInt64(FloatValue)
```

<a id="sym-1222070"></a>

## UE::LWC::FloatToIntCastChecked

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2623 · function

```
int32 UE::LWC::FloatToIntCastChecked(double FloatValue)
```

AST · строки 2623–2627

```
2625 Вызывает checkf(FloatValue >= double(TNumericLimits<int32>::Lowest()) && FloatValue <= double(TNumericLimits<int32>::Max()), TEXT("Input value %f will exceed int32 limits"), FloatValue)
2626 Возвращает FMath::TruncToInt32(FloatValue)
```

<a id="sym-1222071"></a>

## UE::LWC::FloatToIntCastChecked

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 2631 · function

```
int64 UE::LWC::FloatToIntCastChecked(double FloatValue)
```

AST · строки 2631–2636

```
2634 Вызывает checkf(FloatValue >= double(TNumericLimits<int64>::Lowest()) && FloatValue <= double(TNumericLimits<int64>::Max() - 512), TEXT("Input value %f will exceed int64 limits"), FloatValue)
2635 Возвращает FMath::TruncToInt64(FloatValue)
```

<a id="sym-1222072"></a>

## MakeVectorRegister

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 11 · function

```
VectorRegister4Double MakeVectorRegister(double X,double Y,double Z,float W)
```

AST · строки 11–14

```
13 Возвращает MakeVectorRegisterDouble(X, Y, Z, (double)W)
```

<a id="sym-1222073"></a>

## VectorZero

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 16 · function

```
VectorRegister4Float VectorZero(void)
```

Возвращает результат VectorZeroFloat без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает VectorZeroFloat()
```

<a id="sym-1222074"></a>

## VectorOne

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 21 · function

```
VectorRegister4Float VectorOne(void)
```

Возвращает результат VectorOneFloat без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает VectorOneFloat()
```

<a id="sym-1222075"></a>

## VectorLoad

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 35 · function

```
TVectorRegisterType<T> VectorLoad(const UE::Math::TQuat<T> * Ptr)
```

AST · строки 35–38

```
37 Возвращает VectorLoad((const T*)(Ptr))
```

<a id="sym-1222076"></a>

## VectorLoad

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 41 · function

```
TVectorRegisterType<T> VectorLoad(const UE::Math::TVector4<T> * Ptr)
```

AST · строки 41–44

```
43 Возвращает VectorLoad((const T*)(Ptr))
```

<a id="sym-1222077"></a>

## VectorLoad

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 46 · function

```
VectorRegister4Float VectorLoad(const VectorRegister4Float * Ptr)
```

AST · строки 46–49

```
48 Возвращает VectorLoad((const float*)(Ptr))
```

<a id="sym-1222078"></a>

## VectorLoad

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 51 · function

```
VectorRegister4Double VectorLoad(const VectorRegister4Double * Ptr)
```

AST · строки 51–54

```
53 Возвращает VectorLoad((const double*)(Ptr))
```

<a id="sym-1222079"></a>

## VectorLoadAligned

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 62 · function

```
TVectorRegisterType<T> VectorLoadAligned(const UE::Math::TQuat<T> * Ptr)
```

AST · строки 62–65

```
64 Возвращает VectorLoadAligned((const T*)(Ptr))
```

<a id="sym-1222080"></a>

## VectorLoadAligned

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 68 · function

```
TVectorRegisterType<T> VectorLoadAligned(const UE::Math::TVector4<T> * Ptr)
```

AST · строки 68–71

```
70 Возвращает VectorLoadAligned((const T*)(Ptr))
```

<a id="sym-1222081"></a>

## VectorLoadAligned

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 74 · function

```
TVectorRegisterType<T> VectorLoadAligned(const UE::Math::TPlane<T> * Ptr)
```

AST · строки 74–77

```
76 Возвращает VectorLoadAligned((const T*)(Ptr))
```

<a id="sym-1222082"></a>

## VectorLoadAligned

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 79 · function

```
VectorRegister4Float VectorLoadAligned(const VectorRegister4Float * Ptr)
```

AST · строки 79–83

```
82 Возвращает *Ptr
```

<a id="sym-1222083"></a>

## VectorLoadAligned

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 85 · function

```
VectorRegister4Double VectorLoadAligned(const VectorRegister4Double * Ptr)
```

AST · строки 85–89

```
88 Возвращает *Ptr
```

<a id="sym-1222084"></a>

## VectorLoadFloat3

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 102 · function

```
VectorRegister4Float VectorLoadFloat3(const float * Ptr)
```

Возвращает результат MakeVectorRegister с аргументами Ptr[0], Ptr[1], Ptr[2], 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает MakeVectorRegister(Ptr[0], Ptr[1], Ptr[2], 0.0f)
```

<a id="sym-1222085"></a>

## VectorLoadFloat3

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 108 · function

```
TVectorRegisterType<T> VectorLoadFloat3(const UE::Math::TVector<T> * Ptr)
```

AST · строки 108–111

```
110 Возвращает VectorLoadFloat3((const T*)(Ptr))
```

<a id="sym-1222086"></a>

## VectorLoadDouble3

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 113 · function

```
VectorRegister4Double VectorLoadDouble3(const double * Ptr)
```

AST · строки 113–116

```
115 Возвращает VectorLoadFloat3((const double*)Ptr)
```

<a id="sym-1222087"></a>

## VectorLoadFloat3_W0

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 129 · function

```
VectorRegister4Float VectorLoadFloat3_W0(const float * Ptr)
```

Возвращает результат VectorLoadFloat3 с аргументами Ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает VectorLoadFloat3(Ptr)
```

<a id="sym-1222088"></a>

## VectorLoadFloat3_W0

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 134 · function

```
VectorRegister4Double VectorLoadFloat3_W0(const double * Ptr)
```

Возвращает результат VectorLoadFloat3 с аргументами Ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает VectorLoadFloat3(Ptr)
```

<a id="sym-1222089"></a>

## VectorLoadFloat3_W0

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 140 · function

```
TVectorRegisterType<T> VectorLoadFloat3_W0(const UE::Math::TVector<T> * Ptr)
```

AST · строки 140–143

```
142 Возвращает VectorLoadFloat3_W0((const T*)(Ptr))
```

<a id="sym-1222090"></a>

## VectorLoadFloat3_W0

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 146 · function

```
TVectorRegisterType<T> VectorLoadFloat3_W0(const UE::Math::TRotator<T> * Ptr)
```

AST · строки 146–149

```
148 Возвращает VectorLoadFloat3_W0((const T*)(Ptr))
```

<a id="sym-1222091"></a>

## VectorLoadDouble3_W0

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 151 · function

```
VectorRegister4Double VectorLoadDouble3_W0(const double * Ptr)
```

Возвращает результат VectorLoadDouble3 с аргументами Ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает VectorLoadDouble3(Ptr)
```

<a id="sym-1222092"></a>

## VectorLoadFloat3_W1

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 167 · function

```
VectorRegister4Float VectorLoadFloat3_W1(const float * Ptr)
```

Возвращает результат MakeVectorRegister с аргументами Ptr[0], Ptr[1], Ptr[2], 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–170

```
169 Возвращает MakeVectorRegister(Ptr[0], Ptr[1], Ptr[2], 1.0f)
```

<a id="sym-1222093"></a>

## VectorLoadFloat3_W1

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 173 · function

```
TVectorRegisterType<T> VectorLoadFloat3_W1(const UE::Math::TVector<T> * Ptr)
```

AST · строки 173–176

```
175 Возвращает VectorLoadFloat3_W1((const T*)Ptr)
```

<a id="sym-1222094"></a>

## VectorLoadDouble3_W1

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 178 · function

```
VectorRegister4Double VectorLoadDouble3_W1(const double * Ptr)
```

Возвращает результат VectorLoadFloat3_W1 с аргументами Ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–181

```
180 Возвращает VectorLoadFloat3_W1(Ptr)
```

<a id="sym-1222095"></a>

## VectorLoadFloat1

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 188 · function

```
VectorRegister4Float VectorLoadFloat1(const VectorRegister4Float * Ptr)
```

Возвращает результат VectorReplicate с аргументами *Ptr, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–191

```
190 Возвращает VectorReplicate(*Ptr, 0)
```

<a id="sym-1222096"></a>

## VectorLoadFloat1

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 193 · function

```
VectorRegister4Double VectorLoadFloat1(const VectorRegister4Double * Ptr)
```

Возвращает результат VectorReplicate с аргументами *Ptr, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–196

```
195 Возвращает VectorReplicate(*Ptr, 0)
```

<a id="sym-1222097"></a>

## VectorLoadFloat1

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 198 · function

```
VectorRegister4Double VectorLoadFloat1(const double * Ptr)
```

Возвращает результат VectorLoadDouble1 с аргументами Ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–201

```
200 Возвращает VectorLoadDouble1(Ptr)
```

<a id="sym-1222098"></a>

## VectorStoreAligned

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 210 · function

```
void VectorStoreAligned(VectorRegister4Double Vec,float * Dst)
```

AST · строки 210–213

```
212 Вызывает VectorStoreAligned(MakeVectorRegisterFloatFromDouble(Vec), Dst)
```

<a id="sym-1222099"></a>

## VectorStoreAligned

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 217 · function

```
void VectorStoreAligned(TVectorRegisterType<T> Vec,UE::Math::TVector4<T> * Dst)
```

AST · строки 217–220

```
219 Вызывает VectorStoreAligned(Vec, (T*)Dst)
```

<a id="sym-1222100"></a>

## VectorStoreAligned

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 223 · function

```
void VectorStoreAligned(VectorRegister4Float Vec,struct UE::Math::TVector4<double> * Dst)
```

AST · строки 223–227

```
225 Объявляет — VectorRegister4Double DoubleVec(Vec);
226 Вызывает VectorStoreAligned(DoubleVec, Dst)
```

<a id="sym-1222101"></a>

## VectorStoreAligned

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 230 · function

```
void VectorStoreAligned(TVectorRegisterType<T> Vec,struct UE::Math::TQuat<T> * Dst)
```

AST · строки 230–233

```
232 Вызывает VectorStoreAligned(Vec, (T*)Dst)
```

<a id="sym-1222102"></a>

## VectorStoreAligned

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 236 · function

```
void VectorStoreAligned(VectorRegister4Float Vec,struct UE::Math::TQuat<double> * Dst)
```

AST · строки 236–240

```
238 Объявляет — VectorRegister4Double DoubleVec(Vec);
239 Вызывает VectorStoreAligned(DoubleVec, Dst)
```

<a id="sym-1222103"></a>

## VectorStoreAligned

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 242 · function

```
void VectorStoreAligned(VectorRegister4Float Vec,VectorRegister4Float * Dst)
```

AST · строки 242–245

```
244 Записывает в *Dst значение Vec
```

<a id="sym-1222104"></a>

## VectorStoreAligned

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 247 · function

```
void VectorStoreAligned(VectorRegister4Double Vec,VectorRegister4Double * Dst)
```

AST · строки 247–250

```
249 Записывает в *Dst значение Vec
```

<a id="sym-1222105"></a>

## VectorStore

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 258 · function

```
void VectorStore(VectorRegister4Double Vec,float * Dst)
```

AST · строки 258–262

```
260 Объявляет — VectorRegister4Float FloatVec = MakeVectorRegisterFloatFromDouble(Vec);
261 Вызывает VectorStore(FloatVec, Dst)
```

<a id="sym-1222106"></a>

## VectorStore

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 266 · function

```
void VectorStore(VectorRegister4Float Vec,UE::Math::TVector4<T> * Dst)
```

Передаёт управление VectorStoreAligned с аргументами Vec, Dst. Сам вызов записан как отдельная инструкция.

AST · строки 266–269

```
268 Вызывает VectorStoreAligned(Vec, Dst)
```

<a id="sym-1222107"></a>

## VectorStore

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 272 · function

```
void VectorStore(VectorRegister4Double Vec,UE::Math::TVector4<T> * Dst)
```

Передаёт управление VectorStoreAligned с аргументами Vec, Dst. Сам вызов записан как отдельная инструкция.

AST · строки 272–275

```
274 Вызывает VectorStoreAligned(Vec, Dst)
```

<a id="sym-1222108"></a>

## VectorStore

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 278 · function

```
void VectorStore(TVectorRegisterType<T> Vec,struct UE::Math::TQuat<T> * Dst)
```

Передаёт управление VectorStoreAligned с аргументами Vec, Dst. Сам вызов записан как отдельная инструкция.

AST · строки 278–281

```
280 Вызывает VectorStoreAligned(Vec, Dst)
```

<a id="sym-1222109"></a>

## VectorStore

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 284 · function

```
void VectorStore(VectorRegister4Float Vec,struct UE::Math::TQuat<double> * Dst)
```

AST · строки 284–288

```
286 Объявляет — VectorRegister4Double DoubleVec(Vec);
287 Вызывает VectorStoreAligned(DoubleVec, Dst)
```

<a id="sym-1222110"></a>

## VectorStore

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 290 · function

```
void VectorStore(VectorRegister4Float Vec,VectorRegister4Float * Dst)
```

AST · строки 290–293

```
292 Записывает в *Dst значение Vec
```

<a id="sym-1222111"></a>

## VectorStore

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 295 · function

```
void VectorStore(VectorRegister4Double Vec,VectorRegister4Double * Dst)
```

AST · строки 295–298

```
297 Записывает в *Dst значение Vec
```

<a id="sym-1222112"></a>

## VectorStoreFloat3

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 306 · function

```
void VectorStoreFloat3(VectorRegister4Double Vec,float * Dst)
```

AST · строки 306–310

```
308 Объявляет — VectorRegister4Float FloatVec = MakeVectorRegisterFloatFromDouble(Vec);
309 Вызывает VectorStoreFloat3(FloatVec, Dst)
```

<a id="sym-1222113"></a>

## VectorStoreFloat3

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 314 · function

```
void VectorStoreFloat3(VectorRegister4Float Vec,UE::Math::TVector<T> * Dst)
```

AST · строки 314–317

```
316 Вызывает VectorStoreFloat3(Vec, (T*)Dst)
```

<a id="sym-1222114"></a>

## VectorStoreFloat3

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 320 · function

```
void VectorStoreFloat3(VectorRegister4Double Vec,UE::Math::TVector<T> * Dst)
```

AST · строки 320–323

```
322 Вызывает VectorStoreFloat3(Vec, (T*)Dst)
```

<a id="sym-1222115"></a>

## VectorStoreFloat3

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 326 · function

```
void VectorStoreFloat3(VectorRegister4Float Vec,UE::Math::TRotator<T> * Dst)
```

AST · строки 326–329

```
328 Вызывает VectorStoreFloat3(Vec, (T*)Dst)
```

<a id="sym-1222116"></a>

## VectorStoreFloat3

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 332 · function

```
void VectorStoreFloat3(VectorRegister4Double Vec,UE::Math::TRotator<T> * Dst)
```

AST · строки 332–335

```
334 Вызывает VectorStoreFloat3(Vec, (T*)Dst)
```

<a id="sym-1222117"></a>

## VectorStoreFloat1

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 342 · function

```
void VectorStoreFloat1(VectorRegister4Double Vec,float * Dst)
```

AST · строки 342–346

```
344 Объявляет — VectorRegister4Float FloatVec = MakeVectorRegisterFloatFromDouble(Vec);
345 Вызывает VectorStoreFloat1(FloatVec, Dst)
```

<a id="sym-1222118"></a>

## VectorStoreFloat1

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 350 · function

```
void VectorStoreFloat1(VectorRegister4Float Vec,int32 * Dst)
```

AST · строки 350–353

```
352 Вызывает VectorStoreFloat1(Vec, (float*)Dst)
```

<a id="sym-1222119"></a>

## VectorStoreFloat1

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 355 · function

```
void VectorStoreFloat1(VectorRegister4Double Vec,int32 * Dst)
```

AST · строки 355–363

```
358 Объявляет — double X = VectorGetComponent(Vec, 0);
359 Объявляет — uint64 XMask64 = *((uint64*)(&X));
360 Объявляет — uint32 XMask32 = (uint32)(XMask64 & 0xFFFFFFFF);
361 Объявляет — VectorRegister4Float FloatVec = VectorLoadFloat1((float*)(&XMask32));
362 Вызывает VectorStoreFloat1(FloatVec, Dst)
```

<a id="sym-1222120"></a>

## VectorStoreFloat1

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 365 · function

```
void VectorStoreFloat1(VectorRegister4Double Vec,int64 * Dst)
```

AST · строки 365–368

```
367 Вызывает VectorStoreFloat1(Vec, (double*)Dst)
```

<a id="sym-1222121"></a>

## VectorReciprocalSqrtAccurate

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 375 · function

```
VectorRegister4Float VectorReciprocalSqrtAccurate(VectorRegister4Float Vec)
```

Возвращает результат VectorReciprocalSqrt с аргументами Vec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 375–378

```
377 Возвращает VectorReciprocalSqrt(Vec)
```

<a id="sym-1222122"></a>

## VectorReciprocalSqrtAccurate

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 380 · function

```
VectorRegister4Double VectorReciprocalSqrtAccurate(VectorRegister4Double Vec)
```

Возвращает результат VectorReciprocalSqrt с аргументами Vec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 380–383

```
382 Возвращает VectorReciprocalSqrt(Vec)
```

<a id="sym-1222123"></a>

## VectorReciprocalAccurate

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 391 · function

```
VectorRegister4Float VectorReciprocalAccurate(VectorRegister4Float Vec)
```

Возвращает результат VectorReciprocal с аргументами Vec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 391–394

```
393 Возвращает VectorReciprocal(Vec)
```

<a id="sym-1222124"></a>

## VectorReciprocalAccurate

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 396 · function

```
VectorRegister4Double VectorReciprocalAccurate(VectorRegister4Double Vec)
```

Возвращает результат VectorReciprocal с аргументами Vec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 396–399

```
398 Возвращает VectorReciprocal(Vec)
```

<a id="sym-1222125"></a>

## VectorNormalize

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 406 · function

```
TVectorRegisterType VectorNormalize(TVectorRegisterType Vector)
```

AST · строки 406–409

```
408 Возвращает VectorMultiply(Vector, VectorReciprocalLen(Vector))
```

<a id="sym-1222126"></a>

## VectorNormalizeAccurate

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 412 · function

```
TVectorRegisterType VectorNormalizeAccurate(TVectorRegisterType Vector)
```

Возвращает результат VectorNormalize с аргументами Vector. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 412–415

```
414 Возвращает VectorNormalize(Vector)
```

<a id="sym-1222127"></a>

## VectorNormalizeEstimate

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 418 · function

```
TVectorRegisterType VectorNormalizeEstimate(TVectorRegisterType Vector)
```

AST · строки 418–421

```
420 Возвращает VectorMultiply(Vector, VectorReciprocalLenEstimate(Vector))
```

<a id="sym-1222128"></a>

## VectorNormalizeSafe

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 425 · function

```
VectorRegister4Float VectorNormalizeSafe(VectorRegister4Float Vector,VectorRegister4Float DefaultValue)
```

AST · строки 425–432

```
427 Объявляет — const VectorRegister4Float SquareSum = VectorDot4(Vector, Vector);
428 Объявляет — const VectorRegister4Float NonZeroMask = VectorCompareGE(SquareSum, GlobalVectorConstants::SmallLengthThreshold);
429 Объявляет — const VectorRegister4Float InvLength = VectorReciprocalSqrtAccurate(SquareSum);
430 Объявляет — const VectorRegister4Float NormalizedVector = VectorMultiply(InvLength, Vector);
431 Возвращает VectorSelect(NonZeroMask, NormalizedVector, DefaultValue)
```

<a id="sym-1222129"></a>

## VectorNormalizeSafe

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 434 · function

```
VectorRegister4Double VectorNormalizeSafe(VectorRegister4Double Vector,VectorRegister4Double DefaultValue)
```

AST · строки 434–441

```
436 Объявляет — const VectorRegister4Double SquareSum = VectorDot4(Vector, Vector);
437 Объявляет — const VectorRegister4Double NonZeroMask = VectorCompareGE(SquareSum, GlobalVectorConstants::DoubleSmallLengthThreshold);
438 Объявляет — const VectorRegister4Double InvLength = VectorReciprocalSqrtAccurate(SquareSum);
439 Объявляет — const VectorRegister4Double NormalizedVector = VectorMultiply(InvLength, Vector);
440 Возвращает VectorSelect(NonZeroMask, NormalizedVector, DefaultValue)
```

<a id="sym-1222130"></a>

## VectorAnyLesserThan

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 450 · function

```
uint32 VectorAnyLesserThan(VectorRegister4Float Vec1,VectorRegister4Float Vec2)
```

Возвращает результат VectorAnyGreaterThan с аргументами  Vec2, Vec1 . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 450–453

```
452 Возвращает VectorAnyGreaterThan( Vec2, Vec1 )
```

<a id="sym-1222131"></a>

## VectorAnyLesserThan

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 455 · function

```
uint32 VectorAnyLesserThan(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

Возвращает результат VectorAnyGreaterThan с аргументами Vec2, Vec1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 455–458

```
457 Возвращает VectorAnyGreaterThan(Vec2, Vec1)
```

<a id="sym-1222132"></a>

## VectorAllGreaterThan

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 467 · function

```
uint32 VectorAllGreaterThan(VectorRegister4Float Vec1,VectorRegister4Float Vec2)
```

AST · строки 467–470

```
469 Возвращает !VectorAnyGreaterThan( Vec2, Vec1 )
```

<a id="sym-1222133"></a>

## VectorAllGreaterThan

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 472 · function

```
uint32 VectorAllGreaterThan(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

AST · строки 472–475

```
474 Возвращает !VectorAnyGreaterThan(Vec2, Vec1)
```

<a id="sym-1222134"></a>

## VectorAllLesserThan

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 484 · function

```
uint32 VectorAllLesserThan(VectorRegister4Float Vec1,VectorRegister4Float Vec2)
```

AST · строки 484–487

```
486 Возвращает !VectorAnyGreaterThan( Vec1, Vec2 )
```

<a id="sym-1222135"></a>

## VectorAllLesserThan

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 489 · function

```
uint32 VectorAllLesserThan(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

AST · строки 489–492

```
491 Возвращает !VectorAnyGreaterThan(Vec1, Vec2)
```

<a id="sym-1222136"></a>

## VectorClamp

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 495 · function

```
VectorRegister4Float VectorClamp(VectorRegister4Float X,VectorRegister4Float VecMin,VectorRegister4Float VecMax)
```

AST · строки 495–498

```
497 Возвращает VectorMin(VectorMax(X, VecMin), VecMax)
```

<a id="sym-1222137"></a>

## VectorClamp

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 500 · function

```
VectorRegister4Double VectorClamp(VectorRegister4Double X,VectorRegister4Double VecMin,VectorRegister4Double VecMax)
```

AST · строки 500–503

```
502 Возвращает VectorMin(VectorMax(X, VecMin), VecMax)
```

<a id="sym-1222138"></a>

## FGenericPlatformMath::Min

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 510 · function

```
VectorRegister4Float FGenericPlatformMath::Min(VectorRegister4Float A,VectorRegister4Float B)
```

Возвращает результат VectorMin с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 510–513

```
512 Возвращает VectorMin(A, B)
```

<a id="sym-1222139"></a>

## FGenericPlatformMath::Min

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 515 · function

```
VectorRegister4Double FGenericPlatformMath::Min(VectorRegister4Double A,VectorRegister4Double B)
```

Возвращает результат VectorMin с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 515–518

```
517 Возвращает VectorMin(A, B)
```

<a id="sym-1222140"></a>

## FGenericPlatformMath::Max

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 521 · function

```
VectorRegister4Float FGenericPlatformMath::Max(VectorRegister4Float A,VectorRegister4Float B)
```

Возвращает результат VectorMax с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 521–524

```
523 Возвращает VectorMax(A, B)
```

<a id="sym-1222141"></a>

## FGenericPlatformMath::Max

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 526 · function

```
VectorRegister4Double FGenericPlatformMath::Max(VectorRegister4Double A,VectorRegister4Double B)
```

Возвращает результат VectorMax с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 526–529

```
528 Возвращает VectorMax(A, B)
```

<a id="sym-1222142"></a>

## VectorLerp

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 532 · function

```
VectorRegister4Float VectorLerp(VectorRegister4Float A,VectorRegister4Float B,VectorRegister4Float Alpha)
```

AST · строки 532–536

```
534 Объявляет — VectorRegister4Float SubVec = VectorSubtract(GlobalVectorConstants::FloatOne, Alpha);
535 Возвращает VectorMultiplyAdd(B, Alpha, VectorMultiply(A, SubVec))
```

<a id="sym-1222143"></a>

## VectorLerp

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 538 · function

```
VectorRegister4Double VectorLerp(VectorRegister4Double A,VectorRegister4Double B,VectorRegister4Double Alpha)
```

AST · строки 538–542

```
540 Объявляет — VectorRegister4Double SubVec = VectorSubtract(GlobalVectorConstants::DoubleOne, Alpha);
541 Возвращает VectorMultiplyAdd(B, Alpha, VectorMultiply(A, SubVec))
```

<a id="sym-1222144"></a>

## TCustomLerp::Lerp

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 551 · function

```
VectorRegister4Float TCustomLerp::Lerp(VectorRegister4Float A,VectorRegister4Float B,VectorRegister4Float Alpha)
```

Возвращает результат VectorLerp с аргументами A, B, Alpha. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 551–554

```
553 Возвращает VectorLerp(A, B, Alpha)
```

<a id="sym-1222145"></a>

## TCustomLerp::Lerp

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 564 · function

```
VectorRegister4Double TCustomLerp::Lerp(VectorRegister4Double A,VectorRegister4Double B,VectorRegister4Double Alpha)
```

Возвращает результат VectorLerp с аргументами A, B, Alpha. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 564–567

```
566 Возвращает VectorLerp(A, B, Alpha)
```

<a id="sym-1222146"></a>

## VectorAccumulateQuaternionShortestPath

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 571 · function

```
VectorRegister4Float VectorAccumulateQuaternionShortestPath(VectorRegister4Float A,VectorRegister4Float B)
```

AST · строки 571–583

```
577 Объявляет — const VectorRegister4Float Zero = VectorZeroFloat();
578 Объявляет — const VectorRegister4Float RotationDot = VectorDot4(A, B);
579 Объявляет — const VectorRegister4Float QuatRotationDirMask = VectorCompareGE(RotationDot, Zero);
580 Объявляет — const VectorRegister4Float NegativeB = VectorSubtract(Zero, B);
581 Объявляет — const VectorRegister4Float BiasTimesB = VectorSelect(QuatRotationDirMask, B, NegativeB);
582 Возвращает VectorAdd(A, BiasTimesB)
```

<a id="sym-1222147"></a>

## VectorAccumulateQuaternionShortestPath

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 585 · function

```
VectorRegister4Double VectorAccumulateQuaternionShortestPath(VectorRegister4Double A,VectorRegister4Double B)
```

AST · строки 585–597

```
591 Объявляет — const VectorRegister4Double Zero = VectorZeroDouble();
592 Объявляет — const VectorRegister4Double RotationDot = VectorDot4(A, B);
593 Объявляет — const VectorRegister4Double QuatRotationDirMask = VectorCompareGE(RotationDot, Zero);
594 Объявляет — const VectorRegister4Double NegativeB = VectorSubtract(Zero, B);
595 Объявляет — const VectorRegister4Double BiasTimesB = VectorSelect(QuatRotationDirMask, B, NegativeB);
596 Возвращает VectorAdd(A, BiasTimesB)
```

<a id="sym-1222148"></a>

## VectorNormalizeQuaternion

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 600 · function

```
VectorRegister4Float VectorNormalizeQuaternion(VectorRegister4Float UnnormalizedQuat)
```

Возвращает результат VectorNormalizeSafe с аргументами UnnormalizedQuat, GlobalVectorConstants::Float0001. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 600–603

```
602 Возвращает VectorNormalizeSafe(UnnormalizedQuat, GlobalVectorConstants::Float0001)
```

<a id="sym-1222149"></a>

## VectorNormalizeQuaternion

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 605 · function

```
VectorRegister4Double VectorNormalizeQuaternion(VectorRegister4Double UnnormalizedQuat)
```

Возвращает результат VectorNormalizeSafe с аргументами UnnormalizedQuat, GlobalVectorConstants::Double0001. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 605–608

```
607 Возвращает VectorNormalizeSafe(UnnormalizedQuat, GlobalVectorConstants::Double0001)
```

<a id="sym-1222150"></a>

## VectorMod360

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 611 · function

```
VectorRegister4Float VectorMod360(VectorRegister4Float X)
```

AST · строки 611–617

```
614 Объявляет — VectorRegister4Float Temp = VectorTruncate(VectorDivide(X, GlobalVectorConstants::Float360));
615 Объявляет — VectorRegister4Float FloatResult = VectorNegateMultiplyAdd(GlobalVectorConstants::Float360, Temp, X);
616 Возвращает FloatResult
```

<a id="sym-1222151"></a>

## VectorMod360

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 619 · function

```
VectorRegister4Double VectorMod360(VectorRegister4Double X)
```

AST · строки 619–625

```
622 Объявляет — VectorRegister4Double Temp = VectorTruncate(VectorDivide(X, GlobalVectorConstants::Double360));
623 Объявляет — VectorRegister4Double DoubleResult = VectorNegateMultiplyAdd(GlobalVectorConstants::Double360, Temp, X);
624 Возвращает DoubleResult
```

<a id="sym-1222152"></a>

## VectorNormalizeRotator

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 628 · function

```
VectorRegister4Float VectorNormalizeRotator(VectorRegister4Float UnnormalizedRotator)
```

AST · строки 628–640

```
631 Объявляет — VectorRegister4Float V0 = VectorMod360(UnnormalizedRotator);
632 Объявляет — VectorRegister4Float V1 = VectorAdd( V0, GlobalVectorConstants::Float360 );
633 Объявляет — VectorRegister4Float V2 = VectorSelect(VectorCompareGE(V0, VectorZeroFloat()), V0, V1);
636 Объявляет — VectorRegister4Float V3 = VectorSubtract( V2, GlobalVectorConstants::Float360 );
637 Объявляет — VectorRegister4Float V4 = VectorSelect(VectorCompareGT(V2, GlobalVectorConstants::Float180), V3, V2);
639 Возвращает V4
```

<a id="sym-1222153"></a>

## VectorNormalizeRotator

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 642 · function

```
VectorRegister4Double VectorNormalizeRotator(VectorRegister4Double UnnormalizedRotator)
```

AST · строки 642–654

```
645 Объявляет — VectorRegister4Double V0 = VectorMod360(UnnormalizedRotator);
646 Объявляет — VectorRegister4Double V1 = VectorAdd(V0, GlobalVectorConstants::Double360);
647 Объявляет — VectorRegister4Double V2 = VectorSelect(VectorCompareGE(V0, VectorZeroDouble()), V0, V1);
650 Объявляет — VectorRegister4Double V3 = VectorSubtract(V2, GlobalVectorConstants::Double360);
651 Объявляет — VectorRegister4Double V4 = VectorSelect(VectorCompareGT(V2, GlobalVectorConstants::Double180), V3, V2);
653 Возвращает V4
```

<a id="sym-1222154"></a>

## VectorLerpQuat

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 660 · function

```
VectorRegister4Float VectorLerpQuat(VectorRegister4Float A,VectorRegister4Float B,VectorRegister4Float Alpha)
```

AST · строки 660–678

```
666 Объявляет — const VectorRegister4Float Zero = VectorZeroFloat();
668 Объявляет — const VectorRegister4Float OneMinusAlpha = VectorSubtract(VectorOneFloat(), Alpha);
670 Объявляет — const VectorRegister4Float RotationDot = VectorDot4(A, B);
671 Объявляет — const VectorRegister4Float QuatRotationDirMask = VectorCompareGE(RotationDot, Zero);
672 Объявляет — const VectorRegister4Float NegativeA = VectorSubtract(Zero, A);
673 Объявляет — const VectorRegister4Float BiasTimesA = VectorSelect(QuatRotationDirMask, A, NegativeA);
674 Объявляет — const VectorRegister4Float BTimesWeight = VectorMultiply(B, Alpha);
675 Объявляет — const VectorRegister4Float UnnormalizedResult = VectorMultiplyAdd(BiasTimesA, OneMinusAlpha, BTimesWeight);
677 Возвращает UnnormalizedResult
```

<a id="sym-1222155"></a>

## VectorLerpQuat

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 680 · function

```
VectorRegister4Double VectorLerpQuat(VectorRegister4Double A,VectorRegister4Double B,VectorRegister4Double Alpha)
```

AST · строки 680–698

```
686 Объявляет — const VectorRegister4Double Zero = VectorZeroDouble();
688 Объявляет — const VectorRegister4Double OneMinusAlpha = VectorSubtract(VectorOneDouble(), Alpha);
690 Объявляет — const VectorRegister4Double RotationDot = VectorDot4(A, B);
691 Объявляет — const VectorRegister4Double QuatRotationDirMask = VectorCompareGE(RotationDot, Zero);
692 Объявляет — const VectorRegister4Double NegativeA = VectorSubtract(Zero, A);
693 Объявляет — const VectorRegister4Double BiasTimesA = VectorSelect(QuatRotationDirMask, A, NegativeA);
694 Объявляет — const VectorRegister4Double BTimesWeight = VectorMultiply(B, Alpha);
695 Объявляет — const VectorRegister4Double UnnormalizedResult = VectorMultiplyAdd(BiasTimesA, OneMinusAlpha, BTimesWeight);
697 Возвращает UnnormalizedResult
```

<a id="sym-1222156"></a>

## VectorBiLerpQuat

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 704 · function

```
VectorRegister4Float VectorBiLerpQuat(VectorRegister4Float P00,VectorRegister4Float P10,VectorRegister4Float P01,VectorRegister4Float P11,VectorRegister4Float FracX,VectorRegister4Float FracY)
```

AST · строки 704–710

```
706 Возвращает VectorLerpQuat( VectorLerpQuat(P00, P10, FracX), VectorLerpQuat(P01, P11, FracX), FracY)
```

<a id="sym-1222157"></a>

## VectorBiLerpQuat

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 712 · function

```
VectorRegister4Double VectorBiLerpQuat(VectorRegister4Double P00,VectorRegister4Double P10,VectorRegister4Double P01,VectorRegister4Double P11,VectorRegister4Double FracX,VectorRegister4Double FracY)
```

AST · строки 712–718

```
714 Возвращает VectorLerpQuat( VectorLerpQuat(P00, P10, FracX), VectorLerpQuat(P01, P11, FracX), FracY)
```

<a id="sym-1222158"></a>

## VectorQuaternionInverse

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 723 · function

```
VectorRegister4Float VectorQuaternionInverse(VectorRegister4Float NormalizedQuat)
```

Возвращает результат VectorMultiply с аргументами GlobalVectorConstants::QINV_SIGN_MASK, NormalizedQuat. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 723–726

```
725 Возвращает VectorMultiply(GlobalVectorConstants::QINV_SIGN_MASK, NormalizedQuat)
```

<a id="sym-1222159"></a>

## VectorQuaternionInverse

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 728 · function

```
VectorRegister4Double VectorQuaternionInverse(VectorRegister4Double NormalizedQuat)
```

Возвращает результат VectorMultiply с аргументами GlobalVectorConstants::DOUBLE_QINV_SIGN_MASK, NormalizedQuat. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 728–731

```
730 Возвращает VectorMultiply(GlobalVectorConstants::DOUBLE_QINV_SIGN_MASK, NormalizedQuat)
```

<a id="sym-1222160"></a>

## VectorQuaternionRotateVector

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 741 · function

```
VectorRegister4Float VectorQuaternionRotateVector(VectorRegister4Float Quat,VectorRegister4Float VectorW0)
```

AST · строки 741–763

```
756 Объявляет — const VectorRegister4Float QW = VectorReplicate(Quat, 3);
757 Объявляет — VectorRegister4Float T = VectorCross(Quat, VectorW0);
758 Записывает в T значение VectorAdd(T, T)
759 Объявляет — const VectorRegister4Float VTemp0 = VectorMultiplyAdd(QW, T, VectorW0);
760 Объявляет — const VectorRegister4Float VTemp1 = VectorCross(Quat, T);
761 Объявляет — const VectorRegister4Float Rotated = VectorAdd(VTemp0, VTemp1);
762 Возвращает Rotated
```

<a id="sym-1222161"></a>

## VectorQuaternionRotateVector

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 765 · function

```
VectorRegister4Double VectorQuaternionRotateVector(VectorRegister4Double Quat,VectorRegister4Double VectorW0)
```

AST · строки 765–774

```
767 Объявляет — const VectorRegister4Double QW = VectorReplicate(Quat, 3);
768 Объявляет — VectorRegister4Double T = VectorCross(Quat, VectorW0);
769 Записывает в T значение VectorAdd(T, T)
770 Объявляет — const VectorRegister4Double VTemp0 = VectorMultiplyAdd(QW, T, VectorW0);
771 Объявляет — const VectorRegister4Double VTemp1 = VectorCross(Quat, T);
772 Объявляет — const VectorRegister4Double Rotated = VectorAdd(VTemp0, VTemp1);
773 Возвращает Rotated
```

<a id="sym-1222162"></a>

## VectorQuaternionInverseRotateVector

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 783 · function

```
VectorRegister4Float VectorQuaternionInverseRotateVector(VectorRegister4Float Quat,VectorRegister4Float VectorW0)
```

AST · строки 783–792

```
790 Объявляет — const VectorRegister4Float QInv = VectorQuaternionInverse(Quat);
791 Возвращает VectorQuaternionRotateVector(QInv, VectorW0)
```

<a id="sym-1222163"></a>

## VectorQuaternionInverseRotateVector

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 794 · function

```
VectorRegister4Double VectorQuaternionInverseRotateVector(VectorRegister4Double Quat,VectorRegister4Double VectorW0)
```

AST · строки 794–798

```
796 Объявляет — const VectorRegister4Double QInv = VectorQuaternionInverse(Quat);
797 Возвращает VectorQuaternionRotateVector(QInv, VectorW0)
```

<a id="sym-1222164"></a>

## VectorMultiply

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 800 · function

```
VectorRegister4Double VectorMultiply(VectorRegister4Double Vec1,VectorRegister4Float Vec2)
```

AST · строки 800–803

```
802 Возвращает VectorMultiply(Vec1, VectorRegister4Double(Vec2))
```

<a id="sym-1222165"></a>

## VectorMultiplyAdd

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 805 · function

```
VectorRegister4Double VectorMultiplyAdd(VectorRegister4Double Vec1,VectorRegister4Float Vec2,VectorRegister4Double Acc)
```

AST · строки 805–808

```
807 Возвращает VectorMultiplyAdd(Vec1, VectorRegister4Double(Vec2), Acc)
```

<a id="sym-1222166"></a>

## VectorMultiplyAdd

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 810 · function

```
VectorRegister4Double VectorMultiplyAdd(VectorRegister4Double Vec1,VectorRegister4Float Vec2,VectorRegister4Float Acc)
```

AST · строки 810–813

```
812 Возвращает VectorMultiplyAdd(Vec1, VectorRegister4Double(Vec2), VectorRegister4Double(Acc))
```

<a id="sym-1222167"></a>

## VectorSetDouble

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 815 · function

```
VectorRegister4Double VectorSetDouble(double X,double Y,double Z,double W)
```

Возвращает результат MakeVectorRegisterDouble с аргументами X, Y, Z, W. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 815–818

```
817 Возвращает MakeVectorRegisterDouble(X, Y, Z, W)
```

<a id="sym-1222168"></a>

## VectorSetDouble1

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 820 · function

```
VectorRegister4Double VectorSetDouble1(double D)
```

Возвращает результат VectorSetFloat1 с аргументами D. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 820–823

```
822 Возвращает VectorSetFloat1(D)
```

<a id="sym-1222169"></a>

## VectorStoreDouble3

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 825 · function

```
void VectorStoreDouble3(VectorRegister4Double Vec,double * Ptr)
```

Передаёт управление VectorStoreFloat3 с аргументами Vec, Ptr. Сам вызов записан как отдельная инструкция.

AST · строки 825–828

```
827 Вызывает VectorStoreFloat3(Vec, Ptr)
```

<a id="sym-1222170"></a>

## VectorStoreDouble1

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 830 · function

```
void VectorStoreDouble1(VectorRegister4Double Vec,double * Ptr)
```

Передаёт управление VectorStoreFloat1 с аргументами Vec, Ptr. Сам вызов записан как отдельная инструкция.

AST · строки 830–833

```
832 Вызывает VectorStoreFloat1(Vec, Ptr)
```

<a id="sym-1222171"></a>

## VectorSetFloat3

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 843 · function

```
VectorRegister4Float VectorSetFloat3(float X,float Y,float Z)
```

Возвращает результат MakeVectorRegisterFloat с аргументами X, Y, Z, 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 843–846

```
845 Возвращает MakeVectorRegisterFloat(X, Y, Z, 0.0f)
```

<a id="sym-1222172"></a>

## VectorSetFloat3

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 848 · function

```
VectorRegister4Double VectorSetFloat3(double X,double Y,double Z)
```

Возвращает результат MakeVectorRegisterDouble с аргументами X, Y, Z, 0.0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 848–851

```
850 Возвращает MakeVectorRegisterDouble(X, Y, Z, 0.0)
```

<a id="sym-1222173"></a>

## VectorSetDouble3

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 853 · function

```
VectorRegister4Double VectorSetDouble3(double X,double Y,double Z)
```

Возвращает результат VectorSetFloat3 с аргументами X, Y, Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 853–856

```
855 Возвращает VectorSetFloat3(X, Y, Z)
```

<a id="sym-1222174"></a>

## VectorSet

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 867 · function

```
VectorRegister4Float VectorSet(float X,float Y,float Z,float W)
```

Возвращает результат MakeVectorRegisterFloat с аргументами X, Y, Z, W. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 867–870

```
869 Возвращает MakeVectorRegisterFloat(X, Y, Z, W)
```

<a id="sym-1222175"></a>

## VectorSet

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 872 · function

```
VectorRegister4Double VectorSet(double X,double Y,double Z,double W)
```

Возвращает результат MakeVectorRegisterDouble с аргументами X, Y, Z, W. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 872–875

```
874 Возвращает MakeVectorRegisterDouble(X, Y, Z, W)
```

<a id="sym-1222176"></a>

## VectorSet

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 878 · function

```
VectorRegister4Float VectorSet(uint32 X,uint32 Y,uint32 Z,uint32 W)
```

AST · строки 878–881

```
880 Возвращает VectorSet(float(X), float(Y), float(Z), float(W))
```

<a id="sym-1222177"></a>

## VectorFractional

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 883 · function

```
VectorRegister4Float VectorFractional(VectorRegister4Float Vec)
```

AST · строки 883–886

```
885 Возвращает VectorSubtract(Vec, VectorTruncate(Vec))
```

<a id="sym-1222178"></a>

## VectorFractional

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 888 · function

```
VectorRegister4Double VectorFractional(VectorRegister4Double Vec)
```

AST · строки 888–891

```
890 Возвращает VectorSubtract(Vec, VectorTruncate(Vec))
```

<a id="sym-1222179"></a>

## VectorQuaternionMultiply

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 894 · function

```
void VectorQuaternionMultiply(FQuat4f * RESTRICT Result,const FQuat4f * RESTRICT Quat1,const FQuat4f * RESTRICT Quat2)
```

Границы Ctags · строки 894–900

```
896 Объявляет — const VectorRegister4Float Q1 = VectorLoadAligned(Quat1);
897 Объявляет — const VectorRegister4Float Q2 = VectorLoadAligned(Quat2);
898 Объявляет — const VectorRegister4Float QResult = VectorQuaternionMultiply2(Q1, Q2);
899 Вызывает VectorStoreAligned(QResult, Result)
```

<a id="sym-1222180"></a>

## VectorQuaternionMultiply

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 902 · function

```
void VectorQuaternionMultiply(FQuat4d * RESTRICT Result,const FQuat4d * RESTRICT Quat1,const FQuat4d * RESTRICT Quat2)
```

Границы Ctags · строки 902–910

```
906 Объявляет — const VectorRegister4Double Q1 = VectorLoadAligned(Quat1);
907 Объявляет — const VectorRegister4Double Q2 = VectorLoadAligned(Quat2);
908 Объявляет — const VectorRegister4Double QResult = VectorQuaternionMultiply2(Q1, Q2);
909 Вызывает VectorStoreAligned(QResult, Result)
```

<a id="sym-1222181"></a>

## appCountTrailingZeros

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 921 · function

```
uint32 appCountTrailingZeros(uint32 Value)
```

AST · строки 921–930

```
923 Если (Value == 0)
925   Возвращает 32
927 Объявляет — unsigned long BitIndex;
928 Вызывает _BitScanForward(&BitIndex, Value)
929 Возвращает BitIndex
```

<a id="sym-1222182"></a>

## appCountTrailingZeros

Source/Runtime/Core/Public/Math/UnrealMathVectorCommon.h.inl, строка 932 · function

```
uint32 appCountTrailingZeros(uint32 Value)
```

AST · строки 932–939

```
934 Если (Value == 0)
936   Возвращает 32
938 Возвращает __builtin_ffs(Value) - 1
```

<a id="sym-1222183"></a>

## MakeVectorRegisterDoubleConstant

Source/Runtime/Core/Public/Math/UnrealMathVectorConstants.h.inl, строка 17 · function

```
VectorRegister4Double MakeVectorRegisterDoubleConstant(VectorRegister2Double XY,VectorRegister2Double ZW)
```

Возвращает результат VectorRegister4Double с аргументами XY, ZW, VectorRegisterConstInit{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает VectorRegister4Double(XY, ZW, VectorRegisterConstInit{})
```

<a id="sym-1222184"></a>

## MakeVectorRegisterDoubleConstant

Source/Runtime/Core/Public/Math/UnrealMathVectorConstants.h.inl, строка 22 · function

```
VectorRegister4Double MakeVectorRegisterDoubleConstant(double X,double Y,double Z,double W)
```

AST · строки 22–26

```
24 Возвращает MakeVectorRegisterDoubleConstant(MakeVectorRegister2DoubleConstant(X, Y), MakeVectorRegister2DoubleConstant(Z, W))
```

<a id="sym-1222185"></a>

## MakeVectorRegisterConstant

Source/Runtime/Core/Public/Math/UnrealMathVectorConstants.h.inl, строка 28 · function

```
VectorRegister4Float MakeVectorRegisterConstant(float X,float Y,float Z,float W)
```

Возвращает результат MakeVectorRegisterFloatConstant с аргументами X, Y, Z, W. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает MakeVectorRegisterFloatConstant(X, Y, Z, W)
```

<a id="sym-1222186"></a>

## MakeVectorRegisterConstant

Source/Runtime/Core/Public/Math/UnrealMathVectorConstants.h.inl, строка 33 · function

```
VectorRegister4Double MakeVectorRegisterConstant(double X,double Y,double Z,double W)
```

Возвращает результат MakeVectorRegisterDoubleConstant с аргументами X, Y, Z, W. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает MakeVectorRegisterDoubleConstant(X, Y, Z, W)
```

<a id="sym-1222187"></a>

## GlobalVectorConstants::XYZMask

Source/Runtime/Core/Public/Math/UnrealMathVectorConstants.h.inl, строка 101 · function

```
VectorRegister4Float GlobalVectorConstants::XYZMask()
```

AST · строки 101–101

```
101 Возвращает MakeVectorRegisterFloatMask( ~uint32(0), ~uint32(0), ~uint32(0), uint32(0))
```

<a id="sym-1222188"></a>

## GlobalVectorConstants::DoubleXYZMask

Source/Runtime/Core/Public/Math/UnrealMathVectorConstants.h.inl, строка 102 · function

```
VectorRegister4Double GlobalVectorConstants::DoubleXYZMask()
```

AST · строки 102–102

```
102 Возвращает MakeVectorRegisterDoubleMask(~uint64(0), ~uint64(0), ~uint64(0), uint64(0))
```

<a id="sym-1222189"></a>

## GlobalVectorConstants::SignBit

Source/Runtime/Core/Public/Math/UnrealMathVectorConstants.h.inl, строка 105 · function

```
VectorRegister4Float GlobalVectorConstants::SignBit()
```

Возвращает результат MakeVectorRegisterFloatMask с аргументами  0x80000000, 0x80000000, 0x80000000, 0x80000000. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–105

```
105 Возвращает MakeVectorRegisterFloatMask( 0x80000000, 0x80000000, 0x80000000, 0x80000000)
```

<a id="sym-1222190"></a>

## GlobalVectorConstants::SignMask

Source/Runtime/Core/Public/Math/UnrealMathVectorConstants.h.inl, строка 106 · function

```
VectorRegister4Float GlobalVectorConstants::SignMask()
```

Возвращает результат MakeVectorRegisterFloatMask с аргументами ~0x80000000, ~0x80000000, ~0x80000000, ~0x80000000. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–106

```
106 Возвращает MakeVectorRegisterFloatMask(~0x80000000, ~0x80000000, ~0x80000000, ~0x80000000)
```

<a id="sym-1222191"></a>

## GlobalVectorConstants::AllMask

Source/Runtime/Core/Public/Math/UnrealMathVectorConstants.h.inl, строка 111 · function

```
VectorRegister4Float GlobalVectorConstants::AllMask()
```

AST · строки 111–111

```
111 Возвращает MakeVectorRegisterFloatMask( ~uint32(0), ~uint32(0), ~uint32(0), ~uint32(0))
```

<a id="sym-1222192"></a>

## GlobalVectorConstants::DoubleAllMask

Source/Runtime/Core/Public/Math/UnrealMathVectorConstants.h.inl, строка 112 · function

```
VectorRegister4Double GlobalVectorConstants::DoubleAllMask()
```

AST · строки 112–112

```
112 Возвращает MakeVectorRegisterDoubleMask( ~uint64(0), ~uint64(0), ~uint64(0), ~uint64(0))
```

<a id="sym-1222193"></a>

## GlobalVectorConstants::DoubleSignBit

Source/Runtime/Core/Public/Math/UnrealMathVectorConstants.h.inl, строка 114 · function

```
VectorRegister4Double GlobalVectorConstants::DoubleSignBit()
```

AST · строки 114–114

```
114 Возвращает MakeVectorRegisterDoubleMask(uint64(1) << 63, uint64(1) << 63, uint64(1) << 63, uint64(1) << 63)
```

<a id="sym-1222194"></a>

## GlobalVectorConstants::DoubleSignMask

Source/Runtime/Core/Public/Math/UnrealMathVectorConstants.h.inl, строка 115 · function

```
VectorRegister4Double GlobalVectorConstants::DoubleSignMask()
```

AST · строки 115–115

```
115 Возвращает MakeVectorRegisterDoubleMask(~(uint64(1) << 63), ~(uint64(1) << 63), ~(uint64(1) << 63), ~(uint64(1) << 63))
```

<a id="sym-1222195"></a>

## GlobalVectorConstants::FloatInfinity

Source/Runtime/Core/Public/Math/UnrealMathVectorConstants.h.inl, строка 118 · function

```
VectorRegister4Float GlobalVectorConstants::FloatInfinity()
```

AST · строки 118–118

```
118 Возвращает MakeVectorRegisterFloatMask((uint32)0x7F800000, (uint32)0x7F800000, (uint32)0x7F800000, (uint32)0x7F800000)
```

<a id="sym-1222196"></a>

## GlobalVectorConstants::DoubleInfinity

Source/Runtime/Core/Public/Math/UnrealMathVectorConstants.h.inl, строка 119 · function

```
VectorRegister4Double GlobalVectorConstants::DoubleInfinity()
```

AST · строки 119–119

```
119 Возвращает MakeVectorRegisterDoubleMask((uint64)0x7FF0000000000000, (uint64)0x7FF0000000000000, (uint64)0x7FF0000000000000, (uint64)0x7FF0000000000000)
```

<a id="sym-1222197"></a>

## GlobalVectorConstants::FloatAlmostTwo

Source/Runtime/Core/Public/Math/UnrealMathVectorConstants.h.inl, строка 153 · function

```
VectorRegister4Float GlobalVectorConstants::FloatAlmostTwo()
```

Возвращает результат MakeVectorRegisterFloatMask с аргументами AlmostTwoBits, AlmostTwoBits, AlmostTwoBits, AlmostTwoBits. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–153

```
153 Возвращает MakeVectorRegisterFloatMask(AlmostTwoBits, AlmostTwoBits, AlmostTwoBits, AlmostTwoBits)
```

<a id="sym-1222198"></a>

## GlobalVectorConstants::DoubleAlmostTwo

Source/Runtime/Core/Public/Math/UnrealMathVectorConstants.h.inl, строка 157 · function

```
VectorRegister4Double GlobalVectorConstants::DoubleAlmostTwo()
```

Возвращает результат MakeVectorRegisterDoubleMask с аргументами DoubleAlmostTwoBits, DoubleAlmostTwoBits, DoubleAlmostTwoBits, DoubleAlmostTwoBits. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–157

```
157 Возвращает MakeVectorRegisterDoubleMask(DoubleAlmostTwoBits, DoubleAlmostTwoBits, DoubleAlmostTwoBits, DoubleAlmostTwoBits)
```

<a id="sym-1222199"></a>

## UE4::SSE::InvSqrt

Source/Runtime/Core/Public/Math/UnrealPlatformMathSSE.h, строка 24 · function

```
float UE4::SSE::InvSqrt(float InValue)
```

AST · строки 24–33

```
26 Объявляет — const __m128 One = _mm_set_ss(1.0f);
27 Объявляет — const __m128 Y0 = _mm_set_ss(InValue);
28 Объявляет — const __m128 X0 = _mm_sqrt_ss(Y0);
29 Объявляет — const __m128 R0 = _mm_div_ss(One, X0);
30 Объявляет — float temp;
31 Вызывает _mm_store_ss(&temp, R0)
32 Возвращает temp
```

<a id="sym-1222200"></a>

## UE4::SSE::InvSqrt

Source/Runtime/Core/Public/Math/UnrealPlatformMathSSE.h, строка 35 · function

```
double UE4::SSE::InvSqrt(double InValue)
```

AST · строки 35–44

```
37 Объявляет — const __m128d One = _mm_set_sd(1.0);
38 Объявляет — const __m128d Y0 = _mm_set_sd(InValue);
39 Объявляет — const __m128d X0 = _mm_sqrt_sd(One, Y0);
40 Объявляет — const __m128d R0 = _mm_div_sd(One, X0);
41 Объявляет — double temp;
42 Вызывает _mm_store_sd(&temp, R0)
43 Возвращает temp
```

<a id="sym-1222201"></a>

## UE4::SSE::InvSqrtEst

Source/Runtime/Core/Public/Math/UnrealPlatformMathSSE.h, строка 46 · function

```
float UE4::SSE::InvSqrtEst(float F)
```

AST · строки 46–64

```
49 Объявляет — const __m128 fOneHalf = _mm_set_ss(0.5f);
50 Объявляет — __m128 Y0, X0, X1, FOver2;
51 Объявляет — float temp;
53 Записывает в Y0 значение _mm_set_ss(F)
54 Записывает в X0 значение _mm_rsqrt_ss(Y0)
55 Записывает в FOver2 значение _mm_mul_ss(Y0, fOneHalf)
58 Записывает в X1 значение _mm_mul_ss(X0, X0)
59 Записывает в X1 значение _mm_sub_ss(fOneHalf, _mm_mul_ss(FOver2, X1))
60 Записывает в X1 значение _mm_add_ss(X0, _mm_mul_ss(X0, X1))
62 Вызывает _mm_store_ss(&temp, X1)
63 Возвращает temp
```

<a id="sym-1222202"></a>

## UE4::SSE::InvSqrtEst

Source/Runtime/Core/Public/Math/UnrealPlatformMathSSE.h, строка 66 · function

```
double UE4::SSE::InvSqrtEst(double InValue)
```

Возвращает результат InvSqrt с аргументами InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает InvSqrt(InValue)
```

<a id="sym-1222203"></a>

## UE4::SSE::TruncToInt32

Source/Runtime/Core/Public/Math/UnrealPlatformMathSSE.h, строка 71 · function

```
int32 UE4::SSE::TruncToInt32(float F)
```

AST · строки 71–74

```
73 Возвращает _mm_cvtt_ss2si(_mm_set_ss(F))
```

<a id="sym-1222204"></a>

## UE4::SSE::TruncToInt32

Source/Runtime/Core/Public/Math/UnrealPlatformMathSSE.h, строка 76 · function

```
int32 UE4::SSE::TruncToInt32(double InValue)
```

AST · строки 76–79

```
78 Возвращает _mm_cvttsd_si32(_mm_set_sd(InValue))
```

<a id="sym-1222205"></a>

## UE4::SSE::TruncToInt64

Source/Runtime/Core/Public/Math/UnrealPlatformMathSSE.h, строка 81 · function

```
int64 UE4::SSE::TruncToInt64(double InValue)
```

AST · строки 81–84

```
83 Возвращает _mm_cvttsd_si64(_mm_set_sd(InValue))
```

<a id="sym-1222206"></a>

## UE4::SSE::FloorToInt32

Source/Runtime/Core/Public/Math/UnrealPlatformMathSSE.h, строка 86 · function

```
int32 UE4::SSE::FloorToInt32(float F)
```

AST · строки 86–91

```
90 Возвращает _mm_cvt_ss2si(_mm_set_ss(F + F - 0.5f)) >> 1
```

<a id="sym-1222207"></a>

## UE4::SSE::FloorToInt32

Source/Runtime/Core/Public/Math/UnrealPlatformMathSSE.h, строка 93 · function

```
int32 UE4::SSE::FloorToInt32(double InValue)
```

AST · строки 93–96

```
95 Возвращает _mm_cvtsd_si32(_mm_set_sd(InValue + InValue - 0.5)) >> 1
```

<a id="sym-1222208"></a>

## UE4::SSE::FloorToInt64

Source/Runtime/Core/Public/Math/UnrealPlatformMathSSE.h, строка 98 · function

```
int64 UE4::SSE::FloorToInt64(double InValue)
```

AST · строки 98–101

```
100 Возвращает _mm_cvtsd_si64(_mm_set_sd(InValue + InValue - 0.5)) >> 1
```

<a id="sym-1222209"></a>

## UE4::SSE::RoundToInt32

Source/Runtime/Core/Public/Math/UnrealPlatformMathSSE.h, строка 103 · function

```
int32 UE4::SSE::RoundToInt32(float F)
```

AST · строки 103–111

```
110 Возвращает _mm_cvt_ss2si(_mm_set_ss(F + F + 0.5f)) >> 1
```

<a id="sym-1222210"></a>

## UE4::SSE::RoundToInt32

Source/Runtime/Core/Public/Math/UnrealPlatformMathSSE.h, строка 113 · function

```
int32 UE4::SSE::RoundToInt32(double InValue)
```

AST · строки 113–116

```
115 Возвращает _mm_cvtsd_si32(_mm_set_sd(InValue + InValue + 0.5)) >> 1
```

<a id="sym-1222211"></a>

## UE4::SSE::RoundToInt64

Source/Runtime/Core/Public/Math/UnrealPlatformMathSSE.h, строка 118 · function

```
int64 UE4::SSE::RoundToInt64(double InValue)
```

AST · строки 118–121

```
120 Возвращает _mm_cvtsd_si64(_mm_set_sd(InValue + InValue + 0.5)) >> 1
```

<a id="sym-1222212"></a>

## UE4::SSE::CeilToInt32

Source/Runtime/Core/Public/Math/UnrealPlatformMathSSE.h, строка 123 · function

```
int32 UE4::SSE::CeilToInt32(float F)
```

AST · строки 123–128

```
127 Возвращает -(_mm_cvt_ss2si(_mm_set_ss(-0.5f - (F + F))) >> 1)
```

<a id="sym-1222213"></a>

## UE4::SSE::CeilToInt32

Source/Runtime/Core/Public/Math/UnrealPlatformMathSSE.h, строка 130 · function

```
int32 UE4::SSE::CeilToInt32(double InValue)
```

AST · строки 130–133

```
132 Возвращает -(_mm_cvtsd_si32(_mm_set_sd(-0.5 - (InValue + InValue))) >> 1)
```

<a id="sym-1222214"></a>

## UE4::SSE::CeilToInt64

Source/Runtime/Core/Public/Math/UnrealPlatformMathSSE.h, строка 135 · function

```
int64 UE4::SSE::CeilToInt64(double InValue)
```

AST · строки 135–138

```
137 Возвращает -(_mm_cvtsd_si64(_mm_set_sd(-0.5 - (InValue + InValue))) >> 1)
```

<a id="sym-1222215"></a>

## UE4::SSE::FloatToHalf

Source/Runtime/Core/Public/Math/UnrealPlatformMathSSE.h, строка 142 · function

```
__m128i UE4::SSE::FloatToHalf(__m128 f)
```

AST · строки 142–194

```
144 Объявляет — const __m128 mask_sign = _mm_set1_ps(-0.0f);
145 Объявляет — const __m128i c_f16max = _mm_set1_epi32((127 + 16) << 23);
146 Объявляет — const __m128i c_nanbit = _mm_set1_epi32(0x200);
147 Объявляет — const __m128i c_nanlobits = _mm_set1_epi32(0x1ff);
148 Объявляет — const __m128i c_infty_as_fp16 = _mm_set1_epi32(0x7c00);
149 Объявляет — const __m128i c_min_normal = _mm_set1_epi32((127 - 14) << 23);
150 Объявляет — const __m128i c_subnorm_magic = _mm_set1_epi32(((127 - 15) + (23 - 10) + 1) << 23);
151 Объявляет — const __m128i c_normal_bias = _mm_set1_epi32(0xfff - ((127 - 15) << 23));
154 Объявляет — __m128 justsign = _mm_and_ps( f , mask_sign );
156 Объявляет — __m128 absf = _mm_andnot_ps(mask_sign, f);
157 Объявляет — __m128i absf_int = _mm_castps_si128(absf);
158 Объявляет — __m128 b_isnan = _mm_cmpunord_ps(absf, absf);
159 Объявляет — __m128i b_isregular = _mm_cmpgt_epi32(c_f16max, absf_int);
160 Объявляет — __m128i nan_payload = _mm_and_si128(_mm_srli_epi32(absf_int, 13), c_nanlobits);
161 Объявляет — __m128i nan_quiet = _mm_or_si128(nan_payload, c_nanbit);
162 Объявляет — __m128i nanfinal = _mm_and_si128(_mm_castps_si128(b_isnan), nan_quiet);
163 Объявляет — __m128i inf_or_nan = _mm_or_si128(nanfinal, c_infty_as_fp16);
165 Объявляет — __m128i b_issub = _mm_cmpgt_epi32(c_min_normal, absf_int);
168 Объявляет — __m128 subnorm1 = _mm_add_ps( absf , __m128(_mm_castsi128_ps(c_subnorm_magic)) );
169 Объявляет — __m128i subnorm2 = _mm_sub_epi32(_mm_castps_si128(subnorm1), c_subnorm_magic);
172 Объявляет — __m128i mantoddbit = _mm_slli_epi32(absf_int, 31 - 13);
173 Объявляет — __m128i mantodd = _mm_srai_epi32(mantoddbit, 31);
175 Объявляет — __m128i round1 = _mm_add_epi32(absf_int, c_normal_bias);
176 Объявляет — __m128i round2 = _mm_sub_epi32(round1, mantodd);
177 Объявляет — __m128i normal = _mm_srli_epi32(round2, 13);
180 Объявляет — __m128i nonspecial = _mm_or_si128(_mm_and_si128(subnorm2, b_issub), _mm_andnot_si128(b_issub, normal));
183 Объявляет — __m128i joined = _mm_or_si128(_mm_and_si128(nonspecial, b_isregular), _mm_andnot_si128(b_isregular, inf_or_nan));
185 Объявляет — __m128i sign_shift = _mm_srai_epi32(_mm_castps_si128(justsign), 16);
186 Объявляет — __m128i rgba_half32 = _mm_or_si128(joined, sign_shift);
191 Объявляет — __m128i four_halfs_u64 = _mm_packs_epi32(rgba_half32, rgba_half32);
193 Возвращает four_halfs_u64
```

<a id="sym-1222216"></a>

## UE4::SSE::HalfToFloat

Source/Runtime/Core/Public/Math/UnrealPlatformMathSSE.h, строка 197 · function

```
__m128 UE4::SSE::HalfToFloat(__m128i four_halfs_u64)
```

AST · строки 197–223

```
199 Объявляет — __m128i rgba_half32 = _mm_unpacklo_epi16(four_halfs_u64, _mm_setzero_si128());
201 Объявляет — const __m128i mask_nosign = _mm_set1_epi32(0x7fff);
202 Объявляет — const __m128 magic_mult = _mm_castsi128_ps(_mm_set1_epi32((254 - 15) << 23));
203 Объявляет — const __m128i was_infnan = _mm_set1_epi32(0x7bff);
204 Объявляет — const __m128 exp_infnan = _mm_castsi128_ps(_mm_set1_epi32(255 << 23));
205 Объявляет — const __m128i was_nan = _mm_set1_epi32(0x7c00);
206 Объявляет — const __m128i nan_quiet = _mm_set1_epi32(1 << 22);
208 Объявляет — __m128i expmant = _mm_and_si128(mask_nosign, rgba_half32);
209 Объявляет — __m128i justsign = _mm_xor_si128(rgba_half32, expmant);
210 Объявляет — __m128i shifted = _mm_slli_epi32(expmant, 13);
211 Объявляет — __m128 scaled = _mm_mul_ps(_mm_castsi128_ps(shifted), magic_mult);
212 Объявляет — __m128i b_wasinfnan = _mm_cmpgt_epi32(expmant, was_infnan);
213 Объявляет — __m128i sign = _mm_slli_epi32(justsign, 16);
214 Объявляет — __m128 infnanexp = _mm_and_ps(_mm_castsi128_ps(b_wasinfnan), exp_infnan);
215 Объявляет — __m128i b_wasnan = _mm_cmpgt_epi32(expmant, was_nan);
216 Объявляет — __m128i nanquiet = _mm_and_si128(b_wasnan, nan_quiet);
217 Объявляет — __m128 infnandone = _mm_or_ps(infnanexp, _mm_castsi128_ps(nanquiet));
219 Объявляет — __m128 sign_inf = _mm_or_ps(_mm_castsi128_ps(sign), infnandone);
220 Объявляет — __m128 result = _mm_or_ps(scaled, sign_inf);
222 Возвращает result
```

<a id="sym-1222217"></a>

## TUnrealPlatformMathSSEBase::TruncToInt32

Source/Runtime/Core/Public/Math/UnrealPlatformMathSSE.h, строка 231 · function

```
int32 TUnrealPlatformMathSSEBase::TruncToInt32(T F)
```

Возвращает результат UE4::SSE::TruncToInt32 с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–234

```
233 Возвращает UE4::SSE::TruncToInt32(F)
```

<a id="sym-1222218"></a>

## TUnrealPlatformMathSSEBase::TruncToInt64

Source/Runtime/Core/Public/Math/UnrealPlatformMathSSE.h, строка 236 · function

```
int64 TUnrealPlatformMathSSEBase::TruncToInt64(double F)
```

Возвращает результат UE4::SSE::TruncToInt64 с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–239

```
238 Возвращает UE4::SSE::TruncToInt64(F)
```

<a id="sym-1222219"></a>

## TUnrealPlatformMathSSEBase::RoundToInt32

Source/Runtime/Core/Public/Math/UnrealPlatformMathSSE.h, строка 242 · function

```
int32 TUnrealPlatformMathSSEBase::RoundToInt32(T F)
```

Возвращает результат UE4::SSE::RoundToInt32 с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–245

```
244 Возвращает UE4::SSE::RoundToInt32(F)
```

<a id="sym-1222220"></a>

## TUnrealPlatformMathSSEBase::RoundToInt64

Source/Runtime/Core/Public/Math/UnrealPlatformMathSSE.h, строка 247 · function

```
int64 TUnrealPlatformMathSSEBase::RoundToInt64(double F)
```

Возвращает результат UE4::SSE::RoundToInt64 с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–250

```
249 Возвращает UE4::SSE::RoundToInt64(F)
```

<a id="sym-1222221"></a>

## TUnrealPlatformMathSSEBase::FloorToInt32

Source/Runtime/Core/Public/Math/UnrealPlatformMathSSE.h, строка 253 · function

```
int32 TUnrealPlatformMathSSEBase::FloorToInt32(T F)
```

Возвращает результат UE4::SSE::FloorToInt32 с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 253–256

```
255 Возвращает UE4::SSE::FloorToInt32(F)
```

<a id="sym-1222222"></a>

## TUnrealPlatformMathSSEBase::FloorToInt64

Source/Runtime/Core/Public/Math/UnrealPlatformMathSSE.h, строка 258 · function

```
int64 TUnrealPlatformMathSSEBase::FloorToInt64(double F)
```

Возвращает результат UE4::SSE::FloorToInt64 с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–261

```
260 Возвращает UE4::SSE::FloorToInt64(F)
```

<a id="sym-1222223"></a>

## TUnrealPlatformMathSSEBase::CeilToInt32

Source/Runtime/Core/Public/Math/UnrealPlatformMathSSE.h, строка 264 · function

```
int32 TUnrealPlatformMathSSEBase::CeilToInt32(T F)
```

Возвращает результат UE4::SSE::CeilToInt32 с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–267

```
266 Возвращает UE4::SSE::CeilToInt32(F)
```

<a id="sym-1222224"></a>

## TUnrealPlatformMathSSEBase::CeilToInt64

Source/Runtime/Core/Public/Math/UnrealPlatformMathSSE.h, строка 269 · function

```
int64 TUnrealPlatformMathSSEBase::CeilToInt64(double F)
```

Возвращает результат UE4::SSE::CeilToInt64 с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 269–272

```
271 Возвращает UE4::SSE::CeilToInt64(F)
```

<a id="sym-1222225"></a>

## TUnrealPlatformMathSSEBase::TruncToInt

Source/Runtime/Core/Public/Math/UnrealPlatformMathSSE.h, строка 278 · function

```
int32 TUnrealPlatformMathSSEBase::TruncToInt(float F)
```

Возвращает результат TruncToInt32 с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–278

```
278 Возвращает TruncToInt32(F)
```

<a id="sym-1222226"></a>

## TUnrealPlatformMathSSEBase::TruncToInt

Source/Runtime/Core/Public/Math/UnrealPlatformMathSSE.h, строка 279 · function

```
int64 TUnrealPlatformMathSSEBase::TruncToInt(double F)
```

Возвращает результат TruncToInt64 с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–279

```
279 Возвращает TruncToInt64(F)
```

<a id="sym-1222227"></a>

## TUnrealPlatformMathSSEBase::FloorToInt

Source/Runtime/Core/Public/Math/UnrealPlatformMathSSE.h, строка 280 · function

```
int32 TUnrealPlatformMathSSEBase::FloorToInt(float F)
```

Возвращает результат FloorToInt32 с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 280–280

```
280 Возвращает FloorToInt32(F)
```

<a id="sym-1222228"></a>

## TUnrealPlatformMathSSEBase::FloorToInt

Source/Runtime/Core/Public/Math/UnrealPlatformMathSSE.h, строка 281 · function

```
int64 TUnrealPlatformMathSSEBase::FloorToInt(double F)
```

Возвращает результат FloorToInt64 с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–281

```
281 Возвращает FloorToInt64(F)
```

<a id="sym-1222229"></a>

## TUnrealPlatformMathSSEBase::RoundToInt

Source/Runtime/Core/Public/Math/UnrealPlatformMathSSE.h, строка 282 · function

```
int32 TUnrealPlatformMathSSEBase::RoundToInt(float F)
```

Возвращает результат RoundToInt32 с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 282–282

```
282 Возвращает RoundToInt32(F)
```

<a id="sym-1222230"></a>

## TUnrealPlatformMathSSEBase::RoundToInt

Source/Runtime/Core/Public/Math/UnrealPlatformMathSSE.h, строка 283 · function

```
int64 TUnrealPlatformMathSSEBase::RoundToInt(double F)
```

Возвращает результат RoundToInt64 с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–283

```
283 Возвращает RoundToInt64(F)
```

<a id="sym-1222231"></a>

## TUnrealPlatformMathSSEBase::CeilToInt

Source/Runtime/Core/Public/Math/UnrealPlatformMathSSE.h, строка 284 · function

```
int32 TUnrealPlatformMathSSEBase::CeilToInt(float F)
```

Возвращает результат CeilToInt32 с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–284

```
284 Возвращает CeilToInt32(F)
```

<a id="sym-1222232"></a>

## TUnrealPlatformMathSSEBase::CeilToInt

Source/Runtime/Core/Public/Math/UnrealPlatformMathSSE.h, строка 285 · function

```
int64 TUnrealPlatformMathSSEBase::CeilToInt(double F)
```

Возвращает результат CeilToInt64 с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 285–285

```
285 Возвращает CeilToInt64(F)
```

<a id="sym-1222233"></a>

## TUnrealPlatformMathSSEBase::InvSqrt

Source/Runtime/Core/Public/Math/UnrealPlatformMathSSE.h, строка 289 · function

```
T TUnrealPlatformMathSSEBase::InvSqrt(T F)
```

Возвращает результат UE4::SSE::InvSqrt с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 289–292

```
291 Возвращает UE4::SSE::InvSqrt(F)
```

<a id="sym-1222234"></a>

## TUnrealPlatformMathSSEBase::InvSqrtEst

Source/Runtime/Core/Public/Math/UnrealPlatformMathSSE.h, строка 295 · function

```
T TUnrealPlatformMathSSEBase::InvSqrtEst(T F)
```

Возвращает результат UE4::SSE::InvSqrtEst с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 295–298

```
297 Возвращает UE4::SSE::InvSqrtEst(F)
```

<a id="sym-1222235"></a>

## TUnrealPlatformMathSSEBase::VectorStoreHalf

Source/Runtime/Core/Public/Math/UnrealPlatformMathSSE.h, строка 300 · function

```
void TUnrealPlatformMathSSEBase::VectorStoreHalf(uint16 * RESTRICT Dst,const float * RESTRICT Src)
```

Границы Ctags · строки 300–303

```
302 Вызывает _mm_storeu_si64((__m128i*)Dst, UE4::SSE::FloatToHalf(_mm_loadu_ps(Src)))
```

<a id="sym-1222236"></a>

## TUnrealPlatformMathSSEBase::VectorLoadHalf

Source/Runtime/Core/Public/Math/UnrealPlatformMathSSE.h, строка 305 · function

```
void TUnrealPlatformMathSSEBase::VectorLoadHalf(float * RESTRICT Dst,const uint16 * RESTRICT Src)
```

AST · строки 305–308

```
307 Вызывает _mm_storeu_ps(Dst, UE4::SSE::HalfToFloat(_mm_loadu_si64((__m128i*)Src)))
```

<a id="sym-1222237"></a>

## UE4::SSE4::TruncToFloat

Source/Runtime/Core/Public/Math/UnrealPlatformMathSSE4.h, строка 22 · function

```
UE_FORCEINLINE_HINT float UE4::SSE4::TruncToFloat(float F)
```

AST · строки 22–25

```
24 Возвращает _mm_cvtss_f32(_mm_round_ps(_mm_set_ss(F), 3))
```

<a id="sym-1222238"></a>

## UE4::SSE4::TruncToDouble

Source/Runtime/Core/Public/Math/UnrealPlatformMathSSE4.h, строка 27 · function

```
UE_FORCEINLINE_HINT double UE4::SSE4::TruncToDouble(double F)
```

AST · строки 27–30

```
29 Возвращает _mm_cvtsd_f64(_mm_round_pd(_mm_set_sd(F), 3))
```

<a id="sym-1222239"></a>

## UE4::SSE4::FloorToFloat

Source/Runtime/Core/Public/Math/UnrealPlatformMathSSE4.h, строка 32 · function

```
UE_FORCEINLINE_HINT float UE4::SSE4::FloorToFloat(float F)
```

AST · строки 32–35

```
34 Возвращает _mm_cvtss_f32(_mm_floor_ps(_mm_set_ss(F)))
```

<a id="sym-1222240"></a>

## UE4::SSE4::FloorToDouble

Source/Runtime/Core/Public/Math/UnrealPlatformMathSSE4.h, строка 37 · function

```
UE_FORCEINLINE_HINT double UE4::SSE4::FloorToDouble(double F)
```

AST · строки 37–40

```
39 Возвращает _mm_cvtsd_f64(_mm_floor_pd(_mm_set_sd(F)))
```

<a id="sym-1222241"></a>

## UE4::SSE4::RoundToFloat

Source/Runtime/Core/Public/Math/UnrealPlatformMathSSE4.h, строка 42 · function

```
UE_FORCEINLINE_HINT float UE4::SSE4::RoundToFloat(float F)
```

Возвращает результат FloorToFloat с аргументами F + 0.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает FloorToFloat(F + 0.5f)
```

<a id="sym-1222242"></a>

## UE4::SSE4::RoundToDouble

Source/Runtime/Core/Public/Math/UnrealPlatformMathSSE4.h, строка 47 · function

```
UE_FORCEINLINE_HINT double UE4::SSE4::RoundToDouble(double F)
```

Возвращает результат FloorToDouble с аргументами F + 0.5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает FloorToDouble(F + 0.5)
```

<a id="sym-1222243"></a>

## UE4::SSE4::CeilToFloat

Source/Runtime/Core/Public/Math/UnrealPlatformMathSSE4.h, строка 52 · function

```
UE_FORCEINLINE_HINT float UE4::SSE4::CeilToFloat(float F)
```

AST · строки 52–55

```
54 Возвращает _mm_cvtss_f32(_mm_ceil_ps(_mm_set_ss(F)))
```

<a id="sym-1222244"></a>

## UE4::SSE4::CeilToDouble

Source/Runtime/Core/Public/Math/UnrealPlatformMathSSE4.h, строка 57 · function

```
UE_FORCEINLINE_HINT double UE4::SSE4::CeilToDouble(double F)
```

AST · строки 57–60

```
59 Возвращает _mm_cvtsd_f64(_mm_ceil_pd(_mm_set_sd(F)))
```

<a id="sym-1222245"></a>

## TUnrealPlatformMathSSE4Base::TruncToFloat

Source/Runtime/Core/Public/Math/UnrealPlatformMathSSE4.h, строка 75 · function

```
UE_FORCEINLINE_HINT float TUnrealPlatformMathSSE4Base::TruncToFloat(float F)
```

Возвращает результат UE4::SSE4::TruncToFloat с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает UE4::SSE4::TruncToFloat(F)
```

<a id="sym-1222246"></a>

## TUnrealPlatformMathSSE4Base::TruncToDouble

Source/Runtime/Core/Public/Math/UnrealPlatformMathSSE4.h, строка 80 · function

```
UE_FORCEINLINE_HINT double TUnrealPlatformMathSSE4Base::TruncToDouble(double F)
```

Возвращает результат UE4::SSE4::TruncToDouble с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает UE4::SSE4::TruncToDouble(F)
```

<a id="sym-1222247"></a>

## TUnrealPlatformMathSSE4Base::RoundToFloat

Source/Runtime/Core/Public/Math/UnrealPlatformMathSSE4.h, строка 87 · function

```
UE_FORCEINLINE_HINT float TUnrealPlatformMathSSE4Base::RoundToFloat(float F)
```

Возвращает результат UE4::SSE4::RoundToFloat с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает UE4::SSE4::RoundToFloat(F)
```

<a id="sym-1222248"></a>

## TUnrealPlatformMathSSE4Base::RoundToDouble

Source/Runtime/Core/Public/Math/UnrealPlatformMathSSE4.h, строка 92 · function

```
UE_FORCEINLINE_HINT double TUnrealPlatformMathSSE4Base::RoundToDouble(double F)
```

Возвращает результат UE4::SSE4::RoundToDouble с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает UE4::SSE4::RoundToDouble(F)
```

<a id="sym-1222249"></a>

## TUnrealPlatformMathSSE4Base::FloorToFloat

Source/Runtime/Core/Public/Math/UnrealPlatformMathSSE4.h, строка 99 · function

```
UE_FORCEINLINE_HINT float TUnrealPlatformMathSSE4Base::FloorToFloat(float F)
```

Возвращает результат UE4::SSE4::FloorToFloat с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает UE4::SSE4::FloorToFloat(F)
```

<a id="sym-1222250"></a>

## TUnrealPlatformMathSSE4Base::FloorToDouble

Source/Runtime/Core/Public/Math/UnrealPlatformMathSSE4.h, строка 104 · function

```
UE_FORCEINLINE_HINT double TUnrealPlatformMathSSE4Base::FloorToDouble(double F)
```

Возвращает результат UE4::SSE4::FloorToDouble с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает UE4::SSE4::FloorToDouble(F)
```

<a id="sym-1222251"></a>

## TUnrealPlatformMathSSE4Base::CeilToFloat

Source/Runtime/Core/Public/Math/UnrealPlatformMathSSE4.h, строка 111 · function

```
UE_FORCEINLINE_HINT float TUnrealPlatformMathSSE4Base::CeilToFloat(float F)
```

Возвращает результат UE4::SSE4::CeilToFloat с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает UE4::SSE4::CeilToFloat(F)
```

<a id="sym-1222252"></a>

## TUnrealPlatformMathSSE4Base::CeilToDouble

Source/Runtime/Core/Public/Math/UnrealPlatformMathSSE4.h, строка 116 · function

```
UE_FORCEINLINE_HINT double TUnrealPlatformMathSSE4Base::CeilToDouble(double F)
```

Возвращает результат UE4::SSE4::CeilToDouble с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает UE4::SSE4::CeilToDouble(F)
```

<a id="sym-1222253"></a>

## TUnrealPlatformMathSSE4Base::TruncToFloat

Source/Runtime/Core/Public/Math/UnrealPlatformMathSSE4.h, строка 126 · function

```
UE_FORCEINLINE_HINT double TUnrealPlatformMathSSE4Base::TruncToFloat(double F)
```

Возвращает результат TruncToDouble с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–126

```
126 Возвращает TruncToDouble(F)
```

<a id="sym-1222254"></a>

## TUnrealPlatformMathSSE4Base::RoundToFloat

Source/Runtime/Core/Public/Math/UnrealPlatformMathSSE4.h, строка 127 · function

```
UE_FORCEINLINE_HINT double TUnrealPlatformMathSSE4Base::RoundToFloat(double F)
```

Возвращает результат RoundToDouble с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–127

```
127 Возвращает RoundToDouble(F)
```

<a id="sym-1222255"></a>

## TUnrealPlatformMathSSE4Base::FloorToFloat

Source/Runtime/Core/Public/Math/UnrealPlatformMathSSE4.h, строка 128 · function

```
UE_FORCEINLINE_HINT double TUnrealPlatformMathSSE4Base::FloorToFloat(double F)
```

Возвращает результат FloorToDouble с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–128

```
128 Возвращает FloorToDouble(F)
```

<a id="sym-1222256"></a>

## TUnrealPlatformMathSSE4Base::CeilToFloat

Source/Runtime/Core/Public/Math/UnrealPlatformMathSSE4.h, строка 129 · function

```
UE_FORCEINLINE_HINT double TUnrealPlatformMathSSE4Base::CeilToFloat(double F)
```

Возвращает результат CeilToDouble с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–129

```
129 Возвращает CeilToDouble(F)
```

<a id="sym-1222257"></a>

## UE::Math::TVector::Zero

Source/Runtime/Core/Public/Math/Vector.h, строка 112 · function

```
TVector<T> UE::Math::TVector::Zero()
```

AST · строки 112–112

```
112 Возвращает ZeroVector
```

<a id="sym-1222258"></a>

## UE::Math::TVector::One

Source/Runtime/Core/Public/Math/Vector.h, строка 115 · function

```
TVector<T> UE::Math::TVector::One()
```

AST · строки 115–115

```
115 Возвращает OneVector
```

<a id="sym-1222259"></a>

## UE::Math::TVector::UnitX

Source/Runtime/Core/Public/Math/Vector.h, строка 118 · function

```
TVector<T> UE::Math::TVector::UnitX()
```

AST · строки 118–118

```
118 Возвращает XAxisVector
```

<a id="sym-1222260"></a>

## UE::Math::TVector::UnitY

Source/Runtime/Core/Public/Math/Vector.h, строка 121 · function

```
TVector<T> UE::Math::TVector::UnitY()
```

AST · строки 121–121

```
121 Возвращает YAxisVector
```

<a id="sym-1222261"></a>

## UE::Math::TVector::UnitZ

Source/Runtime/Core/Public/Math/Vector.h, строка 124 · function

```
TVector<T> UE::Math::TVector::UnitZ()
```

AST · строки 124–124

```
124 Возвращает ZAxisVector
```

<a id="sym-1222262"></a>

## UE::Math::TVector::DiagnosticCheckNaN

Source/Runtime/Core/Public/Math/Vector.h, строка 129 · function

```
void UE::Math::TVector::DiagnosticCheckNaN() const
```

AST · строки 129–135

```
131 Если (ContainsNaN())
133   Вызывает logOrEnsureNanError(TEXT("FVector contains NaN: %s"), *ToString())
```

<a id="sym-1222263"></a>

## UE::Math::TVector::DiagnosticCheckNaN

Source/Runtime/Core/Public/Math/Vector.h, строка 137 · function

```
void UE::Math::TVector::DiagnosticCheckNaN(const TCHAR * Message) const
```

AST · строки 137–143

```
139 Если (ContainsNaN())
141   Вызывает logOrEnsureNanError(TEXT("%s: FVector contains NaN: %s"), Message, *ToString())
```

<a id="sym-1222264"></a>

## UE::Math::TVector::TVector

Source/Runtime/Core/Public/Math/Vector.h, строка 150 · prototype

```
UE::Math::TVector::TVector()
```

Явное объявление · строки 150–150

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1222265"></a>

## UE::Math::TVector::TVector

Source/Runtime/Core/Public/Math/Vector.h, строка 157 · prototype

```
UE::Math::TVector::TVector(T InF)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222419)

Комментарий исходника

```
Constructor initializing all components to a single T value.

@param InF Value to set all components to.
```

<a id="sym-1222266"></a>

## UE::Math::TVector::TVector

Source/Runtime/Core/Public/Math/Vector.h, строка 159 · prototype

```
UE_FORCEINLINE_HINT  UE::Math::TVector::TVector(T InF,TVectorConstInit)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222420)

<a id="sym-1222267"></a>

## UE::Math::TVector::TVector

Source/Runtime/Core/Public/Math/Vector.h, строка 168 · prototype

```
UE::Math::TVector::TVector(T InX,T InY,T InZ)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222421)

Комментарий исходника

```
Constructor using initial values for each component.

@param InX X Coordinate.
@param InY Y Coordinate.
@param InZ Z Coordinate.
```

<a id="sym-1222268"></a>

## UE::Math::TVector::TVector

Source/Runtime/Core/Public/Math/Vector.h, строка 176 · prototype

```
UE::Math::TVector::TVector(const TVector2<T> V,T InZ)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222404)

Комментарий исходника

```
Constructs a vector from an TVector2<T> and Z value.

@param V Vector to copy from.
@param InZ Z Coordinate.
```

<a id="sym-1222269"></a>

## UE::Math::TVector::TVector

Source/Runtime/Core/Public/Math/Vector.h, строка 183 · prototype

```
UE::Math::TVector::TVector(const UE::Math::TVector4<T> & V)
```

Комментарий исходника

```
Constructor using the XYZ components from a 4D vector.

@param V 4D Vector to copy from.
```

<a id="sym-1222270"></a>

## UE::Math::TVector::TVector

Source/Runtime/Core/Public/Math/Vector.h, строка 190 · prototype

```
UE::Math::TVector::TVector(const FLinearColor & InColor)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222422)

Комментарий исходника

```
Constructs a vector from an FLinearColor.

@param InColor Color to copy from.
```

<a id="sym-1222271"></a>

## UE::Math::TVector::TVector

Source/Runtime/Core/Public/Math/Vector.h, строка 198 · prototype

```
UE::Math::TVector::TVector(TIntVector3<IntType> InVector)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222423)

Комментарий исходника

```
Constructs a vector from an FIntVector.

@param InVector FIntVector to copy from.
```

<a id="sym-1222272"></a>

## UE::Math::TVector::TVector

Source/Runtime/Core/Public/Math/Vector.h, строка 206 · prototype

```
UE::Math::TVector::TVector(TIntPoint<IntType> A)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222424)

Комментарий исходника

```
Constructs a vector from an FIntPoint.

@param A Int Point used to set X and Y coordinates, Z is set to zero.
```

<a id="sym-1222273"></a>

## UE::Math::TVector::TVector

Source/Runtime/Core/Public/Math/Vector.h, строка 213 · prototype

```
UE::Math::TVector::TVector(EForceInit)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222425)

Комментарий исходника

```
Constructor which initializes all components to zero.

@param EForceInit Force init enum
```

<a id="sym-1222274"></a>

## UE::Math::TVector::operator ^

Source/Runtime/Core/Public/Math/Vector.h, строка 221 · prototype

```
TVector<T> UE::Math::TVector::operator ^(const TVector<T> & V) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222426)

Комментарий исходника

```
Calculate cross product between this and another vector.

@param V The other vector.
@return The cross product.
```

<a id="sym-1222275"></a>

## UE::Math::TVector::Cross

Source/Runtime/Core/Public/Math/Vector.h, строка 229 · prototype

```
UE_FORCEINLINE_HINT TVector<T> UE::Math::TVector::Cross(const TVector<T> & V2) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222427)

Комментарий исходника

```
Calculate cross product between this and another vector.

@param V The other vector.
@return The cross product.
```

<a id="sym-1222276"></a>

## UE::Math::TVector::CrossProduct

Source/Runtime/Core/Public/Math/Vector.h, строка 238 · prototype

```
UE_FORCEINLINE_HINT TVector<T> UE::Math::TVector::CrossProduct(const TVector<T> & A,const TVector<T> & B)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222428)

Комментарий исходника

```
Calculate the cross product of two vectors.

@param A The first vector.
@param B The second vector.
@return The cross product.
```

<a id="sym-1222277"></a>

## UE::Math::TVector::operator |

Source/Runtime/Core/Public/Math/Vector.h, строка 246 · prototype

```
UE_FORCEINLINE_HINT T UE::Math::TVector::operator |(const TVector<T> & V) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222429)

Комментарий исходника

```
Calculate the dot product between this and another vector.

@param V The other vector.
@return The dot product.
```

<a id="sym-1222278"></a>

## UE::Math::TVector::Dot

Source/Runtime/Core/Public/Math/Vector.h, строка 254 · prototype

```
UE_FORCEINLINE_HINT T UE::Math::TVector::Dot(const TVector<T> & V) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222430)

Комментарий исходника

```
Calculate the dot product between this and another vector.

@param V The other vector.
@return The dot product.
```

<a id="sym-1222279"></a>

## UE::Math::TVector::DotProduct

Source/Runtime/Core/Public/Math/Vector.h, строка 263 · prototype

```
UE_FORCEINLINE_HINT T UE::Math::TVector::DotProduct(const TVector<T> & A,const TVector<T> & B)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222431)

Комментарий исходника

```
Calculate the dot product of two vectors.

@param A The first vector.
@param B The second vector.
@return The dot product.
```

<a id="sym-1222280"></a>

## UE::Math::TVector::operator +

Source/Runtime/Core/Public/Math/Vector.h, строка 271 · prototype

```
UE_FORCEINLINE_HINT TVector<T> UE::Math::TVector::operator +(const TVector<T> & V) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222432)

Комментарий исходника

```
Gets the result of component-wise addition of this and another vector.

@param V The vector to add to this.
@return The result of vector addition.
```

<a id="sym-1222281"></a>

## UE::Math::TVector::operator -

Source/Runtime/Core/Public/Math/Vector.h, строка 279 · prototype

```
UE_FORCEINLINE_HINT TVector<T> UE::Math::TVector::operator -(const TVector<T> & V) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222433)

Комментарий исходника

```
Gets the result of component-wise subtraction of this by another vector.

@param V The vector to subtract from this.
@return The result of vector subtraction.
```

<a id="sym-1222282"></a>

## UE::Math::TVector::operator -

Source/Runtime/Core/Public/Math/Vector.h, строка 288 · function

```
UE_FORCEINLINE_HINT TVector<T> UE::Math::TVector::operator -(FArg Bias) const
```

AST · строки 288–291

```
290 Возвращает TVector<T>(X - (T)Bias, Y - (T)Bias, Z - (T)Bias)
```

<a id="sym-1222283"></a>

## UE::Math::TVector::operator +

Source/Runtime/Core/Public/Math/Vector.h, строка 300 · function

```
UE_FORCEINLINE_HINT TVector<T> UE::Math::TVector::operator +(FArg Bias) const
```

AST · строки 300–303

```
302 Возвращает TVector<T>(X + (T)Bias, Y + (T)Bias, Z + (T)Bias)
```

<a id="sym-1222284"></a>

## UE::Math::TVector::operator *

Source/Runtime/Core/Public/Math/Vector.h, строка 312 · function

```
UE_FORCEINLINE_HINT TVector<T> UE::Math::TVector::operator *(FArg Scale) const
```

AST · строки 312–315

```
314 Возвращает TVector<T>(X * (T)Scale, Y * (T)Scale, Z * (T)Scale)
```

<a id="sym-1222285"></a>

## UE::Math::TVector::operator /

Source/Runtime/Core/Public/Math/Vector.h, строка 324 · function

```
TVector<T> UE::Math::TVector::operator /(FArg Scale) const
```

AST · строки 324–328

```
326 Объявляет — const T RScale = T(1) / Scale;
327 Возвращает TVector<T>(X * RScale, Y * RScale, Z * RScale)
```

<a id="sym-1222286"></a>

## UE::Math::TVector::operator *

Source/Runtime/Core/Public/Math/Vector.h, строка 336 · prototype

```
UE_FORCEINLINE_HINT TVector<T> UE::Math::TVector::operator *(const TVector<T> & V) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222434)

Комментарий исходника

```
Gets the result of component-wise multiplication of this vector by another.

@param V The vector to multiply with.
@return The result of multiplication.
```

<a id="sym-1222287"></a>

## UE::Math::TVector::operator /

Source/Runtime/Core/Public/Math/Vector.h, строка 344 · prototype

```
UE_FORCEINLINE_HINT TVector<T> UE::Math::TVector::operator /(const TVector<T> & V) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222435)

Комментарий исходника

```
Gets the result of component-wise division of this vector by another.

@param V The vector to divide by.
@return The result of division.
```

<a id="sym-1222288"></a>

## UE::Math::TVector::operator ==

Source/Runtime/Core/Public/Math/Vector.h, строка 354 · prototype

```
UE_FORCEINLINE_HINT bool UE::Math::TVector::operator ==(const TVector<T> & V) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222436)

Комментарий исходника

```
Check against another vector for equality.

@param V The vector to check against.
@return true if the vectors are equal, false otherwise.
```

<a id="sym-1222289"></a>

## UE::Math::TVector::operator !=

Source/Runtime/Core/Public/Math/Vector.h, строка 362 · prototype

```
UE_FORCEINLINE_HINT bool UE::Math::TVector::operator !=(const TVector<T> & V) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222437)

Комментарий исходника

```
Check against another vector for inequality.

@param V The vector to check against.
@return true if the vectors are not equal, false otherwise.
```

<a id="sym-1222290"></a>

## UE::Math::TVector::Equals

Source/Runtime/Core/Public/Math/Vector.h, строка 371 · prototype

```
UE_FORCEINLINE_HINT bool UE::Math::TVector::Equals(const TVector<T> & V,T Tolerance=UE_KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222438)

Комментарий исходника

```
Check against another vector for equality, within specified error limits.

@param V The vector to check against.
@param Tolerance Error tolerance.
@return true if the vectors are equal within tolerance limits, false otherwise.
```

<a id="sym-1222291"></a>

## UE::Math::TVector::AllComponentsEqual

Source/Runtime/Core/Public/Math/Vector.h, строка 379 · prototype

```
UE_FORCEINLINE_HINT bool UE::Math::TVector::AllComponentsEqual(T Tolerance=UE_KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222439)

Комментарий исходника

```
Checks whether all components of this vector are the same, within a tolerance.

@param Tolerance Error tolerance.
@return true if the vectors are equal within tolerance limits, false otherwise.
```

<a id="sym-1222292"></a>

## UE::Math::TVector::operator -

Source/Runtime/Core/Public/Math/Vector.h, строка 386 · prototype

```
UE_FORCEINLINE_HINT TVector<T> UE::Math::TVector::operator -() const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222440)

Комментарий исходника

```
Get a negated copy of the vector.

@return A negated copy of the vector.
```

<a id="sym-1222293"></a>

## UE::Math::TVector::operator +=

Source/Runtime/Core/Public/Math/Vector.h, строка 395 · prototype

```
TVector<T> UE::Math::TVector::operator +=(const TVector<T> & V)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222441)

Комментарий исходника

```
Adds another vector to this.
Uses component-wise addition.

@param V Vector to add to this.
@return Copy of the vector after addition.
```

<a id="sym-1222294"></a>

## UE::Math::TVector::operator -=

Source/Runtime/Core/Public/Math/Vector.h, строка 404 · prototype

```
TVector<T> UE::Math::TVector::operator -=(const TVector<T> & V)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222442)

Комментарий исходника

```
Subtracts another vector from this.
Uses component-wise subtraction.

@param V Vector to subtract from this.
@return Copy of the vector after subtraction.
```

<a id="sym-1222295"></a>

## UE::Math::TVector::operator *=

Source/Runtime/Core/Public/Math/Vector.h, строка 413 · function

```
TVector<T> UE::Math::TVector::operator *=(FArg Scale)
```

AST · строки 413–418

```
415 Обновляет X операцией *= с Scale
415 Обновляет Y операцией *= с Scale
415 Обновляет Z операцией *= с Scale
416 Вызывает DiagnosticCheckNaN()
417 Возвращает *this
```

<a id="sym-1222296"></a>

## UE::Math::TVector::operator /=

Source/Runtime/Core/Public/Math/Vector.h, строка 427 · function

```
TVector<T> UE::Math::TVector::operator /=(FArg Scale)
```

AST · строки 427–433

```
429 Объявляет — const T RV = (T)1 / Scale;
430 Обновляет X операцией *= с RV
430 Обновляет Y операцией *= с RV
430 Обновляет Z операцией *= с RV
431 Вызывает DiagnosticCheckNaN()
432 Возвращает *this
```

<a id="sym-1222297"></a>

## UE::Math::TVector::operator *=

Source/Runtime/Core/Public/Math/Vector.h, строка 441 · prototype

```
TVector<T> UE::Math::TVector::operator *=(const TVector<T> & V)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222443)

Комментарий исходника

```
Multiplies the vector with another vector, using component-wise multiplication.

@param V What to multiply this vector with.
@return Copy of the vector after multiplication.
```

<a id="sym-1222298"></a>

## UE::Math::TVector::operator /=

Source/Runtime/Core/Public/Math/Vector.h, строка 449 · prototype

```
TVector<T> UE::Math::TVector::operator /=(const TVector<T> & V)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222444)

Комментарий исходника

```
Divides the vector by another vector, using component-wise division.

@param V What to divide vector by.
@return Copy of the vector after division.
```

<a id="sym-1222299"></a>

## UE::Math::TVector::operator []

Source/Runtime/Core/Public/Math/Vector.h, строка 457 · prototype

```
T & UE::Math::TVector::operator [](int32 Index)
```

Комментарий исходника

```
Gets specific component of the vector.

@param Index the index of vector component
@return reference to component.
```

<a id="sym-1222300"></a>

## UE::Math::TVector::operator []

Source/Runtime/Core/Public/Math/Vector.h, строка 465 · prototype

```
T UE::Math::TVector::operator [](int32 Index) const
```

Комментарий исходника

```
Gets specific component of the vector.

@param Index the index of vector component
@return Copy of the component.
```

<a id="sym-1222301"></a>

## UE::Math::TVector::Component

Source/Runtime/Core/Public/Math/Vector.h, строка 474 · prototype

```
T & UE::Math::TVector::Component(int32 Index)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222480)

Комментарий исходника

```
Gets a specific component of the vector.

@param Index The index of the component required.

@return Reference to the specified component.
```

<a id="sym-1222302"></a>

## UE::Math::TVector::Component

Source/Runtime/Core/Public/Math/Vector.h, строка 482 · prototype

```
T UE::Math::TVector::Component(int32 Index) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222481)

Комментарий исходника

```
Gets a specific component of the vector.

@param Index The index of the component required.
@return Copy of the specified component.
```

<a id="sym-1222303"></a>

## UE::Math::TVector::IsValidIndex

Source/Runtime/Core/Public/Math/Vector.h, строка 490 · prototype

```
bool UE::Math::TVector::IsValidIndex(int32 Index) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222482)

Комментарий исходника

```
Tests if index is valid, i.e. greater than or equal to zero, and less than the number of components in the vector.

@param Index Index to test.
@returns True if index is valid. False otherwise.
```

<a id="sym-1222304"></a>

## UE::Math::TVector::GetComponentForAxis

Source/Runtime/Core/Public/Math/Vector.h, строка 493 · prototype

```
T UE::Math::TVector::GetComponentForAxis(EAxis::Type Axis) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222483)

Комментарий исходника

```
Get a specific component of the vector, given a specific axis by enum
```

<a id="sym-1222305"></a>

## UE::Math::TVector::SetComponentForAxis

Source/Runtime/Core/Public/Math/Vector.h, строка 496 · prototype

```
void UE::Math::TVector::SetComponentForAxis(EAxis::Type Axis,T Component)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222484)

Комментарий исходника

```
Set a specified componet of the vector, given a specific axis by enum
```

<a id="sym-1222306"></a>

## UE::Math::TVector::Set

Source/Runtime/Core/Public/Math/Vector.h, строка 509 · prototype

```
void UE::Math::TVector::Set(T InX,T InY,T InZ)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222447)

Комментарий исходника

```
Set the values of the vector directly.

@param InX New X coordinate.
@param InY New Y coordinate.
@param InZ New Z coordinate.
```

<a id="sym-1222307"></a>

## UE::Math::TVector::GetMax

Source/Runtime/Core/Public/Math/Vector.h, строка 516 · prototype

```
T UE::Math::TVector::GetMax() const
```

Комментарий исходника

```
Get the maximum value of the vector's components.

@return The maximum value of the vector's components.
```

<a id="sym-1222308"></a>

## UE::Math::TVector::GetAbsMax

Source/Runtime/Core/Public/Math/Vector.h, строка 523 · prototype

```
T UE::Math::TVector::GetAbsMax() const
```

Комментарий исходника

```
Get the maximum absolute value of the vector's components.

@return The maximum absolute value of the vector's components.
```

<a id="sym-1222309"></a>

## UE::Math::TVector::GetMin

Source/Runtime/Core/Public/Math/Vector.h, строка 530 · prototype

```
T UE::Math::TVector::GetMin() const
```

Комментарий исходника

```
Get the minimum value of the vector's components.

@return The minimum value of the vector's components.
```

<a id="sym-1222310"></a>

## UE::Math::TVector::GetAbsMin

Source/Runtime/Core/Public/Math/Vector.h, строка 537 · prototype

```
T UE::Math::TVector::GetAbsMin() const
```

Комментарий исходника

```
Get the minimum absolute value of the vector's components.

@return The minimum absolute value of the vector's components.
```

<a id="sym-1222311"></a>

## UE::Math::TVector::ComponentMin

Source/Runtime/Core/Public/Math/Vector.h, строка 540 · prototype

```
TVector<T> UE::Math::TVector::ComponentMin(const TVector<T> & Other) const
```

Комментарий исходника

```
Gets the component-wise min of two vectors.
```

<a id="sym-1222312"></a>

## UE::Math::TVector::ComponentMax

Source/Runtime/Core/Public/Math/Vector.h, строка 543 · prototype

```
TVector<T> UE::Math::TVector::ComponentMax(const TVector<T> & Other) const
```

Комментарий исходника

```
Gets the component-wise max of two vectors.
```

<a id="sym-1222313"></a>

## UE::Math::TVector::GetAbs

Source/Runtime/Core/Public/Math/Vector.h, строка 550 · prototype

```
TVector<T> UE::Math::TVector::GetAbs() const
```

Комментарий исходника

```
Get a copy of this vector with absolute value of each component.

@return A copy of this vector with absolute value of each component.
```

<a id="sym-1222314"></a>

## UE::Math::TVector::Size

Source/Runtime/Core/Public/Math/Vector.h, строка 557 · prototype

```
T UE::Math::TVector::Size() const
```

Комментарий исходника

```
Get the length (magnitude) of this vector.

@return The length of this vector.
```

<a id="sym-1222315"></a>

## UE::Math::TVector::Length

Source/Runtime/Core/Public/Math/Vector.h, строка 564 · prototype

```
T UE::Math::TVector::Length() const
```

Комментарий исходника

```
Get the length (magnitude) of this vector.

@return The length of this vector.
```

<a id="sym-1222316"></a>

## UE::Math::TVector::SizeSquared

Source/Runtime/Core/Public/Math/Vector.h, строка 571 · prototype

```
T UE::Math::TVector::SizeSquared() const
```

Комментарий исходника

```
Get the squared length of this vector.

@return The squared length of this vector.
```

<a id="sym-1222317"></a>

## UE::Math::TVector::SquaredLength

Source/Runtime/Core/Public/Math/Vector.h, строка 578 · prototype

```
T UE::Math::TVector::SquaredLength() const
```

Комментарий исходника

```
Get the squared length of this vector.

@return The squared length of this vector.
```

<a id="sym-1222318"></a>

## UE::Math::TVector::Size2D

Source/Runtime/Core/Public/Math/Vector.h, строка 585 · prototype

```
T UE::Math::TVector::Size2D() const
```

Комментарий исходника

```
Get the length of the 2D components of this vector.

@return The 2D length of this vector.
```

<a id="sym-1222319"></a>

## UE::Math::TVector::SizeSquared2D

Source/Runtime/Core/Public/Math/Vector.h, строка 592 · prototype

```
T UE::Math::TVector::SizeSquared2D() const
```

Комментарий исходника

```
Get the squared length of the 2D components of this vector.

@return The squared 2D length of this vector.
```

<a id="sym-1222320"></a>

## UE::Math::TVector::IsNearlyZero

Source/Runtime/Core/Public/Math/Vector.h, строка 600 · prototype

```
bool UE::Math::TVector::IsNearlyZero(T Tolerance=UE_KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222461)

Комментарий исходника

```
Checks whether vector is near to zero within a specified tolerance.

@param Tolerance Error tolerance.
@return true if the vector is near to zero, false otherwise.
```

<a id="sym-1222321"></a>

## UE::Math::TVector::IsZero

Source/Runtime/Core/Public/Math/Vector.h, строка 607 · prototype

```
bool UE::Math::TVector::IsZero() const
```

Комментарий исходника

```
Checks whether all components of the vector are exactly zero.

@return true if the vector is exactly zero, false otherwise.
```

<a id="sym-1222322"></a>

## UE::Math::TVector::IsUnit

Source/Runtime/Core/Public/Math/Vector.h, строка 615 · prototype

```
UE_FORCEINLINE_HINT bool UE::Math::TVector::IsUnit(T LengthSquaredTolerance=UE_KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222464)

Комментарий исходника

```
Check if the vector is of unit length, with specified tolerance.

@param LengthSquaredTolerance Tolerance against squared length.
@return true if the vector is a unit vector within the specified tolerance.
```

<a id="sym-1222323"></a>

## UE::Math::TVector::IsNormalized

Source/Runtime/Core/Public/Math/Vector.h, строка 622 · prototype

```
bool UE::Math::TVector::IsNormalized() const
```

Комментарий исходника

```
Checks whether vector is normalized.

@return true if normalized, false otherwise.
```

<a id="sym-1222324"></a>

## UE::Math::TVector::Normalize

Source/Runtime/Core/Public/Math/Vector.h, строка 630 · prototype

```
bool UE::Math::TVector::Normalize(T Tolerance=UE_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222463)

Комментарий исходника

```
Normalize this vector in-place if it is larger than a given tolerance. Leaves it unchanged if not.

@param Tolerance Minimum squared length of vector for normalization.
@return true if the vector was normalized correctly, false otherwise.
```

<a id="sym-1222325"></a>

## UE::Math::TVector::GetUnsafeNormal

Source/Runtime/Core/Public/Math/Vector.h, строка 638 · prototype

```
TVector<T> UE::Math::TVector::GetUnsafeNormal() const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222470)

Комментарий исходника

```
Calculates normalized version of vector without checking for zero length.

@return Normalized version of vector.
@see GetSafeNormal()
```

<a id="sym-1222326"></a>

## UE::Math::TVector::GetSafeNormal

Source/Runtime/Core/Public/Math/Vector.h, строка 647 · prototype

```
TVector<T> UE::Math::TVector::GetSafeNormal(T Tolerance=UE_SMALL_NUMBER,const TVector<T> & ResultIfZero=ZeroVector) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222488)

Комментарий исходника

```
Gets a normalized copy of the vector, checking it is safe to do so based on the length.
Returns zero vector by default if vector length is too small to safely normalize.

@param Tolerance Minimum squared vector length. Must be positive.
@return A normalized copy if safe, ResultIfZero otherwise.
```

<a id="sym-1222327"></a>

## UE::Math::TVector::GetSafeNormal2D

Source/Runtime/Core/Public/Math/Vector.h, строка 656 · prototype

```
TVector<T> UE::Math::TVector::GetSafeNormal2D(T Tolerance=UE_SMALL_NUMBER,const TVector<T> & ResultIfZero=ZeroVector) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222489)

Комментарий исходника

```
Gets a normalized copy of the 2D components of the vector, checking it is safe to do so. Z is set to zero. 
Returns zero vector by default if vector length is too small to normalize.

@param Tolerance Minimum squared vector length. Must be positive.
@return Normalized copy if safe, otherwise returns ResultIfZero.
```

<a id="sym-1222328"></a>

## UE::Math::TVector::ToDirectionAndLength

Source/Runtime/Core/Public/Math/Vector.h, строка 664 · prototype

```
void UE::Math::TVector::ToDirectionAndLength(TVector<T> & OutDir,double & OutLength) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222466)

Комментарий исходника

```
Util to convert this vector into a unit direction vector and its original length.

@param OutDir Reference passed in to store unit direction vector.
@param OutLength Reference passed in to store length of the vector.
```

<a id="sym-1222329"></a>

## UE::Math::TVector::ToDirectionAndLength

Source/Runtime/Core/Public/Math/Vector.h, строка 665 · prototype

```
void UE::Math::TVector::ToDirectionAndLength(TVector<T> & OutDir,float & OutLength) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222467)

<a id="sym-1222330"></a>

## UE::Math::TVector::GetSignVector

Source/Runtime/Core/Public/Math/Vector.h, строка 673 · prototype

```
TVector<T> UE::Math::TVector::GetSignVector() const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222468)

Комментарий исходника

```
Get a copy of the vector as sign only.
Each component is set to +1 or -1, with the sign of zero treated as +1.

@param A copy of the vector with each component set to +1 or -1
```

<a id="sym-1222331"></a>

## UE::Math::TVector::Projection

Source/Runtime/Core/Public/Math/Vector.h, строка 680 · prototype

```
TVector<T> UE::Math::TVector::Projection() const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222469)

Комментарий исходника

```
Projects 2D components of vector based on Z.

@return Projected version of vector based on Z.
```

<a id="sym-1222332"></a>

## UE::Math::TVector::GetUnsafeNormal2D

Source/Runtime/Core/Public/Math/Vector.h, строка 688 · prototype

```
TVector<T> UE::Math::TVector::GetUnsafeNormal2D() const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222471)

Комментарий исходника

```
Calculates normalized 2D version of vector without checking for zero length.

@return Normalized version of vector.
@see GetSafeNormal2D()
```

<a id="sym-1222333"></a>

## UE::Math::TVector::GridSnap

Source/Runtime/Core/Public/Math/Vector.h, строка 697 · prototype

```
TVector<T> UE::Math::TVector::GridSnap(const T & GridSz) const
```

Комментарий исходника

```
Gets a copy of this vector snapped to a grid.

@param GridSz Grid dimension.
@return A copy of this vector snapped to a grid.
@see FMath::GridSnap()
```

<a id="sym-1222334"></a>

## UE::Math::TVector::BoundToCube

Source/Runtime/Core/Public/Math/Vector.h, строка 705 · prototype

```
TVector<T> UE::Math::TVector::BoundToCube(T Radius) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222473)

Комментарий исходника

```
Get a copy of this vector, clamped inside of a cube.

@param Radius Half size of the cube.
@return A copy of this vector, bound by cube.
```

<a id="sym-1222335"></a>

## UE::Math::TVector::BoundToBox

Source/Runtime/Core/Public/Math/Vector.h, строка 708 · prototype

```
TVector<T> UE::Math::TVector::BoundToBox(const TVector<T> & Min,const TVector<T> & Max) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222474)

Комментарий исходника

```
Get a copy of this vector, clamped inside of a cube.
```

<a id="sym-1222336"></a>

## UE::Math::TVector::GetClampedToSize

Source/Runtime/Core/Public/Math/Vector.h, строка 711 · prototype

```
TVector<T> UE::Math::TVector::GetClampedToSize(T Min,T Max) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222475)

Комментарий исходника

```
Create a copy of this vector, with its magnitude clamped between Min and Max.
```

<a id="sym-1222337"></a>

## UE::Math::TVector::GetClampedToSize2D

Source/Runtime/Core/Public/Math/Vector.h, строка 714 · prototype

```
TVector<T> UE::Math::TVector::GetClampedToSize2D(T Min,T Max) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222476)

Комментарий исходника

```
Create a copy of this vector, with the 2D magnitude clamped between Min and Max. Z is unchanged.
```

<a id="sym-1222338"></a>

## UE::Math::TVector::GetClampedToMaxSize

Source/Runtime/Core/Public/Math/Vector.h, строка 717 · prototype

```
TVector<T> UE::Math::TVector::GetClampedToMaxSize(T MaxSize) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222477)

Комментарий исходника

```
Create a copy of this vector, with its maximum magnitude clamped to MaxSize.
```

<a id="sym-1222339"></a>

## UE::Math::TVector::GetClampedToMaxSize2D

Source/Runtime/Core/Public/Math/Vector.h, строка 720 · prototype

```
TVector<T> UE::Math::TVector::GetClampedToMaxSize2D(T MaxSize) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222478)

Комментарий исходника

```
Create a copy of this vector, with the maximum 2D magnitude clamped to MaxSize. Z is unchanged.
```

<a id="sym-1222340"></a>

## UE::Math::TVector::AddBounded

Source/Runtime/Core/Public/Math/Vector.h, строка 728 · prototype

```
void UE::Math::TVector::AddBounded(const TVector<T> & V,T Radius=MAX_int16)
```

Комментарий исходника

```
Add a vector to this and clamp the result in a cube.

@param V Vector to add.
@param Radius Half size of the cube.
```

<a id="sym-1222341"></a>

## UE::Math::TVector::Reciprocal

Source/Runtime/Core/Public/Math/Vector.h, строка 736 · prototype

```
TVector<T> UE::Math::TVector::Reciprocal() const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222485)

Комментарий исходника

```
Gets the reciprocal of this vector, avoiding division by zero.
Zero components are set to BIG_NUMBER.

@return Reciprocal of this vector.
```

<a id="sym-1222342"></a>

## UE::Math::TVector::IsUniform

Source/Runtime/Core/Public/Math/Vector.h, строка 744 · prototype

```
bool UE::Math::TVector::IsUniform(T Tolerance=UE_KINDA_SMALL_NUMBER) const
```

Комментарий исходника

```
Check whether X, Y and Z are nearly equal.

@param Tolerance Specified Tolerance.
@return true if X == Y == Z within the specified tolerance.
```

<a id="sym-1222343"></a>

## UE::Math::TVector::MirrorByVector

Source/Runtime/Core/Public/Math/Vector.h, строка 752 · prototype

```
TVector<T> UE::Math::TVector::MirrorByVector(const TVector<T> & MirrorNormal) const
```

Комментарий исходника

```
Mirror a vector about a normal vector.

@param MirrorNormal Normal vector to mirror about.
@return Mirrored vector.
```

<a id="sym-1222344"></a>

## UE::Math::TVector::MirrorByPlane

Source/Runtime/Core/Public/Math/Vector.h, строка 760 · prototype

```
TVector<T> UE::Math::TVector::MirrorByPlane(const TPlane<T> & Plane) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219755)

Комментарий исходника

```
Mirrors a vector about a plane.

@param Plane Plane to mirror about.
@return Mirrored vector.
```

<a id="sym-1222345"></a>

## UE::Math::TVector::RotateAngleAxis

Source/Runtime/Core/Public/Math/Vector.h, строка 769 · prototype

```
TVector<T> UE::Math::TVector::RotateAngleAxis(const T AngleDeg,const TVector<T> & Axis) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222405)

Комментарий исходника

```
Rotates around Axis (assumes Axis.Size() == 1).

@param AngleDeg Angle to rotate (in degrees).
@param Axis Axis to rotate around.
@return Rotated Vector.
```

<a id="sym-1222346"></a>

## UE::Math::TVector::RotateAngleAxisRad

Source/Runtime/Core/Public/Math/Vector.h, строка 778 · prototype

```
TVector<T> UE::Math::TVector::RotateAngleAxisRad(const T AngleRad,const TVector<T> & Axis) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222406)

Комментарий исходника

```
Rotates around Axis (assumes Axis.Size() == 1).

@param AngleRad Angle to rotate (in radians).
@param Axis Axis to rotate around.
@return Rotated Vector.
```

<a id="sym-1222347"></a>

## UE::Math::TVector::CosineAngle2D

Source/Runtime/Core/Public/Math/Vector.h, строка 786 · prototype

```
T UE::Math::TVector::CosineAngle2D(TVector<T> B) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222490)

Комментарий исходника

```
Returns the cosine of the angle between this vector and another projected onto the XY plane (no Z).

@param B the other vector to find the 2D cosine of the angle with.
@return The cosine.
```

<a id="sym-1222348"></a>

## UE::Math::TVector::ProjectOnTo

Source/Runtime/Core/Public/Math/Vector.h, строка 794 · prototype

```
UE_FORCEINLINE_HINT TVector<T> UE::Math::TVector::ProjectOnTo(const TVector<T> & A) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222491)

Комментарий исходника

```
Gets a copy of this vector projected onto the input vector.

@param A	Vector to project onto, does not assume it is normalized.
@return Projected vector.
```

<a id="sym-1222349"></a>

## UE::Math::TVector::ProjectOnToNormal

Source/Runtime/Core/Public/Math/Vector.h, строка 802 · prototype

```
UE_FORCEINLINE_HINT TVector<T> UE::Math::TVector::ProjectOnToNormal(const TVector<T> & Normal) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222492)

Комментарий исходника

```
Gets a copy of this vector projected onto the input vector, which is assumed to be unit length.

@param  Normal Vector to project onto (assumed to be unit length).
@return Projected vector.
```

<a id="sym-1222350"></a>

## UE::Math::TVector::ToOrientationRotator

Source/Runtime/Core/Public/Math/Vector.h, строка 811 · prototype

```
TRotator<T> UE::Math::TVector::ToOrientationRotator() const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197355)

Комментарий исходника

```
Return the TRotator orientation corresponding to the direction in which the vector points.
Sets Yaw and Pitch to the proper numbers, and sets Roll to zero because the roll can'T be determined from a vector.

@return TRotator from the Vector's direction, without any roll.
@see ToOrientationQuat()
```

<a id="sym-1222351"></a>

## UE::Math::TVector::ToOrientationQuat

Source/Runtime/Core/Public/Math/Vector.h, строка 823 · prototype

```
TQuat<T> UE::Math::TVector::ToOrientationQuat() const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197359)

Комментарий исходника

```
Return the Quaternion orientation corresponding to the direction in which the vector points.
Similar to the UE::Math::TRotator<T> version, returns a result without roll such that it preserves the up vector.

@note If you don'T care about preserving the up vector and just want the most direct rotation, you can use the faster
'FQuat::FindBetweenVectors(FVector::ForwardVector, YourVector)' or 'FQuat::FindBetweenNormals(...)' if you know the vector is of unit length.

@return Quaternion from the Vector's direction, without any roll.
@see ToOrientationRotator(), FQuat::FindBetweenVectors()
```

<a id="sym-1222352"></a>

## UE::Math::TVector::Rotation

Source/Runtime/Core/Public/Math/Vector.h, строка 832 · function

```
UE_FORCEINLINE_HINT UE::Math::TRotator<T> UE::Math::TVector::Rotation() const
```

Возвращает результат ToOrientationRotator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 832–835

```
834 Возвращает ToOrientationRotator()
```

<a id="sym-1222353"></a>

## UE::Math::TVector::FindBestAxisVectors

Source/Runtime/Core/Public/Math/Vector.h, строка 844 · prototype

```
void UE::Math::TVector::FindBestAxisVectors(TVector<T> & Axis1,TVector<T> & Axis2) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222497)

Комментарий исходника

```
Find good arbitrary axis vectors to represent U and V axes of a plane,
using this vector as the normal of the plane.

@param Axis1 Reference to first axis.
@param Axis2 Reference to second axis.
```

<a id="sym-1222354"></a>

## UE::Math::TVector::UnwindEuler

Source/Runtime/Core/Public/Math/Vector.h, строка 847 · prototype

```
void UE::Math::TVector::UnwindEuler()
```

[Разбор связанной реализации](symbols-1223.md#sym-1222496)

Комментарий исходника

```
When this vector contains Euler angles (degrees), ensure that angles are between +/-180
```

<a id="sym-1222355"></a>

## UE::Math::TVector::ContainsNaN

Source/Runtime/Core/Public/Math/Vector.h, строка 854 · prototype

```
bool UE::Math::TVector::ContainsNaN() const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222498)

Комментарий исходника

```
Utility to check if there are any non-finite values (NaN or Inf) in this vector.

@return true if there are any non-finite values in this vector, false otherwise.
```

<a id="sym-1222356"></a>

## UE::Math::TVector::ToString

Source/Runtime/Core/Public/Math/Vector.h, строка 861 · prototype

```
FString UE::Math::TVector::ToString() const
```

Комментарий исходника

```
Get a textual representation of this vector.

@return A string describing the vector.
```

<a id="sym-1222357"></a>

## UE::Math::TVector::ToText

Source/Runtime/Core/Public/Math/Vector.h, строка 868 · prototype

```
FText UE::Math::TVector::ToText() const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222500)

Комментарий исходника

```
Get a locale aware textual representation of this vector.

@return A string describing the vector.
```

<a id="sym-1222358"></a>

## UE::Math::TVector::ToCompactString

Source/Runtime/Core/Public/Math/Vector.h, строка 871 · prototype

```
FString UE::Math::TVector::ToCompactString() const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222502)

Комментарий исходника

```
Get a short textural representation of this vector, for compact readable logging.
```

<a id="sym-1222359"></a>

## UE::Math::TVector::ToCompactText

Source/Runtime/Core/Public/Math/Vector.h, строка 874 · prototype

```
FText UE::Math::TVector::ToCompactText() const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222501)

Комментарий исходника

```
Get a short locale aware textural representation of this vector, for compact readable logging.
```

<a id="sym-1222360"></a>

## UE::Math::TVector::InitFromString

Source/Runtime/Core/Public/Math/Vector.h, строка 883 · prototype

```
bool UE::Math::TVector::InitFromString(const FString & InSourceString)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222504)

Комментарий исходника

```
Initialize this Vector based on an FString. The String is expected to contain X=, Y=, Z=.
The TVector<T> will be bogus when InitFromString returns false.

@param	InSourceString	FString containing the vector values.
@return true if the X,Y,Z values were read successfully; false otherwise.
```

<a id="sym-1222361"></a>

## UE::Math::TVector::InitFromCompactString

Source/Runtime/Core/Public/Math/Vector.h, строка 893 · prototype

```
bool UE::Math::TVector::InitFromCompactString(const FString & InSourceString)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222503)

Комментарий исходника

```
Initialize this Vector based on an FString. The String is expected to contain V(0)
or at least one value X=, Y=, Z=, previously produced by ToCompactString()
The TVector<T> will be bogus when InitFromString returns false.

@param	InSourceString	FString containing the vector values.
@return true if any of the X,Y,Z values were read successfully; false otherwise.
```

<a id="sym-1222362"></a>

## UE::Math::TVector::UnitCartesianToSpherical

Source/Runtime/Core/Public/Math/Vector.h, строка 899 · prototype

```
TVector2<T> UE::Math::TVector::UnitCartesianToSpherical() const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222505)

Комментарий исходника

```
Converts a Cartesian unit vector into spherical coordinates on the unit sphere.
@return Output Theta will be in the range [0, PI], and output Phi will be in the range [-PI, PI].
```

<a id="sym-1222363"></a>

## UE::Math::TVector::HeadingAngle

Source/Runtime/Core/Public/Math/Vector.h, строка 906 · prototype

```
T UE::Math::TVector::HeadingAngle() const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222506)

Комментарий исходника

```
Convert a direction vector into a 'heading' angle.

@return 'Heading' angle between +/-PI. 0 is pointing down +X.
```

<a id="sym-1222364"></a>

## UE::Math::TVector::SlerpVectorToDirection

Source/Runtime/Core/Public/Math/Vector.h, строка 916 · prototype

```
TVector<T> UE::Math::TVector::SlerpVectorToDirection(const TVector<T> & V,const TVector<T> & Direction,T Alpha)
```

Комментарий исходника

```
Interpolate from a vector to the direction of another vector along a spherical path.

@param V Vector we interpolate from
@param Direction Target direction we interpolate to
@param Alpha interpolation amount, usually between 0-1
@return Vector after interpolating between Vector and Direction along a spherical path. The magnitude will remain the length of the starting vector.
```

<a id="sym-1222365"></a>

## UE::Math::TVector::SlerpNormals

Source/Runtime/Core/Public/Math/Vector.h, строка 926 · prototype

```
TVector<T> UE::Math::TVector::SlerpNormals(const TVector<T> & NormalA,const TVector<T> & NormalB,T Alpha)
```

Комментарий исходника

```
Interpolate from normalized vector A to normalized vector B along a spherical path.

@param NormalA Start direction of interpolation, must be normalized.
@param NormalB End target direction of interpolation, must be normalized.
@param Alpha interpolation amount, usually between 0-1
@return Normalized vector after interpolating between NormalA and NormalB along a spherical path.
```

<a id="sym-1222366"></a>

## UE::Math::TVector::CreateOrthonormalBasis

Source/Runtime/Core/Public/Math/Vector.h, строка 938 · prototype

```
void UE::Math::TVector::CreateOrthonormalBasis(TVector<T> & XAxis,TVector<T> & YAxis,TVector<T> & ZAxis)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222495)

Комментарий исходника

```
Create an orthonormal basis from a basis with at least two orthogonal vectors.
It may change the directions of the X and Y axes to make the basis orthogonal,
but it won'T change the direction of the Z axis.
All axes will be normalized.

@param XAxis The input basis' XAxis, and upon return the orthonormal basis' XAxis.
@param YAxis The input basis' YAxis, and upon return the orthonormal basis' YAxis.
@param ZAxis The input basis' ZAxis, and upon return the orthonormal basis' ZAxis.
```

<a id="sym-1222367"></a>

## UE::Math::TVector::PointsAreSame

Source/Runtime/Core/Public/Math/Vector.h, строка 947 · prototype

```
bool UE::Math::TVector::PointsAreSame(const TVector<T> & P,const TVector<T> & Q)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222407)

Комментарий исходника

```
Compare two points and see if they're the same, using a threshold.

@param P First vector.
@param Q Second vector.
@return Whether points are the same within a threshold. Uses fast distance approximation (linear per-component distance).
```

<a id="sym-1222368"></a>

## UE::Math::TVector::PointsAreNear

Source/Runtime/Core/Public/Math/Vector.h, строка 957 · prototype

```
bool UE::Math::TVector::PointsAreNear(const TVector<T> & Point1,const TVector<T> & Point2,T Dist)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222408)

Комментарий исходника

```
Compare two points and see if they're within specified distance.

@param Point1 First vector.
@param Point2 Second vector.
@param Dist Specified distance.
@return Whether two points are within the specified distance. Uses fast distance approximation (linear per-component distance).
```

<a id="sym-1222369"></a>

## UE::Math::TVector::PointPlaneDist

Source/Runtime/Core/Public/Math/Vector.h, строка 967 · prototype

```
T UE::Math::TVector::PointPlaneDist(const TVector<T> & Point,const TVector<T> & PlaneBase,const TVector<T> & PlaneNormal)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222409)

Комментарий исходника

```
Calculate the signed distance (in the direction of the normal) between a point and a plane.

@param Point The Point we are checking.
@param PlaneBase The Base Point in the plane.
@param PlaneNormal The Normal of the plane (assumed to be unit length).
@return Signed distance between point and plane.
```

<a id="sym-1222370"></a>

## UE::Math::TVector::PointPlaneProject

Source/Runtime/Core/Public/Math/Vector.h, строка 976 · prototype

```
TVector<T> UE::Math::TVector::PointPlaneProject(const TVector<T> & Point,const TPlane<T> & Plane)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219756)

Комментарий исходника

```
Calculate the projection of a point on the given plane.

@param Point The point to project onto the plane
@param Plane The plane
@return Projection of Point onto Plane
```

<a id="sym-1222371"></a>

## UE::Math::TVector::PointPlaneProject

Source/Runtime/Core/Public/Math/Vector.h, строка 987 · prototype

```
TVector<T> UE::Math::TVector::PointPlaneProject(const TVector<T> & Point,const TVector<T> & A,const TVector<T> & B,const TVector<T> & C)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219757)

Комментарий исходника

```
Calculate the projection of a point on the plane defined by counter-clockwise (CCW) points A,B,C.

@param Point The point to project onto the plane
@param A 1st of three points in CCW order defining the plane 
@param B 2nd of three points in CCW order defining the plane
@param C 3rd of three points in CCW order defining the plane
@return Projection of Point onto plane ABC
```

<a id="sym-1222372"></a>

## UE::Math::TVector::PointPlaneProject

Source/Runtime/Core/Public/Math/Vector.h, строка 997 · prototype

```
TVector<T> UE::Math::TVector::PointPlaneProject(const TVector<T> & Point,const TVector<T> & PlaneBase,const TVector<T> & PlaneNormal)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222410)

Комментарий исходника

```
Calculate the projection of a point on the plane defined by PlaneBase and PlaneNormal.

@param Point The point to project onto the plane
@param PlaneBase Point on the plane
@param PlaneNorm Normal of the plane (assumed to be unit length).
@return Projection of Point onto plane
```

<a id="sym-1222373"></a>

## UE::Math::TVector::VectorPlaneProject

Source/Runtime/Core/Public/Math/Vector.h, строка 1006 · prototype

```
TVector<T> UE::Math::TVector::VectorPlaneProject(const TVector<T> & V,const TVector<T> & PlaneNormal)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222411)

Комментарий исходника

```
Calculate the projection of a vector on the plane defined by PlaneNormal.

@param  V The vector to project onto the plane.
@param  PlaneNormal Normal of the plane (assumed to be unit length).
@return Projection of V onto plane.
```

<a id="sym-1222374"></a>

## UE::Math::TVector::Dist

Source/Runtime/Core/Public/Math/Vector.h, строка 1015 · prototype

```
UE_FORCEINLINE_HINT T UE::Math::TVector::Dist(const TVector<T> & V1,const TVector<T> & V2)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222507)

Комментарий исходника

```
Euclidean distance between two points.

@param V1 The first point.
@param V2 The second point.
@return The distance between two points.
```

<a id="sym-1222375"></a>

## UE::Math::TVector::Distance

Source/Runtime/Core/Public/Math/Vector.h, строка 1016 · function

```
UE_FORCEINLINE_HINT T UE::Math::TVector::Distance(const TVector<T> & V1,const TVector<T> & V2)
```

Возвращает результат Dist с аргументами V1, V2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1016–1019

```
1018 Возвращает Dist(V1, V2)
```

<a id="sym-1222376"></a>

## UE::Math::TVector::DistXY

Source/Runtime/Core/Public/Math/Vector.h, строка 1028 · prototype

```
UE_FORCEINLINE_HINT T UE::Math::TVector::DistXY(const TVector<T> & V1,const TVector<T> & V2)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222508)

Комментарий исходника

```
Euclidean distance between two points in the XY plane (ignoring Z).

@param V1 The first point.
@param V2 The second point.
@return The distance between two points in the XY plane.
```

<a id="sym-1222377"></a>

## UE::Math::TVector::Dist2D

Source/Runtime/Core/Public/Math/Vector.h, строка 1029 · function

```
UE_FORCEINLINE_HINT T UE::Math::TVector::Dist2D(const TVector<T> & V1,const TVector<T> & V2)
```

Возвращает результат DistXY с аргументами V1, V2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1029–1032

```
1031 Возвращает DistXY(V1, V2)
```

<a id="sym-1222378"></a>

## UE::Math::TVector::DistSquared

Source/Runtime/Core/Public/Math/Vector.h, строка 1041 · prototype

```
UE_FORCEINLINE_HINT T UE::Math::TVector::DistSquared(const TVector<T> & V1,const TVector<T> & V2)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222509)

Комментарий исходника

```
Squared distance between two points.

@param V1 The first point.
@param V2 The second point.
@return The squared distance between two points.
```

<a id="sym-1222379"></a>

## UE::Math::TVector::DistSquaredXY

Source/Runtime/Core/Public/Math/Vector.h, строка 1050 · prototype

```
UE_FORCEINLINE_HINT T UE::Math::TVector::DistSquaredXY(const TVector<T> & V1,const TVector<T> & V2)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222510)

Комментарий исходника

```
Squared distance between two points in the XY plane only.

@param V1 The first point.
@param V2 The second point.
@return The squared distance between two points in the XY plane
```

<a id="sym-1222380"></a>

## UE::Math::TVector::DistSquared2D

Source/Runtime/Core/Public/Math/Vector.h, строка 1051 · function

```
UE_FORCEINLINE_HINT T UE::Math::TVector::DistSquared2D(const TVector<T> & V1,const TVector<T> & V2)
```

Возвращает результат DistSquaredXY с аргументами V1, V2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1051–1054

```
1053 Возвращает DistSquaredXY(V1, V2)
```

<a id="sym-1222381"></a>

## UE::Math::TVector::BoxPushOut

Source/Runtime/Core/Public/Math/Vector.h, строка 1063 · prototype

```
UE_FORCEINLINE_HINT T UE::Math::TVector::BoxPushOut(const TVector<T> & Normal,const TVector<T> & Size)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222511)

Комментарий исходника

```
Compute pushout of a box from a plane.

@param Normal The plane normal.
@param Size The size of the box.
@return Pushout required.
```

<a id="sym-1222382"></a>

## UE::Math::TVector::Min

Source/Runtime/Core/Public/Math/Vector.h, строка 1068 · prototype

```
TVector<T> UE::Math::TVector::Min(const TVector<T> & A,const TVector<T> & B)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222512)

Комментарий исходника

```
Min, Max, Min3, Max3 like FMath
```

<a id="sym-1222383"></a>

## UE::Math::TVector::Max

Source/Runtime/Core/Public/Math/Vector.h, строка 1069 · prototype

```
TVector<T> UE::Math::TVector::Max(const TVector<T> & A,const TVector<T> & B)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222513)

Комментарий исходника

```
Min, Max, Min3, Max3 like FMath
```

<a id="sym-1222384"></a>

## UE::Math::TVector::Min3

Source/Runtime/Core/Public/Math/Vector.h, строка 1071 · prototype

```
TVector<T> UE::Math::TVector::Min3(const TVector<T> & A,const TVector<T> & B,const TVector<T> & C)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222514)

<a id="sym-1222385"></a>

## UE::Math::TVector::Max3

Source/Runtime/Core/Public/Math/Vector.h, строка 1072 · prototype

```
TVector<T> UE::Math::TVector::Max3(const TVector<T> & A,const TVector<T> & B,const TVector<T> & C)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222515)

<a id="sym-1222386"></a>

## UE::Math::TVector::Parallel

Source/Runtime/Core/Public/Math/Vector.h, строка 1082 · prototype

```
bool UE::Math::TVector::Parallel(const TVector<T> & Normal1,const TVector<T> & Normal2,T ParallelCosineThreshold=UE_THRESH_NORMALS_ARE_PARALLEL)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222412)

Комментарий исходника

```
See if two normal vectors are nearly parallel, meaning the angle between them is close to 0 degrees.

@param  Normal1 First normalized vector.
@param  Normal1 Second normalized vector.
@param  ParallelCosineThreshold Normals are parallel if absolute value of dot product (cosine of angle between them) is greater than or equal to this. For example: cos(1.0 degrees).
@return true if vectors are nearly parallel, false otherwise.
```

<a id="sym-1222387"></a>

## UE::Math::TVector::Coincident

Source/Runtime/Core/Public/Math/Vector.h, строка 1092 · prototype

```
bool UE::Math::TVector::Coincident(const TVector<T> & Normal1,const TVector<T> & Normal2,T ParallelCosineThreshold=UE_THRESH_NORMALS_ARE_PARALLEL)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222413)

Комментарий исходника

```
See if two normal vectors are coincident (nearly parallel and point in the same direction).

@param  Normal1 First normalized vector.
@param  Normal2 Second normalized vector.
@param  ParallelCosineThreshold Normals are coincident if dot product (cosine of angle between them) is greater than or equal to this. For example: cos(1.0 degrees).
@return true if vectors are coincident (nearly parallel and point in the same direction), false otherwise.
```

<a id="sym-1222388"></a>

## UE::Math::TVector::Orthogonal

Source/Runtime/Core/Public/Math/Vector.h, строка 1102 · prototype

```
bool UE::Math::TVector::Orthogonal(const TVector<T> & Normal1,const TVector<T> & Normal2,T OrthogonalCosineThreshold=UE_THRESH_NORMALS_ARE_ORTHOGONAL)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222414)

Комментарий исходника

```
See if two normal vectors are nearly orthogonal (perpendicular), meaning the angle between them is close to 90 degrees.

@param  Normal1 First normalized vector.
@param  Normal2 Second normalized vector.
@param  OrthogonalCosineThreshold Normals are orthogonal if absolute value of dot product (cosine of angle between them) is less than or equal to this. For example: cos(89.0 degrees).
@return true if vectors are orthogonal (perpendicular), false otherwise.
```

<a id="sym-1222389"></a>

## UE::Math::TVector::Coplanar

Source/Runtime/Core/Public/Math/Vector.h, строка 1114 · prototype

```
bool UE::Math::TVector::Coplanar(const TVector<T> & Base1,const TVector<T> & Normal1,const TVector<T> & Base2,const TVector<T> & Normal2,T ParallelCosineThreshold=UE_THRESH_NORMALS_ARE_PARALLEL)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222415)

Комментарий исходника

```
See if two planes are coplanar. They are coplanar if the normals are nearly parallel and the planes include the same set of points.

@param Base1 The base point in the first plane.
@param Normal1 The normal of the first plane.
@param Base2 The base point in the second plane.
@param Normal2 The normal of the second plane.
@param ParallelCosineThreshold Normals are parallel if absolute value of dot product is greater than or equal to this.
@return true if the planes are coplanar, false otherwise.
```

<a id="sym-1222390"></a>

## UE::Math::TVector::Triple

Source/Runtime/Core/Public/Math/Vector.h, строка 1124 · prototype

```
T UE::Math::TVector::Triple(const TVector<T> & X,const TVector<T> & Y,const TVector<T> & Z)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222416)

Комментарий исходника

```
Triple product of three vectors: X dot (Y cross Z).

@param X The first vector.
@param Y The second vector.
@param Z The third vector.
@return The triple product: X dot (Y cross Z).
```

<a id="sym-1222391"></a>

## UE::Math::TVector::EvaluateBezier

Source/Runtime/Core/Public/Math/Vector.h, строка 1134 · prototype

```
T UE::Math::TVector::EvaluateBezier(const TVector<T> * ControlPoints,int32 NumPoints,TArray<TVector<T>> & OutPoints)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222494)

Комментарий исходника

```
Generates a list of sample points on a Bezier curve defined by 2 points.

@param ControlPoints	Array of 4 FVectors (vert1, controlpoint1, controlpoint2, vert2).
@param NumPoints Number of samples.
@param OutPoints Receives the output samples.
@return The path length.
```

<a id="sym-1222392"></a>

## UE::Math::TVector::RadiansToDegrees

Source/Runtime/Core/Public/Math/Vector.h, строка 1142 · prototype

```
TVector<T> UE::Math::TVector::RadiansToDegrees(const TVector<T> & RadVector)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222417)

Комментарий исходника

```
Converts a vector containing radian values to a vector containing degree values.

@param RadVector	Vector containing radian values
@return Vector  containing degree values
```

<a id="sym-1222393"></a>

## UE::Math::TVector::DegreesToRadians

Source/Runtime/Core/Public/Math/Vector.h, строка 1150 · prototype

```
TVector<T> UE::Math::TVector::DegreesToRadians(const TVector<T> & DegVector)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222418)

Комментарий исходника

```
Converts a vector containing degree values to a vector containing radian values.

@param DegVector	Vector containing degree values
@return Vector containing radian values
```

<a id="sym-1222394"></a>

## UE::Math::TVector::GenerateClusterCenters

Source/Runtime/Core/Public/Math/Vector.h, строка 1161 · prototype

```
void UE::Math::TVector::GenerateClusterCenters(TArray<TVector<T>> & Clusters,const TArray<TVector<T>> & Points,int32 NumIterations,int32 NumConnectionsToBeValid)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222493)

Комментарий исходника

```
Given a current set of cluster centers, a set of points, iterate N times to move clusters to be central. 

@param Clusters Reference to array of Clusters.
@param Points Set of points.
@param NumIterations Number of iterations.
@param NumConnectionsToBeValid Sometimes you will have long strings that come off the mass of points
which happen to have been chosen as Cluster starting points.  You want to be able to disregard those.
```

<a id="sym-1222395"></a>

## UE::Math::TVector::Serialize

Source/Runtime/Core/Public/Math/Vector.h, строка 1163 · function

```
bool UE::Math::TVector::Serialize(FArchive & Ar)
```

AST · строки 1163–1167

```
1165 Операция — Ar << *this
1166 Возвращает true
```

<a id="sym-1222396"></a>

## UE::Math::TVector::Serialize

Source/Runtime/Core/Public/Math/Vector.h, строка 1169 · function

```
bool UE::Math::TVector::Serialize(FStructuredArchive::FSlot Slot)
```

AST · строки 1169–1173

```
1171 Операция — Slot << *this
1172 Возвращает true
```

<a id="sym-1222397"></a>

## UE::Math::TVector::SerializeFromMismatchedTag

Source/Runtime/Core/Public/Math/Vector.h, строка 1175 · function

```
bool UE::Math::TVector::SerializeFromMismatchedTag(FName StructTag,FStructuredArchive::FSlot Slot)
```

AST · строки 1175–1185

```
1177 Если (std::is_same_v<T, float>)
1179   Возвращает UE_SERIALIZE_VARIANT_FROM_MISMATCHED_TAG(Slot, Vector, Vector3f, Vector3d)
1181 Иначе
1183   Возвращает UE_SERIALIZE_VARIANT_FROM_MISMATCHED_TAG(Slot, Vector, Vector3d, Vector3f)
```

<a id="sym-1222398"></a>

## UE::Math::TVector::NetSerialize

Source/Runtime/Core/Public/Math/Vector.h, строка 1193 · function

```
bool UE::Math::TVector::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 1193–1212

```
1195 Вызывает Ar.UsingCustomVersion(FEngineNetworkCustomVersion::Guid)
1197 Если (Ar.EngineNetVer() >= FEngineNetworkCustomVersion::SerializeDoubleVectorsAsDoubles && Ar.EngineNetVer() != FEngineNetworkCustomVersion::Ver21AndViewPitchOnly_DONOTUSE)
1199   Операция — Ar << X << Y << Z
1201 Иначе
1203   Вызывает checkf(Ar.IsLoading(), TEXT("float -> double conversion applied outside of load!"))
1205   Объявляет — float SX, SY, SZ;
1206   Операция — Ar << SX << SY << SZ
1207   Записывает в X значение SX
1208   Записывает в Y значение SY
1209   Записывает в Z значение SZ
1211 Возвращает true
```

<a id="sym-1222399"></a>

## UE::Math::TVector::TVector

Source/Runtime/Core/Public/Math/Vector.h, строка 1216 · function

```
UE::Math::TVector::TVector(const TVector<FArg> & From)
```

AST · строки 1216–1216

```
1216 Инициализирует — : TVector<T>((T)From.X, (T)From.Y, (T)From.Z)
1216 Пустое тело функции.
```

<a id="sym-1222400"></a>

## UE::Math::operator <<

Source/Runtime/Core/Public/Math/Vector.h, строка 1225 · function

```
FArchive & UE::Math::operator <<(FArchive & Ar,TVector<float> & V)
```

Границы Ctags · строки 1225–1234

```
1229 Операция — Ar << V.X << V.Y << V.Z
1231 Вызывает V.DiagnosticCheckNaN()
1233 Возвращает Ar
```

<a id="sym-1222401"></a>

## UE::Math::operator <<

Source/Runtime/Core/Public/Math/Vector.h, строка 1242 · function

```
FArchive & UE::Math::operator <<(FArchive & Ar,TVector<double> & V)
```

Границы Ctags · строки 1242–1268

```
1246 Если (Ar.UEVer() >= EUnrealEngineObjectUE5Version::LARGE_WORLD_COORDINATES)
1248   Операция — Ar << V.X
1249   Операция — Ar << V.Y
1250   Операция — Ar << V.Z
1252 Иначе
1254   Вызывает checkf(Ar.IsLoading(), TEXT("float -> double conversion applied outside of load!"))
1256   Объявляет — float X, Y, Z;
1258   Операция — Ar << X
1259   Операция — Ar << Y
1260   Операция — Ar << Z
1262   Записывает в V значение TVector<double>(X, Y, Z)
1263 Операция — ;
1265 Вызывает V.DiagnosticCheckNaN()
1267 Возвращает Ar
```

<a id="sym-1222402"></a>

## UE::Math::operator <<

Source/Runtime/Core/Public/Math/Vector.h, строка 1277 · function

```
void UE::Math::operator <<(FStructuredArchive::FSlot Slot,TVector<float> & V)
```

AST · строки 1277–1286

```
1281 Объявляет — FStructuredArchive::FRecord Record = Slot.EnterRecord();
1282 Операция — Record << SA_VALUE(TEXT("X"), V.X)
1283 Операция — Record << SA_VALUE(TEXT("Y"), V.Y)
1284 Операция — Record << SA_VALUE(TEXT("Z"), V.Z)
1285 Вызывает V.DiagnosticCheckNaN()
```

<a id="sym-1222403"></a>

## UE::Math::operator <<

Source/Runtime/Core/Public/Math/Vector.h, строка 1295 · function

```
void UE::Math::operator <<(FStructuredArchive::FSlot Slot,TVector<double> & V)
```

AST · строки 1295–1318

```
1299 Объявляет — FStructuredArchive::FRecord Record = Slot.EnterRecord();
1301 Если (Slot.GetUnderlyingArchive().UEVer() >= EUnrealEngineObjectUE5Version::LARGE_WORLD_COORDINATES)
1303   Операция — Record << SA_VALUE(TEXT("X"), V.X)
1304   Операция — Record << SA_VALUE(TEXT("Y"), V.Y)
1305   Операция — Record << SA_VALUE(TEXT("Z"), V.Z)
1307 Иначе
1309   Вызывает checkf(Slot.GetUnderlyingArchive().IsLoading(), TEXT("float -> double conversion applied outside of load!"))
1311   Объявляет — float X, Y, Z;
1312   Операция — Record << SA_VALUE(TEXT("X"), X)
1313   Операция — Record << SA_VALUE(TEXT("Y"), Y)
1314   Операция — Record << SA_VALUE(TEXT("Z"), Z)
1315   Записывает в V значение TVector<double>(X, Y, Z)
1317 Вызывает V.DiagnosticCheckNaN()
```

<a id="sym-1222404"></a>

## UE::Math::TVector::TVector

Source/Runtime/Core/Public/Math/Vector.h, строка 1324 · function

```
UE::Math::TVector::TVector(const TVector2<T> V,T InZ)
```

AST · строки 1324–1328

```
1325 Инициализирует — : X(V.X), Y(V.Y), Z(InZ)
1327 Вызывает DiagnosticCheckNaN()
```

<a id="sym-1222405"></a>

## UE::Math::TVector::RotateAngleAxis

Source/Runtime/Core/Public/Math/Vector.h, строка 1333 · function

```
TVector<T> UE::Math::TVector::RotateAngleAxis(const T AngleDeg,const TVector<T> & Axis) const
```

AST · строки 1333–1336

```
1335 Возвращает RotateAngleAxisRad(FMath::DegreesToRadians(AngleDeg), Axis)
```

<a id="sym-1222406"></a>

## UE::Math::TVector::RotateAngleAxisRad

Source/Runtime/Core/Public/Math/Vector.h, строка 1339 · function

```
TVector<T> UE::Math::TVector::RotateAngleAxisRad(const T AngleRad,const TVector<T> & Axis) const
```

AST · строки 1339–1363

```
1341 Объявляет — T S, C;
1342 Вызывает FMath::SinCos(&S, &C, AngleRad)
1344 Объявляет — const T XX = Axis.X * Axis.X;
1345 Объявляет — const T YY = Axis.Y * Axis.Y;
1346 Объявляет — const T ZZ = Axis.Z * Axis.Z;
1348 Объявляет — const T XY = Axis.X * Axis.Y;
1349 Объявляет — const T YZ = Axis.Y * Axis.Z;
1350 Объявляет — const T ZX = Axis.Z * Axis.X;
1352 Объявляет — const T XS = Axis.X * S;
1353 Объявляет — const T YS = Axis.Y * S;
1354 Объявляет — const T ZS = Axis.Z * S;
1356 Объявляет — const T OMC = 1.f - C;
1358 Возвращает TVector<T>( (OMC * XX + C) * X + (OMC * XY - ZS) * Y + (OMC * ZX + YS) * Z, (OMC * XY + ZS) * X + (OMC * YY + C) * Y + (OMC * YZ - XS) * Z, (OMC * ZX - YS) * X + (OMC * YZ + XS) * Y + (OMC * ZZ + C) * Z )
```

<a id="sym-1222407"></a>

## UE::Math::TVector::PointsAreSame

Source/Runtime/Core/Public/Math/Vector.h, строка 1366 · function

```
bool UE::Math::TVector::PointsAreSame(const TVector<T> & P,const TVector<T> & Q)
```

AST · строки 1366–1383

```
1368 Объявляет — T Temp;
1369 Записывает в Temp значение P.X-Q.X
1370 Если ((Temp > -UE_THRESH_POINTS_ARE_SAME) && (Temp < UE_THRESH_POINTS_ARE_SAME))
1372   Записывает в Temp значение P.Y-Q.Y
1373   Если ((Temp > -UE_THRESH_POINTS_ARE_SAME) && (Temp < UE_THRESH_POINTS_ARE_SAME))
1375     Записывает в Temp значение P.Z-Q.Z
1376     Если ((Temp > -UE_THRESH_POINTS_ARE_SAME) && (Temp < UE_THRESH_POINTS_ARE_SAME))
1378       Возвращает true
1382 Возвращает false
```

<a id="sym-1222408"></a>

## UE::Math::TVector::PointsAreNear

Source/Runtime/Core/Public/Math/Vector.h, строка 1386 · function

```
bool UE::Math::TVector::PointsAreNear(const TVector<T> & Point1,const TVector<T> & Point2,T Dist)
```

AST · строки 1386–1393

```
1388 Объявляет — T Temp;
1389 Записывает в Temp значение (Point1.X - Point2.X)
1389 Если (FMath::Abs(Temp)>=Dist)
1389   Возвращает false
1390 Записывает в Temp значение (Point1.Y - Point2.Y)
1390 Если (FMath::Abs(Temp)>=Dist)
1390   Возвращает false
1391 Записывает в Temp значение (Point1.Z - Point2.Z)
1391 Если (FMath::Abs(Temp)>=Dist)
1391   Возвращает false
1392 Возвращает true
```

<a id="sym-1222409"></a>

## UE::Math::TVector::PointPlaneDist

Source/Runtime/Core/Public/Math/Vector.h, строка 1396 · function

```
T UE::Math::TVector::PointPlaneDist(const TVector<T> & Point,const TVector<T> & PlaneBase,const TVector<T> & PlaneNormal)
```

AST · строки 1396–1404

```
1403 Возвращает (Point - PlaneBase) | PlaneNormal
```

<a id="sym-1222410"></a>

## UE::Math::TVector::PointPlaneProject

Source/Runtime/Core/Public/Math/Vector.h, строка 1408 · function

```
TVector<T> UE::Math::TVector::PointPlaneProject(const TVector<T> & Point,const TVector<T> & PlaneBase,const TVector<T> & PlaneNorm)
```

AST · строки 1408–1413

```
1412 Возвращает Point - TVector<T>::PointPlaneDist(Point,PlaneBase,PlaneNorm) * PlaneNorm
```

<a id="sym-1222411"></a>

## UE::Math::TVector::VectorPlaneProject

Source/Runtime/Core/Public/Math/Vector.h, строка 1416 · function

```
TVector<T> UE::Math::TVector::VectorPlaneProject(const TVector<T> & V,const TVector<T> & PlaneNormal)
```

AST · строки 1416–1419

```
1418 Возвращает V - V.ProjectOnToNormal(PlaneNormal)
```

<a id="sym-1222412"></a>

## UE::Math::TVector::Parallel

Source/Runtime/Core/Public/Math/Vector.h, строка 1422 · function

```
bool UE::Math::TVector::Parallel(const TVector<T> & Normal1,const TVector<T> & Normal2,T ParallelCosineThreshold)
```

AST · строки 1422–1426

```
1424 Объявляет — const T NormalDot = Normal1 | Normal2;
1425 Возвращает FMath::Abs(NormalDot) >= ParallelCosineThreshold
```

<a id="sym-1222413"></a>

## UE::Math::TVector::Coincident

Source/Runtime/Core/Public/Math/Vector.h, строка 1429 · function

```
bool UE::Math::TVector::Coincident(const TVector<T> & Normal1,const TVector<T> & Normal2,T ParallelCosineThreshold)
```

AST · строки 1429–1433

```
1431 Объявляет — const T NormalDot = Normal1 | Normal2;
1432 Возвращает NormalDot >= ParallelCosineThreshold
```

<a id="sym-1222414"></a>

## UE::Math::TVector::Orthogonal

Source/Runtime/Core/Public/Math/Vector.h, строка 1436 · function

```
bool UE::Math::TVector::Orthogonal(const TVector<T> & Normal1,const TVector<T> & Normal2,T OrthogonalCosineThreshold)
```

AST · строки 1436–1440

```
1438 Объявляет — const T NormalDot = Normal1 | Normal2;
1439 Возвращает FMath::Abs(NormalDot) <= OrthogonalCosineThreshold
```

<a id="sym-1222415"></a>

## UE::Math::TVector::Coplanar

Source/Runtime/Core/Public/Math/Vector.h, строка 1443 · function

```
bool UE::Math::TVector::Coplanar(const TVector<T> & Base1,const TVector<T> & Normal1,const TVector<T> & Base2,const TVector<T> & Normal2,T ParallelCosineThreshold)
```

AST · строки 1443–1448

```
1445 Если (!TVector<T>::Parallel(Normal1,Normal2,ParallelCosineThreshold))
1445   Возвращает false
1446 Иначе
1446   Если (FMath::Abs(TVector<T>::PointPlaneDist (Base2,Base1,Normal1)) > UE_THRESH_POINT_ON_PLANE)
1446     Возвращает false
1447   Иначе
1447     Возвращает true
```

<a id="sym-1222416"></a>

## UE::Math::TVector::Triple

Source/Runtime/Core/Public/Math/Vector.h, строка 1451 · function

```
T UE::Math::TVector::Triple(const TVector<T> & X,const TVector<T> & Y,const TVector<T> & Z)
```

AST · строки 1451–1457

```
1453 Возвращает ( (X.X * (Y.Y * Z.Z - Y.Z * Z.Y)) + (X.Y * (Y.Z * Z.X - Y.X * Z.Z)) + (X.Z * (Y.X * Z.Y - Y.Y * Z.X)))
```

<a id="sym-1222417"></a>

## UE::Math::TVector::RadiansToDegrees

Source/Runtime/Core/Public/Math/Vector.h, строка 1460 · function

```
TVector<T> UE::Math::TVector::RadiansToDegrees(const TVector<T> & RadVector)
```

AST · строки 1460–1463

```
1462 Возвращает RadVector * (180.f / UE_PI)
```

<a id="sym-1222418"></a>

## UE::Math::TVector::DegreesToRadians

Source/Runtime/Core/Public/Math/Vector.h, строка 1466 · function

```
TVector<T> UE::Math::TVector::DegreesToRadians(const TVector<T> & DegVector)
```

AST · строки 1466–1469

```
1468 Возвращает DegVector * (UE_PI / 180.f)
```

<a id="sym-1222419"></a>

## UE::Math::TVector::TVector

Source/Runtime/Core/Public/Math/Vector.h, строка 1472 · function

```
UE::Math::TVector::TVector(T InF)
```

AST · строки 1472–1476

```
1473 Инициализирует — : X(InF), Y(InF), Z(InF)
1475 Вызывает DiagnosticCheckNaN()
```

<a id="sym-1222420"></a>

## UE::Math::TVector::TVector

Source/Runtime/Core/Public/Math/Vector.h, строка 1479 · function

```
UE_FORCEINLINE_HINT  UE::Math::TVector::TVector(T InF,TVectorConstInit)
```

Границы Ctags · строки 1479–1482

```
1481 Пустое тело функции.
```

<a id="sym-1222421"></a>

## UE::Math::TVector::TVector

Source/Runtime/Core/Public/Math/Vector.h, строка 1485 · function

```
UE::Math::TVector::TVector(T InX,T InY,T InZ)
```

AST · строки 1485–1489

```
1486 Инициализирует — : X(InX), Y(InY), Z(InZ)
1488 Вызывает DiagnosticCheckNaN()
```

<a id="sym-1222422"></a>

## UE::Math::TVector::TVector

Source/Runtime/Core/Public/Math/Vector.h, строка 1492 · function

```
UE::Math::TVector::TVector(const FLinearColor & InColor)
```

AST · строки 1492–1496

```
1493 Инициализирует — : X(InColor.R), Y(InColor.G), Z(InColor.B)
1495 Вызывает DiagnosticCheckNaN()
```

<a id="sym-1222423"></a>

## UE::Math::TVector::TVector

Source/Runtime/Core/Public/Math/Vector.h, строка 1500 · function

```
UE::Math::TVector::TVector(TIntVector3<IntType> InVector)
```

AST · строки 1500–1504

```
1501 Инициализирует — : X((T)InVector.X), Y((T)InVector.Y), Z((T)InVector.Z)
1503 Вызывает DiagnosticCheckNaN()
```

<a id="sym-1222424"></a>

## UE::Math::TVector::TVector

Source/Runtime/Core/Public/Math/Vector.h, строка 1508 · function

```
UE::Math::TVector::TVector(TIntPoint<IntType> A)
```

AST · строки 1508–1512

```
1509 Инициализирует — : X((T)A.X), Y((T)A.Y), Z(0.f)
1511 Вызывает DiagnosticCheckNaN()
```

<a id="sym-1222425"></a>

## UE::Math::TVector::TVector

Source/Runtime/Core/Public/Math/Vector.h, строка 1515 · function

```
UE::Math::TVector::TVector(EForceInit)
```

AST · строки 1515–1519

```
1516 Инициализирует — : X(0.0f), Y(0.0f), Z(0.0f)
1518 Вызывает DiagnosticCheckNaN()
```

<a id="sym-1222426"></a>

## UE::Math::TVector::operator ^

Source/Runtime/Core/Public/Math/Vector.h, строка 1522 · function

```
TVector<T> UE::Math::TVector::operator ^(const TVector<T> & V) const
```

AST · строки 1522–1530

```
1524 Возвращает TVector<T> ( Y * V.Z - Z * V.Y, Z * V.X - X * V.Z, X * V.Y - Y * V.X )
```

<a id="sym-1222427"></a>

## UE::Math::TVector::Cross

Source/Runtime/Core/Public/Math/Vector.h, строка 1533 · function

```
UE_FORCEINLINE_HINT TVector<T> UE::Math::TVector::Cross(const TVector<T> & V) const
```

AST · строки 1533–1536

```
1535 Возвращает *this ^ V
```

<a id="sym-1222428"></a>

## UE::Math::TVector::CrossProduct

Source/Runtime/Core/Public/Math/Vector.h, строка 1539 · function

```
UE_FORCEINLINE_HINT TVector<T> UE::Math::TVector::CrossProduct(const TVector<T> & A,const TVector<T> & B)
```

AST · строки 1539–1542

```
1541 Возвращает A ^ B
```

<a id="sym-1222429"></a>

## UE::Math::TVector::operator |

Source/Runtime/Core/Public/Math/Vector.h, строка 1545 · function

```
UE_FORCEINLINE_HINT T UE::Math::TVector::operator |(const TVector<T> & V) const
```

AST · строки 1545–1548

```
1547 Возвращает X*V.X + Y*V.Y + Z*V.Z
```

<a id="sym-1222430"></a>

## UE::Math::TVector::Dot

Source/Runtime/Core/Public/Math/Vector.h, строка 1551 · function

```
UE_FORCEINLINE_HINT T UE::Math::TVector::Dot(const TVector<T> & V) const
```

AST · строки 1551–1554

```
1553 Возвращает *this | V
```

<a id="sym-1222431"></a>

## UE::Math::TVector::DotProduct

Source/Runtime/Core/Public/Math/Vector.h, строка 1557 · function

```
UE_FORCEINLINE_HINT T UE::Math::TVector::DotProduct(const TVector<T> & A,const TVector<T> & B)
```

AST · строки 1557–1560

```
1559 Возвращает A | B
```

<a id="sym-1222432"></a>

## UE::Math::TVector::operator +

Source/Runtime/Core/Public/Math/Vector.h, строка 1563 · function

```
UE_FORCEINLINE_HINT TVector<T> UE::Math::TVector::operator +(const TVector<T> & V) const
```

AST · строки 1563–1566

```
1565 Возвращает TVector<T>(X + V.X, Y + V.Y, Z + V.Z)
```

<a id="sym-1222433"></a>

## UE::Math::TVector::operator -

Source/Runtime/Core/Public/Math/Vector.h, строка 1569 · function

```
UE_FORCEINLINE_HINT TVector<T> UE::Math::TVector::operator -(const TVector<T> & V) const
```

AST · строки 1569–1572

```
1571 Возвращает TVector<T>(X - V.X, Y - V.Y, Z - V.Z)
```

<a id="sym-1222434"></a>

## UE::Math::TVector::operator *

Source/Runtime/Core/Public/Math/Vector.h, строка 1575 · function

```
UE_FORCEINLINE_HINT TVector<T> UE::Math::TVector::operator *(const TVector<T> & V) const
```

AST · строки 1575–1578

```
1577 Возвращает TVector<T>(X * V.X, Y * V.Y, Z * V.Z)
```

<a id="sym-1222435"></a>

## UE::Math::TVector::operator /

Source/Runtime/Core/Public/Math/Vector.h, строка 1581 · function

```
UE_FORCEINLINE_HINT TVector<T> UE::Math::TVector::operator /(const TVector<T> & V) const
```

AST · строки 1581–1584

```
1583 Возвращает TVector<T>(X / V.X, Y / V.Y, Z / V.Z)
```

<a id="sym-1222436"></a>

## UE::Math::TVector::operator ==

Source/Runtime/Core/Public/Math/Vector.h, строка 1587 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TVector::operator ==(const TVector<T> & V) const
```

AST · строки 1587–1590

```
1589 Возвращает X==V.X && Y==V.Y && Z==V.Z
```

<a id="sym-1222437"></a>

## UE::Math::TVector::operator !=

Source/Runtime/Core/Public/Math/Vector.h, строка 1593 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TVector::operator !=(const TVector<T> & V) const
```

AST · строки 1593–1596

```
1595 Возвращает X!=V.X || Y!=V.Y || Z!=V.Z
```

<a id="sym-1222438"></a>

## UE::Math::TVector::Equals

Source/Runtime/Core/Public/Math/Vector.h, строка 1599 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TVector::Equals(const TVector<T> & V,T Tolerance) const
```

AST · строки 1599–1602

```
1601 Возвращает FMath::Abs(X-V.X) <= Tolerance && FMath::Abs(Y-V.Y) <= Tolerance && FMath::Abs(Z-V.Z) <= Tolerance
```

<a id="sym-1222439"></a>

## UE::Math::TVector::AllComponentsEqual

Source/Runtime/Core/Public/Math/Vector.h, строка 1605 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TVector::AllComponentsEqual(T Tolerance) const
```

AST · строки 1605–1608

```
1607 Возвращает FMath::Abs(X - Y) <= Tolerance && FMath::Abs(X - Z) <= Tolerance && FMath::Abs(Y - Z) <= Tolerance
```

<a id="sym-1222440"></a>

## UE::Math::TVector::operator -

Source/Runtime/Core/Public/Math/Vector.h, строка 1612 · function

```
UE_FORCEINLINE_HINT TVector<T> UE::Math::TVector::operator -() const
```

AST · строки 1612–1615

```
1614 Возвращает TVector<T>(-X, -Y, -Z)
```

<a id="sym-1222441"></a>

## UE::Math::TVector::operator +=

Source/Runtime/Core/Public/Math/Vector.h, строка 1619 · function

```
TVector<T> UE::Math::TVector::operator +=(const TVector<T> & V)
```

AST · строки 1619–1624

```
1621 Обновляет X операцией += с V.X
1621 Обновляет Y операцией += с V.Y
1621 Обновляет Z операцией += с V.Z
1622 Вызывает DiagnosticCheckNaN()
1623 Возвращает *this
```

<a id="sym-1222442"></a>

## UE::Math::TVector::operator -=

Source/Runtime/Core/Public/Math/Vector.h, строка 1627 · function

```
TVector<T> UE::Math::TVector::operator -=(const TVector<T> & V)
```

AST · строки 1627–1632

```
1629 Обновляет X операцией -= с V.X
1629 Обновляет Y операцией -= с V.Y
1629 Обновляет Z операцией -= с V.Z
1630 Вызывает DiagnosticCheckNaN()
1631 Возвращает *this
```

<a id="sym-1222443"></a>

## UE::Math::TVector::operator *=

Source/Runtime/Core/Public/Math/Vector.h, строка 1635 · function

```
TVector<T> UE::Math::TVector::operator *=(const TVector<T> & V)
```

AST · строки 1635–1640

```
1637 Обновляет X операцией *= с V.X
1637 Обновляет Y операцией *= с V.Y
1637 Обновляет Z операцией *= с V.Z
1638 Вызывает DiagnosticCheckNaN()
1639 Возвращает *this
```

<a id="sym-1222444"></a>

## UE::Math::TVector::operator /=

Source/Runtime/Core/Public/Math/Vector.h, строка 1643 · function

```
TVector<T> UE::Math::TVector::operator /=(const TVector<T> & V)
```

AST · строки 1643–1648

```
1645 Обновляет X операцией /= с V.X
1645 Обновляет Y операцией /= с V.Y
1645 Обновляет Z операцией /= с V.Z
1646 Вызывает DiagnosticCheckNaN()
1647 Возвращает *this
```

<a id="sym-1222445"></a>

## UE::Math::TVector::operator []

Source/Runtime/Core/Public/Math/Vector.h, строка 1651 · function

```
UE_FORCEINLINE_HINT T & UE::Math::TVector::operator [](int32 Index)
```

Возвращает результат Component с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1651–1654

```
1653 Возвращает Component(Index)
```

<a id="sym-1222446"></a>

## UE::Math::TVector::operator []

Source/Runtime/Core/Public/Math/Vector.h, строка 1657 · function

```
UE_FORCEINLINE_HINT T UE::Math::TVector::operator [](int32 Index) const
```

Возвращает результат Component с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1657–1660

```
1659 Возвращает Component(Index)
```

<a id="sym-1222447"></a>

## UE::Math::TVector::Set

Source/Runtime/Core/Public/Math/Vector.h, строка 1663 · function

```
void UE::Math::TVector::Set(T InX,T InY,T InZ)
```

AST · строки 1663–1669

```
1665 Записывает в X значение InX
1666 Записывает в Y значение InY
1667 Записывает в Z значение InZ
1668 Вызывает DiagnosticCheckNaN()
```

<a id="sym-1222448"></a>

## UE::Math::TVector::GetMax

Source/Runtime/Core/Public/Math/Vector.h, строка 1672 · function

```
UE_FORCEINLINE_HINT T UE::Math::TVector::GetMax() const
```

AST · строки 1672–1675

```
1674 Возвращает FMath::Max(FMath::Max(X,Y),Z)
```

<a id="sym-1222449"></a>

## UE::Math::TVector::GetAbsMax

Source/Runtime/Core/Public/Math/Vector.h, строка 1678 · function

```
UE_FORCEINLINE_HINT T UE::Math::TVector::GetAbsMax() const
```

AST · строки 1678–1681

```
1680 Возвращает FMath::Max(FMath::Max(FMath::Abs(X),FMath::Abs(Y)),FMath::Abs(Z))
```

<a id="sym-1222450"></a>

## UE::Math::TVector::GetMin

Source/Runtime/Core/Public/Math/Vector.h, строка 1684 · function

```
UE_FORCEINLINE_HINT T UE::Math::TVector::GetMin() const
```

AST · строки 1684–1687

```
1686 Возвращает FMath::Min(FMath::Min(X,Y),Z)
```

<a id="sym-1222451"></a>

## UE::Math::TVector::GetAbsMin

Source/Runtime/Core/Public/Math/Vector.h, строка 1690 · function

```
UE_FORCEINLINE_HINT T UE::Math::TVector::GetAbsMin() const
```

AST · строки 1690–1693

```
1692 Возвращает FMath::Min(FMath::Min(FMath::Abs(X),FMath::Abs(Y)),FMath::Abs(Z))
```

<a id="sym-1222452"></a>

## UE::Math::TVector::ComponentMin

Source/Runtime/Core/Public/Math/Vector.h, строка 1696 · function

```
UE_FORCEINLINE_HINT TVector<T> UE::Math::TVector::ComponentMin(const TVector<T> & Other) const
```

AST · строки 1696–1699

```
1698 Возвращает TVector<T>(FMath::Min(X, Other.X), FMath::Min(Y, Other.Y), FMath::Min(Z, Other.Z))
```

<a id="sym-1222453"></a>

## UE::Math::TVector::ComponentMax

Source/Runtime/Core/Public/Math/Vector.h, строка 1702 · function

```
UE_FORCEINLINE_HINT TVector<T> UE::Math::TVector::ComponentMax(const TVector<T> & Other) const
```

AST · строки 1702–1705

```
1704 Возвращает TVector<T>(FMath::Max(X, Other.X), FMath::Max(Y, Other.Y), FMath::Max(Z, Other.Z))
```

<a id="sym-1222454"></a>

## UE::Math::TVector::GetAbs

Source/Runtime/Core/Public/Math/Vector.h, строка 1708 · function

```
UE_FORCEINLINE_HINT TVector<T> UE::Math::TVector::GetAbs() const
```

AST · строки 1708–1711

```
1710 Возвращает TVector<T>(FMath::Abs(X), FMath::Abs(Y), FMath::Abs(Z))
```

<a id="sym-1222455"></a>

## UE::Math::TVector::Size

Source/Runtime/Core/Public/Math/Vector.h, строка 1714 · function

```
UE_FORCEINLINE_HINT T UE::Math::TVector::Size() const
```

Возвращает результат FMath::Sqrt с аргументами X*X + Y*Y + Z*Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1714–1717

```
1716 Возвращает FMath::Sqrt(X*X + Y*Y + Z*Z)
```

<a id="sym-1222456"></a>

## UE::Math::TVector::Length

Source/Runtime/Core/Public/Math/Vector.h, строка 1720 · function

```
UE_FORCEINLINE_HINT T UE::Math::TVector::Length() const
```

Возвращает результат Size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1720–1723

```
1722 Возвращает Size()
```

<a id="sym-1222457"></a>

## UE::Math::TVector::SizeSquared

Source/Runtime/Core/Public/Math/Vector.h, строка 1726 · function

```
UE_FORCEINLINE_HINT T UE::Math::TVector::SizeSquared() const
```

AST · строки 1726–1729

```
1728 Возвращает X*X + Y*Y + Z*Z
```

<a id="sym-1222458"></a>

## UE::Math::TVector::SquaredLength

Source/Runtime/Core/Public/Math/Vector.h, строка 1732 · function

```
UE_FORCEINLINE_HINT T UE::Math::TVector::SquaredLength() const
```

Возвращает результат SizeSquared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1732–1735

```
1734 Возвращает SizeSquared()
```

<a id="sym-1222459"></a>

## UE::Math::TVector::Size2D

Source/Runtime/Core/Public/Math/Vector.h, строка 1738 · function

```
UE_FORCEINLINE_HINT T UE::Math::TVector::Size2D() const
```

Возвращает результат FMath::Sqrt с аргументами X*X + Y*Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1738–1741

```
1740 Возвращает FMath::Sqrt(X*X + Y*Y)
```

<a id="sym-1222460"></a>

## UE::Math::TVector::SizeSquared2D

Source/Runtime/Core/Public/Math/Vector.h, строка 1744 · function

```
UE_FORCEINLINE_HINT T UE::Math::TVector::SizeSquared2D() const
```

AST · строки 1744–1747

```
1746 Возвращает X*X + Y*Y
```

<a id="sym-1222461"></a>

## UE::Math::TVector::IsNearlyZero

Source/Runtime/Core/Public/Math/Vector.h, строка 1750 · function

```
bool UE::Math::TVector::IsNearlyZero(T Tolerance) const
```

AST · строки 1750–1756

```
1752 Возвращает FMath::Abs(X)<=Tolerance && FMath::Abs(Y)<=Tolerance && FMath::Abs(Z)<=Tolerance
```

<a id="sym-1222462"></a>

## UE::Math::TVector::IsZero

Source/Runtime/Core/Public/Math/Vector.h, строка 1759 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TVector::IsZero() const
```

AST · строки 1759–1762

```
1761 Возвращает X==0.f && Y==0.f && Z==0.f
```

<a id="sym-1222463"></a>

## UE::Math::TVector::Normalize

Source/Runtime/Core/Public/Math/Vector.h, строка 1765 · function

```
bool UE::Math::TVector::Normalize(T Tolerance)
```

AST · строки 1765–1775

```
1767 Объявляет — const T SquareSum = X*X + Y*Y + Z*Z;
1768 Если (SquareSum > Tolerance)
1770   Объявляет — const T Scale = FMath::InvSqrt(SquareSum);
1771   Обновляет X операцией *= с Scale
1771   Обновляет Y операцией *= с Scale
1771   Обновляет Z операцией *= с Scale
1772   Возвращает true
1774 Возвращает false
```

<a id="sym-1222464"></a>

## UE::Math::TVector::IsUnit

Source/Runtime/Core/Public/Math/Vector.h, строка 1778 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TVector::IsUnit(T LengthSquaredTolerance) const
```

AST · строки 1778–1781

```
1780 Возвращает FMath::Abs(1.0f - SizeSquared()) < LengthSquaredTolerance
```

<a id="sym-1222465"></a>

## UE::Math::TVector::IsNormalized

Source/Runtime/Core/Public/Math/Vector.h, строка 1784 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TVector::IsNormalized() const
```

AST · строки 1784–1787

```
1786 Возвращает (FMath::Abs(1.f - SizeSquared()) < UE_THRESH_VECTOR_NORMALIZED)
```

<a id="sym-1222466"></a>

## UE::Math::TVector::ToDirectionAndLength

Source/Runtime/Core/Public/Math/Vector.h, строка 1790 · function

```
void UE::Math::TVector::ToDirectionAndLength(TVector<T> & OutDir,double & OutLength) const
```

AST · строки 1790–1802

```
1792 Записывает в OutLength значение Size()
1793 Если (OutLength > UE_SMALL_NUMBER)
1795   Объявляет — T OneOverLength = T(1.0 / OutLength);
1796   Записывает в OutDir значение TVector<T>(X * OneOverLength, Y * OneOverLength, Z * OneOverLength)
1798 Иначе
1800   Записывает в OutDir значение ZeroVector
```

<a id="sym-1222467"></a>

## UE::Math::TVector::ToDirectionAndLength

Source/Runtime/Core/Public/Math/Vector.h, строка 1805 · function

```
void UE::Math::TVector::ToDirectionAndLength(TVector<T> & OutDir,float & OutLength) const
```

AST · строки 1805–1817

```
1807 Записывает в OutLength значение (float)Size()
1808 Если (OutLength > UE_SMALL_NUMBER)
1810   Объявляет — float OneOverLength = 1.0f / OutLength;
1811   Записывает в OutDir значение TVector<T>(X * OneOverLength, Y * OneOverLength, Z * OneOverLength)
1813 Иначе
1815   Записывает в OutDir значение ZeroVector
```

<a id="sym-1222468"></a>

## UE::Math::TVector::GetSignVector

Source/Runtime/Core/Public/Math/Vector.h, строка 1821 · function

```
TVector<T> UE::Math::TVector::GetSignVector() const
```

AST · строки 1821–1829

```
1823 Возвращает TVector<T> ( FMath::FloatSelect(X, (T)1, (T)-1), // LWC_TODO: Templatize FMath functionality FMath::FloatSelect(Y, (T)1, (T)-1), FMath::FloatSelect(Z, (T)1, (T)-1) )
```

<a id="sym-1222469"></a>

## UE::Math::TVector::Projection

Source/Runtime/Core/Public/Math/Vector.h, строка 1832 · function

```
TVector<T> UE::Math::TVector::Projection() const
```

AST · строки 1832–1836

```
1834 Объявляет — const T RZ = 1.f/Z;
1835 Возвращает TVector<T>(X*RZ, Y*RZ, 1)
```

<a id="sym-1222470"></a>

## UE::Math::TVector::GetUnsafeNormal

Source/Runtime/Core/Public/Math/Vector.h, строка 1839 · function

```
TVector<T> UE::Math::TVector::GetUnsafeNormal() const
```

AST · строки 1839–1843

```
1841 Объявляет — const T Scale = FMath::InvSqrt(X*X+Y*Y+Z*Z);
1842 Возвращает TVector<T>(X*Scale, Y*Scale, Z*Scale)
```

<a id="sym-1222471"></a>

## UE::Math::TVector::GetUnsafeNormal2D

Source/Runtime/Core/Public/Math/Vector.h, строка 1846 · function

```
TVector<T> UE::Math::TVector::GetUnsafeNormal2D() const
```

AST · строки 1846–1850

```
1848 Объявляет — const T Scale = FMath::InvSqrt(X * X + Y * Y);
1849 Возвращает TVector<T>(X*Scale, Y*Scale, 0)
```

<a id="sym-1222472"></a>

## UE::Math::TVector::GridSnap

Source/Runtime/Core/Public/Math/Vector.h, строка 1853 · function

```
UE_FORCEINLINE_HINT TVector<T> UE::Math::TVector::GridSnap(const T & GridSz) const
```

AST · строки 1853–1856

```
1855 Возвращает TVector<T>(FMath::GridSnap(X, GridSz),FMath::GridSnap(Y, GridSz),FMath::GridSnap(Z, GridSz))
```

<a id="sym-1222473"></a>

## UE::Math::TVector::BoundToCube

Source/Runtime/Core/Public/Math/Vector.h, строка 1859 · function

```
TVector<T> UE::Math::TVector::BoundToCube(T Radius) const
```

AST · строки 1859–1867

```
1861 Возвращает TVector<T> ( FMath::Clamp(X,-Radius,Radius), FMath::Clamp(Y,-Radius,Radius), FMath::Clamp(Z,-Radius,Radius) )
```

<a id="sym-1222474"></a>

## UE::Math::TVector::BoundToBox

Source/Runtime/Core/Public/Math/Vector.h, строка 1870 · function

```
TVector<T> UE::Math::TVector::BoundToBox(const TVector<T> & Min,const TVector<T> & Max) const
```

AST · строки 1870–1878

```
1872 Возвращает TVector<T> ( FMath::Clamp(X, Min.X, Max.X), FMath::Clamp(Y, Min.Y, Max.Y), FMath::Clamp(Z, Min.Z, Max.Z) )
```

<a id="sym-1222475"></a>

## UE::Math::TVector::GetClampedToSize

Source/Runtime/Core/Public/Math/Vector.h, строка 1882 · function

```
TVector<T> UE::Math::TVector::GetClampedToSize(T Min,T Max) const
```

AST · строки 1882–1890

```
1884 Объявляет — T VecSize = Size();
1885 Объявляет — const TVector<T> VecDir = (VecSize > UE_SMALL_NUMBER) ? (*this/VecSize) : ZeroVector;
1887 Записывает в VecSize значение FMath::Clamp(VecSize, Min, Max)
1889 Возвращает VecSize * VecDir
```

<a id="sym-1222476"></a>

## UE::Math::TVector::GetClampedToSize2D

Source/Runtime/Core/Public/Math/Vector.h, строка 1893 · function

```
TVector<T> UE::Math::TVector::GetClampedToSize2D(T Min,T Max) const
```

AST · строки 1893–1901

```
1895 Объявляет — T VecSize2D = Size2D();
1896 Объявляет — const TVector<T> VecDir = (VecSize2D > UE_SMALL_NUMBER) ? (*this/VecSize2D) : ZeroVector;
1898 Записывает в VecSize2D значение FMath::Clamp(VecSize2D, Min, Max)
1900 Возвращает TVector<T>(VecSize2D * VecDir.X, VecSize2D * VecDir.Y, Z)
```

<a id="sym-1222477"></a>

## UE::Math::TVector::GetClampedToMaxSize

Source/Runtime/Core/Public/Math/Vector.h, строка 1904 · function

```
TVector<T> UE::Math::TVector::GetClampedToMaxSize(T MaxSize) const
```

AST · строки 1904–1921

```
1906 Если (MaxSize < UE_KINDA_SMALL_NUMBER)
1908   Возвращает ZeroVector
1911 Объявляет — const T VSq = SizeSquared();
1912 Если (VSq > FMath::Square(MaxSize))
1914   Объявляет — const T Scale = MaxSize * FMath::InvSqrt(VSq);
1915   Возвращает TVector<T>(X*Scale, Y*Scale, Z*Scale)
1917 Иначе
1919   Возвращает *this
```

<a id="sym-1222478"></a>

## UE::Math::TVector::GetClampedToMaxSize2D

Source/Runtime/Core/Public/Math/Vector.h, строка 1924 · function

```
TVector<T> UE::Math::TVector::GetClampedToMaxSize2D(T MaxSize) const
```

AST · строки 1924–1941

```
1926 Если (MaxSize < UE_KINDA_SMALL_NUMBER)
1928   Возвращает TVector<T>(0.f, 0.f, Z)
1931 Объявляет — const T VSq2D = SizeSquared2D();
1932 Если (VSq2D > FMath::Square(MaxSize))
1934   Объявляет — const T Scale = MaxSize * FMath::InvSqrt(VSq2D);
1935   Возвращает TVector<T>(X*Scale, Y*Scale, Z)
1937 Иначе
1939   Возвращает *this
```

<a id="sym-1222479"></a>

## UE::Math::TVector::AddBounded

Source/Runtime/Core/Public/Math/Vector.h, строка 1944 · function

```
UE_FORCEINLINE_HINT void UE::Math::TVector::AddBounded(const TVector<T> & V,T Radius)
```

AST · строки 1944–1947

```
1946 Записывает в *this значение (*this + V).BoundToCube(Radius)
```

<a id="sym-1222480"></a>

## UE::Math::TVector::Component

Source/Runtime/Core/Public/Math/Vector.h, строка 1950 · function

```
T & UE::Math::TVector::Component(int32 Index)
```

Границы Ctags с фрагментами · строки 1950–1956

```
1952 Вызывает check(IsValidIndex(Index))
1953 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return XYZ[Index];
1955 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1222481"></a>

## UE::Math::TVector::Component

Source/Runtime/Core/Public/Math/Vector.h, строка 1959 · function

```
T UE::Math::TVector::Component(int32 Index) const
```

AST с фрагментами · строки 1959–1965

```
1961 Вызывает check(IsValidIndex(Index))
1962 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return XYZ[Index];
1964 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1222482"></a>

## UE::Math::TVector::IsValidIndex

Source/Runtime/Core/Public/Math/Vector.h, строка 1968 · function

```
bool UE::Math::TVector::IsValidIndex(int32 Index) const
```

AST · строки 1968–1971

```
1970 Возвращает (Index >= 0) && (Index < NumComponents)
```

<a id="sym-1222483"></a>

## UE::Math::TVector::GetComponentForAxis

Source/Runtime/Core/Public/Math/Vector.h, строка 1974 · function

```
T UE::Math::TVector::GetComponentForAxis(EAxis::Type Axis) const
```

AST · строки 1974–1988

```
1976 Выбор ветви — switch (Axis)
1978   Ветка EAxis::X
1979     Возвращает X
1980   Ветка EAxis::Y
1981     Возвращает Y
1982   Ветка EAxis::Z
1983     Возвращает Z
1984   Ветка EAxis::None
1985   Ветка default
1986     Возвращает 0.f
```

<a id="sym-1222484"></a>

## UE::Math::TVector::SetComponentForAxis

Source/Runtime/Core/Public/Math/Vector.h, строка 1991 · function

```
void UE::Math::TVector::SetComponentForAxis(EAxis::Type Axis,T Component)
```

AST · строки 1991–2008

```
1993 Выбор ветви — switch (Axis)
1995   Ветка EAxis::X
1996     Записывает в X значение Component
1997     Выходит из ближайшего цикла или switch — break;
1998   Ветка EAxis::Y
1999     Записывает в Y значение Component
2000     Выходит из ближайшего цикла или switch — break;
2001   Ветка EAxis::Z
2002     Записывает в Z значение Component
2003     Выходит из ближайшего цикла или switch — break;
2004   Ветка EAxis::None
2005   Ветка default
2006     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1222485"></a>

## UE::Math::TVector::Reciprocal

Source/Runtime/Core/Public/Math/Vector.h, строка 2011 · function

```
TVector<T> UE::Math::TVector::Reciprocal() const
```

AST · строки 2011–2040

```
2013 Объявляет — TVector<T> RecVector;
2014 Если (X!=0.f)
2016   Записывает в RecVector.X значение 1.f/X
2018 Иначе
2020   Записывает в RecVector.X значение UE_BIG_NUMBER
2022 Если (Y!=0.f)
2024   Записывает в RecVector.Y значение 1.f/Y
2026 Иначе
2028   Записывает в RecVector.Y значение UE_BIG_NUMBER
2030 Если (Z!=0.f)
2032   Записывает в RecVector.Z значение 1.f/Z
2034 Иначе
2036   Записывает в RecVector.Z значение UE_BIG_NUMBER
2039 Возвращает RecVector
```

<a id="sym-1222486"></a>

## UE::Math::TVector::IsUniform

Source/Runtime/Core/Public/Math/Vector.h, строка 2046 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TVector::IsUniform(T Tolerance) const
```

Возвращает результат AllComponentsEqual с аргументами Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2046–2049

```
2048 Возвращает AllComponentsEqual(Tolerance)
```

<a id="sym-1222487"></a>

## UE::Math::TVector::MirrorByVector

Source/Runtime/Core/Public/Math/Vector.h, строка 2052 · function

```
UE_FORCEINLINE_HINT TVector<T> UE::Math::TVector::MirrorByVector(const TVector<T> & MirrorNormal) const
```

AST · строки 2052–2055

```
2054 Возвращает *this - MirrorNormal * (2.f * (*this | MirrorNormal))
```

<a id="sym-1222488"></a>

## UE::Math::TVector::GetSafeNormal

Source/Runtime/Core/Public/Math/Vector.h, строка 2058 · function

```
TVector<T> UE::Math::TVector::GetSafeNormal(T Tolerance,const TVector<T> & ResultIfZero) const
```

AST · строки 2058–2073

```
2060 Объявляет — const T SquareSum = X*X + Y*Y + Z*Z;
2063 Если (SquareSum == 1.f)
2065   Возвращает *this
2067 Иначе
2067   Если (SquareSum < Tolerance)
2069     Возвращает ResultIfZero
2071 Объявляет — const T Scale = (T)FMath::InvSqrt(SquareSum);
2072 Возвращает TVector<T>(X*Scale, Y*Scale, Z*Scale)
```

<a id="sym-1222489"></a>

## UE::Math::TVector::GetSafeNormal2D

Source/Runtime/Core/Public/Math/Vector.h, строка 2076 · function

```
TVector<T> UE::Math::TVector::GetSafeNormal2D(T Tolerance,const TVector<T> & ResultIfZero) const
```

AST · строки 2076–2099

```
2078 Объявляет — const T SquareSum = X*X + Y*Y;
2081 Если (SquareSum == 1.f)
2083   Если (Z == 0.f)
2085     Возвращает *this
2087   Иначе
2089     Возвращает TVector<T>(X, Y, 0.f)
2092 Иначе
2092   Если (SquareSum < Tolerance)
2094     Возвращает ResultIfZero
2097 Объявляет — const T Scale = FMath::InvSqrt(SquareSum);
2098 Возвращает TVector<T>(X*Scale, Y*Scale, 0.f)
```

<a id="sym-1222490"></a>

## UE::Math::TVector::CosineAngle2D

Source/Runtime/Core/Public/Math/Vector.h, строка 2102 · function

```
T UE::Math::TVector::CosineAngle2D(TVector<T> B) const
```

AST · строки 2102–2110

```
2104 Объявляет — TVector<T> A(*this);
2105 Записывает в A.Z значение 0.0f
2106 Записывает в B.Z значение 0.0f
2107 Вызывает A.Normalize()
2108 Вызывает B.Normalize()
2109 Возвращает A | B
```

<a id="sym-1222491"></a>

## UE::Math::TVector::ProjectOnTo

Source/Runtime/Core/Public/Math/Vector.h, строка 2113 · function

```
UE_FORCEINLINE_HINT TVector<T> UE::Math::TVector::ProjectOnTo(const TVector<T> & A) const
```

AST · строки 2113–2116

```
2115 Возвращает (A * ((*this | A) / (A | A)))
```

<a id="sym-1222492"></a>

## UE::Math::TVector::ProjectOnToNormal

Source/Runtime/Core/Public/Math/Vector.h, строка 2119 · function

```
UE_FORCEINLINE_HINT TVector<T> UE::Math::TVector::ProjectOnToNormal(const TVector<T> & Normal) const
```

AST · строки 2119–2122

```
2121 Возвращает (Normal * (*this | Normal))
```

<a id="sym-1222493"></a>

## UE::Math::TVector::GenerateClusterCenters

Source/Runtime/Core/Public/Math/Vector.h, строка 2126 · function

```
void UE::Math::TVector::GenerateClusterCenters(TArray<TVector<T>> & Clusters,const TArray<TVector<T>> & Points,int32 NumIterations,int32 NumConnectionsToBeValid)
```

AST · строки 2126–2190

```
2128 Операция — struct FClusterMovedHereToMakeCompile { TVector<T> ClusterPosAccum; int32 ClusterSize; }
2135 Если (Points.Num() == 0 || Clusters.Num() == 0)
2137   Завершает вызов без значения
2141 Объявляет — TArray<FClusterMovedHereToMakeCompile> ClusterData;
2142 Вызывает ClusterData.AddZeroed(Clusters.Num())
2145 Цикл — for (int32 ItCount = 0; ItCount < NumIterations; ItCount++)
2148   Цикл — for (int32 i = 0; i < Points.Num(); i++)
2150     Объявляет — const TVector<T>& Pos = Points[i];
2153     Объявляет — int32 NearestClusterIndex = INDEX_NONE;
2154     Объявляет — T NearestClusterDistSqr = UE_BIG_NUMBER;
2155     Цикл — for (int32 j = 0; j < Clusters.Num(); j++)
2157       Объявляет — const T DistSqr = (Pos - Clusters[j]).SizeSquared();
2158       Если (DistSqr < NearestClusterDistSqr)
2160         Записывает в NearestClusterDistSqr значение DistSqr
2161         Записывает в NearestClusterIndex значение j
2165     Если (NearestClusterIndex != INDEX_NONE)
2167       Обновляет ClusterData[NearestClusterIndex].ClusterPosAccum операцией += с Pos
2168       Операция — ClusterData[NearestClusterIndex].ClusterSize++
2173   Цикл — for (int32 i = 0; i < Clusters.Num(); i++)
2175     Если (ClusterData[i].ClusterSize > 0)
2177       Записывает в Clusters[i] значение ClusterData[i].ClusterPosAccum / (T)ClusterData[i].ClusterSize
2183 Цикл — for (int32 i = 0; i < ClusterData.Num(); i++)
2185   Если (ClusterData[i].ClusterSize < NumConnectionsToBeValid)
2187     Вызывает Clusters.RemoveAt(i)
```

<a id="sym-1222494"></a>

## UE::Math::TVector::EvaluateBezier

Source/Runtime/Core/Public/Math/Vector.h, строка 2193 · function

```
T UE::Math::TVector::EvaluateBezier(const TVector<T> * ControlPoints,int32 NumPoints,TArray<TVector<T>> & OutPoints)
```

AST · строки 2193–2242

```
2195 Вызывает check(ControlPoints)
2196 Вызывает check(NumPoints >= 2)
2199 Объявляет — const T q = 1.f / (T)(NumPoints - 1);
2202 Объявляет — const TVector<T>& P0 = ControlPoints[0];
2203 Объявляет — const TVector<T>& P1 = ControlPoints[1];
2204 Объявляет — const TVector<T>& P2 = ControlPoints[2];
2205 Объявляет — const TVector<T>& P3 = ControlPoints[3];
2208 Объявляет — const TVector<T> a = P0;
2209 Объявляет — const TVector<T> b = 3 * (P1 - P0);
2210 Объявляет — const TVector<T> c = 3 * (P2 - 2 * P1 + P0);
2211 Объявляет — const TVector<T> d = P3 - 3 * P2 + 3 * P1 - P0;
2214 Объявляет — TVector<T> S = a;
2215 Объявляет — TVector<T> U = b * q + c * q * q + d * q * q * q;
2216 Объявляет — TVector<T> V = 2 * c * q * q + 6 * d * q * q * q;
2217 Объявляет — TVector<T> W = 6 * d * q * q * q;
2220 Объявляет — T Length = 0;
2222 Объявляет — TVector<T> OldPos = P0;
2223 Вызывает OutPoints.Add(P0)
2225 Цикл — for (int32 i = 1; i < NumPoints; ++i)
2228   Обновляет S операцией += с U
2229   Обновляет U операцией += с V
2230   Обновляет V операцией += с W
2234   Обновляет Length операцией += с TVector<T>::Dist(S, OldPos)
2235   Записывает в OldPos значение S
2237   Вызывает OutPoints.Add(S)
2241 Возвращает Length
```

<a id="sym-1222495"></a>

## UE::Math::TVector::CreateOrthonormalBasis

Source/Runtime/Core/Public/Math/Vector.h, строка 2245 · function

```
void UE::Math::TVector::CreateOrthonormalBasis(TVector<T> & XAxis,TVector<T> & YAxis,TVector<T> & ZAxis)
```

AST · строки 2245–2267

```
2248 Обновляет XAxis операцией -= с (XAxis | ZAxis) / (ZAxis | ZAxis) * ZAxis
2249 Обновляет YAxis операцией -= с (YAxis | ZAxis) / (ZAxis | ZAxis) * ZAxis
2252 Если (XAxis.SizeSquared() < UE_DELTA * UE_DELTA)
2254   Записывает в XAxis значение YAxis ^ ZAxis
2258 Если (YAxis.SizeSquared() < UE_DELTA * UE_DELTA)
2260   Записывает в YAxis значение XAxis ^ ZAxis
2264 Вызывает XAxis.Normalize()
2265 Вызывает YAxis.Normalize()
2266 Вызывает ZAxis.Normalize()
```

<a id="sym-1222496"></a>

## UE::Math::TVector::UnwindEuler

Source/Runtime/Core/Public/Math/Vector.h, строка 2270 · function

```
void UE::Math::TVector::UnwindEuler()
```

AST · строки 2270–2275

```
2272 Записывает в X значение FMath::UnwindDegrees(X)
2273 Записывает в Y значение FMath::UnwindDegrees(Y)
2274 Записывает в Z значение FMath::UnwindDegrees(Z)
```

<a id="sym-1222497"></a>

## UE::Math::TVector::FindBestAxisVectors

Source/Runtime/Core/Public/Math/Vector.h, строка 2278 · function

```
void UE::Math::TVector::FindBestAxisVectors(TVector<T> & Axis1,TVector<T> & Axis2) const
```

AST · строки 2278–2291

```
2280 Объявляет — const T NX = FMath::Abs(X);
2281 Объявляет — const T NY = FMath::Abs(Y);
2282 Объявляет — const T NZ = FMath::Abs(Z);
2285 Если (NZ > NX && NZ > NY)
2285   Записывает в Axis1 значение TVector<T>(1, 0, 0)
2286 Иначе
2286   Записывает в Axis1 значение TVector<T>(0, 0, 1)
2288 Объявляет — TVector<T> Tmp = Axis1 - *this * (Axis1 | *this);
2289 Записывает в Axis1 значение Tmp.GetSafeNormal()
2290 Записывает в Axis2 значение Axis1 ^ *this
```

<a id="sym-1222498"></a>

## UE::Math::TVector::ContainsNaN

Source/Runtime/Core/Public/Math/Vector.h, строка 2294 · function

```
bool UE::Math::TVector::ContainsNaN() const
```

AST · строки 2294–2299

```
2296 Возвращает (!FMath::IsFinite(X) || !FMath::IsFinite(Y) || !FMath::IsFinite(Z))
```

<a id="sym-1222499"></a>

## UE::Math::TVector::ToString

Source/Runtime/Core/Public/Math/Vector.h, строка 2302 · function

```
UE_FORCEINLINE_HINT FString UE::Math::TVector::ToString() const
```

AST · строки 2302–2305

```
2304 Возвращает FString::Printf(TEXT("X=%3.3f Y=%3.3f Z=%3.3f"), X, Y, Z)
```

<a id="sym-1222500"></a>

## UE::Math::TVector::ToText

Source/Runtime/Core/Public/Math/Vector.h, строка 2308 · function

```
FText UE::Math::TVector::ToText() const
```

AST · строки 2308–2316

```
2310 Объявляет — FFormatNamedArguments Args;
2311 Вызывает Args.Add(TEXT("X"), X)
2312 Вызывает Args.Add(TEXT("Y"), Y)
2313 Вызывает Args.Add(TEXT("Z"), Z)
2315 Возвращает FText::Format(NSLOCTEXT("Core", "Vector3", "X={X} Y={Y} Z={Z}"), Args)
```

<a id="sym-1222501"></a>

## UE::Math::TVector::ToCompactText

Source/Runtime/Core/Public/Math/Vector.h, строка 2319 · function

```
FText UE::Math::TVector::ToCompactText() const
```

AST · строки 2319–2369

```
2321 Если (IsNearlyZero())
2323   Возвращает NSLOCTEXT("Core", "Vector3_CompactZeroVector", "V(0)")
2326 Объявляет — const bool XIsNotZero = !FMath::IsNearlyZero(X);
2327 Объявляет — const bool YIsNotZero = !FMath::IsNearlyZero(Y);
2328 Объявляет — const bool ZIsNotZero = !FMath::IsNearlyZero(Z);
2330 Объявляет — FNumberFormattingOptions FormatRules;
2331 Записывает в FormatRules.MinimumFractionalDigits значение 2
2332 Записывает в FormatRules.MinimumIntegralDigits значение 0
2334 Объявляет — FFormatNamedArguments Args;
2335 Вызывает Args.Add(TEXT("X"), FText::AsNumber(X, &FormatRules))
2336 Вызывает Args.Add(TEXT("Y"), FText::AsNumber(Y, &FormatRules))
2337 Вызывает Args.Add(TEXT("Z"), FText::AsNumber(Z, &FormatRules))
2339 Если (XIsNotZero && YIsNotZero && ZIsNotZero)
2341   Возвращает FText::Format(NSLOCTEXT("Core", "Vector3_CompactXYZ", "V(X={X}, Y={Y}, Z={Z})"), Args)
2343 Иначе
2343   Если (!XIsNotZero && YIsNotZero && ZIsNotZero)
2345     Возвращает FText::Format(NSLOCTEXT("Core", "Vector3_CompactYZ", "V(Y={Y}, Z={Z})"), Args)
2347   Иначе
2347     Если (XIsNotZero && !YIsNotZero && ZIsNotZero)
2349       Возвращает FText::Format(NSLOCTEXT("Core", "Vector3_CompactXZ", "V(X={X}, Z={Z})"), Args)
2351     Иначе
2351       Если (XIsNotZero && YIsNotZero && !ZIsNotZero)
2353         Возвращает FText::Format(NSLOCTEXT("Core", "Vector3_CompactXY", "V(X={X}, Y={Y})"), Args)
2355       Иначе
2355         Если (!XIsNotZero && !YIsNotZero && ZIsNotZero)
2357           Возвращает FText::Format(NSLOCTEXT("Core", "Vector3_CompactZ", "V(Z={Z})"), Args)
2359         Иначе
2359           Если (XIsNotZero && !YIsNotZero && !ZIsNotZero)
2361             Возвращает FText::Format(NSLOCTEXT("Core", "Vector3_CompactX", "V(X={X})"), Args)
2363           Иначе
2363             Если (!XIsNotZero && YIsNotZero && !ZIsNotZero)
2365               Возвращает FText::Format(NSLOCTEXT("Core", "Vector3_CompactY", "V(Y={Y})"), Args)
2368 Возвращает NSLOCTEXT("Core", "Vector3_CompactZeroVector", "V(0)")
```

<a id="sym-1222502"></a>

## UE::Math::TVector::ToCompactString

Source/Runtime/Core/Public/Math/Vector.h, строка 2372 · function

```
FString UE::Math::TVector::ToCompactString() const
```

AST · строки 2372–2406

```
2374 Если (IsNearlyZero())
2376   Возвращает FString("V(0)")
2379 Объявляет — FString ReturnString("V(");
2380 Объявляет — bool bIsEmptyString = true;
2381 Если (!FMath::IsNearlyZero(X))
2383   Обновляет ReturnString операцией += с FString::Printf(TEXT("X=%.2f"), X)
2384   Записывает в bIsEmptyString значение false
2386 Если (!FMath::IsNearlyZero(Y))
2388   Если (!bIsEmptyString)
2390     Обновляет ReturnString операцией += с FString(", ")
2392   Обновляет ReturnString операцией += с FString::Printf(TEXT("Y=%.2f"), Y)
2393   Записывает в bIsEmptyString значение false
2395 Если (!FMath::IsNearlyZero(Z))
2397   Если (!bIsEmptyString)
2399     Обновляет ReturnString операцией += с FString(", ")
2401   Обновляет ReturnString операцией += с FString::Printf(TEXT("Z=%.2f"), Z)
2402   Записывает в bIsEmptyString значение false
2404 Обновляет ReturnString операцией += с FString(")")
2405 Возвращает ReturnString
```

<a id="sym-1222503"></a>

## UE::Math::TVector::InitFromCompactString

Source/Runtime/Core/Public/Math/Vector.h, строка 2409 · function

```
bool UE::Math::TVector::InitFromCompactString(const FString & InSourceString)
```

AST · строки 2409–2421

```
2411 Записывает в X значение Y = Z = 0
2413 Если (FCString::Strifind(*InSourceString, TEXT("V(0)")) != nullptr)
2415   Возвращает true
2418 Объявляет — const bool bSuccessful = FParse::Value(*InSourceString, TEXT("X="), X) | FParse::Value(*InSourceString, TEXT("Y="), Y) | FParse::Value(*InSourceString, TEXT("Z="), Z);
2420 Возвращает bSuccessful
```

<a id="sym-1222504"></a>

## UE::Math::TVector::InitFromString

Source/Runtime/Core/Public/Math/Vector.h, строка 2424 · function

```
bool UE::Math::TVector::InitFromString(const FString & InSourceString)
```

AST · строки 2424–2432

```
2426 Записывает в X значение Y = Z = 0
2429 Объявляет — const bool bSuccessful = FParse::Value(*InSourceString, TEXT("X=") , X) && FParse::Value(*InSourceString, TEXT("Y="), Y) && FParse::Value(*InSourceString, TEXT("Z="), Z);
2431 Возвращает bSuccessful
```

<a id="sym-1222505"></a>

## UE::Math::TVector::UnitCartesianToSpherical

Source/Runtime/Core/Public/Math/Vector.h, строка 2435 · function

```
TVector2<T> UE::Math::TVector::UnitCartesianToSpherical() const
```

AST · строки 2435–2441

```
2437 Вызывает checkSlow(IsUnit())
2438 Объявляет — const T Theta = FMath::Acos(Z / Size());
2439 Объявляет — const T Phi = FMath::Atan2(Y, X);
2440 Возвращает TVector2<T>(Theta, Phi)
```

<a id="sym-1222506"></a>

## UE::Math::TVector::HeadingAngle

Source/Runtime/Core/Public/Math/Vector.h, строка 2444 · function

```
T UE::Math::TVector::HeadingAngle() const
```

AST · строки 2444–2459

```
2447 Объявляет — TVector<T> PlaneDir = *this;
2448 Записывает в PlaneDir.Z значение 0.f
2449 Записывает в PlaneDir значение PlaneDir.GetSafeNormal()
2451 Объявляет — T Angle = FMath::Acos(PlaneDir.X);
2453 Если (PlaneDir.Y < 0.0f)
2455   Обновляет Angle операцией *= с -1.0f
2458 Возвращает Angle
```

<a id="sym-1222507"></a>

## UE::Math::TVector::Dist

Source/Runtime/Core/Public/Math/Vector.h, строка 2464 · function

```
UE_FORCEINLINE_HINT T UE::Math::TVector::Dist(const TVector<T> & V1,const TVector<T> & V2)
```

AST · строки 2464–2467

```
2466 Возвращает FMath::Sqrt(TVector<T>::DistSquared(V1, V2))
```

<a id="sym-1222508"></a>

## UE::Math::TVector::DistXY

Source/Runtime/Core/Public/Math/Vector.h, строка 2470 · function

```
UE_FORCEINLINE_HINT T UE::Math::TVector::DistXY(const TVector<T> & V1,const TVector<T> & V2)
```

AST · строки 2470–2473

```
2472 Возвращает FMath::Sqrt(TVector<T>::DistSquaredXY(V1, V2))
```

<a id="sym-1222509"></a>

## UE::Math::TVector::DistSquared

Source/Runtime/Core/Public/Math/Vector.h, строка 2476 · function

```
UE_FORCEINLINE_HINT T UE::Math::TVector::DistSquared(const TVector<T> & V1,const TVector<T> & V2)
```

AST · строки 2476–2479

```
2478 Возвращает FMath::Square(V2.X-V1.X) + FMath::Square(V2.Y-V1.Y) + FMath::Square(V2.Z-V1.Z)
```

<a id="sym-1222510"></a>

## UE::Math::TVector::DistSquaredXY

Source/Runtime/Core/Public/Math/Vector.h, строка 2482 · function

```
UE_FORCEINLINE_HINT T UE::Math::TVector::DistSquaredXY(const TVector<T> & V1,const TVector<T> & V2)
```

AST · строки 2482–2485

```
2484 Возвращает FMath::Square(V2.X-V1.X) + FMath::Square(V2.Y-V1.Y)
```

<a id="sym-1222511"></a>

## UE::Math::TVector::BoxPushOut

Source/Runtime/Core/Public/Math/Vector.h, строка 2488 · function

```
UE_FORCEINLINE_HINT T UE::Math::TVector::BoxPushOut(const TVector<T> & Normal,const TVector<T> & Size)
```

AST · строки 2488–2491

```
2490 Возвращает FMath::Abs(Normal.X*Size.X) + FMath::Abs(Normal.Y*Size.Y) + FMath::Abs(Normal.Z*Size.Z)
```

<a id="sym-1222512"></a>

## UE::Math::TVector::Min

Source/Runtime/Core/Public/Math/Vector.h, строка 2494 · function

```
TVector<T> UE::Math::TVector::Min(const TVector<T> & A,const TVector<T> & B)
```

AST · строки 2494–2501

```
2496 Возвращает TVector<T>( FMath::Min( A.X, B.X ), FMath::Min( A.Y, B.Y ), FMath::Min( A.Z, B.Z ) )
```

<a id="sym-1222513"></a>

## UE::Math::TVector::Max

Source/Runtime/Core/Public/Math/Vector.h, строка 2504 · function

```
TVector<T> UE::Math::TVector::Max(const TVector<T> & A,const TVector<T> & B)
```

AST · строки 2504–2511

```
2506 Возвращает TVector<T>( FMath::Max( A.X, B.X ), FMath::Max( A.Y, B.Y ), FMath::Max( A.Z, B.Z ) )
```

<a id="sym-1222514"></a>

## UE::Math::TVector::Min3

Source/Runtime/Core/Public/Math/Vector.h, строка 2514 · function

```
TVector<T> UE::Math::TVector::Min3(const TVector<T> & A,const TVector<T> & B,const TVector<T> & C)
```

AST · строки 2514–2521

```
2516 Возвращает TVector<T>( FMath::Min3( A.X, B.X, C.X ), FMath::Min3( A.Y, B.Y, C.Y ), FMath::Min3( A.Z, B.Z, C.Z ) )
```

<a id="sym-1222515"></a>

## UE::Math::TVector::Max3

Source/Runtime/Core/Public/Math/Vector.h, строка 2524 · function

```
TVector<T> UE::Math::TVector::Max3(const TVector<T> & A,const TVector<T> & B,const TVector<T> & C)
```

AST · строки 2524–2531

```
2526 Возвращает TVector<T>( FMath::Max3( A.X, B.X, C.X ), FMath::Max3( A.Y, B.Y, C.Y ), FMath::Max3( A.Z, B.Z, C.Z ) )
```

<a id="sym-1222516"></a>

## UE::Math::operator *

Source/Runtime/Core/Public/Math/Vector.h, строка 2566 · function

```
UE_FORCEINLINE_HINT TVector<T> UE::Math::operator *(T2 Scale,const TVector<T> & V)
```

AST с фрагментами · строки 2566–2569

```
2568 Возвращает V.operator*(Scale)
```

<a id="sym-1222517"></a>

## UE::Math::GetTypeHash

Source/Runtime/Core/Public/Math/Vector.h, строка 2578 · function

```
UE_FORCEINLINE_HINT uint32 UE::Math::GetTypeHash(const TVector<T> & Vector)
```

AST · строки 2578–2582

```
2581 Возвращает FCrc::MemCrc_DEPRECATED(&Vector, sizeof(Vector))
```

<a id="sym-1222518"></a>

## DECLARE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/Core/Public/Math/Vector.h, строка 2590 · prototype

```
DECLARE_INTRINSIC_TYPE_LAYOUT(FVector3f)
```

[Одноимённые определения макроса](macros.md#macro-325)

<a id="sym-1222519"></a>

## DECLARE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/Core/Public/Math/Vector.h, строка 2595 · prototype

```
DECLARE_INTRINSIC_TYPE_LAYOUT(FVector3d)
```

[Одноимённые определения макроса](macros.md#macro-325)

<a id="sym-1222520"></a>

## ClampVector

Source/Runtime/Core/Public/Math/Vector.h, строка 2599 · function

```
UE::Math::TVector<T> ClampVector(const UE::Math::TVector<T> & V,const UE::Math::TVector<T> & Min,const UE::Math::TVector<T> & Max)
```

AST · строки 2599–2606

```
2601 Возвращает UE::Math::TVector<T>( FMath::Clamp(V.X, Min.X, Max.X), FMath::Clamp(V.Y, Min.Y, Max.Y), FMath::Clamp(V.Z, Min.Z, Max.Z) )
```

<a id="sym-1222521"></a>

## INTEL_ORDER_VECTOR

Source/Runtime/Core/Public/Math/Vector.h, строка 2612 · function

```
UE_FORCEINLINE_HINT UE::Math::TVector<T> INTEL_ORDER_VECTOR(UE::Math::TVector<T> v)
```

Границы Ctags · строки 2612–2615

```
2614 Возвращает UE::Math::TVector<T>(INTEL_ORDERF(v.X), INTEL_ORDERF(v.Y), INTEL_ORDERF(v.Z))
```

<a id="sym-1222522"></a>

## ComputeSquaredDistanceFromBoxToPoint

Source/Runtime/Core/Public/Math/Vector.h, строка 2628 · function

```
T ComputeSquaredDistanceFromBoxToPoint(const UE::Math::TVector<T> & Mins,const UE::Math::TVector<T> & Maxs,const UE::Math::TVector<U> & Point)
```

AST · строки 2628–2663

```
2631 Объявляет — T DistSquared = 0;
2635 Если (Point.X < Mins.X)
2637   Обновляет DistSquared операцией += с FMath::Square(Point.X - Mins.X)
2639 Иначе
2639   Если (Point.X > Maxs.X)
2641     Обновляет DistSquared операцией += с FMath::Square(Point.X - Maxs.X)
2644 Если (Point.Y < Mins.Y)
2646   Обновляет DistSquared операцией += с FMath::Square(Point.Y - Mins.Y)
2648 Иначе
2648   Если (Point.Y > Maxs.Y)
2650     Обновляет DistSquared операцией += с FMath::Square(Point.Y - Maxs.Y)
2653 Если (Point.Z < Mins.Z)
2655   Обновляет DistSquared операцией += с FMath::Square(Point.Z - Mins.Z)
2657 Иначе
2657   Если (Point.Z > Maxs.Z)
2659     Обновляет DistSquared операцией += с FMath::Square(Point.Z - Maxs.Z)
2662 Возвращает DistSquared
```

<a id="sym-1222523"></a>

## FMath::LinePlaneIntersection

Source/Runtime/Core/Public/Math/Vector.h, строка 2670 · function

```
UE::Math::TVector<T> FMath::LinePlaneIntersection(const UE::Math::TVector<T> & Point1,const UE::Math::TVector<T> & Point2,const UE::Math::TVector<T> & PlaneOrigin,const UE::Math::TVector<T> & PlaneNormal)
```

AST · строки 2670–2682

```
2678 Возвращает Point1 + (Point2 - Point1) * (((PlaneOrigin - Point1)|PlaneNormal) / ((Point2 - Point1)|PlaneNormal))
```

<a id="sym-1222524"></a>

## FMath::LineSphereIntersection

Source/Runtime/Core/Public/Math/Vector.h, строка 2685 · function

```
bool FMath::LineSphereIntersection(const UE::Math::TVector<T> & Start,const UE::Math::TVector<T> & Dir,T Length,const UE::Math::TVector<T> & Origin,T Radius)
```

AST · строки 2685–2702

```
2687 Объявляет — const UE::Math::TVector<T> EO = Start - Origin;
2688 Объявляет — const T v = (Dir | (Origin - Start));
2689 Объявляет — const T disc = Radius * Radius - ((EO | EO) - v * v);
2691 Если (disc >= 0)
2693   Объявляет — const T Time = (v - Sqrt(disc)) / Length;
2695   Если (Time >= 0 && Time <= 1)
2696     Возвращает 1
2697   Иначе
2698     Возвращает 0
2700 Иначе
2701   Возвращает 0
```

<a id="sym-1222525"></a>

## FMath::VRand

Source/Runtime/Core/Public/Math/Vector.h, строка 2704 · function

```
FVector FMath::VRand()
```

AST · строки 2704–2720

```
2706 Объявляет — FVector Result;
2707 Объявляет — FVector::FReal L;
2709 Тело цикла — do
2712   Записывает в Result.X значение FRand() * 2.f - 1.f
2713   Записывает в Result.Y значение FRand() * 2.f - 1.f
2714   Записывает в Result.Z значение FRand() * 2.f - 1.f
2715   Записывает в L значение Result.SizeSquared()
2709 Условие продолжения — (L > 1.0f || L < UE_KINDA_SMALL_NUMBER)
2719 Возвращает Result * (1.0f / Sqrt(L))
```

<a id="sym-1222526"></a>

## UE::Math::TIntVector3::TIntVector3

Source/Runtime/Core/Public/Math/Vector.h, строка 2729 · function

```
UE::Math::TIntVector3::TIntVector3(TVector<FloatType> InVector)
```

AST · строки 2729–2747

```
2731 Если (std::is_same_v<IntType, int32>)
2733   Записывает в X значение FMath::TruncToInt32(InVector.X)
2734   Записывает в Y значение FMath::TruncToInt32(InVector.Y)
2735   Записывает в Z значение FMath::TruncToInt32(InVector.Z)
2737 Иначе
2737   Если (std::is_same_v<IntType, uint32>)
2739     Записывает в X значение IntCastChecked<uint32, int64>(FMath::TruncToInt64(InVector.X))
2740     Записывает в Y значение IntCastChecked<uint32, int64>(FMath::TruncToInt64(InVector.Y))
2741     Записывает в Z значение IntCastChecked<uint32, int64>(FMath::TruncToInt64(InVector.Z))
2743   Иначе
2745     Операция — static_assert(sizeof(IntType) == 0, "Unimplemented");
```

<a id="sym-1222527"></a>

## UE::Math::TVector2::TVector2

Source/Runtime/Core/Public/Math/Vector.h, строка 2750 · function

```
UE::Math::TVector2::TVector2(const TVector<T> & V)
```

AST · строки 2750–2754

```
2751 Инициализирует — : X(V.X), Y(V.Y)
2753 Вызывает DiagnosticCheckNaN()
```

<a id="sym-1222528"></a>

## UE::Math::TVector2::SphericalToUnitCartesian

Source/Runtime/Core/Public/Math/Vector.h, строка 2757 · function

```
TVector<T> UE::Math::TVector2::SphericalToUnitCartesian() const
```

AST · строки 2757–2761

```
2759 Объявляет — const T SinTheta = FMath::Sin(X);
2760 Возвращает TVector<T>(FMath::Cos(Y) * SinTheta, FMath::Sin(Y) * SinTheta, FMath::Cos(X))
```

<a id="sym-1222529"></a>

## UE::LWC::NarrowWorldPositionChecked

Source/Runtime/Core/Public/Math/Vector.h, строка 2770 · function

```
FVector3f UE::LWC::NarrowWorldPositionChecked(const FVector & WorldPosition)
```

AST · строки 2770–2777

```
2772 Объявляет — FVector3f Narrowed;
2773 Записывает в Narrowed.X значение FloatCastChecked<float>(WorldPosition.X, DefaultFloatPrecision)
2774 Записывает в Narrowed.Y значение FloatCastChecked<float>(WorldPosition.Y, DefaultFloatPrecision)
2775 Записывает в Narrowed.Z значение FloatCastChecked<float>(WorldPosition.Z, DefaultFloatPrecision)
2776 Возвращает Narrowed
```

<a id="sym-1222530"></a>

## UE::LWC::NarrowWorldPositionChecked

Source/Runtime/Core/Public/Math/Vector.h, строка 2780 · function

```
FVector3f UE::LWC::NarrowWorldPositionChecked(const FVector::FReal InX,const FVector::FReal InY,const FVector::FReal InZ)
```

AST · строки 2780–2787

```
2782 Объявляет — FVector3f Narrowed;
2783 Записывает в Narrowed.X значение FloatCastChecked<float>(InX, DefaultFloatPrecision)
2784 Записывает в Narrowed.Y значение FloatCastChecked<float>(InY, DefaultFloatPrecision)
2785 Записывает в Narrowed.Z значение FloatCastChecked<float>(InZ, DefaultFloatPrecision)
2786 Возвращает Narrowed
```

<a id="sym-1222531"></a>

## FMath::CubicInterp

Source/Runtime/Core/Public/Math/Vector.h, строка 2795 · function

```
FVector FMath::CubicInterp(const FVector & P0,const FVector & T0,const FVector & P1,const FVector & T1,const float & A)
```

AST · строки 2795–2816

```
2797 Операция — static_assert(PLATFORM_ENABLE_VECTORINTRINSICS == 1, "Requires vector intrinsics.");
2798 Объявляет — FVector res;
2800 Объявляет — const float A2 = A * A;
2801 Объявляет — const float A3 = A2 * A;
2803 Объявляет — const float s0 = (2 * A3) - (3 * A2) + 1;
2804 Объявляет — const float s1 = A3 - (2 * A2) + A;
2805 Объявляет — const float s2 = (A3 - A2);
2806 Объявляет — const float s3 = (-2 * A3) + (3 * A2);
2808 Объявляет — VectorRegister v0 = VectorMultiply(VectorLoadFloat1(&s0), VectorLoadFloat3(&P0));
2809 Записывает в v0 значение VectorMultiplyAdd(VectorLoadFloat1(&s1), VectorLoadFloat3(&T0), v0)
2810 Объявляет — VectorRegister v1 = VectorMultiply(VectorLoadFloat1(&s2), VectorLoadFloat3(&T1));
2811 Записывает в v1 значение VectorMultiplyAdd(VectorLoadFloat1(&s3), VectorLoadFloat3(&P1), v1)
2813 Вызывает VectorStoreFloat3(VectorAdd(v0, v1), &res)
2815 Возвращает res
```

<a id="sym-1222532"></a>

## UE::Math::TVector2::Zero

Source/Runtime/Core/Public/Math/Vector2D.h, строка 76 · function

```
TVector2<T> UE::Math::TVector2::Zero()
```

AST · строки 76–76

```
76 Возвращает TVector2<T>::ZeroVector
```

<a id="sym-1222533"></a>

## UE::Math::TVector2::One

Source/Runtime/Core/Public/Math/Vector2D.h, строка 77 · function

```
TVector2<T> UE::Math::TVector2::One()
```

AST · строки 77–77

```
77 Возвращает TVector2<T>::UnitVector
```

<a id="sym-1222534"></a>

## UE::Math::TVector2::UnitX

Source/Runtime/Core/Public/Math/Vector2D.h, строка 78 · function

```
TVector2<T> UE::Math::TVector2::UnitX()
```

AST · строки 78–78

```
78 Возвращает TVector2<T>(1, 0)
```

<a id="sym-1222535"></a>

## UE::Math::TVector2::UnitY

Source/Runtime/Core/Public/Math/Vector2D.h, строка 79 · function

```
TVector2<T> UE::Math::TVector2::UnitY()
```

AST · строки 79–79

```
79 Возвращает TVector2<T>(0, 1)
```

<a id="sym-1222536"></a>

## UE::Math::TVector2::TVector2

Source/Runtime/Core/Public/Math/Vector2D.h, строка 84 · prototype

```
UE::Math::TVector2::TVector2()
```

Явное объявление · строки 84–84

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1222537"></a>

## UE::Math::TVector2::TVector2

Source/Runtime/Core/Public/Math/Vector2D.h, строка 92 · prototype

```
UE_FORCEINLINE_HINT UE::Math::TVector2::TVector2(T InX,T InY)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222623)

Комментарий исходника

```
Constructor using initial values for each component.

@param InX X coordinate.
@param InY Y coordinate.
```

<a id="sym-1222538"></a>

## UE::Math::TVector2::TVector2

Source/Runtime/Core/Public/Math/Vector2D.h, строка 99 · prototype

```
UE_FORCEINLINE_HINT UE::Math::TVector2::TVector2(T InF)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222624)

Комментарий исходника

```
Constructor initializing both components to a single T value.

@param InF Value to set both components to.
```

<a id="sym-1222539"></a>

## UE::Math::TVector2::TVector2

Source/Runtime/Core/Public/Math/Vector2D.h, строка 107 · prototype

```
UE_FORCEINLINE_HINT UE::Math::TVector2::TVector2(TIntPoint<IntType> InPos)
```

Комментарий исходника

```
Constructs a vector from an FIntPoint.

@param InPos Integer point used to set this vector.
```

<a id="sym-1222540"></a>

## UE::Math::TVector2::TVector2

Source/Runtime/Core/Public/Math/Vector2D.h, строка 110 · prototype

```
UE::Math::TVector2::TVector2(TIntVector2<IntType> V)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222626)

<a id="sym-1222541"></a>

## UE::Math::TVector2::TVector2

Source/Runtime/Core/Public/Math/Vector2D.h, строка 117 · prototype

```
UE_FORCEINLINE_HINT UE::Math::TVector2::TVector2(EForceInit)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222627)

Комментарий исходника

```
Constructor which initializes all components to zero.

@param EForceInit Force init enum
```

<a id="sym-1222542"></a>

## UE::Math::TVector2::TVector2

Source/Runtime/Core/Public/Math/Vector2D.h, строка 124 · function

```
UE_FORCEINLINE_HINT UE::Math::TVector2::TVector2(ENoInit)
```

Границы Ctags · строки 124–124

```
124 Пустое тело функции.
```

<a id="sym-1222543"></a>

## UE::Math::TVector2::TVector2

Source/Runtime/Core/Public/Math/Vector2D.h, строка 132 · prototype

```
UE::Math::TVector2::TVector2(const TVector<T> & V)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222527)

Комментарий исходника

```
Constructs a vector from an FVector.
Copies the X and Y components from the FVector.

@param V Vector to copy from.
```

<a id="sym-1222544"></a>

## UE::Math::TVector2::TVector2

Source/Runtime/Core/Public/Math/Vector2D.h, строка 140 · prototype

```
UE::Math::TVector2::TVector2(const TVector4<T> & V)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222832)

Комментарий исходника

```
Constructs a vector from an FVector4.
Copies the X and Y components from the FVector4.

@param V Vector to copy from.
```

<a id="sym-1222545"></a>

## UE::Math::TVector2::operator +

Source/Runtime/Core/Public/Math/Vector2D.h, строка 150 · prototype

```
UE_FORCEINLINE_HINT TVector2<T> UE::Math::TVector2::operator +(const TVector2<T> & V) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222628)

Комментарий исходника

```
Gets the result of adding two vectors together.

@param V The other vector to add to this.
@return The result of adding the vectors together.
```

<a id="sym-1222546"></a>

## UE::Math::TVector2::operator -

Source/Runtime/Core/Public/Math/Vector2D.h, строка 158 · prototype

```
UE_FORCEINLINE_HINT TVector2<T> UE::Math::TVector2::operator -(const TVector2<T> & V) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222629)

Комментарий исходника

```
Gets the result of subtracting a vector from this one.

@param V The other vector to subtract from this.
@return The result of the subtraction.
```

<a id="sym-1222547"></a>

## UE::Math::TVector2::operator *

Source/Runtime/Core/Public/Math/Vector2D.h, строка 166 · prototype

```
UE_FORCEINLINE_HINT TVector2<T> UE::Math::TVector2::operator *(T Scale) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222630)

Комментарий исходника

```
Gets the result of scaling the vector (multiplying each component by a value).

@param Scale How much to scale the vector by.
@return The result of scaling this vector.
```

<a id="sym-1222548"></a>

## UE::Math::TVector2::operator /

Source/Runtime/Core/Public/Math/Vector2D.h, строка 174 · prototype

```
TVector2<T> UE::Math::TVector2::operator /(T Scale) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222631)

Комментарий исходника

```
Gets the result of dividing each component of the vector by a value.

@param Scale How much to divide the vector by.
@return The result of division on this vector.
```

<a id="sym-1222549"></a>

## UE::Math::TVector2::operator +

Source/Runtime/Core/Public/Math/Vector2D.h, строка 182 · prototype

```
UE_FORCEINLINE_HINT TVector2<T> UE::Math::TVector2::operator +(T A) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222632)

Комментарий исходника

```
Gets the result of adding A to each component of the vector.

@param A T to add to each component.
@return The result of adding A to each component.
```

<a id="sym-1222550"></a>

## UE::Math::TVector2::operator -

Source/Runtime/Core/Public/Math/Vector2D.h, строка 190 · prototype

```
UE_FORCEINLINE_HINT TVector2<T> UE::Math::TVector2::operator -(T A) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222633)

Комментарий исходника

```
Gets the result of subtracting A from each component of the vector.

@param A T to subtract from each component
@return The result of subtracting A from each component.
```

<a id="sym-1222551"></a>

## UE::Math::TVector2::operator *

Source/Runtime/Core/Public/Math/Vector2D.h, строка 198 · prototype

```
UE_FORCEINLINE_HINT TVector2<T> UE::Math::TVector2::operator *(const TVector2<T> & V) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222634)

Комментарий исходника

```
Gets the result of component-wise multiplication of this vector by another.

@param V The other vector to multiply this by.
@return The result of the multiplication.
```

<a id="sym-1222552"></a>

## UE::Math::TVector2::operator /

Source/Runtime/Core/Public/Math/Vector2D.h, строка 206 · prototype

```
UE_FORCEINLINE_HINT TVector2<T> UE::Math::TVector2::operator /(const TVector2<T> & V) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222635)

Комментарий исходника

```
Gets the result of component-wise division of this vector by another.

@param V The other vector to divide this by.
@return The result of the division.
```

<a id="sym-1222553"></a>

## UE::Math::TVector2::operator |

Source/Runtime/Core/Public/Math/Vector2D.h, строка 214 · prototype

```
UE_FORCEINLINE_HINT T UE::Math::TVector2::operator |(const TVector2<T> & V) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222636)

Комментарий исходника

```
Calculates dot product of this vector and another.

@param V The other vector.
@return The dot product.
```

<a id="sym-1222554"></a>

## UE::Math::TVector2::operator ^

Source/Runtime/Core/Public/Math/Vector2D.h, строка 222 · prototype

```
UE_FORCEINLINE_HINT T UE::Math::TVector2::operator ^(const TVector2<T> & V) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222637)

Комментарий исходника

```
Calculates cross product of this vector and another.

@param V The other vector.
@return The cross product.
```

<a id="sym-1222555"></a>

## UE::Math::TVector2::operator ==

Source/Runtime/Core/Public/Math/Vector2D.h, строка 232 · prototype

```
bool UE::Math::TVector2::operator ==(const TVector2<T> & V) const
```

Комментарий исходника

```
Compares this vector against another for equality.

@param V The vector to compare against.
@return true if the two vectors are equal, otherwise false.
```

<a id="sym-1222556"></a>

## UE::Math::TVector2::operator !=

Source/Runtime/Core/Public/Math/Vector2D.h, строка 240 · prototype

```
bool UE::Math::TVector2::operator !=(const TVector2<T> & V) const
```

Комментарий исходника

```
Compares this vector against another for inequality.

@param V The vector to compare against.
@return true if the two vectors are not equal, otherwise false.
```

<a id="sym-1222557"></a>

## UE::Math::TVector2::ComponentwiseAllLessThan

Source/Runtime/Core/Public/Math/Vector2D.h, строка 248 · prototype

```
bool UE::Math::TVector2::ComponentwiseAllLessThan(const TVector2<T> & Other) const
```

Комментарий исходника

```
Checks whether both components of this vector are less than another.

@param Other The vector to compare against.
@return true if both components of this are less than Other, otherwise false.
```

<a id="sym-1222558"></a>

## UE::Math::TVector2::ComponentwiseAllGreaterThan

Source/Runtime/Core/Public/Math/Vector2D.h, строка 256 · prototype

```
bool UE::Math::TVector2::ComponentwiseAllGreaterThan(const TVector2<T> & Other) const
```

Комментарий исходника

```
Checks whether both components of this vector are greater than another.

@param Other The vector to compare against.
@return true if both components of this are greater than Other, otherwise false.
```

<a id="sym-1222559"></a>

## UE::Math::TVector2::ComponentwiseAllLessOrEqual

Source/Runtime/Core/Public/Math/Vector2D.h, строка 264 · prototype

```
bool UE::Math::TVector2::ComponentwiseAllLessOrEqual(const TVector2<T> & Other) const
```

Комментарий исходника

```
Checks whether both components of this vector are less than or equal to another.

@param Other The vector to compare against.
@return true if both components of this are less than or equal to Other, otherwise false.
```

<a id="sym-1222560"></a>

## UE::Math::TVector2::ComponentwiseAllGreaterOrEqual

Source/Runtime/Core/Public/Math/Vector2D.h, строка 272 · prototype

```
bool UE::Math::TVector2::ComponentwiseAllGreaterOrEqual(const TVector2<T> & Other) const
```

Комментарий исходника

```
Checks whether both components of this vector are greater than or equal to another.

@param Other The vector to compare against.
@return true if both components of this are greater than or equal to Other, otherwise false.
```

<a id="sym-1222561"></a>

## UE::Math::TVector2::operator -

Source/Runtime/Core/Public/Math/Vector2D.h, строка 280 · prototype

```
UE_FORCEINLINE_HINT TVector2<T> UE::Math::TVector2::operator -() const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222652)

Комментарий исходника

```
Gets a negated copy of the vector.

@return A negated copy of the vector.
```

<a id="sym-1222562"></a>

## UE::Math::TVector2::operator +=

Source/Runtime/Core/Public/Math/Vector2D.h, строка 288 · prototype

```
TVector2<T> UE::Math::TVector2::operator +=(const TVector2<T> & V)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222653)

Комментарий исходника

```
Adds another vector to this.

@param V The other vector to add.
@return Copy of the vector after addition.
```

<a id="sym-1222563"></a>

## UE::Math::TVector2::operator -=

Source/Runtime/Core/Public/Math/Vector2D.h, строка 296 · prototype

```
TVector2<T> UE::Math::TVector2::operator -=(const TVector2<T> & V)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222654)

Комментарий исходника

```
Subtracts another vector from this.

@param V The other vector to subtract.
@return Copy of the vector after subtraction.
```

<a id="sym-1222564"></a>

## UE::Math::TVector2::operator *=

Source/Runtime/Core/Public/Math/Vector2D.h, строка 304 · prototype

```
TVector2<T> UE::Math::TVector2::operator *=(T Scale)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222655)

Комментарий исходника

```
Scales this vector.

@param Scale The scale to multiply vector by.
@return Copy of the vector after scaling.
```

<a id="sym-1222565"></a>

## UE::Math::TVector2::operator /=

Source/Runtime/Core/Public/Math/Vector2D.h, строка 312 · prototype

```
TVector2<T> UE::Math::TVector2::operator /=(T V)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222656)

Комментарий исходника

```
Divides this vector.

@param V What to divide vector by.
@return Copy of the vector after division.
```

<a id="sym-1222566"></a>

## UE::Math::TVector2::operator *=

Source/Runtime/Core/Public/Math/Vector2D.h, строка 320 · prototype

```
TVector2<T> UE::Math::TVector2::operator *=(const TVector2<T> & V)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222657)

Комментарий исходника

```
Multiplies this vector with another vector, using component-wise multiplication.

@param V The vector to multiply with.
@return Copy of the vector after multiplication.
```

<a id="sym-1222567"></a>

## UE::Math::TVector2::operator /=

Source/Runtime/Core/Public/Math/Vector2D.h, строка 328 · prototype

```
TVector2<T> UE::Math::TVector2::operator /=(const TVector2<T> & V)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222658)

Комментарий исходника

```
Divides this vector by another vector, using component-wise division.

@param V The vector to divide by.
@return Copy of the vector after division.
```

<a id="sym-1222568"></a>

## UE::Math::TVector2::operator []

Source/Runtime/Core/Public/Math/Vector2D.h, строка 336 · prototype

```
T & UE::Math::TVector2::operator [](int32 Index)
```

Комментарий исходника

```
Gets specific component of the vector.

@param Index the index of vector component
@return reference to component.
```

<a id="sym-1222569"></a>

## UE::Math::TVector2::operator []

Source/Runtime/Core/Public/Math/Vector2D.h, строка 344 · prototype

```
T UE::Math::TVector2::operator [](int32 Index) const
```

Комментарий исходника

```
Gets specific component of the vector.

@param Index the index of vector component
@return copy of component value.
```

<a id="sym-1222570"></a>

## UE::Math::TVector2::Component

Source/Runtime/Core/Public/Math/Vector2D.h, строка 352 · prototype

```
T & UE::Math::TVector2::Component(int32 Index)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222676)

Комментарий исходника

```
Gets a specific component of the vector.

@param Index The index of the component required.
@return Reference to the specified component.
```

<a id="sym-1222571"></a>

## UE::Math::TVector2::Component

Source/Runtime/Core/Public/Math/Vector2D.h, строка 360 · prototype

```
T UE::Math::TVector2::Component(int32 Index) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222677)

Комментарий исходника

```
Gets a specific component of the vector.

@param Index The index of the component required.
@return Copy of the specified component.
```

<a id="sym-1222572"></a>

## UE::Math::TVector2::IsValidIndex

Source/Runtime/Core/Public/Math/Vector2D.h, строка 368 · prototype

```
bool UE::Math::TVector2::IsValidIndex(int32 Index) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222678)

Комментарий исходника

```
Tests if index is valid, i.e. greater than or equal to zero, and less than the number of components in the vector.

@param Index Index to test.
@returns True if index is valid. False otherwise.
```

<a id="sym-1222573"></a>

## UE::Math::TVector2::DotProduct

Source/Runtime/Core/Public/Math/Vector2D.h, строка 379 · prototype

```
UE_FORCEINLINE_HINT T UE::Math::TVector2::DotProduct(const TVector2<T> & A,const TVector2<T> & B)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222638)

Комментарий исходника

```
Calculates the dot product of two vectors.

@param A The first vector.
@param B The second vector.
@return The dot product.
```

<a id="sym-1222574"></a>

## UE::Math::TVector2::DistSquared

Source/Runtime/Core/Public/Math/Vector2D.h, строка 388 · prototype

```
UE_FORCEINLINE_HINT T UE::Math::TVector2::DistSquared(const TVector2<T> & V1,const TVector2<T> & V2)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222639)

Комментарий исходника

```
Squared distance between two 2D points.

@param V1 The first point.
@param V2 The second point.
@return The squared distance between two 2D points.
```

<a id="sym-1222575"></a>

## UE::Math::TVector2::Distance

Source/Runtime/Core/Public/Math/Vector2D.h, строка 397 · prototype

```
UE_FORCEINLINE_HINT T UE::Math::TVector2::Distance(const TVector2<T> & V1,const TVector2<T> & V2)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222640)

Комментарий исходника

```
Distance between two 2D points.

@param V1 The first point.
@param V2 The second point.
@return The distance between two 2D points.
```

<a id="sym-1222576"></a>

## UE::Math::TVector2::CrossProduct

Source/Runtime/Core/Public/Math/Vector2D.h, строка 406 · prototype

```
UE_FORCEINLINE_HINT T UE::Math::TVector2::CrossProduct(const TVector2<T> & A,const TVector2<T> & B)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222641)

Комментарий исходника

```
Calculate the cross product of two vectors.

@param A The first vector.
@param B The second vector.
@return The cross product.
```

<a id="sym-1222577"></a>

## UE::Math::TVector2::Max

Source/Runtime/Core/Public/Math/Vector2D.h, строка 415 · prototype

```
UE_FORCEINLINE_HINT TVector2<T> UE::Math::TVector2::Max(const TVector2<T> & A,const TVector2<T> & B)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222642)

Комментарий исходника

```
Returns a vector with the maximum component for each dimension from the pair of vectors.

@param A The first vector.
@param B The second vector.
@return The max vector.
```

<a id="sym-1222578"></a>

## UE::Math::TVector2::Min

Source/Runtime/Core/Public/Math/Vector2D.h, строка 424 · prototype

```
UE_FORCEINLINE_HINT TVector2<T> UE::Math::TVector2::Min(const TVector2<T> & A,const TVector2<T> & B)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222643)

Комментарий исходника

```
Returns a vector with the minimum component for each dimension from the pair of vectors.

@param A The first vector.
@param B The second vector.
@return The min vector.
```

<a id="sym-1222579"></a>

## UE::Math::TVector2::Clamp

Source/Runtime/Core/Public/Math/Vector2D.h, строка 434 · prototype

```
UE_FORCEINLINE_HINT TVector2<T> UE::Math::TVector2::Clamp(const TVector2<T> & V,const TVector2<T> & MinValue,const TVector2<T> & MaxValue)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222644)

Комментарий исходника

```
Returns a vector with each component clamped between a minimum and a maximum.

@param V The vector to clamp.
@param MinValue The minimum vector.
@param MaxValue The maximum vector.
@return The clamped vector.
```

<a id="sym-1222580"></a>

## UE::Math::TVector2::Equals

Source/Runtime/Core/Public/Math/Vector2D.h, строка 443 · prototype

```
bool UE::Math::TVector2::Equals(const TVector2<T> & V,T Tolerance=UE_KINDA_SMALL_NUMBER) const
```

Комментарий исходника

```
Checks for equality with error-tolerant comparison.

@param V The vector to compare.
@param Tolerance Error tolerance.
@return true if the vectors are equal within specified tolerance, otherwise false.
```

<a id="sym-1222581"></a>

## UE::Math::TVector2::Set

Source/Runtime/Core/Public/Math/Vector2D.h, строка 451 · prototype

```
void UE::Math::TVector2::Set(T InX,T InY)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222661)

Комментарий исходника

```
Set the values of the vector directly.

@param InX New X coordinate.
@param InY New Y coordinate.
```

<a id="sym-1222582"></a>

## UE::Math::TVector2::GetMax

Source/Runtime/Core/Public/Math/Vector2D.h, строка 458 · prototype

```
T UE::Math::TVector2::GetMax() const
```

Комментарий исходника

```
Get the maximum value of the vector's components.

@return The maximum value of the vector's components.
```

<a id="sym-1222583"></a>

## UE::Math::TVector2::GetAbsMax

Source/Runtime/Core/Public/Math/Vector2D.h, строка 465 · prototype

```
T UE::Math::TVector2::GetAbsMax() const
```

Комментарий исходника

```
Get the maximum absolute value of the vector's components.

@return The maximum absolute value of the vector's components.
```

<a id="sym-1222584"></a>

## UE::Math::TVector2::GetMin

Source/Runtime/Core/Public/Math/Vector2D.h, строка 472 · prototype

```
T UE::Math::TVector2::GetMin() const
```

Комментарий исходника

```
Get the minimum value of the vector's components.

@return The minimum value of the vector's components.
```

<a id="sym-1222585"></a>

## UE::Math::TVector2::ComponentMin

Source/Runtime/Core/Public/Math/Vector2D.h, строка 475 · prototype

```
TVector2<T> UE::Math::TVector2::ComponentMin(const TVector2<T> & Other) const
```

Комментарий исходника

```
Gets the component-wise min of two vectors.
```

<a id="sym-1222586"></a>

## UE::Math::TVector2::ComponentMax

Source/Runtime/Core/Public/Math/Vector2D.h, строка 478 · prototype

```
TVector2<T> UE::Math::TVector2::ComponentMax(const TVector2<T> & Other) const
```

Комментарий исходника

```
Gets the component-wise max of two vectors.
```

<a id="sym-1222587"></a>

## UE::Math::TVector2::Size

Source/Runtime/Core/Public/Math/Vector2D.h, строка 486 · prototype

```
T UE::Math::TVector2::Size() const
```

Комментарий исходника

```
Get the length (magnitude) of this vector.

@return The length of this vector.
@see Length - This function is a synonym for Length()
```

<a id="sym-1222588"></a>

## UE::Math::TVector2::Length

Source/Runtime/Core/Public/Math/Vector2D.h, строка 494 · function

```
UE_FORCEINLINE_HINT T UE::Math::TVector2::Length() const
```

Возвращает результат Size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 494–497

```
496 Возвращает Size()
```

<a id="sym-1222589"></a>

## UE::Math::TVector2::SizeSquared

Source/Runtime/Core/Public/Math/Vector2D.h, строка 505 · prototype

```
T UE::Math::TVector2::SizeSquared() const
```

Комментарий исходника

```
Get the squared length of this vector.

@return The squared length of this vector.
@see LengthSquared - This function is a synonym for LengthSquared()
```

<a id="sym-1222590"></a>

## UE::Math::TVector2::SquaredLength

Source/Runtime/Core/Public/Math/Vector2D.h, строка 513 · function

```
UE_FORCEINLINE_HINT T UE::Math::TVector2::SquaredLength() const
```

Возвращает результат SizeSquared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 513–516

```
515 Возвращает SizeSquared()
```

<a id="sym-1222591"></a>

## UE::Math::TVector2::Dot

Source/Runtime/Core/Public/Math/Vector2D.h, строка 524 · prototype

```
T UE::Math::TVector2::Dot(const TVector2<T> & V2) const
```

Комментарий исходника

```
Get the dot product of this vector against another.

@param V2 The vector to measure dot product against.
@return The dot product.
```

<a id="sym-1222592"></a>

## UE::Math::TVector2::GetRotated

Source/Runtime/Core/Public/Math/Vector2D.h, строка 532 · prototype

```
TVector2<T> UE::Math::TVector2::GetRotated(T AngleDeg) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222670)

Комментарий исходника

```
Rotates around axis (0,0,1)

@param AngleDeg Angle to rotate (in degrees)
@return Rotated Vector
```

<a id="sym-1222593"></a>

## UE::Math::TVector2::GetSafeNormal

Source/Runtime/Core/Public/Math/Vector2D.h, строка 541 · prototype

```
TVector2<T> UE::Math::TVector2::GetSafeNormal(T Tolerance=UE_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222671)

Комментарий исходника

```
Gets a normalized copy of the vector, checking it is safe to do so based on the length.
Returns zero vector if vector length is too small to safely normalize.

@param Tolerance Minimum squared length of vector for normalization.
@return A normalized copy of the vector if safe, (0,0) otherwise.
```

<a id="sym-1222594"></a>

## UE::Math::TVector2::Normalize

Source/Runtime/Core/Public/Math/Vector2D.h, строка 551 · prototype

```
bool UE::Math::TVector2::Normalize(T Tolerance=UE_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222672)

Комментарий исходника

```
Normalize this vector in-place if it is large enough, set it to (0,0) otherwise.
(Note this is different from TVector<>::Normalize, which leaves the vector unchanged if it is too small to normalize.)

@param Tolerance Minimum squared length of vector for normalization.
@see GetSafeNormal()
@return true if the vector was normalized correctly, false if it was too small and set to zero.
```

<a id="sym-1222595"></a>

## UE::Math::TVector2::IsNearlyZero

Source/Runtime/Core/Public/Math/Vector2D.h, строка 559 · prototype

```
bool UE::Math::TVector2::IsNearlyZero(T Tolerance=UE_KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222674)

Комментарий исходника

```
Checks whether vector is near to zero within a specified tolerance.

@param Tolerance Error tolerance.
@return true if vector is in tolerance to zero, otherwise false.
```

<a id="sym-1222596"></a>

## UE::Math::TVector2::ToDirectionAndLength

Source/Runtime/Core/Public/Math/Vector2D.h, строка 567 · prototype

```
void UE::Math::TVector2::ToDirectionAndLength(TVector2<T> & OutDir,T & OutLength) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222673)

Комментарий исходника

```
Util to convert this vector into a unit direction vector and its original length.

@param OutDir Reference passed in to store unit direction vector.
@param OutLength Reference passed in to store length of the vector.
```

<a id="sym-1222597"></a>

## UE::Math::TVector2::ToDirectionAndLength

Source/Runtime/Core/Public/Math/Vector2D.h, строка 569 · function

```
void UE::Math::TVector2::ToDirectionAndLength(TVector2<T> & OutDir,FArg & OutLength) const
```

AST · строки 569–574

```
571 Объявляет — FReal TempOut;
572 Вызывает ToDirectionAndLength(OutDir, TempOut)
573 Записывает в OutLength значение static_cast<FArg>(TempOut)
```

<a id="sym-1222598"></a>

## UE::Math::TVector2::IsZero

Source/Runtime/Core/Public/Math/Vector2D.h, строка 581 · prototype

```
bool UE::Math::TVector2::IsZero() const
```

Комментарий исходника

```
Checks whether all components of the vector are exactly zero.

@return true if vector is exactly zero, otherwise false.
```

<a id="sym-1222599"></a>

## UE::Math::TVector2::IntPoint

Source/Runtime/Core/Public/Math/Vector2D.h, строка 588 · prototype

```
FIntPoint UE::Math::TVector2::IntPoint() const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222679)

Комментарий исходника

```
Get this vector as an Int Point.

@return New Int Point from this vector.
```

<a id="sym-1222600"></a>

## UE::Math::TVector2::RoundToVector

Source/Runtime/Core/Public/Math/Vector2D.h, строка 595 · prototype

```
TVector2<T> UE::Math::TVector2::RoundToVector() const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222680)

Комментарий исходника

```
Get this vector as a vector where each component has been rounded to the nearest int.

@return New TVector2<T> from this vector that is rounded.
```

<a id="sym-1222601"></a>

## UE::Math::TVector2::ClampAxes

Source/Runtime/Core/Public/Math/Vector2D.h, строка 601 · prototype

```
TVector2<T> UE::Math::TVector2::ClampAxes(T MinAxisVal,T MaxAxisVal) const
```

Комментарий исходника

```
Creates a copy of this vector with both axes clamped to the given range.
@return New vector with clamped axes.
```

<a id="sym-1222602"></a>

## UE::Math::TVector2::GetClampedToSize

Source/Runtime/Core/Public/Math/Vector2D.h, строка 607 · prototype

```
TVector2<T> UE::Math::TVector2::GetClampedToSize(T Min,T Max) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222682)

Комментарий исходника

```
Create a copy of this vector, with its magnitude clamped between Min and Max.
@return New vector with clamped magnitude.
```

<a id="sym-1222603"></a>

## UE::Math::TVector2::GetClampedToMaxSize

Source/Runtime/Core/Public/Math/Vector2D.h, строка 613 · prototype

```
TVector2<T> UE::Math::TVector2::GetClampedToMaxSize(T MaxSize) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222683)

Комментарий исходника

```
Create a copy of this vector, with its maximum magnitude clamped to MaxSize.
@return New vector with clamped magnitude.
```

<a id="sym-1222604"></a>

## UE::Math::TVector2::GetSignVector

Source/Runtime/Core/Public/Math/Vector2D.h, строка 621 · prototype

```
TVector2<T> UE::Math::TVector2::GetSignVector() const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222684)

Комментарий исходника

```
Get a copy of the vector as sign only.
Each component is set to +1 or -1, with the sign of zero treated as +1.

@param A copy of the vector with each component set to +1 or -1
```

<a id="sym-1222605"></a>

## UE::Math::TVector2::GetAbs

Source/Runtime/Core/Public/Math/Vector2D.h, строка 628 · prototype

```
UE_FORCEINLINE_HINT TVector2<T> UE::Math::TVector2::GetAbs() const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222685)

Комментарий исходника

```
Get a copy of this vector with absolute value of each component.

@return A copy of this vector with absolute value of each component.
```

<a id="sym-1222606"></a>

## UE::Math::TVector2::ToString

Source/Runtime/Core/Public/Math/Vector2D.h, строка 635 · prototype

```
FString UE::Math::TVector2::ToString() const
```

Комментарий исходника

```
Get a textual representation of the vector.

@return Text describing the vector.
```

<a id="sym-1222607"></a>

## UE::Math::TVector2::InitFromString

Source/Runtime/Core/Public/Math/Vector2D.h, строка 644 · prototype

```
bool UE::Math::TVector2::InitFromString(const FString & InSourceString)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222687)

Комментарий исходника

```
Initialize this Vector based on an FString. The String is expected to contain X=, Y=.
The TVector2<T> will be bogus when InitFromString returns false.

@param	InSourceString	FString containing the vector values.
@return true if the X,Y values were read successfully; false otherwise.
```

<a id="sym-1222608"></a>

## UE::Math::TVector2::Serialize

Source/Runtime/Core/Public/Math/Vector2D.h, строка 646 · function

```
bool UE::Math::TVector2::Serialize(FArchive & Ar)
```

AST · строки 646–650

```
648 Операция — Ar << *this
649 Возвращает true
```

<a id="sym-1222609"></a>

## UE::Math::TVector2::Serialize

Source/Runtime/Core/Public/Math/Vector2D.h, строка 652 · function

```
bool UE::Math::TVector2::Serialize(FStructuredArchive::FSlot Slot)
```

AST · строки 652–656

```
654 Операция — Slot << *this
655 Возвращает true
```

<a id="sym-1222610"></a>

## UE::Math::TVector2::SerializeFromMismatchedTag

Source/Runtime/Core/Public/Math/Vector2D.h, строка 658 · function

```
bool UE::Math::TVector2::SerializeFromMismatchedTag(FName StructTag,FArchive & Ar)
```

AST · строки 658–668

```
660 Если (std::is_same_v<T, float>)
662   Возвращает UE_SERIALIZE_VARIANT_FROM_MISMATCHED_TAG(Ar, Vector2D, Vector2f, Vector2d)
664 Иначе
666   Возвращает UE_SERIALIZE_VARIANT_FROM_MISMATCHED_TAG(Ar, Vector2D, Vector2d, Vector2f)
```

<a id="sym-1222611"></a>

## UE::Math::TVector2::DiagnosticCheckNaN

Source/Runtime/Core/Public/Math/Vector2D.h, строка 671 · function

```
void UE::Math::TVector2::DiagnosticCheckNaN()
```

AST · строки 671–677

```
673 Если (ContainsNaN())
675   Вызывает logOrEnsureNanError(TEXT("FVector2 contains NaN: %s"), *ToString())
```

<a id="sym-1222612"></a>

## UE::Math::TVector2::DiagnosticCheckNaN

Source/Runtime/Core/Public/Math/Vector2D.h, строка 679 · function

```
UE_FORCEINLINE_HINT void UE::Math::TVector2::DiagnosticCheckNaN()
```

AST · строки 679–679

```
679 Пустое тело функции.
```

<a id="sym-1222613"></a>

## UE::Math::TVector2::ContainsNaN

Source/Runtime/Core/Public/Math/Vector2D.h, строка 687 · function

```
bool UE::Math::TVector2::ContainsNaN() const
```

AST · строки 687–691

```
689 Возвращает (!FMath::IsFinite(X) || !FMath::IsFinite(Y))
```

<a id="sym-1222614"></a>

## UE::Math::TVector2::NetSerialize

Source/Runtime/Core/Public/Math/Vector2D.h, строка 697 · function

```
bool UE::Math::TVector2::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 697–715

```
699 Вызывает Ar.UsingCustomVersion(FEngineNetworkCustomVersion::Guid)
701 Если (Ar.EngineNetVer() >= FEngineNetworkCustomVersion::SerializeDoubleVectorsAsDoubles && Ar.EngineNetVer() != FEngineNetworkCustomVersion::Ver21AndViewPitchOnly_DONOTUSE)
703   Операция — Ar << X << Y
705 Иначе
707   Вызывает checkf(Ar.IsLoading(), TEXT("float -> double conversion applied outside of load!"))
709   Объявляет — float SX, SY;
710   Операция — Ar << SX << SY
711   Записывает в X значение SX
712   Записывает в Y значение SY
714 Возвращает true
```

<a id="sym-1222615"></a>

## UE::Math::TVector2::SphericalToUnitCartesian

Source/Runtime/Core/Public/Math/Vector2D.h, строка 718 · prototype

```
TVector<T> UE::Math::TVector2::SphericalToUnitCartesian() const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222528)

Комментарий исходника

```
Converts spherical coordinates on the unit sphere into a Cartesian unit length vector.
```

<a id="sym-1222616"></a>

## UE::Math::TVector2::TVector2

Source/Runtime/Core/Public/Math/Vector2D.h, строка 724 · function

```
UE::Math::TVector2::TVector2(const TVector2<FArg> & From)
```

AST · строки 724–727

```
725 Инициализирует — : TVector2<T>((T)From.X, (T)From.Y)
726 Пустое тело функции.
```

<a id="sym-1222617"></a>

## UE::Math::GetTypeHash

Source/Runtime/Core/Public/Math/Vector2D.h, строка 737 · function

```
UE_FORCEINLINE_HINT uint32 UE::Math::GetTypeHash(const TVector2<T> & Vector)
```

AST · строки 737–741

```
740 Возвращает FCrc::MemCrc_DEPRECATED(&Vector,sizeof(Vector))
```

<a id="sym-1222618"></a>

## UE::Math::operator <<

Source/Runtime/Core/Public/Math/Vector2D.h, строка 753 · function

```
FArchive & UE::Math::operator <<(FArchive & Ar,TVector2<float> & V)
```

Границы Ctags · строки 753–758

```
757 Возвращает Ar << V.X << V.Y
```

<a id="sym-1222619"></a>

## UE::Math::operator <<

Source/Runtime/Core/Public/Math/Vector2D.h, строка 760 · function

```
void UE::Math::operator <<(FStructuredArchive::FSlot Slot,TVector2<float> & V)
```

AST · строки 760–767

```
764 Объявляет — FStructuredArchive::FStream Stream = Slot.EnterStream();
765 Операция — Stream.EnterElement() << V.X
766 Операция — Stream.EnterElement() << V.Y
```

<a id="sym-1222620"></a>

## UE::Math::operator <<

Source/Runtime/Core/Public/Math/Vector2D.h, строка 769 · function

```
FArchive & UE::Math::operator <<(FArchive & Ar,TVector2<double> & V)
```

Границы Ctags · строки 769–786

```
773 Если (Ar.UEVer() >= EUnrealEngineObjectUE5Version::LARGE_WORLD_COORDINATES)
775   Операция — Ar << V.X << V.Y
777 Иначе
779   Вызывает checkf(Ar.IsLoading(), TEXT("float -> double conversion applied outside of load!"))
781   Объявляет — float X, Y;
782   Операция — Ar << X << Y
783   Записывает в V значение TVector2<double>(X, Y)
785 Возвращает Ar
```

<a id="sym-1222621"></a>

## UE::Math::operator <<

Source/Runtime/Core/Public/Math/Vector2D.h, строка 788 · function

```
void UE::Math::operator <<(FStructuredArchive::FSlot Slot,TVector2<double> & V)
```

AST · строки 788–807

```
792 Объявляет — FStructuredArchive::FStream Stream = Slot.EnterStream();
793 Если (Slot.GetUnderlyingArchive().UEVer() >= EUnrealEngineObjectUE5Version::LARGE_WORLD_COORDINATES)
795   Операция — Stream.EnterElement() << V.X
796   Операция — Stream.EnterElement() << V.Y
798 Иначе
800   Вызывает checkf(Slot.GetUnderlyingArchive().IsLoading(), TEXT("float -> double conversion applied outside of load!"))
802   Объявляет — float X, Y;
803   Операция — Stream.EnterElement() << X
804   Операция — Stream.EnterElement() << Y
805   Записывает в V значение TVector2<double>(X, Y)
```

<a id="sym-1222622"></a>

## UE::Math::operator *

Source/Runtime/Core/Public/Math/Vector2D.h, строка 826 · function

```
UE_FORCEINLINE_HINT TVector2<T> UE::Math::operator *(T2 Scale,const TVector2<T> & V)
```

AST с фрагментами · строки 826–829

```
828 Возвращает V.operator*(Scale)
```

<a id="sym-1222623"></a>

## UE::Math::TVector2::TVector2

Source/Runtime/Core/Public/Math/Vector2D.h, строка 832 · function

```
UE_FORCEINLINE_HINT UE::Math::TVector2::TVector2(T InX,T InY)
```

Границы Ctags · строки 832–834

```
834 Пустое тело функции.
```

<a id="sym-1222624"></a>

## UE::Math::TVector2::TVector2

Source/Runtime/Core/Public/Math/Vector2D.h, строка 837 · function

```
UE_FORCEINLINE_HINT UE::Math::TVector2::TVector2(T InF)
```

Границы Ctags · строки 837–839

```
839 Пустое тело функции.
```

<a id="sym-1222625"></a>

## UE::Math::TVector2::TVector2

Source/Runtime/Core/Public/Math/Vector2D.h, строка 843 · function

```
UE::Math::TVector2::TVector2(TIntPoint<IntType> InPos)
```

AST · строки 843–847

```
845 Записывает в X значение (T)InPos.X
846 Записывает в Y значение (T)InPos.Y
```

<a id="sym-1222626"></a>

## UE::Math::TVector2::TVector2

Source/Runtime/Core/Public/Math/Vector2D.h, строка 851 · function

```
UE::Math::TVector2::TVector2(TIntVector2<IntType> V)
```

AST · строки 851–855

```
853 Записывает в X значение (T)V.X
854 Записывает в Y значение (T)V.Y
```

<a id="sym-1222627"></a>

## UE::Math::TVector2::TVector2

Source/Runtime/Core/Public/Math/Vector2D.h, строка 858 · function

```
UE_FORCEINLINE_HINT UE::Math::TVector2::TVector2(EForceInit)
```

Границы Ctags · строки 858–861

```
860 Пустое тело функции.
```

<a id="sym-1222628"></a>

## UE::Math::TVector2::operator +

Source/Runtime/Core/Public/Math/Vector2D.h, строка 864 · function

```
UE_FORCEINLINE_HINT TVector2<T> UE::Math::TVector2::operator +(const TVector2<T> & V) const
```

Границы Ctags · строки 864–867

```
866 Возвращает TVector2<T>(X + V.X, Y + V.Y)
```

<a id="sym-1222629"></a>

## UE::Math::TVector2::operator -

Source/Runtime/Core/Public/Math/Vector2D.h, строка 870 · function

```
UE_FORCEINLINE_HINT TVector2<T> UE::Math::TVector2::operator -(const TVector2<T> & V) const
```

Границы Ctags · строки 870–873

```
872 Возвращает TVector2<T>(X - V.X, Y - V.Y)
```

<a id="sym-1222630"></a>

## UE::Math::TVector2::operator *

Source/Runtime/Core/Public/Math/Vector2D.h, строка 876 · function

```
UE_FORCEINLINE_HINT TVector2<T> UE::Math::TVector2::operator *(T Scale) const
```

Границы Ctags · строки 876–879

```
878 Возвращает TVector2<T>(X * Scale, Y * Scale)
```

<a id="sym-1222631"></a>

## UE::Math::TVector2::operator /

Source/Runtime/Core/Public/Math/Vector2D.h, строка 882 · function

```
TVector2<T> UE::Math::TVector2::operator /(T Scale) const
```

AST · строки 882–886

```
884 Объявляет — const T RScale = 1.f/Scale;
885 Возвращает TVector2<T>(X * RScale, Y * RScale)
```

<a id="sym-1222632"></a>

## UE::Math::TVector2::operator +

Source/Runtime/Core/Public/Math/Vector2D.h, строка 889 · function

```
UE_FORCEINLINE_HINT TVector2<T> UE::Math::TVector2::operator +(T A) const
```

Границы Ctags · строки 889–892

```
891 Возвращает TVector2<T>(X + A, Y + A)
```

<a id="sym-1222633"></a>

## UE::Math::TVector2::operator -

Source/Runtime/Core/Public/Math/Vector2D.h, строка 895 · function

```
UE_FORCEINLINE_HINT TVector2<T> UE::Math::TVector2::operator -(T A) const
```

Границы Ctags · строки 895–898

```
897 Возвращает TVector2<T>(X - A, Y - A)
```

<a id="sym-1222634"></a>

## UE::Math::TVector2::operator *

Source/Runtime/Core/Public/Math/Vector2D.h, строка 901 · function

```
UE_FORCEINLINE_HINT TVector2<T> UE::Math::TVector2::operator *(const TVector2<T> & V) const
```

Границы Ctags · строки 901–904

```
903 Возвращает TVector2<T>(X * V.X, Y * V.Y)
```

<a id="sym-1222635"></a>

## UE::Math::TVector2::operator /

Source/Runtime/Core/Public/Math/Vector2D.h, строка 907 · function

```
UE_FORCEINLINE_HINT TVector2<T> UE::Math::TVector2::operator /(const TVector2<T> & V) const
```

Границы Ctags · строки 907–910

```
909 Возвращает TVector2<T>(X / V.X, Y / V.Y)
```

<a id="sym-1222636"></a>

## UE::Math::TVector2::operator |

Source/Runtime/Core/Public/Math/Vector2D.h, строка 913 · function

```
UE_FORCEINLINE_HINT T UE::Math::TVector2::operator |(const TVector2<T> & V) const
```

AST · строки 913–916

```
915 Возвращает X*V.X + Y*V.Y
```

<a id="sym-1222637"></a>

## UE::Math::TVector2::operator ^

Source/Runtime/Core/Public/Math/Vector2D.h, строка 919 · function

```
UE_FORCEINLINE_HINT T UE::Math::TVector2::operator ^(const TVector2<T> & V) const
```

AST · строки 919–922

```
921 Возвращает X*V.Y - Y*V.X
```

<a id="sym-1222638"></a>

## UE::Math::TVector2::DotProduct

Source/Runtime/Core/Public/Math/Vector2D.h, строка 925 · function

```
UE_FORCEINLINE_HINT T UE::Math::TVector2::DotProduct(const TVector2<T> & A,const TVector2<T> & B)
```

AST · строки 925–928

```
927 Возвращает A | B
```

<a id="sym-1222639"></a>

## UE::Math::TVector2::DistSquared

Source/Runtime/Core/Public/Math/Vector2D.h, строка 931 · function

```
UE_FORCEINLINE_HINT T UE::Math::TVector2::DistSquared(const TVector2<T> & V1,const TVector2<T> & V2)
```

AST · строки 931–934

```
933 Возвращает FMath::Square(V2.X-V1.X) + FMath::Square(V2.Y-V1.Y)
```

<a id="sym-1222640"></a>

## UE::Math::TVector2::Distance

Source/Runtime/Core/Public/Math/Vector2D.h, строка 937 · function

```
UE_FORCEINLINE_HINT T UE::Math::TVector2::Distance(const TVector2<T> & V1,const TVector2<T> & V2)
```

AST · строки 937–940

```
939 Возвращает FMath::Sqrt(TVector2<T>::DistSquared(V1, V2))
```

<a id="sym-1222641"></a>

## UE::Math::TVector2::CrossProduct

Source/Runtime/Core/Public/Math/Vector2D.h, строка 943 · function

```
UE_FORCEINLINE_HINT T UE::Math::TVector2::CrossProduct(const TVector2<T> & A,const TVector2<T> & B)
```

AST · строки 943–946

```
945 Возвращает A ^ B
```

<a id="sym-1222642"></a>

## UE::Math::TVector2::Max

Source/Runtime/Core/Public/Math/Vector2D.h, строка 949 · function

```
UE_FORCEINLINE_HINT TVector2<T> UE::Math::TVector2::Max(const TVector2<T> & A,const TVector2<T> & B)
```

Границы Ctags · строки 949–952

```
951 Возвращает TVector2<T>(FMath::Max(A.X, B.X), FMath::Max(A.Y, B.Y))
```

<a id="sym-1222643"></a>

## UE::Math::TVector2::Min

Source/Runtime/Core/Public/Math/Vector2D.h, строка 955 · function

```
UE_FORCEINLINE_HINT TVector2<T> UE::Math::TVector2::Min(const TVector2<T> & A,const TVector2<T> & B)
```

Границы Ctags · строки 955–958

```
957 Возвращает TVector2<T>(FMath::Min(A.X, B.X), FMath::Min(A.Y, B.Y))
```

<a id="sym-1222644"></a>

## UE::Math::TVector2::Clamp

Source/Runtime/Core/Public/Math/Vector2D.h, строка 961 · function

```
UE_FORCEINLINE_HINT TVector2<T> UE::Math::TVector2::Clamp(const TVector2<T> & V,const TVector2<T> & MinValue,const TVector2<T> & MaxValue)
```

Границы Ctags · строки 961–964

```
963 Возвращает TVector2<T>(FMath::Clamp(V.X, MinValue.X, MaxValue.X), FMath::Clamp(V.Y, MinValue.Y, MaxValue.Y))
```

<a id="sym-1222645"></a>

## UE::Math::TVector2::operator ==

Source/Runtime/Core/Public/Math/Vector2D.h, строка 967 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TVector2::operator ==(const TVector2<T> & V) const
```

AST · строки 967–970

```
969 Возвращает X==V.X && Y==V.Y
```

<a id="sym-1222646"></a>

## UE::Math::TVector2::operator !=

Source/Runtime/Core/Public/Math/Vector2D.h, строка 973 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TVector2::operator !=(const TVector2<T> & V) const
```

AST · строки 973–976

```
975 Возвращает X!=V.X || Y!=V.Y
```

<a id="sym-1222647"></a>

## UE::Math::TVector2::ComponentwiseAllLessThan

Source/Runtime/Core/Public/Math/Vector2D.h, строка 979 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TVector2::ComponentwiseAllLessThan(const TVector2<T> & Other) const
```

AST · строки 979–982

```
981 Возвращает X < Other.X && Y < Other.Y
```

<a id="sym-1222648"></a>

## UE::Math::TVector2::ComponentwiseAllGreaterThan

Source/Runtime/Core/Public/Math/Vector2D.h, строка 985 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TVector2::ComponentwiseAllGreaterThan(const TVector2<T> & Other) const
```

AST · строки 985–988

```
987 Возвращает X > Other.X && Y > Other.Y
```

<a id="sym-1222649"></a>

## UE::Math::TVector2::ComponentwiseAllLessOrEqual

Source/Runtime/Core/Public/Math/Vector2D.h, строка 991 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TVector2::ComponentwiseAllLessOrEqual(const TVector2<T> & Other) const
```

AST · строки 991–994

```
993 Возвращает X <= Other.X && Y <= Other.Y
```

<a id="sym-1222650"></a>

## UE::Math::TVector2::ComponentwiseAllGreaterOrEqual

Source/Runtime/Core/Public/Math/Vector2D.h, строка 997 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TVector2::ComponentwiseAllGreaterOrEqual(const TVector2<T> & Other) const
```

AST · строки 997–1000

```
999 Возвращает X >= Other.X && Y >= Other.Y
```

<a id="sym-1222651"></a>

## UE::Math::TVector2::Equals

Source/Runtime/Core/Public/Math/Vector2D.h, строка 1003 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TVector2::Equals(const TVector2<T> & V,T Tolerance) const
```

AST · строки 1003–1006

```
1005 Возвращает FMath::Abs(X-V.X) <= Tolerance && FMath::Abs(Y-V.Y) <= Tolerance
```

<a id="sym-1222652"></a>

## UE::Math::TVector2::operator -

Source/Runtime/Core/Public/Math/Vector2D.h, строка 1009 · function

```
UE_FORCEINLINE_HINT TVector2<T> UE::Math::TVector2::operator -() const
```

Границы Ctags · строки 1009–1012

```
1011 Возвращает TVector2<T>(-X, -Y)
```

<a id="sym-1222653"></a>

## UE::Math::TVector2::operator +=

Source/Runtime/Core/Public/Math/Vector2D.h, строка 1015 · function

```
TVector2<T> UE::Math::TVector2::operator +=(const TVector2<T> & V)
```

AST · строки 1015–1019

```
1017 Обновляет X операцией += с V.X
1017 Обновляет Y операцией += с V.Y
1018 Возвращает *this
```

<a id="sym-1222654"></a>

## UE::Math::TVector2::operator -=

Source/Runtime/Core/Public/Math/Vector2D.h, строка 1022 · function

```
TVector2<T> UE::Math::TVector2::operator -=(const TVector2<T> & V)
```

AST · строки 1022–1026

```
1024 Обновляет X операцией -= с V.X
1024 Обновляет Y операцией -= с V.Y
1025 Возвращает *this
```

<a id="sym-1222655"></a>

## UE::Math::TVector2::operator *=

Source/Runtime/Core/Public/Math/Vector2D.h, строка 1029 · function

```
TVector2<T> UE::Math::TVector2::operator *=(T Scale)
```

AST · строки 1029–1033

```
1031 Обновляет X операцией *= с Scale
1031 Обновляет Y операцией *= с Scale
1032 Возвращает *this
```

<a id="sym-1222656"></a>

## UE::Math::TVector2::operator /=

Source/Runtime/Core/Public/Math/Vector2D.h, строка 1036 · function

```
TVector2<T> UE::Math::TVector2::operator /=(T V)
```

AST · строки 1036–1041

```
1038 Объявляет — const T RV = 1.f/V;
1039 Обновляет X операцией *= с RV
1039 Обновляет Y операцией *= с RV
1040 Возвращает *this
```

<a id="sym-1222657"></a>

## UE::Math::TVector2::operator *=

Source/Runtime/Core/Public/Math/Vector2D.h, строка 1044 · function

```
TVector2<T> UE::Math::TVector2::operator *=(const TVector2<T> & V)
```

AST · строки 1044–1048

```
1046 Обновляет X операцией *= с V.X
1046 Обновляет Y операцией *= с V.Y
1047 Возвращает *this
```

<a id="sym-1222658"></a>

## UE::Math::TVector2::operator /=

Source/Runtime/Core/Public/Math/Vector2D.h, строка 1051 · function

```
TVector2<T> UE::Math::TVector2::operator /=(const TVector2<T> & V)
```

AST · строки 1051–1055

```
1053 Обновляет X операцией /= с V.X
1053 Обновляет Y операцией /= с V.Y
1054 Возвращает *this
```

<a id="sym-1222659"></a>

## UE::Math::TVector2::operator []

Source/Runtime/Core/Public/Math/Vector2D.h, строка 1058 · function

```
UE_FORCEINLINE_HINT T & UE::Math::TVector2::operator [](int32 Index)
```

Возвращает результат Component с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1058–1061

```
1060 Возвращает Component(Index)
```

<a id="sym-1222660"></a>

## UE::Math::TVector2::operator []

Source/Runtime/Core/Public/Math/Vector2D.h, строка 1064 · function

```
UE_FORCEINLINE_HINT T UE::Math::TVector2::operator [](int32 Index) const
```

Возвращает результат Component с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1064–1067

```
1066 Возвращает Component(Index)
```

<a id="sym-1222661"></a>

## UE::Math::TVector2::Set

Source/Runtime/Core/Public/Math/Vector2D.h, строка 1070 · function

```
void UE::Math::TVector2::Set(T InX,T InY)
```

AST · строки 1070–1074

```
1072 Записывает в X значение InX
1073 Записывает в Y значение InY
```

<a id="sym-1222662"></a>

## UE::Math::TVector2::GetMax

Source/Runtime/Core/Public/Math/Vector2D.h, строка 1077 · function

```
UE_FORCEINLINE_HINT T UE::Math::TVector2::GetMax() const
```

Возвращает результат FMath::Max с аргументами X,Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1077–1080

```
1079 Возвращает FMath::Max(X,Y)
```

<a id="sym-1222663"></a>

## UE::Math::TVector2::GetAbsMax

Source/Runtime/Core/Public/Math/Vector2D.h, строка 1083 · function

```
UE_FORCEINLINE_HINT T UE::Math::TVector2::GetAbsMax() const
```

AST · строки 1083–1086

```
1085 Возвращает FMath::Max(FMath::Abs(X),FMath::Abs(Y))
```

<a id="sym-1222664"></a>

## UE::Math::TVector2::GetMin

Source/Runtime/Core/Public/Math/Vector2D.h, строка 1089 · function

```
UE_FORCEINLINE_HINT T UE::Math::TVector2::GetMin() const
```

Возвращает результат FMath::Min с аргументами X,Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1089–1092

```
1091 Возвращает FMath::Min(X,Y)
```

<a id="sym-1222665"></a>

## UE::Math::TVector2::ComponentMin

Source/Runtime/Core/Public/Math/Vector2D.h, строка 1095 · function

```
UE_FORCEINLINE_HINT TVector2<T> UE::Math::TVector2::ComponentMin(const TVector2<T> & Other) const
```

Границы Ctags · строки 1095–1098

```
1097 Возвращает TVector2<T>(FMath::Min(X, Other.X), FMath::Min(Y, Other.Y))
```

<a id="sym-1222666"></a>

## UE::Math::TVector2::ComponentMax

Source/Runtime/Core/Public/Math/Vector2D.h, строка 1101 · function

```
UE_FORCEINLINE_HINT TVector2<T> UE::Math::TVector2::ComponentMax(const TVector2<T> & Other) const
```

Границы Ctags · строки 1101–1104

```
1103 Возвращает TVector2<T>(FMath::Max(X, Other.X), FMath::Max(Y, Other.Y))
```

<a id="sym-1222667"></a>

## UE::Math::TVector2::Size

Source/Runtime/Core/Public/Math/Vector2D.h, строка 1107 · function

```
UE_FORCEINLINE_HINT T UE::Math::TVector2::Size() const
```

Возвращает результат FMath::Sqrt с аргументами X*X + Y*Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1107–1110

```
1109 Возвращает FMath::Sqrt(X*X + Y*Y)
```

<a id="sym-1222668"></a>

## UE::Math::TVector2::SizeSquared

Source/Runtime/Core/Public/Math/Vector2D.h, строка 1113 · function

```
UE_FORCEINLINE_HINT T UE::Math::TVector2::SizeSquared() const
```

AST · строки 1113–1116

```
1115 Возвращает X*X + Y*Y
```

<a id="sym-1222669"></a>

## UE::Math::TVector2::Dot

Source/Runtime/Core/Public/Math/Vector2D.h, строка 1119 · function

```
UE_FORCEINLINE_HINT T UE::Math::TVector2::Dot(const TVector2<T> & V2) const
```

AST · строки 1119–1122

```
1121 Возвращает X * V2.X + Y * V2.Y
```

<a id="sym-1222670"></a>

## UE::Math::TVector2::GetRotated

Source/Runtime/Core/Public/Math/Vector2D.h, строка 1125 · function

```
TVector2<T> UE::Math::TVector2::GetRotated(const T AngleDeg) const
```

AST · строки 1125–1135

```
1129 Объявляет — T S, C;
1130 Вызывает FMath::SinCos(&S, &C, FMath::DegreesToRadians(AngleDeg))
1132 Возвращает TVector2<T>( C * X - S * Y, S * X + C * Y)
```

<a id="sym-1222671"></a>

## UE::Math::TVector2::GetSafeNormal

Source/Runtime/Core/Public/Math/Vector2D.h, строка 1138 · function

```
TVector2<T> UE::Math::TVector2::GetSafeNormal(T Tolerance) const
```

AST · строки 1138–1147

```
1140 Объявляет — const T SquareSum = X*X + Y*Y;
1141 Если (SquareSum > Tolerance)
1143   Объявляет — const T Scale = FMath::InvSqrt(SquareSum);
1144   Возвращает TVector2<T>(X*Scale, Y*Scale)
1146 Возвращает TVector2<T>(0.f, 0.f)
```

<a id="sym-1222672"></a>

## UE::Math::TVector2::Normalize

Source/Runtime/Core/Public/Math/Vector2D.h, строка 1150 · function

```
bool UE::Math::TVector2::Normalize(T Tolerance)
```

AST · строки 1150–1163

```
1152 Объявляет — const T SquareSum = X*X + Y*Y;
1153 Если (SquareSum > Tolerance)
1155   Объявляет — const T Scale = FMath::InvSqrt(SquareSum);
1156   Обновляет X операцией *= с Scale
1157   Обновляет Y операцией *= с Scale
1158   Возвращает true
1160 Записывает в X значение 0.0f
1161 Записывает в Y значение 0.0f
1162 Возвращает false
```

<a id="sym-1222673"></a>

## UE::Math::TVector2::ToDirectionAndLength

Source/Runtime/Core/Public/Math/Vector2D.h, строка 1166 · function

```
void UE::Math::TVector2::ToDirectionAndLength(TVector2<T> & OutDir,T & OutLength) const
```

AST · строки 1166–1178

```
1168 Записывает в OutLength значение Size()
1169 Если (OutLength > UE_SMALL_NUMBER)
1171   Объявляет — T OneOverLength = static_cast<T>(1.0f) / OutLength;
1172   Записывает в OutDir значение TVector2<T>(static_cast<T>(X*OneOverLength), static_cast<T>(Y*OneOverLength))
1174 Иначе
1176   Записывает в OutDir значение TVector2<T>::ZeroVector
```

<a id="sym-1222674"></a>

## UE::Math::TVector2::IsNearlyZero

Source/Runtime/Core/Public/Math/Vector2D.h, строка 1181 · function

```
bool UE::Math::TVector2::IsNearlyZero(T Tolerance) const
```

AST · строки 1181–1185

```
1183 Возвращает FMath::Abs(X)<=Tolerance && FMath::Abs(Y)<=Tolerance
```

<a id="sym-1222675"></a>

## UE::Math::TVector2::IsZero

Source/Runtime/Core/Public/Math/Vector2D.h, строка 1188 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TVector2::IsZero() const
```

AST · строки 1188–1191

```
1190 Возвращает X==0.f && Y==0.f
```

<a id="sym-1222676"></a>

## UE::Math::TVector2::Component

Source/Runtime/Core/Public/Math/Vector2D.h, строка 1194 · function

```
T & UE::Math::TVector2::Component(int32 Index)
```

Границы Ctags с фрагментами · строки 1194–1200

```
1196 Вызывает check(IsValidIndex(Index))
1197 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return XY[Index];
1199 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1222677"></a>

## UE::Math::TVector2::Component

Source/Runtime/Core/Public/Math/Vector2D.h, строка 1203 · function

```
T UE::Math::TVector2::Component(int32 Index) const
```

AST с фрагментами · строки 1203–1209

```
1205 Вызывает check(IsValidIndex(Index))
1206 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return XY[Index];
1208 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1222678"></a>

## UE::Math::TVector2::IsValidIndex

Source/Runtime/Core/Public/Math/Vector2D.h, строка 1212 · function

```
bool UE::Math::TVector2::IsValidIndex(int32 Index) const
```

AST · строки 1212–1215

```
1214 Возвращает (Index >= 0) && (Index < NumComponents)
```

<a id="sym-1222679"></a>

## UE::Math::TVector2::IntPoint

Source/Runtime/Core/Public/Math/Vector2D.h, строка 1218 · function

```
FIntPoint UE::Math::TVector2::IntPoint() const
```

AST · строки 1218–1229

```
1220 Если (std::is_same_v<T, float>)
1222   Возвращает FIntPoint( FMath::RoundToInt32(X), FMath::RoundToInt32(Y) )
1224 Иначе
1227   Возвращает FIntPoint( FInt64Point(FMath::RoundToInt64(X), FMath::RoundToInt64(Y)) )
```

<a id="sym-1222680"></a>

## UE::Math::TVector2::RoundToVector

Source/Runtime/Core/Public/Math/Vector2D.h, строка 1232 · function

```
TVector2<T> UE::Math::TVector2::RoundToVector() const
```

AST · строки 1232–1242

```
1234 Если (std::is_same_v<T, float>)
1236   Возвращает TVector2<T>(FMath::RoundToFloat(X), FMath::RoundToFloat(Y))
1238 Иначе
1240   Возвращает TVector2<T>(FMath::RoundToDouble(X), FMath::RoundToDouble(Y))
```

<a id="sym-1222681"></a>

## UE::Math::TVector2::ClampAxes

Source/Runtime/Core/Public/Math/Vector2D.h, строка 1245 · function

```
UE_FORCEINLINE_HINT TVector2<T> UE::Math::TVector2::ClampAxes(T MinAxisVal,T MaxAxisVal) const
```

Границы Ctags · строки 1245–1248

```
1247 Возвращает TVector2<T>(FMath::Clamp(X, MinAxisVal, MaxAxisVal), FMath::Clamp(Y, MinAxisVal, MaxAxisVal))
```

<a id="sym-1222682"></a>

## UE::Math::TVector2::GetClampedToSize

Source/Runtime/Core/Public/Math/Vector2D.h, строка 1251 · function

```
TVector2<T> UE::Math::TVector2::GetClampedToSize(T Min,T Max) const
```

AST · строки 1251–1259

```
1253 Объявляет — T VecSize = Size();
1254 Объявляет — const TVector2<T> VecDir = (VecSize > UE_SMALL_NUMBER) ? (*this / VecSize) : ZeroVector;
1256 Записывает в VecSize значение FMath::Clamp(VecSize, Min, Max)
1258 Возвращает VecSize * VecDir
```

<a id="sym-1222683"></a>

## UE::Math::TVector2::GetClampedToMaxSize

Source/Runtime/Core/Public/Math/Vector2D.h, строка 1262 · function

```
TVector2<T> UE::Math::TVector2::GetClampedToMaxSize(T MaxSize) const
```

AST · строки 1262–1279

```
1264 Если (MaxSize < UE_KINDA_SMALL_NUMBER)
1266   Возвращает ZeroVector
1269 Объявляет — const T VSq = SizeSquared();
1270 Если (VSq > FMath::Square(MaxSize))
1272   Объявляет — const T Scale = MaxSize * FMath::InvSqrt(VSq);
1273   Возвращает TVector2<T>(X * Scale, Y * Scale)
1275 Иначе
1277   Возвращает *this
```

<a id="sym-1222684"></a>

## UE::Math::TVector2::GetSignVector

Source/Runtime/Core/Public/Math/Vector2D.h, строка 1282 · function

```
TVector2<T> UE::Math::TVector2::GetSignVector() const
```

AST · строки 1282–1289

```
1284 Возвращает TVector2<T> ( FMath::FloatSelect(X, (T)1, (T)-1), FMath::FloatSelect(Y, (T)1, (T)-1) )
```

<a id="sym-1222685"></a>

## UE::Math::TVector2::GetAbs

Source/Runtime/Core/Public/Math/Vector2D.h, строка 1292 · function

```
UE_FORCEINLINE_HINT TVector2<T> UE::Math::TVector2::GetAbs() const
```

Границы Ctags · строки 1292–1295

```
1294 Возвращает TVector2<T>(FMath::Abs(X), FMath::Abs(Y))
```

<a id="sym-1222686"></a>

## UE::Math::TVector2::ToString

Source/Runtime/Core/Public/Math/Vector2D.h, строка 1298 · function

```
UE_FORCEINLINE_HINT FString UE::Math::TVector2::ToString() const
```

AST · строки 1298–1301

```
1300 Возвращает FString::Printf(TEXT("X=%3.3f Y=%3.3f"), X, Y)
```

<a id="sym-1222687"></a>

## UE::Math::TVector2::InitFromString

Source/Runtime/Core/Public/Math/Vector2D.h, строка 1304 · function

```
bool UE::Math::TVector2::InitFromString(const FString & InSourceString)
```

AST · строки 1304–1312

```
1306 Записывает в X значение Y = 0
1309 Объявляет — const bool bSuccessful = FParse::Value(*InSourceString, TEXT("X=") , X) && FParse::Value(*InSourceString, TEXT("Y="), Y) ;
1311 Возвращает bSuccessful
```

<a id="sym-1222688"></a>

## FVector2DHalf::FVector2DHalf

Source/Runtime/Core/Public/Math/Vector2DHalf.h, строка 24 · function

```
UE_FORCEINLINE_HINT FVector2DHalf::FVector2DHalf()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-1222689"></a>

## FVector2DHalf::FVector2DHalf

Source/Runtime/Core/Public/Math/Vector2DHalf.h, строка 32 · prototype

```
UE_FORCEINLINE_HINT FVector2DHalf::FVector2DHalf(const FFloat16 & InX,const FFloat16 & InY)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222703)

Комментарий исходника

```
Constructor.

InX half float X value
Iny half float Y value
```

<a id="sym-1222690"></a>

## FVector2DHalf::FVector2DHalf

Source/Runtime/Core/Public/Math/Vector2DHalf.h, строка 39 · prototype

```
UE_FORCEINLINE_HINT FVector2DHalf::FVector2DHalf(float InX,float InY)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222704)

Комментарий исходника

```
Constructor 

InX float X value
Iny float Y value
```

<a id="sym-1222691"></a>

## FVector2DHalf::FVector2DHalf

Source/Runtime/Core/Public/Math/Vector2DHalf.h, строка 45 · prototype

```
UE_FORCEINLINE_HINT FVector2DHalf::FVector2DHalf(const FVector2f & Vector2D)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222705)

Комментарий исходника

```
Constructor 

Vector2D float vector
```

<a id="sym-1222692"></a>

## FVector2DHalf::FVector2DHalf

Source/Runtime/Core/Public/Math/Vector2DHalf.h, строка 46 · prototype

```
UE_FORCEINLINE_HINT FVector2DHalf::FVector2DHalf(const FVector2d & Vector2D)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222706)

Комментарий исходника

```
Constructor 

Vector2D float vector
```

<a id="sym-1222693"></a>

## FVector2DHalf::operator =

Source/Runtime/Core/Public/Math/Vector2DHalf.h, строка 55 · prototype

```
FVector2DHalf & FVector2DHalf::operator =(const FVector2f & Vector2D)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222707)

Комментарий исходника

```
Assignment operator.

@param Vector2D The value to assign.
```

<a id="sym-1222694"></a>

## FVector2DHalf::operator =

Source/Runtime/Core/Public/Math/Vector2DHalf.h, строка 56 · prototype

```
FVector2DHalf & FVector2DHalf::operator =(const FVector2d & Vector2D)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222708)

<a id="sym-1222695"></a>

## FVector2DHalf::operator FVector2f

Source/Runtime/Core/Public/Math/Vector2DHalf.h, строка 59 · prototype

```
FVector2DHalf::operator FVector2f() const
```

Комментарий исходника

```
Implicit conversion operator for conversion to FVector2D.
```

<a id="sym-1222696"></a>

## FVector2DHalf::operator FVector2d

Source/Runtime/Core/Public/Math/Vector2DHalf.h, строка 60 · prototype

```
FVector2DHalf::operator FVector2d() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1222697"></a>

## FVector2DHalf::SetTruncate

Source/Runtime/Core/Public/Math/Vector2DHalf.h, строка 63 · prototype

```
void FVector2DHalf::SetTruncate(float InX,float InY)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222712)

Комментарий исходника

```
Conversion with backwards-compatible Truncate rounding mode (default is RTNE)
```

<a id="sym-1222698"></a>

## FVector2DHalf::SetTruncate

Source/Runtime/Core/Public/Math/Vector2DHalf.h, строка 64 · prototype

```
void FVector2DHalf::SetTruncate(const FVector2f & Vector2D)
```

Реализация для этой записи пока не установлена.

<a id="sym-1222699"></a>

## FVector2DHalf::SetTruncate

Source/Runtime/Core/Public/Math/Vector2DHalf.h, строка 65 · prototype

```
void FVector2DHalf::SetTruncate(const FVector2d & Vector2D)
```

Реализация для этой записи пока не установлена.

<a id="sym-1222700"></a>

## FVector2DHalf::AsUInt32

Source/Runtime/Core/Public/Math/Vector2DHalf.h, строка 67 · function

```
uint32 FVector2DHalf::AsUInt32() const
```

AST · строки 67–71

```
69 Объявляет — uint32 PackedData = (X.Encoded & 0xFFFFFFFF) | (Y.Encoded << 16);
70 Возвращает PackedData
```

<a id="sym-1222701"></a>

## FVector2DHalf::ToString

Source/Runtime/Core/Public/Math/Vector2DHalf.h, строка 80 · prototype

```
FString FVector2DHalf::ToString() const
```

Комментарий исходника

```
Get a textual representation of the vector.

@return Text describing the vector.
```

<a id="sym-1222702"></a>

## operator <<

Source/Runtime/Core/Public/Math/Vector2DHalf.h, строка 91 · function

```
FArchive & operator <<(FArchive & Ar,FVector2DHalf & V)
```

Границы Ctags · строки 91–94

```
93 Возвращает Ar << V.X << V.Y
```

<a id="sym-1222703"></a>

## FVector2DHalf::FVector2DHalf

Source/Runtime/Core/Public/Math/Vector2DHalf.h, строка 101 · function

```
UE_FORCEINLINE_HINT FVector2DHalf::FVector2DHalf(const FFloat16 & InX,const FFloat16 & InY)
```

Границы Ctags · строки 101–103

```
103 Пустое тело функции.
```

<a id="sym-1222704"></a>

## FVector2DHalf::FVector2DHalf

Source/Runtime/Core/Public/Math/Vector2DHalf.h, строка 106 · function

```
UE_FORCEINLINE_HINT FVector2DHalf::FVector2DHalf(float InX,float InY)
```

Границы Ctags · строки 106–108

```
108 Пустое тело функции.
```

<a id="sym-1222705"></a>

## FVector2DHalf::FVector2DHalf

Source/Runtime/Core/Public/Math/Vector2DHalf.h, строка 110 · function

```
UE_FORCEINLINE_HINT FVector2DHalf::FVector2DHalf(const FVector2f & Vector2D)
```

Границы Ctags · строки 110–112

```
112 Пустое тело функции.
```

<a id="sym-1222706"></a>

## FVector2DHalf::FVector2DHalf

Source/Runtime/Core/Public/Math/Vector2DHalf.h, строка 115 · function

```
UE_FORCEINLINE_HINT FVector2DHalf::FVector2DHalf(const FVector2d & Vector2D)
```

Границы Ctags · строки 115–117

```
117 Пустое тело функции.
```

<a id="sym-1222707"></a>

## FVector2DHalf::operator =

Source/Runtime/Core/Public/Math/Vector2DHalf.h, строка 119 · function

```
FVector2DHalf & FVector2DHalf::operator =(const FVector2f & Vector2D)
```

Границы Ctags · строки 119–125

```
121 Записывает в X значение FFloat16(Vector2D.X)
122 Записывает в Y значение FFloat16(Vector2D.Y)
124 Возвращает *this
```

<a id="sym-1222708"></a>

## FVector2DHalf::operator =

Source/Runtime/Core/Public/Math/Vector2DHalf.h, строка 128 · function

```
FVector2DHalf & FVector2DHalf::operator =(const FVector2d & Vector2D)
```

Границы Ctags · строки 128–134

```
130 Записывает в X значение FFloat16((float)Vector2D.X)
131 Записывает в Y значение FFloat16((float)Vector2D.Y)
133 Возвращает *this
```

<a id="sym-1222709"></a>

## FVector2DHalf::ToString

Source/Runtime/Core/Public/Math/Vector2DHalf.h, строка 136 · function

```
UE_FORCEINLINE_HINT FString FVector2DHalf::ToString() const
```

AST · строки 136–139

```
138 Возвращает FString::Printf(TEXT("X=%3.3f Y=%3.3f"), (float)X, (float)Y )
```

<a id="sym-1222710"></a>

## FVector2DHalf::operator FVector2f

Source/Runtime/Core/Public/Math/Vector2DHalf.h, строка 142 · function

```
UE_FORCEINLINE_HINT FVector2DHalf::operator FVector2f() const
```

Границы Ctags · строки 142–145

```
144 Возвращает FVector2f((float)X,(float)Y)
```

<a id="sym-1222711"></a>

## FVector2DHalf::operator FVector2d

Source/Runtime/Core/Public/Math/Vector2DHalf.h, строка 147 · function

```
UE_FORCEINLINE_HINT FVector2DHalf::operator FVector2d() const
```

Границы Ctags · строки 147–150

```
149 Возвращает FVector2d((float)X,(float)Y)
```

<a id="sym-1222712"></a>

## FVector2DHalf::SetTruncate

Source/Runtime/Core/Public/Math/Vector2DHalf.h, строка 152 · function

```
void FVector2DHalf::SetTruncate(float InX,float InY)
```

AST · строки 152–156

```
154 Вызывает X.SetTruncate(InX)
155 Вызывает Y.SetTruncate(InY)
```

<a id="sym-1222713"></a>

## FVector2DHalf::SetTruncate

Source/Runtime/Core/Public/Math/Vector2DHalf.h, строка 158 · function

```
UE_FORCEINLINE_HINT void FVector2DHalf::SetTruncate(const FVector2f & Vector2D)
```

Передаёт управление SetTruncate с аргументами Vector2D.X,Vector2D.Y. Сам вызов записан как отдельная инструкция.

AST · строки 158–161

```
160 Вызывает SetTruncate(Vector2D.X,Vector2D.Y)
```

<a id="sym-1222714"></a>

## FVector2DHalf::SetTruncate

Source/Runtime/Core/Public/Math/Vector2DHalf.h, строка 163 · function

```
UE_FORCEINLINE_HINT void FVector2DHalf::SetTruncate(const FVector2d & Vector2D)
```

AST · строки 163–166

```
165 Вызывает SetTruncate((float)Vector2D.X,(float)Vector2D.Y)
```

<a id="sym-1222715"></a>

## UE::Math::TVector4::TVector4

Source/Runtime/Core/Public/Math/Vector4.h, строка 69 · prototype

```
UE::Math::TVector4::TVector4(const UE::Math::TVector<T> & InVector)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222781)

Комментарий исходника

```
Constructor from 3D TVector. W is set to 1.

@param InVector 3D Vector to set first three components.
```

<a id="sym-1222716"></a>

## UE::Math::TVector4::TVector4

Source/Runtime/Core/Public/Math/Vector4.h, строка 78 · function

```
UE::Math::TVector4::TVector4(const UE::Math::TVector<T> & InVector,FArg InW)
```

AST · строки 78–85

```
79 Инициализирует — : X(InVector.X) , Y(InVector.Y) , Z(InVector.Z) , W((T)InW)
84 Вызывает DiagnosticCheckNaN()
```

<a id="sym-1222717"></a>

## UE::Math::TVector4::TVector4

Source/Runtime/Core/Public/Math/Vector4.h, строка 94 · function

```
UE::Math::TVector4::TVector4(const UE::Math::TVector4<T> & InVector,FArg OverrideW)
```

AST · строки 94–101

```
95 Инициализирует — : X(InVector.X) , Y(InVector.Y) , Z(InVector.Z) , W((T)OverrideW)
100 Вызывает DiagnosticCheckNaN()
```

<a id="sym-1222718"></a>

## UE::Math::TVector4::TVector4

Source/Runtime/Core/Public/Math/Vector4.h, строка 108 · function

```
UE::Math::TVector4::TVector4(const FLinearColor & InColor)
```

AST · строки 108–115

```
109 Инициализирует — : X(InColor.R) , Y(InColor.G) , Z(InColor.B) , W(InColor.A)
114 Вызывает DiagnosticCheckNaN()
```

<a id="sym-1222719"></a>

## UE::Math::TVector4::TVector4

Source/Runtime/Core/Public/Math/Vector4.h, строка 123 · function

```
UE::Math::TVector4::TVector4(const FLinearColor & InColor,T InOverrideW)
```

AST · строки 123–130

```
124 Инициализирует — : X(InColor.R) , Y(InColor.G) , Z(InColor.B) , W(InOverrideW)
129 Вызывает DiagnosticCheckNaN()
```

<a id="sym-1222720"></a>

## UE::Math::TVector4::TVector4

Source/Runtime/Core/Public/Math/Vector4.h, строка 144 · prototype

```
UE::Math::TVector4::TVector4(T InX=0.0f,T InY=0.0f,T InZ=0.0f,T InW=1.0f)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222782)

Комментарий исходника

```
Creates and initializes a new vector from the specified components.

@param InX X Coordinate.
@param InY Y Coordinate.
@param InZ Z Coordinate.
@param InW W Coordinate.

NOTE: This default constructor is unlike TVector, TMatrix etc. in that it
      actually initializes the instance.  Ideally it should be = default;
      in the same way, but this would break backwards compatibility.
```

<a id="sym-1222721"></a>

## UE::Math::TVector4::TVector4

Source/Runtime/Core/Public/Math/Vector4.h, строка 152 · prototype

```
UE::Math::TVector4::TVector4(TVector2<T> InXY,TVector2<T> InZW)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222785)

Комментарий исходника

```
Creates and initializes a new vector from the specified 2D vectors.

@param InXY A 2D vector holding the X- and Y-components.
@param InZW A 2D vector holding the Z- and W-components.
```

<a id="sym-1222722"></a>

## UE::Math::TVector4::TVector4

Source/Runtime/Core/Public/Math/Vector4.h, строка 160 · prototype

```
UE::Math::TVector4::TVector4(const TIntVector4<IntType> & InVector)
```

Комментарий исходника

```
Creates and initializes a new vector from an int vector value.

@param InVector IntVector used to set vector.
```

<a id="sym-1222723"></a>

## UE::Math::TVector4::TVector4

Source/Runtime/Core/Public/Math/Vector4.h, строка 167 · prototype

```
UE::Math::TVector4::TVector4(EForceInit)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222783)

Комментарий исходника

```
Creates and initializes a new vector to zero.

@param EForceInit Force Init Enum.
```

<a id="sym-1222724"></a>

## UE::Math::TVector4::TVector4

Source/Runtime/Core/Public/Math/Vector4.h, строка 174 · prototype

```
UE::Math::TVector4::TVector4(ENoInit)
```

Комментарий исходника

```
Creates an uninitialized new vector.

@param ENoInit Force uninitialized enum.
```

<a id="sym-1222725"></a>

## UE::Math::TVector4::Zero

Source/Runtime/Core/Public/Math/Vector4.h, строка 179 · function

```
TVector4<T> UE::Math::TVector4::Zero()
```

AST · строки 179–182

```
181 Возвращает TVector4(T(0), T(0), T(0), T(0))
```

<a id="sym-1222726"></a>

## UE::Math::TVector4::One

Source/Runtime/Core/Public/Math/Vector4.h, строка 185 · function

```
TVector4<T> UE::Math::TVector4::One()
```

AST · строки 185–188

```
187 Возвращает TVector4(T(1), T(1), T(1), T(1))
```

<a id="sym-1222727"></a>

## UE::Math::TVector4::operator []

Source/Runtime/Core/Public/Math/Vector4.h, строка 196 · prototype

```
UE_FORCEINLINE_HINT T & UE::Math::TVector4::operator [](int32 ComponentIndex)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222787)

Комментарий исходника

```
Access a specific component of the vector.

@param ComponentIndex The index of the component.
@return Reference to the desired component.
```

<a id="sym-1222728"></a>

## UE::Math::TVector4::operator []

Source/Runtime/Core/Public/Math/Vector4.h, строка 204 · prototype

```
UE_FORCEINLINE_HINT T UE::Math::TVector4::operator [](int32 ComponentIndex) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222788)

Комментарий исходника

```
Access a specific component of the vector.

@param ComponentIndex The index of the component.
@return Copy of the desired component.
```

<a id="sym-1222729"></a>

## UE::Math::TVector4::operator -

Source/Runtime/Core/Public/Math/Vector4.h, строка 213 · prototype

```
UE_FORCEINLINE_HINT TVector4<T> UE::Math::TVector4::operator -() const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222790)

Комментарий исходника

```
Gets a negated copy of the vector.

@return A negated copy of the vector.
```

<a id="sym-1222730"></a>

## UE::Math::TVector4::operator +

Source/Runtime/Core/Public/Math/Vector4.h, строка 221 · prototype

```
UE_FORCEINLINE_HINT TVector4<T> UE::Math::TVector4::operator +(const TVector4<T> & V) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222791)

Комментарий исходника

```
Gets the result of adding a vector to this.

@param V The vector to add.
@return The result of vector addition.
```

<a id="sym-1222731"></a>

## UE::Math::TVector4::operator +=

Source/Runtime/Core/Public/Math/Vector4.h, строка 229 · prototype

```
TVector4<T> UE::Math::TVector4::operator +=(const TVector4<T> & V)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222792)

Комментарий исходника

```
Adds another vector to this one.

@param V The other vector to add.
@return Copy of the vector after addition.
```

<a id="sym-1222732"></a>

## UE::Math::TVector4::operator -

Source/Runtime/Core/Public/Math/Vector4.h, строка 237 · prototype

```
UE_FORCEINLINE_HINT TVector4<T> UE::Math::TVector4::operator -(const TVector4<T> & V) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222793)

Комментарий исходника

```
Gets the result of subtracting a vector from this.

@param V The vector to subtract.
@return The result of vector subtraction.
```

<a id="sym-1222733"></a>

## UE::Math::TVector4::operator -=

Source/Runtime/Core/Public/Math/Vector4.h, строка 245 · prototype

```
TVector4<T> UE::Math::TVector4::operator -=(const TVector4<T> & V)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222794)

Комментарий исходника

```
Subtracts another vector to this one.

@param V The other vector to subtract.
@return Copy of the vector after subtraction.
```

<a id="sym-1222734"></a>

## UE::Math::TVector4::operator +

Source/Runtime/Core/Public/Math/Vector4.h, строка 254 · function

```
UE_FORCEINLINE_HINT TVector4<T> UE::Math::TVector4::operator +(FArg Bias) const
```

AST · строки 254–257

```
256 Возвращает TVector4<T>(X + (T)Bias, Y + (T)Bias, Z + (T)Bias, W + (T)Bias)
```

<a id="sym-1222735"></a>

## UE::Math::TVector4::operator -

Source/Runtime/Core/Public/Math/Vector4.h, строка 266 · function

```
UE_FORCEINLINE_HINT TVector4<T> UE::Math::TVector4::operator -(FArg Bias) const
```

AST · строки 266–269

```
268 Возвращает TVector4<T>(X - (T)Bias, Y - (T)Bias, Z - (T)Bias, W - (T)Bias)
```

<a id="sym-1222736"></a>

## UE::Math::TVector4::operator *

Source/Runtime/Core/Public/Math/Vector4.h, строка 278 · function

```
UE_FORCEINLINE_HINT TVector4<T> UE::Math::TVector4::operator *(FArg Scale) const
```

Возвращает результат TVector4 с аргументами X * Scale, Y * Scale, Z * Scale, W * Scale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–281

```
280 Возвращает TVector4(X * Scale, Y * Scale, Z * Scale, W * Scale)
```

<a id="sym-1222737"></a>

## UE::Math::TVector4::operator /

Source/Runtime/Core/Public/Math/Vector4.h, строка 290 · function

```
TVector4<T> UE::Math::TVector4::operator /(FArg Scale) const
```

AST · строки 290–294

```
292 Объявляет — const T RScale = T(1.0f) / Scale;
293 Возвращает TVector4(X * RScale, Y * RScale, Z * RScale, W * RScale)
```

<a id="sym-1222738"></a>

## UE::Math::TVector4::operator /

Source/Runtime/Core/Public/Math/Vector4.h, строка 302 · prototype

```
TVector4<T> UE::Math::TVector4::operator /(const TVector4<T> & V) const
```

Комментарий исходника

```
Gets the result of dividing this vector.

@param V What to divide by.
@return The result of division.
```

<a id="sym-1222739"></a>

## UE::Math::TVector4::operator *

Source/Runtime/Core/Public/Math/Vector4.h, строка 310 · prototype

```
TVector4<T> UE::Math::TVector4::operator *(const TVector4<T> & V) const
```

Комментарий исходника

```
Gets the result of multiplying a vector with this.

@param V The vector to multiply.
@return The result of vector multiplication.
```

<a id="sym-1222740"></a>

## UE::Math::TVector4::operator *=

Source/Runtime/Core/Public/Math/Vector4.h, строка 318 · prototype

```
TVector4<T> UE::Math::TVector4::operator *=(const TVector4<T> & V)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222817)

Комментарий исходника

```
Gets the result of multiplying a vector with another Vector (component wise).

@param V The vector to multiply.
@return The result of vector multiplication.
```

<a id="sym-1222741"></a>

## UE::Math::TVector4::operator /=

Source/Runtime/Core/Public/Math/Vector4.h, строка 326 · prototype

```
TVector4<T> UE::Math::TVector4::operator /=(const TVector4<T> & V)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222818)

Комментарий исходника

```
Gets the result of dividing a vector with another Vector (component wise).

@param V The vector to divide with.
@return The result of vector multiplication.
```

<a id="sym-1222742"></a>

## UE::Math::TVector4::operator *=

Source/Runtime/Core/Public/Math/Vector4.h, строка 335 · function

```
TVector4<T> UE::Math::TVector4::operator *=(FArg Scale)
```

AST · строки 335–340

```
337 Обновляет X операцией *= с Scale
337 Обновляет Y операцией *= с Scale
337 Обновляет Z операцией *= с Scale
337 Обновляет W операцией *= с Scale
338 Вызывает DiagnosticCheckNaN()
339 Возвращает *this
```

<a id="sym-1222743"></a>

## UE::Math::TVector4::operator /=

Source/Runtime/Core/Public/Math/Vector4.h, строка 349 · function

```
TVector4<T> UE::Math::TVector4::operator /=(FArg Scale)
```

AST · строки 349–355

```
351 Объявляет — const T RV = T(1.0f) / Scale;
352 Обновляет X операцией *= с RV
352 Обновляет Y операцией *= с RV
352 Обновляет Z операцией *= с RV
352 Обновляет W операцией *= с RV
353 Вызывает DiagnosticCheckNaN()
354 Возвращает *this
```

<a id="sym-1222744"></a>

## UE::Math::TVector4::operator ==

Source/Runtime/Core/Public/Math/Vector4.h, строка 363 · prototype

```
bool UE::Math::TVector4::operator ==(const TVector4<T> & V) const
```

Комментарий исходника

```
Checks for equality against another vector.

@param V The other vector.
@return true if the two vectors are the same, otherwise false.
```

<a id="sym-1222745"></a>

## UE::Math::TVector4::operator !=

Source/Runtime/Core/Public/Math/Vector4.h, строка 371 · prototype

```
bool UE::Math::TVector4::operator !=(const TVector4<T> & V) const
```

Комментарий исходника

```
Checks for inequality against another vector.

@param V The other vector.
@return true if the two vectors are different, otherwise false.
```

<a id="sym-1222746"></a>

## UE::Math::TVector4::operator ^

Source/Runtime/Core/Public/Math/Vector4.h, строка 379 · prototype

```
TVector4<T> UE::Math::TVector4::operator ^(const TVector4<T> & V) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222796)

Комментарий исходника

```
Calculate Cross product between this and another vector.

@param V The other vector.
@return The Cross product.
```

<a id="sym-1222747"></a>

## UE::Math::TVector4::Component

Source/Runtime/Core/Public/Math/Vector4.h, строка 391 · prototype

```
T & UE::Math::TVector4::Component(int32 Index)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222797)

Комментарий исходника

```
Gets a specific component of the vector.

@param Index The index of the component.
@return Reference to the component.
```

<a id="sym-1222748"></a>

## UE::Math::TVector4::Component

Source/Runtime/Core/Public/Math/Vector4.h, строка 399 · prototype

```
const T & UE::Math::TVector4::Component(int32 Index) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222798)

Комментарий исходника

```
Gets a specific component of the vector.

@param Index The index of the component.
@return Reference to the component.
```

<a id="sym-1222749"></a>

## UE::Math::TVector4::IsValidIndex

Source/Runtime/Core/Public/Math/Vector4.h, строка 407 · prototype

```
bool UE::Math::TVector4::IsValidIndex(int32 Index) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222799)

Комментарий исходника

```
Tests if index is valid, i.e. greater than or equal to zero, and less than the number of components in the vector.

@param Index Index to test.
@returns True if index is valid. False otherwise.
```

<a id="sym-1222750"></a>

## UE::Math::TVector4::Equals

Source/Runtime/Core/Public/Math/Vector4.h, строка 416 · prototype

```
bool UE::Math::TVector4::Equals(const TVector4<T> & V,T Tolerance=UE_KINDA_SMALL_NUMBER) const
```

Комментарий исходника

```
Error tolerant comparison.

@param V Vector to compare against.
@param Tolerance Error Tolerance.
@return true if the two vectors are equal within specified tolerance, otherwise false.
```

<a id="sym-1222751"></a>

## UE::Math::TVector4::IsUnit3

Source/Runtime/Core/Public/Math/Vector4.h, строка 424 · prototype

```
bool UE::Math::TVector4::IsUnit3(T LengthSquaredTolerance=UE_KINDA_SMALL_NUMBER) const
```

Комментарий исходника

```
Check if the vector is of unit length, with specified tolerance.

@param LengthSquaredTolerance Tolerance against squared length.
@return true if the vector is a unit vector within the specified tolerance.
```

<a id="sym-1222752"></a>

## UE::Math::TVector4::ToString

Source/Runtime/Core/Public/Math/Vector4.h, строка 431 · prototype

```
FString UE::Math::TVector4::ToString() const
```

Комментарий исходника

```
Get a textual representation of the vector.

@return Text describing the vector.
```

<a id="sym-1222753"></a>

## UE::Math::TVector4::InitFromString

Source/Runtime/Core/Public/Math/Vector4.h, строка 440 · prototype

```
bool UE::Math::TVector4::InitFromString(const FString & InSourceString)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222804)

Комментарий исходника

```
Initialize this Vector based on an FString. The String is expected to contain X=, Y=, Z=, W=.
The TVector4 will be bogus when InitFromString returns false.

@param InSourceString	FString containing the vector values.
@return true if the X,Y,Z values were read successfully; false otherwise.
```

<a id="sym-1222754"></a>

## UE::Math::TVector4::GetSafeNormal

Source/Runtime/Core/Public/Math/Vector4.h, строка 448 · prototype

```
TVector4 UE::Math::TVector4::GetSafeNormal(T Tolerance=UE_SMALL_NUMBER) const
```

Комментарий исходника

```
Returns a normalized copy of the vector if safe to normalize.

@param Tolerance Minimum squared length of vector for normalization.
@return A normalized copy of the vector or a zero vector.
```

<a id="sym-1222755"></a>

## UE::Math::TVector4::GetUnsafeNormal3

Source/Runtime/Core/Public/Math/Vector4.h, строка 455 · prototype

```
TVector4 UE::Math::TVector4::GetUnsafeNormal3() const
```

Комментарий исходника

```
Calculates normalized version of vector without checking if it is non-zero.

@return Normalized version of vector.
```

<a id="sym-1222756"></a>

## UE::Math::TVector4::ToOrientationRotator

Source/Runtime/Core/Public/Math/Vector4.h, строка 462 · prototype

```
TRotator<T> UE::Math::TVector4::ToOrientationRotator() const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197358)

Комментарий исходника

```
Return the FRotator orientation corresponding to the direction in which the vector points.
Sets Yaw and Pitch to the proper numbers, and sets roll to zero because the roll can't be determined from a vector.
@return FRotator from the Vector's direction.
```

<a id="sym-1222757"></a>

## UE::Math::TVector4::ToOrientationQuat

Source/Runtime/Core/Public/Math/Vector4.h, строка 468 · prototype

```
TQuat<T> UE::Math::TVector4::ToOrientationQuat() const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197360)

Комментарий исходника

```
Return the Quaternion orientation corresponding to the direction in which the vector points.
@return Quaternion from the Vector's direction.
```

<a id="sym-1222758"></a>

## UE::Math::TVector4::Rotation

Source/Runtime/Core/Public/Math/Vector4.h, строка 477 · function

```
UE_FORCEINLINE_HINT TRotator<T> UE::Math::TVector4::Rotation() const
```

Возвращает результат ToOrientationRotator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 477–480

```
479 Возвращает ToOrientationRotator()
```

<a id="sym-1222759"></a>

## UE::Math::TVector4::Set

Source/Runtime/Core/Public/Math/Vector4.h, строка 490 · prototype

```
void UE::Math::TVector4::Set(T InX,T InY,T InZ,T InW)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222789)

Комментарий исходника

```
Set all of the vectors coordinates.

@param InX New X Coordinate.
@param InY New Y Coordinate.
@param InZ New Z Coordinate.
@param InW New W Coordinate.
```

<a id="sym-1222760"></a>

## UE::Math::TVector4::ComponentMin

Source/Runtime/Core/Public/Math/Vector4.h, строка 493 · prototype

```
TVector4<T> UE::Math::TVector4::ComponentMin(const TVector4<T> & Other) const
```

Комментарий исходника

```
Gets the component-wise min of two vectors.
```

<a id="sym-1222761"></a>

## UE::Math::TVector4::ComponentMax

Source/Runtime/Core/Public/Math/Vector4.h, строка 496 · prototype

```
TVector4<T> UE::Math::TVector4::ComponentMax(const TVector4<T> & Other) const
```

Комментарий исходника

```
Gets the component-wise max of two vectors.
```

<a id="sym-1222762"></a>

## UE::Math::TVector4::Size3

Source/Runtime/Core/Public/Math/Vector4.h, строка 503 · prototype

```
T UE::Math::TVector4::Size3() const
```

Комментарий исходника

```
Get the length of this vector not taking W component into account.

@return The length of this vector.
```

<a id="sym-1222763"></a>

## UE::Math::TVector4::SizeSquared3

Source/Runtime/Core/Public/Math/Vector4.h, строка 510 · prototype

```
T UE::Math::TVector4::SizeSquared3() const
```

Комментарий исходника

```
Get the squared length of this vector not taking W component into account.

@return The squared length of this vector.
```

<a id="sym-1222764"></a>

## UE::Math::TVector4::Size

Source/Runtime/Core/Public/Math/Vector4.h, строка 517 · prototype

```
T UE::Math::TVector4::Size() const
```

Комментарий исходника

```
Get the length (magnitude) of this vector, taking the W component into account

@return The length of this vector
```

<a id="sym-1222765"></a>

## UE::Math::TVector4::SizeSquared

Source/Runtime/Core/Public/Math/Vector4.h, строка 524 · prototype

```
T UE::Math::TVector4::SizeSquared() const
```

Комментарий исходника

```
Get the squared length of this vector, taking the W component into account

@return The squared length of this vector
```

<a id="sym-1222766"></a>

## UE::Math::TVector4::ContainsNaN

Source/Runtime/Core/Public/Math/Vector4.h, строка 527 · prototype

```
bool UE::Math::TVector4::ContainsNaN() const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222814)

Комментарий исходника

```
Utility to check if there are any non-finite values (NaN or Inf) in this vector.
```

<a id="sym-1222767"></a>

## UE::Math::TVector4::IsNearlyZero3

Source/Runtime/Core/Public/Math/Vector4.h, строка 530 · prototype

```
bool UE::Math::TVector4::IsNearlyZero3(T Tolerance=UE_KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222815)

Комментарий исходника

```
Utility to check if the XYZ components of this vector are nearly zero given the tolerance.
```

<a id="sym-1222768"></a>

## UE::Math::TVector4::IsNearlyZero

Source/Runtime/Core/Public/Math/Vector4.h, строка 533 · prototype

```
bool UE::Math::TVector4::IsNearlyZero(T Tolerance=UE_KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222816)

Комментарий исходника

```
Utility to check if all of the components of this vector are nearly zero given the tolerance.
```

<a id="sym-1222769"></a>

## UE::Math::TVector4::Reflect3

Source/Runtime/Core/Public/Math/Vector4.h, строка 536 · prototype

```
TVector4<T> UE::Math::TVector4::Reflect3(const TVector4<T> & Normal) const
```

Комментарий исходника

```
Reflect vector.
```

<a id="sym-1222770"></a>

## UE::Math::TVector4::FindBestAxisVectors3

Source/Runtime/Core/Public/Math/Vector4.h, строка 542 · prototype

```
void UE::Math::TVector4::FindBestAxisVectors3(TVector4<T> & Axis1,TVector4<T> & Axis2) const
```

[Разбор связанной реализации](symbols-1223.md#sym-1222830)

Комментарий исходника

```
Find good arbitrary axis vectors to represent U and V axes of a plane,
given just the normal.
```

<a id="sym-1222771"></a>

## UE::Math::TVector4::DiagnosticCheckNaN

Source/Runtime/Core/Public/Math/Vector4.h, строка 545 · function

```
void UE::Math::TVector4::DiagnosticCheckNaN()
```

AST · строки 545–551

```
547 Если (ContainsNaN())
549   Вызывает logOrEnsureNanError(TEXT("FVector4 contains NaN: %s"), *ToString())
```

<a id="sym-1222772"></a>

## UE::Math::TVector4::DiagnosticCheckNaN

Source/Runtime/Core/Public/Math/Vector4.h, строка 553 · function

```
UE_FORCEINLINE_HINT void UE::Math::TVector4::DiagnosticCheckNaN()
```

AST · строки 553–553

```
553 Пустое тело функции.
```

<a id="sym-1222773"></a>

## UE::Math::TVector4::SerializeFromVector3

Source/Runtime/Core/Public/Math/Vector4.h, строка 557 · prototype

```
bool UE::Math::TVector4::SerializeFromVector3(FName StructTag,FArchive & Ar)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222820)

<a id="sym-1222774"></a>

## UE::Math::TVector4::Serialize

Source/Runtime/Core/Public/Math/Vector4.h, строка 560 · function

```
bool UE::Math::TVector4::Serialize(FArchive & Ar)
```

AST · строки 560–564

```
562 Операция — Ar << *this
563 Возвращает true
```

<a id="sym-1222775"></a>

## UE::Math::TVector4::SerializeFromMismatchedTag

Source/Runtime/Core/Public/Math/Vector4.h, строка 566 · function

```
bool UE::Math::TVector4::SerializeFromMismatchedTag(FName StructTag,FArchive & Ar)
```

AST · строки 566–581

```
568 Если (SerializeFromVector3(StructTag, Ar))
570   Возвращает true
573 Если (std::is_same_v<T, float>)
575   Возвращает UE_SERIALIZE_VARIANT_FROM_MISMATCHED_TAG(Ar, Vector4, Vector4f, Vector4d)
577 Иначе
579   Возвращает UE_SERIALIZE_VARIANT_FROM_MISMATCHED_TAG(Ar, Vector4, Vector4d, Vector4f)
```

<a id="sym-1222776"></a>

## UE::Math::TVector4::TVector4

Source/Runtime/Core/Public/Math/Vector4.h, строка 585 · function

```
UE::Math::TVector4::TVector4(const TVector4<FArg> & From)
```

AST · строки 585–585

```
585 Инициализирует — : TVector4<T>((T)From.X, (T)From.Y, (T)From.Z, (T)From.W)
585 Пустое тело функции.
```

<a id="sym-1222777"></a>

## UE::Math::TVector4::TVector4

Source/Runtime/Core/Public/Math/Vector4.h, строка 589 · function

```
UE::Math::TVector4::TVector4(const TVector4<FArg> & From)
```

AST · строки 589–589

```
589 Инициализирует — : TVector4<T>((T)From.X, (T)From.Y, (T)From.Z, (T)From.W)
589 Пустое тело функции.
```

<a id="sym-1222778"></a>

## UE::Math::GetTypeHash

Source/Runtime/Core/Public/Math/Vector4.h, строка 598 · function

```
UE_FORCEINLINE_HINT uint32 UE::Math::GetTypeHash(const UE::Math::TVector4<T> & Vector)
```

AST · строки 598–601

```
600 Возвращает FCrc::MemCrc_DEPRECATED(&Vector, sizeof(Vector))
```

<a id="sym-1222779"></a>

## UE::Math::operator <<

Source/Runtime/Core/Public/Math/Vector4.h, строка 611 · function

```
FArchive & UE::Math::operator <<(FArchive & Ar,TVector4<float> & V)
```

Границы Ctags · строки 611–614

```
613 Возвращает Ar << V.X << V.Y << V.Z << V.W
```

<a id="sym-1222780"></a>

## UE::Math::operator <<

Source/Runtime/Core/Public/Math/Vector4.h, строка 616 · function

```
FArchive & UE::Math::operator <<(FArchive & Ar,TVector4<double> & V)
```

Границы Ctags · строки 616–631

```
618 Если (Ar.UEVer() >= EUnrealEngineObjectUE5Version::LARGE_WORLD_COORDINATES)
620   Операция — Ar << V.X << V.Y << V.Z << V.W
622 Иначе
624   Вызывает checkf(Ar.IsLoading(), TEXT("float -> double conversion applied outside of load!"))
626   Объявляет — float X, Y, Z, W;
627   Операция — Ar << X << Y << Z << W
628   Записывает в V значение TVector4<double>(X, Y, Z, W)
630 Возвращает Ar
```

<a id="sym-1222781"></a>

## UE::Math::TVector4::TVector4

Source/Runtime/Core/Public/Math/Vector4.h, строка 638 · function

```
UE::Math::TVector4::TVector4(const UE::Math::TVector<T> & InVector)
```

AST · строки 638–645

```
639 Инициализирует — : X(InVector.X) , Y(InVector.Y) , Z(InVector.Z) , W(1.0f)
644 Вызывает DiagnosticCheckNaN()
```

<a id="sym-1222782"></a>

## UE::Math::TVector4::TVector4

Source/Runtime/Core/Public/Math/Vector4.h, строка 648 · function

```
UE::Math::TVector4::TVector4(T InX,T InY,T InZ,T InW)
```

AST · строки 648–655

```
649 Инициализирует — : X(InX) , Y(InY) , Z(InZ) , W(InW)
654 Вызывает DiagnosticCheckNaN()
```

<a id="sym-1222783"></a>

## UE::Math::TVector4::TVector4

Source/Runtime/Core/Public/Math/Vector4.h, строка 659 · function

```
UE::Math::TVector4::TVector4(EForceInit)
```

AST · строки 659–666

```
660 Инициализирует — : X(0.f) , Y(0.f) , Z(0.f) , W(0.f)
665 Вызывает DiagnosticCheckNaN()
```

<a id="sym-1222784"></a>

## UE::Math::TVector4::TVector4

Source/Runtime/Core/Public/Math/Vector4.h, строка 670 · function

```
UE_FORCEINLINE_HINT UE::Math::TVector4::TVector4(ENoInit)
```

AST · строки 670–672

```
671 Пустое тело функции.
```

<a id="sym-1222785"></a>

## UE::Math::TVector4::TVector4

Source/Runtime/Core/Public/Math/Vector4.h, строка 676 · function

```
UE::Math::TVector4::TVector4(TVector2<T> InXY,TVector2<T> InZW)
```

AST · строки 676–683

```
677 Инициализирует — : X(InXY.X) , Y(InXY.Y) , Z(InZW.X) , W(InZW.Y)
682 Вызывает DiagnosticCheckNaN()
```

<a id="sym-1222786"></a>

## UE::Math::TVector4::TVector4

Source/Runtime/Core/Public/Math/Vector4.h, строка 687 · function

```
UE_FORCEINLINE_HINT UE::Math::TVector4::TVector4(const TIntVector4<IntType> & InVector)
```

Границы Ctags · строки 687–693

```
692 Пустое тело функции.
```

<a id="sym-1222787"></a>

## UE::Math::TVector4::operator []

Source/Runtime/Core/Public/Math/Vector4.h, строка 696 · function

```
UE_FORCEINLINE_HINT T & UE::Math::TVector4::operator [](int32 ComponentIndex)
```

Возвращает результат Component с аргументами ComponentIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 696–699

```
698 Возвращает Component(ComponentIndex)
```

<a id="sym-1222788"></a>

## UE::Math::TVector4::operator []

Source/Runtime/Core/Public/Math/Vector4.h, строка 703 · function

```
UE_FORCEINLINE_HINT T UE::Math::TVector4::operator [](int32 ComponentIndex) const
```

Возвращает результат Component с аргументами ComponentIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 703–706

```
705 Возвращает Component(ComponentIndex)
```

<a id="sym-1222789"></a>

## UE::Math::TVector4::Set

Source/Runtime/Core/Public/Math/Vector4.h, строка 710 · function

```
void UE::Math::TVector4::Set(T InX,T InY,T InZ,T InW)
```

AST · строки 710–718

```
712 Записывает в X значение InX
713 Записывает в Y значение InY
714 Записывает в Z значение InZ
715 Записывает в W значение InW
717 Вызывает DiagnosticCheckNaN()
```

<a id="sym-1222790"></a>

## UE::Math::TVector4::operator -

Source/Runtime/Core/Public/Math/Vector4.h, строка 722 · function

```
UE_FORCEINLINE_HINT TVector4<T> UE::Math::TVector4::operator -() const
```

Возвращает результат TVector4 с аргументами -X, -Y, -Z, -W. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 722–725

```
724 Возвращает TVector4(-X, -Y, -Z, -W)
```

<a id="sym-1222791"></a>

## UE::Math::TVector4::operator +

Source/Runtime/Core/Public/Math/Vector4.h, строка 729 · function

```
UE_FORCEINLINE_HINT TVector4<T> UE::Math::TVector4::operator +(const TVector4<T> & V) const
```

Возвращает результат TVector4 с аргументами X + V.X, Y + V.Y, Z + V.Z, W + V.W. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 729–732

```
731 Возвращает TVector4(X + V.X, Y + V.Y, Z + V.Z, W + V.W)
```

<a id="sym-1222792"></a>

## UE::Math::TVector4::operator +=

Source/Runtime/Core/Public/Math/Vector4.h, строка 736 · function

```
TVector4<T> UE::Math::TVector4::operator +=(const TVector4<T> & V)
```

AST · строки 736–741

```
738 Обновляет X операцией += с V.X
738 Обновляет Y операцией += с V.Y
738 Обновляет Z операцией += с V.Z
738 Обновляет W операцией += с V.W
739 Вызывает DiagnosticCheckNaN()
740 Возвращает *this
```

<a id="sym-1222793"></a>

## UE::Math::TVector4::operator -

Source/Runtime/Core/Public/Math/Vector4.h, строка 745 · function

```
UE_FORCEINLINE_HINT TVector4<T> UE::Math::TVector4::operator -(const TVector4<T> & V) const
```

Возвращает результат TVector4 с аргументами X - V.X, Y - V.Y, Z - V.Z, W - V.W. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 745–748

```
747 Возвращает TVector4(X - V.X, Y - V.Y, Z - V.Z, W - V.W)
```

<a id="sym-1222794"></a>

## UE::Math::TVector4::operator -=

Source/Runtime/Core/Public/Math/Vector4.h, строка 752 · function

```
TVector4<T> UE::Math::TVector4::operator -=(const TVector4<T> & V)
```

AST · строки 752–757

```
754 Обновляет X операцией -= с V.X
754 Обновляет Y операцией -= с V.Y
754 Обновляет Z операцией -= с V.Z
754 Обновляет W операцией -= с V.W
755 Вызывает DiagnosticCheckNaN()
756 Возвращает *this
```

<a id="sym-1222795"></a>

## UE::Math::TVector4::operator *

Source/Runtime/Core/Public/Math/Vector4.h, строка 761 · function

```
UE_FORCEINLINE_HINT TVector4<T> UE::Math::TVector4::operator *(const TVector4<T> & V) const
```

Возвращает результат TVector4 с аргументами X * V.X, Y * V.Y, Z * V.Z, W * V.W. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 761–764

```
763 Возвращает TVector4(X * V.X, Y * V.Y, Z * V.Z, W * V.W)
```

<a id="sym-1222796"></a>

## UE::Math::TVector4::operator ^

Source/Runtime/Core/Public/Math/Vector4.h, строка 768 · function

```
TVector4<T> UE::Math::TVector4::operator ^(const TVector4<T> & V) const
```

AST · строки 768–776

```
770 Возвращает TVector4( Y * V.Z - Z * V.Y, Z * V.X - X * V.Z, X * V.Y - Y * V.X, T(0.0f) )
```

<a id="sym-1222797"></a>

## UE::Math::TVector4::Component

Source/Runtime/Core/Public/Math/Vector4.h, строка 780 · function

```
T & UE::Math::TVector4::Component(int32 Index)
```

Границы Ctags с фрагментами · строки 780–786

```
782 Вызывает check(IsValidIndex(Index))
783 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return XYZW[Index];
785 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1222798"></a>

## UE::Math::TVector4::Component

Source/Runtime/Core/Public/Math/Vector4.h, строка 789 · function

```
const T & UE::Math::TVector4::Component(int32 Index) const
```

Границы Ctags с фрагментами · строки 789–795

```
791 Вызывает check(IsValidIndex(Index))
792 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return XYZW[Index];
794 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1222799"></a>

## UE::Math::TVector4::IsValidIndex

Source/Runtime/Core/Public/Math/Vector4.h, строка 798 · function

```
bool UE::Math::TVector4::IsValidIndex(int32 Index) const
```

AST · строки 798–801

```
800 Возвращает (Index >= 0) && (Index < NumComponents)
```

<a id="sym-1222800"></a>

## UE::Math::TVector4::operator ==

Source/Runtime/Core/Public/Math/Vector4.h, строка 804 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TVector4::operator ==(const TVector4<T> & V) const
```

AST · строки 804–807

```
806 Возвращает ((X == V.X) && (Y == V.Y) && (Z == V.Z) && (W == V.W))
```

<a id="sym-1222801"></a>

## UE::Math::TVector4::operator !=

Source/Runtime/Core/Public/Math/Vector4.h, строка 811 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TVector4::operator !=(const TVector4<T> & V) const
```

AST · строки 811–814

```
813 Возвращает ((X != V.X) || (Y != V.Y) || (Z != V.Z) || (W != V.W))
```

<a id="sym-1222802"></a>

## UE::Math::TVector4::Equals

Source/Runtime/Core/Public/Math/Vector4.h, строка 818 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TVector4::Equals(const TVector4<T> & V,T Tolerance) const
```

AST · строки 818–821

```
820 Возвращает FMath::Abs(X-V.X) <= Tolerance && FMath::Abs(Y-V.Y) <= Tolerance && FMath::Abs(Z-V.Z) <= Tolerance && FMath::Abs(W-V.W) <= Tolerance
```

<a id="sym-1222803"></a>

## UE::Math::TVector4::ToString

Source/Runtime/Core/Public/Math/Vector4.h, строка 825 · function

```
UE_FORCEINLINE_HINT FString UE::Math::TVector4::ToString() const
```

AST · строки 825–828

```
827 Возвращает FString::Printf(TEXT("X=%3.3f Y=%3.3f Z=%3.3f W=%3.3f"), X, Y, Z, W)
```

<a id="sym-1222804"></a>

## UE::Math::TVector4::InitFromString

Source/Runtime/Core/Public/Math/Vector4.h, строка 832 · function

```
bool UE::Math::TVector4::InitFromString(const FString & InSourceString)
```

AST · строки 832–844

```
834 Записывает в X значение Y = Z = 0
835 Записывает в W значение 1.0f
838 Объявляет — const bool bSuccessful = FParse::Value(*InSourceString, TEXT("X=") , X) && FParse::Value(*InSourceString, TEXT("Y="), Y) && FParse::Value(*InSourceString, TEXT("Z="), Z);
841 Вызывает FParse::Value(*InSourceString, TEXT("W="), W)
843 Возвращает bSuccessful
```

<a id="sym-1222805"></a>

## UE::Math::TVector4::GetSafeNormal

Source/Runtime/Core/Public/Math/Vector4.h, строка 848 · function

```
TVector4<T> UE::Math::TVector4::GetSafeNormal(T Tolerance) const
```

AST · строки 848–857

```
850 Объявляет — const T SquareSum = X*X + Y*Y + Z*Z;
851 Если (SquareSum > Tolerance)
853   Объявляет — const T Scale = FMath::InvSqrt(SquareSum);
854   Возвращает TVector4(X*Scale, Y*Scale, Z*Scale, 0.0f)
856 Возвращает TVector4(T(0.f))
```

<a id="sym-1222806"></a>

## UE::Math::TVector4::GetUnsafeNormal3

Source/Runtime/Core/Public/Math/Vector4.h, строка 861 · function

```
TVector4<T> UE::Math::TVector4::GetUnsafeNormal3() const
```

AST · строки 861–865

```
863 Объявляет — const T Scale = FMath::InvSqrt(X*X+Y*Y+Z*Z);
864 Возвращает TVector4(X*Scale, Y*Scale, Z*Scale, 0.0f)
```

<a id="sym-1222807"></a>

## UE::Math::TVector4::ComponentMin

Source/Runtime/Core/Public/Math/Vector4.h, строка 868 · function

```
UE_FORCEINLINE_HINT TVector4<T> UE::Math::TVector4::ComponentMin(const TVector4<T> & Other) const
```

Границы Ctags · строки 868–871

```
870 Возвращает TVector4<T>(FMath::Min(X, Other.X), FMath::Min(Y, Other.Y), FMath::Min(Z, Other.Z), FMath::Min(W, Other.W))
```

<a id="sym-1222808"></a>

## UE::Math::TVector4::ComponentMax

Source/Runtime/Core/Public/Math/Vector4.h, строка 874 · function

```
UE_FORCEINLINE_HINT TVector4<T> UE::Math::TVector4::ComponentMax(const TVector4<T> & Other) const
```

Границы Ctags · строки 874–877

```
876 Возвращает TVector4<T>(FMath::Max(X, Other.X), FMath::Max(Y, Other.Y), FMath::Max(Z, Other.Z), FMath::Max(W, Other.W))
```

<a id="sym-1222809"></a>

## UE::Math::TVector4::Size3

Source/Runtime/Core/Public/Math/Vector4.h, строка 880 · function

```
UE_FORCEINLINE_HINT T UE::Math::TVector4::Size3() const
```

Возвращает результат FMath::Sqrt с аргументами X*X + Y*Y + Z*Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 880–883

```
882 Возвращает FMath::Sqrt(X*X + Y*Y + Z*Z)
```

<a id="sym-1222810"></a>

## UE::Math::TVector4::SizeSquared3

Source/Runtime/Core/Public/Math/Vector4.h, строка 887 · function

```
UE_FORCEINLINE_HINT T UE::Math::TVector4::SizeSquared3() const
```

AST · строки 887–890

```
889 Возвращает X*X + Y*Y + Z*Z
```

<a id="sym-1222811"></a>

## UE::Math::TVector4::Size

Source/Runtime/Core/Public/Math/Vector4.h, строка 893 · function

```
UE_FORCEINLINE_HINT T UE::Math::TVector4::Size() const
```

Возвращает результат FMath::Sqrt с аргументами X*X + Y*Y + Z*Z + W*W. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 893–896

```
895 Возвращает FMath::Sqrt(X*X + Y*Y + Z*Z + W*W)
```

<a id="sym-1222812"></a>

## UE::Math::TVector4::SizeSquared

Source/Runtime/Core/Public/Math/Vector4.h, строка 899 · function

```
UE_FORCEINLINE_HINT T UE::Math::TVector4::SizeSquared() const
```

AST · строки 899–902

```
901 Возвращает X*X + Y*Y + Z*Z + W*W
```

<a id="sym-1222813"></a>

## UE::Math::TVector4::IsUnit3

Source/Runtime/Core/Public/Math/Vector4.h, строка 906 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TVector4::IsUnit3(T LengthSquaredTolerance) const
```

AST · строки 906–909

```
908 Возвращает FMath::Abs(1.0f - SizeSquared3()) < LengthSquaredTolerance
```

<a id="sym-1222814"></a>

## UE::Math::TVector4::ContainsNaN

Source/Runtime/Core/Public/Math/Vector4.h, строка 913 · function

```
bool UE::Math::TVector4::ContainsNaN() const
```

AST · строки 913–919

```
915 Возвращает (!FMath::IsFinite(X) || !FMath::IsFinite(Y) || !FMath::IsFinite(Z) || !FMath::IsFinite(W))
```

<a id="sym-1222815"></a>

## UE::Math::TVector4::IsNearlyZero3

Source/Runtime/Core/Public/Math/Vector4.h, строка 923 · function

```
bool UE::Math::TVector4::IsNearlyZero3(T Tolerance) const
```

AST · строки 923–929

```
925 Возвращает FMath::Abs(X)<=Tolerance && FMath::Abs(Y)<=Tolerance && FMath::Abs(Z)<=Tolerance
```

<a id="sym-1222816"></a>

## UE::Math::TVector4::IsNearlyZero

Source/Runtime/Core/Public/Math/Vector4.h, строка 932 · function

```
bool UE::Math::TVector4::IsNearlyZero(T Tolerance) const
```

AST · строки 932–939

```
934 Возвращает FMath::Abs(X)<=Tolerance && FMath::Abs(Y)<=Tolerance && FMath::Abs(Z)<=Tolerance && FMath::Abs(W)<=Tolerance
```

<a id="sym-1222817"></a>

## UE::Math::TVector4::operator *=

Source/Runtime/Core/Public/Math/Vector4.h, строка 942 · function

```
TVector4<T> UE::Math::TVector4::operator *=(const TVector4<T> & V)
```

AST · строки 942–947

```
944 Обновляет X операцией *= с V.X
944 Обновляет Y операцией *= с V.Y
944 Обновляет Z операцией *= с V.Z
944 Обновляет W операцией *= с V.W
945 Вызывает DiagnosticCheckNaN()
946 Возвращает *this
```

<a id="sym-1222818"></a>

## UE::Math::TVector4::operator /=

Source/Runtime/Core/Public/Math/Vector4.h, строка 951 · function

```
TVector4<T> UE::Math::TVector4::operator /=(const TVector4<T> & V)
```

AST · строки 951–956

```
953 Обновляет X операцией /= с V.X
953 Обновляет Y операцией /= с V.Y
953 Обновляет Z операцией /= с V.Z
953 Обновляет W операцией /= с V.W
954 Вызывает DiagnosticCheckNaN()
955 Возвращает *this
```

<a id="sym-1222819"></a>

## UE::Math::TVector4::operator /

Source/Runtime/Core/Public/Math/Vector4.h, строка 960 · function

```
UE_FORCEINLINE_HINT TVector4<T> UE::Math::TVector4::operator /(const TVector4<T> & V) const
```

Возвращает результат TVector4 с аргументами X / V.X, Y / V.Y, Z / V.Z, W / V.W. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 960–963

```
962 Возвращает TVector4(X / V.X, Y / V.Y, Z / V.Z, W / V.W)
```

<a id="sym-1222820"></a>

## UE::Math::TVector4::SerializeFromVector3

Source/Runtime/Core/Public/Math/Vector4.h, строка 967 · function

```
bool UE::Math::TVector4::SerializeFromVector3(FName StructTag,FArchive & Ar)
```

AST · строки 967–989

```
970 Если (StructTag == NAME_Vector3f)
972   Объявляет — FVector3f AsVec;
973   Операция — Ar << AsVec
974   Записывает в X значение (T)AsVec.X
975   Записывает в Y значение (T)AsVec.Y
976   Записывает в Z значение (T)AsVec.Z
977   Возвращает true
979 Иначе
979   Если (StructTag == NAME_Vector || StructTag == NAME_Vector3d)
981     Объявляет — FVector3d AsVec;
982     Операция — Ar << AsVec
983     Записывает в X значение (T)AsVec.X
984     Записывает в Y значение (T)AsVec.Y
985     Записывает в Z значение (T)AsVec.Z
986     Возвращает true
988 Возвращает false
```

<a id="sym-1222821"></a>

## UE_DECLARE_LWC_TYPE

Source/Runtime/Core/Public/Math/Vector4.h, строка 996 · prototype

```
UE_DECLARE_LWC_TYPE(Vector4)
```

[Одноимённые определения макроса](macros.md#macro-1923)

<a id="sym-1222822"></a>

## DECLARE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/Core/Public/Math/Vector4.h, строка 1004 · prototype

```
DECLARE_INTRINSIC_TYPE_LAYOUT(FVector4f)
```

[Одноимённые определения макроса](macros.md#macro-325)

<a id="sym-1222823"></a>

## DECLARE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/Core/Public/Math/Vector4.h, строка 1005 · prototype

```
DECLARE_INTRINSIC_TYPE_LAYOUT(FVector4d)
```

[Одноимённые определения макроса](macros.md#macro-325)

<a id="sym-1222824"></a>

## Dot3

Source/Runtime/Core/Public/Math/Vector4.h, строка 1016 · function

```
UE_FORCEINLINE_HINT T Dot3(const UE::Math::TVector4<T> & V1,const UE::Math::TVector4<T> & V2)
```

AST · строки 1016–1019

```
1018 Возвращает V1.X * V2.X + V1.Y * V2.Y + V1.Z * V2.Z
```

<a id="sym-1222825"></a>

## Dot3

Source/Runtime/Core/Public/Math/Vector4.h, строка 1031 · function

```
UE_FORCEINLINE_HINT T Dot3(const UE::Math::TVector4<T> & V1,const UE::Math::TVector<T> & V2)
```

AST · строки 1031–1034

```
1033 Возвращает V1.X * V2.X + V1.Y * V2.Y + V1.Z * V2.Z
```

<a id="sym-1222826"></a>

## Dot3

Source/Runtime/Core/Public/Math/Vector4.h, строка 1037 · function

```
UE_FORCEINLINE_HINT T Dot3(const UE::Math::TVector<T> & V1,const UE::Math::TVector4<T> & V2)
```

AST · строки 1037–1040

```
1039 Возвращает V1.X * V2.X + V1.Y * V2.Y + V1.Z * V2.Z
```

<a id="sym-1222827"></a>

## Dot4

Source/Runtime/Core/Public/Math/Vector4.h, строка 1050 · function

```
UE_FORCEINLINE_HINT T Dot4(const UE::Math::TVector4<T> & V1,const UE::Math::TVector4<T> & V2)
```

AST · строки 1050–1053

```
1052 Возвращает V1.X * V2.X + V1.Y * V2.Y + V1.Z * V2.Z + V1.W * V2.W
```

<a id="sym-1222828"></a>

## UE::Math::operator *

Source/Runtime/Core/Public/Math/Vector4.h, строка 1067 · function

```
UE_FORCEINLINE_HINT TVector4<T> UE::Math::operator *(T2 Scale,const TVector4<T> & V)
```

AST с фрагментами · строки 1067–1070

```
1069 Возвращает V.operator*(Scale)
```

<a id="sym-1222829"></a>

## UE::Math::TVector4::Reflect3

Source/Runtime/Core/Public/Math/Vector4.h, строка 1074 · function

```
UE_FORCEINLINE_HINT TVector4<T> UE::Math::TVector4::Reflect3(const TVector4<T> & Normal) const
```

Границы Ctags · строки 1074–1077

```
1076 Возвращает T(2.0f) * Dot3(*this, Normal) * Normal - *this
```

<a id="sym-1222830"></a>

## UE::Math::TVector4::FindBestAxisVectors3

Source/Runtime/Core/Public/Math/Vector4.h, строка 1081 · function

```
void UE::Math::TVector4::FindBestAxisVectors3(TVector4<T> & Axis1,TVector4<T> & Axis2) const
```

AST · строки 1081–1093

```
1083 Объявляет — const T NX = FMath::Abs(X);
1084 Объявляет — const T NY = FMath::Abs(Y);
1085 Объявляет — const T NZ = FMath::Abs(Z);
1088 Если (NZ > NX && NZ > NY)
1088   Записывает в Axis1 значение TVector4(1, 0, 0)
1089 Иначе
1089   Записывает в Axis1 значение TVector4(0, 0, 1)
1091 Записывает в Axis1 значение (Axis1 - *this * Dot3(Axis1, *this)).GetSafeNormal()
1092 Записывает в Axis2 значение Axis1 ^ *this
```

<a id="sym-1222831"></a>

## UE::Math::TVector::TVector

Source/Runtime/Core/Public/Math/Vector4.h, строка 1100 · function

```
UE::Math::TVector::TVector(const TVector4<T> & V)
```

AST · строки 1100–1104

```
1101 Инициализирует — : X(V.X), Y(V.Y), Z(V.Z)
1103 Вызывает DiagnosticCheckNaN()
```

<a id="sym-1222832"></a>

## UE::Math::TVector2::TVector2

Source/Runtime/Core/Public/Math/Vector4.h, строка 1111 · function

```
UE::Math::TVector2::TVector2(const TVector4<T> & V)
```

AST · строки 1111–1115

```
1112 Инициализирует — : X(V.X), Y(V.Y)
1114 Вызывает DiagnosticCheckNaN()
```

<a id="sym-1222833"></a>

## PersistentVectorRegister4Double::PersistentVectorRegister4Double

Source/Runtime/Core/Public/Math/VectorRegister.h, строка 71 · prototype

```
UE_FORCEINLINE_HINT PersistentVectorRegister4Double::PersistentVectorRegister4Double()
```

Явное объявление · строки 71–71

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1222834"></a>

## PersistentVectorRegister4Double::PersistentVectorRegister4Double

Source/Runtime/Core/Public/Math/VectorRegister.h, строка 73 · function

```
UE_FORCEINLINE_HINT PersistentVectorRegister4Double::PersistentVectorRegister4Double(const VectorRegister4Double & Register)
```

Передаёт управление VectorStore с аргументами Register, XYZW. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает VectorStore(Register, XYZW)
```

<a id="sym-1222835"></a>

## PersistentVectorRegister4Double::PersistentVectorRegister4Double

Source/Runtime/Core/Public/Math/VectorRegister.h, строка 78 · function

```
UE_FORCEINLINE_HINT PersistentVectorRegister4Double::PersistentVectorRegister4Double(const VectorRegister4Float & Register)
```

AST · строки 78–81

```
80 Вызывает VectorStore(VectorRegister4Double(Register), XYZW)
```

<a id="sym-1222836"></a>

## PersistentVectorRegister4Double::operator =

Source/Runtime/Core/Public/Math/VectorRegister.h, строка 83 · function

```
PersistentVectorRegister4Double & PersistentVectorRegister4Double::operator =(const VectorRegister4Double & Register)
```

Границы Ctags · строки 83–87

```
85 Вызывает VectorStore(Register, XYZW)
86 Возвращает *this
```

<a id="sym-1222837"></a>

## PersistentVectorRegister4Double::operator =

Source/Runtime/Core/Public/Math/VectorRegister.h, строка 89 · function

```
PersistentVectorRegister4Double & PersistentVectorRegister4Double::operator =(const VectorRegister4Float & Register)
```

Границы Ctags · строки 89–93

```
91 Вызывает VectorStore(VectorRegister4Double(Register), XYZW)
92 Возвращает *this
```

<a id="sym-1222838"></a>

## PersistentVectorRegister4Double::operator VectorRegister4Double

Source/Runtime/Core/Public/Math/VectorRegister.h, строка 95 · function

```
UE_FORCEINLINE_HINT PersistentVectorRegister4Double::operator VectorRegister4Double() const
```

Возвращает результат VectorLoad с аргументами XYZW. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 95–98

```
97 Возвращает VectorLoad(XYZW)
```

<a id="sym-1222839"></a>

## FScopedFTZFloatMode::FScopedFTZFloatMode

Source/Runtime/Core/Public/Math/VectorRegister.h, строка 144 · function

```
FScopedFTZFloatMode::FScopedFTZFloatMode()
```

AST · строки 144–148

```
146 Записывает в ControlRegisterState значение VectorGetControlRegister()
147 Вызывает VectorSetControlRegister(ControlRegisterState | VECTOR_DENORMALS_FLUSH_TO_ZERO)
```

<a id="sym-1222840"></a>

## FScopedFTZFloatMode::~FScopedFTZFloatMode

Source/Runtime/Core/Public/Math/VectorRegister.h, строка 150 · function

```
FScopedFTZFloatMode::~FScopedFTZFloatMode()
```

Передаёт управление VectorSetControlRegister с аргументами ControlRegisterState. Сам вызов записан как отдельная инструкция.

AST · строки 150–153

```
152 Вызывает VectorSetControlRegister(ControlRegisterState)
```

<a id="sym-1222841"></a>

## MemPro::Initialise

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 183 · prototype

```
void MemPro::Initialise(bool wait_for_connect=false)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197707)

Комментарий исходника

```
------------------------------------------------------------------------
You don't need to call this directly, it is automatically called on the first allocation.
Only call this function if you want to be able to connect to your app before it has allocated any memory.
If wait_for_connect is true this function will block until the external MemPro app has connected,
this is useful to make sure that every single allocation is being tracked.
```

<a id="sym-1222842"></a>

## MemPro::Disconnect

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 185 · prototype

```
void MemPro::Disconnect()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197708)

<a id="sym-1222843"></a>

## MemPro::Shutdown

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 187 · prototype

```
void MemPro::Shutdown()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197709)

<a id="sym-1222844"></a>

## MemPro::TrackAlloc

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 189 · prototype

```
void MemPro::TrackAlloc(void * p,size_t size,bool wait_for_connect=false)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197710)

<a id="sym-1222845"></a>

## MemPro::TrackFree

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 191 · prototype

```
void MemPro::TrackFree(void * p,bool wait_for_connect=false)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197711)

<a id="sym-1222846"></a>

## MemPro::IsPaused

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 193 · prototype

```
bool MemPro::IsPaused()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197713)

<a id="sym-1222847"></a>

## MemPro::SetPaused

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 195 · prototype

```
void MemPro::SetPaused(bool paused)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197712)

<a id="sym-1222848"></a>

## MemPro::TakeSnapshot

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 197 · prototype

```
void MemPro::TakeSnapshot(bool send_memory=false)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197714)

<a id="sym-1222849"></a>

## MemPro::FlushDumpFile

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 199 · prototype

```
void MemPro::FlushDumpFile()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197715)

<a id="sym-1222850"></a>

## MemPro::IncRef

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 202 · prototype

```
void MemPro::IncRef()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197705)

Комментарий исходника

```
ignore these, for internal use only
```

<a id="sym-1222851"></a>

## MemPro::DecRef

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 203 · prototype

```
void MemPro::DecRef()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197706)

<a id="sym-1222852"></a>

## __anon369b5e830111::MemProGLobalScope::MemProGLobalScope

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 216 · function

```
__anon369b5e830111::MemProGLobalScope::MemProGLobalScope()
```

Передаёт управление MemPro::IncRef без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 216–216

```
216 Вызывает MemPro::IncRef()
```

<a id="sym-1222853"></a>

## __anon369b5e830111::MemProGLobalScope::~MemProGLobalScope

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 217 · function

```
__anon369b5e830111::MemProGLobalScope::~MemProGLobalScope()
```

Передаёт управление MemPro::DecRef без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 217–217

```
217 Вызывает MemPro::DecRef()
```

<a id="sym-1222854"></a>

## operator new

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 369 · function

```
void * operator new(std::size_t size)
```

AST · строки 369–374

```
371 Объявляет — void* p = malloc(size);
372 Вызывает MEMPRO_TRACK_ALLOC(p, size)
373 Возвращает p
```

<a id="sym-1222855"></a>

## operator new

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 376 · function

```
void * operator new(std::size_t size,const std::nothrow_t &)
```

AST · строки 376–381

```
378 Объявляет — void* p = malloc(size);
379 Вызывает MEMPRO_TRACK_ALLOC(p, size)
380 Возвращает p
```

<a id="sym-1222856"></a>

## operator delete

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 383 · function

```
void operator delete(void * p)
```

AST · строки 383–387

```
385 Вызывает MEMPRO_TRACK_FREE(p)
386 Вызывает free(p)
```

<a id="sym-1222857"></a>

## operator delete

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 389 · function

```
void operator delete(void * p,const std::nothrow_t &)
```

AST · строки 389–393

```
391 Вызывает MEMPRO_TRACK_FREE(p)
392 Вызывает free(p)
```

<a id="sym-1222858"></a>

## operator new[]

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 395 · function

```
void * operator new[](std::size_t size)
```

AST · строки 395–400

```
397 Объявляет — void* p = malloc(size);
398 Вызывает MEMPRO_TRACK_ALLOC(p, size)
399 Возвращает p
```

<a id="sym-1222859"></a>

## operator new[]

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 402 · function

```
void * operator new[](std::size_t size,const std::nothrow_t &)
```

AST · строки 402–407

```
404 Объявляет — void* p = malloc(size);
405 Вызывает MEMPRO_TRACK_ALLOC(p, size)
406 Возвращает p
```

<a id="sym-1222860"></a>

## operator delete[]

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 409 · function

```
void operator delete[](void * p)
```

AST · строки 409–413

```
411 Вызывает MEMPRO_TRACK_FREE(p)
412 Вызывает free(p)
```

<a id="sym-1222861"></a>

## operator delete[]

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 415 · function

```
void operator delete[](void * p,const std::nothrow_t &)
```

AST · строки 415–419

```
417 Вызывает MEMPRO_TRACK_FREE(p)
418 Вызывает free(p)
```

<a id="sym-1222862"></a>

## MemPro::Platform::CreateLock

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 434 · prototype

```
void MemPro::Platform::CreateLock(void * p_os_lock_mem,int os_lock_mem_size)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197820) · [вариант 2](symbols-1198.md#sym-1197872) · [вариант 3](symbols-1198.md#sym-1197923)

<a id="sym-1222863"></a>

## MemPro::Platform::DestroyLock

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 436 · prototype

```
void MemPro::Platform::DestroyLock(void * p_os_lock_mem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197821) · [вариант 2](symbols-1198.md#sym-1197873) · [вариант 3](symbols-1198.md#sym-1197924)

<a id="sym-1222864"></a>

## MemPro::Platform::TakeLock

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 438 · prototype

```
void MemPro::Platform::TakeLock(void * p_os_lock_mem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197822) · [вариант 2](symbols-1198.md#sym-1197874) · [вариант 3](symbols-1198.md#sym-1197925)

<a id="sym-1222865"></a>

## MemPro::Platform::ReleaseLock

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 440 · prototype

```
void MemPro::Platform::ReleaseLock(void * p_os_lock_mem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197823) · [вариант 2](symbols-1198.md#sym-1197875) · [вариант 3](symbols-1198.md#sym-1197926)

<a id="sym-1222866"></a>

## MemPro::Platform::UninitialiseSockets

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 445 · prototype

```
void MemPro::Platform::UninitialiseSockets()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197824) · [вариант 2](symbols-1198.md#sym-1197876) · [вариант 3](symbols-1198.md#sym-1197927)

<a id="sym-1222867"></a>

## MemPro::Platform::CreateSocket

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 447 · prototype

```
void MemPro::Platform::CreateSocket(void * p_os_socket_mem,int os_socket_mem_size)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197825) · [вариант 2](symbols-1198.md#sym-1197877) · [вариант 3](symbols-1198.md#sym-1197928)

<a id="sym-1222868"></a>

## MemPro::Platform::IsValidSocket

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 449 · prototype

```
bool MemPro::Platform::IsValidSocket(const void * p_os_socket_mem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197826) · [вариант 2](symbols-1198.md#sym-1197878) · [вариант 3](symbols-1198.md#sym-1197929)

<a id="sym-1222869"></a>

## MemPro::Platform::Disconnect

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 451 · prototype

```
void MemPro::Platform::Disconnect(void * p_os_socket_mem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197827) · [вариант 2](symbols-1198.md#sym-1197879) · [вариант 3](symbols-1198.md#sym-1197930)

<a id="sym-1222870"></a>

## MemPro::Platform::StartListening

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 453 · prototype

```
bool MemPro::Platform::StartListening(void * p_os_socket_mem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197828) · [вариант 2](symbols-1198.md#sym-1197880) · [вариант 3](symbols-1198.md#sym-1197931)

<a id="sym-1222871"></a>

## MemPro::Platform::BindSocket

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 455 · prototype

```
bool MemPro::Platform::BindSocket(void * p_os_socket_mem,const char * p_port)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197829) · [вариант 2](symbols-1198.md#sym-1197881) · [вариант 3](symbols-1198.md#sym-1197932)

<a id="sym-1222872"></a>

## MemPro::Platform::AcceptSocket

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 457 · prototype

```
bool MemPro::Platform::AcceptSocket(void * p_os_socket_mem,void * p_client_os_socket_mem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197830) · [вариант 2](symbols-1198.md#sym-1197882) · [вариант 3](symbols-1198.md#sym-1197933)

<a id="sym-1222873"></a>

## MemPro::Platform::SocketSend

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 459 · prototype

```
bool MemPro::Platform::SocketSend(void * p_os_socket_mem,void * p_buffer,int size)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197831) · [вариант 2](symbols-1198.md#sym-1197883) · [вариант 3](symbols-1198.md#sym-1197934)

<a id="sym-1222874"></a>

## MemPro::Platform::SocketReceive

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 461 · prototype

```
int MemPro::Platform::SocketReceive(void * p_os_socket_mem,void * p_buffer,int size)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197832) · [вариант 2](symbols-1198.md#sym-1197884) · [вариант 3](symbols-1198.md#sym-1197935)

<a id="sym-1222875"></a>

## MemPro::Platform::MemProCreateEvent

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 465 · prototype

```
void MemPro::Platform::MemProCreateEvent(void * p_os_event_mem,int os_event_mem_size,bool initial_state,bool auto_reset)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197833) · [вариант 2](symbols-1198.md#sym-1197885) · [вариант 3](symbols-1198.md#sym-1197936)

<a id="sym-1222876"></a>

## MemPro::Platform::DestroyEvent

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 471 · prototype

```
void MemPro::Platform::DestroyEvent(void * p_os_event_mem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197834) · [вариант 2](symbols-1198.md#sym-1197886) · [вариант 3](symbols-1198.md#sym-1197937)

<a id="sym-1222877"></a>

## MemPro::Platform::SetEvent

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 473 · prototype

```
void MemPro::Platform::SetEvent(void * p_os_event_mem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197835) · [вариант 2](symbols-1198.md#sym-1197887) · [вариант 3](symbols-1198.md#sym-1197938)

<a id="sym-1222878"></a>

## MemPro::Platform::ResetEvent

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 475 · prototype

```
void MemPro::Platform::ResetEvent(void * p_os_event_mem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197836) · [вариант 2](symbols-1198.md#sym-1197888) · [вариант 3](symbols-1198.md#sym-1197939)

<a id="sym-1222879"></a>

## MemPro::Platform::WaitEvent

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 477 · prototype

```
int MemPro::Platform::WaitEvent(void * p_os_event_mem,int timeout)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197837) · [вариант 2](symbols-1198.md#sym-1197889) · [вариант 3](symbols-1198.md#sym-1197940)

<a id="sym-1222880"></a>

## MemPro::Platform::CreateThread

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 481 · prototype

```
void MemPro::Platform::CreateThread(void * p_os_thread_mem,int os_thread_mem_size)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197838) · [вариант 2](symbols-1198.md#sym-1197890) · [вариант 3](symbols-1198.md#sym-1197941)

<a id="sym-1222881"></a>

## MemPro::Platform::DestroyThread

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 483 · prototype

```
void MemPro::Platform::DestroyThread(void * p_os_thread_mem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197839) · [вариант 2](symbols-1198.md#sym-1197891) · [вариант 3](symbols-1198.md#sym-1197942)

<a id="sym-1222882"></a>

## MemPro::Platform::StartThread

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 485 · prototype

```
int MemPro::Platform::StartThread(void * p_os_thread_mem,ThreadMain p_thread_main,void * p_param)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197840) · [вариант 2](symbols-1198.md#sym-1197892) · [вариант 3](symbols-1198.md#sym-1197943)

<a id="sym-1222883"></a>

## MemPro::Platform::IsThreadAlive

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 487 · prototype

```
bool MemPro::Platform::IsThreadAlive(const void * p_os_thread_mem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197841) · [вариант 2](symbols-1198.md#sym-1197893) · [вариант 3](symbols-1198.md#sym-1197944)

<a id="sym-1222884"></a>

## MemPro::Platform::MemProInterlockedCompareExchange

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 491 · prototype

```
int64 MemPro::Platform::MemProInterlockedCompareExchange(int64 volatile * dest,int64 exchange,int64 comperand)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197842) · [вариант 2](symbols-1198.md#sym-1197894) · [вариант 3](symbols-1198.md#sym-1197945)

<a id="sym-1222885"></a>

## MemPro::Platform::MemProInterlockedExchangeAdd

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 493 · prototype

```
int64 MemPro::Platform::MemProInterlockedExchangeAdd(int64 volatile * Addend,int64 Value)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197843) · [вариант 2](symbols-1198.md#sym-1197895) · [вариант 3](symbols-1198.md#sym-1197946)

<a id="sym-1222886"></a>

## MemPro::Platform::SwapEndian

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 495 · prototype

```
void MemPro::Platform::SwapEndian(unsigned int & value)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197844) · [вариант 2](symbols-1198.md#sym-1197896) · [вариант 3](symbols-1198.md#sym-1197947)

<a id="sym-1222887"></a>

## MemPro::Platform::SwapEndian

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 497 · prototype

```
void MemPro::Platform::SwapEndian(uint64 & value)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197845) · [вариант 2](symbols-1198.md#sym-1197897) · [вариант 3](symbols-1198.md#sym-1197948)

<a id="sym-1222888"></a>

## MemPro::Platform::DebugBreak

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 499 · prototype

```
void MemPro::Platform::DebugBreak()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197846) · [вариант 2](symbols-1198.md#sym-1197898) · [вариант 3](symbols-1198.md#sym-1197949)

<a id="sym-1222889"></a>

## MemPro::Platform::Alloc

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 501 · prototype

```
void * MemPro::Platform::Alloc(int size)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197847) · [вариант 2](symbols-1198.md#sym-1197899) · [вариант 3](symbols-1198.md#sym-1197950)

<a id="sym-1222890"></a>

## MemPro::Platform::Free

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 503 · prototype

```
void MemPro::Platform::Free(void * p,int size)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197848) · [вариант 2](symbols-1198.md#sym-1197900) · [вариант 3](symbols-1198.md#sym-1197951)

<a id="sym-1222891"></a>

## MemPro::Platform::GetHiResTimer

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 505 · prototype

```
int64 MemPro::Platform::GetHiResTimer()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197849) · [вариант 2](symbols-1198.md#sym-1197901) · [вариант 3](symbols-1198.md#sym-1197952)

<a id="sym-1222892"></a>

## MemPro::Platform::GetHiResTimerFrequency

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 507 · prototype

```
int64 MemPro::Platform::GetHiResTimerFrequency()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197850) · [вариант 2](symbols-1198.md#sym-1197902) · [вариант 3](symbols-1198.md#sym-1197953)

<a id="sym-1222893"></a>

## MemPro::Platform::SetThreadName

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 509 · prototype

```
void MemPro::Platform::SetThreadName(unsigned int thread_id,const char * p_name)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197851) · [вариант 2](symbols-1198.md#sym-1197903) · [вариант 3](symbols-1198.md#sym-1197954)

<a id="sym-1222894"></a>

## MemPro::Platform::Sleep

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 511 · prototype

```
void MemPro::Platform::Sleep(int ms)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197852) · [вариант 2](symbols-1198.md#sym-1197904) · [вариант 3](symbols-1198.md#sym-1197955)

<a id="sym-1222895"></a>

## MemPro::Platform::GetStackTrace

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 513 · prototype

```
void MemPro::Platform::GetStackTrace(void ** stack,int & stack_size,unsigned int & hash)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197854) · [вариант 2](symbols-1198.md#sym-1197905) · [вариант 3](symbols-1198.md#sym-1197956)

<a id="sym-1222896"></a>

## MemPro::Platform::SendPageState

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 515 · prototype

```
void MemPro::Platform::SendPageState(bool send_memory,SendPageStateFunction send_page_state_function,void * p_context)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197855) · [вариант 2](symbols-1198.md#sym-1197906) · [вариант 3](symbols-1198.md#sym-1197957)

<a id="sym-1222897"></a>

## MemPro::Platform::GetVirtualMemStats

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 520 · prototype

```
void MemPro::Platform::GetVirtualMemStats(size_t & reserved,size_t & committed)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197856) · [вариант 2](symbols-1198.md#sym-1197907) · [вариант 3](symbols-1198.md#sym-1197958)

<a id="sym-1222898"></a>

## MemPro::Platform::GetExtraModuleInfo

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 522 · prototype

```
bool MemPro::Platform::GetExtraModuleInfo(int64 ModuleBase,int & age,void * p_guid,int guid_size,char * p_pdb_filename,int pdb_filename_size)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197857) · [вариант 2](symbols-1198.md#sym-1197908) · [вариант 3](symbols-1198.md#sym-1197959)

<a id="sym-1222899"></a>

## MemPro::Platform::MemProEnumerateLoadedModules

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 530 · prototype

```
void MemPro::Platform::MemProEnumerateLoadedModules(EnumerateLoadedModulesCallbackFunction p_callback_function,void * p_context)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197858) · [вариант 2](symbols-1198.md#sym-1197909) · [вариант 3](symbols-1198.md#sym-1197960)

<a id="sym-1222900"></a>

## MemPro::Platform::DebugWrite

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 534 · prototype

```
void MemPro::Platform::DebugWrite(const char * p_message)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197859) · [вариант 2](symbols-1198.md#sym-1197910) · [вариант 3](symbols-1198.md#sym-1197961)

<a id="sym-1222901"></a>

## MemPro::Platform::MemProMemoryBarrier

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 536 · prototype

```
void MemPro::Platform::MemProMemoryBarrier()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197860) · [вариант 2](symbols-1198.md#sym-1197911) · [вариант 3](symbols-1198.md#sym-1197962)

<a id="sym-1222902"></a>

## MemPro::Platform::GetPlatform

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 538 · prototype

```
EPlatform MemPro::Platform::GetPlatform()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197861) · [вариант 2](symbols-1198.md#sym-1197912) · [вариант 3](symbols-1198.md#sym-1197963)

<a id="sym-1222903"></a>

## MemPro::Platform::GetStackTraceSize

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 540 · prototype

```
int MemPro::Platform::GetStackTraceSize()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197862) · [вариант 2](symbols-1198.md#sym-1197913) · [вариант 3](symbols-1198.md#sym-1197964)

<a id="sym-1222904"></a>

## MemPro::Platform::MemCpy

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 542 · prototype

```
void MemPro::Platform::MemCpy(void * p_dest,int dest_size,const void * p_source,int source_size)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197863) · [вариант 2](symbols-1198.md#sym-1197914) · [вариант 3](symbols-1198.md#sym-1197965)

<a id="sym-1222905"></a>

## MemPro::Platform::SPrintF

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 544 · prototype

```
void MemPro::Platform::SPrintF(char * p_dest,int dest_size,const char * p_format,const char * p_str)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197864) · [вариант 2](symbols-1198.md#sym-1197915) · [вариант 3](symbols-1198.md#sym-1197966)

<a id="sym-1222906"></a>

## MemPro::Platform::MemProCreateFile

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 548 · prototype

```
void MemPro::Platform::MemProCreateFile(void * p_os_file_mem,int os_file_mem_size)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197865) · [вариант 2](symbols-1198.md#sym-1197916) · [вариант 3](symbols-1198.md#sym-1197967)

<a id="sym-1222907"></a>

## MemPro::Platform::DestroyFile

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 550 · prototype

```
void MemPro::Platform::DestroyFile(void * p_os_file_mem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197866) · [вариант 2](symbols-1198.md#sym-1197917) · [вариант 3](symbols-1198.md#sym-1197968)

<a id="sym-1222908"></a>

## MemPro::Platform::OpenFileForWrite

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 552 · prototype

```
bool MemPro::Platform::OpenFileForWrite(void * p_os_file_mem,const char * p_filename)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197867) · [вариант 2](symbols-1198.md#sym-1197918) · [вариант 3](symbols-1198.md#sym-1197969)

<a id="sym-1222909"></a>

## MemPro::Platform::CloseFile

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 554 · prototype

```
void MemPro::Platform::CloseFile(void * p_os_file_mem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197868) · [вариант 2](symbols-1198.md#sym-1197919) · [вариант 3](symbols-1198.md#sym-1197970)

<a id="sym-1222910"></a>

## MemPro::Platform::FlushFile

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 556 · prototype

```
void MemPro::Platform::FlushFile(void * p_os_file_mem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197869) · [вариант 2](symbols-1198.md#sym-1197920) · [вариант 3](symbols-1198.md#sym-1197971)

<a id="sym-1222911"></a>

## MemPro::Platform::WriteFile

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 558 · prototype

```
bool MemPro::Platform::WriteFile(void * p_os_file_mem,const void * p_data,int size)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197870) · [вариант 2](symbols-1198.md#sym-1197921) · [вариант 3](symbols-1198.md#sym-1197972)

<a id="sym-1222912"></a>

## MemPro::Platform::GetDumpFilename

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 561 · prototype

```
void MemPro::Platform::GetDumpFilename(char * p_filename,int max_length)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197871) · [вариант 2](symbols-1198.md#sym-1197922) · [вариант 3](symbols-1198.md#sym-1197973)

<a id="sym-1222913"></a>

## MemPro::GenericPlatform::CreateLock

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 572 · prototype

```
void MemPro::GenericPlatform::CreateLock(void * p_os_lock_mem,int os_lock_mem_size)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197720) · [вариант 2](symbols-1198.md#sym-1197771)

<a id="sym-1222914"></a>

## MemPro::GenericPlatform::DestroyLock

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 574 · prototype

```
void MemPro::GenericPlatform::DestroyLock(void * p_os_lock_mem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197721) · [вариант 2](symbols-1198.md#sym-1197772)

<a id="sym-1222915"></a>

## MemPro::GenericPlatform::TakeLock

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 576 · prototype

```
void MemPro::GenericPlatform::TakeLock(void * p_os_lock_mem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197722) · [вариант 2](symbols-1198.md#sym-1197773)

<a id="sym-1222916"></a>

## MemPro::GenericPlatform::ReleaseLock

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 578 · prototype

```
void MemPro::GenericPlatform::ReleaseLock(void * p_os_lock_mem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197723) · [вариант 2](symbols-1198.md#sym-1197774)

<a id="sym-1222917"></a>

## MemPro::GenericPlatform::InitialiseSockets

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 581 · prototype

```
bool MemPro::GenericPlatform::InitialiseSockets()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197725)

<a id="sym-1222918"></a>

## MemPro::GenericPlatform::UninitialiseSockets

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 583 · prototype

```
void MemPro::GenericPlatform::UninitialiseSockets()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197726) · [вариант 2](symbols-1198.md#sym-1197775)

<a id="sym-1222919"></a>

## MemPro::GenericPlatform::CreateSocket

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 585 · prototype

```
void MemPro::GenericPlatform::CreateSocket(void * p_os_socket_mem,int os_socket_mem_size)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197727) · [вариант 2](symbols-1198.md#sym-1197776)

<a id="sym-1222920"></a>

## MemPro::GenericPlatform::IsValidSocket

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 587 · prototype

```
bool MemPro::GenericPlatform::IsValidSocket(const void * p_os_socket_mem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197728) · [вариант 2](symbols-1198.md#sym-1197777)

<a id="sym-1222921"></a>

## MemPro::GenericPlatform::Disconnect

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 589 · prototype

```
void MemPro::GenericPlatform::Disconnect(void * p_os_socket_mem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197729) · [вариант 2](symbols-1198.md#sym-1197779)

Употребления имени в той же области · [строка 3048](symbols-1198.md#sym-1197731) · [строка 3084](symbols-1198.md#sym-1197733) · [строка 3110](symbols-1198.md#sym-1197734) · [строка 3805](symbols-1198.md#sym-1197781)

<a id="sym-1222922"></a>

## MemPro::GenericPlatform::StartListening

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 591 · prototype

```
bool MemPro::GenericPlatform::StartListening(void * p_os_socket_mem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197730) · [вариант 2](symbols-1198.md#sym-1197780)

<a id="sym-1222923"></a>

## MemPro::GenericPlatform::BindSocket

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 593 · prototype

```
bool MemPro::GenericPlatform::BindSocket(void * p_os_socket_mem,const char * p_port)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197731) · [вариант 2](symbols-1198.md#sym-1197781)

<a id="sym-1222924"></a>

## MemPro::GenericPlatform::AcceptSocket

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 595 · prototype

```
bool MemPro::GenericPlatform::AcceptSocket(void * p_os_socket_mem,void * p_client_os_socket_mem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197732) · [вариант 2](symbols-1198.md#sym-1197782)

<a id="sym-1222925"></a>

## MemPro::GenericPlatform::SocketSend

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 597 · prototype

```
bool MemPro::GenericPlatform::SocketSend(void * p_os_socket_mem,void * p_buffer,int size)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197733) · [вариант 2](symbols-1198.md#sym-1197783)

<a id="sym-1222926"></a>

## MemPro::GenericPlatform::SocketReceive

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 599 · prototype

```
int MemPro::GenericPlatform::SocketReceive(void * p_os_socket_mem,void * p_buffer,int size)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197734) · [вариант 2](symbols-1198.md#sym-1197784)

<a id="sym-1222927"></a>

## MemPro::GenericPlatform::MemProCreateEvent

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 601 · prototype

```
void MemPro::GenericPlatform::MemProCreateEvent(void * p_os_event_mem,int os_event_mem_size,bool initial_state,bool auto_reset)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197735) · [вариант 2](symbols-1198.md#sym-1197786)

<a id="sym-1222928"></a>

## MemPro::GenericPlatform::DestroyEvent

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 607 · prototype

```
void MemPro::GenericPlatform::DestroyEvent(void * p_os_event_mem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197736) · [вариант 2](symbols-1198.md#sym-1197787)

<a id="sym-1222929"></a>

## MemPro::GenericPlatform::SetEvent

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 609 · prototype

```
void MemPro::GenericPlatform::SetEvent(void * p_os_event_mem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197737) · [вариант 2](symbols-1198.md#sym-1197788)

Употребления имени в той же области · [строка 3914](symbols-1198.md#sym-1197786)

<a id="sym-1222930"></a>

## MemPro::GenericPlatform::ResetEvent

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 611 · prototype

```
void MemPro::GenericPlatform::ResetEvent(void * p_os_event_mem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197738) · [вариант 2](symbols-1198.md#sym-1197789)

<a id="sym-1222931"></a>

## MemPro::GenericPlatform::WaitEvent

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 613 · prototype

```
int MemPro::GenericPlatform::WaitEvent(void * p_os_event_mem,int timeout)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197739) · [вариант 2](symbols-1198.md#sym-1197790)

<a id="sym-1222932"></a>

## MemPro::GenericPlatform::CreateThread

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 615 · prototype

```
void MemPro::GenericPlatform::CreateThread(void * p_os_thread_mem,int os_thread_mem_size)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197740) · [вариант 2](symbols-1198.md#sym-1197791)

<a id="sym-1222933"></a>

## MemPro::GenericPlatform::DestroyThread

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 617 · prototype

```
void MemPro::GenericPlatform::DestroyThread(void * p_os_thread_mem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197741) · [вариант 2](symbols-1198.md#sym-1197792)

<a id="sym-1222934"></a>

## MemPro::GenericPlatform::StartThread

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 619 · prototype

```
int MemPro::GenericPlatform::StartThread(void * p_os_thread_mem,ThreadMain p_thread_main,void * p_param)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197743) · [вариант 2](symbols-1198.md#sym-1197794)

<a id="sym-1222935"></a>

## MemPro::GenericPlatform::IsThreadAlive

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 621 · prototype

```
bool MemPro::GenericPlatform::IsThreadAlive(const void * p_os_thread_mem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197744) · [вариант 2](symbols-1198.md#sym-1197795)

<a id="sym-1222936"></a>

## MemPro::GenericPlatform::MemProInterlockedCompareExchange

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 623 · prototype

```
int64 MemPro::GenericPlatform::MemProInterlockedCompareExchange(int64 volatile * dest,int64 exchange,int64 comperand)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197747) · [вариант 2](symbols-1198.md#sym-1197796)

<a id="sym-1222937"></a>

## MemPro::GenericPlatform::MemProInterlockedExchangeAdd

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 625 · prototype

```
int64 MemPro::GenericPlatform::MemProInterlockedExchangeAdd(int64 volatile * Addend,int64 Value)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197748) · [вариант 2](symbols-1198.md#sym-1197797)

<a id="sym-1222938"></a>

## MemPro::GenericPlatform::SwapEndian

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 627 · prototype

```
void MemPro::GenericPlatform::SwapEndian(unsigned int & value)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197749) · [вариант 2](symbols-1198.md#sym-1197798)

<a id="sym-1222939"></a>

## MemPro::GenericPlatform::SwapEndian

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 629 · prototype

```
void MemPro::GenericPlatform::SwapEndian(uint64 & value)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197750) · [вариант 2](symbols-1198.md#sym-1197799)

<a id="sym-1222940"></a>

## MemPro::GenericPlatform::DebugBreak

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 631 · prototype

```
void MemPro::GenericPlatform::DebugBreak()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197751) · [вариант 2](symbols-1198.md#sym-1197800)

<a id="sym-1222941"></a>

## MemPro::GenericPlatform::Alloc

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 633 · prototype

```
void * MemPro::GenericPlatform::Alloc(int size)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197752) · [вариант 2](symbols-1198.md#sym-1197801)

<a id="sym-1222942"></a>

## MemPro::GenericPlatform::Free

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 635 · prototype

```
void MemPro::GenericPlatform::Free(void * p,int size)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197753) · [вариант 2](symbols-1198.md#sym-1197802)

<a id="sym-1222943"></a>

## MemPro::GenericPlatform::SetThreadName

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 637 · prototype

```
void MemPro::GenericPlatform::SetThreadName(unsigned int thread_id,const char * p_name)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197754) · [вариант 2](symbols-1198.md#sym-1197803)

<a id="sym-1222944"></a>

## MemPro::GenericPlatform::Sleep

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 639 · prototype

```
void MemPro::GenericPlatform::Sleep(int ms)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197755) · [вариант 2](symbols-1198.md#sym-1197804)

Употребления имени в той же области · [строка 3342](symbols-1198.md#sym-1197754)

<a id="sym-1222945"></a>

## MemPro::GenericPlatform::SendPageState

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 641 · prototype

```
void MemPro::GenericPlatform::SendPageState(bool send_memory,SendPageStateFunction send_page_state_function,void * p_context)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197805)

<a id="sym-1222946"></a>

## MemPro::GenericPlatform::GetVirtualMemStats

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 646 · prototype

```
void MemPro::GenericPlatform::GetVirtualMemStats(size_t & reserved,size_t & committed)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197756) · [вариант 2](symbols-1198.md#sym-1197806)

<a id="sym-1222947"></a>

## MemPro::GenericPlatform::GetExtraModuleInfo

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 648 · prototype

```
bool MemPro::GenericPlatform::GetExtraModuleInfo(int64 ModuleBase,int & age,void * p_guid,int guid_size,char * p_pdb_filename,int pdb_filename_size)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197757)

<a id="sym-1222948"></a>

## MemPro::GenericPlatform::MemProEnumerateLoadedModules

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 656 · prototype

```
void MemPro::GenericPlatform::MemProEnumerateLoadedModules(EnumerateLoadedModulesCallbackFunction p_callback_function,void * p_context)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197759) · [вариант 2](symbols-1198.md#sym-1197809)

<a id="sym-1222949"></a>

## MemPro::GenericPlatform::DebugWrite

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 658 · prototype

```
void MemPro::GenericPlatform::DebugWrite(const char * p_message)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197760) · [вариант 2](symbols-1198.md#sym-1197810)

<a id="sym-1222950"></a>

## MemPro::GenericPlatform::MemCpy

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 660 · prototype

```
void MemPro::GenericPlatform::MemCpy(void * p_dest,int dest_size,const void * p_source,int source_size)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197761) · [вариант 2](symbols-1198.md#sym-1197811)

<a id="sym-1222951"></a>

## MemPro::GenericPlatform::SPrintF

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 662 · prototype

```
void MemPro::GenericPlatform::SPrintF(char * p_dest,int dest_size,const char * p_format,const char * p_str)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197762)

<a id="sym-1222952"></a>

## MemPro::GenericPlatform::MemProCreateFile

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 664 · prototype

```
void MemPro::GenericPlatform::MemProCreateFile(void * p_os_file_mem,int os_file_mem_size)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197763) · [вариант 2](symbols-1198.md#sym-1197813)

<a id="sym-1222953"></a>

## MemPro::GenericPlatform::DestroyFile

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 666 · prototype

```
void MemPro::GenericPlatform::DestroyFile(void * p_os_file_mem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197764) · [вариант 2](symbols-1198.md#sym-1197814)

<a id="sym-1222954"></a>

## MemPro::GenericPlatform::OpenFileForWrite

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 668 · prototype

```
bool MemPro::GenericPlatform::OpenFileForWrite(void * p_os_file_mem,const char * p_filename)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197765) · [вариант 2](symbols-1198.md#sym-1197815)

<a id="sym-1222955"></a>

## MemPro::GenericPlatform::CloseFile

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 670 · prototype

```
void MemPro::GenericPlatform::CloseFile(void * p_os_file_mem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197766) · [вариант 2](symbols-1198.md#sym-1197816)

<a id="sym-1222956"></a>

## MemPro::GenericPlatform::FlushFile

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 672 · prototype

```
void MemPro::GenericPlatform::FlushFile(void * p_os_file_mem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197767) · [вариант 2](symbols-1198.md#sym-1197817)

<a id="sym-1222957"></a>

## MemPro::GenericPlatform::WriteFile

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 674 · prototype

```
bool MemPro::GenericPlatform::WriteFile(void * p_os_file_mem,const void * p_data,int size)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197768) · [вариант 2](symbols-1198.md#sym-1197818)

<a id="sym-1222958"></a>

## MemPro::GenericPlatform::GetDumpFilename

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 677 · prototype

```
void MemPro::GenericPlatform::GetDumpFilename(char * p_filename,int max_length)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197769) · [вариант 2](symbols-1198.md#sym-1197819)

<a id="sym-1222959"></a>

## operator new

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 691 · function

```
void * operator new(size_t size)
```

AST · строки 691–696

```
693 Объявляет — void* p = malloc(size);
694 Вызывает MEMPRO_TRACK_ALLOC(p, size)
695 Возвращает p
```

<a id="sym-1222960"></a>

## operator delete

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 698 · function

```
void operator delete(void * p)
```

AST · строки 698–702

```
700 Вызывает MEMPRO_TRACK_FREE(p)
701 Вызывает free(p)
```

<a id="sym-1222961"></a>

## operator new[]

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 704 · function

```
void * operator new[](size_t size)
```

AST · строки 704–709

```
706 Объявляет — void* p = malloc(size);
707 Вызывает MEMPRO_TRACK_ALLOC(p, size)
708 Возвращает p
```

<a id="sym-1222962"></a>

## operator delete[]

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 711 · function

```
void operator delete[](void * p)
```

AST · строки 711–715

```
713 Вызывает MEMPRO_TRACK_FREE(p)
714 Вызывает free(p)
```

<a id="sym-1222963"></a>

## malloc

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 727 · function

```
void * malloc(size_t size)
```

AST · строки 727–732

```
729 Объявляет — void* p = HeapAlloc(GetProcessHeap(), 0, size);
730 Вызывает MEMPRO_TRACK_ALLOC(p, size)
731 Возвращает p
```

<a id="sym-1222964"></a>

## realloc

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 734 · function

```
void * realloc(void * p,size_t new_size)
```

AST · строки 734–740

```
736 Вызывает MEMPRO_TRACK_FREE(p)
737 Объявляет — void* p_new = HeapReAlloc(GetProcessHeap(), 0, p, new_size);
738 Вызывает MEMPRO_TRACK_ALLOC(p_new, new_size)
739 Возвращает p_new
```

<a id="sym-1222965"></a>

## free

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 742 · function

```
void free(void * p)
```

AST · строки 742–746

```
744 Вызывает HeapFree(GetProcessHeap(), 0, p)
745 Вызывает MEMPRO_TRACK_FREE(p)
```

<a id="sym-1222966"></a>

## malloc

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 748 · function

```
void * malloc(int size)
```

AST · строки 748–757

```
750 Объявляет — void* (*ptr)(int);
751 Объявляет — void* handle = (void*)-1;
752 Записывает в ptr значение (void*)dlsym(handle, "malloc")
753 Если (!ptr)
753   Вызывает abort()
754 Объявляет — void *p = (*ptr)(size);
755 Вызывает MEMPRO_TRACK_ALLOC(p, size)
756 Возвращает p
```

<a id="sym-1222967"></a>

## realloc

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 759 · function

```
void * realloc(void * p,int size)
```

AST · строки 759–769

```
761 Вызывает MEMPRO_TRACK_FREE(p)
762 Объявляет — void * (*ptr)(void *, int);
763 Объявляет — void * handle = (void*) -1;
764 Записывает в ptr значение (void*)dlsym(handle, "realloc")
765 Если (!ptr)
765   Вызывает abort()
766 Объявляет — void* p_new = (*ptr)(p, size);
767 Вызывает MEMPRO_TRACK_ALLOC(p_new, size)
768 Возвращает p_new
```

<a id="sym-1222968"></a>

## free

Source/Runtime/Core/Public/MemPro/MemPro.h, строка 771 · function

```
void free(void * p)
```

AST · строки 771–779

```
773 Вызывает MEMPRO_TRACK_FREE(p)
774 Объявляет — void* (*ptr)(void*);
775 Объявляет — void* handle = (void*)-1;
776 Записывает в ptr значение (void*)dlsym(handle, "free")
777 Если (!ptr == NULL)
777   Вызывает abort()
778 Вызывает (*ptr)(alloc)
```

<a id="sym-1222969"></a>

## FMemProProfiler::Init

Source/Runtime/Core/Public/MemPro/MemProProfiler.h, строка 25 · prototype

```
void FMemProProfiler::Init(const TCHAR * CmdLine)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197989)

<a id="sym-1222970"></a>

## FMemProProfiler::IsUsingPort

Source/Runtime/Core/Public/MemPro/MemProProfiler.h, строка 27 · prototype

```
bool FMemProProfiler::IsUsingPort(uint32 Port)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197988)

<a id="sym-1222971"></a>

## FMemProProfiler::IsStarted

Source/Runtime/Core/Public/MemPro/MemProProfiler.h, строка 29 · function

```
bool FMemProProfiler::IsStarted()
```

AST · строки 29–33

```
31 Объявляет — extern int32 GMemProEnabled;
32 Возвращает (GMemProEnabled != 0) && !IsEngineExitRequested()
```

<a id="sym-1222972"></a>

## FMemProProfiler::IsTrackingTag

Source/Runtime/Core/Public/MemPro/MemProProfiler.h, строка 36 · function

```
bool FMemProProfiler::IsTrackingTag(ELLMTag Tag)
```

AST · строки 36–40

```
38 Объявляет — extern TStaticArray<bool,LLM_TAG_COUNT> MemProLLMTagsEnabled;
39 Возвращает IsStarted() && MemProLLMTagsEnabled[(int32)Tag]
```

<a id="sym-1222973"></a>

## FMemProProfiler::TrackTag

Source/Runtime/Core/Public/MemPro/MemProProfiler.h, строка 42 · prototype

```
void FMemProProfiler::TrackTag(ELLMTag Tag)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197984)

<a id="sym-1222974"></a>

## FMemProProfiler::TrackTagsByName

Source/Runtime/Core/Public/MemPro/MemProProfiler.h, строка 43 · prototype

```
void FMemProProfiler::TrackTagsByName(const TCHAR * TagNamesStr)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197986)

<a id="sym-1222975"></a>

## FCompositeBuffer::FCompositeBuffer

Source/Runtime/Core/Public/Memory/CompositeBuffer.h, строка 42 · function

```
FCompositeBuffer::FCompositeBuffer(BufferTypes &&...Buffers)
```

AST · строки 42–50

```
44 Если (sizeof...(Buffers) > 0)
46   Вызывает Segments.Reserve((GetBufferCount(Forward<BufferTypes>(Buffers)) + ...))
47   Операция — (AppendBuffers(Forward<BufferTypes>(Buffers)), ...)
48   Вызывает Segments.RemoveAll(&FSharedBuffer::IsNull)
```

<a id="sym-1222976"></a>

## FCompositeBuffer::~FCompositeBuffer

Source/Runtime/Core/Public/Memory/CompositeBuffer.h, строка 53 · prototype

```
FCompositeBuffer::~FCompositeBuffer()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197991)

Комментарий исходника

```
Destructor.
```

<a id="sym-1222977"></a>

## FCompositeBuffer::Reset

Source/Runtime/Core/Public/Memory/CompositeBuffer.h, строка 56 · prototype

```
void FCompositeBuffer::Reset()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197992)

Комментарий исходника

```
Reset this to null.
```

<a id="sym-1222978"></a>

## FCompositeBuffer::GetSize

Source/Runtime/Core/Public/Memory/CompositeBuffer.h, строка 59 · prototype

```
uint64 FCompositeBuffer::GetSize() const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197993)

Комментарий исходника

```
Returns the total size of the composite buffer in bytes.
```

<a id="sym-1222979"></a>

## FCompositeBuffer::GetSegments

Source/Runtime/Core/Public/Memory/CompositeBuffer.h, строка 62 · function

```
TConstArrayView<FSharedBuffer> FCompositeBuffer::GetSegments() const
```

AST · строки 62–62

```
62 Возвращает Segments
```

<a id="sym-1222980"></a>

## FCompositeBuffer::operator bool

Source/Runtime/Core/Public/Memory/CompositeBuffer.h, строка 65 · function

```
FCompositeBuffer::operator bool() const
```

Границы Ctags · строки 65–65

```
65 Возвращает !IsNull()
```

<a id="sym-1222981"></a>

## FCompositeBuffer::IsNull

Source/Runtime/Core/Public/Memory/CompositeBuffer.h, строка 68 · function

```
bool FCompositeBuffer::IsNull() const
```

Возвращает результат Segments.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–68

```
68 Возвращает Segments.IsEmpty()
```

<a id="sym-1222982"></a>

## FCompositeBuffer::IsOwned

Source/Runtime/Core/Public/Memory/CompositeBuffer.h, строка 71 · prototype

```
bool FCompositeBuffer::IsOwned() const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197994)

Комментарий исходника

```
Returns true if every segment in the composite buffer is owned.
```

<a id="sym-1222983"></a>

## FCompositeBuffer::MakeOwned

Source/Runtime/Core/Public/Memory/CompositeBuffer.h, строка 74 · prototype

```
FCompositeBuffer FCompositeBuffer::MakeOwned() const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197995)

Комментарий исходника

```
Returns a copy of the buffer where every segment is owned.
```

<a id="sym-1222984"></a>

## FCompositeBuffer::MakeOwned

Source/Runtime/Core/Public/Memory/CompositeBuffer.h, строка 75 · prototype

```
FCompositeBuffer FCompositeBuffer::MakeOwned()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197996)

Комментарий исходника

```
Returns a copy of the buffer where every segment is owned.
```

<a id="sym-1222985"></a>

## FCompositeBuffer::ToShared

Source/Runtime/Core/Public/Memory/CompositeBuffer.h, строка 78 · prototype

```
FSharedBuffer FCompositeBuffer::ToShared() const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197997)

Комментарий исходника

```
Returns the concatenation of the segments into a contiguous buffer.
```

<a id="sym-1222986"></a>

## FCompositeBuffer::ToShared

Source/Runtime/Core/Public/Memory/CompositeBuffer.h, строка 79 · prototype

```
FSharedBuffer FCompositeBuffer::ToShared()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197998)

Комментарий исходника

```
Returns the concatenation of the segments into a contiguous buffer.
```

<a id="sym-1222987"></a>

## FCompositeBuffer::Mid

Source/Runtime/Core/Public/Memory/CompositeBuffer.h, строка 82 · prototype

```
FCompositeBuffer FCompositeBuffer::Mid(uint64 Offset,uint64 Size=MAX_uint64) const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197999)

Комментарий исходника

```
Returns the middle part of the buffer by taking the size starting at the offset.
```

<a id="sym-1222988"></a>

## FCompositeBuffer::ViewOrCopyRange

Source/Runtime/Core/Public/Memory/CompositeBuffer.h, строка 94 · prototype

```
FMemoryView FCompositeBuffer::ViewOrCopyRange(uint64 Offset,uint64 Size,FUniqueBuffer & CopyBuffer) const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198001)

Комментарий исходника

```
Returns a view of the range if contained by one segment, otherwise a view of a copy of the range.

@note CopyBuffer is reused if large enough, and otherwise allocated when needed.

@param Offset       The byte offset in this buffer that the range starts at.
@param Size         The number of bytes in the range to view or copy.
@param CopyBuffer   The buffer to write the copy into if a copy is required.
@param Allocator    The optional allocator to use when the copy buffer is required.
```

<a id="sym-1222989"></a>

## FCompositeBuffer::ViewOrCopyRange

Source/Runtime/Core/Public/Memory/CompositeBuffer.h, строка 98 · prototype

```
FMemoryView FCompositeBuffer::ViewOrCopyRange(uint64 Offset,uint64 Size,FUniqueBuffer & CopyBuffer,TFunctionRef<FUniqueBuffer (uint64 Size)> Allocator) const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198002)

<a id="sym-1222990"></a>

## FCompositeBuffer::CopyTo

Source/Runtime/Core/Public/Memory/CompositeBuffer.h, строка 110 · prototype

```
void FCompositeBuffer::CopyTo(FMutableMemoryView Target,uint64 Offset=0) const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198004)

Комментарий исходника

```
Copies a range of the buffer to a contiguous region of memory.

@param Target   The view to copy to. Must be no larger than the data available at the offset.
@param Offset   The byte offset in this buffer to start copying from.
```

<a id="sym-1222991"></a>

## FCompositeBuffer::IterateRange

Source/Runtime/Core/Public/Memory/CompositeBuffer.h, строка 119 · prototype

```
void FCompositeBuffer::IterateRange(uint64 Offset,uint64 Size,TFunctionRef<void (FMemoryView View)> Visitor) const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198006)

Комментарий исходника

```
Invokes a visitor with a view of each segment that intersects with a range.

@param Offset    The byte offset in this buffer to start visiting from.
@param Size      The number of bytes in the range to visit.
@param Visitor   The visitor to invoke from zero to GetSegments().Num() times.
```

<a id="sym-1222992"></a>

## FCompositeBuffer::IterateRange

Source/Runtime/Core/Public/Memory/CompositeBuffer.h, строка 121 · prototype

```
void FCompositeBuffer::IterateRange(uint64 Offset,uint64 Size,TFunctionRef<void (FMemoryView View,const FSharedBuffer & ViewOuter)> Visitor) const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198008)

<a id="sym-1222993"></a>

## FCompositeBuffer::EqualBytes

Source/Runtime/Core/Public/Memory/CompositeBuffer.h, строка 125 · prototype

```
bool FCompositeBuffer::EqualBytes(const FCompositeBuffer & Other) const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198009)

Комментарий исходника

```
Returns true if the bytes of this buffer are equal to the bytes of the other buffer.
```

<a id="sym-1222994"></a>

## FCompositeBuffer::GetBufferCount

Source/Runtime/Core/Public/Memory/CompositeBuffer.h, строка 131 · function

```
int32 FCompositeBuffer::GetBufferCount(const FCompositeBuffer & Buffer)
```

Возвращает результат Buffer.Segments.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–131

```
131 Возвращает Buffer.Segments.Num()
```

<a id="sym-1222995"></a>

## FCompositeBuffer::AppendBuffers

Source/Runtime/Core/Public/Memory/CompositeBuffer.h, строка 132 · function

```
void FCompositeBuffer::AppendBuffers(const FCompositeBuffer & Buffer)
```

Передаёт управление Segments.Append с аргументами Buffer.Segments. Сам вызов записан как отдельная инструкция.

AST · строки 132–132

```
132 Вызывает Segments.Append(Buffer.Segments)
```

<a id="sym-1222996"></a>

## FCompositeBuffer::AppendBuffers

Source/Runtime/Core/Public/Memory/CompositeBuffer.h, строка 133 · function

```
void FCompositeBuffer::AppendBuffers(FCompositeBuffer && Buffer)
```

AST · строки 133–133

```
133 Вызывает Segments.Append(MoveTemp(Buffer.Segments))
```

<a id="sym-1222997"></a>

## FCompositeBuffer::GetBufferCount

Source/Runtime/Core/Public/Memory/CompositeBuffer.h, строка 135 · function

```
int32 FCompositeBuffer::GetBufferCount(const FSharedBuffer & Buffer)
```

AST · строки 135–135

```
135 Возвращает 1
```

<a id="sym-1222998"></a>

## FCompositeBuffer::AppendBuffers

Source/Runtime/Core/Public/Memory/CompositeBuffer.h, строка 136 · function

```
void FCompositeBuffer::AppendBuffers(const FSharedBuffer & Buffer)
```

Передаёт управление Segments.Add с аргументами Buffer. Сам вызов записан как отдельная инструкция.

AST · строки 136–136

```
136 Вызывает Segments.Add(Buffer)
```

<a id="sym-1222999"></a>

## FCompositeBuffer::AppendBuffers

Source/Runtime/Core/Public/Memory/CompositeBuffer.h, строка 137 · function

```
void FCompositeBuffer::AppendBuffers(FSharedBuffer && Buffer)
```

AST · строки 137–137

```
137 Вызывает Segments.Add(MoveTemp(Buffer))
```

<a id="sym-1223000"></a>

## FCompositeBuffer::GetBufferCount

Source/Runtime/Core/Public/Memory/CompositeBuffer.h, строка 140 · function

```
int32 FCompositeBuffer::GetBufferCount(BufferType && Buffer)
```

Возвращает результат GetNum с аргументами Buffer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–140

```
140 Возвращает GetNum(Buffer)
```

