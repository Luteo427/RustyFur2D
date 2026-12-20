# Записи 712001–713000

[По модулям](README.md) · [Предыдущий том](symbols-0712.md) · [Следующий том](symbols-0714.md)

<a id="sym-712001"></a>

## cv::face::loadTrainingData

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facemark_train.hpp, строка 184 · prototype

```
CV_EXPORTS_W bool cv::face::loadTrainingData(std::vector<String> filename,std::vector<std::vector<Point2f>> & trainlandmarks,std::vector<String> & trainimages)
```

Комментарий исходника

```
@brief This function extracts the data for training from .txt files which contains the corresponding image name and landmarks.
The first file in each file should give the path of the image whose
landmarks are being described in the file. Then in the subsequent
lines there should be coordinates of the landmarks in the image
i.e each line should be of the form x,y
where x represents the x coordinate of the landmark and y represents
the y coordinate of the landmark.

For reference you can see the files as provided in the
<a href="http://www.ifp.illinois.edu/~vuongle2/helen/">HELEN dataset</a>

@param filename A vector of type cv::String containing name of the .txt files.
@param trainlandmarks A vector of type cv::Point2f that would store shape or landmarks of all images.
@param trainimages A vector of type cv::String which stores the name of images whose landmarks are tracked
@returns A boolean value. It returns true when it reads the data successfully and false otherwise
```

<a id="sym-712002"></a>

## cv::face::loadFacePoints

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facemark_train.hpp, строка 212 · prototype

```
CV_EXPORTS_W bool cv::face::loadFacePoints(String filename,OutputArray points,float offset=0.0f)
```

Комментарий исходника

```
@brief A utility to load facial landmark information from a given file.

@param filename The filename of file contains the facial landmarks data.
@param points The loaded facial landmark points.
@param offset An offset value to adjust the loaded points.

<B>Example of usage</B>
@code
std::vector<Point2f> points;
face::loadFacePoints("filename.txt", points, 0.0f);
@endcode

The annotation file should follow the default format which is
@code
version: 1
n_points:  68
{
212.716603 499.771793
230.232816 566.290071
...
}
@endcode
where n_points is the number of points considered
and each point is represented as its position in x and y.
```

<a id="sym-712003"></a>

## cv::face::drawFacemarks

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facemark_train.hpp, строка 232 · prototype

```
CV_EXPORTS_W void cv::face::drawFacemarks(InputOutputArray image,InputArray points,Scalar color=Scalar (255,0,0))
```

Комментарий исходника

```
@brief Utility to draw the detected facial landmark points

@param image The input image to be processed.
@param points Contains the data of points which will be drawn.
@param color The color of points in BGR format represented by cv::Scalar.

<B>Example of usage</B>
@code
std::vector<Rect> faces;
std::vector<std::vector<Point2f> > landmarks;
facemark->getFaces(img, faces);
facemark->fit(img, faces, landmarks);
for(int j=0;j<rects.size();j++){
face::drawFacemarks(frame, landmarks[j], Scalar(0,0,255));
}
@endcode
```

<a id="sym-712004"></a>

## cv::face::FacemarkTrain::addTrainingSample

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facemark_train.hpp, строка 308 · prototype

```
bool cv::face::FacemarkTrain::addTrainingSample(InputArray image,InputArray landmarks)
```

Явное объявление · строки 308–308

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712005"></a>

## cv::face::FacemarkTrain::training

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facemark_train.hpp, строка 328 · prototype

```
void cv::face::FacemarkTrain::training(void * parameters=0)
```

Явное объявление · строки 328–328

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712006"></a>

## cv::face::FacemarkTrain::setFaceDetector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facemark_train.hpp, строка 351 · prototype

```
bool cv::face::FacemarkTrain::setFaceDetector(FN_FaceDetector detector,void * userData=0)
```

Явное объявление · строки 351–351

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712007"></a>

## cv::face::FacemarkTrain::getFaces

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facemark_train.hpp, строка 368 · prototype

```
bool cv::face::FacemarkTrain::getFaces(InputArray image,OutputArray faces)
```

Явное объявление · строки 368–368

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712008"></a>

## cv::face::FacemarkTrain::getData

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facemark_train.hpp, строка 386 · prototype

```
bool cv::face::FacemarkTrain::getData(void * items=0)
```

Явное объявление · строки 386–386

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712009"></a>

## cv::face::BasicFaceRecognizer::getNumComponents

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facerec.hpp, строка 24 · prototype

```
CV_WRAP int cv::face::BasicFaceRecognizer::getNumComponents() const
```

Комментарий исходника

```
@see setNumComponents
```

<a id="sym-712010"></a>

## cv::face::BasicFaceRecognizer::setNumComponents

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facerec.hpp, строка 26 · prototype

```
CV_WRAP void cv::face::BasicFaceRecognizer::setNumComponents(int val)
```

Комментарий исходника

```
@copybrief getNumComponents @see getNumComponents
```

<a id="sym-712011"></a>

## cv::face::BasicFaceRecognizer::getThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facerec.hpp, строка 28 · prototype

```
CV_WRAP double cv::face::BasicFaceRecognizer::getThreshold() const
```

Комментарий исходника

```
@see setThreshold
```

<a id="sym-712012"></a>

## cv::face::BasicFaceRecognizer::setThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facerec.hpp, строка 30 · prototype

```
CV_WRAP void cv::face::BasicFaceRecognizer::setThreshold(double val)
```

Комментарий исходника

```
@copybrief getThreshold @see getThreshold
```

<a id="sym-712013"></a>

## cv::face::BasicFaceRecognizer::getProjections

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facerec.hpp, строка 31 · prototype

```
CV_WRAP std::vector<cv::Mat> cv::face::BasicFaceRecognizer::getProjections() const
```

Реализация для этой записи пока не установлена.

<a id="sym-712014"></a>

## cv::face::BasicFaceRecognizer::getLabels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facerec.hpp, строка 32 · prototype

```
CV_WRAP cv::Mat cv::face::BasicFaceRecognizer::getLabels() const
```

Реализация для этой записи пока не установлена.

<a id="sym-712015"></a>

## cv::face::BasicFaceRecognizer::getEigenValues

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facerec.hpp, строка 33 · prototype

```
CV_WRAP cv::Mat cv::face::BasicFaceRecognizer::getEigenValues() const
```

Реализация для этой записи пока не установлена.

<a id="sym-712016"></a>

## cv::face::BasicFaceRecognizer::getEigenVectors

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facerec.hpp, строка 34 · prototype

```
CV_WRAP cv::Mat cv::face::BasicFaceRecognizer::getEigenVectors() const
```

Реализация для этой записи пока не установлена.

<a id="sym-712017"></a>

## cv::face::BasicFaceRecognizer::getMean

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facerec.hpp, строка 35 · prototype

```
CV_WRAP cv::Mat cv::face::BasicFaceRecognizer::getMean() const
```

Реализация для этой записи пока не установлена.

<a id="sym-712018"></a>

## cv::face::BasicFaceRecognizer::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facerec.hpp, строка 37 · prototype

```
void cv::face::BasicFaceRecognizer::read(const FileNode & fn)
```

Реализация для этой записи пока не установлена.

<a id="sym-712019"></a>

## cv::face::BasicFaceRecognizer::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facerec.hpp, строка 38 · prototype

```
void cv::face::BasicFaceRecognizer::write(FileStorage & fs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-712020"></a>

## cv::face::BasicFaceRecognizer::empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facerec.hpp, строка 39 · prototype

```
bool cv::face::BasicFaceRecognizer::empty() const
```

Реализация для этой записи пока не установлена.

<a id="sym-712021"></a>

## cv::face::EigenFaceRecognizer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facerec.hpp, строка 86 · prototype

```
CV_WRAP Ptr<EigenFaceRecognizer> cv::face::EigenFaceRecognizer::create(int num_components=0,double threshold=DBL_MAX)
```

Комментарий исходника

```
@param num_components The number of components (read: Eigenfaces) kept for this Principal
Component Analysis. As a hint: There's no rule how many components (read: Eigenfaces) should be
kept for good reconstruction capabilities. It is based on your input data, so experiment with the
number. Keeping 80 components should almost always be sufficient.
@param threshold The threshold applied in the prediction.

### Notes:

-   Training and prediction must be done on grayscale images, use cvtColor to convert between the
color spaces.
-   **THE EIGENFACES METHOD MAKES THE ASSUMPTION, THAT THE TRAINING AND TEST IMAGES ARE OF EQUAL
SIZE.** (caps-lock, because I got so many mails asking for this). You have to make sure your
input data has the correct shape, else a meaningful exception is thrown. Use resize to resize
the images.
-   This model does not support updating.

### Model internal data:

-   num_components see EigenFaceRecognizer::create.
-   threshold see EigenFaceRecognizer::create.
-   eigenvalues The eigenvalues for this Principal Component Analysis (ordered descending).
-   eigenvectors The eigenvectors for this Principal Component Analysis (ordered by their
eigenvalue).
-   mean The sample mean calculated from the training data.
-   projections The projections of the training data.
-   labels The threshold applied in the prediction. If the distance to the nearest neighbor is
larger than the threshold, this method returns -1.
```

<a id="sym-712022"></a>

## cv::face::FisherFaceRecognizer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facerec.hpp, строка 122 · prototype

```
CV_WRAP Ptr<FisherFaceRecognizer> cv::face::FisherFaceRecognizer::create(int num_components=0,double threshold=DBL_MAX)
```

Комментарий исходника

```
@param num_components The number of components (read: Fisherfaces) kept for this Linear
Discriminant Analysis with the Fisherfaces criterion. It's useful to keep all components, that
means the number of your classes c (read: subjects, persons you want to recognize). If you leave
this at the default (0) or set it to a value less-equal 0 or greater (c-1), it will be set to the
correct number (c-1) automatically.
@param threshold The threshold applied in the prediction. If the distance to the nearest neighbor
is larger than the threshold, this method returns -1.

### Notes:

-   Training and prediction must be done on grayscale images, use cvtColor to convert between the
color spaces.
-   **THE FISHERFACES METHOD MAKES THE ASSUMPTION, THAT THE TRAINING AND TEST IMAGES ARE OF EQUAL
SIZE.** (caps-lock, because I got so many mails asking for this). You have to make sure your
input data has the correct shape, else a meaningful exception is thrown. Use resize to resize
the images.
-   This model does not support updating.

### Model internal data:

-   num_components see FisherFaceRecognizer::create.
-   threshold see FisherFaceRecognizer::create.
-   eigenvalues The eigenvalues for this Linear Discriminant Analysis (ordered descending).
-   eigenvectors The eigenvectors for this Linear Discriminant Analysis (ordered by their
eigenvalue).
-   mean The sample mean calculated from the training data.
-   projections The projections of the training data.
-   labels The labels corresponding to the projections.
```

<a id="sym-712023"></a>

## cv::face::LBPHFaceRecognizer::getGridX

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facerec.hpp, строка 130 · prototype

```
CV_WRAP int cv::face::LBPHFaceRecognizer::getGridX() const
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712024"></a>

## cv::face::LBPHFaceRecognizer::setGridX

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facerec.hpp, строка 132 · prototype

```
CV_WRAP void cv::face::LBPHFaceRecognizer::setGridX(int val)
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712025"></a>

## cv::face::LBPHFaceRecognizer::getGridY

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facerec.hpp, строка 134 · prototype

```
CV_WRAP int cv::face::LBPHFaceRecognizer::getGridY() const
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712026"></a>

## cv::face::LBPHFaceRecognizer::setGridY

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facerec.hpp, строка 136 · prototype

```
CV_WRAP void cv::face::LBPHFaceRecognizer::setGridY(int val)
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712027"></a>

## cv::face::LBPHFaceRecognizer::getRadius

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facerec.hpp, строка 138 · prototype

```
CV_WRAP int cv::face::LBPHFaceRecognizer::getRadius() const
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712028"></a>

## cv::face::LBPHFaceRecognizer::setRadius

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facerec.hpp, строка 140 · prototype

```
CV_WRAP void cv::face::LBPHFaceRecognizer::setRadius(int val)
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712029"></a>

## cv::face::LBPHFaceRecognizer::getNeighbors

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facerec.hpp, строка 142 · prototype

```
CV_WRAP int cv::face::LBPHFaceRecognizer::getNeighbors() const
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712030"></a>

## cv::face::LBPHFaceRecognizer::setNeighbors

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facerec.hpp, строка 144 · prototype

```
CV_WRAP void cv::face::LBPHFaceRecognizer::setNeighbors(int val)
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712031"></a>

## cv::face::LBPHFaceRecognizer::getThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facerec.hpp, строка 146 · prototype

```
CV_WRAP double cv::face::LBPHFaceRecognizer::getThreshold() const
```

Комментарий исходника

```
@see setThreshold
```

<a id="sym-712032"></a>

## cv::face::LBPHFaceRecognizer::setThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facerec.hpp, строка 148 · prototype

```
CV_WRAP void cv::face::LBPHFaceRecognizer::setThreshold(double val)
```

Комментарий исходника

```
@copybrief getThreshold @see getThreshold
```

<a id="sym-712033"></a>

## cv::face::LBPHFaceRecognizer::getHistograms

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facerec.hpp, строка 149 · prototype

```
CV_WRAP std::vector<cv::Mat> cv::face::LBPHFaceRecognizer::getHistograms() const
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712034"></a>

## cv::face::LBPHFaceRecognizer::getLabels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facerec.hpp, строка 150 · prototype

```
CV_WRAP cv::Mat cv::face::LBPHFaceRecognizer::getLabels() const
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712035"></a>

## cv::face::LBPHFaceRecognizer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facerec.hpp, строка 184 · prototype

```
CV_WRAP Ptr<LBPHFaceRecognizer> cv::face::LBPHFaceRecognizer::create(int radius=1,int neighbors=8,int grid_x=8,int grid_y=8,double threshold=DBL_MAX)
```

Комментарий исходника

```
@param radius The radius used for building the Circular Local Binary Pattern. The greater the
radius, the smoother the image but more spatial information you can get.
@param neighbors The number of sample points to build a Circular Local Binary Pattern from. An
appropriate value is to use `8` sample points. Keep in mind: the more sample points you include,
the higher the computational cost.
@param grid_x The number of cells in the horizontal direction, 8 is a common value used in
publications. The more cells, the finer the grid, the higher the dimensionality of the resulting
feature vector.
@param grid_y The number of cells in the vertical direction, 8 is a common value used in
publications. The more cells, the finer the grid, the higher the dimensionality of the resulting
feature vector.
@param threshold The threshold applied in the prediction. If the distance to the nearest neighbor
is larger than the threshold, this method returns -1.

### Notes:

-   The Circular Local Binary Patterns (used in training and prediction) expect the data given as
grayscale images, use cvtColor to convert between the color spaces.
-   This model supports updating.

### Model internal data:

-   radius see LBPHFaceRecognizer::create.
-   neighbors see LBPHFaceRecognizer::create.
-   grid_x see LLBPHFaceRecognizer::create.
-   grid_y see LBPHFaceRecognizer::create.
-   threshold see LBPHFaceRecognizer::create.
-   histograms Local Binary Patterns Histograms calculated from the given training data (empty if
none was given).
-   labels Labels corresponding to the calculated Local Binary Patterns Histograms.
```

<a id="sym-712036"></a>

## cv::face::MACE::salt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/mace.hpp, строка 78 · prototype

```
CV_WRAP void cv::face::MACE::salt(const cv::String & passphrase)
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712037"></a>

## cv::face::MACE::train

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/mace.hpp, строка 86 · prototype

```
CV_WRAP void cv::face::MACE::train(cv::InputArrayOfArrays images)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712038"></a>

## cv::face::MACE::same

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/mace.hpp, строка 92 · prototype

```
CV_WRAP bool cv::face::MACE::same(cv::InputArray query) const
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712039"></a>

## cv::face::MACE::load

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/mace.hpp, строка 100 · prototype

```
CV_WRAP cv::Ptr<MACE> cv::face::MACE::load(const String & filename,const String & objname=String ())
```

Комментарий исходника

```
@brief constructor
@param filename  build a new MACE instance from a pre-serialized FileStorage
@param objname (optional) top-level node in the FileStorage
```

<a id="sym-712040"></a>

## cv::face::MACE::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/mace.hpp, строка 106 · prototype

```
CV_WRAP cv::Ptr<MACE> cv::face::MACE::create(int IMGSIZE=64)
```

Комментарий исходника

```
@brief constructor
@param IMGSIZE  images will get resized to this (should be an even number)
```

<a id="sym-712041"></a>

## cv::face::PredictCollector::~PredictCollector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/predict_collector.hpp, строка 64 · function

```
cv::face::PredictCollector::~PredictCollector()
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-712042"></a>

## cv::face::PredictCollector::init

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/predict_collector.hpp, строка 69 · function

```
void cv::face::PredictCollector::init(size_t size)
```

Передаёт управление CV_UNUSED с аргументами size. Сам вызов записан как отдельная инструкция.

AST · строки 69–69

```
69 Вызывает CV_UNUSED(size)
```

<a id="sym-712043"></a>

## cv::face::PredictCollector::collect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/predict_collector.hpp, строка 75 · prototype

```
bool cv::face::PredictCollector::collect(int label,double dist)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712044"></a>

## cv::face::StandardCollector::PredictResult::PredictResult

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/predict_collector.hpp, строка 89 · function

```
cv::face::StandardCollector::PredictResult::PredictResult(int label_=-1,double distance_=DBL_MAX)
```

AST · строки 89–89

```
89 Инициализирует — : label(label_), distance(distance_)
89 Пустое тело функции.
```

<a id="sym-712045"></a>

## cv::face::StandardCollector::StandardCollector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/predict_collector.hpp, строка 99 · prototype

```
cv::face::StandardCollector::StandardCollector(double threshold_=DBL_MAX)
```

Комментарий исходника

```
@brief Constructor
@param threshold_ set threshold
```

<a id="sym-712046"></a>

## cv::face::StandardCollector::init

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/predict_collector.hpp, строка 101 · prototype

```
void cv::face::StandardCollector::init(size_t size)
```

Комментарий исходника

```
@brief overloaded interface method
```

<a id="sym-712047"></a>

## cv::face::StandardCollector::collect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/predict_collector.hpp, строка 103 · prototype

```
bool cv::face::StandardCollector::collect(int label,double dist)
```

Комментарий исходника

```
@brief overloaded interface method
```

<a id="sym-712048"></a>

## cv::face::StandardCollector::getMinLabel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/predict_collector.hpp, строка 105 · prototype

```
CV_WRAP int cv::face::StandardCollector::getMinLabel() const
```

Комментарий исходника

```
@brief Returns label with minimal distance
```

<a id="sym-712049"></a>

## cv::face::StandardCollector::getMinDist

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/predict_collector.hpp, строка 107 · prototype

```
CV_WRAP double cv::face::StandardCollector::getMinDist() const
```

Комментарий исходника

```
@brief Returns minimal distance value
```

<a id="sym-712050"></a>

## cv::face::StandardCollector::getResults

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/predict_collector.hpp, строка 112 · prototype

```
CV_WRAP std::vector<std::pair<int,double>> cv::face::StandardCollector::getResults(bool sorted=false) const
```

Комментарий исходника

```
@brief Return results as vector
@param sorted If set, results will be sorted by distance
Each values is a pair of label and distance.
```

<a id="sym-712051"></a>

## cv::face::StandardCollector::getResultsMap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/predict_collector.hpp, строка 116 · prototype

```
std::map<int,double> cv::face::StandardCollector::getResultsMap() const
```

Комментарий исходника

```
@brief Return results as map
Labels are keys, values are minimal distances
```

<a id="sym-712052"></a>

## cv::face::StandardCollector::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/predict_collector.hpp, строка 120 · prototype

```
CV_WRAP Ptr<StandardCollector> cv::face::StandardCollector::create(double threshold=DBL_MAX)
```

Комментарий исходника

```
@brief Static constructor
@param threshold set threshold
```

<a id="sym-712053"></a>

## cv::KeyPointsFilter::KeyPointsFilter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 95 · function

```
cv::KeyPointsFilter::KeyPointsFilter()
```

AST · строки 95–95

```
95 Пустое тело функции.
```

<a id="sym-712054"></a>

## cv::KeyPointsFilter::runByImageBorder

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 100 · prototype

```
void cv::KeyPointsFilter::runByImageBorder(std::vector<KeyPoint> & keypoints,Size imageSize,int borderSize)
```

Комментарий исходника

```
Remove keypoints within borderPixels of an image edge.
```

<a id="sym-712055"></a>

## cv::KeyPointsFilter::runByKeypointSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 104 · prototype

```
void cv::KeyPointsFilter::runByKeypointSize(std::vector<KeyPoint> & keypoints,float minSize,float maxSize=FLT_MAX)
```

Комментарий исходника

```
Remove keypoints of sizes out of range.
```

<a id="sym-712056"></a>

## cv::KeyPointsFilter::runByPixelsMask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 109 · prototype

```
void cv::KeyPointsFilter::runByPixelsMask(std::vector<KeyPoint> & keypoints,const Mat & mask)
```

Комментарий исходника

```
Remove keypoints from some image by mask for pixels of this image.
```

<a id="sym-712057"></a>

## cv::KeyPointsFilter::removeDuplicated

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 113 · prototype

```
void cv::KeyPointsFilter::removeDuplicated(std::vector<KeyPoint> & keypoints)
```

Комментарий исходника

```
Remove duplicated keypoints.
```

<a id="sym-712058"></a>

## cv::KeyPointsFilter::removeDuplicatedSorted

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 117 · prototype

```
void cv::KeyPointsFilter::removeDuplicatedSorted(std::vector<KeyPoint> & keypoints)
```

Комментарий исходника

```
Remove duplicated keypoints and sort the remaining keypoints
```

<a id="sym-712059"></a>

## cv::KeyPointsFilter::retainBest

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 122 · prototype

```
void cv::KeyPointsFilter::retainBest(std::vector<KeyPoint> & keypoints,int npoints)
```

Комментарий исходника

```
Retain the specified number of the best keypoints (according to the response)
```

<a id="sym-712060"></a>

## cv::Feature2D::~Feature2D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 137 · prototype

```
cv::Feature2D::~Feature2D()
```

Реализация для этой записи пока не установлена.

<a id="sym-712061"></a>

## cv::Feature2D::detect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 147 · prototype

```
CV_WRAP void cv::Feature2D::detect(InputArray image,CV_OUT std::vector<KeyPoint> & keypoints,InputArray mask=noArray ())
```

Комментарий исходника

```
@brief Detects keypoints in an image (first variant) or image set (second variant).

@param image Image.
@param keypoints The detected keypoints. In the second variant of the method keypoints[i] is a set
of keypoints detected in images[i] .
@param mask Mask specifying where to look for keypoints (optional). It must be a 8-bit integer
matrix with non-zero values in the region of interest.
```

<a id="sym-712062"></a>

## cv::Feature2D::detect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 158 · prototype

```
CV_WRAP void cv::Feature2D::detect(InputArrayOfArrays images,CV_OUT std::vector<std::vector<KeyPoint>> & keypoints,InputArrayOfArrays masks=noArray ())
```

Комментарий исходника

```
@overload
@param images Image set.
@param keypoints The detected keypoints. In the second variant of the method keypoints[i] is a set
of keypoints detected in images[i] .
@param masks Masks for each input image specifying where to look for keypoints (optional).
masks[i] is a mask for images[i].
```

<a id="sym-712063"></a>

## cv::Feature2D::compute

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 173 · prototype

```
CV_WRAP void cv::Feature2D::compute(InputArray image,CV_OUT CV_IN_OUT std::vector<KeyPoint> & keypoints,OutputArray descriptors)
```

Комментарий исходника

```
@brief Computes the descriptors for a set of keypoints detected in an image (first variant) or image set
(second variant).

@param image Image.
@param keypoints Input collection of keypoints. Keypoints for which a descriptor cannot be
computed are removed. Sometimes new keypoints can be added, for example: SIFT duplicates keypoint
with several dominant orientations (for each orientation).
@param descriptors Computed descriptors. In the second variant of the method descriptors[i] are
descriptors computed for a keypoints[i]. Row j is the keypoints (or keypoints[i]) is the
descriptor for keypoint j-th keypoint.
```

<a id="sym-712064"></a>

## cv::Feature2D::compute

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 187 · prototype

```
CV_WRAP void cv::Feature2D::compute(InputArrayOfArrays images,CV_OUT CV_IN_OUT std::vector<std::vector<KeyPoint>> & keypoints,OutputArrayOfArrays descriptors)
```

Комментарий исходника

```
@overload

@param images Image set.
@param keypoints Input collection of keypoints. Keypoints for which a descriptor cannot be
computed are removed. Sometimes new keypoints can be added, for example: SIFT duplicates keypoint
with several dominant orientations (for each orientation).
@param descriptors Computed descriptors. In the second variant of the method descriptors[i] are
descriptors computed for a keypoints[i]. Row j is the keypoints (or keypoints[i]) is the
descriptor for keypoint j-th keypoint.
```

<a id="sym-712065"></a>

## cv::Feature2D::detectAndCompute

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 192 · prototype

```
CV_WRAP void cv::Feature2D::detectAndCompute(InputArray image,InputArray mask,CV_OUT std::vector<KeyPoint> & keypoints,OutputArray descriptors,bool useProvidedKeypoints=false)
```

Комментарий исходника

```
Detects keypoints and computes the descriptors
```

<a id="sym-712066"></a>

## cv::Feature2D::descriptorSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 197 · prototype

```
CV_WRAP int cv::Feature2D::descriptorSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-712067"></a>

## cv::Feature2D::descriptorType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 198 · prototype

```
CV_WRAP int cv::Feature2D::descriptorType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-712068"></a>

## cv::Feature2D::defaultNorm

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 199 · prototype

```
CV_WRAP int cv::Feature2D::defaultNorm() const
```

Реализация для этой записи пока не установлена.

<a id="sym-712069"></a>

## cv::Feature2D::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 201 · prototype

```
CV_WRAP void cv::Feature2D::write(const String & fileName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-712070"></a>

## cv::Feature2D::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 203 · prototype

```
CV_WRAP void cv::Feature2D::read(const String & fileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-712071"></a>

## cv::Feature2D::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 205 · prototype

```
void cv::Feature2D::write(FileStorage &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-712072"></a>

## cv::Feature2D::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 208 · prototype

```
CV_WRAP void cv::Feature2D::read(const FileNode &)
```

Комментарий исходника

```
see corresponding cv::Algorithm method
```

<a id="sym-712073"></a>

## cv::Feature2D::empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 211 · prototype

```
CV_WRAP bool cv::Feature2D::empty() const
```

Комментарий исходника

```
! Return true if detector object is empty
```

<a id="sym-712074"></a>

## cv::Feature2D::getDefaultName

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 212 · prototype

```
CV_WRAP String cv::Feature2D::getDefaultName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-712075"></a>

## cv::Feature2D::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 215 · function

```
CV_WRAP void cv::Feature2D::write(const Ptr<FileStorage> & fs,const String & name=String ()) const
```

Передаёт управление Algorithm::write с аргументами fs, name. Сам вызов записан как отдельная инструкция.

AST · строки 215–215

```
215 Вызывает Algorithm::write(fs, name)
```

<a id="sym-712076"></a>

## cv::AffineFeature::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 244 · prototype

```
CV_WRAP Ptr<AffineFeature> cv::AffineFeature::create(const Ptr<Feature2D> & backend,int maxTilt=5,int minTilt=0,float tiltStep=1.4142135623730951f,float rotateStepBase=72)
```

Комментарий исходника

```
@param backend The detector/extractor you want to use as backend.
@param maxTilt The highest power index of tilt factor. 5 is used in the paper as tilt sampling range n.
@param minTilt The lowest power index of tilt factor. 0 is used in the paper.
@param tiltStep Tilt sampling step \f$\delta_t\f$ in Algorithm 1 in the paper.
@param rotateStepBase Rotation sampling step factor b in Algorithm 1 in the paper.
```

<a id="sym-712077"></a>

## cv::AffineFeature::setViewParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 247 · prototype

```
CV_WRAP void cv::AffineFeature::setViewParams(const std::vector<float> & tilts,const std::vector<float> & rolls)
```

Явное объявление · строки 247–247

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712078"></a>

## cv::AffineFeature::getViewParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 248 · prototype

```
CV_WRAP void cv::AffineFeature::getViewParams(std::vector<float> & tilts,std::vector<float> & rolls) const
```

Явное объявление · строки 248–248

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712079"></a>

## cv::AffineFeature::getDefaultName

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 249 · prototype

```
CV_WRAP String cv::AffineFeature::getDefaultName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-712080"></a>

## cv::SIFT::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 283 · prototype

```
CV_WRAP Ptr<SIFT> cv::SIFT::create(int nfeatures=0,int nOctaveLayers=3,double contrastThreshold=0.04,double edgeThreshold=10,double sigma=1.6)
```

Комментарий исходника

```
@param nfeatures The number of best features to retain. The features are ranked by their scores
(measured in SIFT algorithm as the local contrast)

@param nOctaveLayers The number of layers in each octave. 3 is the value used in D. Lowe paper. The
number of octaves is computed automatically from the image resolution.

@param contrastThreshold The contrast threshold used to filter out weak features in semi-uniform
(low-contrast) regions. The larger the threshold, the less features are produced by the detector.

@note The contrast threshold will be divided by nOctaveLayers when the filtering is applied. When
nOctaveLayers is set to default and if you want to use the value used in D. Lowe paper, 0.03, set
this argument to 0.09.

@param edgeThreshold The threshold used to filter out edge-like features. Note that the its meaning
is different from the contrastThreshold, i.e. the larger the edgeThreshold, the less features are
filtered out (more features are retained).

@param sigma The sigma of the Gaussian applied to the input image at the octave \#0. If your image
is captured with a weak camera with soft lenses, you might want to reduce the number.
```

<a id="sym-712081"></a>

## cv::SIFT::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 310 · prototype

```
CV_WRAP Ptr<SIFT> cv::SIFT::create(int nfeatures,int nOctaveLayers,double contrastThreshold,double edgeThreshold,double sigma,int descriptorType)
```

Комментарий исходника

```
@brief Create SIFT with specified descriptorType.
@param nfeatures The number of best features to retain. The features are ranked by their scores
(measured in SIFT algorithm as the local contrast)

@param nOctaveLayers The number of layers in each octave. 3 is the value used in D. Lowe paper. The
number of octaves is computed automatically from the image resolution.

@param contrastThreshold The contrast threshold used to filter out weak features in semi-uniform
(low-contrast) regions. The larger the threshold, the less features are produced by the detector.

@note The contrast threshold will be divided by nOctaveLayers when the filtering is applied. When
nOctaveLayers is set to default and if you want to use the value used in D. Lowe paper, 0.03, set
this argument to 0.09.

@param edgeThreshold The threshold used to filter out edge-like features. Note that the its meaning
is different from the contrastThreshold, i.e. the larger the edgeThreshold, the less features are
filtered out (more features are retained).

@param sigma The sigma of the Gaussian applied to the input image at the octave \#0. If your image
is captured with a weak camera with soft lenses, you might want to reduce the number.

@param descriptorType The type of descriptors. Only CV_32F and CV_8U are supported.
```

<a id="sym-712082"></a>

## cv::SIFT::getDefaultName

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 314 · prototype

```
CV_WRAP String cv::SIFT::getDefaultName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-712083"></a>

## cv::BRISK::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 333 · prototype

```
CV_WRAP Ptr<BRISK> cv::BRISK::create(int thresh=30,int octaves=3,float patternScale=1.0f)
```

Комментарий исходника

```
@brief The BRISK constructor

@param thresh AGAST detection threshold score.
@param octaves detection octaves. Use 0 to do single scale.
@param patternScale apply this scale to the pattern used for sampling the neighbourhood of a
keypoint.
```

<a id="sym-712084"></a>

## cv::BRISK::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 346 · prototype

```
CV_WRAP Ptr<BRISK> cv::BRISK::create(const std::vector<float> & radiusList,const std::vector<int> & numberList,float dMax=5.85f,float dMin=8.2f,const std::vector<int> & indexChange=std::vector<int> ())
```

Комментарий исходника

```
@brief The BRISK constructor for a custom pattern

@param radiusList defines the radii (in pixels) where the samples around a keypoint are taken (for
keypoint scale 1).
@param numberList defines the number of sampling points on the sampling circle. Must be the same
size as radiusList..
@param dMax threshold for the short pairings used for descriptor formation (in pixels for keypoint
scale 1).
@param dMin threshold for the long pairings used for orientation determination (in pixels for
keypoint scale 1).
@param indexChange index remapping of the bits.
```

<a id="sym-712085"></a>

## cv::BRISK::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 362 · prototype

```
CV_WRAP Ptr<BRISK> cv::BRISK::create(int thresh,int octaves,const std::vector<float> & radiusList,const std::vector<int> & numberList,float dMax=5.85f,float dMin=8.2f,const std::vector<int> & indexChange=std::vector<int> ())
```

Комментарий исходника

```
@brief The BRISK constructor for a custom pattern, detection threshold and octaves

@param thresh AGAST detection threshold score.
@param octaves detection octaves. Use 0 to do single scale.
@param radiusList defines the radii (in pixels) where the samples around a keypoint are taken (for
keypoint scale 1).
@param numberList defines the number of sampling points on the sampling circle. Must be the same
size as radiusList..
@param dMax threshold for the short pairings used for descriptor formation (in pixels for keypoint
scale 1).
@param dMin threshold for the long pairings used for orientation determination (in pixels for
keypoint scale 1).
@param indexChange index remapping of the bits.
```

<a id="sym-712086"></a>

## cv::BRISK::getDefaultName

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 365 · prototype

```
CV_WRAP String cv::BRISK::getDefaultName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-712087"></a>

## cv::BRISK::setThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 370 · function

```
CV_WRAP void cv::BRISK::setThreshold(int threshold)
```

AST · строки 370–370

```
370 Вызывает CV_UNUSED(threshold)
370 Завершает вызов без значения
```

<a id="sym-712088"></a>

## cv::BRISK::getThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 371 · function

```
CV_WRAP int cv::BRISK::getThreshold() const
```

AST · строки 371–371

```
371 Возвращает -1
```

<a id="sym-712089"></a>

## cv::BRISK::setOctaves

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 376 · function

```
CV_WRAP void cv::BRISK::setOctaves(int octaves)
```

AST · строки 376–376

```
376 Вызывает CV_UNUSED(octaves)
376 Завершает вызов без значения
```

<a id="sym-712090"></a>

## cv::BRISK::getOctaves

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 377 · function

```
CV_WRAP int cv::BRISK::getOctaves() const
```

AST · строки 377–377

```
377 Возвращает -1
```

<a id="sym-712091"></a>

## cv::ORB::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 424 · prototype

```
CV_WRAP Ptr<ORB> cv::ORB::create(int nfeatures=500,float scaleFactor=1.2f,int nlevels=8,int edgeThreshold=31,int firstLevel=0,int WTA_K=2,ORB::ScoreType scoreType=ORB::HARRIS_SCORE,int patchSize=31,int fastThreshold=20)
```

Комментарий исходника

```
@brief The ORB constructor

@param nfeatures The maximum number of features to retain.
@param scaleFactor Pyramid decimation ratio, greater than 1. scaleFactor==2 means the classical
pyramid, where each next level has 4x less pixels than the previous, but such a big scale factor
will degrade feature matching scores dramatically. On the other hand, too close to 1 scale factor
will mean that to cover certain scale range you will need more pyramid levels and so the speed
will suffer.
@param nlevels The number of pyramid levels. The smallest level will have linear size equal to
input_image_linear_size/pow(scaleFactor, nlevels - firstLevel).
@param edgeThreshold This is size of the border where the features are not detected. It should
roughly match the patchSize parameter.
@param firstLevel The level of pyramid to put source image to. Previous layers are filled
with upscaled source image.
@param WTA_K The number of points that produce each element of the oriented BRIEF descriptor. The
default value 2 means the BRIEF where we take a random point pair and compare their brightnesses,
so we get 0/1 response. Other possible values are 3 and 4. For example, 3 means that we take 3
random points (of course, those point coordinates are random, but they are generated from the
pre-defined seed, so each element of BRIEF descriptor is computed deterministically from the pixel
rectangle), find point of maximum brightness and output index of the winner (0, 1 or 2). Such
output will occupy 2 bits, and therefore it will need a special variant of Hamming distance,
denoted as NORM_HAMMING2 (2 bits per bin). When WTA_K=4, we take 4 random points to compute each
bin (that will also occupy 2 bits with possible values 0, 1, 2 or 3).
@param scoreType The default HARRIS_SCORE means that Harris algorithm is used to rank features
(the score is written to KeyPoint::score and is used to retain best nfeatures features);
FAST_SCORE is alternative value of the parameter that produces slightly less stable keypoints,
but it is a little faster to compute.
@param patchSize size of the patch used by the oriented BRIEF descriptor. Of course, on smaller
pyramid layers the perceived image area covered by a feature will be larger.
@param fastThreshold the fast threshold
```

<a id="sym-712092"></a>

## cv::ORB::setMaxFeatures

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 427 · prototype

```
CV_WRAP void cv::ORB::setMaxFeatures(int maxFeatures)
```

Явное объявление · строки 427–427

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712093"></a>

## cv::ORB::getMaxFeatures

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 428 · prototype

```
CV_WRAP int cv::ORB::getMaxFeatures() const
```

Явное объявление · строки 428–428

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712094"></a>

## cv::ORB::setScaleFactor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 430 · prototype

```
CV_WRAP void cv::ORB::setScaleFactor(double scaleFactor)
```

Явное объявление · строки 430–430

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712095"></a>

## cv::ORB::getScaleFactor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 431 · prototype

```
CV_WRAP double cv::ORB::getScaleFactor() const
```

Явное объявление · строки 431–431

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712096"></a>

## cv::ORB::setNLevels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 433 · prototype

```
CV_WRAP void cv::ORB::setNLevels(int nlevels)
```

Явное объявление · строки 433–433

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712097"></a>

## cv::ORB::getNLevels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 434 · prototype

```
CV_WRAP int cv::ORB::getNLevels() const
```

Явное объявление · строки 434–434

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712098"></a>

## cv::ORB::setEdgeThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 436 · prototype

```
CV_WRAP void cv::ORB::setEdgeThreshold(int edgeThreshold)
```

Явное объявление · строки 436–436

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712099"></a>

## cv::ORB::getEdgeThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 437 · prototype

```
CV_WRAP int cv::ORB::getEdgeThreshold() const
```

Явное объявление · строки 437–437

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712100"></a>

## cv::ORB::setFirstLevel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 439 · prototype

```
CV_WRAP void cv::ORB::setFirstLevel(int firstLevel)
```

Явное объявление · строки 439–439

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712101"></a>

## cv::ORB::getFirstLevel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 440 · prototype

```
CV_WRAP int cv::ORB::getFirstLevel() const
```

Явное объявление · строки 440–440

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712102"></a>

## cv::ORB::setWTA_K

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 442 · prototype

```
CV_WRAP void cv::ORB::setWTA_K(int wta_k)
```

Явное объявление · строки 442–442

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712103"></a>

## cv::ORB::getWTA_K

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 443 · prototype

```
CV_WRAP int cv::ORB::getWTA_K() const
```

Явное объявление · строки 443–443

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712104"></a>

## cv::ORB::setScoreType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 445 · prototype

```
CV_WRAP void cv::ORB::setScoreType(ORB::ScoreType scoreType)
```

Явное объявление · строки 445–445

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712105"></a>

## cv::ORB::getScoreType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 446 · prototype

```
CV_WRAP ORB::ScoreType cv::ORB::getScoreType() const
```

Явное объявление · строки 446–446

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712106"></a>

## cv::ORB::setPatchSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 448 · prototype

```
CV_WRAP void cv::ORB::setPatchSize(int patchSize)
```

Явное объявление · строки 448–448

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712107"></a>

## cv::ORB::getPatchSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 449 · prototype

```
CV_WRAP int cv::ORB::getPatchSize() const
```

Явное объявление · строки 449–449

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712108"></a>

## cv::ORB::setFastThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 451 · prototype

```
CV_WRAP void cv::ORB::setFastThreshold(int fastThreshold)
```

Явное объявление · строки 451–451

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712109"></a>

## cv::ORB::getFastThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 452 · prototype

```
CV_WRAP int cv::ORB::getFastThreshold() const
```

Явное объявление · строки 452–452

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712110"></a>

## cv::ORB::getDefaultName

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 453 · prototype

```
CV_WRAP String cv::ORB::getDefaultName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-712111"></a>

## cv::MSER::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 486 · prototype

```
CV_WRAP Ptr<MSER> cv::MSER::create(int delta=5,int min_area=60,int max_area=14400,double max_variation=0.25,double min_diversity=.2,int max_evolution=200,double area_threshold=1.01,double min_margin=0.003,int edge_blur_size=5)
```

Комментарий исходника

```
@brief Full constructor for %MSER detector

@param delta it compares \f$(size_{i}-size_{i-delta})/size_{i-delta}\f$
@param min_area prune the area which smaller than minArea
@param max_area prune the area which bigger than maxArea
@param max_variation prune the area have similar size to its children
@param min_diversity for color image, trace back to cut off mser with diversity less than min_diversity
@param max_evolution  for color image, the evolution steps
@param area_threshold for color image, the area threshold to cause re-initialize
@param min_margin for color image, ignore too small margin
@param edge_blur_size for color image, the aperture size for edge blur
```

<a id="sym-712112"></a>

## cv::MSER::detectRegions

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 497 · prototype

```
CV_WRAP void cv::MSER::detectRegions(InputArray image,CV_OUT std::vector<std::vector<Point>> & msers,CV_OUT std::vector<Rect> & bboxes)
```

Явное объявление · строки 497–497

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712113"></a>

## cv::MSER::setDelta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 501 · prototype

```
CV_WRAP void cv::MSER::setDelta(int delta)
```

Явное объявление · строки 501–501

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712114"></a>

## cv::MSER::getDelta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 502 · prototype

```
CV_WRAP int cv::MSER::getDelta() const
```

Явное объявление · строки 502–502

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712115"></a>

## cv::MSER::setMinArea

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 504 · prototype

```
CV_WRAP void cv::MSER::setMinArea(int minArea)
```

Явное объявление · строки 504–504

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712116"></a>

## cv::MSER::getMinArea

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 505 · prototype

```
CV_WRAP int cv::MSER::getMinArea() const
```

Явное объявление · строки 505–505

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712117"></a>

## cv::MSER::setMaxArea

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 507 · prototype

```
CV_WRAP void cv::MSER::setMaxArea(int maxArea)
```

Явное объявление · строки 507–507

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712118"></a>

## cv::MSER::getMaxArea

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 508 · prototype

```
CV_WRAP int cv::MSER::getMaxArea() const
```

Явное объявление · строки 508–508

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712119"></a>

## cv::MSER::setPass2Only

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 510 · prototype

```
CV_WRAP void cv::MSER::setPass2Only(bool f)
```

Явное объявление · строки 510–510

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712120"></a>

## cv::MSER::getPass2Only

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 511 · prototype

```
CV_WRAP bool cv::MSER::getPass2Only() const
```

Явное объявление · строки 511–511

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712121"></a>

## cv::MSER::getDefaultName

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 512 · prototype

```
CV_WRAP String cv::MSER::getDefaultName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-712122"></a>

## cv::FastFeatureDetector::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 535 · prototype

```
CV_WRAP Ptr<FastFeatureDetector> cv::FastFeatureDetector::create(int threshold=10,bool nonmaxSuppression=true,FastFeatureDetector::DetectorType type=FastFeatureDetector::TYPE_9_16)
```

Реализация для этой записи пока не установлена.

<a id="sym-712123"></a>

## cv::FastFeatureDetector::setThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 539 · prototype

```
CV_WRAP void cv::FastFeatureDetector::setThreshold(int threshold)
```

Явное объявление · строки 539–539

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712124"></a>

## cv::FastFeatureDetector::getThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 540 · prototype

```
CV_WRAP int cv::FastFeatureDetector::getThreshold() const
```

Явное объявление · строки 540–540

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712125"></a>

## cv::FastFeatureDetector::setNonmaxSuppression

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 542 · prototype

```
CV_WRAP void cv::FastFeatureDetector::setNonmaxSuppression(bool f)
```

Явное объявление · строки 542–542

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712126"></a>

## cv::FastFeatureDetector::getNonmaxSuppression

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 543 · prototype

```
CV_WRAP bool cv::FastFeatureDetector::getNonmaxSuppression() const
```

Явное объявление · строки 543–543

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712127"></a>

## cv::FastFeatureDetector::setType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 545 · prototype

```
CV_WRAP void cv::FastFeatureDetector::setType(FastFeatureDetector::DetectorType type)
```

Явное объявление · строки 545–545

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712128"></a>

## cv::FastFeatureDetector::getType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 546 · prototype

```
CV_WRAP FastFeatureDetector::DetectorType cv::FastFeatureDetector::getType() const
```

Явное объявление · строки 546–546

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712129"></a>

## cv::FastFeatureDetector::getDefaultName

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 547 · prototype

```
CV_WRAP String cv::FastFeatureDetector::getDefaultName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-712130"></a>

## cv::FAST

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 551 · prototype

```
CV_EXPORTS void cv::FAST(InputArray image,CV_OUT std::vector<KeyPoint> & keypoints,int threshold,bool nonmaxSuppression=true)
```

Комментарий исходника

```
@overload
```

<a id="sym-712131"></a>

## cv::FAST

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 572 · prototype

```
CV_EXPORTS void cv::FAST(InputArray image,CV_OUT std::vector<KeyPoint> & keypoints,int threshold,bool nonmaxSuppression,FastFeatureDetector::DetectorType type)
```

Комментарий исходника

```
@brief Detects corners using the FAST algorithm

@param image grayscale image where keypoints (corners) are detected.
@param keypoints keypoints detected on the image.
@param threshold threshold on difference between intensity of the central pixel and pixels of a
circle around this pixel.
@param nonmaxSuppression if true, non-maximum suppression is applied to detected corners
(keypoints).
@param type one of the three neighborhoods as defined in the paper:
FastFeatureDetector::TYPE_9_16, FastFeatureDetector::TYPE_7_12,
FastFeatureDetector::TYPE_5_8

Detects corners using the FAST algorithm by @cite Rosten06 .

@note In Python API, types are given as cv.FAST_FEATURE_DETECTOR_TYPE_5_8,
cv.FAST_FEATURE_DETECTOR_TYPE_7_12 and cv.FAST_FEATURE_DETECTOR_TYPE_9_16. For corner
detection, use cv.FAST.detect() method.
```

<a id="sym-712132"></a>

## cv::AgastFeatureDetector::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 595 · prototype

```
CV_WRAP Ptr<AgastFeatureDetector> cv::AgastFeatureDetector::create(int threshold=10,bool nonmaxSuppression=true,AgastFeatureDetector::DetectorType type=AgastFeatureDetector::OAST_9_16)
```

Реализация для этой записи пока не установлена.

<a id="sym-712133"></a>

## cv::AgastFeatureDetector::setThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 599 · prototype

```
CV_WRAP void cv::AgastFeatureDetector::setThreshold(int threshold)
```

Явное объявление · строки 599–599

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712134"></a>

## cv::AgastFeatureDetector::getThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 600 · prototype

```
CV_WRAP int cv::AgastFeatureDetector::getThreshold() const
```

Явное объявление · строки 600–600

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712135"></a>

## cv::AgastFeatureDetector::setNonmaxSuppression

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 602 · prototype

```
CV_WRAP void cv::AgastFeatureDetector::setNonmaxSuppression(bool f)
```

Явное объявление · строки 602–602

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712136"></a>

## cv::AgastFeatureDetector::getNonmaxSuppression

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 603 · prototype

```
CV_WRAP bool cv::AgastFeatureDetector::getNonmaxSuppression() const
```

Явное объявление · строки 603–603

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712137"></a>

## cv::AgastFeatureDetector::setType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 605 · prototype

```
CV_WRAP void cv::AgastFeatureDetector::setType(AgastFeatureDetector::DetectorType type)
```

Явное объявление · строки 605–605

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712138"></a>

## cv::AgastFeatureDetector::getType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 606 · prototype

```
CV_WRAP AgastFeatureDetector::DetectorType cv::AgastFeatureDetector::getType() const
```

Явное объявление · строки 606–606

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712139"></a>

## cv::AgastFeatureDetector::getDefaultName

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 607 · prototype

```
CV_WRAP String cv::AgastFeatureDetector::getDefaultName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-712140"></a>

## cv::AGAST

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 611 · prototype

```
CV_EXPORTS void cv::AGAST(InputArray image,CV_OUT std::vector<KeyPoint> & keypoints,int threshold,bool nonmaxSuppression=true)
```

Комментарий исходника

```
@overload
```

<a id="sym-712141"></a>

## cv::AGAST

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 632 · prototype

```
CV_EXPORTS void cv::AGAST(InputArray image,CV_OUT std::vector<KeyPoint> & keypoints,int threshold,bool nonmaxSuppression,AgastFeatureDetector::DetectorType type)
```

Комментарий исходника

```
@brief Detects corners using the AGAST algorithm

@param image grayscale image where keypoints (corners) are detected.
@param keypoints keypoints detected on the image.
@param threshold threshold on difference between intensity of the central pixel and pixels of a
circle around this pixel.
@param nonmaxSuppression if true, non-maximum suppression is applied to detected corners
(keypoints).
@param type one of the four neighborhoods as defined in the paper:
AgastFeatureDetector::AGAST_5_8, AgastFeatureDetector::AGAST_7_12d,
AgastFeatureDetector::AGAST_7_12s, AgastFeatureDetector::OAST_9_16

For non-Intel platforms, there is a tree optimised variant of AGAST with same numerical results.
The 32-bit binary tree tables were generated automatically from original code using perl script.
The perl script and examples of tree generation are placed in features2d/doc folder.
Detects corners using the AGAST algorithm by @cite mair2010_agast .
```

<a id="sym-712142"></a>

## cv::GFTTDetector::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 640 · prototype

```
CV_WRAP Ptr<GFTTDetector> cv::GFTTDetector::create(int maxCorners=1000,double qualityLevel=0.01,double minDistance=1,int blockSize=3,bool useHarrisDetector=false,double k=0.04)
```

Реализация для этой записи пока не установлена.

<a id="sym-712143"></a>

## cv::GFTTDetector::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 642 · prototype

```
CV_WRAP Ptr<GFTTDetector> cv::GFTTDetector::create(int maxCorners,double qualityLevel,double minDistance,int blockSize,int gradiantSize,bool useHarrisDetector=false,double k=0.04)
```

Реализация для этой записи пока не установлена.

<a id="sym-712144"></a>

## cv::GFTTDetector::setMaxFeatures

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 644 · prototype

```
CV_WRAP void cv::GFTTDetector::setMaxFeatures(int maxFeatures)
```

Явное объявление · строки 644–644

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712145"></a>

## cv::GFTTDetector::getMaxFeatures

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 645 · prototype

```
CV_WRAP int cv::GFTTDetector::getMaxFeatures() const
```

Явное объявление · строки 645–645

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712146"></a>

## cv::GFTTDetector::setQualityLevel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 647 · prototype

```
CV_WRAP void cv::GFTTDetector::setQualityLevel(double qlevel)
```

Явное объявление · строки 647–647

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712147"></a>

## cv::GFTTDetector::getQualityLevel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 648 · prototype

```
CV_WRAP double cv::GFTTDetector::getQualityLevel() const
```

Явное объявление · строки 648–648

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712148"></a>

## cv::GFTTDetector::setMinDistance

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 650 · prototype

```
CV_WRAP void cv::GFTTDetector::setMinDistance(double minDistance)
```

Явное объявление · строки 650–650

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712149"></a>

## cv::GFTTDetector::getMinDistance

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 651 · prototype

```
CV_WRAP double cv::GFTTDetector::getMinDistance() const
```

Явное объявление · строки 651–651

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712150"></a>

## cv::GFTTDetector::setBlockSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 653 · prototype

```
CV_WRAP void cv::GFTTDetector::setBlockSize(int blockSize)
```

Явное объявление · строки 653–653

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712151"></a>

## cv::GFTTDetector::getBlockSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 654 · prototype

```
CV_WRAP int cv::GFTTDetector::getBlockSize() const
```

Явное объявление · строки 654–654

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712152"></a>

## cv::GFTTDetector::setHarrisDetector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 656 · prototype

```
CV_WRAP void cv::GFTTDetector::setHarrisDetector(bool val)
```

Явное объявление · строки 656–656

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712153"></a>

## cv::GFTTDetector::getHarrisDetector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 657 · prototype

```
CV_WRAP bool cv::GFTTDetector::getHarrisDetector() const
```

Явное объявление · строки 657–657

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712154"></a>

## cv::GFTTDetector::setK

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 659 · prototype

```
CV_WRAP void cv::GFTTDetector::setK(double k)
```

Явное объявление · строки 659–659

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712155"></a>

## cv::GFTTDetector::getK

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 660 · prototype

```
CV_WRAP double cv::GFTTDetector::getK() const
```

Явное объявление · строки 660–660

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712156"></a>

## cv::GFTTDetector::getDefaultName

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 661 · prototype

```
CV_WRAP String cv::GFTTDetector::getDefaultName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-712157"></a>

## cv::SimpleBlobDetector::Params::Params

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 700 · prototype

```
CV_WRAP cv::SimpleBlobDetector::Params::Params()
```

Реализация для этой записи пока не установлена.

<a id="sym-712158"></a>

## cv::SimpleBlobDetector::Params::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 722 · prototype

```
void cv::SimpleBlobDetector::Params::read(const FileNode & fn)
```

Реализация для этой записи пока не установлена.

<a id="sym-712159"></a>

## cv::SimpleBlobDetector::Params::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 723 · prototype

```
void cv::SimpleBlobDetector::Params::write(FileStorage & fs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-712160"></a>

## cv::SimpleBlobDetector::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 727 · prototype

```
CV_WRAP Ptr<SimpleBlobDetector> cv::SimpleBlobDetector::create(const SimpleBlobDetector::Params & parameters=SimpleBlobDetector::Params ())
```

Реализация для этой записи пока не установлена.

<a id="sym-712161"></a>

## cv::SimpleBlobDetector::getDefaultName

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 728 · prototype

```
CV_WRAP String cv::SimpleBlobDetector::getDefaultName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-712162"></a>

## cv::KAZE::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 763 · prototype

```
CV_WRAP Ptr<KAZE> cv::KAZE::create(bool extended=false,bool upright=false,float threshold=0.001f,int nOctaves=4,int nOctaveLayers=4,KAZE::DiffusivityType diffusivity=KAZE::DIFF_PM_G2)
```

Комментарий исходника

```
@brief The KAZE constructor

@param extended Set to enable extraction of extended (128-byte) descriptor.
@param upright Set to enable use of upright descriptors (non rotation-invariant).
@param threshold Detector response threshold to accept point
@param nOctaves Maximum octave evolution of the image
@param nOctaveLayers Default number of sublevels per scale level
@param diffusivity Diffusivity type. DIFF_PM_G1, DIFF_PM_G2, DIFF_WEICKERT or
DIFF_CHARBONNIER
```

<a id="sym-712163"></a>

## cv::KAZE::setExtended

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 768 · prototype

```
CV_WRAP void cv::KAZE::setExtended(bool extended)
```

Явное объявление · строки 768–768

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712164"></a>

## cv::KAZE::getExtended

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 769 · prototype

```
CV_WRAP bool cv::KAZE::getExtended() const
```

Явное объявление · строки 769–769

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712165"></a>

## cv::KAZE::setUpright

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 771 · prototype

```
CV_WRAP void cv::KAZE::setUpright(bool upright)
```

Явное объявление · строки 771–771

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712166"></a>

## cv::KAZE::getUpright

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 772 · prototype

```
CV_WRAP bool cv::KAZE::getUpright() const
```

Явное объявление · строки 772–772

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712167"></a>

## cv::KAZE::setThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 774 · prototype

```
CV_WRAP void cv::KAZE::setThreshold(double threshold)
```

Явное объявление · строки 774–774

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712168"></a>

## cv::KAZE::getThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 775 · prototype

```
CV_WRAP double cv::KAZE::getThreshold() const
```

Явное объявление · строки 775–775

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712169"></a>

## cv::KAZE::setNOctaves

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 777 · prototype

```
CV_WRAP void cv::KAZE::setNOctaves(int octaves)
```

Явное объявление · строки 777–777

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712170"></a>

## cv::KAZE::getNOctaves

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 778 · prototype

```
CV_WRAP int cv::KAZE::getNOctaves() const
```

Явное объявление · строки 778–778

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712171"></a>

## cv::KAZE::setNOctaveLayers

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 780 · prototype

```
CV_WRAP void cv::KAZE::setNOctaveLayers(int octaveLayers)
```

Явное объявление · строки 780–780

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712172"></a>

## cv::KAZE::getNOctaveLayers

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 781 · prototype

```
CV_WRAP int cv::KAZE::getNOctaveLayers() const
```

Явное объявление · строки 781–781

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712173"></a>

## cv::KAZE::setDiffusivity

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 783 · prototype

```
CV_WRAP void cv::KAZE::setDiffusivity(KAZE::DiffusivityType diff)
```

Явное объявление · строки 783–783

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712174"></a>

## cv::KAZE::getDiffusivity

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 784 · prototype

```
CV_WRAP KAZE::DiffusivityType cv::KAZE::getDiffusivity() const
```

Явное объявление · строки 784–784

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712175"></a>

## cv::KAZE::getDefaultName

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 785 · prototype

```
CV_WRAP String cv::KAZE::getDefaultName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-712176"></a>

## cv::AKAZE::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 828 · prototype

```
CV_WRAP Ptr<AKAZE> cv::AKAZE::create(AKAZE::DescriptorType descriptor_type=AKAZE::DESCRIPTOR_MLDB,int descriptor_size=0,int descriptor_channels=3,float threshold=0.001f,int nOctaves=4,int nOctaveLayers=4,KAZE::DiffusivityType diffusivity=KAZE::DIFF_PM_G2)
```

Комментарий исходника

```
@brief The AKAZE constructor

@param descriptor_type Type of the extracted descriptor: DESCRIPTOR_KAZE,
DESCRIPTOR_KAZE_UPRIGHT, DESCRIPTOR_MLDB or DESCRIPTOR_MLDB_UPRIGHT.
@param descriptor_size Size of the descriptor in bits. 0 -\> Full size
@param descriptor_channels Number of channels in the descriptor (1, 2, 3)
@param threshold Detector response threshold to accept point
@param nOctaves Maximum octave evolution of the image
@param nOctaveLayers Default number of sublevels per scale level
@param diffusivity Diffusivity type. DIFF_PM_G1, DIFF_PM_G2, DIFF_WEICKERT or
DIFF_CHARBONNIER
```

<a id="sym-712177"></a>

## cv::AKAZE::setDescriptorType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 833 · prototype

```
CV_WRAP void cv::AKAZE::setDescriptorType(AKAZE::DescriptorType dtype)
```

Явное объявление · строки 833–833

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712178"></a>

## cv::AKAZE::getDescriptorType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 834 · prototype

```
CV_WRAP AKAZE::DescriptorType cv::AKAZE::getDescriptorType() const
```

Явное объявление · строки 834–834

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712179"></a>

## cv::AKAZE::setDescriptorSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 836 · prototype

```
CV_WRAP void cv::AKAZE::setDescriptorSize(int dsize)
```

Явное объявление · строки 836–836

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712180"></a>

## cv::AKAZE::getDescriptorSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 837 · prototype

```
CV_WRAP int cv::AKAZE::getDescriptorSize() const
```

Явное объявление · строки 837–837

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712181"></a>

## cv::AKAZE::setDescriptorChannels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 839 · prototype

```
CV_WRAP void cv::AKAZE::setDescriptorChannels(int dch)
```

Явное объявление · строки 839–839

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712182"></a>

## cv::AKAZE::getDescriptorChannels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 840 · prototype

```
CV_WRAP int cv::AKAZE::getDescriptorChannels() const
```

Явное объявление · строки 840–840

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712183"></a>

## cv::AKAZE::setThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 842 · prototype

```
CV_WRAP void cv::AKAZE::setThreshold(double threshold)
```

Явное объявление · строки 842–842

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712184"></a>

## cv::AKAZE::getThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 843 · prototype

```
CV_WRAP double cv::AKAZE::getThreshold() const
```

Явное объявление · строки 843–843

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712185"></a>

## cv::AKAZE::setNOctaves

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 845 · prototype

```
CV_WRAP void cv::AKAZE::setNOctaves(int octaves)
```

Явное объявление · строки 845–845

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712186"></a>

## cv::AKAZE::getNOctaves

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 846 · prototype

```
CV_WRAP int cv::AKAZE::getNOctaves() const
```

Явное объявление · строки 846–846

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712187"></a>

## cv::AKAZE::setNOctaveLayers

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 848 · prototype

```
CV_WRAP void cv::AKAZE::setNOctaveLayers(int octaveLayers)
```

Явное объявление · строки 848–848

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712188"></a>

## cv::AKAZE::getNOctaveLayers

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 849 · prototype

```
CV_WRAP int cv::AKAZE::getNOctaveLayers() const
```

Явное объявление · строки 849–849

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712189"></a>

## cv::AKAZE::setDiffusivity

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 851 · prototype

```
CV_WRAP void cv::AKAZE::setDiffusivity(KAZE::DiffusivityType diff)
```

Явное объявление · строки 851–851

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712190"></a>

## cv::AKAZE::getDiffusivity

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 852 · prototype

```
CV_WRAP KAZE::DiffusivityType cv::AKAZE::getDiffusivity() const
```

Явное объявление · строки 852–852

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712191"></a>

## cv::AKAZE::getDefaultName

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 853 · prototype

```
CV_WRAP String cv::AKAZE::getDefaultName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-712192"></a>

## cv::SL2::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 883 · function

```
ResultType cv::SL2::operator ()(const T * a,const T * b,int size) const
```

AST · строки 883–886

```
885 Возвращает normL2Sqr<ValueType, ResultType>(a, b, size)
```

<a id="sym-712193"></a>

## cv::L2::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 899 · function

```
ResultType cv::L2::operator ()(const T * a,const T * b,int size) const
```

AST · строки 899–902

```
901 Возвращает (ResultType)std::sqrt((double)normL2Sqr<ValueType, ResultType>(a, b, size))
```

<a id="sym-712194"></a>

## cv::L1::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 915 · function

```
ResultType cv::L1::operator ()(const T * a,const T * b,int size) const
```

AST · строки 915–918

```
917 Возвращает normL1<ValueType, ResultType>(a, b, size)
```

<a id="sym-712195"></a>

## cv::DescriptorMatcher::~DescriptorMatcher

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 946 · prototype

```
cv::DescriptorMatcher::~DescriptorMatcher()
```

Реализация для этой записи пока не установлена.

<a id="sym-712196"></a>

## cv::DescriptorMatcher::add

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 956 · prototype

```
CV_WRAP void cv::DescriptorMatcher::add(InputArrayOfArrays descriptors)
```

Комментарий исходника

```
@brief Adds descriptors to train a CPU(trainDescCollectionis) or GPU(utrainDescCollectionis) descriptor
collection.

If the collection is not empty, the new descriptors are added to existing train descriptors.

@param descriptors Descriptors to add. Each descriptors[i] is a set of descriptors from the same
train image.
```

<a id="sym-712197"></a>

## cv::DescriptorMatcher::getTrainDescriptors

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 960 · prototype

```
CV_WRAP const std::vector<Mat> & cv::DescriptorMatcher::getTrainDescriptors() const
```

Комментарий исходника

```
@brief Returns a constant link to the train descriptor collection trainDescCollection .
```

<a id="sym-712198"></a>

## cv::DescriptorMatcher::clear

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 964 · prototype

```
CV_WRAP void cv::DescriptorMatcher::clear()
```

Комментарий исходника

```
@brief Clears the train descriptor collections.
```

<a id="sym-712199"></a>

## cv::DescriptorMatcher::empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 968 · prototype

```
CV_WRAP bool cv::DescriptorMatcher::empty() const
```

Комментарий исходника

```
@brief Returns true if there are no train descriptors in the both collections.
```

<a id="sym-712200"></a>

## cv::DescriptorMatcher::isMaskSupported

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 972 · prototype

```
CV_WRAP bool cv::DescriptorMatcher::isMaskSupported() const
```

Явное объявление · строки 972–972

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712201"></a>

## cv::DescriptorMatcher::train

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 981 · prototype

```
CV_WRAP void cv::DescriptorMatcher::train()
```

Комментарий исходника

```
@brief Trains a descriptor matcher

Trains a descriptor matcher (for example, the flann index). In all methods to match, the method
train() is run every time before matching. Some descriptor matchers (for example, BruteForceMatcher)
have an empty implementation of this method. Other matchers really train their inner structures (for
example, FlannBasedMatcher trains flann::Index ).
```

<a id="sym-712202"></a>

## cv::DescriptorMatcher::match

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 999 · prototype

```
CV_WRAP void cv::DescriptorMatcher::match(InputArray queryDescriptors,InputArray trainDescriptors,CV_OUT std::vector<DMatch> & matches,InputArray mask=noArray ()) const
```

Комментарий исходника

```
@brief Finds the best match for each descriptor from a query set.

@param queryDescriptors Query set of descriptors.
@param trainDescriptors Train set of descriptors. This set is not added to the train descriptors
collection stored in the class object.
@param matches Matches. If a query descriptor is masked out in mask , no match is added for this
descriptor. So, matches size may be smaller than the query descriptors count.
@param mask Mask specifying permissible matches between an input query and train matrices of
descriptors.

In the first variant of this method, the train descriptors are passed as an input argument. In the
second variant of the method, train descriptors collection that was set by DescriptorMatcher::add is
used. Optional mask (or masks) can be passed to specify which query and training descriptors can be
matched. Namely, queryDescriptors[i] can be matched with trainDescriptors[j] only if
mask.at\<uchar\>(i,j) is non-zero.
```

<a id="sym-712203"></a>

## cv::DescriptorMatcher::knnMatch

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1020 · prototype

```
CV_WRAP void cv::DescriptorMatcher::knnMatch(InputArray queryDescriptors,InputArray trainDescriptors,CV_OUT std::vector<std::vector<DMatch>> & matches,int k,InputArray mask=noArray (),bool compactResult=false) const
```

Комментарий исходника

```
@brief Finds the k best matches for each descriptor from a query set.

@param queryDescriptors Query set of descriptors.
@param trainDescriptors Train set of descriptors. This set is not added to the train descriptors
collection stored in the class object.
@param mask Mask specifying permissible matches between an input query and train matrices of
descriptors.
@param matches Matches. Each matches[i] is k or less matches for the same query descriptor.
@param k Count of best matches found per each query descriptor or less if a query descriptor has
less than k possible matches in total.
@param compactResult Parameter used when the mask (or masks) is not empty. If compactResult is
false, the matches vector has the same size as queryDescriptors rows. If compactResult is true,
the matches vector does not contain matches for fully masked-out query descriptors.

These extended variants of DescriptorMatcher::match methods find several best matches for each query
descriptor. The matches are returned in the distance increasing order. See DescriptorMatcher::match
for the details about query and train descriptors.
```

<a id="sym-712204"></a>

## cv::DescriptorMatcher::radiusMatch

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1043 · prototype

```
CV_WRAP void cv::DescriptorMatcher::radiusMatch(InputArray queryDescriptors,InputArray trainDescriptors,CV_OUT std::vector<std::vector<DMatch>> & matches,float maxDistance,InputArray mask=noArray (),bool compactResult=false) const
```

Комментарий исходника

```
@brief For each query descriptor, finds the training descriptors not farther than the specified distance.

@param queryDescriptors Query set of descriptors.
@param trainDescriptors Train set of descriptors. This set is not added to the train descriptors
collection stored in the class object.
@param matches Found matches.
@param compactResult Parameter used when the mask (or masks) is not empty. If compactResult is
false, the matches vector has the same size as queryDescriptors rows. If compactResult is true,
the matches vector does not contain matches for fully masked-out query descriptors.
@param maxDistance Threshold for the distance between matched descriptors. Distance means here
metric distance (e.g. Hamming distance), not the distance between coordinates (which is measured
in Pixels)!
@param mask Mask specifying permissible matches between an input query and train matrices of
descriptors.

For each query descriptor, the methods find such training descriptors that the distance between the
query descriptor and the training descriptor is equal or smaller than maxDistance. Found matches are
returned in the distance increasing order.
```

<a id="sym-712205"></a>

## cv::DescriptorMatcher::match

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1054 · prototype

```
CV_WRAP void cv::DescriptorMatcher::match(InputArray queryDescriptors,CV_OUT std::vector<DMatch> & matches,InputArrayOfArrays masks=noArray ())
```

Комментарий исходника

```
@overload
@param queryDescriptors Query set of descriptors.
@param matches Matches. If a query descriptor is masked out in mask , no match is added for this
descriptor. So, matches size may be smaller than the query descriptors count.
@param masks Set of masks. Each masks[i] specifies permissible matches between the input query
descriptors and stored train descriptors from the i-th image trainDescCollection[i].
```

<a id="sym-712206"></a>

## cv::DescriptorMatcher::knnMatch

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1067 · prototype

```
CV_WRAP void cv::DescriptorMatcher::knnMatch(InputArray queryDescriptors,CV_OUT std::vector<std::vector<DMatch>> & matches,int k,InputArrayOfArrays masks=noArray (),bool compactResult=false)
```

Комментарий исходника

```
@overload
@param queryDescriptors Query set of descriptors.
@param matches Matches. Each matches[i] is k or less matches for the same query descriptor.
@param k Count of best matches found per each query descriptor or less if a query descriptor has
less than k possible matches in total.
@param masks Set of masks. Each masks[i] specifies permissible matches between the input query
descriptors and stored train descriptors from the i-th image trainDescCollection[i].
@param compactResult Parameter used when the mask (or masks) is not empty. If compactResult is
false, the matches vector has the same size as queryDescriptors rows. If compactResult is true,
the matches vector does not contain matches for fully masked-out query descriptors.
```

<a id="sym-712207"></a>

## cv::DescriptorMatcher::radiusMatch

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1081 · prototype

```
CV_WRAP void cv::DescriptorMatcher::radiusMatch(InputArray queryDescriptors,CV_OUT std::vector<std::vector<DMatch>> & matches,float maxDistance,InputArrayOfArrays masks=noArray (),bool compactResult=false)
```

Комментарий исходника

```
@overload
@param queryDescriptors Query set of descriptors.
@param matches Found matches.
@param maxDistance Threshold for the distance between matched descriptors. Distance means here
metric distance (e.g. Hamming distance), not the distance between coordinates (which is measured
in Pixels)!
@param masks Set of masks. Each masks[i] specifies permissible matches between the input query
descriptors and stored train descriptors from the i-th image trainDescCollection[i].
@param compactResult Parameter used when the mask (or masks) is not empty. If compactResult is
false, the matches vector has the same size as queryDescriptors rows. If compactResult is true,
the matches vector does not contain matches for fully masked-out query descriptors.
```

<a id="sym-712208"></a>

## cv::DescriptorMatcher::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1085 · function

```
CV_WRAP void cv::DescriptorMatcher::write(const String & fileName) const
```

AST · строки 1085–1089

```
1087 Объявляет — FileStorage fs(fileName, FileStorage::WRITE);
1088 Вызывает write(fs)
```

<a id="sym-712209"></a>

## cv::DescriptorMatcher::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1091 · function

```
CV_WRAP void cv::DescriptorMatcher::read(const String & fileName)
```

AST · строки 1091–1095

```
1093 Объявляет — FileStorage fs(fileName, FileStorage::READ);
1094 Вызывает read(fs.root())
```

<a id="sym-712210"></a>

## cv::DescriptorMatcher::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1098 · prototype

```
CV_WRAP void cv::DescriptorMatcher::read(const FileNode &)
```

Комментарий исходника

```
Reads matcher object from a file node
see corresponding cv::Algorithm method
```

<a id="sym-712211"></a>

## cv::DescriptorMatcher::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1100 · prototype

```
void cv::DescriptorMatcher::write(FileStorage &) const
```

Комментарий исходника

```
Writes matcher object to a file storage
```

<a id="sym-712212"></a>

## cv::DescriptorMatcher::clone

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1108 · prototype

```
CV_WRAP CV_NODISCARD_STD Ptr<DescriptorMatcher> cv::DescriptorMatcher::clone(bool emptyTrainData=false) const
```

Явное объявление · строки 1108–1108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712213"></a>

## cv::DescriptorMatcher::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1121 · prototype

```
CV_WRAP Ptr<DescriptorMatcher> cv::DescriptorMatcher::create(const String & descriptorMatcherType)
```

Комментарий исходника

```
@brief Creates a descriptor matcher of a given type with the default parameters (using default
constructor).

@param descriptorMatcherType Descriptor matcher type. Now the following matcher types are
supported:
-   `BruteForce` (it uses L2 )
-   `BruteForce-L1`
-   `BruteForce-Hamming`
-   `BruteForce-Hamming(2)`
-   `FlannBased`
```

<a id="sym-712214"></a>

## cv::DescriptorMatcher::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1123 · prototype

```
CV_WRAP Ptr<DescriptorMatcher> cv::DescriptorMatcher::create(const DescriptorMatcher::MatcherType & matcherType)
```

Реализация для этой записи пока не установлена.

<a id="sym-712215"></a>

## cv::DescriptorMatcher::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1127 · function

```
CV_WRAP void cv::DescriptorMatcher::write(const Ptr<FileStorage> & fs,const String & name=String ()) const
```

Передаёт управление Algorithm::write с аргументами fs, name. Сам вызов записан как отдельная инструкция.

AST · строки 1127–1127

```
1127 Вызывает Algorithm::write(fs, name)
```

<a id="sym-712216"></a>

## cv::DescriptorMatcher::DescriptorCollection::DescriptorCollection

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1137 · prototype

```
cv::DescriptorMatcher::DescriptorCollection::DescriptorCollection()
```

Вхождение вызова · строки 1137–1137

```
1137 В теле другой функции вызывается DescriptorCollection(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-712217"></a>

## cv::DescriptorMatcher::DescriptorCollection::DescriptorCollection

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1138 · prototype

```
cv::DescriptorMatcher::DescriptorCollection::DescriptorCollection(const DescriptorCollection & collection)
```

Реализация для этой записи пока не установлена.

<a id="sym-712218"></a>

## cv::DescriptorMatcher::DescriptorCollection::~DescriptorCollection

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1139 · prototype

```
cv::DescriptorMatcher::DescriptorCollection::~DescriptorCollection()
```

Реализация для этой записи пока не установлена.

<a id="sym-712219"></a>

## cv::DescriptorMatcher::DescriptorCollection::set

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1142 · prototype

```
void cv::DescriptorMatcher::DescriptorCollection::set(const std::vector<Mat> & descriptors)
```

Комментарий исходника

```
Vector of matrices "descriptors" will be merged to one matrix "mergedDescriptors" here.
```

<a id="sym-712220"></a>

## cv::DescriptorMatcher::DescriptorCollection::clear

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1143 · prototype

```
void cv::DescriptorMatcher::DescriptorCollection::clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-712221"></a>

## cv::DescriptorMatcher::DescriptorCollection::getDescriptors

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1145 · prototype

```
const Mat & cv::DescriptorMatcher::DescriptorCollection::getDescriptors() const
```

Реализация для этой записи пока не установлена.

<a id="sym-712222"></a>

## cv::DescriptorMatcher::DescriptorCollection::getDescriptor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1146 · prototype

```
const Mat cv::DescriptorMatcher::DescriptorCollection::getDescriptor(int imgIdx,int localDescIdx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-712223"></a>

## cv::DescriptorMatcher::DescriptorCollection::getDescriptor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1147 · prototype

```
const Mat cv::DescriptorMatcher::DescriptorCollection::getDescriptor(int globalDescIdx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-712224"></a>

## cv::DescriptorMatcher::DescriptorCollection::getLocalIdx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1148 · prototype

```
void cv::DescriptorMatcher::DescriptorCollection::getLocalIdx(int globalDescIdx,int & imgIdx,int & localDescIdx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-712225"></a>

## cv::DescriptorMatcher::DescriptorCollection::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1150 · prototype

```
int cv::DescriptorMatcher::DescriptorCollection::size() const
```

Реализация для этой записи пока не установлена.

<a id="sym-712226"></a>

## cv::DescriptorMatcher::knnMatchImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1160 · prototype

```
void cv::DescriptorMatcher::knnMatchImpl(InputArray queryDescriptors,std::vector<std::vector<DMatch>> & matches,int k,InputArrayOfArrays masks=noArray (),bool compactResult=false)
```

Явное объявление · строки 1160–1160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712227"></a>

## cv::DescriptorMatcher::radiusMatchImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1162 · prototype

```
void cv::DescriptorMatcher::radiusMatchImpl(InputArray queryDescriptors,std::vector<std::vector<DMatch>> & matches,float maxDistance,InputArrayOfArrays masks=noArray (),bool compactResult=false)
```

Явное объявление · строки 1162–1162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712228"></a>

## cv::DescriptorMatcher::isPossibleMatch

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1165 · prototype

```
bool cv::DescriptorMatcher::isPossibleMatch(InputArray mask,int queryIdx,int trainIdx)
```

Реализация для этой записи пока не установлена.

<a id="sym-712229"></a>

## cv::DescriptorMatcher::isMaskedOut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1166 · prototype

```
bool cv::DescriptorMatcher::isMaskedOut(InputArrayOfArrays masks,int queryIdx)
```

Реализация для этой записи пока не установлена.

<a id="sym-712230"></a>

## cv::DescriptorMatcher::clone_op

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1168 · function

```
CV_NODISCARD_STD Mat cv::DescriptorMatcher::clone_op(Mat m)
```

Возвращает результат m.clone без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1168–1168

```
1168 Возвращает m.clone()
```

<a id="sym-712231"></a>

## cv::DescriptorMatcher::checkMasks

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1169 · prototype

```
void cv::DescriptorMatcher::checkMasks(InputArrayOfArrays masks,int queryDescriptorsCount) const
```

Реализация для этой записи пока не установлена.

<a id="sym-712232"></a>

## cv::BFMatcher::BFMatcher

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1189 · prototype

```
CV_WRAP cv::BFMatcher::BFMatcher(int normType=NORM_L2,bool crossCheck=false)
```

Комментарий исходника

```
@brief Brute-force matcher constructor (obsolete). Please use BFMatcher.create()
```

<a id="sym-712233"></a>

## cv::BFMatcher::~BFMatcher

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1191 · function

```
cv::BFMatcher::~BFMatcher()
```

AST · строки 1191–1191

```
1191 Пустое тело функции.
```

<a id="sym-712234"></a>

## cv::BFMatcher::isMaskSupported

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1193 · function

```
bool cv::BFMatcher::isMaskSupported() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1193–1193

```
1193 Возвращает true
```

<a id="sym-712235"></a>

## cv::BFMatcher::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1207 · prototype

```
CV_WRAP Ptr<BFMatcher> cv::BFMatcher::create(int normType=NORM_L2,bool crossCheck=false)
```

Комментарий исходника

```
@brief Brute-force matcher create method.
@param normType One of NORM_L1, NORM_L2, NORM_HAMMING, NORM_HAMMING2. L1 and L2 norms are
preferable choices for SIFT and SURF descriptors, NORM_HAMMING should be used with ORB, BRISK and
BRIEF, NORM_HAMMING2 should be used with ORB when WTA_K==3 or 4 (see ORB::ORB constructor
description).
@param crossCheck If it is false, this is will be default BFMatcher behaviour when it finds the k
nearest neighbors for each query descriptor. If crossCheck==true, then the knnMatch() method with
k=1 will only return pairs (i,j) such that for i-th query descriptor the j-th descriptor in the
matcher's collection is the nearest and vice versa, i.e. the BFMatcher will only return consistent
pairs. Such technique usually produces best results with minimal number of outliers when there are
enough matches. This is alternative to the ratio test, used by D. Lowe in SIFT paper.
```

<a id="sym-712236"></a>

## cv::BFMatcher::clone

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1209 · prototype

```
CV_NODISCARD_STD Ptr<DescriptorMatcher> cv::BFMatcher::clone(bool emptyTrainData=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-712237"></a>

## cv::BFMatcher::knnMatchImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1211 · prototype

```
void cv::BFMatcher::knnMatchImpl(InputArray queryDescriptors,std::vector<std::vector<DMatch>> & matches,int k,InputArrayOfArrays masks=noArray (),bool compactResult=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-712238"></a>

## cv::BFMatcher::radiusMatchImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1213 · prototype

```
void cv::BFMatcher::radiusMatchImpl(InputArray queryDescriptors,std::vector<std::vector<DMatch>> & matches,float maxDistance,InputArrayOfArrays masks=noArray (),bool compactResult=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-712239"></a>

## cv::FlannBasedMatcher::FlannBasedMatcher

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1232 · prototype

```
CV_WRAP cv::FlannBasedMatcher::FlannBasedMatcher(const Ptr<flann::IndexParams> & indexParams=makePtr<flann::KDTreeIndexParams> (),const Ptr<flann::SearchParams> & searchParams=makePtr<flann::SearchParams> ())
```

Реализация для этой записи пока не установлена.

<a id="sym-712240"></a>

## cv::FlannBasedMatcher::add

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1235 · prototype

```
void cv::FlannBasedMatcher::add(InputArrayOfArrays descriptors)
```

Реализация для этой записи пока не установлена.

<a id="sym-712241"></a>

## cv::FlannBasedMatcher::clear

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1236 · prototype

```
void cv::FlannBasedMatcher::clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-712242"></a>

## cv::FlannBasedMatcher::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1239 · prototype

```
void cv::FlannBasedMatcher::read(const FileNode &)
```

Комментарий исходника

```
Reads matcher object from a file node
```

<a id="sym-712243"></a>

## cv::FlannBasedMatcher::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1241 · prototype

```
void cv::FlannBasedMatcher::write(FileStorage &) const
```

Комментарий исходника

```
Writes matcher object to a file storage
```

<a id="sym-712244"></a>

## cv::FlannBasedMatcher::train

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1243 · prototype

```
void cv::FlannBasedMatcher::train()
```

Реализация для этой записи пока не установлена.

<a id="sym-712245"></a>

## cv::FlannBasedMatcher::isMaskSupported

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1244 · prototype

```
bool cv::FlannBasedMatcher::isMaskSupported() const
```

Реализация для этой записи пока не установлена.

<a id="sym-712246"></a>

## cv::FlannBasedMatcher::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1246 · prototype

```
CV_WRAP Ptr<FlannBasedMatcher> cv::FlannBasedMatcher::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-712247"></a>

## cv::FlannBasedMatcher::clone

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1248 · prototype

```
CV_NODISCARD_STD Ptr<DescriptorMatcher> cv::FlannBasedMatcher::clone(bool emptyTrainData=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-712248"></a>

## cv::FlannBasedMatcher::convertToDMatches

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1250 · prototype

```
void cv::FlannBasedMatcher::convertToDMatches(const DescriptorCollection & descriptors,const Mat & indices,const Mat & distances,std::vector<std::vector<DMatch>> & matches)
```

Реализация для этой записи пока не установлена.

<a id="sym-712249"></a>

## cv::FlannBasedMatcher::knnMatchImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1254 · prototype

```
void cv::FlannBasedMatcher::knnMatchImpl(InputArray queryDescriptors,std::vector<std::vector<DMatch>> & matches,int k,InputArrayOfArrays masks=noArray (),bool compactResult=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-712250"></a>

## cv::FlannBasedMatcher::radiusMatchImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1256 · prototype

```
void cv::FlannBasedMatcher::radiusMatchImpl(InputArray queryDescriptors,std::vector<std::vector<DMatch>> & matches,float maxDistance,InputArrayOfArrays masks=noArray (),bool compactResult=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-712251"></a>

## cv::CV_ENUM_FLAGS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1291 · prototype

```
cv::CV_ENUM_FLAGS(DrawMatchesFlags)
```

[Одноимённые определения макроса](macros.md#macro-205)

<a id="sym-712252"></a>

## cv::drawMatches

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1333 · prototype

```
CV_EXPORTS_W void cv::drawMatches(InputArray img1,const std::vector<KeyPoint> & keypoints1,InputArray img2,const std::vector<KeyPoint> & keypoints2,const std::vector<DMatch> & matches1to2,InputOutputArray outImg,const Scalar & matchColor=Scalar::all (-1),const Scalar & singlePointColor=Scalar::all (-1),const std::vector<char> & matchesMask=std::vector<char> (),DrawMatchesFlags flags=DrawMatchesFlags::DEFAULT)
```

Комментарий исходника

```
@brief Draws the found matches of keypoints from two images.

@param img1 First source image.
@param keypoints1 Keypoints from the first source image.
@param img2 Second source image.
@param keypoints2 Keypoints from the second source image.
@param matches1to2 Matches from the first image to the second one, which means that keypoints1[i]
has a corresponding point in keypoints2[matches[i]] .
@param outImg Output image. Its content depends on the flags value defining what is drawn in the
output image. See possible flags bit values below.
@param matchColor Color of matches (lines and connected keypoints). If matchColor==Scalar::all(-1)
, the color is generated randomly.
@param singlePointColor Color of single keypoints (circles), which means that keypoints do not
have the matches. If singlePointColor==Scalar::all(-1) , the color is generated randomly.
@param matchesMask Mask determining which matches are drawn. If the mask is empty, all matches are
drawn.
@param flags Flags setting drawing features. Possible flags bit values are defined by
DrawMatchesFlags.

This function draws matches of keypoints from two images in the output image. Match is a line
connecting two keypoints (circles). See cv::DrawMatchesFlags.
```

<a id="sym-712253"></a>

## cv::drawMatches

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1340 · prototype

```
CV_EXPORTS_W void cv::drawMatches(InputArray img1,const std::vector<KeyPoint> & keypoints1,InputArray img2,const std::vector<KeyPoint> & keypoints2,const std::vector<DMatch> & matches1to2,InputOutputArray outImg,const int matchesThickness,const Scalar & matchColor=Scalar::all (-1),const Scalar & singlePointColor=Scalar::all (-1),const std::vector<char> & matchesMask=std::vector<char> (),DrawMatchesFlags flags=DrawMatchesFlags::DEFAULT)
```

Комментарий исходника

```
@overload
```

<a id="sym-712254"></a>

## cv::CV_EXPORTS_AS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1347 · prototype

```
cv::CV_EXPORTS_AS(drawMatchesKnn)
```

[Одноимённые определения макроса](macros.md#macro-206)

<a id="sym-712255"></a>

## cv::evaluateFeatureDetector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1359 · prototype

```
CV_EXPORTS void cv::evaluateFeatureDetector(const Mat & img1,const Mat & img2,const Mat & H1to2,std::vector<KeyPoint> * keypoints1,std::vector<KeyPoint> * keypoints2,float & repeatability,int & correspCount,const Ptr<FeatureDetector> & fdetector=Ptr<FeatureDetector> ())
```

Реализация для этой записи пока не установлена.

<a id="sym-712256"></a>

## cv::computeRecallPrecisionCurve

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1364 · prototype

```
CV_EXPORTS void cv::computeRecallPrecisionCurve(const std::vector<std::vector<DMatch>> & matches1to2,const std::vector<std::vector<uchar>> & correctMatches1to2Mask,std::vector<Point2f> & recallPrecisionCurve)
```

Реализация для этой записи пока не установлена.

<a id="sym-712257"></a>

## cv::getRecall

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1368 · prototype

```
CV_EXPORTS float cv::getRecall(const std::vector<Point2f> & recallPrecisionCurve,float l_precision)
```

Реализация для этой записи пока не установлена.

<a id="sym-712258"></a>

## cv::getNearestPoint

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1369 · prototype

```
CV_EXPORTS int cv::getNearestPoint(const std::vector<Point2f> & recallPrecisionCurve,float l_precision)
```

Реализация для этой записи пока не установлена.

<a id="sym-712259"></a>

## cv::BOWTrainer::BOWTrainer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1386 · prototype

```
cv::BOWTrainer::BOWTrainer()
```

Вхождение вызова · строки 1386–1386

```
1386 В теле другой функции вызывается BOWTrainer(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-712260"></a>

## cv::BOWTrainer::~BOWTrainer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1387 · prototype

```
cv::BOWTrainer::~BOWTrainer()
```

Реализация для этой записи пока не установлена.

<a id="sym-712261"></a>

## cv::BOWTrainer::add

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1396 · prototype

```
CV_WRAP void cv::BOWTrainer::add(const Mat & descriptors)
```

Комментарий исходника

```
@brief Adds descriptors to a training set.

@param descriptors Descriptors to add to a training set. Each row of the descriptors matrix is a
descriptor.

The training set is clustered using clustermethod to construct the vocabulary.
```

<a id="sym-712262"></a>

## cv::BOWTrainer::getDescriptors

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1400 · prototype

```
CV_WRAP const std::vector<Mat> & cv::BOWTrainer::getDescriptors() const
```

Комментарий исходника

```
@brief Returns a training set of descriptors.
```

<a id="sym-712263"></a>

## cv::BOWTrainer::descriptorsCount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1404 · prototype

```
CV_WRAP int cv::BOWTrainer::descriptorsCount() const
```

Комментарий исходника

```
@brief Returns the count of all descriptors stored in the training set.
```

<a id="sym-712264"></a>

## cv::BOWTrainer::clear

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1406 · prototype

```
CV_WRAP void cv::BOWTrainer::clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-712265"></a>

## cv::BOWTrainer::cluster

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1409 · prototype

```
CV_WRAP Mat cv::BOWTrainer::cluster() const
```

Явное объявление · строки 1409–1409

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712266"></a>

## cv::BOWTrainer::cluster

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1420 · prototype

```
CV_WRAP Mat cv::BOWTrainer::cluster(const Mat & descriptors) const
```

Явное объявление · строки 1420–1420

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712267"></a>

## cv::BOWKMeansTrainer::BOWKMeansTrainer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1436 · prototype

```
CV_WRAP cv::BOWKMeansTrainer::BOWKMeansTrainer(int clusterCount,const TermCriteria & termcrit=TermCriteria (),int attempts=3,int flags=KMEANS_PP_CENTERS)
```

Комментарий исходника

```
@brief The constructor.

@see cv::kmeans
```

<a id="sym-712268"></a>

## cv::BOWKMeansTrainer::~BOWKMeansTrainer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1438 · prototype

```
cv::BOWKMeansTrainer::~BOWKMeansTrainer()
```

Реализация для этой записи пока не установлена.

<a id="sym-712269"></a>

## cv::BOWKMeansTrainer::cluster

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1441 · prototype

```
CV_WRAP Mat cv::BOWKMeansTrainer::cluster() const
```

Комментарий исходника

```
Returns trained vocabulary (i.e. cluster centers).
```

<a id="sym-712270"></a>

## cv::BOWKMeansTrainer::cluster

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1442 · prototype

```
CV_WRAP Mat cv::BOWKMeansTrainer::cluster(const Mat & descriptors) const
```

Реализация для этой записи пока не установлена.

<a id="sym-712271"></a>

## cv::BOWImgDescriptorExtractor::BOWImgDescriptorExtractor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1472 · prototype

```
CV_WRAP cv::BOWImgDescriptorExtractor::BOWImgDescriptorExtractor(const Ptr<DescriptorExtractor> & dextractor,const Ptr<DescriptorMatcher> & dmatcher)
```

Комментарий исходника

```
@brief The constructor.

@param dextractor Descriptor extractor that is used to compute descriptors for an input image and
its keypoints.
@param dmatcher Descriptor matcher that is used to find the nearest word of the trained vocabulary
for each keypoint descriptor of the image.
```

<a id="sym-712272"></a>

## cv::BOWImgDescriptorExtractor::BOWImgDescriptorExtractor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1475 · prototype

```
cv::BOWImgDescriptorExtractor::BOWImgDescriptorExtractor(const Ptr<DescriptorMatcher> & dmatcher)
```

Комментарий исходника

```
@overload
```

<a id="sym-712273"></a>

## cv::BOWImgDescriptorExtractor::~BOWImgDescriptorExtractor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1476 · prototype

```
cv::BOWImgDescriptorExtractor::~BOWImgDescriptorExtractor()
```

Реализация для этой записи пока не установлена.

<a id="sym-712274"></a>

## cv::BOWImgDescriptorExtractor::setVocabulary

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1483 · prototype

```
CV_WRAP void cv::BOWImgDescriptorExtractor::setVocabulary(const Mat & vocabulary)
```

Комментарий исходника

```
@brief Sets a visual vocabulary.

@param vocabulary Vocabulary (can be trained using the inheritor of BOWTrainer ). Each row of the
vocabulary is a visual word (cluster center).
```

<a id="sym-712275"></a>

## cv::BOWImgDescriptorExtractor::getVocabulary

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1487 · prototype

```
CV_WRAP const Mat & cv::BOWImgDescriptorExtractor::getVocabulary() const
```

Комментарий исходника

```
@brief Returns the set vocabulary.
```

<a id="sym-712276"></a>

## cv::BOWImgDescriptorExtractor::compute

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1499 · prototype

```
void cv::BOWImgDescriptorExtractor::compute(InputArray image,std::vector<KeyPoint> & keypoints,OutputArray imgDescriptor,std::vector<std::vector<int>> * pointIdxsOfClusters=0,Mat * descriptors=0)
```

Комментарий исходника

```
@brief Computes an image descriptor using the set visual vocabulary.

@param image Image, for which the descriptor is computed.
@param keypoints Keypoints detected in the input image.
@param imgDescriptor Computed output image descriptor.
@param pointIdxsOfClusters Indices of keypoints that belong to the cluster. This means that
pointIdxsOfClusters[i] are keypoint indices that belong to the i -th cluster (word of vocabulary)
returned if it is non-zero.
@param descriptors Descriptors of the image keypoints that are returned if they are non-zero.
```

<a id="sym-712277"></a>

## cv::BOWImgDescriptorExtractor::compute

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1508 · prototype

```
void cv::BOWImgDescriptorExtractor::compute(InputArray keypointDescriptors,OutputArray imgDescriptor,std::vector<std::vector<int>> * pointIdxsOfClusters=0)
```

Комментарий исходника

```
@overload
@param keypointDescriptors Computed descriptors to match with vocabulary.
@param imgDescriptor Computed output image descriptor.
@param pointIdxsOfClusters Indices of keypoints that belong to the cluster. This means that
pointIdxsOfClusters[i] are keypoint indices that belong to the i -th cluster (word of vocabulary)
returned if it is non-zero.
```

<a id="sym-712278"></a>

## cv::BOWImgDescriptorExtractor::CV_WRAP_AS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1512 · function

```
cv::BOWImgDescriptorExtractor::CV_WRAP_AS(compute)
```

Передаёт управление compute с аргументами image,keypoints,imgDescriptor. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1512–1513

```
1513 Вызывает compute(image,keypoints,imgDescriptor)
```

<a id="sym-712279"></a>

## cv::BOWImgDescriptorExtractor::descriptorSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1517 · prototype

```
CV_WRAP int cv::BOWImgDescriptorExtractor::descriptorSize() const
```

Комментарий исходника

```
@brief Returns an image descriptor size if the vocabulary is set. Otherwise, it returns 0.
```

<a id="sym-712280"></a>

## cv::BOWImgDescriptorExtractor::descriptorType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/features2d.hpp, строка 1521 · prototype

```
CV_WRAP int cv::BOWImgDescriptorExtractor::descriptorType() const
```

Комментарий исходника

```
@brief Returns an image descriptor type.
```

<a id="sym-712281"></a>

## cvflann::flann_distance_type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann.hpp, строка 61 · prototype

```
CV_EXPORTS flann_distance_t cvflann::flann_distance_type()
```

Реализация для этой записи пока не установлена.

<a id="sym-712282"></a>

## cvflann::set_distance_type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann.hpp, строка 62 · prototype

```
CV_DEPRECATED CV_EXPORTS void cvflann::set_distance_type(flann_distance_t distance_type,int order)
```

Реализация для этой записи пока не установлена.

<a id="sym-712283"></a>

## cv::flann::CvType::type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann.hpp, строка 76 · function

```
int cv::flann::CvType::type()
```

AST · строки 76–76

```
76 Возвращает CV_8U
```

<a id="sym-712284"></a>

## cv::flann::CvType::type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann.hpp, строка 77 · function

```
int cv::flann::CvType::type()
```

AST · строки 77–77

```
77 Возвращает CV_8S
```

<a id="sym-712285"></a>

## cv::flann::CvType::type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann.hpp, строка 78 · function

```
int cv::flann::CvType::type()
```

AST · строки 78–78

```
78 Возвращает CV_16U
```

<a id="sym-712286"></a>

## cv::flann::CvType::type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann.hpp, строка 79 · function

```
int cv::flann::CvType::type()
```

AST · строки 79–79

```
79 Возвращает CV_16S
```

<a id="sym-712287"></a>

## cv::flann::CvType::type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann.hpp, строка 80 · function

```
int cv::flann::CvType::type()
```

AST · строки 80–80

```
80 Возвращает CV_32S
```

<a id="sym-712288"></a>

## cv::flann::CvType::type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann.hpp, строка 81 · function

```
int cv::flann::CvType::type()
```

AST · строки 81–81

```
81 Возвращает CV_32F
```

<a id="sym-712289"></a>

## cv::flann::CvType::type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann.hpp, строка 82 · function

```
int cv::flann::CvType::type()
```

AST · строки 82–82

```
82 Возвращает CV_64F
```

<a id="sym-712290"></a>

## cv::flann::GenericIndex::GenericIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann.hpp, строка 286 · prototype

```
cv::flann::GenericIndex::GenericIndex(const Mat & features,const::cvflann::IndexParams & params,Distance distance=Distance ())
```

[Разбор связанной реализации](symbols-0713.md#sym-712301)

Комментарий исходника

```
@brief Constructs a nearest neighbor search index for a given dataset.

@param features Matrix of containing the features(points) to index. The size of the matrix is
num_features x feature_dimensionality and the data type of the elements in the matrix must
coincide with the type of the index.
@param params Structure containing the index parameters. The type of index that will be
constructed depends on the type of this parameter. See the description.
@param distance

The method constructs a fast search structure from a set of features using the specified algorithm
with specified parameters, as defined by params. params is a reference to one of the following class
IndexParams descendants:

- **LinearIndexParams** When passing an object of this type, the index will perform a linear,
brute-force search. :
@code
struct LinearIndexParams : public IndexParams
{
};
@endcode
- **KDTreeIndexParams** When passing an object of this type the index constructed will consist of
a set of randomized kd-trees which will be searched in parallel. :
@code
struct KDTreeIndexParams : public IndexParams
{
KDTreeIndexParams( int trees = 4 );
};
@endcode
- **HierarchicalClusteringIndexParams** When passing an object of this type the index constructed
will be a hierarchical tree of clusters, dividing each set of points into n clusters whose centers
are picked among the points without further refinement of their position.
This algorithm fits both floating, integer and binary vectors. :
@code
struct HierarchicalClusteringIndexParams : public IndexParams
{
HierarchicalClusteringIndexParams(
int branching = 32,
flann_centers_init_t centers_init = CENTERS_RANDOM,
int trees = 4,
int leaf_size = 100);

};
@endcode
- **KMeansIndexParams** When passing an object of this type the index constructed will be a
hierarchical k-means tree (one tree by default), dividing each set of points into n clusters
whose barycenters are refined iteratively.
Note that this algorithm has been extended to the support of binary vectors as an alternative
to LSH when knn search speed is the criterium. It will also outperform LSH when processing
directly (i.e. without the use of MCA/PCA) datasets whose points share mostly the same values
for most of the dimensions. It is recommended to set more than one tree with binary data. :
@code
struct KMeansIndexParams : public IndexParams
{
KMeansIndexParams(
int branching = 32,
int iterations = 11,
flann_centers_init_t centers_init = CENTERS_RANDOM,
float cb_index = 0.2,
int trees = 1);
};
@endcode
- **CompositeIndexParams** When using a parameters object of this type the index created
combines the randomized kd-trees and the hierarchical k-means tree. :
@code
struct CompositeIndexParams : public IndexParams
{
CompositeIndexParams(
int trees = 4,
int branching = 32,
int iterations = 11,
flann_centers_init_t centers_init = CENTERS_RANDOM,
float cb_index = 0.2 );
};
@endcode
- **LshIndexParams** When using a parameters object of this type the index created uses
multi-probe LSH (by Multi-Probe LSH: Efficient Indexing for High-Dimensional Similarity Search
by Qin Lv, William Josephson, Zhe Wang, Moses Charikar, Kai Li., Proceedings of the 33rd
International Conference on Very Large Data Bases (VLDB). Vienna, Austria. September 2007).
This algorithm is designed for binary vectors. :
@code
struct LshIndexParams : public IndexParams
{
LshIndexParams(
int table_number,
int key_size,
int multi_probe_level );
};
@endcode
- **AutotunedIndexParams** When passing an object of this type the index created is
automatically tuned to offer the best performance, by choosing the optimal index type
(randomized kd-trees, hierarchical kmeans, linear) and parameters for the dataset provided. :
@code
struct AutotunedIndexParams : public IndexParams
{
AutotunedIndexParams(
float target_precision = 0.9,
float build_weight = 0.01,
float memory_weight = 0,
float sample_fraction = 0.1 );
};
@endcode
- **SavedIndexParams** This object type is used for loading a previously saved index from the
disk. :
@code
struct SavedIndexParams : public IndexParams
{
SavedIndexParams( String filename );
};
@endcode
```

<a id="sym-712291"></a>

## cv::flann::GenericIndex::~GenericIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann.hpp, строка 288 · prototype

```
cv::flann::GenericIndex::~GenericIndex()
```

[Разбор связанной реализации](symbols-0713.md#sym-712302)

<a id="sym-712292"></a>

## cv::flann::GenericIndex::knnSearch

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann.hpp, строка 300 · prototype

```
void cv::flann::GenericIndex::knnSearch(const std::vector<ElementType> & query,std::vector<int> & indices,std::vector<DistanceType> & dists,int knn,const::cvflann::SearchParams & params)
```

[Разбор связанной реализации](symbols-0713.md#sym-712303)

Комментарий исходника

```
@brief Performs a K-nearest neighbor search for a given query point using the index.

@param query The query point
@param indices Vector that will contain the indices of the K-nearest neighbors found. It must have
at least knn size.
@param dists Vector that will contain the distances to the K-nearest neighbors found. It must have
at least knn size.
@param knn Number of nearest neighbors to search for.
@param params SearchParams
```

<a id="sym-712293"></a>

## cv::flann::GenericIndex::knnSearch

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann.hpp, строка 302 · prototype

```
void cv::flann::GenericIndex::knnSearch(const Mat & queries,Mat & indices,Mat & dists,int knn,const::cvflann::SearchParams & params)
```

[Разбор связанной реализации](symbols-0713.md#sym-712304)

<a id="sym-712294"></a>

## cv::flann::GenericIndex::radiusSearch

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann.hpp, строка 315 · prototype

```
int cv::flann::GenericIndex::radiusSearch(const std::vector<ElementType> & query,std::vector<int> & indices,std::vector<DistanceType> & dists,DistanceType radius,const::cvflann::SearchParams & params)
```

[Разбор связанной реализации](symbols-0713.md#sym-712305)

Комментарий исходника

```
@brief Performs a radius nearest neighbor search for a given query point using the index.

@param query The query point.
@param indices Vector that will contain the indices of the nearest neighbors found.
@param dists Vector that will contain the distances to the nearest neighbors found. It has the same
number of elements as indices.
@param radius The search radius.
@param params SearchParams

This function returns the number of nearest neighbors found.
```

<a id="sym-712295"></a>

## cv::flann::GenericIndex::radiusSearch

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann.hpp, строка 317 · prototype

```
int cv::flann::GenericIndex::radiusSearch(const Mat & query,Mat & indices,Mat & dists,DistanceType radius,const::cvflann::SearchParams & params)
```

[Разбор связанной реализации](symbols-0713.md#sym-712306)

<a id="sym-712296"></a>

## cv::flann::GenericIndex::save

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann.hpp, строка 320 · function

```
void cv::flann::GenericIndex::save(String filename)
```

Передаёт управление nnIndex->save с аргументами filename. Сам вызов записан как отдельная инструкция.

AST · строки 320–320

```
320 Вызывает nnIndex->save(filename)
```

<a id="sym-712297"></a>

## cv::flann::GenericIndex::veclen

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann.hpp, строка 322 · function

```
int cv::flann::GenericIndex::veclen() const
```

Возвращает результат nnIndex->veclen без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 322–322

```
322 Возвращает nnIndex->veclen()
```

<a id="sym-712298"></a>

## cv::flann::GenericIndex::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann.hpp, строка 324 · function

```
int cv::flann::GenericIndex::size() const
```

AST · строки 324–324

```
324 Возвращает (int)nnIndex->size()
```

<a id="sym-712299"></a>

## cv::flann::GenericIndex::getParameters

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann.hpp, строка 326 · function

```
::cvflann::IndexParams cv::flann::GenericIndex::getParameters()
```

Возвращает результат nnIndex->getParameters без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 326–326

```
326 Возвращает nnIndex->getParameters()
```

<a id="sym-712300"></a>

## cv::flann::GenericIndex::getIndexParameters

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann.hpp, строка 328 · function

```
CV_DEPRECATED const::cvflann::IndexParams * cv::flann::GenericIndex::getIndexParameters()
```

Возвращает результат nnIndex->getIndexParameters без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 328–328

```
328 Возвращает nnIndex->getIndexParameters()
```

<a id="sym-712301"></a>

## cv::flann::GenericIndex::GenericIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann.hpp, строка 347 · function

```
cv::flann::GenericIndex::GenericIndex(const Mat & dataset,const::cvflann::IndexParams & params,Distance distance)
```

AST с фрагментами · строки 347–359

```
348 Инициализирует — : _dataset(dataset)
350 Вызывает CV_Assert(dataset.type() == CvType<ElementType>::type())
351 Вызывает CV_Assert(dataset.isContinuous())
352 Объявляет — ::cvflann::Matrix<ElementType> m_dataset((ElementType*)_dataset.ptr<ElementType>(0), _dataset.rows, _dataset.cols);
354 Записывает в nnIndex значение new ::cvflann::Index<Distance>(m_dataset, params, distance)
356 Объявляет — FLANN_DISTANCE_CHECK nnIndex->buildIndex();
```

<a id="sym-712302"></a>

## cv::flann::GenericIndex::~GenericIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann.hpp, строка 362 · function

```
cv::flann::GenericIndex::~GenericIndex()
```

AST · строки 362–365

```
364 Операция — delete nnIndex
```

<a id="sym-712303"></a>

## cv::flann::GenericIndex::knnSearch

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann.hpp, строка 368 · function

```
void cv::flann::GenericIndex::knnSearch(const std::vector<ElementType> & query,std::vector<int> & indices,std::vector<DistanceType> & dists,int knn,const::cvflann::SearchParams & searchParams)
```

AST с фрагментами · строки 368–377

```
370 Объявляет — ::cvflann::Matrix<ElementType> m_query((ElementType*)&query[0], 1, query.size());
371 Объявляет — ::cvflann::Matrix<int> m_indices(&indices[0], 1, indices.size());
372 Объявляет — ::cvflann::Matrix<DistanceType> m_dists(&dists[0], 1, dists.size());
374 Объявляет — FLANN_DISTANCE_CHECK nnIndex->knnSearch(m_query,m_indices,m_dists,knn,searchParams);
```

<a id="sym-712304"></a>

## cv::flann::GenericIndex::knnSearch

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann.hpp, строка 381 · function

```
void cv::flann::GenericIndex::knnSearch(const Mat & queries,Mat & indices,Mat & dists,int knn,const::cvflann::SearchParams & searchParams)
```

AST с фрагментами · строки 381–398

```
383 Вызывает CV_Assert(queries.type() == CvType<ElementType>::type())
384 Вызывает CV_Assert(queries.isContinuous())
385 Объявляет — ::cvflann::Matrix<ElementType> m_queries((ElementType*)queries.ptr<ElementType>(0), queries.rows, queries.cols);
387 Вызывает CV_Assert(indices.type() == CV_32S)
388 Вызывает CV_Assert(indices.isContinuous())
389 Объявляет — ::cvflann::Matrix<int> m_indices((int*)indices.ptr<int>(0), indices.rows, indices.cols);
391 Вызывает CV_Assert(dists.type() == CvType<DistanceType>::type())
392 Вызывает CV_Assert(dists.isContinuous())
393 Объявляет — ::cvflann::Matrix<DistanceType> m_dists((DistanceType*)dists.ptr<DistanceType>(0), dists.rows, dists.cols);
395 Объявляет — FLANN_DISTANCE_CHECK nnIndex->knnSearch(m_queries,m_indices,m_dists,knn, searchParams);
```

<a id="sym-712305"></a>

## cv::flann::GenericIndex::radiusSearch

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann.hpp, строка 401 · function

```
int cv::flann::GenericIndex::radiusSearch(const std::vector<ElementType> & query,std::vector<int> & indices,std::vector<DistanceType> & dists,DistanceType radius,const::cvflann::SearchParams & searchParams)
```

AST с фрагментами · строки 401–410

```
403 Объявляет — ::cvflann::Matrix<ElementType> m_query((ElementType*)&query[0], 1, query.size());
404 Объявляет — ::cvflann::Matrix<int> m_indices(&indices[0], 1, indices.size());
405 Объявляет — ::cvflann::Matrix<DistanceType> m_dists(&dists[0], 1, dists.size());
407 Объявляет — FLANN_DISTANCE_CHECK return nnIndex->radiusSearch(m_query,m_indices,m_dists,radius,searchParams);
```

<a id="sym-712306"></a>

## cv::flann::GenericIndex::radiusSearch

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann.hpp, строка 413 · function

```
int cv::flann::GenericIndex::radiusSearch(const Mat & query,Mat & indices,Mat & dists,DistanceType radius,const::cvflann::SearchParams & searchParams)
```

AST с фрагментами · строки 413–430

```
415 Вызывает CV_Assert(query.type() == CvType<ElementType>::type())
416 Вызывает CV_Assert(query.isContinuous())
417 Объявляет — ::cvflann::Matrix<ElementType> m_query((ElementType*)query.ptr<ElementType>(0), query.rows, query.cols);
419 Вызывает CV_Assert(indices.type() == CV_32S)
420 Вызывает CV_Assert(indices.isContinuous())
421 Объявляет — ::cvflann::Matrix<int> m_indices((int*)indices.ptr<int>(0), indices.rows, indices.cols);
423 Вызывает CV_Assert(dists.type() == CvType<DistanceType>::type())
424 Вызывает CV_Assert(dists.isContinuous())
425 Объявляет — ::cvflann::Matrix<DistanceType> m_dists((DistanceType*)dists.ptr<DistanceType>(0), dists.rows, dists.cols);
427 Объявляет — FLANN_DISTANCE_CHECK return nnIndex->radiusSearch(m_query,m_indices,m_dists,radius,searchParams);
```

<a id="sym-712307"></a>

## cv::flann::Index_::Index_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann.hpp, строка 442 · function

```
CV_DEPRECATED cv::flann::Index_::Index_(const Mat & dataset,const::cvflann::IndexParams & params)
```

AST · строки 442–465

```
444 Вызывает printf("[WARNING] The cv::flann::Index_<T> class is deperecated, use cv::flann::GenericIndex<Distance> instead\n")
446 Вызывает CV_Assert(dataset.type() == CvType<ElementType>::type())
447 Вызывает CV_Assert(dataset.isContinuous())
448 Объявляет — ::cvflann::Matrix<ElementType> m_dataset((ElementType*)dataset.ptr<ElementType>(0), dataset.rows, dataset.cols);
450 Если ( ::cvflann::flann_distance_type() == cvflann::FLANN_DIST_L2 )
451   Записывает в nnIndex_L1 значение NULL
452   Записывает в nnIndex_L2 значение new ::cvflann::Index< L2<ElementType> >(m_dataset, params)
454 Иначе
454   Если ( ::cvflann::flann_distance_type() == cvflann::FLANN_DIST_L1 )
455     Записывает в nnIndex_L1 значение new ::cvflann::Index< L1<ElementType> >(m_dataset, params)
456     Записывает в nnIndex_L2 значение NULL
458   Иначе
459     Вызывает printf("[ERROR] cv::flann::Index_<T> only provides backwards compatibility for the L1 and L2 distances. " "For other distance types you must use cv::flann::GenericIndex<Distance>\n")
461     Вызывает CV_Assert(0)
463 Если (nnIndex_L1)
463   Вызывает nnIndex_L1->buildIndex()
464 Если (nnIndex_L2)
464   Вызывает nnIndex_L2->buildIndex()
```

<a id="sym-712308"></a>

## cv::flann::Index_::~Index_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann.hpp, строка 466 · function

```
CV_DEPRECATED cv::flann::Index_::~Index_()
```

AST · строки 466–470

```
468 Если (nnIndex_L1)
468   Операция — delete nnIndex_L1
469 Если (nnIndex_L2)
469   Операция — delete nnIndex_L2
```

<a id="sym-712309"></a>

## cv::flann::Index_::knnSearch

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann.hpp, строка 472 · function

```
CV_DEPRECATED void cv::flann::Index_::knnSearch(const std::vector<ElementType> & query,std::vector<int> & indices,std::vector<DistanceType> & dists,int knn,const::cvflann::SearchParams & searchParams)
```

AST · строки 472–480

```
474 Объявляет — ::cvflann::Matrix<ElementType> m_query((ElementType*)&query[0], 1, query.size());
475 Объявляет — ::cvflann::Matrix<int> m_indices(&indices[0], 1, indices.size());
476 Объявляет — ::cvflann::Matrix<DistanceType> m_dists(&dists[0], 1, dists.size());
478 Если (nnIndex_L1)
478   Вызывает nnIndex_L1->knnSearch(m_query,m_indices,m_dists,knn,searchParams)
479 Если (nnIndex_L2)
479   Вызывает nnIndex_L2->knnSearch(m_query,m_indices,m_dists,knn,searchParams)
```

<a id="sym-712310"></a>

## cv::flann::Index_::knnSearch

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann.hpp, строка 481 · function

```
CV_DEPRECATED void cv::flann::Index_::knnSearch(const Mat & queries,Mat & indices,Mat & dists,int knn,const::cvflann::SearchParams & searchParams)
```

AST · строки 481–497

```
483 Вызывает CV_Assert(queries.type() == CvType<ElementType>::type())
484 Вызывает CV_Assert(queries.isContinuous())
485 Объявляет — ::cvflann::Matrix<ElementType> m_queries((ElementType*)queries.ptr<ElementType>(0), queries.rows, queries.cols);
487 Вызывает CV_Assert(indices.type() == CV_32S)
488 Вызывает CV_Assert(indices.isContinuous())
489 Объявляет — ::cvflann::Matrix<int> m_indices((int*)indices.ptr<int>(0), indices.rows, indices.cols);
491 Вызывает CV_Assert(dists.type() == CvType<DistanceType>::type())
492 Вызывает CV_Assert(dists.isContinuous())
493 Объявляет — ::cvflann::Matrix<DistanceType> m_dists((DistanceType*)dists.ptr<DistanceType>(0), dists.rows, dists.cols);
495 Если (nnIndex_L1)
495   Вызывает nnIndex_L1->knnSearch(m_queries,m_indices,m_dists,knn, searchParams)
496 Если (nnIndex_L2)
496   Вызывает nnIndex_L2->knnSearch(m_queries,m_indices,m_dists,knn, searchParams)
```

<a id="sym-712311"></a>

## cv::flann::Index_::radiusSearch

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann.hpp, строка 499 · function

```
CV_DEPRECATED int cv::flann::Index_::radiusSearch(const std::vector<ElementType> & query,std::vector<int> & indices,std::vector<DistanceType> & dists,DistanceType radius,const::cvflann::SearchParams & searchParams)
```

AST · строки 499–507

```
501 Объявляет — ::cvflann::Matrix<ElementType> m_query((ElementType*)&query[0], 1, query.size());
502 Объявляет — ::cvflann::Matrix<int> m_indices(&indices[0], 1, indices.size());
503 Объявляет — ::cvflann::Matrix<DistanceType> m_dists(&dists[0], 1, dists.size());
505 Если (nnIndex_L1)
505   Возвращает nnIndex_L1->radiusSearch(m_query,m_indices,m_dists,radius,searchParams)
506 Если (nnIndex_L2)
506   Возвращает nnIndex_L2->radiusSearch(m_query,m_indices,m_dists,radius,searchParams)
```

<a id="sym-712312"></a>

## cv::flann::Index_::radiusSearch

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann.hpp, строка 509 · function

```
CV_DEPRECATED int cv::flann::Index_::radiusSearch(const Mat & query,Mat & indices,Mat & dists,DistanceType radius,const::cvflann::SearchParams & searchParams)
```

AST · строки 509–525

```
511 Вызывает CV_Assert(query.type() == CvType<ElementType>::type())
512 Вызывает CV_Assert(query.isContinuous())
513 Объявляет — ::cvflann::Matrix<ElementType> m_query((ElementType*)query.ptr<ElementType>(0), query.rows, query.cols);
515 Вызывает CV_Assert(indices.type() == CV_32S)
516 Вызывает CV_Assert(indices.isContinuous())
517 Объявляет — ::cvflann::Matrix<int> m_indices((int*)indices.ptr<int>(0), indices.rows, indices.cols);
519 Вызывает CV_Assert(dists.type() == CvType<DistanceType>::type())
520 Вызывает CV_Assert(dists.isContinuous())
521 Объявляет — ::cvflann::Matrix<DistanceType> m_dists((DistanceType*)dists.ptr<DistanceType>(0), dists.rows, dists.cols);
523 Если (nnIndex_L1)
523   Возвращает nnIndex_L1->radiusSearch(m_query,m_indices,m_dists,radius,searchParams)
524 Если (nnIndex_L2)
524   Возвращает nnIndex_L2->radiusSearch(m_query,m_indices,m_dists,radius,searchParams)
```

<a id="sym-712313"></a>

## cv::flann::Index_::save

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann.hpp, строка 527 · function

```
CV_DEPRECATED void cv::flann::Index_::save(String filename)
```

AST · строки 527–531

```
529 Если (nnIndex_L1)
529   Вызывает nnIndex_L1->save(filename)
530 Если (nnIndex_L2)
530   Вызывает nnIndex_L2->save(filename)
```

<a id="sym-712314"></a>

## cv::flann::Index_::veclen

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann.hpp, строка 533 · function

```
CV_DEPRECATED int cv::flann::Index_::veclen() const
```

AST · строки 533–537

```
535 Если (nnIndex_L1)
535   Возвращает nnIndex_L1->veclen()
536 Если (nnIndex_L2)
536   Возвращает nnIndex_L2->veclen()
```

<a id="sym-712315"></a>

## cv::flann::Index_::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann.hpp, строка 539 · function

```
CV_DEPRECATED int cv::flann::Index_::size() const
```

AST · строки 539–543

```
541 Если (nnIndex_L1)
541   Возвращает nnIndex_L1->size()
542 Если (nnIndex_L2)
542   Возвращает nnIndex_L2->size()
```

<a id="sym-712316"></a>

## cv::flann::Index_::getParameters

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann.hpp, строка 545 · function

```
CV_DEPRECATED::cvflann::IndexParams cv::flann::Index_::getParameters()
```

AST · строки 545–550

```
547 Если (nnIndex_L1)
547   Возвращает nnIndex_L1->getParameters()
548 Если (nnIndex_L2)
548   Возвращает nnIndex_L2->getParameters()
```

<a id="sym-712317"></a>

## cv::flann::Index_::getIndexParameters

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann.hpp, строка 552 · function

```
CV_DEPRECATED const::cvflann::IndexParams * cv::flann::Index_::getIndexParameters()
```

Границы Ctags · строки 552–556

```
554 Если (nnIndex_L1)
554   Возвращает nnIndex_L1->getIndexParameters()
555 Если (nnIndex_L2)
555   Возвращает nnIndex_L2->getIndexParameters()
```

<a id="sym-712318"></a>

## cv::flann::hierarchicalClustering

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann.hpp, строка 584 · function

```
int cv::flann::hierarchicalClustering(const Mat & features,Mat & centers,const::cvflann::KMeansIndexParams & params,Distance d=Distance ())
```

AST · строки 584–599

```
587 Операция — typedef typename Distance::ElementType ElementType;
588 Операция — typedef typename Distance::CentersType CentersType;
590 Вызывает CV_Assert(features.type() == CvType<ElementType>::type())
591 Вызывает CV_Assert(features.isContinuous())
592 Объявляет — ::cvflann::Matrix<ElementType> m_features((ElementType*)features.ptr<ElementType>(0), features.rows, features.cols);
594 Вызывает CV_Assert(centers.type() == CvType<CentersType>::type())
595 Вызывает CV_Assert(centers.isContinuous())
596 Объявляет — ::cvflann::Matrix<CentersType> m_centers((CentersType*)centers.ptr<CentersType>(0), centers.rows, centers.cols);
598 Возвращает ::cvflann::hierarchicalClustering<Distance>(m_features, m_centers, params, d)
```

<a id="sym-712319"></a>

## cv::flann::hierarchicalClustering

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann.hpp, строка 604 · function

```
CV_DEPRECATED int cv::flann::hierarchicalClustering(const Mat & features,Mat & centers,const::cvflann::KMeansIndexParams & params)
```

AST · строки 604–621

```
606 Вызывает printf("[WARNING] cv::flann::hierarchicalClustering<ELEM_TYPE,DIST_TYPE> is deprecated, use " "cv::flann::hierarchicalClustering<Distance> instead\n")
609 Если ( ::cvflann::flann_distance_type() == cvflann::FLANN_DIST_L2 )
610   Возвращает hierarchicalClustering< L2<ELEM_TYPE> >(features, centers, params)
612 Иначе
612   Если ( ::cvflann::flann_distance_type() == cvflann::FLANN_DIST_L1 )
613     Возвращает hierarchicalClustering< L1<ELEM_TYPE> >(features, centers, params)
615   Иначе
616     Вызывает printf("[ERROR] cv::flann::hierarchicalClustering<ELEM_TYPE,DIST_TYPE> only provides backwards " "compatibility for the L1 and L2 distances. " "For other distance types you must use cv::flann::hierarchicalClustering<Distance>\n")
619     Вызывает CV_Assert(0)
```

<a id="sym-712320"></a>

## cvflann::index_creator::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/all_indices.h, строка 54 · function

```
NNIndex<Distance> * cvflann::index_creator::create(const Matrix<typename Distance::ElementType> & dataset,const IndexParams & params,const Distance & distance)
```

AST · строки 54–89

```
56 Объявляет — flann_algorithm_t index_type = get_param<flann_algorithm_t>(params, "algorithm");
58 Объявляет — NNIndex<Distance>* nnIndex;
59 Выбор ветви — switch (index_type)
60   Ветка FLANN_INDEX_LINEAR
61     Записывает в nnIndex значение new LinearIndex<Distance>(dataset, params, distance)
62     Выходит из ближайшего цикла или switch — break;
63   Ветка FLANN_INDEX_KDTREE_SINGLE
64     Записывает в nnIndex значение new KDTreeSingleIndex<Distance>(dataset, params, distance)
65     Выходит из ближайшего цикла или switch — break;
66   Ветка FLANN_INDEX_KDTREE
67     Записывает в nnIndex значение new KDTreeIndex<Distance>(dataset, params, distance)
68     Выходит из ближайшего цикла или switch — break;
69   Ветка FLANN_INDEX_KMEANS
70     Записывает в nnIndex значение new KMeansIndex<Distance>(dataset, params, distance)
71     Выходит из ближайшего цикла или switch — break;
72   Ветка FLANN_INDEX_COMPOSITE
73     Записывает в nnIndex значение new CompositeIndex<Distance>(dataset, params, distance)
74     Выходит из ближайшего цикла или switch — break;
75   Ветка FLANN_INDEX_AUTOTUNED
76     Записывает в nnIndex значение new AutotunedIndex<Distance>(dataset, params, distance)
77     Выходит из ближайшего цикла или switch — break;
78   Ветка FLANN_INDEX_HIERARCHICAL
79     Записывает в nnIndex значение new HierarchicalClusteringIndex<Distance>(dataset, params, distance)
80     Выходит из ближайшего цикла или switch — break;
81   Ветка FLANN_INDEX_LSH
82     Записывает в nnIndex значение new LshIndex<Distance>(dataset, params, distance)
83     Выходит из ближайшего цикла или switch — break;
84   Ветка default
85     Вызывает FLANN_THROW(cv::Error::StsBadArg, "Unknown index type")
88 Возвращает nnIndex
```

<a id="sym-712321"></a>

## cvflann::index_creator::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/all_indices.h, строка 95 · function

```
NNIndex<Distance> * cvflann::index_creator::create(const Matrix<typename Distance::ElementType> & dataset,const IndexParams & params,const Distance & distance)
```

AST · строки 95–118

```
97 Объявляет — flann_algorithm_t index_type = get_param<flann_algorithm_t>(params, "algorithm");
99 Объявляет — NNIndex<Distance>* nnIndex;
100 Выбор ветви — switch (index_type)
101   Ветка FLANN_INDEX_LINEAR
102     Записывает в nnIndex значение new LinearIndex<Distance>(dataset, params, distance)
103     Выходит из ближайшего цикла или switch — break;
104   Ветка FLANN_INDEX_KMEANS
105     Записывает в nnIndex значение new KMeansIndex<Distance>(dataset, params, distance)
106     Выходит из ближайшего цикла или switch — break;
107   Ветка FLANN_INDEX_HIERARCHICAL
108     Записывает в nnIndex значение new HierarchicalClusteringIndex<Distance>(dataset, params, distance)
109     Выходит из ближайшего цикла или switch — break;
110   Ветка FLANN_INDEX_LSH
111     Записывает в nnIndex значение new LshIndex<Distance>(dataset, params, distance)
112     Выходит из ближайшего цикла или switch — break;
113   Ветка default
114     Вызывает FLANN_THROW(cv::Error::StsBadArg, "Unknown index type")
117 Возвращает nnIndex
```

<a id="sym-712322"></a>

## cvflann::index_creator::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/all_indices.h, строка 124 · function

```
NNIndex<Distance> * cvflann::index_creator::create(const Matrix<typename Distance::ElementType> & dataset,const IndexParams & params,const Distance & distance)
```

AST · строки 124–147

```
126 Объявляет — flann_algorithm_t index_type = get_param<flann_algorithm_t>(params, "algorithm");
128 Объявляет — NNIndex<Distance>* nnIndex;
129 Выбор ветви — switch (index_type)
130   Ветка FLANN_INDEX_LINEAR
131     Записывает в nnIndex значение new LinearIndex<Distance>(dataset, params, distance)
132     Выходит из ближайшего цикла или switch — break;
133   Ветка FLANN_INDEX_KMEANS
134     Записывает в nnIndex значение new KMeansIndex<Distance>(dataset, params, distance)
135     Выходит из ближайшего цикла или switch — break;
136   Ветка FLANN_INDEX_HIERARCHICAL
137     Записывает в nnIndex значение new HierarchicalClusteringIndex<Distance>(dataset, params, distance)
138     Выходит из ближайшего цикла или switch — break;
139   Ветка FLANN_INDEX_LSH
140     Записывает в nnIndex значение new LshIndex<Distance>(dataset, params, distance)
141     Выходит из ближайшего цикла или switch — break;
142   Ветка default
143     Вызывает FLANN_THROW(cv::Error::StsBadArg, "Unknown index type")
146 Возвращает nnIndex
```

<a id="sym-712323"></a>

## cvflann::create_index_by_type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/all_indices.h, строка 151 · function

```
NNIndex<Distance> * cvflann::create_index_by_type(const Matrix<typename Distance::ElementType> & dataset,const IndexParams & params,const Distance & distance)
```

AST · строки 151–156

```
153 Возвращает index_creator<typename Distance::is_kdtree_distance, typename Distance::is_vector_space_distance, Distance>::create(dataset, params,distance)
```

<a id="sym-712324"></a>

## cvflann::allocate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/allocator.h, строка 51 · function

```
T * cvflann::allocate(size_t count=1)
```

AST · строки 51–55

```
53 Объявляет — T* mem = (T*) ::malloc(sizeof(T)*count);
54 Возвращает mem
```

<a id="sym-712325"></a>

## cvflann::PooledAllocator::PooledAllocator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/allocator.h, строка 97 · function

```
cvflann::PooledAllocator::PooledAllocator(int blockSize=BLOCKSIZE)
```

AST · строки 97–106

```
99 Записывает в blocksize значение blockSize
100 Записывает в remaining значение 0
101 Записывает в base значение NULL
102 Записывает в loc значение NULL
104 Записывает в usedMemory значение 0
105 Записывает в wastedMemory значение 0
```

<a id="sym-712326"></a>

## cvflann::PooledAllocator::~PooledAllocator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/allocator.h, строка 111 · function

```
cvflann::PooledAllocator::~PooledAllocator()
```

AST · строки 111–120

```
113 Объявляет — void* prev;
115 Цикл с условием — while (base != NULL)
116   Записывает в prev значение *((void**) base)
117   Вызывает ::free(base)
118   Записывает в base значение prev
```

<a id="sym-712327"></a>

## cvflann::PooledAllocator::allocateMemory

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/allocator.h, строка 126 · function

```
void * cvflann::PooledAllocator::allocateMemory(int size)
```

AST · строки 126–171

```
128 Объявляет — int blockSize;
134 Записывает в size значение (size + (WORDSIZE - 1)) & ~(WORDSIZE - 1)
139 Если (size > remaining)
141   Обновляет wastedMemory операцией += с remaining
144   Записывает в blockSize значение (size + sizeof(void*) + (WORDSIZE-1) > BLOCKSIZE) ? size + sizeof(void*) + (WORDSIZE-1) : BLOCKSIZE
148   Объявляет — void* m = ::malloc(blockSize);
149   Если (!m)
150     Вызывает fprintf(stderr,"Failed to allocate memory.\n")
151     Возвращает NULL
155   Записывает в ((void**) m)[0] значение base
156   Записывает в base значение m
158   Объявляет — int shift = 0;
161   Записывает в remaining значение blockSize - sizeof(void*) - shift
162   Записывает в loc значение ((char*)m + sizeof(void*) + shift)
164 Объявляет — void* rloc = loc;
165 Записывает в loc значение (char*)loc + size
166 Обновляет remaining операцией -= с size
168 Обновляет usedMemory операцией += с size
170 Возвращает rloc
```

<a id="sym-712328"></a>

## cvflann::PooledAllocator::allocate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/allocator.h, строка 181 · function

```
T * cvflann::PooledAllocator::allocate(size_t count=1)
```

AST · строки 181–185

```
183 Объявляет — T* mem = (T*) this->allocateMemory((int)(sizeof(T)*count));
184 Возвращает mem
```

<a id="sym-712329"></a>

## cvflann::PooledAllocator::PooledAllocator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/allocator.h, строка 188 · prototype

```
cvflann::PooledAllocator::PooledAllocator(const PooledAllocator &)
```

Реализация для этой записи пока не установлена.

<a id="sym-712330"></a>

## cvflann::PooledAllocator::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/allocator.h, строка 189 · prototype

```
PooledAllocator & cvflann::PooledAllocator::operator =(const PooledAllocator &)
```

Реализация для этой записи пока не установлена.

<a id="sym-712331"></a>

## cvflann::anyimpl::operator <<

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 36 · function

```
std::ostream & cvflann::anyimpl::operator <<(std::ostream & out,const empty_any &)
```

Границы Ctags · строки 36–40

```
38 Операция — out << "[empty_any]"
39 Возвращает out
```

<a id="sym-712332"></a>

## cvflann::anyimpl::base_any_policy::static_delete

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 44 · prototype

```
void cvflann::anyimpl::base_any_policy::static_delete(void ** x)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712333"></a>

## cvflann::anyimpl::base_any_policy::copy_from_value

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 45 · prototype

```
void cvflann::anyimpl::base_any_policy::copy_from_value(void const * src,void ** dest)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712334"></a>

## cvflann::anyimpl::base_any_policy::clone

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 46 · prototype

```
void cvflann::anyimpl::base_any_policy::clone(void * const * src,void ** dest)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712335"></a>

## cvflann::anyimpl::base_any_policy::move

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 47 · prototype

```
void cvflann::anyimpl::base_any_policy::move(void * const * src,void ** dest)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712336"></a>

## cvflann::anyimpl::base_any_policy::get_value

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 48 · prototype

```
void * cvflann::anyimpl::base_any_policy::get_value(void ** src)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712337"></a>

## cvflann::anyimpl::base_any_policy::get_value

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 49 · prototype

```
const void * cvflann::anyimpl::base_any_policy::get_value(void * const * src)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712338"></a>

## cvflann::anyimpl::base_any_policy::get_size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 50 · prototype

```
::size_t cvflann::anyimpl::base_any_policy::get_size()
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712339"></a>

## cvflann::anyimpl::base_any_policy::type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 51 · prototype

```
const std::type_info & cvflann::anyimpl::base_any_policy::type()
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712340"></a>

## cvflann::anyimpl::base_any_policy::print

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 52 · prototype

```
void cvflann::anyimpl::base_any_policy::print(std::ostream & out,void * const * src)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712341"></a>

## cvflann::anyimpl::base_any_policy::~base_any_policy

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 53 · function

```
cvflann::anyimpl::base_any_policy::~base_any_policy()
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-712342"></a>

## cvflann::anyimpl::typed_base_any_policy::get_size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 59 · function

```
::size_t cvflann::anyimpl::typed_base_any_policy::get_size()
```

Возвращает результат sizeof с аргументами T. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 59–59

```
59 Возвращает sizeof(T)
```

<a id="sym-712343"></a>

## cvflann::anyimpl::typed_base_any_policy::type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 60 · function

```
const std::type_info & cvflann::anyimpl::typed_base_any_policy::type()
```

Возвращает результат typeid с аргументами T. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 60–60

```
60 Возвращает typeid(T)
```

<a id="sym-712344"></a>

## cvflann::anyimpl::CV_FINAL::static_delete

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 67 · function

```
void cvflann::anyimpl::CV_FINAL::static_delete(void **)
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-712345"></a>

## cvflann::anyimpl::CV_FINAL::copy_from_value

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 68 · function

```
void cvflann::anyimpl::CV_FINAL::copy_from_value(void const * src,void ** dest)
```

AST · строки 68–71

```
70 Операция — new (dest) T(* reinterpret_cast<T const*>(src))
```

<a id="sym-712346"></a>

## cvflann::anyimpl::CV_FINAL::clone

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 72 · function

```
void cvflann::anyimpl::CV_FINAL::clone(void * const * src,void ** dest)
```

AST · строки 72–72

```
72 Записывает в *dest значение *src
```

<a id="sym-712347"></a>

## cvflann::anyimpl::CV_FINAL::move

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 73 · function

```
void cvflann::anyimpl::CV_FINAL::move(void * const * src,void ** dest)
```

AST · строки 73–73

```
73 Записывает в *dest значение *src
```

<a id="sym-712348"></a>

## cvflann::anyimpl::CV_FINAL::get_value

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 74 · function

```
void * cvflann::anyimpl::CV_FINAL::get_value(void ** src)
```

AST · строки 74–74

```
74 Возвращает reinterpret_cast<void*>(src)
```

<a id="sym-712349"></a>

## cvflann::anyimpl::CV_FINAL::get_value

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 75 · function

```
const void * cvflann::anyimpl::CV_FINAL::get_value(void * const * src)
```

AST · строки 75–75

```
75 Возвращает reinterpret_cast<const void*>(src)
```

<a id="sym-712350"></a>

## cvflann::anyimpl::CV_FINAL::print

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 76 · function

```
void cvflann::anyimpl::CV_FINAL::print(std::ostream & out,void * const * src)
```

AST · строки 76–76

```
76 Операция — out << *reinterpret_cast<T const*>(src)
```

<a id="sym-712351"></a>

## cvflann::anyimpl::CV_FINAL::static_delete

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 82 · function

```
void cvflann::anyimpl::CV_FINAL::static_delete(void ** x)
```

AST · строки 82–86

```
84 Если (* x)
84   Операция — delete (* reinterpret_cast<T**>(x))
85 Записывает в *x значение NULL
```

<a id="sym-712352"></a>

## cvflann::anyimpl::CV_FINAL::copy_from_value

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 87 · function

```
void cvflann::anyimpl::CV_FINAL::copy_from_value(void const * src,void ** dest)
```

AST · строки 87–90

```
89 Записывает в *dest значение new T(*reinterpret_cast<T const*>(src))
```

<a id="sym-712353"></a>

## cvflann::anyimpl::CV_FINAL::clone

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 91 · function

```
void cvflann::anyimpl::CV_FINAL::clone(void * const * src,void ** dest)
```

AST · строки 91–94

```
93 Записывает в *dest значение new T(**reinterpret_cast<T* const*>(src))
```

<a id="sym-712354"></a>

## cvflann::anyimpl::CV_FINAL::move

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 95 · function

```
void cvflann::anyimpl::CV_FINAL::move(void * const * src,void ** dest)
```

AST · строки 95–99

```
97 Вызывает (*reinterpret_cast<T**>(dest))->~T()
98 Записывает в **reinterpret_cast<T**>(dest) значение **reinterpret_cast<T* const*>(src)
```

<a id="sym-712355"></a>

## cvflann::anyimpl::CV_FINAL::get_value

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 100 · function

```
void * cvflann::anyimpl::CV_FINAL::get_value(void ** src)
```

AST · строки 100–100

```
100 Возвращает *src
```

<a id="sym-712356"></a>

## cvflann::anyimpl::CV_FINAL::get_value

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 101 · function

```
const void * cvflann::anyimpl::CV_FINAL::get_value(void * const * src)
```

AST · строки 101–101

```
101 Возвращает *src
```

<a id="sym-712357"></a>

## cvflann::anyimpl::CV_FINAL::print

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 102 · function

```
void cvflann::anyimpl::CV_FINAL::print(std::ostream & out,void * const * src)
```

AST · строки 102–102

```
102 Операция — out << *reinterpret_cast<T const*>(*src)
```

<a id="sym-712358"></a>

## cvflann::anyimpl::big_any_policy::print

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 105 · function

```
void cvflann::anyimpl::big_any_policy::print(std::ostream & out,void * const * src)
```

AST · строки 105–108

```
107 Операция — out << int(*reinterpret_cast<flann_centers_init_t const*>(*src))
```

<a id="sym-712359"></a>

## cvflann::anyimpl::big_any_policy::print

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 110 · function

```
void cvflann::anyimpl::big_any_policy::print(std::ostream & out,void * const * src)
```

AST · строки 110–113

```
112 Операция — out << int(*reinterpret_cast<flann_algorithm_t const*>(*src))
```

<a id="sym-712360"></a>

## cvflann::anyimpl::big_any_policy::String::print

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 115 · function

```
void cvflann::anyimpl::big_any_policy::String::print(std::ostream & out,void * const * src)
```

AST · строки 115–118

```
117 Операция — out << (*reinterpret_cast<cv::String const*>(*src)).c_str()
```

<a id="sym-712361"></a>

## cvflann::anyimpl::SMALL_POLICY

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 148 · prototype

```
cvflann::anyimpl::SMALL_POLICY(signed char)
```

[Одноимённые определения макроса](macros.md#macro-1827)

<a id="sym-712362"></a>

## cvflann::anyimpl::SMALL_POLICY

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 149 · prototype

```
cvflann::anyimpl::SMALL_POLICY(unsigned char)
```

[Одноимённые определения макроса](macros.md#macro-1827)

<a id="sym-712363"></a>

## cvflann::anyimpl::SMALL_POLICY

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 150 · prototype

```
cvflann::anyimpl::SMALL_POLICY(signed short)
```

[Одноимённые определения макроса](macros.md#macro-1827)

<a id="sym-712364"></a>

## cvflann::anyimpl::SMALL_POLICY

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 151 · prototype

```
cvflann::anyimpl::SMALL_POLICY(unsigned short)
```

[Одноимённые определения макроса](macros.md#macro-1827)

<a id="sym-712365"></a>

## cvflann::anyimpl::SMALL_POLICY

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 152 · prototype

```
cvflann::anyimpl::SMALL_POLICY(signed int)
```

[Одноимённые определения макроса](macros.md#macro-1827)

<a id="sym-712366"></a>

## cvflann::anyimpl::SMALL_POLICY

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 153 · prototype

```
cvflann::anyimpl::SMALL_POLICY(unsigned int)
```

[Одноимённые определения макроса](macros.md#macro-1827)

<a id="sym-712367"></a>

## cvflann::anyimpl::SMALL_POLICY

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 154 · prototype

```
cvflann::anyimpl::SMALL_POLICY(signed long)
```

[Одноимённые определения макроса](macros.md#macro-1827)

<a id="sym-712368"></a>

## cvflann::anyimpl::SMALL_POLICY

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 155 · prototype

```
cvflann::anyimpl::SMALL_POLICY(unsigned long)
```

[Одноимённые определения макроса](macros.md#macro-1827)

<a id="sym-712369"></a>

## cvflann::anyimpl::SMALL_POLICY

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 156 · prototype

```
cvflann::anyimpl::SMALL_POLICY(float)
```

[Одноимённые определения макроса](macros.md#macro-1827)

<a id="sym-712370"></a>

## cvflann::anyimpl::SMALL_POLICY

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 157 · prototype

```
cvflann::anyimpl::SMALL_POLICY(bool)
```

[Одноимённые определения макроса](macros.md#macro-1827)

<a id="sym-712371"></a>

## cvflann::anyimpl::SinglePolicy::SinglePolicy

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 164 · prototype

```
cvflann::anyimpl::SinglePolicy::SinglePolicy()
```

Реализация для этой записи пока не установлена.

<a id="sym-712372"></a>

## cvflann::anyimpl::SinglePolicy::SinglePolicy

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 165 · prototype

```
cvflann::anyimpl::SinglePolicy::SinglePolicy(const SinglePolicy & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-712373"></a>

## cvflann::anyimpl::SinglePolicy::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 166 · prototype

```
SinglePolicy & cvflann::anyimpl::SinglePolicy::operator =(const SinglePolicy & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-712374"></a>

## cvflann::anyimpl::SinglePolicy::get_policy

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 169 · prototype

```
base_any_policy * cvflann::anyimpl::SinglePolicy::get_policy()
```

[Разбор связанной реализации](symbols-0713.md#sym-712375)

<a id="sym-712375"></a>

## cvflann::anyimpl::SinglePolicy::get_policy

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 174 · function

```
base_any_policy * cvflann::anyimpl::SinglePolicy::get_policy()
```

AST · строки 174–178

```
176 Объявляет — static typename choose_policy<T>::type policy;
177 Возвращает &policy
```

<a id="sym-712376"></a>

## cvflann::any::any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 192 · function

```
cvflann::any::any(const T & x)
```

AST · строки 192–196

```
193 Инициализирует — : policy(anyimpl::SinglePolicy<anyimpl::empty_any>::get_policy()), object(NULL)
195 Вызывает assign(x)
```

<a id="sym-712377"></a>

## cvflann::any::any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 199 · function

```
cvflann::any::any()
```

AST · строки 199–201

```
200 Инициализирует — : policy(anyimpl::SinglePolicy<anyimpl::empty_any>::get_policy()), object(NULL)
201 Пустое тело функции.
```

<a id="sym-712378"></a>

## cvflann::any::any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 204 · function

```
cvflann::any::any(const char * x)
```

AST · строки 204–208

```
205 Инициализирует — : policy(anyimpl::SinglePolicy<anyimpl::empty_any>::get_policy()), object(NULL)
207 Вызывает assign(x)
```

<a id="sym-712379"></a>

## cvflann::any::any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 211 · function

```
cvflann::any::any(const any & x)
```

AST · строки 211–215

```
212 Инициализирует — : policy(anyimpl::SinglePolicy<anyimpl::empty_any>::get_policy()), object(NULL)
214 Вызывает assign(x)
```

<a id="sym-712380"></a>

## cvflann::any::~any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 218 · function

```
cvflann::any::~any()
```

Передаёт управление policy->static_delete с аргументами &object. Сам вызов записан как отдельная инструкция.

AST · строки 218–221

```
220 Вызывает policy->static_delete(&object)
```

<a id="sym-712381"></a>

## cvflann::any::assign

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 224 · function

```
any & cvflann::any::assign(const any & x)
```

Границы Ctags · строки 224–230

```
226 Вызывает reset()
227 Записывает в policy значение x.policy
228 Вызывает policy->clone(&x.object, &object)
229 Возвращает *this
```

<a id="sym-712382"></a>

## cvflann::any::assign

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 234 · function

```
any & cvflann::any::assign(const T & x)
```

Границы Ctags · строки 234–240

```
236 Вызывает reset()
237 Записывает в policy значение anyimpl::SinglePolicy<T>::get_policy()
238 Вызывает policy->copy_from_value(&x, &object)
239 Возвращает *this
```

<a id="sym-712383"></a>

## cvflann::any::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 244 · function

```
any & cvflann::any::operator =(const T & x)
```

Возвращает результат assign с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 244–247

```
246 Возвращает assign(x)
```

<a id="sym-712384"></a>

## cvflann::any::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 250 · function

```
any & cvflann::any::operator =(const any & x)
```

Возвращает результат assign с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 250–253

```
252 Возвращает assign(x)
```

<a id="sym-712385"></a>

## cvflann::any::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 257 · function

```
any & cvflann::any::operator =(const char * x)
```

Возвращает результат assign с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 257–260

```
259 Возвращает assign(x)
```

<a id="sym-712386"></a>

## cvflann::any::swap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 263 · function

```
any & cvflann::any::swap(any & x)
```

Границы Ctags · строки 263–268

```
265 Вызывает std::swap(policy, x.policy)
266 Вызывает std::swap(object, x.object)
267 Возвращает *this
```

<a id="sym-712387"></a>

## cvflann::any::cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 272 · function

```
T & cvflann::any::cast()
```

Границы Ctags · строки 272–277

```
274 Если (policy->type() != typeid(T))
274   Выбрасывает исключение — throw anyimpl::bad_any_cast();
275 Объявляет — T* r = reinterpret_cast<T*>(policy->get_value(&object));
276 Возвращает *r
```

<a id="sym-712388"></a>

## cvflann::any::cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 281 · function

```
const T & cvflann::any::cast() const
```

Границы Ctags · строки 281–286

```
283 Если (policy->type() != typeid(T))
283   Выбрасывает исключение — throw anyimpl::bad_any_cast();
284 Объявляет — const T* r = reinterpret_cast<const T*>(policy->get_value(&object));
285 Возвращает *r
```

<a id="sym-712389"></a>

## cvflann::any::empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 289 · function

```
bool cvflann::any::empty() const
```

AST · строки 289–292

```
291 Возвращает policy->type() == typeid(anyimpl::empty_any)
```

<a id="sym-712390"></a>

## cvflann::any::reset

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 295 · function

```
void cvflann::any::reset()
```

AST · строки 295–299

```
297 Вызывает policy->static_delete(&object)
298 Записывает в policy значение anyimpl::SinglePolicy<anyimpl::empty_any>::get_policy()
```

<a id="sym-712391"></a>

## cvflann::any::compatible

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 302 · function

```
bool cvflann::any::compatible(const any & x) const
```

AST · строки 302–305

```
304 Возвращает policy->type() == x.policy->type()
```

<a id="sym-712392"></a>

## cvflann::any::has_type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 309 · function

```
bool cvflann::any::has_type()
```

AST · строки 309–312

```
311 Возвращает policy->type() == typeid(T)
```

<a id="sym-712393"></a>

## cvflann::any::type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 314 · function

```
const std::type_info & cvflann::any::type() const
```

Возвращает результат policy->type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 314–317

```
316 Возвращает policy->type()
```

<a id="sym-712394"></a>

## cvflann::operator <<

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/any.h, строка 322 · function

```
std::ostream & cvflann::operator <<(std::ostream & out,const any & any_val)
```

Границы Ctags · строки 322–326

```
324 Вызывает any_val.policy->print(out,&any_val.object)
325 Возвращает out
```

<a id="sym-712395"></a>

## cvflann::create_index_by_type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/autotuned_index.h, строка 52 · prototype

```
NNIndex<Distance> * cvflann::create_index_by_type(const Matrix<typename Distance::ElementType> & dataset,const IndexParams & params,const Distance & distance)
```

[Разбор связанной реализации](symbols-0713.md#sym-712323)

<a id="sym-712396"></a>

## cvflann::AutotunedIndexParams::AutotunedIndexParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/autotuned_index.h, строка 57 · function

```
cvflann::AutotunedIndexParams::AutotunedIndexParams(float target_precision=0.8,float build_weight=0.01,float memory_weight=0,float sample_fraction=0.1)
```

AST · строки 57–68

```
59 Записывает в (*this)["algorithm"] значение FLANN_INDEX_AUTOTUNED
61 Записывает в (*this)["target_precision"] значение target_precision
63 Записывает в (*this)["build_weight"] значение build_weight
65 Записывает в (*this)["memory_weight"] значение memory_weight
67 Записывает в (*this)["sample_fraction"] значение sample_fraction
```

<a id="sym-712397"></a>

## cvflann::AutotunedIndex::AutotunedIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/autotuned_index.h, строка 79 · function

```
cvflann::AutotunedIndex::AutotunedIndex(const Matrix<ElementType> & inputData,const IndexParams & params=AutotunedIndexParams (),Distance d=Distance ())
```

AST · строки 79–88

```
79 Инициализирует — : dataset_(inputData), distance_(d)
82 Записывает в target_precision_ значение get_param(params, "target_precision",0.8f)
83 Записывает в build_weight_ значение get_param(params,"build_weight", 0.01f)
84 Записывает в memory_weight_ значение get_param(params, "memory_weight", 0.0f)
85 Записывает в sample_fraction_ значение get_param(params,"sample_fraction", 0.1f)
86 Записывает в bestIndex_ значение NULL
87 Записывает в speedup_ значение 0
```

<a id="sym-712398"></a>

## cvflann::AutotunedIndex::AutotunedIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/autotuned_index.h, строка 90 · prototype

```
cvflann::AutotunedIndex::AutotunedIndex(const AutotunedIndex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-712399"></a>

## cvflann::AutotunedIndex::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/autotuned_index.h, строка 91 · prototype

```
AutotunedIndex & cvflann::AutotunedIndex::operator =(const AutotunedIndex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-712400"></a>

## cvflann::AutotunedIndex::~AutotunedIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/autotuned_index.h, строка 93 · function

```
cvflann::AutotunedIndex::~AutotunedIndex()
```

AST · строки 93–99

```
95 Если (bestIndex_ != NULL)
96   Операция — delete bestIndex_
97   Записывает в bestIndex_ значение NULL
```

<a id="sym-712401"></a>

## cvflann::AutotunedIndex::buildIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/autotuned_index.h, строка 104 · function

```
void cvflann::AutotunedIndex::buildIndex()
```

AST · строки 104–123

```
106 Объявляет — std::ostringstream stream;
107 Записывает в bestParams_ значение estimateBuildParams()
108 Вызывает print_params(bestParams_, stream)
109 Вызывает Logger::info("----------------------------------------------------\n")
110 Вызывает Logger::info("Autotuned parameters:\n")
111 Вызывает Logger::info("%s", stream.str().c_str())
112 Вызывает Logger::info("----------------------------------------------------\n")
114 Записывает в bestIndex_ значение create_index_by_type(dataset_, bestParams_, distance_)
115 Вызывает bestIndex_->buildIndex()
116 Записывает в speedup_ значение estimateSearchParams(bestSearchParams_)
117 Вызывает stream.str(std::string())
118 Вызывает print_params(bestSearchParams_, stream)
119 Вызывает Logger::info("----------------------------------------------------\n")
120 Вызывает Logger::info("Search parameters:\n")
121 Вызывает Logger::info("%s", stream.str().c_str())
122 Вызывает Logger::info("----------------------------------------------------\n")
```

<a id="sym-712402"></a>

## cvflann::AutotunedIndex::saveIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/autotuned_index.h, строка 128 · function

```
void cvflann::AutotunedIndex::saveIndex(FILE * stream)
```

AST · строки 128–133

```
130 Вызывает save_value(stream, (int)bestIndex_->getType())
131 Вызывает bestIndex_->saveIndex(stream)
132 Вызывает save_value(stream, get_param<int>(bestSearchParams_, "checks"))
```

<a id="sym-712403"></a>

## cvflann::AutotunedIndex::loadIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/autotuned_index.h, строка 138 · function

```
void cvflann::AutotunedIndex::loadIndex(FILE * stream)
```

AST · строки 138–150

```
140 Объявляет — int index_type;
142 Вызывает load_value(stream, index_type)
143 Объявляет — IndexParams params;
144 Записывает в params["algorithm"] значение (flann_algorithm_t)index_type
145 Записывает в bestIndex_ значение create_index_by_type<Distance>(dataset_, params, distance_)
146 Вызывает bestIndex_->loadIndex(stream)
147 Объявляет — int checks;
148 Вызывает load_value(stream, checks)
149 Записывает в bestSearchParams_["checks"] значение checks
```

<a id="sym-712404"></a>

## cvflann::AutotunedIndex::findNeighbors

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/autotuned_index.h, строка 155 · function

```
void cvflann::AutotunedIndex::findNeighbors(ResultSet<DistanceType> & result,const ElementType * vec,const SearchParams & searchParams)
```

AST · строки 155–164

```
157 Объявляет — int checks = get_param<int>(searchParams,"checks",FLANN_CHECKS_AUTOTUNED);
158 Если (checks == FLANN_CHECKS_AUTOTUNED)
159   Вызывает bestIndex_->findNeighbors(result, vec, bestSearchParams_)
161 Иначе
162   Вызывает bestIndex_->findNeighbors(result, vec, searchParams)
```

<a id="sym-712405"></a>

## cvflann::AutotunedIndex::getParameters

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/autotuned_index.h, строка 167 · function

```
IndexParams cvflann::AutotunedIndex::getParameters() const
```

Возвращает результат bestIndex_->getParameters без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–170

```
169 Возвращает bestIndex_->getParameters()
```

<a id="sym-712406"></a>

## cvflann::AutotunedIndex::getSearchParameters

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/autotuned_index.h, строка 172 · function

```
SearchParams cvflann::AutotunedIndex::getSearchParameters() const
```

AST · строки 172–175

```
174 Возвращает bestSearchParams_
```

<a id="sym-712407"></a>

## cvflann::AutotunedIndex::getSpeedup

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/autotuned_index.h, строка 177 · function

```
float cvflann::AutotunedIndex::getSpeedup() const
```

AST · строки 177–180

```
179 Возвращает speedup_
```

<a id="sym-712408"></a>

## cvflann::AutotunedIndex::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/autotuned_index.h, строка 186 · function

```
size_t cvflann::AutotunedIndex::size() const
```

Возвращает результат bestIndex_->size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–189

```
188 Возвращает bestIndex_->size()
```

<a id="sym-712409"></a>

## cvflann::AutotunedIndex::veclen

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/autotuned_index.h, строка 194 · function

```
size_t cvflann::AutotunedIndex::veclen() const
```

Возвращает результат bestIndex_->veclen без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–197

```
196 Возвращает bestIndex_->veclen()
```

<a id="sym-712410"></a>

## cvflann::AutotunedIndex::usedMemory

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/autotuned_index.h, строка 202 · function

```
int cvflann::AutotunedIndex::usedMemory() const
```

Возвращает результат bestIndex_->usedMemory без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–205

```
204 Возвращает bestIndex_->usedMemory()
```

<a id="sym-712411"></a>

## cvflann::AutotunedIndex::getType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/autotuned_index.h, строка 210 · function

```
flann_algorithm_t cvflann::AutotunedIndex::getType() const
```

AST · строки 210–213

```
212 Возвращает FLANN_INDEX_AUTOTUNED
```

<a id="sym-712412"></a>

## cvflann::AutotunedIndex::evaluate_kmeans

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/autotuned_index.h, строка 226 · function

```
void cvflann::AutotunedIndex::evaluate_kmeans(CostData & cost)
```

AST · строки 226–250

```
228 Объявляет — StartStopTimer t;
229 Объявляет — int checks;
230 Объявляет — const int nn = 1;
232 Вызывает Logger::info("KMeansTree using params: max_iterations=%d, branching=%d\n", get_param<int>(cost.params,"iterations"), get_param<int>(cost.params,"branching"))
235 Объявляет — KMeansIndex<Distance> kmeans(sampledDataset_, cost.params, distance_);
237 Вызывает t.start()
238 Вызывает kmeans.buildIndex()
239 Вызывает t.stop()
240 Объявляет — float buildTime = (float)t.value;
243 Объявляет — float searchTime = test_index_precision(kmeans, sampledDataset_, testDataset_, gt_matches_, target_precision_, checks, distance_, nn);
245 Объявляет — float datasetMemory = float(sampledDataset_.rows * sampledDataset_.cols * sizeof(float));
246 Записывает в cost.memoryCost значение (kmeans.usedMemory() + datasetMemory) / datasetMemory
247 Записывает в cost.searchTimeCost значение searchTime
248 Записывает в cost.buildTimeCost значение buildTime
249 Вызывает Logger::info("KMeansTree buildTime=%g, searchTime=%g, build_weight=%g\n", buildTime, searchTime, build_weight_)
```

<a id="sym-712413"></a>

## cvflann::AutotunedIndex::evaluate_kdtree

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/autotuned_index.h, строка 253 · function

```
void cvflann::AutotunedIndex::evaluate_kdtree(CostData & cost)
```

AST · строки 253–275

```
255 Объявляет — StartStopTimer t;
256 Объявляет — int checks;
257 Объявляет — const int nn = 1;
259 Вызывает Logger::info("KDTree using params: trees=%d\n", get_param<int>(cost.params,"trees"))
260 Объявляет — KDTreeIndex<Distance> kdtree(sampledDataset_, cost.params, distance_);
262 Вызывает t.start()
263 Вызывает kdtree.buildIndex()
264 Вызывает t.stop()
265 Объявляет — float buildTime = (float)t.value;
268 Объявляет — float searchTime = test_index_precision(kdtree, sampledDataset_, testDataset_, gt_matches_, target_precision_, checks, distance_, nn);
270 Объявляет — float datasetMemory = float(sampledDataset_.rows * sampledDataset_.cols * sizeof(float));
271 Записывает в cost.memoryCost значение (kdtree.usedMemory() + datasetMemory) / datasetMemory
272 Записывает в cost.searchTimeCost значение searchTime
273 Записывает в cost.buildTimeCost значение buildTime
274 Вызывает Logger::info("KDTree buildTime=%g, searchTime=%g\n", buildTime, searchTime)
```

<a id="sym-712414"></a>

## cvflann::AutotunedIndex::optimizeKMeans

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/autotuned_index.h, строка 326 · function

```
void cvflann::AutotunedIndex::optimizeKMeans(std::vector<CostData> & costs)
```

AST · строки 326–371

```
328 Вызывает Logger::info("KMEANS, Step 1: Exploring parameter space\n")
331 Объявляет — int maxIterations[] = { 1, 5, 10, 15 };
332 Объявляет — int branchingFactors[] = { 16, 32, 64, 128, 256 };
334 Объявляет — int kmeansParamSpaceSize = FLANN_ARRAY_LEN(maxIterations) * FLANN_ARRAY_LEN(branchingFactors);
335 Вызывает costs.reserve(costs.size() + kmeansParamSpaceSize)
338 Цикл — for (size_t i = 0; i < FLANN_ARRAY_LEN(maxIterations); ++i)
339   Цикл — for (size_t j = 0; j < FLANN_ARRAY_LEN(branchingFactors); ++j)
340     Объявляет — CostData cost;
341     Записывает в cost.params["algorithm"] значение FLANN_INDEX_KMEANS
342     Записывает в cost.params["centers_init"] значение FLANN_CENTERS_RANDOM
343     Записывает в cost.params["iterations"] значение maxIterations[i]
344     Записывает в cost.params["branching"] значение branchingFactors[j]
346     Вызывает evaluate_kmeans(cost)
347     Вызывает costs.push_back(cost)
```

<a id="sym-712415"></a>

## cvflann::AutotunedIndex::optimizeKDTree

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/autotuned_index.h, строка 374 · function

```
void cvflann::AutotunedIndex::optimizeKDTree(std::vector<CostData> & costs)
```

AST · строки 374–409

```
376 Вызывает Logger::info("KD-TREE, Step 1: Exploring parameter space\n")
379 Объявляет — int testTrees[] = { 1, 4, 8, 16, 32 };
382 Цикл — for (size_t i = 0; i < FLANN_ARRAY_LEN(testTrees); ++i)
383   Объявляет — CostData cost;
384   Записывает в cost.params["algorithm"] значение FLANN_INDEX_KDTREE
385   Записывает в cost.params["trees"] значение testTrees[i]
387   Вызывает evaluate_kdtree(cost)
388   Вызывает costs.push_back(cost)
```

<a id="sym-712416"></a>

## cvflann::AutotunedIndex::estimateBuildParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/autotuned_index.h, строка 416 · function

```
IndexParams cvflann::AutotunedIndex::estimateBuildParams()
```

AST · строки 416–485

```
418 Объявляет — std::vector<CostData> costs;
420 Объявляет — int sampleSize = int(sample_fraction_ * dataset_.rows);
421 Объявляет — int testSampleSize = std::min(sampleSize / 10, 1000);
423 Вызывает Logger::info("Entering autotuning, dataset size: %d, sampleSize: %d, testSampleSize: %d, target precision: %g\n", dataset_.rows, sampleSize, testSampleSize, target_precision_)
427 Если (testSampleSize < 10)
428   Вызывает Logger::info("Choosing linear, dataset too small\n")
429   Возвращает LinearIndexParams()
433 Записывает в sampledDataset_ значение random_sample(dataset_, sampleSize)
435 Записывает в testDataset_ значение random_sample(sampledDataset_, testSampleSize, true)
438 Вызывает Logger::info("Computing ground truth... \n")
439 Записывает в gt_matches_ значение Matrix<int>(new int[testDataset_.rows], testDataset_.rows, 1)
440 Объявляет — StartStopTimer t;
441 Вызывает t.start()
442 Вызывает compute_ground_truth<Distance>(sampledDataset_, testDataset_, gt_matches_, 0, distance_)
443 Вызывает t.stop()
445 Объявляет — CostData linear_cost;
446 Записывает в linear_cost.searchTimeCost значение (float)t.value
447 Записывает в linear_cost.buildTimeCost значение 0
448 Записывает в linear_cost.memoryCost значение 0
449 Записывает в linear_cost.params["algorithm"] значение FLANN_INDEX_LINEAR
451 Вызывает costs.push_back(linear_cost)
454 Вызывает Logger::info("Autotuning parameters...\n")
456 Вызывает optimizeKMeans(costs)
457 Вызывает optimizeKDTree(costs)
459 Объявляет — float bestTimeCost = costs[0].searchTimeCost;
460 Цикл — for (size_t i = 0; i < costs.size(); ++i)
461   Объявляет — float timeCost = costs[i].buildTimeCost * build_weight_ + costs[i].searchTimeCost;
462   Если (timeCost < bestTimeCost)
463     Записывает в bestTimeCost значение timeCost
467 Объявляет — float bestCost = costs[0].searchTimeCost / bestTimeCost;
468 Объявляет — IndexParams bestParams = costs[0].params;
469 Если (bestTimeCost > 0)
470   Цикл — for (size_t i = 0; i < costs.size(); ++i)
471     Объявляет — float crtCost = (costs[i].buildTimeCost * build_weight_ + costs[i].searchTimeCost) / bestTimeCost + memory_weight_ * costs[i].memoryCost;
473     Если (crtCost < bestCost)
474       Записывает в bestCost значение crtCost
475       Записывает в bestParams значение costs[i].params
480 Операция — delete[] gt_matches_.data
481 Операция — delete[] testDataset_.data
482 Операция — delete[] sampledDataset_.data
484 Возвращает bestParams
```

<a id="sym-712417"></a>

## cvflann::AutotunedIndex::estimateSearchParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/autotuned_index.h, строка 494 · function

```
float cvflann::AutotunedIndex::estimateSearchParams(SearchParams & searchParams)
```

AST · строки 494–559

```
496 Объявляет — const int nn = 1;
497 Объявляет — const size_t SAMPLE_COUNT = 1000;
499 Вызывает CV_Assert(bestIndex_ != NULL && "Requires a valid index")
501 Объявляет — float speedup = 0;
503 Объявляет — int samples = (int)std::min(dataset_.rows / 10, SAMPLE_COUNT);
504 Если (samples > 0)
505   Объявляет — Matrix<ElementType> testDataset = random_sample(dataset_, samples);
507   Вызывает Logger::info("Computing ground truth\n")
510   Объявляет — Matrix<int> gt_matches(new int[testDataset.rows], testDataset.rows, 1);
511   Объявляет — StartStopTimer t;
512   Вызывает t.start()
513   Вызывает compute_ground_truth<Distance>(dataset_, testDataset, gt_matches, 1, distance_)
514   Вызывает t.stop()
515   Объявляет — float linear = (float)t.value;
517   Объявляет — int checks;
518   Вызывает Logger::info("Estimating number of checks\n")
520   Объявляет — float searchTime;
521   Объявляет — float cb_index;
522   Если (bestIndex_->getType() == FLANN_INDEX_KMEANS)
523     Вызывает Logger::info("KMeans algorithm, estimating cluster border factor\n")
524     Объявляет — KMeansIndex<Distance>* kmeans = (KMeansIndex<Distance>*)bestIndex_;
525     Объявляет — float bestSearchTime = -1;
526     Объявляет — float best_cb_index = -1;
527     Объявляет — int best_checks = -1;
528     Цикл — for (cb_index = 0; cb_index < 1.1f; cb_index += 0.2f)
529       Вызывает kmeans->set_cb_index(cb_index)
530       Записывает в searchTime значение test_index_precision(*kmeans, dataset_, testDataset, gt_matches, target_precision_, checks, distance_, nn, 1)
531       Если ((searchTime < bestSearchTime) || (bestSearchTime == -1))
532         Записывает в bestSearchTime значение searchTime
533         Записывает в best_cb_index значение cb_index
534         Записывает в best_checks значение checks
537     Записывает в searchTime значение bestSearchTime
538     Записывает в cb_index значение best_cb_index
539     Записывает в checks значение best_checks
541     Вызывает kmeans->set_cb_index(best_cb_index)
542     Вызывает Logger::info("Optimum cb_index: %g\n", cb_index)
543     Записывает в bestParams_["cb_index"] значение cb_index
545   Иначе
546     Записывает в searchTime значение test_index_precision(*bestIndex_, dataset_, testDataset, gt_matches, target_precision_, checks, distance_, nn, 1)
549   Вызывает Logger::info("Required number of checks: %d \n", checks)
550   Записывает в searchParams["checks"] значение checks
552   Записывает в speedup значение linear / searchTime
554   Операция — delete[] gt_matches.data
555   Операция — delete[] testDataset.data
558 Возвращает speedup
```

<a id="sym-712418"></a>

## cvflann::CompositeIndexParams::CompositeIndexParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/composite_index.h, строка 48 · function

```
cvflann::CompositeIndexParams::CompositeIndexParams(int trees=4,int branching=32,int iterations=11,flann_centers_init_t centers_init=FLANN_CENTERS_RANDOM,float cb_index=0.2)
```

AST · строки 48–62

```
51 Записывает в (*this)["algorithm"] значение FLANN_INDEX_KMEANS
53 Записывает в (*this)["trees"] значение trees
55 Записывает в (*this)["branching"] значение branching
57 Записывает в (*this)["iterations"] значение iterations
59 Записывает в (*this)["centers_init"] значение centers_init
61 Записывает в (*this)["cb_index"] значение cb_index
```

<a id="sym-712419"></a>

## cvflann::CompositeIndex::CompositeIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/composite_index.h, строка 85 · function

```
cvflann::CompositeIndex::CompositeIndex(const Matrix<ElementType> & inputData,const IndexParams & params=CompositeIndexParams (),Distance d=Distance ())
```

AST · строки 85–91

```
86 Инициализирует — : index_params_(params)
88 Записывает в kdtree_index_ значение new KDTreeIndex<Distance>(inputData, params, d)
89 Записывает в kmeans_index_ значение new KMeansIndex<Distance>(inputData, params, d)
```

<a id="sym-712420"></a>

## cvflann::CompositeIndex::CompositeIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/composite_index.h, строка 93 · prototype

```
cvflann::CompositeIndex::CompositeIndex(const CompositeIndex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-712421"></a>

## cvflann::CompositeIndex::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/composite_index.h, строка 94 · prototype

```
CompositeIndex & cvflann::CompositeIndex::operator =(const CompositeIndex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-712422"></a>

## cvflann::CompositeIndex::~CompositeIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/composite_index.h, строка 96 · function

```
cvflann::CompositeIndex::~CompositeIndex()
```

AST · строки 96–100

```
98 Операция — delete kdtree_index_
99 Операция — delete kmeans_index_
```

<a id="sym-712423"></a>

## cvflann::CompositeIndex::getType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/composite_index.h, строка 105 · function

```
flann_algorithm_t cvflann::CompositeIndex::getType() const
```

AST · строки 105–108

```
107 Возвращает FLANN_INDEX_COMPOSITE
```

<a id="sym-712424"></a>

## cvflann::CompositeIndex::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/composite_index.h, строка 113 · function

```
size_t cvflann::CompositeIndex::size() const
```

Возвращает результат kdtree_index_->size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает kdtree_index_->size()
```

<a id="sym-712425"></a>

## cvflann::CompositeIndex::veclen

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/composite_index.h, строка 121 · function

```
size_t cvflann::CompositeIndex::veclen() const
```

Возвращает результат kdtree_index_->veclen без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает kdtree_index_->veclen()
```

<a id="sym-712426"></a>

## cvflann::CompositeIndex::usedMemory

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/composite_index.h, строка 129 · function

```
int cvflann::CompositeIndex::usedMemory() const
```

AST · строки 129–132

```
131 Возвращает kmeans_index_->usedMemory() + kdtree_index_->usedMemory()
```

<a id="sym-712427"></a>

## cvflann::CompositeIndex::buildIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/composite_index.h, строка 137 · function

```
void cvflann::CompositeIndex::buildIndex()
```

AST · строки 137–143

```
139 Вызывает Logger::info("Building kmeans tree...\n")
140 Вызывает kmeans_index_->buildIndex()
141 Вызывает Logger::info("Building kdtree tree...\n")
142 Вызывает kdtree_index_->buildIndex()
```

<a id="sym-712428"></a>

## cvflann::CompositeIndex::saveIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/composite_index.h, строка 149 · function

```
void cvflann::CompositeIndex::saveIndex(FILE * stream)
```

AST · строки 149–153

```
151 Вызывает kmeans_index_->saveIndex(stream)
152 Вызывает kdtree_index_->saveIndex(stream)
```

<a id="sym-712429"></a>

## cvflann::CompositeIndex::loadIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/composite_index.h, строка 159 · function

```
void cvflann::CompositeIndex::loadIndex(FILE * stream)
```

AST · строки 159–163

```
161 Вызывает kmeans_index_->loadIndex(stream)
162 Вызывает kdtree_index_->loadIndex(stream)
```

<a id="sym-712430"></a>

## cvflann::CompositeIndex::getParameters

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/composite_index.h, строка 168 · function

```
IndexParams cvflann::CompositeIndex::getParameters() const
```

AST · строки 168–171

```
170 Возвращает index_params_
```

<a id="sym-712431"></a>

## cvflann::CompositeIndex::findNeighbors

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/composite_index.h, строка 176 · function

```
void cvflann::CompositeIndex::findNeighbors(ResultSet<DistanceType> & result,const ElementType * vec,const SearchParams & searchParams)
```

AST · строки 176–180

```
178 Вызывает kmeans_index_->findNeighbors(result, vec, searchParams)
179 Вызывает kdtree_index_->findNeighbors(result, vec, searchParams)
```

<a id="sym-712432"></a>

## cvflann::abs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 60 · function

```
T cvflann::abs(T x)
```

AST · строки 60–60

```
60 Возвращает (x<0) ? -x : x
```

<a id="sym-712433"></a>

## cvflann::abs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 63 · function

```
int cvflann::abs(int x)
```

AST · строки 63–63

```
63 Возвращает ::abs(x)
```

<a id="sym-712434"></a>

## cvflann::abs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 66 · function

```
float cvflann::abs(float x)
```

Возвращает результат fabsf с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–66

```
66 Возвращает fabsf(x)
```

<a id="sym-712435"></a>

## cvflann::abs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 69 · function

```
double cvflann::abs(double x)
```

Возвращает результат fabs с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает fabs(x)
```

<a id="sym-712436"></a>

## cvflann::round

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 73 · function

```
TargetType cvflann::round(float x)
```

AST · строки 73–73

```
73 Возвращает static_cast<TargetType>(x)
```

<a id="sym-712437"></a>

## cvflann::round

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 76 · function

```
unsigned int cvflann::round(float x)
```

AST · строки 76–76

```
76 Возвращает static_cast<unsigned int>(x + 0.5f)
```

<a id="sym-712438"></a>

## cvflann::round

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 79 · function

```
unsigned short cvflann::round(float x)
```

AST · строки 79–79

```
79 Возвращает static_cast<unsigned short>(x + 0.5f)
```

<a id="sym-712439"></a>

## cvflann::round

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 82 · function

```
unsigned char cvflann::round(float x)
```

AST · строки 82–82

```
82 Возвращает static_cast<unsigned char>(x + 0.5f)
```

<a id="sym-712440"></a>

## cvflann::round

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 85 · function

```
long long cvflann::round(float x)
```

AST · строки 85–85

```
85 Возвращает static_cast<long long>(x + 0.5f)
```

<a id="sym-712441"></a>

## cvflann::round

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 88 · function

```
long cvflann::round(float x)
```

AST · строки 88–88

```
88 Возвращает static_cast<long>(x + 0.5f)
```

<a id="sym-712442"></a>

## cvflann::round

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 91 · function

```
int cvflann::round(float x)
```

AST · строки 91–91

```
91 Возвращает static_cast<int>(x + 0.5f) - (x<0)
```

<a id="sym-712443"></a>

## cvflann::round

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 94 · function

```
short cvflann::round(float x)
```

AST · строки 94–94

```
94 Возвращает static_cast<short>(x + 0.5f) - (x<0)
```

<a id="sym-712444"></a>

## cvflann::round

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 97 · function

```
char cvflann::round(float x)
```

AST · строки 97–97

```
97 Возвращает static_cast<char>(x + 0.5f) - (x<0)
```

<a id="sym-712445"></a>

## cvflann::round

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 101 · function

```
TargetType cvflann::round(double x)
```

AST · строки 101–101

```
101 Возвращает static_cast<TargetType>(x)
```

<a id="sym-712446"></a>

## cvflann::round

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 104 · function

```
unsigned int cvflann::round(double x)
```

AST · строки 104–104

```
104 Возвращает static_cast<unsigned int>(x + 0.5)
```

<a id="sym-712447"></a>

## cvflann::round

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 107 · function

```
unsigned short cvflann::round(double x)
```

AST · строки 107–107

```
107 Возвращает static_cast<unsigned short>(x + 0.5)
```

<a id="sym-712448"></a>

## cvflann::round

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 110 · function

```
unsigned char cvflann::round(double x)
```

AST · строки 110–110

```
110 Возвращает static_cast<unsigned char>(x + 0.5)
```

<a id="sym-712449"></a>

## cvflann::round

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 113 · function

```
long long cvflann::round(double x)
```

AST · строки 113–113

```
113 Возвращает static_cast<long long>(x + 0.5)
```

<a id="sym-712450"></a>

## cvflann::round

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 116 · function

```
long cvflann::round(double x)
```

AST · строки 116–116

```
116 Возвращает static_cast<long>(x + 0.5)
```

<a id="sym-712451"></a>

## cvflann::round

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 119 · function

```
int cvflann::round(double x)
```

AST · строки 119–119

```
119 Возвращает static_cast<int>(x + 0.5) - (x<0)
```

<a id="sym-712452"></a>

## cvflann::round

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 122 · function

```
short cvflann::round(double x)
```

AST · строки 122–122

```
122 Возвращает static_cast<short>(x + 0.5) - (x<0)
```

<a id="sym-712453"></a>

## cvflann::round

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 125 · function

```
char cvflann::round(double x)
```

AST · строки 125–125

```
125 Возвращает static_cast<char>(x + 0.5) - (x<0)
```

<a id="sym-712454"></a>

## cvflann::ZeroIterator::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 170 · function

```
T cvflann::ZeroIterator::operator *()
```

AST · строки 170–173

```
172 Возвращает 0
```

<a id="sym-712455"></a>

## cvflann::ZeroIterator::operator []

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 175 · function

```
T cvflann::ZeroIterator::operator [](int)
```

AST · строки 175–178

```
177 Возвращает 0
```

<a id="sym-712456"></a>

## cvflann::ZeroIterator::operator ++

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 180 · function

```
const ZeroIterator<T> & cvflann::ZeroIterator::operator ++()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 180–183

```
182 Возвращает *this
```

<a id="sym-712457"></a>

## cvflann::ZeroIterator::operator ++

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 185 · function

```
ZeroIterator<T> cvflann::ZeroIterator::operator ++(int)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 185–188

```
187 Возвращает *this
```

<a id="sym-712458"></a>

## cvflann::ZeroIterator::operator +=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 190 · function

```
ZeroIterator<T> & cvflann::ZeroIterator::operator +=(int)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 190–193

```
192 Возвращает *this
```

<a id="sym-712459"></a>

## cvflann::L2_Simple::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 216 · function

```
ResultType cvflann::L2_Simple::operator ()(Iterator1 a,Iterator2 b,size_t size,ResultType=-1) const
```

AST · строки 216–225

```
218 Объявляет — ResultType result = ResultType();
219 Объявляет — ResultType diff;
220 Цикл — for(size_t i = 0; i < size; ++i )
221   Записывает в diff значение (ResultType)(*a++ - *b++)
222   Обновляет result операцией += с diff*diff
224 Возвращает result
```

<a id="sym-712460"></a>

## cvflann::L2_Simple::accum_dist

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 228 · function

```
ResultType cvflann::L2_Simple::accum_dist(const U & a,const V & b,int) const
```

AST · строки 228–231

```
230 Возвращает (a-b)*(a-b)
```

<a id="sym-712461"></a>

## cvflann::L2::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 259 · function

```
ResultType cvflann::L2::operator ()(Iterator1 a,Iterator2 b,size_t size,ResultType worst_dist=-1) const
```

AST · строки 259–286

```
261 Объявляет — ResultType result = ResultType();
262 Объявляет — ResultType diff0, diff1, diff2, diff3;
263 Объявляет — Iterator1 last = a + size;
264 Объявляет — Iterator1 lastgroup = last - 3;
267 Цикл с условием — while (a < lastgroup)
268   Записывает в diff0 значение (ResultType)(a[0] - b[0])
269   Записывает в diff1 значение (ResultType)(a[1] - b[1])
270   Записывает в diff2 значение (ResultType)(a[2] - b[2])
271   Записывает в diff3 значение (ResultType)(a[3] - b[3])
272   Обновляет result операцией += с diff0 * diff0 + diff1 * diff1 + diff2 * diff2 + diff3 * diff3
273   Обновляет a операцией += с 4
274   Обновляет b операцией += с 4
276   Если ((worst_dist>0)&&(result>worst_dist))
277     Возвращает result
281 Цикл с условием — while (a < last)
282   Записывает в diff0 значение (ResultType)(*a++ - *b++)
283   Обновляет result операцией += с diff0 * diff0
285 Возвращает result
```

<a id="sym-712462"></a>

## cvflann::L2::accum_dist

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 295 · function

```
ResultType cvflann::L2::accum_dist(const U & a,const V & b,int) const
```

AST · строки 295–298

```
297 Возвращает (a-b)*(a-b)
```

<a id="sym-712463"></a>

## cvflann::L1::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 322 · function

```
ResultType cvflann::L1::operator ()(Iterator1 a,Iterator2 b,size_t size,ResultType worst_dist=-1) const
```

AST · строки 322–349

```
324 Объявляет — ResultType result = ResultType();
325 Объявляет — ResultType diff0, diff1, diff2, diff3;
326 Объявляет — Iterator1 last = a + size;
327 Объявляет — Iterator1 lastgroup = last - 3;
330 Цикл с условием — while (a < lastgroup)
331   Записывает в diff0 значение (ResultType)abs(a[0] - b[0])
332   Записывает в diff1 значение (ResultType)abs(a[1] - b[1])
333   Записывает в diff2 значение (ResultType)abs(a[2] - b[2])
334   Записывает в diff3 значение (ResultType)abs(a[3] - b[3])
335   Обновляет result операцией += с diff0 + diff1 + diff2 + diff3
336   Обновляет a операцией += с 4
337   Обновляет b операцией += с 4
339   Если ((worst_dist>0)&&(result>worst_dist))
340     Возвращает result
344 Цикл с условием — while (a < last)
345   Записывает в diff0 значение (ResultType)abs(*a++ - *b++)
346   Обновляет result операцией += с diff0
348 Возвращает result
```

<a id="sym-712464"></a>

## cvflann::L1::accum_dist

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 355 · function

```
ResultType cvflann::L1::accum_dist(const U & a,const V & b,int) const
```

Возвращает результат abs с аргументами a-b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 355–358

```
357 Возвращает abs(a-b)
```

<a id="sym-712465"></a>

## cvflann::MinkowskiDistance::MinkowskiDistance

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 375 · function

```
cvflann::MinkowskiDistance::MinkowskiDistance(int order_)
```

AST · строки 375–375

```
375 Инициализирует — : order(order_)
375 Пустое тело функции.
```

<a id="sym-712466"></a>

## cvflann::MinkowskiDistance::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 387 · function

```
ResultType cvflann::MinkowskiDistance::operator ()(Iterator1 a,Iterator2 b,size_t size,ResultType worst_dist=-1) const
```

AST · строки 387–414

```
389 Объявляет — ResultType result = ResultType();
390 Объявляет — ResultType diff0, diff1, diff2, diff3;
391 Объявляет — Iterator1 last = a + size;
392 Объявляет — Iterator1 lastgroup = last - 3;
395 Цикл с условием — while (a < lastgroup)
396   Записывает в diff0 значение (ResultType)abs(a[0] - b[0])
397   Записывает в diff1 значение (ResultType)abs(a[1] - b[1])
398   Записывает в diff2 значение (ResultType)abs(a[2] - b[2])
399   Записывает в diff3 значение (ResultType)abs(a[3] - b[3])
400   Обновляет result операцией += с pow(diff0,order) + pow(diff1,order) + pow(diff2,order) + pow(diff3,order)
401   Обновляет a операцией += с 4
402   Обновляет b операцией += с 4
404   Если ((worst_dist>0)&&(result>worst_dist))
405     Возвращает result
409 Цикл с условием — while (a < last)
410   Записывает в diff0 значение (ResultType)abs(*a++ - *b++)
411   Обновляет result операцией += с pow(diff0,order)
413 Возвращает result
```

<a id="sym-712467"></a>

## cvflann::MinkowskiDistance::accum_dist

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 420 · function

```
ResultType cvflann::MinkowskiDistance::accum_dist(const U & a,const V & b,int) const
```

AST · строки 420–423

```
422 Возвращает pow(static_cast<ResultType>(abs(a-b)),order)
```

<a id="sym-712468"></a>

## cvflann::MaxDistance::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 444 · function

```
ResultType cvflann::MaxDistance::operator ()(Iterator1 a,Iterator2 b,size_t size,ResultType worst_dist=-1) const
```

AST · строки 444–474

```
446 Объявляет — ResultType result = ResultType();
447 Объявляет — ResultType diff0, diff1, diff2, diff3;
448 Объявляет — Iterator1 last = a + size;
449 Объявляет — Iterator1 lastgroup = last - 3;
452 Цикл с условием — while (a < lastgroup)
453   Записывает в diff0 значение abs(a[0] - b[0])
454   Записывает в diff1 значение abs(a[1] - b[1])
455   Записывает в diff2 значение abs(a[2] - b[2])
456   Записывает в diff3 значение abs(a[3] - b[3])
457   Если (diff0>result)
457     Записывает в result значение diff0
458   Если (diff1>result)
458     Записывает в result значение diff1
459   Если (diff2>result)
459     Записывает в result значение diff2
460   Если (diff3>result)
460     Записывает в result значение diff3
461   Обновляет a операцией += с 4
462   Обновляет b операцией += с 4
464   Если ((worst_dist>0)&&(result>worst_dist))
465     Возвращает result
469 Цикл с условием — while (a < last)
470   Записывает в diff0 значение abs(*a++ - *b++)
471   Записывает в result значение (diff0>result) ? diff0 : result
473 Возвращает result
```

<a id="sym-712469"></a>

## cvflann::HammingLUT::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 499 · function

```
ResultType cvflann::HammingLUT::operator ()(const unsigned char * a,const Iterator2 b,size_t size) const
```

AST · строки 499–518

```
501 Объявляет — static const uchar popCountTable[] = { 0, 1, 1, 2, 1, 2, 2, 3, 1, 2, 2, 3, 2, 3, 3, 4, 1, 2, 2, 3, 2, 3, 3, 4, 2, 3, 3, 4, 3, 4, 4, 5, 1, 2, 2, 3, 2, 3, 3, 4, 2, 3, 3, 4, 3, 4, 4, 5, 2, 3, 3, 4, 3, 4, 4, 5, 3, 4, 4, 5, 4, 5, 5, 6, 1, 2, 2, 3, 2, 3, 3, 4, 2, 3, 3, 4, 3, 4, 4, 5, 2, 3, 3, 4, 3, 4, 4, 5, 3, 4, 4, 5, 4, 5, 5, 6, 2, 3, 3, 4, 3, 4, 4, 5, 3, 4, 4, 5, 4, 5, 5, 6, 3, 4, 4, 5, 4, 5, 5, 6, 4, 5, 5, 6, 5, 6, 6, 7, 1, 2, 2, 3, 2, 3, 3, 4, 2, 3, 3, 4, 3, 4, 4, 5, 2, 3, 3, 4, 3, 4, 4, 5, 3, 4, 4, 5, 4, 5, 5, 6, 2, 3, 3, 4, 3, 4, 4, 5, 3, 4, 4, 5, 4, 5, 5, 6, 3, 4, 4, 5, 4, 5, 5, 6, 4, 5, 5, 6, 5, 6, 6, 7, 2, 3, 3, 4, 3, 4, 4, 5, 3, 4, 4, 5, 4, 5, 5, 6, 3, 4, 4, 5, 4, 5, 5, 6, 4, 5, 5, 6, 5, 6, 6, 7, 3, 4, 4, 5, 4, 5, 5, 6, 4, 5, 5, 6, 5, 6, 6, 7, 4, 5, 5, 6, 5, 6, 6, 7, 5, 6, 6, 7, 6, 7, 7, 8 };
512 Объявляет — ResultType result = 0;
513 Объявляет — const unsigned char* b2 = reinterpret_cast<const unsigned char*> (b);
514 Цикл — for (size_t i = 0; i < size; i++)
515   Обновляет result операцией += с popCountTable[a[i] ^ b2[i]]
517 Возвращает result
```

<a id="sym-712470"></a>

## cvflann::HammingLUT::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 521 · function

```
ResultType cvflann::HammingLUT::operator ()(const unsigned char * a,const ZeroIterator<unsigned char> b,size_t size) const
```

AST · строки 521–540

```
523 Операция — (void)b
524 Объявляет — static const uchar popCountTable[] = { 0, 1, 1, 2, 1, 2, 2, 3, 1, 2, 2, 3, 2, 3, 3, 4, 1, 2, 2, 3, 2, 3, 3, 4, 2, 3, 3, 4, 3, 4, 4, 5, 1, 2, 2, 3, 2, 3, 3, 4, 2, 3, 3, 4, 3, 4, 4, 5, 2, 3, 3, 4, 3, 4, 4, 5, 3, 4, 4, 5, 4, 5, 5, 6, 1, 2, 2, 3, 2, 3, 3, 4, 2, 3, 3, 4, 3, 4, 4, 5, 2, 3, 3, 4, 3, 4, 4, 5, 3, 4, 4, 5, 4, 5, 5, 6, 2, 3, 3, 4, 3, 4, 4, 5, 3, 4, 4, 5, 4, 5, 5, 6, 3, 4, 4, 5, 4, 5, 5, 6, 4, 5, 5, 6, 5, 6, 6, 7, 1, 2, 2, 3, 2, 3, 3, 4, 2, 3, 3, 4, 3, 4, 4, 5, 2, 3, 3, 4, 3, 4, 4, 5, 3, 4, 4, 5, 4, 5, 5, 6, 2, 3, 3, 4, 3, 4, 4, 5, 3, 4, 4, 5, 4, 5, 5, 6, 3, 4, 4, 5, 4, 5, 5, 6, 4, 5, 5, 6, 5, 6, 6, 7, 2, 3, 3, 4, 3, 4, 4, 5, 3, 4, 4, 5, 4, 5, 5, 6, 3, 4, 4, 5, 4, 5, 5, 6, 4, 5, 5, 6, 5, 6, 6, 7, 3, 4, 4, 5, 4, 5, 5, 6, 4, 5, 5, 6, 5, 6, 6, 7, 4, 5, 5, 6, 5, 6, 6, 7, 5, 6, 6, 7, 6, 7, 7, 8 };
535 Объявляет — ResultType result = 0;
536 Цикл — for (size_t i = 0; i < size; i++)
537   Обновляет result операцией += с popCountTable[a[i]]
539 Возвращает result
```

<a id="sym-712471"></a>

## cvflann::Hamming::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 559 · function

```
ResultType cvflann::Hamming::operator ()(const Iterator1 a,const Iterator2 b,size_t size,ResultType=-1) const
```

AST · строки 559–606

```
561 Объявляет — ResultType result = 0;
562 Ветка препроцессора — #if defined(__ARM_NEON__) && !defined(__CUDACC__)
564   Объявляет — const unsigned char* a2 = reinterpret_cast<const unsigned char*> (a);
565   Объявляет — const unsigned char* b2 = reinterpret_cast<const unsigned char*> (b);
566   Объявляет — uint32x4_t bits = vmovq_n_u32(0);
567   Цикл — for (size_t i = 0; i < size; i += 16)
568     Объявляет — uint8x16_t A_vec = vld1q_u8 (a2 + i);
569     Объявляет — uint8x16_t B_vec = vld1q_u8 (b2 + i);
570     Объявляет — uint8x16_t AxorB = veorq_u8 (A_vec, B_vec);
571     Объявляет — uint8x16_t bitsSet = vcntq_u8 (AxorB);
572     Объявляет — uint16x8_t bitSet8 = vpaddlq_u8 (bitsSet);
573     Объявляет — uint32x4_t bitSet4 = vpaddlq_u16 (bitSet8);
574     Записывает в bits значение vaddq_u32(bits, bitSet4)
576   Объявляет — uint64x2_t bitSet2 = vpaddlq_u32 (bits);
577   Записывает в result значение vgetq_lane_s32 (vreinterpretq_s32_u64(bitSet2),0)
578   Обновляет result операцией += с vgetq_lane_s32 (vreinterpretq_s32_u64(bitSet2),2)
580   Ветка препроцессора — #elif defined(__GNUC__)
583     Операция — typedef unsigned long long pop_t;
584     Объявляет — const size_t modulo = size % sizeof(pop_t);
585     Объявляет — const pop_t* a2 = reinterpret_cast<const pop_t*> (a);
586     Объявляет — const pop_t* b2 = reinterpret_cast<const pop_t*> (b);
587     Объявляет — const pop_t* a2_end = a2 + (size / sizeof(pop_t));
589     Цикл — for (; a2 != a2_end; ++a2, ++b2)
589       Обновляет result операцией += с __builtin_popcountll((*a2) ^ (*b2))
591     Если (modulo)
594       Объявляет — pop_t a_final = 0, b_final = 0;
595       Вызывает memcpy(&a_final, a2, modulo)
596       Вызывает memcpy(&b_final, b2, modulo)
597       Обновляет result операцией += с __builtin_popcountll(a_final ^ b_final)
600     Ветка препроцессора — #else // NO NEON and NOT GNUC
601       Объявляет — HammingLUT lut;
602       Записывает в result значение lut(reinterpret_cast<const unsigned char*> (a), reinterpret_cast<const unsigned char*> (b), size)
605 Возвращает result
```

<a id="sym-712472"></a>

## cvflann::Hamming::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 610 · function

```
ResultType cvflann::Hamming::operator ()(const Iterator1 a,ZeroIterator<unsigned char> b,size_t size,ResultType=-1) const
```

AST · строки 610–652

```
612 Операция — (void)b
613 Объявляет — ResultType result = 0;
614 Ветка препроцессора — #if defined(__ARM_NEON__) && !defined(__CUDACC__)
616   Объявляет — const unsigned char* a2 = reinterpret_cast<const unsigned char*> (a);
617   Объявляет — uint32x4_t bits = vmovq_n_u32(0);
618   Цикл — for (size_t i = 0; i < size; i += 16)
619     Объявляет — uint8x16_t A_vec = vld1q_u8 (a2 + i);
620     Объявляет — uint8x16_t bitsSet = vcntq_u8 (A_vec);
621     Объявляет — uint16x8_t bitSet8 = vpaddlq_u8 (bitsSet);
622     Объявляет — uint32x4_t bitSet4 = vpaddlq_u16 (bitSet8);
623     Записывает в bits значение vaddq_u32(bits, bitSet4)
625   Объявляет — uint64x2_t bitSet2 = vpaddlq_u32 (bits);
626   Записывает в result значение vgetq_lane_s32 (vreinterpretq_s32_u64(bitSet2),0)
627   Обновляет result операцией += с vgetq_lane_s32 (vreinterpretq_s32_u64(bitSet2),2)
629   Ветка препроцессора — #elif defined(__GNUC__)
632     Операция — typedef unsigned long long pop_t;
633     Объявляет — const size_t modulo = size % sizeof(pop_t);
634     Объявляет — const pop_t* a2 = reinterpret_cast<const pop_t*> (a);
635     Объявляет — const pop_t* a2_end = a2 + (size / sizeof(pop_t));
637     Цикл — for (; a2 != a2_end; ++a2)
637       Обновляет result операцией += с __builtin_popcountll(*a2)
639     Если (modulo)
642       Объявляет — pop_t a_final = 0;
643       Вызывает memcpy(&a_final, a2, modulo)
644       Обновляет result операцией += с __builtin_popcountll(a_final)
647     Ветка препроцессора — #else // NO NEON and NOT GNUC
648       Объявляет — HammingLUT lut;
649       Записывает в result значение lut(reinterpret_cast<const unsigned char*> (a), b, size)
651 Возвращает result
```

<a id="sym-712473"></a>

## cvflann::Hamming2::popcnt32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 667 · function

```
unsigned int cvflann::Hamming2::popcnt32(uint32_t n) const
```

AST · строки 667–672

```
669 Обновляет n операцией -= с ((n >> 1) & 0x55555555)
670 Записывает в n значение (n & 0x33333333) + ((n >> 2) & 0x33333333)
671 Возвращает (((n + (n >> 4))& 0xF0F0F0F)* 0x1010101) >> 24
```

<a id="sym-712474"></a>

## cvflann::Hamming2::popcnt64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 675 · function

```
unsigned int cvflann::Hamming2::popcnt64(uint64_t n) const
```

AST · строки 675–680

```
677 Обновляет n операцией -= с ((n >> 1) & 0x5555555555555555)
678 Записывает в n значение (n & 0x3333333333333333) + ((n >> 2) & 0x3333333333333333)
679 Возвращает (((n + (n >> 4))& 0x0f0f0f0f0f0f0f0f)* 0x0101010101010101) >> 56
```

<a id="sym-712475"></a>

## cvflann::Hamming2::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 684 · function

```
ResultType cvflann::Hamming2::operator ()(const Iterator1 a,const Iterator2 b,size_t size,ResultType=-1) const
```

AST · строки 684–710

```
686 Вызывает CV_DbgAssert(!(size % long_word_size_) && "vectors size must be multiple of long words size (i.e. 8)")
688 Ветка препроцессора — #ifdef FLANN_PLATFORM_64_BIT
689   Объявляет — const uint64_t* pa = reinterpret_cast<const uint64_t*>(a);
690   Объявляет — const uint64_t* pb = reinterpret_cast<const uint64_t*>(b);
691   Объявляет — ResultType result = 0;
692   Обновляет size операцией /= с long_word_size_
693   Цикл — for(size_t i = 0; i < size; ++i )
694     Обновляет result операцией += с popcnt64(*pa ^ *pb)
695     Операция — ++pa
696     Операция — ++pb
698   Ветка препроцессора — #else
699     Объявляет — const uint32_t* pa = reinterpret_cast<const uint32_t*>(a);
700     Объявляет — const uint32_t* pb = reinterpret_cast<const uint32_t*>(b);
701     Объявляет — ResultType result = 0;
702     Обновляет size операцией /= с long_word_size_
703     Цикл — for(size_t i = 0; i < size; ++i )
704       Обновляет result операцией += с popcnt32(*pa ^ *pb)
705       Операция — ++pa
706       Операция — ++pb
709 Возвращает result
```

<a id="sym-712476"></a>

## cvflann::Hamming2::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 714 · function

```
ResultType cvflann::Hamming2::operator ()(const Iterator1 a,ZeroIterator<unsigned char> b,size_t size,ResultType=-1) const
```

AST · строки 714–737

```
716 Вызывает CV_DbgAssert(!(size % long_word_size_) && "vectors size must be multiple of long words size (i.e. 8)")
718 Операция — (void)b
719 Ветка препроцессора — #ifdef FLANN_PLATFORM_64_BIT
720   Объявляет — const uint64_t* pa = reinterpret_cast<const uint64_t*>(a);
721   Объявляет — ResultType result = 0;
722   Обновляет size операцией /= с long_word_size_
723   Цикл — for(size_t i = 0; i < size; ++i )
724     Обновляет result операцией += с popcnt64(*pa)
725     Операция — ++pa
727   Ветка препроцессора — #else
728     Объявляет — const uint32_t* pa = reinterpret_cast<const uint32_t*>(a);
729     Объявляет — ResultType result = 0;
730     Обновляет size операцией /= с long_word_size_
731     Цикл — for(size_t i = 0; i < size; ++i )
732       Обновляет result операцией += с popcnt32(*pa)
733       Операция — ++pa
736 Возвращает result
```

<a id="sym-712477"></a>

## cvflann::DNAmmingLUT::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 763 · function

```
ResultType cvflann::DNAmmingLUT::operator ()(const unsigned char * a,const Iterator2 b,size_t size) const
```

AST · строки 763–782

```
765 Объявляет — static const uchar popCountTable[] = { 0, 1, 1, 1, 1, 2, 2, 2, 1, 2, 2, 2, 1, 2, 2, 2, 1, 2, 2, 2, 2, 3, 3, 3, 2, 3, 3, 3, 2, 3, 3, 3, 1, 2, 2, 2, 2, 3, 3, 3, 2, 3, 3, 3, 2, 3, 3, 3, 1, 2, 2, 2, 2, 3, 3, 3, 2, 3, 3, 3, 2, 3, 3, 3, 1, 2, 2, 2, 2, 3, 3, 3, 2, 3, 3, 3, 2, 3, 3, 3, 2, 3, 3, 3, 3, 4, 4, 4, 3, 4, 4, 4, 3, 4, 4, 4, 2, 3, 3, 3, 3, 4, 4, 4, 3, 4, 4, 4, 3, 4, 4, 4, 2, 3, 3, 3, 3, 4, 4, 4, 3, 4, 4, 4, 3, 4, 4, 4, 1, 2, 2, 2, 2, 3, 3, 3, 2, 3, 3, 3, 2, 3, 3, 3, 2, 3, 3, 3, 3, 4, 4, 4, 3, 4, 4, 4, 3, 4, 4, 4, 2, 3, 3, 3, 3, 4, 4, 4, 3, 4, 4, 4, 3, 4, 4, 4, 2, 3, 3, 3, 3, 4, 4, 4, 3, 4, 4, 4, 3, 4, 4, 4, 1, 2, 2, 2, 2, 3, 3, 3, 2, 3, 3, 3, 2, 3, 3, 3, 2, 3, 3, 3, 3, 4, 4, 4, 3, 4, 4, 4, 3, 4, 4, 4, 2, 3, 3, 3, 3, 4, 4, 4, 3, 4, 4, 4, 3, 4, 4, 4, 2, 3, 3, 3, 3, 4, 4, 4, 3, 4, 4, 4, 3, 4, 4, 4 };
776 Объявляет — ResultType result = 0;
777 Объявляет — const unsigned char* b2 = reinterpret_cast<const unsigned char*> (b);
778 Цикл — for (size_t i = 0; i < size; i++)
779   Обновляет result операцией += с popCountTable[a[i] ^ b2[i]]
781 Возвращает result
```

<a id="sym-712478"></a>

## cvflann::DNAmmingLUT::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 785 · function

```
ResultType cvflann::DNAmmingLUT::operator ()(const unsigned char * a,const ZeroIterator<unsigned char> b,size_t size) const
```

AST · строки 785–804

```
787 Операция — (void)b
788 Объявляет — static const uchar popCountTable[] = { 0, 1, 1, 1, 1, 2, 2, 2, 1, 2, 2, 2, 1, 2, 2, 2, 1, 2, 2, 2, 2, 3, 3, 3, 2, 3, 3, 3, 2, 3, 3, 3, 1, 2, 2, 2, 2, 3, 3, 3, 2, 3, 3, 3, 2, 3, 3, 3, 1, 2, 2, 2, 2, 3, 3, 3, 2, 3, 3, 3, 2, 3, 3, 3, 1, 2, 2, 2, 2, 3, 3, 3, 2, 3, 3, 3, 2, 3, 3, 3, 2, 3, 3, 3, 3, 4, 4, 4, 3, 4, 4, 4, 3, 4, 4, 4, 2, 3, 3, 3, 3, 4, 4, 4, 3, 4, 4, 4, 3, 4, 4, 4, 2, 3, 3, 3, 3, 4, 4, 4, 3, 4, 4, 4, 3, 4, 4, 4, 1, 2, 2, 2, 2, 3, 3, 3, 2, 3, 3, 3, 2, 3, 3, 3, 2, 3, 3, 3, 3, 4, 4, 4, 3, 4, 4, 4, 3, 4, 4, 4, 2, 3, 3, 3, 3, 4, 4, 4, 3, 4, 4, 4, 3, 4, 4, 4, 2, 3, 3, 3, 3, 4, 4, 4, 3, 4, 4, 4, 3, 4, 4, 4, 1, 2, 2, 2, 2, 3, 3, 3, 2, 3, 3, 3, 2, 3, 3, 3, 2, 3, 3, 3, 3, 4, 4, 4, 3, 4, 4, 4, 3, 4, 4, 4, 2, 3, 3, 3, 3, 4, 4, 4, 3, 4, 4, 4, 3, 4, 4, 4, 2, 3, 3, 3, 3, 4, 4, 4, 3, 4, 4, 4, 3, 4, 4, 4 };
799 Объявляет — ResultType result = 0;
800 Цикл — for (size_t i = 0; i < size; i++)
801   Обновляет result операцией += с popCountTable[a[i]]
803 Возвращает result
```

<a id="sym-712479"></a>

## cvflann::DNAmming2::popcnt32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 820 · function

```
unsigned int cvflann::DNAmming2::popcnt32(uint32_t n) const
```

AST · строки 820–825

```
822 Записывает в n значение ((n >> 1) | n) & 0x55555555
823 Записывает в n значение (n & 0x33333333) + ((n >> 2) & 0x33333333)
824 Возвращает (((n + (n >> 4))& 0x0F0F0F0F)* 0x01010101) >> 24
```

<a id="sym-712480"></a>

## cvflann::DNAmming2::popcnt64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 828 · function

```
unsigned int cvflann::DNAmming2::popcnt64(uint64_t n) const
```

AST · строки 828–833

```
830 Записывает в n значение ((n >> 1) | n) & 0x5555555555555555
831 Записывает в n значение (n & 0x3333333333333333) + ((n >> 2) & 0x3333333333333333)
832 Возвращает (((n + (n >> 4))& 0x0f0f0f0f0f0f0f0f)* 0x0101010101010101) >> 56
```

<a id="sym-712481"></a>

## cvflann::DNAmming2::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 837 · function

```
ResultType cvflann::DNAmming2::operator ()(const Iterator1 a,const Iterator2 b,size_t size,ResultType=-1) const
```

AST · строки 837–863

```
839 Вызывает CV_DbgAssert(!(size % long_word_size_) && "vectors size must be multiple of long words size (i.e. 8)")
841 Ветка препроцессора — #ifdef FLANN_PLATFORM_64_BIT
842   Объявляет — const uint64_t* pa = reinterpret_cast<const uint64_t*>(a);
843   Объявляет — const uint64_t* pb = reinterpret_cast<const uint64_t*>(b);
844   Объявляет — ResultType result = 0;
845   Обновляет size операцией /= с long_word_size_
846   Цикл — for(size_t i = 0; i < size; ++i )
847     Обновляет result операцией += с popcnt64(*pa ^ *pb)
848     Операция — ++pa
849     Операция — ++pb
851   Ветка препроцессора — #else
852     Объявляет — const uint32_t* pa = reinterpret_cast<const uint32_t*>(a);
853     Объявляет — const uint32_t* pb = reinterpret_cast<const uint32_t*>(b);
854     Объявляет — ResultType result = 0;
855     Обновляет size операцией /= с long_word_size_
856     Цикл — for(size_t i = 0; i < size; ++i )
857       Обновляет result операцией += с popcnt32(*pa ^ *pb)
858       Операция — ++pa
859       Операция — ++pb
862 Возвращает result
```

<a id="sym-712482"></a>

## cvflann::DNAmming2::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 867 · function

```
ResultType cvflann::DNAmming2::operator ()(const Iterator1 a,ZeroIterator<unsigned char> b,size_t size,ResultType=-1) const
```

AST · строки 867–890

```
869 Вызывает CV_DbgAssert(!(size % long_word_size_) && "vectors size must be multiple of long words size (i.e. 8)")
871 Операция — (void)b
872 Ветка препроцессора — #ifdef FLANN_PLATFORM_64_BIT
873   Объявляет — const uint64_t* pa = reinterpret_cast<const uint64_t*>(a);
874   Объявляет — ResultType result = 0;
875   Обновляет size операцией /= с long_word_size_
876   Цикл — for(size_t i = 0; i < size; ++i )
877     Обновляет result операцией += с popcnt64(*pa)
878     Операция — ++pa
880   Ветка препроцессора — #else
881     Объявляет — const uint32_t* pa = reinterpret_cast<const uint32_t*>(a);
882     Объявляет — ResultType result = 0;
883     Обновляет size операцией /= с long_word_size_
884     Цикл — for(size_t i = 0; i < size; ++i )
885       Обновляет result операцией += с popcnt32(*pa)
886       Операция — ++pa
889 Возвращает result
```

<a id="sym-712483"></a>

## cvflann::HistIntersectionDistance::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 916 · function

```
ResultType cvflann::HistIntersectionDistance::operator ()(Iterator1 a,Iterator2 b,size_t size,ResultType worst_dist=-1) const
```

AST · строки 916–944

```
918 Объявляет — ResultType result = ResultType();
919 Объявляет — ResultType min0, min1, min2, min3;
920 Объявляет — Iterator1 last = a + size;
921 Объявляет — Iterator1 lastgroup = last - 3;
924 Цикл с условием — while (a < lastgroup)
925   Записывает в min0 значение (ResultType)(a[0] < b[0] ? a[0] : b[0])
926   Записывает в min1 значение (ResultType)(a[1] < b[1] ? a[1] : b[1])
927   Записывает в min2 значение (ResultType)(a[2] < b[2] ? a[2] : b[2])
928   Записывает в min3 значение (ResultType)(a[3] < b[3] ? a[3] : b[3])
929   Обновляет result операцией += с min0 + min1 + min2 + min3
930   Обновляет a операцией += с 4
931   Обновляет b операцией += с 4
932   Если ((worst_dist>0)&&(result>worst_dist))
933     Возвращает result
937 Цикл с условием — while (a < last)
938   Записывает в min0 значение (ResultType)(*a < *b ? *a : *b)
939   Обновляет result операцией += с min0
940   Операция — ++a
941   Операция — ++b
943 Возвращает result
```

<a id="sym-712484"></a>

## cvflann::HistIntersectionDistance::accum_dist

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 950 · function

```
ResultType cvflann::HistIntersectionDistance::accum_dist(const U & a,const V & b,int) const
```

AST · строки 950–953

```
952 Возвращает a<b ? a : b
```

<a id="sym-712485"></a>

## cvflann::HellingerDistance::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 972 · function

```
ResultType cvflann::HellingerDistance::operator ()(Iterator1 a,Iterator2 b,size_t size,ResultType=-1) const
```

AST · строки 972–994

```
974 Объявляет — ResultType result = ResultType();
975 Объявляет — ResultType diff0, diff1, diff2, diff3;
976 Объявляет — Iterator1 last = a + size;
977 Объявляет — Iterator1 lastgroup = last - 3;
980 Цикл с условием — while (a < lastgroup)
981   Записывает в diff0 значение sqrt(static_cast<ResultType>(a[0])) - sqrt(static_cast<ResultType>(b[0]))
982   Записывает в diff1 значение sqrt(static_cast<ResultType>(a[1])) - sqrt(static_cast<ResultType>(b[1]))
983   Записывает в diff2 значение sqrt(static_cast<ResultType>(a[2])) - sqrt(static_cast<ResultType>(b[2]))
984   Записывает в diff3 значение sqrt(static_cast<ResultType>(a[3])) - sqrt(static_cast<ResultType>(b[3]))
985   Обновляет result операцией += с diff0 * diff0 + diff1 * diff1 + diff2 * diff2 + diff3 * diff3
986   Обновляет a операцией += с 4
987   Обновляет b операцией += с 4
989 Цикл с условием — while (a < last)
990   Записывает в diff0 значение sqrt(static_cast<ResultType>(*a++)) - sqrt(static_cast<ResultType>(*b++))
991   Обновляет result операцией += с diff0 * diff0
993 Возвращает result
```

<a id="sym-712486"></a>

## cvflann::HellingerDistance::accum_dist

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 1000 · function

```
ResultType cvflann::HellingerDistance::accum_dist(const U & a,const V & b,int) const
```

AST · строки 1000–1004

```
1002 Объявляет — ResultType diff = sqrt(static_cast<ResultType>(a)) - sqrt(static_cast<ResultType>(b));
1003 Возвращает diff * diff
```

<a id="sym-712487"></a>

## cvflann::ChiSquareDistance::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 1022 · function

```
ResultType cvflann::ChiSquareDistance::operator ()(Iterator1 a,Iterator2 b,size_t size,ResultType worst_dist=-1) const
```

AST · строки 1022–1042

```
1024 Объявляет — ResultType result = ResultType();
1025 Объявляет — ResultType sum, diff;
1026 Объявляет — Iterator1 last = a + size;
1028 Цикл с условием — while (a < last)
1029   Записывает в sum значение (ResultType)(*a + *b)
1030   Если (sum>0)
1031     Записывает в diff значение (ResultType)(*a - *b)
1032     Обновляет result операцией += с diff*diff/sum
1034   Операция — ++a
1035   Операция — ++b
1037   Если ((worst_dist>0)&&(result>worst_dist))
1038     Возвращает result
1041 Возвращает result
```

<a id="sym-712488"></a>

## cvflann::ChiSquareDistance::accum_dist

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 1048 · function

```
ResultType cvflann::ChiSquareDistance::accum_dist(const U & a,const V & b,int) const
```

AST · строки 1048–1059

```
1050 Объявляет — ResultType result = ResultType();
1051 Объявляет — ResultType sum, diff;
1053 Записывает в sum значение (ResultType)(a+b)
1054 Если (sum>0)
1055   Записывает в diff значение (ResultType)(a-b)
1056   Записывает в result значение diff*diff/sum
1058 Возвращает result
```

<a id="sym-712489"></a>

## cvflann::KL_Divergence::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 1077 · function

```
ResultType cvflann::KL_Divergence::operator ()(Iterator1 a,Iterator2 b,size_t size,ResultType worst_dist=-1) const
```

AST · строки 1077–1097

```
1079 Объявляет — ResultType result = ResultType();
1080 Объявляет — Iterator1 last = a + size;
1082 Цикл с условием — while (a < last)
1083   Если ( *a != 0 && *b != 0 )
1084     Объявляет — ResultType ratio = (ResultType)(*a / *b);
1085     Если (ratio>0)
1086       Обновляет result операцией += с *a * log(ratio)
1089   Операция — ++a
1090   Операция — ++b
1092   Если ((worst_dist>0)&&(result>worst_dist))
1093     Возвращает result
1096 Возвращает result
```

<a id="sym-712490"></a>

## cvflann::KL_Divergence::accum_dist

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 1103 · function

```
ResultType cvflann::KL_Divergence::accum_dist(const U & a,const V & b,int) const
```

AST · строки 1103–1113

```
1105 Объявляет — ResultType result = ResultType();
1106 Если ( a != 0 && b != 0 )
1107   Объявляет — ResultType ratio = (ResultType)(a / b);
1108   Если (ratio>0)
1109     Записывает в result значение a * log(ratio)
1112 Возвращает result
```

<a id="sym-712491"></a>

## cvflann::squareDistance::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 1126 · function

```
ResultType cvflann::squareDistance::operator ()(ResultType dist)
```

AST · строки 1126–1126

```
1126 Возвращает dist*dist
```

<a id="sym-712492"></a>

## cvflann::squareDistance::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 1134 · function

```
ResultType cvflann::squareDistance::operator ()(ResultType dist)
```

AST · строки 1134–1134

```
1134 Возвращает dist
```

<a id="sym-712493"></a>

## cvflann::squareDistance::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 1141 · function

```
ResultType cvflann::squareDistance::operator ()(ResultType dist)
```

AST · строки 1141–1141

```
1141 Возвращает dist
```

<a id="sym-712494"></a>

## cvflann::squareDistance::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 1149 · function

```
ResultType cvflann::squareDistance::operator ()(ResultType dist)
```

AST · строки 1149–1149

```
1149 Возвращает dist
```

<a id="sym-712495"></a>

## cvflann::squareDistance::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 1156 · function

```
ResultType cvflann::squareDistance::operator ()(ResultType dist)
```

AST · строки 1156–1156

```
1156 Возвращает dist
```

<a id="sym-712496"></a>

## cvflann::squareDistance::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 1163 · function

```
ResultType cvflann::squareDistance::operator ()(ResultType dist)
```

AST · строки 1163–1163

```
1163 Возвращает dist
```

<a id="sym-712497"></a>

## cvflann::ensureSquareDistance

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 1168 · function

```
Distance::ResultType cvflann::ensureSquareDistance(typename Distance::ResultType dist)
```

AST · строки 1168–1174

```
1170 Операция — typedef typename Distance::ElementType ElementType;
1172 Объявляет — squareDistance<Distance, ElementType> dummy;
1173 Возвращает dummy( dist )
```

<a id="sym-712498"></a>

## cvflann::isSquareDist::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 1184 · function

```
bool cvflann::isSquareDist::operator ()()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1184–1184

```
1184 Возвращает false
```

<a id="sym-712499"></a>

## cvflann::isSquareDist::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 1191 · function

```
bool cvflann::isSquareDist::operator ()()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1191–1191

```
1191 Возвращает true
```

<a id="sym-712500"></a>

## cvflann::isSquareDist::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 1197 · function

```
bool cvflann::isSquareDist::operator ()()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1197–1197

```
1197 Возвращает true
```

<a id="sym-712501"></a>

## cvflann::isSquareDist::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 1204 · function

```
bool cvflann::isSquareDist::operator ()()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1204–1204

```
1204 Возвращает true
```

<a id="sym-712502"></a>

## cvflann::isSquareDist::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 1210 · function

```
bool cvflann::isSquareDist::operator ()()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1210–1210

```
1210 Возвращает true
```

<a id="sym-712503"></a>

## cvflann::isSquareDist::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 1216 · function

```
bool cvflann::isSquareDist::operator ()()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1216–1216

```
1216 Возвращает true
```

<a id="sym-712504"></a>

## cvflann::isSquareDistance

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 1221 · function

```
bool cvflann::isSquareDistance()
```

AST · строки 1221–1227

```
1223 Операция — typedef typename Distance::ElementType ElementType;
1225 Объявляет — isSquareDist<Distance, ElementType> dummy;
1226 Возвращает dummy()
```

<a id="sym-712505"></a>

## cvflann::simpleDistance::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 1238 · function

```
ResultType cvflann::simpleDistance::operator ()(ResultType dist)
```

AST · строки 1238–1238

```
1238 Возвращает dist
```

<a id="sym-712506"></a>

## cvflann::simpleDistance::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 1246 · function

```
ResultType cvflann::simpleDistance::operator ()(ResultType dist)
```

Возвращает результат sqrt с аргументами dist. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1246–1246

```
1246 Возвращает sqrt(dist)
```

<a id="sym-712507"></a>

## cvflann::simpleDistance::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 1253 · function

```
ResultType cvflann::simpleDistance::operator ()(ResultType dist)
```

Возвращает результат sqrt с аргументами dist. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1253–1253

```
1253 Возвращает sqrt(dist)
```

<a id="sym-712508"></a>

## cvflann::simpleDistance::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 1261 · function

```
ResultType cvflann::simpleDistance::operator ()(ResultType dist)
```

Возвращает результат sqrt с аргументами dist. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1261–1261

```
1261 Возвращает sqrt(dist)
```

<a id="sym-712509"></a>

## cvflann::simpleDistance::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 1268 · function

```
ResultType cvflann::simpleDistance::operator ()(ResultType dist)
```

Возвращает результат sqrt с аргументами dist. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1268–1268

```
1268 Возвращает sqrt(dist)
```

<a id="sym-712510"></a>

## cvflann::simpleDistance::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 1275 · function

```
ResultType cvflann::simpleDistance::operator ()(ResultType dist)
```

Возвращает результат sqrt с аргументами dist. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1275–1275

```
1275 Возвращает sqrt(dist)
```

<a id="sym-712511"></a>

## cvflann::ensureSimpleDistance

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dist.h, строка 1280 · function

```
Distance::ResultType cvflann::ensureSimpleDistance(typename Distance::ResultType dist)
```

AST · строки 1280–1286

```
1282 Операция — typedef typename Distance::ElementType ElementType;
1284 Объявляет — simpleDistance<Distance, ElementType> dummy;
1285 Возвращает dummy( dist )
```

<a id="sym-712512"></a>

## cvflann::dummyfunc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dummy.h, строка 10 · function

```
CV_DEPRECATED void cvflann::dummyfunc()
```

AST · строки 10–10

```
10 Пустое тело функции.
```

<a id="sym-712513"></a>

## cvflann::DynamicBitset::DynamicBitset

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dynamic_bitset.h, строка 64 · function

```
cvflann::DynamicBitset::DynamicBitset()
```

AST · строки 64–66

```
64 Инициализирует — : size_(0)
65 Пустое тело функции.
```

<a id="sym-712514"></a>

## cvflann::DynamicBitset::DynamicBitset

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dynamic_bitset.h, строка 71 · function

```
cvflann::DynamicBitset::DynamicBitset(size_t sz)
```

AST · строки 71–75

```
73 Вызывает resize(sz)
74 Вызывает reset()
```

<a id="sym-712515"></a>

## cvflann::DynamicBitset::clear

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dynamic_bitset.h, строка 79 · function

```
void cvflann::DynamicBitset::clear()
```

AST · строки 79–82

```
81 Вызывает std::fill(bitset_.begin(), bitset_.end(), 0)
```

<a id="sym-712516"></a>

## cvflann::DynamicBitset::empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dynamic_bitset.h, строка 87 · function

```
bool cvflann::DynamicBitset::empty() const
```

Возвращает результат bitset_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает bitset_.empty()
```

<a id="sym-712517"></a>

## cvflann::DynamicBitset::reset

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dynamic_bitset.h, строка 94 · function

```
void cvflann::DynamicBitset::reset()
```

AST · строки 94–97

```
96 Вызывает std::fill(bitset_.begin(), bitset_.end(), 0)
```

<a id="sym-712518"></a>

## cvflann::DynamicBitset::reset

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dynamic_bitset.h, строка 102 · function

```
void cvflann::DynamicBitset::reset(size_t index)
```

AST · строки 102–105

```
104 Обновляет bitset_[index / cell_bit_size_] операцией &= с ~(size_t(1) << (index % cell_bit_size_))
```

<a id="sym-712519"></a>

## cvflann::DynamicBitset::reset_block

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dynamic_bitset.h, строка 113 · function

```
void cvflann::DynamicBitset::reset_block(size_t index)
```

AST · строки 113–116

```
115 Записывает в bitset_[index / cell_bit_size_] значение 0
```

<a id="sym-712520"></a>

## cvflann::DynamicBitset::resize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dynamic_bitset.h, строка 121 · function

```
void cvflann::DynamicBitset::resize(size_t sz)
```

AST · строки 121–125

```
123 Записывает в size_ значение sz
124 Вызывает bitset_.resize(sz / cell_bit_size_ + 1)
```

<a id="sym-712521"></a>

## cvflann::DynamicBitset::set

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dynamic_bitset.h, строка 130 · function

```
void cvflann::DynamicBitset::set(size_t index)
```

AST · строки 130–133

```
132 Обновляет bitset_[index / cell_bit_size_] операцией |= с size_t(1) << (index % cell_bit_size_)
```

<a id="sym-712522"></a>

## cvflann::DynamicBitset::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dynamic_bitset.h, строка 137 · function

```
size_t cvflann::DynamicBitset::size() const
```

AST · строки 137–140

```
139 Возвращает size_
```

<a id="sym-712523"></a>

## cvflann::DynamicBitset::test

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/dynamic_bitset.h, строка 146 · function

```
bool cvflann::DynamicBitset::test(size_t index) const
```

AST · строки 146–149

```
148 Возвращает (bitset_[index / cell_bit_size_] & (size_t(1) << (index % cell_bit_size_))) != 0
```

<a id="sym-712524"></a>

## cvflann::log_verbosity

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/flann_base.hpp, строка 53 · function

```
void cvflann::log_verbosity(int level)
```

AST · строки 53–58

```
55 Если (level >= 0)
56   Вызывает Logger::setLevel(level)
```

<a id="sym-712525"></a>

## cvflann::SavedIndexParams::SavedIndexParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/flann_base.hpp, строка 65 · function

```
cvflann::SavedIndexParams::SavedIndexParams(cv::String filename)
```

AST · строки 65–69

```
67 Записывает в (* this)["algorithm"] значение FLANN_INDEX_SAVED
68 Записывает в (*this)["filename"] значение filename
```

<a id="sym-712526"></a>

## cvflann::load_saved_index

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/flann_base.hpp, строка 74 · function

```
NNIndex<Distance> * cvflann::load_saved_index(const Matrix<typename Distance::ElementType> & dataset,const cv::String & filename,Distance distance)
```

AST · строки 74–99

```
76 Операция — typedef typename Distance::ElementType ElementType;
78 Объявляет — FILE* fin = fopen(filename.c_str(), "rb");
79 Если (fin == NULL)
80   Возвращает NULL
82 Объявляет — IndexHeader header = load_header(fin);
83 Если (header.data_type != Datatype<ElementType>::type())
84   Вызывает fclose(fin)
85   Вызывает FLANN_THROW(cv::Error::StsError, "Datatype of saved index is different than of the one to be created.")
87 Если ((size_t(header.rows) != dataset.rows)||(size_t(header.cols) != dataset.cols))
88   Вызывает fclose(fin)
89   Вызывает FLANN_THROW(cv::Error::StsError, "The index saved belongs to a different dataset")
92 Объявляет — IndexParams params;
93 Записывает в params["algorithm"] значение header.index_type
94 Объявляет — NNIndex<Distance>* nnIndex = create_index_by_type<Distance>(dataset, params, distance);
95 Вызывает nnIndex->loadIndex(fin)
96 Вызывает fclose(fin)
98 Возвращает nnIndex
```

<a id="sym-712527"></a>

## cvflann::Index::Index

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/flann_base.hpp, строка 109 · function

```
cvflann::Index::Index(const Matrix<ElementType> & features,const IndexParams & params,Distance distance=Distance ())
```

AST · строки 109–122

```
110 Инициализирует — : index_params_(params)
112 Объявляет — flann_algorithm_t index_type = get_param<flann_algorithm_t>(params,"algorithm");
113 Записывает в loaded_ значение false
115 Если (index_type == FLANN_INDEX_SAVED)
116   Записывает в nnIndex_ значение load_saved_index<Distance>(features, get_param<cv::String>(params,"filename"), distance)
117   Записывает в loaded_ значение true
119 Иначе
120   Записывает в nnIndex_ значение create_index_by_type<Distance>(features, params, distance)
```

<a id="sym-712528"></a>

## cvflann::Index::~Index

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/flann_base.hpp, строка 124 · function

```
cvflann::Index::~Index()
```

AST · строки 124–127

```
126 Операция — delete nnIndex_
```

<a id="sym-712529"></a>

## cvflann::Index::buildIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/flann_base.hpp, строка 132 · function

```
void cvflann::Index::buildIndex()
```

AST · строки 132–137

```
134 Если (!loaded_)
135   Вызывает nnIndex_->buildIndex()
```

<a id="sym-712530"></a>

## cvflann::Index::save

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/flann_base.hpp, строка 139 · function

```
void cvflann::Index::save(cv::String filename)
```

AST · строки 139–148

```
141 Объявляет — FILE* fout = fopen(filename.c_str(), "wb");
142 Если (fout == NULL)
143   Вызывает FLANN_THROW(cv::Error::StsError, "Cannot open file")
145 Вызывает save_header(fout, *nnIndex_)
146 Вызывает saveIndex(fout)
147 Вызывает fclose(fout)
```

<a id="sym-712531"></a>

## cvflann::Index::saveIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/flann_base.hpp, строка 154 · function

```
void cvflann::Index::saveIndex(FILE * stream)
```

Передаёт управление nnIndex_->saveIndex с аргументами stream. Сам вызов записан как отдельная инструкция.

AST · строки 154–157

```
156 Вызывает nnIndex_->saveIndex(stream)
```

<a id="sym-712532"></a>

## cvflann::Index::loadIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/flann_base.hpp, строка 163 · function

```
void cvflann::Index::loadIndex(FILE * stream)
```

Передаёт управление nnIndex_->loadIndex с аргументами stream. Сам вызов записан как отдельная инструкция.

AST · строки 163–166

```
165 Вызывает nnIndex_->loadIndex(stream)
```

<a id="sym-712533"></a>

## cvflann::Index::veclen

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/flann_base.hpp, строка 171 · function

```
size_t cvflann::Index::veclen() const
```

Возвращает результат nnIndex_->veclen без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–174

```
173 Возвращает nnIndex_->veclen()
```

<a id="sym-712534"></a>

## cvflann::Index::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/flann_base.hpp, строка 179 · function

```
size_t cvflann::Index::size() const
```

Возвращает результат nnIndex_->size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает nnIndex_->size()
```

<a id="sym-712535"></a>

## cvflann::Index::getType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/flann_base.hpp, строка 187 · function

```
flann_algorithm_t cvflann::Index::getType() const
```

Возвращает результат nnIndex_->getType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–190

```
189 Возвращает nnIndex_->getType()
```

<a id="sym-712536"></a>

## cvflann::Index::usedMemory

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/flann_base.hpp, строка 195 · function

```
int cvflann::Index::usedMemory() const
```

Возвращает результат nnIndex_->usedMemory без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–198

```
197 Возвращает nnIndex_->usedMemory()
```

<a id="sym-712537"></a>

## cvflann::Index::getParameters

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/flann_base.hpp, строка 204 · function

```
IndexParams cvflann::Index::getParameters() const
```

Возвращает результат nnIndex_->getParameters без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–207

```
206 Возвращает nnIndex_->getParameters()
```

<a id="sym-712538"></a>

## cvflann::Index::knnSearch

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/flann_base.hpp, строка 217 · function

```
void cvflann::Index::knnSearch(const Matrix<ElementType> & queries,Matrix<int> & indices,Matrix<DistanceType> & dists,int knn,const SearchParams & params)
```

Передаёт управление nnIndex_->knnSearch с аргументами queries, indices, dists, knn, params. Сам вызов записан как отдельная инструкция.

AST · строки 217–220

```
219 Вызывает nnIndex_->knnSearch(queries, indices, dists, knn, params)
```

<a id="sym-712539"></a>

## cvflann::Index::radiusSearch

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/flann_base.hpp, строка 231 · function

```
int cvflann::Index::radiusSearch(const Matrix<ElementType> & query,Matrix<int> & indices,Matrix<DistanceType> & dists,float radius,const SearchParams & params)
```

Возвращает результат nnIndex_->radiusSearch с аргументами query, indices, dists, radius, params. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–234

```
233 Возвращает nnIndex_->radiusSearch(query, indices, dists, radius, params)
```

<a id="sym-712540"></a>

## cvflann::Index::findNeighbors

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/flann_base.hpp, строка 239 · function

```
void cvflann::Index::findNeighbors(ResultSet<DistanceType> & result,const ElementType * vec,const SearchParams & searchParams)
```

Передаёт управление nnIndex_->findNeighbors с аргументами result, vec, searchParams. Сам вызов записан как отдельная инструкция.

AST · строки 239–242

```
241 Вызывает nnIndex_->findNeighbors(result, vec, searchParams)
```

<a id="sym-712541"></a>

## cvflann::Index::getIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/flann_base.hpp, строка 247 · function

```
CV_DEPRECATED NNIndex<Distance> * cvflann::Index::getIndex()
```

Границы Ctags · строки 247–250

```
249 Возвращает nnIndex_
```

<a id="sym-712542"></a>

## cvflann::Index::getIndexParameters

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/flann_base.hpp, строка 256 · function

```
CV_DEPRECATED const IndexParams * cvflann::Index::getIndexParameters()
```

Применяет унарный оператор & к index_params_ и возвращает результат.

Границы Ctags · строки 256–259

```
258 Возвращает &index_params_
```

<a id="sym-712543"></a>

## cvflann::Index::Index

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/flann_base.hpp, строка 269 · prototype

```
cvflann::Index::Index(const Index &)
```

Реализация для этой записи пока не установлена.

<a id="sym-712544"></a>

## cvflann::Index::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/flann_base.hpp, строка 270 · prototype

```
Index & cvflann::Index::operator =(const Index &)
```

Реализация для этой записи пока не установлена.

<a id="sym-712545"></a>

## cvflann::hierarchicalClustering

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/flann_base.hpp, строка 285 · function

```
int cvflann::hierarchicalClustering(const Matrix<typename Distance::ElementType> & points,Matrix<typename Distance::CentersType> & centers,const KMeansIndexParams & params,Distance d=Distance ())
```

AST · строки 285–293

```
288 Объявляет — KMeansIndex<Distance> kmeans(points, params, d);
289 Вызывает kmeans.buildIndex()
291 Объявляет — int clusterNum = kmeans.getClusterCenters(centers);
292 Возвращает clusterNum
```

<a id="sym-712546"></a>

## cvflann::FLANNException::FLANNException

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/general.h, строка 46 · function

```
cvflann::FLANNException::FLANNException(const char * message)
```

AST · строки 46–46

```
46 Инициализирует — : cv::Exception(0, message, "", __FILE__, __LINE__)
46 Пустое тело функции.
```

<a id="sym-712547"></a>

## cvflann::FLANNException::FLANNException

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/general.h, строка 48 · function

```
cvflann::FLANNException::FLANNException(const cv::String & message)
```

AST · строки 48–48

```
48 Инициализирует — : cv::Exception(0, message, "", __FILE__, __LINE__)
48 Пустое тело функции.
```

<a id="sym-712548"></a>

## cvflann::find_nearest

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/ground_truth.h, строка 44 · function

```
void cvflann::find_nearest(const Matrix<typename Distance::ElementType> & dataset,typename Distance::ElementType * query,int * matches,int nn,int skip=0,Distance distance=Distance ())
```

AST · строки 44–81

```
47 Операция — typedef typename Distance::ResultType DistanceType;
48 Объявляет — int n = nn + skip;
50 Объявляет — std::vector<int> match(n);
51 Объявляет — std::vector<DistanceType> dists(n);
53 Записывает в dists[0] значение distance(dataset[0], query, dataset.cols)
54 Записывает в match[0] значение 0
55 Объявляет — int dcnt = 1;
57 Цикл — for (size_t i=1; i<dataset.rows; ++i)
58   Объявляет — DistanceType tmp = distance(dataset[i], query, dataset.cols);
60   Если (dcnt<n)
61     Записывает в match[dcnt] значение (int)i
62     Записывает в dists[dcnt++] значение tmp
64   Иначе
64     Если (tmp < dists[dcnt-1])
65       Записывает в dists[dcnt-1] значение tmp
66       Записывает в match[dcnt-1] значение (int)i
69   Объявляет — int j = dcnt-1;
71   Цикл с условием — while (j>=1 && dists[j]<dists[j-1])
72     Вызывает std::swap(dists[j],dists[j-1])
73     Вызывает std::swap(match[j],match[j-1])
74     Операция — j--
78 Цикл — for (int i=0; i<nn; ++i)
79   Записывает в matches[i] значение match[i+skip]
```

<a id="sym-712549"></a>

## cvflann::compute_ground_truth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/ground_truth.h, строка 85 · function

```
void cvflann::compute_ground_truth(const Matrix<typename Distance::ElementType> & dataset,const Matrix<typename Distance::ElementType> & testset,Matrix<int> & matches,int skip=0,Distance d=Distance ())
```

AST · строки 85–91

```
88 Цикл — for (size_t i=0; i<testset.rows; ++i)
89   Вызывает find_nearest<Distance>(dataset, testset[i], matches[i], (int)matches.cols, skip, d)
```

<a id="sym-712550"></a>

## cvflann::__anon20e208b10111::get_hdf5_type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/hdf5.h, строка 47 · function

```
hid_t cvflann::__anon20e208b10111::get_hdf5_type()
```

AST · строки 47–50

```
49 Выбрасывает исключение — throw FLANNException("Unsupported type for IO operations");
```

<a id="sym-712551"></a>

## cvflann::__anon20e208b10111::get_hdf5_type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/hdf5.h, строка 53 · function

```
hid_t cvflann::__anon20e208b10111::get_hdf5_type()
```

AST · строки 53–53

```
53 Возвращает H5T_NATIVE_CHAR
```

<a id="sym-712552"></a>

## cvflann::__anon20e208b10111::get_hdf5_type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/hdf5.h, строка 55 · function

```
hid_t cvflann::__anon20e208b10111::get_hdf5_type()
```

AST · строки 55–55

```
55 Возвращает H5T_NATIVE_UCHAR
```

<a id="sym-712553"></a>

## cvflann::__anon20e208b10111::get_hdf5_type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/hdf5.h, строка 57 · function

```
hid_t cvflann::__anon20e208b10111::get_hdf5_type()
```

AST · строки 57–57

```
57 Возвращает H5T_NATIVE_SHORT
```

<a id="sym-712554"></a>

## cvflann::__anon20e208b10111::get_hdf5_type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/hdf5.h, строка 59 · function

```
hid_t cvflann::__anon20e208b10111::get_hdf5_type()
```

AST · строки 59–59

```
59 Возвращает H5T_NATIVE_USHORT
```

<a id="sym-712555"></a>

## cvflann::__anon20e208b10111::get_hdf5_type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/hdf5.h, строка 61 · function

```
hid_t cvflann::__anon20e208b10111::get_hdf5_type()
```

AST · строки 61–61

```
61 Возвращает H5T_NATIVE_INT
```

<a id="sym-712556"></a>

## cvflann::__anon20e208b10111::get_hdf5_type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/hdf5.h, строка 63 · function

```
hid_t cvflann::__anon20e208b10111::get_hdf5_type()
```

AST · строки 63–63

```
63 Возвращает H5T_NATIVE_UINT
```

<a id="sym-712557"></a>

## cvflann::__anon20e208b10111::get_hdf5_type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/hdf5.h, строка 65 · function

```
hid_t cvflann::__anon20e208b10111::get_hdf5_type()
```

AST · строки 65–65

```
65 Возвращает H5T_NATIVE_LONG
```

<a id="sym-712558"></a>

## cvflann::__anon20e208b10111::get_hdf5_type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/hdf5.h, строка 67 · function

```
hid_t cvflann::__anon20e208b10111::get_hdf5_type()
```

AST · строки 67–67

```
67 Возвращает H5T_NATIVE_ULONG
```

<a id="sym-712559"></a>

## cvflann::__anon20e208b10111::get_hdf5_type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/hdf5.h, строка 69 · function

```
hid_t cvflann::__anon20e208b10111::get_hdf5_type()
```

AST · строки 69–69

```
69 Возвращает H5T_NATIVE_FLOAT
```

<a id="sym-712560"></a>

## cvflann::__anon20e208b10111::get_hdf5_type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/hdf5.h, строка 71 · function

```
hid_t cvflann::__anon20e208b10111::get_hdf5_type()
```

AST · строки 71–71

```
71 Возвращает H5T_NATIVE_DOUBLE
```

<a id="sym-712561"></a>

## cvflann::save_to_file

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/hdf5.h, строка 78 · function

```
void cvflann::save_to_file(const cvflann::Matrix<T> & dataset,const String & filename,const String & name)
```

AST · строки 78–126

```
81 Ветка препроцессора — #if H5Eset_auto_vers == 2
82   Вызывает H5Eset_auto( H5E_DEFAULT, NULL, NULL )
83   Ветка препроцессора — #else
84     Вызывает H5Eset_auto( NULL, NULL )
87 Объявляет — herr_t status;
88 Объявляет — hid_t file_id;
89 Записывает в file_id значение H5Fopen(filename.c_str(), H5F_ACC_RDWR, H5P_DEFAULT)
90 Если (file_id < 0)
91   Записывает в file_id значение H5Fcreate(filename.c_str(), H5F_ACC_EXCL, H5P_DEFAULT, H5P_DEFAULT)
93 Вызывает CHECK_ERROR(file_id,"Error creating hdf5 file.")
95 Объявляет — hsize_t dimsf[2];
96 Записывает в dimsf[0] значение dataset.rows
97 Записывает в dimsf[1] значение dataset.cols
99 Объявляет — hid_t space_id = H5Screate_simple(2, dimsf, NULL);
100 Объявляет — hid_t memspace_id = H5Screate_simple(2, dimsf, NULL);
102 Объявляет — hid_t dataset_id;
103 Ветка препроцессора — #if H5Dcreate_vers == 2
104   Записывает в dataset_id значение H5Dcreate2(file_id, name.c_str(), get_hdf5_type<T>(), space_id, H5P_DEFAULT, H5P_DEFAULT, H5P_DEFAULT)
105   Ветка препроцессора — #else
106     Записывает в dataset_id значение H5Dcreate(file_id, name.c_str(), get_hdf5_type<T>(), space_id, H5P_DEFAULT)
109 Если (dataset_id<0)
110   Ветка препроцессора — #if H5Dopen_vers == 2
111     Записывает в dataset_id значение H5Dopen2(file_id, name.c_str(), H5P_DEFAULT)
112     Ветка препроцессора — #else
113       Записывает в dataset_id значение H5Dopen(file_id, name.c_str())
116 Вызывает CHECK_ERROR(dataset_id,"Error creating or opening dataset in file.")
118 Записывает в status значение H5Dwrite(dataset_id, get_hdf5_type<T>(), memspace_id, space_id, H5P_DEFAULT, dataset.data )
119 Вызывает CHECK_ERROR(status, "Error writing to dataset")
121 Вызывает H5Sclose(memspace_id)
122 Вызывает H5Sclose(space_id)
123 Вызывает H5Dclose(dataset_id)
124 Вызывает H5Fclose(file_id)
```

<a id="sym-712562"></a>

## cvflann::load_from_file

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/hdf5.h, строка 130 · function

```
void cvflann::load_from_file(cvflann::Matrix<T> & dataset,const String & filename,const String & name)
```

AST · строки 130–157

```
132 Объявляет — herr_t status;
133 Объявляет — hid_t file_id = H5Fopen(filename.c_str(), H5F_ACC_RDWR, H5P_DEFAULT);
134 Вызывает CHECK_ERROR(file_id,"Error opening hdf5 file.")
136 Объявляет — hid_t dataset_id;
137 Ветка препроцессора — #if H5Dopen_vers == 2
138   Записывает в dataset_id значение H5Dopen2(file_id, name.c_str(), H5P_DEFAULT)
139   Ветка препроцессора — #else
140     Записывает в dataset_id значение H5Dopen(file_id, name.c_str())
142 Вызывает CHECK_ERROR(dataset_id,"Error opening dataset in file.")
144 Объявляет — hid_t space_id = H5Dget_space(dataset_id);
146 Объявляет — hsize_t dims_out[2];
147 Вызывает H5Sget_simple_extent_dims(space_id, dims_out, NULL)
149 Записывает в dataset значение cvflann::Matrix<T>(new T[dims_out[0]*dims_out[1]], dims_out[0], dims_out[1])
151 Записывает в status значение H5Dread(dataset_id, get_hdf5_type<T>(), H5S_ALL, H5S_ALL, H5P_DEFAULT, dataset[0])
152 Вызывает CHECK_ERROR(status, "Error reading dataset")
154 Вызывает H5Sclose(space_id)
155 Вызывает H5Dclose(dataset_id)
156 Вызывает H5Fclose(file_id)
```

<a id="sym-712563"></a>

## cvflann::mpi::load_from_file

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/hdf5.h, строка 171 · function

```
void cvflann::mpi::load_from_file(cvflann::Matrix<T> & dataset,const String & filename,const String & name)
```

AST · строки 171–228

```
173 Объявляет — MPI_Comm comm = MPI_COMM_WORLD;
174 Объявляет — MPI_Info info = MPI_INFO_NULL;
176 Объявляет — int mpi_size, mpi_rank;
177 Вызывает MPI_Comm_size(comm, &mpi_size)
178 Вызывает MPI_Comm_rank(comm, &mpi_rank)
180 Объявляет — herr_t status;
182 Объявляет — hid_t plist_id = H5Pcreate(H5P_FILE_ACCESS);
183 Вызывает H5Pset_fapl_mpio(plist_id, comm, info)
184 Объявляет — hid_t file_id = H5Fopen(filename.c_str(), H5F_ACC_RDWR, plist_id);
185 Вызывает CHECK_ERROR(file_id,"Error opening hdf5 file.")
186 Вызывает H5Pclose(plist_id)
187 Объявляет — hid_t dataset_id;
188 Ветка препроцессора — #if H5Dopen_vers == 2
189   Записывает в dataset_id значение H5Dopen2(file_id, name.c_str(), H5P_DEFAULT)
190   Ветка препроцессора — #else
191     Записывает в dataset_id значение H5Dopen(file_id, name.c_str())
193 Вызывает CHECK_ERROR(dataset_id,"Error opening dataset in file.")
195 Объявляет — hid_t space_id = H5Dget_space(dataset_id);
196 Объявляет — hsize_t dims[2];
197 Вызывает H5Sget_simple_extent_dims(space_id, dims, NULL)
199 Объявляет — hsize_t count[2];
200 Объявляет — hsize_t offset[2];
202 Объявляет — hsize_t item_cnt = dims[0]/mpi_size+(dims[0]%mpi_size==0 ? 0 : 1);
203 Объявляет — hsize_t cnt = (mpi_rank<mpi_size-1 ? item_cnt : dims[0]-item_cnt*(mpi_size-1));
205 Записывает в count[0] значение cnt
206 Записывает в count[1] значение dims[1]
207 Записывает в offset[0] значение mpi_rank*item_cnt
208 Записывает в offset[1] значение 0
210 Объявляет — hid_t memspace_id = H5Screate_simple(2,count,NULL);
212 Вызывает H5Sselect_hyperslab(space_id, H5S_SELECT_SET, offset, NULL, count, NULL)
214 Записывает в dataset.rows значение count[0]
215 Записывает в dataset.cols значение count[1]
216 Записывает в dataset.data значение new T[dataset.rows*dataset.cols]
218 Записывает в plist_id значение H5Pcreate(H5P_DATASET_XFER)
219 Вызывает H5Pset_dxpl_mpio(plist_id, H5FD_MPIO_COLLECTIVE)
220 Записывает в status значение H5Dread(dataset_id, get_hdf5_type<T>(), memspace_id, space_id, plist_id, dataset.data)
221 Вызывает CHECK_ERROR(status, "Error reading dataset")
223 Вызывает H5Pclose(plist_id)
224 Вызывает H5Sclose(space_id)
225 Вызывает H5Sclose(memspace_id)
226 Вызывает H5Dclose(dataset_id)
227 Вызывает H5Fclose(file_id)
```

<a id="sym-712564"></a>

## cvflann::greater::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/heap.h, строка 48 · function

```
bool cvflann::greater::operator ()(const T & x,const T & y) const
```

Результат определяет оператор < для левого операнда y и правого операнда x.

AST · строки 48–51

```
50 Возвращает y < x
```

<a id="sym-712565"></a>

## cvflann::Heap::Heap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/heap.h, строка 75 · function

```
cvflann::Heap::Heap(const int capacity)
```

Передаёт управление reserve с аргументами capacity. Сам вызов записан как отдельная инструкция.

AST · строки 75–78

```
77 Вызывает reserve(capacity)
```

<a id="sym-712566"></a>

## cvflann::Heap::Heap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/heap.h, строка 85 · function

```
cvflann::Heap::Heap(std::vector<T> && vec)
```

AST · строки 85–89

```
86 Инициализирует — : heap(std::move(vec))
88 Вызывает std::make_heap(heap.begin(), heap.end(), greater<T>())
```

<a id="sym-712567"></a>

## cvflann::Heap::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/heap.h, строка 95 · function

```
int cvflann::Heap::size() const
```

AST · строки 95–98

```
97 Возвращает (int)heap.size()
```

<a id="sym-712568"></a>

## cvflann::Heap::capacity

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/heap.h, строка 104 · function

```
int cvflann::Heap::capacity() const
```

AST · строки 104–107

```
106 Возвращает (int)heap.capacity()
```

<a id="sym-712569"></a>

## cvflann::Heap::empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/heap.h, строка 114 · function

```
bool cvflann::Heap::empty()
```

Возвращает результат heap.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает heap.empty()
```

<a id="sym-712570"></a>

## cvflann::Heap::clear

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/heap.h, строка 122 · function

```
void cvflann::Heap::clear()
```

Передаёт управление heap.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 122–125

```
124 Вызывает heap.clear()
```

<a id="sym-712571"></a>

## cvflann::Heap::reserve

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/heap.h, строка 132 · function

```
void cvflann::Heap::reserve(const int capacity)
```

Передаёт управление heap.reserve с аргументами capacity. Сам вызов записан как отдельная инструкция.

AST · строки 132–135

```
134 Вызывает heap.reserve(capacity)
```

<a id="sym-712572"></a>

## cvflann::Heap::insert

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/heap.h, строка 145 · function

```
void cvflann::Heap::insert(T value)
```

AST · строки 145–154

```
148 Если (size() == capacity())
149   Завершает вызов без значения
152 Вызывает heap.push_back(value)
153 Вызывает std::push_heap(heap.begin(), heap.end(), greater<T>())
```

<a id="sym-712573"></a>

## cvflann::Heap::popMin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/heap.h, строка 162 · function

```
bool cvflann::Heap::popMin(T & value)
```

AST · строки 162–173

```
164 Если (empty())
165   Возвращает false
168 Записывает в value значение heap[0]
169 Вызывает std::pop_heap(heap.begin(), heap.end(), greater<T>())
170 Вызывает heap.pop_back()
172 Возвращает true
```

<a id="sym-712574"></a>

## cvflann::Heap::getPooledInstance

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/heap.h, строка 188 · function

```
cv::Ptr<Heap<T>> cvflann::Heap::getPooledInstance(const HashableT & poolId,const int capacity,int iterThreshold=0)
```

AST · строки 188–237

```
191 Объявляет — static cv::Mutex mutex;
192 Объявляет — const cv::AutoLock lock(mutex);
194 Операция — struct HeapMapValueType { cv::Ptr<Heap<T>> heapPtr; int iterCounter; }
198 Операция — typedef std::unordered_map<HashableT, HeapMapValueType> HeapMapType;
200 Объявляет — static HeapMapType heapsPool;
201 Объявляет — typename HeapMapType::iterator heapIt = heapsPool.find(poolId);
203 Если (heapIt == heapsPool.end())
206   Объявляет — HeapMapValueType heapAndTimePair = {cv::makePtr<Heap<T>>(capacity), 0};
207   Объявляет — const std::pair<typename HeapMapType::iterator, bool>& emplaceResult = heapsPool.emplace(poolId, std::move(heapAndTimePair));
208   Вызывает CV_CheckEQ(static_cast<int>(emplaceResult.second), 1, "Failed to insert the heap into its memory pool")
209   Записывает в heapIt значение emplaceResult.first
211 Иначе
213   Вызывает CV_CheckEQ(heapIt->second.heapPtr.use_count(), 1, "Cannot modify a heap that is currently accessed by another caller")
214   Вызывает heapIt->second.heapPtr->clear()
215   Вызывает heapIt->second.heapPtr->reserve(capacity)
216   Записывает в heapIt->second.iterCounter значение 0
219 Если (iterThreshold <= 1)
220   Записывает в iterThreshold значение 2 * cv::getNumThreads()
224 Объявляет — typename HeapMapType::iterator cleanupIt = heapsPool.begin();
225 Цикл с условием — while (cleanupIt != heapsPool.end())
227   Если (cleanupIt->second.iterCounter++ > iterThreshold)
229     Вызывает CV_Assert(cleanupIt != heapIt)
230     Записывает в cleanupIt значение heapsPool.erase(cleanupIt)
231     Переходит к следующей итерации — continue;
233   Операция — ++cleanupIt
236 Возвращает heapIt->second.heapPtr
```

<a id="sym-712575"></a>

## cvflann::HierarchicalClusteringIndexParams::HierarchicalClusteringIndexParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/hierarchical_clustering_index.h, строка 57 · function

```
cvflann::HierarchicalClusteringIndexParams::HierarchicalClusteringIndexParams(int branching=32,flann_centers_init_t centers_init=FLANN_CENTERS_RANDOM,int trees=4,int leaf_size=100)
```

AST · строки 57–70

```
61 Записывает в (*this)["algorithm"] значение FLANN_INDEX_HIERARCHICAL
63 Записывает в (*this)["branching"] значение branching
65 Записывает в (*this)["centers_init"] значение centers_init
67 Записывает в (*this)["trees"] значение trees
69 Записывает в (*this)["leaf_size"] значение leaf_size
```

<a id="sym-712576"></a>

## cvflann::HierarchicalClusteringIndex::chooseCentersRandom

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/hierarchical_clustering_index.h, строка 109 · function

```
void cvflann::HierarchicalClusteringIndex::chooseCentersRandom(int k,int * dsindices,int indices_length,int * centers,int & centers_length)
```

AST · строки 109–137

```
111 Объявляет — UniqueRandom r(indices_length);
113 Объявляет — int index;
114 Цикл — for (index=0; index<k; ++index)
115   Объявляет — bool duplicate = true;
116   Объявляет — int rnd;
117   Цикл с условием — while (duplicate)
118     Записывает в duplicate значение false
119     Записывает в rnd значение r.next()
120     Если (rnd<0)
121       Записывает в centers_length значение index
122       Завершает вызов без значения
125     Записывает в centers[index] значение dsindices[rnd]
127     Цикл — for (int j=0; j<index; ++j)
128       Объявляет — DistanceType sq = distance(dataset[centers[index]], dataset[centers[j]], dataset.cols);
129       Если (sq<1e-16)
130         Записывает в duplicate значение true
136 Записывает в centers_length значение index
```

<a id="sym-712577"></a>

## cvflann::HierarchicalClusteringIndex::chooseCentersGonzales

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/hierarchical_clustering_index.h, строка 150 · function

```
void cvflann::HierarchicalClusteringIndex::chooseCentersGonzales(int k,int * dsindices,int indices_length,int * centers,int & centers_length)
```

AST · строки 150–185

```
152 Объявляет — int n = indices_length;
154 Объявляет — int rnd = rand_int(n);
155 Вызывает CV_DbgAssert(rnd >=0 && rnd < n)
157 Записывает в centers[0] значение dsindices[rnd]
159 Объявляет — int index;
160 Цикл — for (index=1; index<k; ++index)
162   Объявляет — int best_index = -1;
163   Объявляет — DistanceType best_val = 0;
164   Цикл — for (int j=0; j<n; ++j)
165     Объявляет — DistanceType dist = distance(dataset[centers[0]],dataset[dsindices[j]],dataset.cols);
166     Цикл — for (int i=1; i<index; ++i)
167       Объявляет — DistanceType tmp_dist = distance(dataset[centers[i]],dataset[dsindices[j]],dataset.cols);
168       Если (tmp_dist<dist)
169         Записывает в dist значение tmp_dist
172     Если (dist>best_val)
173       Записывает в best_val значение dist
174       Записывает в best_index значение j
177   Если (best_index!=-1)
178     Записывает в centers[index] значение dsindices[best_index]
180   Иначе
181     Выходит из ближайшего цикла или switch — break;
184 Записывает в centers_length значение index
```

<a id="sym-712578"></a>

## cvflann::HierarchicalClusteringIndex::chooseCentersKMeanspp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/hierarchical_clustering_index.h, строка 201 · function

```
void cvflann::HierarchicalClusteringIndex::chooseCentersKMeanspp(int k,int * dsindices,int indices_length,int * centers,int & centers_length)
```

AST · строки 201–267

```
203 Объявляет — int n = indices_length;
205 Объявляет — double currentPot = 0;
206 Объявляет — DistanceType* closestDistSq = new DistanceType[n];
209 Объявляет — int index = rand_int(n);
210 Вызывает CV_DbgAssert(index >=0 && index < n)
211 Записывает в centers[0] значение dsindices[index]
215 Цикл — for (int i = 0; i < n; i++)
216   Записывает в closestDistSq[i] значение distance(dataset[dsindices[i]], dataset[dsindices[index]], dataset.cols)
217   Записывает в closestDistSq[i] значение ensureSquareDistance<Distance>( closestDistSq[i] )
218   Обновляет currentPot операцией += с closestDistSq[i]
222 Объявляет — const int numLocalTries = 1;
225 Объявляет — int centerCount;
226 Цикл — for (centerCount = 1; centerCount < k; centerCount++)
229   Объявляет — double bestNewPot = -1;
230   Объявляет — int bestNewIndex = 0;
231   Цикл — for (int localTrial = 0; localTrial < numLocalTries; localTrial++)
235     Объявляет — double randVal = rand_double(currentPot);
236     Цикл — for (index = 0; index < n-1; index++)
237       Если (randVal <= closestDistSq[index])
237         Выходит из ближайшего цикла или switch — break;
238       Иначе
238         Обновляет randVal операцией -= с closestDistSq[index]
242     Объявляет — double newPot = 0;
243     Цикл — for (int i = 0; i < n; i++)
244       Объявляет — DistanceType dist = distance(dataset[dsindices[i]], dataset[dsindices[index]], dataset.cols);
245       Обновляет newPot операцией += с std::min( ensureSquareDistance<Distance>(dist), closestDistSq[i] )
249     Если ((bestNewPot < 0)||(newPot < bestNewPot))
250       Записывает в bestNewPot значение newPot
251       Записывает в bestNewIndex значение index
256   Записывает в centers[centerCount] значение dsindices[bestNewIndex]
257   Записывает в currentPot значение bestNewPot
258   Цикл — for (int i = 0; i < n; i++)
259     Объявляет — DistanceType dist = distance(dataset[dsindices[i]], dataset[dsindices[bestNewIndex]], dataset.cols);
260     Записывает в closestDistSq[i] значение std::min( ensureSquareDistance<Distance>(dist), closestDistSq[i] )
264 Записывает в centers_length значение centerCount
266 Операция — delete[] closestDistSq
```

<a id="sym-712579"></a>

## cvflann::HierarchicalClusteringIndex::GroupWiseCenterChooser

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/hierarchical_clustering_index.h, строка 287 · function

```
void cvflann::HierarchicalClusteringIndex::GroupWiseCenterChooser(int k,int * dsindices,int indices_length,int * centers,int & centers_length)
```

AST · строки 287–345

```
289 Объявляет — const float kSpeedUpFactor = 1.3f;
291 Объявляет — int n = indices_length;
293 Объявляет — DistanceType* closestDistSq = new DistanceType[n];
296 Объявляет — int index = rand_int(n);
297 Вызывает CV_DbgAssert(index >=0 && index < n)
298 Записывает в centers[0] значение dsindices[index]
300 Цикл — for (int i = 0; i < n; i++)
301   Записывает в closestDistSq[i] значение distance(dataset[dsindices[i]], dataset[dsindices[index]], dataset.cols)
306 Объявляет — int centerCount;
307 Цикл — for (centerCount = 1; centerCount < k; centerCount++)
310   Объявляет — double bestNewPot = -1;
311   Объявляет — int bestNewIndex = 0;
312   Объявляет — DistanceType furthest = 0;
313   Цикл — for (index = 0; index < n; index++)
316     Если ( closestDistSq[index] > kSpeedUpFactor * (float)furthest )
319       Объявляет — double newPot = 0;
320       Цикл — for (int i = 0; i < n; i++)
321         Обновляет newPot операцией += с std::min( distance(dataset[dsindices[i]], dataset[dsindices[index]], dataset.cols) , closestDistSq[i] )
326       Если ((bestNewPot < 0)||(newPot <= bestNewPot))
327         Записывает в bestNewPot значение newPot
328         Записывает в bestNewIndex значение index
329         Записывает в furthest значение closestDistSq[index]
335   Записывает в centers[centerCount] значение dsindices[bestNewIndex]
336   Цикл — for (int i = 0; i < n; i++)
337     Записывает в closestDistSq[i] значение std::min( distance(dataset[dsindices[i]], dataset[dsindices[bestNewIndex]], dataset.cols) , closestDistSq[i] )
342 Записывает в centers_length значение centerCount
344 Операция — delete[] closestDistSq
```

<a id="sym-712580"></a>

## cvflann::HierarchicalClusteringIndex::HierarchicalClusteringIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/hierarchical_clustering_index.h, строка 358 · function

```
cvflann::HierarchicalClusteringIndex::HierarchicalClusteringIndex(const Matrix<ElementType> & inputData,const IndexParams & index_params=HierarchicalClusteringIndexParams (),Distance d=Distance ())
```

AST с фрагментами · строки 358–395

```
360 Инициализирует — : dataset(inputData), params(index_params), root(NULL), indices(NULL), distance(d)
362 Записывает в memoryCounter значение 0
364 Записывает в size_ значение dataset.rows
365 Записывает в veclen_ значение dataset.cols
367 Записывает в branching_ значение get_param(params,"branching",32)
368 Записывает в centers_init_ значение get_param(params,"centers_init", FLANN_CENTERS_RANDOM)
369 Записывает в trees_ значение get_param(params,"trees",4)
370 Записывает в leaf_size_ значение get_param(params,"leaf_size",100)
372 Если (centers_init_==FLANN_CENTERS_RANDOM)
373   Записывает в chooseCenters значение &HierarchicalClusteringIndex::chooseCentersRandom
375 Иначе
375   Если (centers_init_==FLANN_CENTERS_GONZALES)
376     Записывает в chooseCenters значение &HierarchicalClusteringIndex::chooseCentersGonzales
378   Иначе
378     Если (centers_init_==FLANN_CENTERS_KMEANSPP)
379       Записывает в chooseCenters значение &HierarchicalClusteringIndex::chooseCentersKMeanspp
381     Иначе
381       Если (centers_init_==FLANN_CENTERS_GROUPWISE)
382         Записывает в chooseCenters значение &HierarchicalClusteringIndex::GroupWiseCenterChooser
384       Иначе
385         Вызывает FLANN_THROW(cv::Error::StsError, "Unknown algorithm for choosing initial centers.")
388 Записывает в root значение new NodePtr[trees_]
389 Записывает в indices значение new int
391 Цикл — for (int i=0; i<trees_; ++i)
392   Записывает в root[i] значение NULL
393   Записывает в indices[i] значение NULL
```

<a id="sym-712581"></a>

## cvflann::HierarchicalClusteringIndex::HierarchicalClusteringIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/hierarchical_clustering_index.h, строка 397 · prototype

```
cvflann::HierarchicalClusteringIndex::HierarchicalClusteringIndex(const HierarchicalClusteringIndex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-712582"></a>

## cvflann::HierarchicalClusteringIndex::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/hierarchical_clustering_index.h, строка 398 · prototype

```
HierarchicalClusteringIndex & cvflann::HierarchicalClusteringIndex::operator =(const HierarchicalClusteringIndex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-712583"></a>

## cvflann::HierarchicalClusteringIndex::~HierarchicalClusteringIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/hierarchical_clustering_index.h, строка 405 · function

```
cvflann::HierarchicalClusteringIndex::~HierarchicalClusteringIndex()
```

AST · строки 405–415

```
407 Если (root!=NULL)
408   Операция — delete[] root
411 Если (indices!=NULL)
412   Вызывает free_indices()
413   Операция — delete[] indices
```

<a id="sym-712584"></a>

## cvflann::HierarchicalClusteringIndex::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/hierarchical_clustering_index.h, строка 420 · function

```
size_t cvflann::HierarchicalClusteringIndex::size() const
```

AST · строки 420–423

```
422 Возвращает size_
```

<a id="sym-712585"></a>

## cvflann::HierarchicalClusteringIndex::veclen

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/hierarchical_clustering_index.h, строка 428 · function

```
size_t cvflann::HierarchicalClusteringIndex::veclen() const
```

AST · строки 428–431

```
430 Возвращает veclen_
```

<a id="sym-712586"></a>

## cvflann::HierarchicalClusteringIndex::usedMemory

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/hierarchical_clustering_index.h, строка 438 · function

```
int cvflann::HierarchicalClusteringIndex::usedMemory() const
```

AST · строки 438–441

```
440 Возвращает pool.usedMemory+pool.wastedMemory+memoryCounter
```

<a id="sym-712587"></a>

## cvflann::HierarchicalClusteringIndex::buildIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/hierarchical_clustering_index.h, строка 446 · function

```
void cvflann::HierarchicalClusteringIndex::buildIndex()
```

AST · строки 446–462

```
448 Если (branching_<2)
449   Вызывает FLANN_THROW(cv::Error::StsError, "Branching factor must be at least 2")
452 Вызывает free_indices()
454 Цикл — for (int i=0; i<trees_; ++i)
455   Записывает в indices[i] значение new int[size_]
456   Цикл — for (size_t j=0; j<size_; ++j)
457     Записывает в indices[i][j] значение (int)j
459   Записывает в root[i] значение pool.allocate<Node>()
460   Вызывает computeClustering(root[i], indices[i], (int)size_, branching_,0)
```

<a id="sym-712588"></a>

## cvflann::HierarchicalClusteringIndex::getType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/hierarchical_clustering_index.h, строка 465 · function

```
flann_algorithm_t cvflann::HierarchicalClusteringIndex::getType() const
```

AST · строки 465–468

```
467 Возвращает FLANN_INDEX_HIERARCHICAL
```

<a id="sym-712589"></a>

## cvflann::HierarchicalClusteringIndex::saveIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/hierarchical_clustering_index.h, строка 471 · function

```
void cvflann::HierarchicalClusteringIndex::saveIndex(FILE * stream)
```

AST · строки 471–483

```
473 Вызывает save_value(stream, branching_)
474 Вызывает save_value(stream, trees_)
475 Вызывает save_value(stream, centers_init_)
476 Вызывает save_value(stream, leaf_size_)
477 Вызывает save_value(stream, memoryCounter)
478 Цикл — for (int i=0; i<trees_; ++i)
479   Вызывает save_value(stream, *indices[i], size_)
480   Вызывает save_tree(stream, root[i], i)
```

<a id="sym-712590"></a>

## cvflann::HierarchicalClusteringIndex::loadIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/hierarchical_clustering_index.h, строка 486 · function

```
void cvflann::HierarchicalClusteringIndex::loadIndex(FILE * stream)
```

AST с фрагментами · строки 486–516

```
488 Если (root!=NULL)
489   Операция — delete[] root
492 Если (indices!=NULL)
493   Вызывает free_indices()
494   Операция — delete[] indices
497 Вызывает load_value(stream, branching_)
498 Вызывает load_value(stream, trees_)
499 Вызывает load_value(stream, centers_init_)
500 Вызывает load_value(stream, leaf_size_)
501 Вызывает load_value(stream, memoryCounter)
503 Записывает в indices значение new int*[trees_]; root = new NodePtr[trees_]
505 Цикл — for (int i=0; i<trees_; ++i)
506   Записывает в indices[i] значение new int[size_]
507   Вызывает load_value(stream, *indices[i], size_)
508   Вызывает load_tree(stream, root[i], i)
511 Записывает в params["algorithm"] значение getType()
512 Записывает в params["branching"] значение branching_
513 Записывает в params["trees"] значение trees_
514 Записывает в params["centers_init"] значение centers_init_
515 Записывает в params["leaf_size"] значение leaf_size_
```

<a id="sym-712591"></a>

## cvflann::HierarchicalClusteringIndex::findNeighbors

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/hierarchical_clustering_index.h, строка 528 · function

```
void cvflann::HierarchicalClusteringIndex::findNeighbors(ResultSet<DistanceType> & result,const ElementType * vec,const SearchParams & searchParams)
```

AST · строки 528–552

```
531 Объявляет — const int maxChecks = get_param(searchParams,"checks",32);
532 Объявляет — const bool explore_all_trees = get_param(searchParams,"explore_all_trees",false);
535 Объявляет — const cv::Ptr<Heap<BranchSt>>& heap = Heap<BranchSt>::getPooledInstance(cv::utils::getThreadID(), (int)size_);
537 Объявляет — std::vector<bool> checked(size_,false);
538 Объявляет — int checks = 0;
539 Цикл — for (int i=0; i<trees_; ++i)
540   Вызывает findNN(root[i], result, vec, checks, maxChecks, heap, checked, explore_all_trees)
541   Если (!explore_all_trees && (checks >= maxChecks) && result.full())
542     Выходит из ближайшего цикла или switch — break;
545 Объявляет — BranchSt branch;
546 Цикл с условием — while (heap->popMin(branch) && (checks<maxChecks || !result.full()))
547   Объявляет — NodePtr node = branch.node;
548   Вызывает findNN(node, result, vec, checks, maxChecks, heap, checked, false)
551 Вызывает CV_Assert(result.full())
```

<a id="sym-712592"></a>

## cvflann::HierarchicalClusteringIndex::getParameters

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/hierarchical_clustering_index.h, строка 554 · function

```
IndexParams cvflann::HierarchicalClusteringIndex::getParameters() const
```

AST · строки 554–557

```
556 Возвращает params
```

<a id="sym-712593"></a>

## cvflann::HierarchicalClusteringIndex::save_tree

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/hierarchical_clustering_index.h, строка 599 · function

```
void cvflann::HierarchicalClusteringIndex::save_tree(FILE * stream,NodePtr node,int num)
```

AST · строки 599–611

```
601 Вызывает save_value(stream, *node)
602 Если (node->childs==NULL)
603   Объявляет — int indices_offset = (int)(node->indices - indices[num]);
604   Вызывает save_value(stream, indices_offset)
606 Иначе
607   Цикл — for(int i=0; i<branching_; ++i)
608     Вызывает save_tree(stream, node->childs[i], num)
```

<a id="sym-712594"></a>

## cvflann::HierarchicalClusteringIndex::load_tree

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/hierarchical_clustering_index.h, строка 614 · function

```
void cvflann::HierarchicalClusteringIndex::load_tree(FILE * stream,NodePtr & node,int num)
```

AST · строки 614–629

```
616 Записывает в node значение pool.allocate<Node>()
617 Вызывает load_value(stream, *node)
618 Если (node->childs==NULL)
619   Объявляет — int indices_offset;
620   Вызывает load_value(stream, indices_offset)
621   Записывает в node->indices значение indices[num] + indices_offset
623 Иначе
624   Записывает в node->childs значение pool.allocate<NodePtr>(branching_)
625   Цикл — for(int i=0; i<branching_; ++i)
626     Вызывает load_tree(stream, node->childs[i], num)
```

<a id="sym-712595"></a>

## cvflann::HierarchicalClusteringIndex::free_indices

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/hierarchical_clustering_index.h, строка 635 · function

```
void cvflann::HierarchicalClusteringIndex::free_indices()
```

AST · строки 635–645

```
637 Если (indices!=NULL)
638   Цикл — for(int i=0; i<trees_; ++i)
639     Если (indices[i]!=NULL)
640       Операция — delete[] indices[i]
641       Записывает в indices[i] значение NULL
```

<a id="sym-712596"></a>

## cvflann::HierarchicalClusteringIndex::computeLabels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/hierarchical_clustering_index.h, строка 648 · function

```
void cvflann::HierarchicalClusteringIndex::computeLabels(int * dsindices,int indices_length,int * centers,int centers_length,int * labels,DistanceType & cost)
```

AST · строки 648–664

```
650 Записывает в cost значение 0
651 Цикл — for (int i=0; i<indices_length; ++i)
652   Объявляет — ElementType* point = dataset[dsindices[i]];
653   Объявляет — DistanceType dist = distance(point, dataset[centers[0]], veclen_);
654   Записывает в labels[i] значение 0
655   Цикл — for (int j=1; j<centers_length; ++j)
656     Объявляет — DistanceType new_dist = distance(point, dataset[centers[j]], veclen_);
657     Если (dist>new_dist)
658       Записывает в labels[i] значение j
659       Записывает в dist значение new_dist
662   Обновляет cost операцией += с dist
```

<a id="sym-712597"></a>

## cvflann::HierarchicalClusteringIndex::computeClustering

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/hierarchical_clustering_index.h, строка 677 · function

```
void cvflann::HierarchicalClusteringIndex::computeClustering(NodePtr node,int * dsindices,int indices_length,int branching,int level)
```

AST с фрагментами · строки 677–725

```
679 Записывает в node->size значение indices_length
680 Записывает в node->level значение level
682 Если (indices_length < leaf_size_)
683   Записывает в node->indices значение dsindices
684   Вызывает std::sort(node->indices,node->indices+indices_length)
685   Записывает в node->childs значение NULL
686   Завершает вызов без значения
689 Объявляет — std::vector<int> centers(branching);
690 Объявляет — std::vector<int> labels(indices_length);
692 Объявляет — int centers_length;
693 Вызывает (this->*chooseCenters)(branching, dsindices, indices_length, &centers[0], centers_length)
695 Если (centers_length<branching)
696   Записывает в node->indices значение dsindices
697   Вызывает std::sort(node->indices,node->indices+indices_length)
698   Записывает в node->childs значение NULL
699   Завершает вызов без значения
704 Объявляет — DistanceType cost;
705 Вызывает computeLabels(dsindices, indices_length, &centers[0], centers_length, &labels[0], cost)
707 Записывает в node->childs значение pool.allocate<NodePtr>(branching)
708 Объявляет — int start = 0;
709 Объявляет — int end = start;
710 Цикл — for (int i=0; i<branching; ++i)
711   Цикл — for (int j=0; j<indices_length; ++j)
712     Если (labels[j]==i)
713       Вызывает std::swap(dsindices[j],dsindices[end])
714       Вызывает std::swap(labels[j],labels[end])
715       Операция — end++
719   Записывает в node->childs[i] значение pool.allocate<Node>()
720   Записывает в node->childs[i]->pivot значение centers[i]
721   Записывает в node->childs[i]->indices значение NULL
722   Вызывает computeClustering(node->childs[i],dsindices+start, end-start, branching, level+1)
723   Записывает в start значение end
```

<a id="sym-712598"></a>

## cvflann::HierarchicalClusteringIndex::findNN

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/hierarchical_clustering_index.h, строка 742 · function

```
void cvflann::HierarchicalClusteringIndex::findNN(NodePtr node,ResultSet<DistanceType> & result,const ElementType * vec,int & checks,int maxChecks,const cv::Ptr<Heap<BranchSt>> & heap,std::vector<bool> & checked,bool explore_all_trees=false)
```

AST · строки 742–777

```
745 Если (node->childs==NULL)
746   Если (!explore_all_trees && (checks>=maxChecks) && result.full())
747     Завершает вызов без значения
749   Цикл — for (int i=0; i<node->size; ++i)
750     Объявляет — int index = node->indices[i];
751     Если (!checked[index])
752       Объявляет — DistanceType dist = distance(dataset[index], vec, veclen_);
753       Вызывает result.addPoint(dist, index)
754       Записывает в checked[index] значение true
755       Операция — ++checks
759 Иначе
760   Объявляет — DistanceType* domain_distances = new DistanceType[branching_];
761   Объявляет — int best_index = 0;
762   Записывает в domain_distances[best_index] значение distance(vec, dataset[node->childs[best_index]->pivot], veclen_)
763   Цикл — for (int i=1; i<branching_; ++i)
764     Записывает в domain_distances[i] значение distance(vec, dataset[node->childs[i]->pivot], veclen_)
765     Если (domain_distances[i]<domain_distances[best_index])
766       Записывает в best_index значение i
769   Цикл — for (int i=0; i<branching_; ++i)
770     Если (i!=best_index)
771       Вызывает heap->insert(BranchSt(node->childs[i],domain_distances[i]))
774   Операция — delete[] domain_distances
775   Вызывает findNN(node->childs[best_index],result,vec, checks, maxChecks, heap, checked, explore_all_trees)
```

<a id="sym-712599"></a>

## cvflann::countCorrectMatches

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/index_testing.h, строка 49 · function

```
int cvflann::countCorrectMatches(int * neighbors,int * groundTruth,int n)
```

AST · строки 49–61

```
51 Объявляет — int count = 0;
52 Цикл — for (int i=0; i<n; ++i)
53   Цикл — for (int k=0; k<n; ++k)
54     Если (neighbors[i]==groundTruth[k])
55       Операция — count++
56       Выходит из ближайшего цикла или switch — break;
60 Возвращает count
```

<a id="sym-712600"></a>

## cvflann::computeDistanceRaport

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/index_testing.h, строка 65 · function

```
Distance::ResultType cvflann::computeDistanceRaport(const Matrix<typename Distance::ElementType> & inputData,typename Distance::ElementType * target,int * neighbors,int * groundTruth,int veclen,int n,const Distance & distance)
```

AST · строки 65–84

```
68 Операция — typedef typename Distance::ResultType DistanceType;
70 Объявляет — DistanceType ret = 0;
71 Цикл — for (int i=0; i<n; ++i)
72   Объявляет — DistanceType den = distance(inputData[groundTruth[i]], target, veclen);
73   Объявляет — DistanceType num = distance(inputData[neighbors[i]], target, veclen);
75   Если ((den==0)&&(num==0))
76     Обновляет ret операцией += с 1
78   Иначе
79     Обновляет ret операцией += с num/den
83 Возвращает ret
```

<a id="sym-712601"></a>

## cvflann::search_with_ground_truth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/index_testing.h, строка 87 · function

```
float cvflann::search_with_ground_truth(NNIndex<Distance> & index,const Matrix<typename Distance::ElementType> & inputData,const Matrix<typename Distance::ElementType> & testData,const Matrix<int> & matches,int nn,int checks,float & time,typename Distance::ResultType & dist,const Distance & distance,int skipMatches)
```

AST · строки 87–134

```
91 Операция — typedef typename Distance::ResultType DistanceType;
93 Если (matches.cols<size_t(nn))
94   Вызывает Logger::info("matches.cols=%d, nn=%d\n",matches.cols,nn)
96   Вызывает FLANN_THROW(cv::Error::StsError, "Ground truth is not computed for as many neighbors as requested")
99 Объявляет — KNNResultSet<DistanceType> resultSet(nn+skipMatches);
100 Объявляет — SearchParams searchParams(checks);
102 Объявляет — std::vector<int> indices(nn+skipMatches);
103 Объявляет — std::vector<DistanceType> dists(nn+skipMatches);
104 Объявляет — int* neighbors = &indices[skipMatches];
106 Объявляет — int correct = 0;
107 Объявляет — DistanceType distR = 0;
108 Объявляет — StartStopTimer t;
109 Объявляет — int repeats = 0;
110 Цикл с условием — while (t.value<0.2)
111   Операция — repeats++
112   Вызывает t.start()
113   Записывает в correct значение 0
114   Записывает в distR значение 0
115   Цикл — for (size_t i = 0; i < testData.rows; i++)
116     Вызывает resultSet.init(&indices[0], &dists[0])
117     Вызывает index.findNeighbors(resultSet, testData[i], searchParams)
119     Обновляет correct операцией += с countCorrectMatches(neighbors,matches[i], nn)
120     Обновляет distR операцией += с computeDistanceRaport<Distance>(inputData, testData[i], neighbors, matches[i], (int)testData.cols, nn, distance)
122   Вызывает t.stop()
124 Записывает в time значение float(t.value/repeats)
126 Объявляет — float precicion = (float)correct/(nn*testData.rows);
128 Записывает в dist значение distR/(testData.rows*nn)
130 Вызывает Logger::info("%8d %10.4g %10.5g %10.5g %10.5g\n", checks, precicion, time, 1000.0 * time / testData.rows, dist)
133 Возвращает precicion
```

<a id="sym-712602"></a>

## cvflann::test_index_checks

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/index_testing.h, строка 138 · function

```
float cvflann::test_index_checks(NNIndex<Distance> & index,const Matrix<typename Distance::ElementType> & inputData,const Matrix<typename Distance::ElementType> & testData,const Matrix<int> & matches,int checks,float & precision,const Distance & distance,int nn=1,int skipMatches=0)
```

AST · строки 138–152

```
142 Операция — typedef typename Distance::ResultType DistanceType;
144 Вызывает Logger::info("  Nodes  Precision(%)   Time(s)   Time/vec(ms)  Mean dist\n")
145 Вызывает Logger::info("---------------------------------------------------------\n")
147 Объявляет — float time = 0;
148 Объявляет — DistanceType dist = 0;
149 Записывает в precision значение search_with_ground_truth(index, inputData, testData, matches, nn, checks, time, dist, distance, skipMatches)
151 Возвращает time
```

<a id="sym-712603"></a>

## cvflann::test_index_precision

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/index_testing.h, строка 155 · function

```
float cvflann::test_index_precision(NNIndex<Distance> & index,const Matrix<typename Distance::ElementType> & inputData,const Matrix<typename Distance::ElementType> & testData,const Matrix<int> & matches,float precision,int & checks,const Distance & distance,int nn=1,int skipMatches=0)
```

AST · строки 155–224

```
159 Операция — typedef typename Distance::ResultType DistanceType;
160 Объявляет — const float SEARCH_EPS = 0.001f;
162 Вызывает Logger::info("  Nodes  Precision(%)   Time(s)   Time/vec(ms)  Mean dist\n")
163 Вызывает Logger::info("---------------------------------------------------------\n")
165 Объявляет — int c2 = 1;
166 Объявляет — float p2;
167 Объявляет — int c1 = 1;
169 Объявляет — float time;
170 Объявляет — DistanceType dist;
172 Записывает в p2 значение search_with_ground_truth(index, inputData, testData, matches, nn, c2, time, dist, distance, skipMatches)
174 Если (p2>precision)
175   Вызывает Logger::info("Got as close as I can\n")
176   Записывает в checks значение c2
177   Возвращает time
180 Цикл с условием — while (p2<precision)
181   Записывает в c1 значение c2
183   Обновляет c2 операцией *= с 2
184   Записывает в p2 значение search_with_ground_truth(index, inputData, testData, matches, nn, c2, time, dist, distance, skipMatches)
187 Объявляет — int cx;
188 Объявляет — float realPrecision;
189 Если (fabs(p2-precision)>SEARCH_EPS)
190   Вызывает Logger::info("Start linear estimation\n")
194   Записывает в cx значение (c1+c2)/2
195   Записывает в realPrecision значение search_with_ground_truth(index, inputData, testData, matches, nn, cx, time, dist, distance, skipMatches)
196   Цикл с условием — while (fabs(realPrecision-precision)>SEARCH_EPS)
198     Если (realPrecision<precision)
199       Записывает в c1 значение cx
201     Иначе
202       Записывает в c2 значение cx
204     Записывает в cx значение (c1+c2)/2
205     Если (cx==c1)
206       Вызывает Logger::info("Got as close as I can\n")
207       Выходит из ближайшего цикла или switch — break;
209     Записывает в realPrecision значение search_with_ground_truth(index, inputData, testData, matches, nn, cx, time, dist, distance, skipMatches)
212   Записывает в c2 значение cx
213   Записывает в p2 значение realPrecision
216 Иначе
217   Вызывает Logger::info("No need for linear estimation\n")
218   Записывает в cx значение c2
219   Записывает в realPrecision значение p2
222 Записывает в checks значение cx
223 Возвращает time
```

<a id="sym-712604"></a>

## cvflann::test_index_precisions

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/index_testing.h, строка 228 · function

```
void cvflann::test_index_precisions(NNIndex<Distance> & index,const Matrix<typename Distance::ElementType> & inputData,const Matrix<typename Distance::ElementType> & testData,const Matrix<int> & matches,float * precisions,int precisions_length,const Distance & distance,int nn=1,int skipMatches=0,float maxTime=0)
```

AST · строки 228–315

```
232 Операция — typedef typename Distance::ResultType DistanceType;
234 Объявляет — const float SEARCH_EPS = 0.001;
237 Вызывает std::sort(precisions, precisions+precisions_length)
239 Объявляет — int pindex = 0;
240 Объявляет — float precision = precisions[pindex];
242 Вызывает Logger::info("  Nodes  Precision(%)   Time(s)   Time/vec(ms)  Mean dist\n")
243 Вызывает Logger::info("---------------------------------------------------------\n")
245 Объявляет — int c2 = 1;
246 Объявляет — float p2;
248 Объявляет — int c1 = 1;
249 Объявляет — float p1;
251 Объявляет — float time;
252 Объявляет — DistanceType dist;
254 Записывает в p2 значение search_with_ground_truth(index, inputData, testData, matches, nn, c2, time, dist, distance, skipMatches)
259 Цикл с условием — while (precisions[pindex]<p2 && pindex<precisions_length)
260   Операция — pindex++
263 Если (pindex==precisions_length)
264   Вызывает Logger::info("Got as close as I can\n")
265   Завершает вызов без значения
268 Цикл — for (int i=pindex; i<precisions_length; ++i)
270   Записывает в precision значение precisions[i]
271   Цикл с условием — while (p2<precision)
272     Записывает в c1 значение c2
273     Записывает в p1 значение p2
274     Обновляет c2 операцией *= с 2
275     Записывает в p2 значение search_with_ground_truth(index, inputData, testData, matches, nn, c2, time, dist, distance, skipMatches)
276     Если ((maxTime> 0)&&(time > maxTime)&&(p2<precision))
276       Завершает вызов без значения
279   Объявляет — int cx;
280   Объявляет — float realPrecision;
281   Если (fabs(p2-precision)>SEARCH_EPS)
282     Вызывает Logger::info("Start linear estimation\n")
286     Записывает в cx значение (c1+c2)/2
287     Записывает в realPrecision значение search_with_ground_truth(index, inputData, testData, matches, nn, cx, time, dist, distance, skipMatches)
288     Цикл с условием — while (fabs(realPrecision-precision)>SEARCH_EPS)
290       Если (realPrecision<precision)
291         Записывает в c1 значение cx
293       Иначе
294         Записывает в c2 значение cx
296       Записывает в cx значение (c1+c2)/2
297       Если (cx==c1)
298         Вызывает Logger::info("Got as close as I can\n")
299         Выходит из ближайшего цикла или switch — break;
301       Записывает в realPrecision значение search_with_ground_truth(index, inputData, testData, matches, nn, cx, time, dist, distance, skipMatches)
304     Записывает в c2 значение cx
305     Записывает в p2 значение realPrecision
308   Иначе
309     Вызывает Logger::info("No need for linear estimation\n")
310     Записывает в cx значение c2
311     Записывает в realPrecision значение p2
```

<a id="sym-712605"></a>

## cvflann::KDTreeIndexParams::KDTreeIndexParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kdtree_index.h, строка 55 · function

```
cvflann::KDTreeIndexParams::KDTreeIndexParams(int trees=4)
```

AST · строки 55–59

```
57 Записывает в (*this)["algorithm"] значение FLANN_INDEX_KDTREE
58 Записывает в (*this)["trees"] значение trees
```

<a id="sym-712606"></a>

## cvflann::KDTreeIndex::KDTreeIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kdtree_index.h, строка 84 · function

```
cvflann::KDTreeIndex::KDTreeIndex(const Matrix<ElementType> & inputData,const IndexParams & params=KDTreeIndexParams (),Distance d=Distance ())
```

AST · строки 84–102

```
85 Инициализирует — : dataset_(inputData), index_params_(params), distance_(d)
88 Записывает в size_ значение dataset_.rows
89 Записывает в veclen_ значение dataset_.cols
91 Записывает в trees_ значение get_param(index_params_,"trees",4)
92 Записывает в tree_roots_ значение new NodePtr[trees_]
95 Вызывает vind_.resize(size_)
96 Цикл — for (size_t i = 0; i < size_; ++i)
97   Записывает в vind_[i] значение int(i)
100 Записывает в mean_ значение new DistanceType[veclen_]
101 Записывает в var_ значение new DistanceType[veclen_]
```

<a id="sym-712607"></a>

## cvflann::KDTreeIndex::KDTreeIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kdtree_index.h, строка 105 · prototype

```
cvflann::KDTreeIndex::KDTreeIndex(const KDTreeIndex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-712608"></a>

## cvflann::KDTreeIndex::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kdtree_index.h, строка 106 · prototype

```
KDTreeIndex & cvflann::KDTreeIndex::operator =(const KDTreeIndex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-712609"></a>

## cvflann::KDTreeIndex::~KDTreeIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kdtree_index.h, строка 111 · function

```
cvflann::KDTreeIndex::~KDTreeIndex()
```

AST · строки 111–118

```
113 Если (tree_roots_!=NULL)
114   Операция — delete[] tree_roots_
116 Операция — delete[] mean_
117 Операция — delete[] var_
```

<a id="sym-712610"></a>

## cvflann::KDTreeIndex::buildIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kdtree_index.h, строка 123 · function

```
void cvflann::KDTreeIndex::buildIndex()
```

AST · строки 123–136

```
126 Цикл — for (int i = 0; i < trees_; i++)
128   Ветка препроцессора — #ifndef OPENCV_FLANN_USE_STD_RAND
129     Вызывает cv::randShuffle(vind_)
130     Ветка препроцессора — #else
131       Вызывает std::random_shuffle(vind_.begin(), vind_.end())
134   Записывает в tree_roots_[i] значение divideTree(&vind_[0], int(size_) )
```

<a id="sym-712611"></a>

## cvflann::KDTreeIndex::getType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kdtree_index.h, строка 139 · function

```
flann_algorithm_t cvflann::KDTreeIndex::getType() const
```

AST · строки 139–142

```
141 Возвращает FLANN_INDEX_KDTREE
```

<a id="sym-712612"></a>

## cvflann::KDTreeIndex::saveIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kdtree_index.h, строка 145 · function

```
void cvflann::KDTreeIndex::saveIndex(FILE * stream)
```

AST · строки 145–151

```
147 Вызывает save_value(stream, trees_)
148 Цикл — for (int i=0; i<trees_; ++i)
149   Вызывает save_tree(stream, tree_roots_[i])
```

<a id="sym-712613"></a>

## cvflann::KDTreeIndex::loadIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kdtree_index.h, строка 155 · function

```
void cvflann::KDTreeIndex::loadIndex(FILE * stream)
```

AST · строки 155–168

```
157 Вызывает load_value(stream, trees_)
158 Если (tree_roots_!=NULL)
159   Операция — delete[] tree_roots_
161 Записывает в tree_roots_ значение new NodePtr[trees_]
162 Цикл — for (int i=0; i<trees_; ++i)
163   Вызывает load_tree(stream,tree_roots_[i])
166 Записывает в index_params_["algorithm"] значение getType()
167 Записывает в index_params_["trees"] значение tree_roots_
```

<a id="sym-712614"></a>

## cvflann::KDTreeIndex::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kdtree_index.h, строка 173 · function

```
size_t cvflann::KDTreeIndex::size() const
```

AST · строки 173–176

```
175 Возвращает size_
```

<a id="sym-712615"></a>

## cvflann::KDTreeIndex::veclen

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kdtree_index.h, строка 181 · function

```
size_t cvflann::KDTreeIndex::veclen() const
```

AST · строки 181–184

```
183 Возвращает veclen_
```

<a id="sym-712616"></a>

## cvflann::KDTreeIndex::usedMemory

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kdtree_index.h, строка 190 · function

```
int cvflann::KDTreeIndex::usedMemory() const
```

AST · строки 190–193

```
192 Возвращает int(pool_.usedMemory+pool_.wastedMemory+dataset_.rows*sizeof(int))
```

<a id="sym-712617"></a>

## cvflann::KDTreeIndex::findNeighbors

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kdtree_index.h, строка 204 · function

```
void cvflann::KDTreeIndex::findNeighbors(ResultSet<DistanceType> & result,const ElementType * vec,const SearchParams & searchParams)
```

AST · строки 204–216

```
206 Объявляет — const int maxChecks = get_param(searchParams,"checks", 32);
207 Объявляет — const float epsError = 1+get_param(searchParams,"eps",0.0f);
208 Объявляет — const bool explore_all_trees = get_param(searchParams,"explore_all_trees",false);
210 Если (maxChecks==FLANN_CHECKS_UNLIMITED)
211   Вызывает getExactNeighbors(result, vec, epsError)
213 Иначе
214   Вызывает getNeighbors(result, vec, maxChecks, epsError, explore_all_trees)
```

<a id="sym-712618"></a>

## cvflann::KDTreeIndex::getParameters

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kdtree_index.h, строка 218 · function

```
IndexParams cvflann::KDTreeIndex::getParameters() const
```

AST · строки 218–221

```
220 Возвращает index_params_
```

<a id="sym-712619"></a>

## cvflann::KDTreeIndex::save_tree

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kdtree_index.h, строка 248 · function

```
void cvflann::KDTreeIndex::save_tree(FILE * stream,NodePtr tree)
```

AST · строки 248–257

```
250 Вызывает save_value(stream, *tree)
251 Если (tree->child1!=NULL)
252   Вызывает save_tree(stream, tree->child1)
254 Если (tree->child2!=NULL)
255   Вызывает save_tree(stream, tree->child2)
```

<a id="sym-712620"></a>

## cvflann::KDTreeIndex::load_tree

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kdtree_index.h, строка 260 · function

```
void cvflann::KDTreeIndex::load_tree(FILE * stream,NodePtr & tree)
```

AST · строки 260–270

```
262 Записывает в tree значение pool_.allocate<Node>()
263 Вызывает load_value(stream, *tree)
264 Если (tree->child1!=NULL)
265   Вызывает load_tree(stream, tree->child1)
267 Если (tree->child2!=NULL)
268   Вызывает load_tree(stream, tree->child2)
```

<a id="sym-712621"></a>

## cvflann::KDTreeIndex::divideTree

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kdtree_index.h, строка 282 · function

```
NodePtr cvflann::KDTreeIndex::divideTree(int * ind,int count)
```

AST · строки 282–304

```
284 Объявляет — NodePtr node = pool_.allocate<Node>();
287 Если ( count == 1)
288   Записывает в node->child1 значение node->child2 = NULL
289   Записывает в node->divfeat значение *ind
291 Иначе
292   Объявляет — int idx;
293   Объявляет — int cutfeat;
294   Объявляет — DistanceType cutval;
295   Вызывает meanSplit(ind, count, idx, cutfeat, cutval)
297   Записывает в node->divfeat значение cutfeat
298   Записывает в node->divval значение cutval
299   Записывает в node->child1 значение divideTree(ind, idx)
300   Записывает в node->child2 значение divideTree(ind+idx, count-idx)
303 Возвращает node
```

<a id="sym-712622"></a>

## cvflann::KDTreeIndex::meanSplit

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kdtree_index.h, строка 312 · function

```
void cvflann::KDTreeIndex::meanSplit(int * ind,int count,int & index,int & cutfeat,DistanceType & cutval)
```

AST · строки 312–354

```
314 Вызывает memset(mean_,0,veclen_*sizeof(DistanceType))
315 Вызывает memset(var_,0,veclen_*sizeof(DistanceType))
320 Объявляет — int cnt = std::min((int)SAMPLE_MEAN+1, count);
321 Цикл — for (int j = 0; j < cnt; ++j)
322   Объявляет — ElementType* v = dataset_[ind[j]];
323   Цикл — for (size_t k=0; k<veclen_; ++k)
324     Обновляет mean_[k] операцией += с v[k]
327 Цикл — for (size_t k=0; k<veclen_; ++k)
328   Обновляет mean_[k] операцией /= с cnt
332 Цикл — for (int j = 0; j < cnt; ++j)
333   Объявляет — ElementType* v = dataset_[ind[j]];
334   Цикл — for (size_t k=0; k<veclen_; ++k)
335     Объявляет — DistanceType dist = v[k] - mean_[k];
336     Обновляет var_[k] операцией += с dist * dist
340 Записывает в cutfeat значение selectDivision(var_)
341 Записывает в cutval значение mean_[cutfeat]
343 Объявляет — int lim1, lim2;
344 Вызывает planeSplit(ind, count, cutfeat, cutval, lim1, lim2)
346 Если (lim1>count/2)
346   Записывает в index значение lim1
347 Иначе
347   Если (lim2<count/2)
347     Записывает в index значение lim2
348   Иначе
348     Записывает в index значение count/2
353 Если ((lim1==count)||(lim2==0))
353   Записывает в index значение count/2
```

<a id="sym-712623"></a>

## cvflann::KDTreeIndex::selectDivision

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kdtree_index.h, строка 361 · function

```
int cvflann::KDTreeIndex::selectDivision(DistanceType * v)
```

AST · строки 361–387

```
363 Объявляет — int num = 0;
364 Объявляет — size_t topind[RAND_DIM];
367 Цикл — for (size_t i = 0; i < veclen_; ++i)
368   Если ((num < RAND_DIM)||(v[i] > v[topind[num-1]]))
370     Если (num < RAND_DIM)
371       Записывает в topind[num++] значение i
373     Иначе
374       Записывает в topind[num-1] значение i
377     Объявляет — int j = num - 1;
378     Цикл с условием — while (j > 0 && v[topind[j]] > v[topind[j-1]])
379       Вызывает std::swap(topind[j], topind[j-1])
380       Операция — --j
385 Объявляет — int rnd = rand_int(num);
386 Возвращает (int)topind[rnd]
```

<a id="sym-712624"></a>

## cvflann::KDTreeIndex::planeSplit

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kdtree_index.h, строка 399 · function

```
void cvflann::KDTreeIndex::planeSplit(int * ind,int count,int cutfeat,DistanceType cutval,int & lim1,int & lim2)
```

AST · строки 399–419

```
402 Объявляет — int left = 0;
403 Объявляет — int right = count-1;
404 Цикл — for (;; )
405   Цикл с условием — while (left<=right && dataset_[ind[left]][cutfeat]<cutval)
405     Операция — ++left
406   Цикл с условием — while (left<=right && dataset_[ind[right]][cutfeat]>=cutval)
406     Операция — --right
407   Если (left>right)
407     Выходит из ближайшего цикла или switch — break;
408   Вызывает std::swap(ind[left], ind[right])
408   Операция — ++left
408   Операция — --right
410 Записывает в lim1 значение left
411 Записывает в right значение count-1
412 Цикл — for (;; )
413   Цикл с условием — while (left<=right && dataset_[ind[left]][cutfeat]<=cutval)
413     Операция — ++left
414   Цикл с условием — while (left<=right && dataset_[ind[right]][cutfeat]>cutval)
414     Операция — --right
415   Если (left>right)
415     Выходит из ближайшего цикла или switch — break;
416   Вызывает std::swap(ind[left], ind[right])
416   Операция — ++left
416   Операция — --right
418 Записывает в lim2 значение left
```

<a id="sym-712625"></a>

## cvflann::KDTreeIndex::getExactNeighbors

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kdtree_index.h, строка 425 · function

```
void cvflann::KDTreeIndex::getExactNeighbors(ResultSet<DistanceType> & result,const ElementType * vec,float epsError)
```

AST · строки 425–436

```
429 Если (trees_ > 1)
430   Вызывает fprintf(stderr,"It doesn't make any sense to use more than one tree for exact search")
432 Если (trees_>0)
433   Вызывает searchLevelExact(result, vec, tree_roots_[0], 0.0, epsError)
435 Вызывает CV_Assert(result.full())
```

<a id="sym-712626"></a>

## cvflann::KDTreeIndex::getNeighbors

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kdtree_index.h, строка 443 · function

```
void cvflann::KDTreeIndex::getNeighbors(ResultSet<DistanceType> & result,const ElementType * vec,int maxCheck,float epsError,bool explore_all_trees=false)
```

AST · строки 443–469

```
446 Объявляет — int i;
447 Объявляет — BranchSt branch;
448 Объявляет — int checkCount = 0;
449 Объявляет — DynamicBitset checked(size_);
452 Объявляет — const cv::Ptr<Heap<BranchSt>>& heap = Heap<BranchSt>::getPooledInstance(cv::utils::getThreadID(), (int)size_);
455 Цикл — for (i = 0; i < trees_; ++i)
456   Вызывает searchLevel(result, vec, tree_roots_[i], 0, checkCount, maxCheck, epsError, heap, checked, explore_all_trees)
458   Если (!explore_all_trees && (checkCount >= maxCheck) && result.full())
459     Выходит из ближайшего цикла или switch — break;
463 Цикл с условием — while ( heap->popMin(branch) && (checkCount < maxCheck || !result.full() ))
464   Вызывает searchLevel(result, vec, branch.node, branch.mindist, checkCount, maxCheck, epsError, heap, checked, false)
468 Вызывает CV_Assert(result.full())
```

<a id="sym-712627"></a>

## cvflann::KDTreeIndex::searchLevel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kdtree_index.h, строка 477 · function

```
void cvflann::KDTreeIndex::searchLevel(ResultSet<DistanceType> & result_set,const ElementType * vec,NodePtr node,DistanceType mindist,int & checkCount,int maxCheck,float epsError,const cv::Ptr<Heap<BranchSt>> & heap,DynamicBitset & checked,bool explore_all_trees=false)
```

AST · строки 477–527

```
480 Если (result_set.worstDist()<mindist)
482   Завершает вызов без значения
486 Если ((node->child1 == NULL)&&(node->child2 == NULL))
491   Объявляет — int index = node->divfeat;
492   Если ( checked.test(index) || (!explore_all_trees && (checkCount>=maxCheck) && result_set.full()) )
494     Завершает вызов без значения
496   Вызывает checked.set(index)
497   Операция — checkCount++
499   Объявляет — DistanceType dist = distance_(dataset_[index], vec, veclen_);
500   Вызывает result_set.addPoint(dist,index)
502   Завершает вызов без значения
506 Объявляет — ElementType val = vec[node->divfeat];
507 Объявляет — DistanceType diff = val - node->divval;
508 Объявляет — NodePtr bestChild = (diff < 0) ? node->child1 : node->child2;
509 Объявляет — NodePtr otherChild = (diff < 0) ? node->child2 : node->child1;
519 Объявляет — DistanceType new_distsq = mindist + distance_.accum_dist(val, node->divval, node->divfeat);
521 Если ((new_distsq*epsError < result_set.worstDist())|| !result_set.full())
522   Вызывает heap->insert( BranchSt(otherChild, new_distsq) )
526 Вызывает searchLevel(result_set, vec, bestChild, mindist, checkCount, maxCheck, epsError, heap, checked)
```

<a id="sym-712628"></a>

## cvflann::KDTreeIndex::searchLevelExact

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kdtree_index.h, строка 532 · function

```
void cvflann::KDTreeIndex::searchLevelExact(ResultSet<DistanceType> & result_set,const ElementType * vec,const NodePtr node,DistanceType mindist,const float epsError)
```

AST · строки 532–564

```
535 Если ((node->child1 == NULL)&&(node->child2 == NULL))
536   Объявляет — int index = node->divfeat;
537   Объявляет — DistanceType dist = distance_(dataset_[index], vec, veclen_);
538   Вызывает result_set.addPoint(dist,index)
539   Завершает вызов без значения
543 Объявляет — ElementType val = vec[node->divfeat];
544 Объявляет — DistanceType diff = val - node->divval;
545 Объявляет — NodePtr bestChild = (diff < 0) ? node->child1 : node->child2;
546 Объявляет — NodePtr otherChild = (diff < 0) ? node->child2 : node->child1;
556 Объявляет — DistanceType new_distsq = mindist + distance_.accum_dist(val, node->divval, node->divfeat);
559 Вызывает searchLevelExact(result_set, vec, bestChild, mindist, epsError)
561 Если (new_distsq*epsError<=result_set.worstDist())
562   Вызывает searchLevelExact(result_set, vec, otherChild, new_distsq, epsError)
```

<a id="sym-712629"></a>

## cvflann::KDTreeSingleIndexParams::KDTreeSingleIndexParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kdtree_single_index.h, строка 53 · function

```
cvflann::KDTreeSingleIndexParams::KDTreeSingleIndexParams(int leaf_max_size=10,bool reorder=true,int dim=-1)
```

AST · строки 53–59

```
55 Записывает в (*this)["algorithm"] значение FLANN_INDEX_KDTREE_SINGLE
56 Записывает в (*this)["leaf_max_size"] значение leaf_max_size
57 Записывает в (*this)["reorder"] значение reorder
58 Записывает в (*this)["dim"] значение dim
```

<a id="sym-712630"></a>

## cvflann::KDTreeSingleIndex::KDTreeSingleIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kdtree_single_index.h, строка 84 · function

```
cvflann::KDTreeSingleIndex::KDTreeSingleIndex(const Matrix<ElementType> & inputData,const IndexParams & params=KDTreeSingleIndexParams (),Distance d=Distance ())
```

AST · строки 84–101

```
85 Инициализирует — : dataset_(inputData), index_params_(params), distance_(d)
88 Записывает в size_ значение dataset_.rows
89 Записывает в dim_ значение dataset_.cols
90 Записывает в root_node_ значение 0
91 Объявляет — int dim_param = get_param(params,"dim",-1);
92 Если (dim_param>0)
92   Записывает в dim_ значение dim_param
93 Записывает в leaf_max_size_ значение get_param(params,"leaf_max_size",10)
94 Записывает в reorder_ значение get_param(params,"reorder",true)
97 Вызывает vind_.resize(size_)
98 Цикл — for (size_t i = 0; i < size_; i++)
99   Записывает в vind_[i] значение (int)i
```

<a id="sym-712631"></a>

## cvflann::KDTreeSingleIndex::KDTreeSingleIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kdtree_single_index.h, строка 103 · prototype

```
cvflann::KDTreeSingleIndex::KDTreeSingleIndex(const KDTreeSingleIndex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-712632"></a>

## cvflann::KDTreeSingleIndex::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kdtree_single_index.h, строка 104 · prototype

```
KDTreeSingleIndex & cvflann::KDTreeSingleIndex::operator =(const KDTreeSingleIndex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-712633"></a>

## cvflann::KDTreeSingleIndex::~KDTreeSingleIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kdtree_single_index.h, строка 109 · function

```
cvflann::KDTreeSingleIndex::~KDTreeSingleIndex()
```

AST · строки 109–112

```
111 Если (reorder_)
111   Операция — delete[] data_.data
```

<a id="sym-712634"></a>

## cvflann::KDTreeSingleIndex::buildIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kdtree_single_index.h, строка 117 · function

```
void cvflann::KDTreeSingleIndex::buildIndex()
```

AST · строки 117–134

```
119 Вызывает computeBoundingBox(root_bbox_)
120 Записывает в root_node_ значение divideTree(0, (int)size_, root_bbox_ )
122 Если (reorder_)
123   Операция — delete[] data_.data
124   Записывает в data_ значение cvflann::Matrix<ElementType>(new ElementType[size_*dim_], size_, dim_)
125   Цикл — for (size_t i=0; i<size_; ++i)
126     Цикл — for (size_t j=0; j<dim_; ++j)
127       Записывает в data_[i][j] значение dataset_[vind_[i]][j]
131 Иначе
132   Записывает в data_ значение dataset_
```

<a id="sym-712635"></a>

## cvflann::KDTreeSingleIndex::getType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kdtree_single_index.h, строка 136 · function

```
flann_algorithm_t cvflann::KDTreeSingleIndex::getType() const
```

AST · строки 136–139

```
138 Возвращает FLANN_INDEX_KDTREE_SINGLE
```

<a id="sym-712636"></a>

## cvflann::KDTreeSingleIndex::saveIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kdtree_single_index.h, строка 142 · function

```
void cvflann::KDTreeSingleIndex::saveIndex(FILE * stream)
```

AST · строки 142–154

```
144 Вызывает save_value(stream, size_)
145 Вызывает save_value(stream, dim_)
146 Вызывает save_value(stream, root_bbox_)
147 Вызывает save_value(stream, reorder_)
148 Вызывает save_value(stream, leaf_max_size_)
149 Вызывает save_value(stream, vind_)
150 Если (reorder_)
151   Вызывает save_value(stream, data_)
153 Вызывает save_tree(stream, root_node_)
```

<a id="sym-712637"></a>

## cvflann::KDTreeSingleIndex::loadIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kdtree_single_index.h, строка 157 · function

```
void cvflann::KDTreeSingleIndex::loadIndex(FILE * stream)
```

AST · строки 157–177

```
159 Вызывает load_value(stream, size_)
160 Вызывает load_value(stream, dim_)
161 Вызывает load_value(stream, root_bbox_)
162 Вызывает load_value(stream, reorder_)
163 Вызывает load_value(stream, leaf_max_size_)
164 Вызывает load_value(stream, vind_)
165 Если (reorder_)
166   Вызывает load_value(stream, data_)
168 Иначе
169   Записывает в data_ значение dataset_
171 Вызывает load_tree(stream, root_node_)
174 Записывает в index_params_["algorithm"] значение getType()
175 Записывает в index_params_["leaf_max_size"] значение leaf_max_size_
176 Записывает в index_params_["reorder"] значение reorder_
```

<a id="sym-712638"></a>

## cvflann::KDTreeSingleIndex::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kdtree_single_index.h, строка 182 · function

```
size_t cvflann::KDTreeSingleIndex::size() const
```

AST · строки 182–185

```
184 Возвращает size_
```

<a id="sym-712639"></a>

## cvflann::KDTreeSingleIndex::veclen

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kdtree_single_index.h, строка 190 · function

```
size_t cvflann::KDTreeSingleIndex::veclen() const
```

AST · строки 190–193

```
192 Возвращает dim_
```

<a id="sym-712640"></a>

## cvflann::KDTreeSingleIndex::usedMemory

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kdtree_single_index.h, строка 199 · function

```
int cvflann::KDTreeSingleIndex::usedMemory() const
```

AST · строки 199–202

```
201 Возвращает (int)(pool_.usedMemory+pool_.wastedMemory+dataset_.rows*sizeof(int))
```

<a id="sym-712641"></a>

## cvflann::KDTreeSingleIndex::knnSearch

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kdtree_single_index.h, строка 213 · function

```
void cvflann::KDTreeSingleIndex::knnSearch(const Matrix<ElementType> & queries,Matrix<int> & indices,Matrix<DistanceType> & dists,int knn,const SearchParams & params)
```

AST · строки 213–226

```
215 Вызывает CV_Assert(queries.cols == veclen())
216 Вызывает CV_Assert(indices.rows >= queries.rows)
217 Вызывает CV_Assert(dists.rows >= queries.rows)
218 Вызывает CV_Assert(int(indices.cols) >= knn)
219 Вызывает CV_Assert(int(dists.cols) >= knn)
221 Объявляет — KNNSimpleResultSet<DistanceType> resultSet(knn);
222 Цикл — for (size_t i = 0; i < queries.rows; i++)
223   Вызывает resultSet.init(indices[i], dists[i])
224   Вызывает findNeighbors(resultSet, queries[i], params)
```

<a id="sym-712642"></a>

## cvflann::KDTreeSingleIndex::getParameters

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kdtree_single_index.h, строка 228 · function

```
IndexParams cvflann::KDTreeSingleIndex::getParameters() const
```

AST · строки 228–231

```
230 Возвращает index_params_
```

<a id="sym-712643"></a>

## cvflann::KDTreeSingleIndex::findNeighbors

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kdtree_single_index.h, строка 242 · function

```
void cvflann::KDTreeSingleIndex::findNeighbors(ResultSet<DistanceType> & result,const ElementType * vec,const SearchParams & searchParams)
```

AST · строки 242–249

```
244 Объявляет — float epsError = 1+get_param(searchParams,"eps",0.0f);
246 Объявляет — std::vector<DistanceType> dists(dim_,0);
247 Объявляет — DistanceType distsq = computeInitialDistances(vec, dists);
248 Вызывает searchLevel(result, vec, root_node_, distsq, dists, epsError)
```

<a id="sym-712644"></a>

## cvflann::KDTreeSingleIndex::save_tree

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kdtree_single_index.h, строка 290 · function

```
void cvflann::KDTreeSingleIndex::save_tree(FILE * stream,NodePtr tree)
```

AST · строки 290–299

```
292 Вызывает save_value(stream, *tree)
293 Если (tree->child1!=NULL)
294   Вызывает save_tree(stream, tree->child1)
296 Если (tree->child2!=NULL)
297   Вызывает save_tree(stream, tree->child2)
```

<a id="sym-712645"></a>

## cvflann::KDTreeSingleIndex::load_tree

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kdtree_single_index.h, строка 302 · function

```
void cvflann::KDTreeSingleIndex::load_tree(FILE * stream,NodePtr & tree)
```

AST · строки 302–312

```
304 Записывает в tree значение pool_.allocate<Node>()
305 Вызывает load_value(stream, *tree)
306 Если (tree->child1!=NULL)
307   Вызывает load_tree(stream, tree->child1)
309 Если (tree->child2!=NULL)
310   Вызывает load_tree(stream, tree->child2)
```

<a id="sym-712646"></a>

## cvflann::KDTreeSingleIndex::computeBoundingBox

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kdtree_single_index.h, строка 315 · function

```
void cvflann::KDTreeSingleIndex::computeBoundingBox(BoundingBox & bbox)
```

AST · строки 315–328

```
317 Вызывает bbox.resize(dim_)
318 Цикл — for (size_t i=0; i<dim_; ++i)
319   Записывает в bbox[i].low значение (DistanceType)dataset_[0][i]
320   Записывает в bbox[i].high значение (DistanceType)dataset_[0][i]
322 Цикл — for (size_t k=1; k<dataset_.rows; ++k)
323   Цикл — for (size_t i=0; i<dim_; ++i)
324     Если (dataset_[k][i]<bbox[i].low)
324       Записывает в bbox[i].low значение (DistanceType)dataset_[k][i]
325     Если (dataset_[k][i]>bbox[i].high)
325       Записывает в bbox[i].high значение (DistanceType)dataset_[k][i]
```

<a id="sym-712647"></a>

## cvflann::KDTreeSingleIndex::divideTree

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kdtree_single_index.h, строка 340 · function

```
NodePtr cvflann::KDTreeSingleIndex::divideTree(int left,int right,BoundingBox & bbox)
```

AST · строки 340–388

```
342 Объявляет — NodePtr node = pool_.allocate<Node>();
345 Если ( (right-left) <= leaf_max_size_)
346   Записывает в node->child1 значение node->child2 = NULL
347   Записывает в node->left значение left
348   Записывает в node->right значение right
351   Цикл — for (size_t i=0; i<dim_; ++i)
352     Записывает в bbox[i].low значение (DistanceType)dataset_[vind_[left]][i]
353     Записывает в bbox[i].high значение (DistanceType)dataset_[vind_[left]][i]
355   Цикл — for (int k=left+1; k<right; ++k)
356     Цикл — for (size_t i=0; i<dim_; ++i)
357       Если (bbox[i].low>dataset_[vind_[k]][i])
357         Записывает в bbox[i].low значение (DistanceType)dataset_[vind_[k]][i]
358       Если (bbox[i].high<dataset_[vind_[k]][i])
358         Записывает в bbox[i].high значение (DistanceType)dataset_[vind_[k]][i]
362 Иначе
363   Объявляет — int idx;
364   Объявляет — int cutfeat;
365   Объявляет — DistanceType cutval;
366   Вызывает middleSplit_(&vind_[0]+left, right-left, idx, cutfeat, cutval, bbox)
368   Записывает в node->divfeat значение cutfeat
370   Объявляет — BoundingBox left_bbox(bbox);
371   Записывает в left_bbox[cutfeat].high значение cutval
372   Записывает в node->child1 значение divideTree(left, left+idx, left_bbox)
374   Объявляет — BoundingBox right_bbox(bbox);
375   Записывает в right_bbox[cutfeat].low значение cutval
376   Записывает в node->child2 значение divideTree(left+idx, right, right_bbox)
378   Записывает в node->divlow значение left_bbox[cutfeat].high
379   Записывает в node->divhigh значение right_bbox[cutfeat].low
381   Цикл — for (size_t i=0; i<dim_; ++i)
382     Записывает в bbox[i].low значение std::min(left_bbox[i].low, right_bbox[i].low)
383     Записывает в bbox[i].high значение std::max(left_bbox[i].high, right_bbox[i].high)
387 Возвращает node
```

<a id="sym-712648"></a>

## cvflann::KDTreeSingleIndex::computeMinMax

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kdtree_single_index.h, строка 390 · function

```
void cvflann::KDTreeSingleIndex::computeMinMax(int * ind,int count,int dim,ElementType & min_elem,ElementType & max_elem)
```

AST · строки 390–399

```
392 Записывает в min_elem значение dataset_[ind[0]][dim]
393 Записывает в max_elem значение dataset_[ind[0]][dim]
394 Цикл — for (int i=1; i<count; ++i)
395   Объявляет — ElementType val = dataset_[ind[i]][dim];
396   Если (val<min_elem)
396     Записывает в min_elem значение val
397   Если (val>max_elem)
397     Записывает в max_elem значение val
```

<a id="sym-712649"></a>

## cvflann::KDTreeSingleIndex::middleSplit

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kdtree_single_index.h, строка 401 · function

```
void cvflann::KDTreeSingleIndex::middleSplit(int * ind,int count,int & index,int & cutfeat,DistanceType & cutval,const BoundingBox & bbox)
```

AST · строки 401–443

```
404 Объявляет — ElementType max_span = bbox[0].high-bbox[0].low;
405 Записывает в cutfeat значение 0
406 Записывает в cutval значение (bbox[0].high+bbox[0].low)/2
407 Цикл — for (size_t i=1; i<dim_; ++i)
408   Объявляет — ElementType span = bbox[i].high-bbox[i].low;
409   Если (span>max_span)
410     Записывает в max_span значение span
411     Записывает в cutfeat значение i
412     Записывает в cutval значение (bbox[i].high+bbox[i].low)/2
417 Объявляет — ElementType min_elem, max_elem;
418 Вызывает computeMinMax(ind, count, cutfeat, min_elem, max_elem)
419 Записывает в cutval значение (min_elem+max_elem)/2
420 Записывает в max_span значение max_elem - min_elem
423 Объявляет — size_t k = cutfeat;
424 Цикл — for (size_t i=0; i<dim_; ++i)
425   Если (i==k)
425     Переходит к следующей итерации — continue;
426   Объявляет — ElementType span = bbox[i].high-bbox[i].low;
427   Если (span>max_span)
428     Вызывает computeMinMax(ind, count, i, min_elem, max_elem)
429     Записывает в span значение max_elem - min_elem
430     Если (span>max_span)
431       Записывает в max_span значение span
432       Записывает в cutfeat значение i
433       Записывает в cutval значение (min_elem+max_elem)/2
437 Объявляет — int lim1, lim2;
438 Вызывает planeSplit(ind, count, cutfeat, cutval, lim1, lim2)
440 Если (lim1>count/2)
440   Записывает в index значение lim1
441 Иначе
441   Если (lim2<count/2)
441     Записывает в index значение lim2
442   Иначе
442     Записывает в index значение count/2
```

<a id="sym-712650"></a>

## cvflann::KDTreeSingleIndex::middleSplit_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kdtree_single_index.h, строка 446 · function

```
void cvflann::KDTreeSingleIndex::middleSplit_(int * ind,int count,int & index,int & cutfeat,DistanceType & cutval,const BoundingBox & bbox)
```

AST · строки 446–485

```
448 Объявляет — const float EPS=0.00001f;
449 Объявляет — DistanceType max_span = bbox[0].high-bbox[0].low;
450 Цикл — for (size_t i=1; i<dim_; ++i)
451   Объявляет — DistanceType span = bbox[i].high-bbox[i].low;
452   Если (span>max_span)
453     Записывает в max_span значение span
456 Объявляет — DistanceType max_spread = -1;
457 Записывает в cutfeat значение 0
458 Цикл — for (size_t i=0; i<dim_; ++i)
459   Объявляет — DistanceType span = bbox[i].high-bbox[i].low;
460   Если (span>(DistanceType)((1-EPS)*max_span))
461     Объявляет — ElementType min_elem, max_elem;
462     Вызывает computeMinMax(ind, count, (int)i, min_elem, max_elem)
463     Объявляет — DistanceType spread = (DistanceType)(max_elem-min_elem);
464     Если (spread>max_spread)
465       Записывает в cutfeat значение (int)i
466       Записывает в max_spread значение spread
471 Объявляет — DistanceType split_val = (bbox[cutfeat].low+bbox[cutfeat].high)/2;
472 Объявляет — ElementType min_elem, max_elem;
473 Вызывает computeMinMax(ind, count, cutfeat, min_elem, max_elem)
475 Если (split_val<min_elem)
475   Записывает в cutval значение (DistanceType)min_elem
476 Иначе
476   Если (split_val>max_elem)
476     Записывает в cutval значение (DistanceType)max_elem
477   Иначе
477     Записывает в cutval значение split_val
479 Объявляет — int lim1, lim2;
480 Вызывает planeSplit(ind, count, cutfeat, cutval, lim1, lim2)
482 Если (lim1>count/2)
482   Записывает в index значение lim1
483 Иначе
483   Если (lim2<count/2)
483     Записывает в index значение lim2
484   Иначе
484     Записывает в index значение count/2
```

<a id="sym-712651"></a>

## cvflann::KDTreeSingleIndex::planeSplit

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kdtree_single_index.h, строка 497 · function

```
void cvflann::KDTreeSingleIndex::planeSplit(int * ind,int count,int cutfeat,DistanceType cutval,int & lim1,int & lim2)
```

AST · строки 497–520

```
500 Объявляет — int left = 0;
501 Объявляет — int right = count-1;
502 Цикл — for (;; )
503   Цикл с условием — while (left<=right && dataset_[ind[left]][cutfeat]<cutval)
503     Операция — ++left
504   Цикл с условием — while (left<=right && dataset_[ind[right]][cutfeat]>=cutval)
504     Операция — --right
505   Если (left>right)
505     Выходит из ближайшего цикла или switch — break;
506   Вызывает std::swap(ind[left], ind[right])
506   Операция — ++left
506   Операция — --right
511 Записывает в lim1 значение left
512 Записывает в right значение count-1
513 Цикл — for (;; )
514   Цикл с условием — while (left<=right && dataset_[ind[left]][cutfeat]<=cutval)
514     Операция — ++left
515   Цикл с условием — while (left<=right && dataset_[ind[right]][cutfeat]>cutval)
515     Операция — --right
516   Если (left>right)
516     Выходит из ближайшего цикла или switch — break;
517   Вызывает std::swap(ind[left], ind[right])
517   Операция — ++left
517   Операция — --right
519 Записывает в lim2 значение left
```

<a id="sym-712652"></a>

## cvflann::KDTreeSingleIndex::computeInitialDistances

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kdtree_single_index.h, строка 522 · function

```
DistanceType cvflann::KDTreeSingleIndex::computeInitialDistances(const ElementType * vec,std::vector<DistanceType> & dists)
```

AST · строки 522–538

```
524 Объявляет — DistanceType distsq = 0.0;
526 Цикл — for (size_t i = 0; i < dim_; ++i)
527   Если (vec[i] < root_bbox_[i].low)
528     Записывает в dists[i] значение distance_.accum_dist(vec[i], root_bbox_[i].low, (int)i)
529     Обновляет distsq операцией += с dists[i]
531   Если (vec[i] > root_bbox_[i].high)
532     Записывает в dists[i] значение distance_.accum_dist(vec[i], root_bbox_[i].high, (int)i)
533     Обновляет distsq операцией += с dists[i]
537 Возвращает distsq
```

<a id="sym-712653"></a>

## cvflann::KDTreeSingleIndex::searchLevel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kdtree_single_index.h, строка 543 · function

```
void cvflann::KDTreeSingleIndex::searchLevel(ResultSet<DistanceType> & result_set,const ElementType * vec,const NodePtr node,DistanceType mindistsq,std::vector<DistanceType> & dists,const float epsError)
```

AST · строки 543–597

```
547 Если ((node->child1 == NULL)&&(node->child2 == NULL))
548   Объявляет — DistanceType worst_dist = result_set.worstDist();
549   Если (reorder_)
550     Цикл — for (int i=node->left; i<node->right; ++i)
551       Объявляет — DistanceType dist = distance_(vec, data_[i], dim_, worst_dist);
552       Если (dist<worst_dist)
553         Вызывает result_set.addPoint(dist,vind_[i])
556   Иначе
557     Цикл — for (int i=node->left; i<node->right; ++i)
558       Объявляет — DistanceType dist = distance_(vec, data_[vind_[i]], dim_, worst_dist);
559       Если (dist<worst_dist)
560         Вызывает result_set.addPoint(dist,vind_[i])
564   Завершает вызов без значения
568 Объявляет — int idx = node->divfeat;
569 Объявляет — ElementType val = vec[idx];
570 Объявляет — DistanceType diff1 = val - node->divlow;
571 Объявляет — DistanceType diff2 = val - node->divhigh;
573 Объявляет — NodePtr bestChild;
574 Объявляет — NodePtr otherChild;
575 Объявляет — DistanceType cut_dist;
576 Если ((diff1+diff2)<0)
577   Записывает в bestChild значение node->child1
578   Записывает в otherChild значение node->child2
579   Записывает в cut_dist значение distance_.accum_dist(val, node->divhigh, idx)
581 Иначе
582   Записывает в bestChild значение node->child2
583   Записывает в otherChild значение node->child1
584   Записывает в cut_dist значение distance_.accum_dist( val, node->divlow, idx)
588 Вызывает searchLevel(result_set, vec, bestChild, mindistsq, dists, epsError)
590 Объявляет — DistanceType dst = dists[idx];
591 Записывает в mindistsq значение mindistsq + cut_dist - dst
592 Записывает в dists[idx] значение cut_dist
593 Если (mindistsq*epsError<=result_set.worstDist())
594   Вызывает searchLevel(result_set, vec, otherChild, mindistsq, dists, epsError)
596 Записывает в dists[idx] значение dst
```

<a id="sym-712654"></a>

## cvflann::KMeansIndexParams::KMeansIndexParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kmeans_index.h, строка 63 · function

```
cvflann::KMeansIndexParams::KMeansIndexParams(int branching=32,int iterations=11,flann_centers_init_t centers_init=FLANN_CENTERS_RANDOM,float cb_index=0.2,int trees=1)
```

AST · строки 63–78

```
67 Записывает в (*this)["algorithm"] значение FLANN_INDEX_KMEANS
69 Записывает в (*this)["branching"] значение branching
71 Записывает в (*this)["iterations"] значение iterations
73 Записывает в (*this)["centers_init"] значение centers_init
75 Записывает в (*this)["cb_index"] значение cb_index
77 Записывает в (*this)["trees"] значение trees
```

<a id="sym-712655"></a>

## cvflann::KMeansIndex::chooseCentersRandom

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kmeans_index.h, строка 120 · function

```
void cvflann::KMeansIndex::chooseCentersRandom(int k,int * indices,int indices_length,int * centers,int & centers_length)
```

AST · строки 120–148

```
122 Объявляет — UniqueRandom r(indices_length);
124 Объявляет — int index;
125 Цикл — for (index=0; index<k; ++index)
126   Объявляет — bool duplicate = true;
127   Объявляет — int rnd;
128   Цикл с условием — while (duplicate)
129     Записывает в duplicate значение false
130     Записывает в rnd значение r.next()
131     Если (rnd<0)
132       Записывает в centers_length значение index
133       Завершает вызов без значения
136     Записывает в centers[index] значение indices[rnd]
138     Цикл — for (int j=0; j<index; ++j)
139       Объявляет — DistanceType sq = distance_(dataset_[centers[index]], dataset_[centers[j]], dataset_.cols);
140       Если (sq<1e-16)
141         Записывает в duplicate значение true
147 Записывает в centers_length значение index
```

<a id="sym-712656"></a>

## cvflann::KMeansIndex::chooseCentersGonzales

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kmeans_index.h, строка 161 · function

```
void cvflann::KMeansIndex::chooseCentersGonzales(int k,int * indices,int indices_length,int * centers,int & centers_length)
```

AST · строки 161–196

```
163 Объявляет — int n = indices_length;
165 Объявляет — int rnd = rand_int(n);
166 Вызывает CV_DbgAssert(rnd >=0 && rnd < n)
168 Записывает в centers[0] значение indices[rnd]
170 Объявляет — int index;
171 Цикл — for (index=1; index<k; ++index)
173   Объявляет — int best_index = -1;
174   Объявляет — DistanceType best_val = 0;
175   Цикл — for (int j=0; j<n; ++j)
176     Объявляет — DistanceType dist = distance_(dataset_[centers[0]],dataset_[indices[j]],dataset_.cols);
177     Цикл — for (int i=1; i<index; ++i)
178       Объявляет — DistanceType tmp_dist = distance_(dataset_[centers[i]],dataset_[indices[j]],dataset_.cols);
179       Если (tmp_dist<dist)
180         Записывает в dist значение tmp_dist
183     Если (dist>best_val)
184       Записывает в best_val значение dist
185       Записывает в best_index значение j
188   Если (best_index!=-1)
189     Записывает в centers[index] значение indices[best_index]
191   Иначе
192     Выходит из ближайшего цикла или switch — break;
195 Записывает в centers_length значение index
```

<a id="sym-712657"></a>

## cvflann::KMeansIndex::chooseCentersKMeanspp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kmeans_index.h, строка 212 · function

```
void cvflann::KMeansIndex::chooseCentersKMeanspp(int k,int * indices,int indices_length,int * centers,int & centers_length)
```

AST · строки 212–276

```
214 Объявляет — int n = indices_length;
216 Объявляет — double currentPot = 0;
217 Объявляет — DistanceType* closestDistSq = new DistanceType[n];
220 Объявляет — int index = rand_int(n);
221 Вызывает CV_DbgAssert(index >=0 && index < n)
222 Записывает в centers[0] значение indices[index]
224 Цикл — for (int i = 0; i < n; i++)
225   Записывает в closestDistSq[i] значение distance_(dataset_[indices[i]], dataset_[indices[index]], dataset_.cols)
226   Записывает в closestDistSq[i] значение ensureSquareDistance<Distance>( closestDistSq[i] )
227   Обновляет currentPot операцией += с closestDistSq[i]
231 Объявляет — const int numLocalTries = 1;
234 Объявляет — int centerCount;
235 Цикл — for (centerCount = 1; centerCount < k; centerCount++)
238   Объявляет — double bestNewPot = -1;
239   Объявляет — int bestNewIndex = -1;
240   Цикл — for (int localTrial = 0; localTrial < numLocalTries; localTrial++)
244     Объявляет — double randVal = rand_double(currentPot);
245     Цикл — for (index = 0; index < n-1; index++)
246       Если (randVal <= closestDistSq[index])
246         Выходит из ближайшего цикла или switch — break;
247       Иначе
247         Обновляет randVal операцией -= с closestDistSq[index]
251     Объявляет — double newPot = 0;
252     Цикл — for (int i = 0; i < n; i++)
253       Объявляет — DistanceType dist = distance_(dataset_[indices[i]], dataset_[indices[index]], dataset_.cols);
254       Обновляет newPot операцией += с std::min( ensureSquareDistance<Distance>(dist), closestDistSq[i] )
258     Если ((bestNewPot < 0)||(newPot < bestNewPot))
259       Записывает в bestNewPot значение newPot
260       Записывает в bestNewIndex значение index
265   Записывает в centers[centerCount] значение indices[bestNewIndex]
266   Записывает в currentPot значение bestNewPot
267   Цикл — for (int i = 0; i < n; i++)
268     Объявляет — DistanceType dist = distance_(dataset_[indices[i]], dataset_[indices[bestNewIndex]], dataset_.cols);
269     Записывает в closestDistSq[i] значение std::min( ensureSquareDistance<Distance>(dist), closestDistSq[i] )
273 Записывает в centers_length значение centerCount
275 Операция — delete[] closestDistSq
```

<a id="sym-712658"></a>

## cvflann::KMeansIndex::getType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kmeans_index.h, строка 282 · function

```
flann_algorithm_t cvflann::KMeansIndex::getType() const
```

AST · строки 282–285

```
284 Возвращает FLANN_INDEX_KMEANS
```

<a id="sym-712659"></a>

## cvflann::KMeansIndex::KMeansDistanceComputer::KMeansDistanceComputer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kmeans_index.h, строка 291 · function

```
cvflann::KMeansIndex::KMeansDistanceComputer::KMeansDistanceComputer(Distance _distance,const Matrix<ElementType> & _dataset,const int _branching,const int * _indices,const CentersContainerType & _dcenters,const size_t _veclen,std::vector<int> & _new_centroids,std::vector<DistanceType> & _sq_dists)
```

AST · строки 291–304

```
295 Инициализирует — : distance(_distance) , dataset(_dataset) , branching(_branching) , indices(_indices) , dcenters(_dcenters) , veclen(_veclen) , new_centroids(_new_centroids) , sq_dists(_sq_dists)
303 Пустое тело функции.
```

<a id="sym-712660"></a>

## cvflann::KMeansIndex::KMeansDistanceComputer::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kmeans_index.h, строка 306 · function

```
void cvflann::KMeansIndex::KMeansDistanceComputer::operator ()(const cv::Range & range) const
```

AST · строки 306–325

```
308 Объявляет — const int begin = range.start;
309 Объявляет — const int end = range.end;
311 Цикл — for( int i = begin; i<end; ++i)
313   Объявляет — DistanceType sq_dist(distance(dataset[indices[i]], dcenters[0], veclen));
314   Объявляет — int new_centroid(0);
315   Цикл — for (int j=1; j<branching; ++j)
316     Объявляет — DistanceType new_sq_dist = distance(dataset[indices[i]], dcenters[j], veclen);
317     Если (sq_dist>new_sq_dist)
318       Записывает в new_centroid значение j
319       Записывает в sq_dist значение new_sq_dist
322   Записывает в sq_dists[i] значение sq_dist
323   Записывает в new_centroids[i] значение new_centroid
```

<a id="sym-712661"></a>

## cvflann::KMeansIndex::KMeansDistanceComputer::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kmeans_index.h, строка 336 · function

```
KMeansDistanceComputer & cvflann::KMeansIndex::KMeansDistanceComputer::operator =(const KMeansDistanceComputer &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 336–336

```
336 Возвращает *this
```

<a id="sym-712662"></a>

## cvflann::KMeansIndex::KMeansIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kmeans_index.h, строка 346 · function

```
cvflann::KMeansIndex::KMeansIndex(const Matrix<ElementType> & inputData,const IndexParams & params=KMeansIndexParams (),Distance d=Distance ())
```

AST с фрагментами · строки 346–384

```
348 Инициализирует — : dataset_(inputData), index_params_(params), root_(NULL), indices_(NULL), distance_(d)
350 Записывает в memoryCounter_ значение 0
352 Записывает в size_ значение dataset_.rows
353 Записывает в veclen_ значение dataset_.cols
355 Записывает в branching_ значение get_param(params,"branching",32)
356 Записывает в trees_ значение get_param(params,"trees",1)
357 Записывает в iterations_ значение get_param(params,"iterations",11)
358 Если (iterations_<0)
359   Записывает в iterations_ значение (std::numeric_limits<int>::max)()
361 Записывает в centers_init_ значение get_param(params,"centers_init",FLANN_CENTERS_RANDOM)
363 Если (centers_init_==FLANN_CENTERS_RANDOM)
364   Записывает в chooseCenters значение &KMeansIndex::chooseCentersRandom
366 Иначе
366   Если (centers_init_==FLANN_CENTERS_GONZALES)
367     Записывает в chooseCenters значение &KMeansIndex::chooseCentersGonzales
369   Иначе
369     Если (centers_init_==FLANN_CENTERS_KMEANSPP)
370       Записывает в chooseCenters значение &KMeansIndex::chooseCentersKMeanspp
372     Иначе
373       Вызывает FLANN_THROW(cv::Error::StsBadArg, "Unknown algorithm for choosing initial centers.")
375 Записывает в cb_index_ значение 0.4f
377 Записывает в root_ значение new KMeansNodePtr[trees_]
378 Записывает в indices_ значение new int
380 Цикл — for (int i=0; i<trees_; ++i)
381   Записывает в root_[i] значение NULL
382   Записывает в indices_[i] значение NULL
```

<a id="sym-712663"></a>

## cvflann::KMeansIndex::KMeansIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kmeans_index.h, строка 387 · prototype

```
cvflann::KMeansIndex::KMeansIndex(const KMeansIndex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-712664"></a>

## cvflann::KMeansIndex::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kmeans_index.h, строка 388 · prototype

```
KMeansIndex & cvflann::KMeansIndex::operator =(const KMeansIndex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-712665"></a>

## cvflann::KMeansIndex::~KMeansIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kmeans_index.h, строка 396 · function

```
cvflann::KMeansIndex::~KMeansIndex()
```

AST · строки 396–406

```
398 Если (root_ != NULL)
399   Вызывает free_centers()
400   Операция — delete[] root_
402 Если (indices_!=NULL)
403   Вызывает free_indices()
404   Операция — delete[] indices_
```

<a id="sym-712666"></a>

## cvflann::KMeansIndex::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kmeans_index.h, строка 411 · function

```
size_t cvflann::KMeansIndex::size() const
```

AST · строки 411–414

```
413 Возвращает size_
```

<a id="sym-712667"></a>

## cvflann::KMeansIndex::veclen

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kmeans_index.h, строка 419 · function

```
size_t cvflann::KMeansIndex::veclen() const
```

AST · строки 419–422

```
421 Возвращает veclen_
```

<a id="sym-712668"></a>

## cvflann::KMeansIndex::set_cb_index

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kmeans_index.h, строка 425 · function

```
void cvflann::KMeansIndex::set_cb_index(float index)
```

Выполняет присваивание cb_index_ из index. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 425–428

```
427 Записывает в cb_index_ значение index
```

<a id="sym-712669"></a>

## cvflann::KMeansIndex::usedMemory

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kmeans_index.h, строка 434 · function

```
int cvflann::KMeansIndex::usedMemory() const
```

AST · строки 434–437

```
436 Возвращает pool_.usedMemory+pool_.wastedMemory+memoryCounter_
```

<a id="sym-712670"></a>

## cvflann::KMeansIndex::buildIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kmeans_index.h, строка 442 · function

```
void cvflann::KMeansIndex::buildIndex()
```

AST · строки 442–463

```
444 Если (branching_<2)
445   Вызывает FLANN_THROW(cv::Error::StsError, "Branching factor must be at least 2")
448 Вызывает free_indices()
450 Цикл — for (int i=0; i<trees_; ++i)
451   Записывает в indices_[i] значение new int[size_]
452   Цикл — for (size_t j=0; j<size_; ++j)
453     Записывает в indices_[i][j] значение int(j)
455   Записывает в root_[i] значение pool_.allocate<KMeansNode>()
456   Вызывает std::memset(root_[i], 0, sizeof(KMeansNode))
458   Объявляет — Distance* dummy = NULL;
459   Вызывает computeNodeStatistics(root_[i], indices_[i], (unsigned int)size_, dummy)
461   Вызывает computeClustering(root_[i], indices_[i], (int)size_, branching_,0)
```

<a id="sym-712671"></a>

## cvflann::KMeansIndex::saveIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kmeans_index.h, строка 466 · function

```
void cvflann::KMeansIndex::saveIndex(FILE * stream)
```

AST · строки 466–477

```
468 Вызывает save_value(stream, branching_)
469 Вызывает save_value(stream, iterations_)
470 Вызывает save_value(stream, memoryCounter_)
471 Вызывает save_value(stream, cb_index_)
472 Вызывает save_value(stream, trees_)
473 Цикл — for (int i=0; i<trees_; ++i)
474   Вызывает save_value(stream, *indices_[i], (int)size_)
475   Вызывает save_tree(stream, root_[i], i)
```

<a id="sym-712672"></a>

## cvflann::KMeansIndex::loadIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kmeans_index.h, строка 480 · function

```
void cvflann::KMeansIndex::loadIndex(FILE * stream)
```

AST с фрагментами · строки 480–509

```
482 Если (indices_!=NULL)
483   Вызывает free_indices()
484   Операция — delete[] indices_
486 Если (root_!=NULL)
487   Вызывает free_centers()
490 Вызывает load_value(stream, branching_)
491 Вызывает load_value(stream, iterations_)
492 Вызывает load_value(stream, memoryCounter_)
493 Вызывает load_value(stream, cb_index_)
494 Вызывает load_value(stream, trees_)
496 Записывает в indices_ значение new int
497 Цикл — for (int i=0; i<trees_; ++i)
498   Записывает в indices_[i] значение new int[size_]
499   Вызывает load_value(stream, *indices_[i], size_)
500   Вызывает load_tree(stream, root_[i], i)
503 Записывает в index_params_["algorithm"] значение getType()
504 Записывает в index_params_["branching"] значение branching_
505 Записывает в index_params_["trees"] значение trees_
506 Записывает в index_params_["iterations"] значение iterations_
507 Записывает в index_params_["centers_init"] значение centers_init_
508 Записывает в index_params_["cb_index"] значение cb_index_
```

<a id="sym-712673"></a>

## cvflann::KMeansIndex::findNeighbors

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kmeans_index.h, строка 521 · function

```
void cvflann::KMeansIndex::findNeighbors(ResultSet<DistanceType> & result,const ElementType * vec,const SearchParams & searchParams)
```

AST · строки 521–547

```
524 Объявляет — const int maxChecks = get_param(searchParams,"checks",32);
526 Если (maxChecks==FLANN_CHECKS_UNLIMITED)
527   Вызывает findExactNN(root_[0], result, vec)
529 Иначе
531   Объявляет — const cv::Ptr<Heap<BranchSt>>& heap = Heap<BranchSt>::getPooledInstance(cv::utils::getThreadID(), (int)size_);
533   Объявляет — int checks = 0;
534   Цикл — for (int i=0; i<trees_; ++i)
535     Вызывает findNN(root_[i], result, vec, checks, maxChecks, heap)
536     Если ((checks >= maxChecks) && result.full())
537       Выходит из ближайшего цикла или switch — break;
540   Объявляет — BranchSt branch;
541   Цикл с условием — while (heap->popMin(branch) && (checks<maxChecks || !result.full()))
542     Объявляет — KMeansNodePtr node = branch.node;
543     Вызывает findNN(node, result, vec, checks, maxChecks, heap)
545   Вызывает CV_Assert(result.full())
```

<a id="sym-712674"></a>

## cvflann::KMeansIndex::getClusterCenters

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kmeans_index.h, строка 556 · function

```
int cvflann::KMeansIndex::getClusterCenters(Matrix<CentersType> & centers)
```

AST · строки 556–579

```
558 Объявляет — int numClusters = centers.rows;
559 Если (numClusters<1)
560   Вызывает FLANN_THROW(cv::Error::StsBadArg, "Number of clusters must be at least 1")
563 Объявляет — DistanceType variance;
564 Объявляет — KMeansNodePtr* clusters = new KMeansNodePtr[numClusters];
566 Объявляет — int clusterCount = getMinVarianceClusters(root_[0], clusters, numClusters, variance);
568 Вызывает Logger::info("Clusters requested: %d, returning %d\n",numClusters, clusterCount)
570 Цикл — for (int i=0; i<clusterCount; ++i)
571   Объявляет — CentersType* center = clusters[i]->pivot;
572   Цикл — for (size_t j=0; j<veclen_; ++j)
573     Записывает в centers[i][j] значение center[j]
576 Операция — delete[] clusters
578 Возвращает clusterCount
```

<a id="sym-712675"></a>

## cvflann::KMeansIndex::getParameters

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kmeans_index.h, строка 581 · function

```
IndexParams cvflann::KMeansIndex::getParameters() const
```

AST · строки 581–584

```
583 Возвращает index_params_
```

<a id="sym-712676"></a>

## cvflann::KMeansIndex::save_tree

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kmeans_index.h, строка 636 · function

```
void cvflann::KMeansIndex::save_tree(FILE * stream,KMeansNodePtr node,int num)
```

AST · строки 636–649

```
638 Вызывает save_value(stream, *node)
639 Вызывает save_value(stream, *(node->pivot), (int)veclen_)
640 Если (node->childs==NULL)
641   Объявляет — int indices_offset = (int)(node->indices - indices_[num]);
642   Вызывает save_value(stream, indices_offset)
644 Иначе
645   Цикл — for(int i=0; i<branching_; ++i)
646     Вызывает save_tree(stream, node->childs[i], num)
```

<a id="sym-712677"></a>

## cvflann::KMeansIndex::load_tree

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kmeans_index.h, строка 652 · function

```
void cvflann::KMeansIndex::load_tree(FILE * stream,KMeansNodePtr & node,int num)
```

AST · строки 652–669

```
654 Записывает в node значение pool_.allocate<KMeansNode>()
655 Вызывает load_value(stream, *node)
656 Записывает в node->pivot значение new CentersType[veclen_]
657 Вызывает load_value(stream, *(node->pivot), (int)veclen_)
658 Если (node->childs==NULL)
659   Объявляет — int indices_offset;
660   Вызывает load_value(stream, indices_offset)
661   Записывает в node->indices значение indices_[num] + indices_offset
663 Иначе
664   Записывает в node->childs значение pool_.allocate<KMeansNodePtr>(branching_)
665   Цикл — for(int i=0; i<branching_; ++i)
666     Вызывает load_tree(stream, node->childs[i], num)
```

<a id="sym-712678"></a>

## cvflann::KMeansIndex::free_centers

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kmeans_index.h, строка 675 · function

```
void cvflann::KMeansIndex::free_centers(KMeansNodePtr node)
```

AST · строки 675–683

```
677 Операция — delete[] node->pivot
678 Если (node->childs!=NULL)
679   Цикл — for (int k=0; k<branching_; ++k)
680     Вызывает free_centers(node->childs[k])
```

<a id="sym-712679"></a>

## cvflann::KMeansIndex::free_centers

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kmeans_index.h, строка 685 · function

```
void cvflann::KMeansIndex::free_centers()
```

AST · строки 685–694

```
687 Если (root_ != NULL)
688   Цикл — for(int i=0; i<trees_; ++i)
689     Если (root_[i] != NULL)
690       Вызывает free_centers(root_[i])
```

<a id="sym-712680"></a>

## cvflann::KMeansIndex::free_indices

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kmeans_index.h, строка 699 · function

```
void cvflann::KMeansIndex::free_indices()
```

AST · строки 699–709

```
701 Если (indices_!=NULL)
702   Цикл — for(int i=0; i<trees_; ++i)
703     Если (indices_[i]!=NULL)
704       Операция — delete[] indices_[i]
705       Записывает в indices_[i] значение NULL
```

<a id="sym-712681"></a>

## cvflann::KMeansIndex::computeNodeStatistics

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kmeans_index.h, строка 719 · function

```
void cvflann::KMeansIndex::computeNodeStatistics(KMeansNodePtr node,int * indices,unsigned int indices_length)
```

AST · строки 719–752

```
721 Объявляет — DistanceType variance = 0;
722 Объявляет — CentersType* mean = new CentersType[veclen_];
723 Обновляет memoryCounter_ операцией += с int(veclen_*sizeof(CentersType))
725 Вызывает memset(mean,0,veclen_*sizeof(CentersType))
727 Цикл — for (unsigned int i=0; i<indices_length; ++i)
728   Объявляет — ElementType* vec = dataset_[indices[i]];
729   Цикл — for (size_t j=0; j<veclen_; ++j)
730     Обновляет mean[j] операцией += с vec[j]
732   Обновляет variance операцией += с distance_(vec, ZeroIterator<ElementType>(), veclen_)
734 Объявляет — float length = static_cast<float>(indices_length);
735 Цикл — for (size_t j=0; j<veclen_; ++j)
736   Записывает в mean[j] значение cvflann::round<CentersType>( mean[j] / static_cast<double>(indices_length) )
738 Обновляет variance операцией /= с static_cast<DistanceType>( length )
739 Обновляет variance операцией -= с distance_(mean, ZeroIterator<ElementType>(), veclen_)
741 Объявляет — DistanceType radius = 0;
742 Цикл — for (unsigned int i=0; i<indices_length; ++i)
743   Объявляет — DistanceType tmp = distance_(mean, dataset_[indices[i]], veclen_);
744   Если (tmp>radius)
745     Записывает в radius значение tmp
749 Записывает в node->variance значение variance
750 Записывает в node->radius значение radius
751 Записывает в node->pivot значение mean
```

<a id="sym-712682"></a>

## cvflann::KMeansIndex::computeBitfieldNodeStatistics

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kmeans_index.h, строка 755 · function

```
void cvflann::KMeansIndex::computeBitfieldNodeStatistics(KMeansNodePtr node,int * indices,unsigned int indices_length)
```

AST · строки 755–815

```
758 Объявляет — const unsigned int accumulator_veclen = static_cast<unsigned int>( veclen_*sizeof(CentersType)*BITS_PER_CHAR);
761 Объявляет — unsigned long long variance = 0ull;
762 Объявляет — CentersType* mean = new CentersType[veclen_];
763 Обновляет memoryCounter_ операцией += с int(veclen_*sizeof(CentersType))
764 Объявляет — unsigned int* mean_accumulator = new unsigned int[accumulator_veclen];
766 Вызывает memset(mean_accumulator, 0, sizeof(unsigned int)*accumulator_veclen)
768 Цикл — for (unsigned int i=0; i<indices_length; ++i)
769   Обновляет variance операцией += с static_cast<unsigned long long>( ensureSquareDistance<Distance>( distance_(dataset_[indices[i]], ZeroIterator<ElementType>(), veclen_)))
771   Объявляет — unsigned char* vec = (unsigned char*)dataset_[indices[i]];
772   Цикл — for (size_t k=0, l=0; k<accumulator_veclen; k+=BITS_PER_CHAR, ++l)
773     Обновляет mean_accumulator[k] операцией += с (vec[l]) & 0x01
774     Обновляет mean_accumulator[k+1] операцией += с (vec[l]>>1) & 0x01
775     Обновляет mean_accumulator[k+2] операцией += с (vec[l]>>2) & 0x01
776     Обновляет mean_accumulator[k+3] операцией += с (vec[l]>>3) & 0x01
777     Обновляет mean_accumulator[k+4] операцией += с (vec[l]>>4) & 0x01
778     Обновляет mean_accumulator[k+5] операцией += с (vec[l]>>5) & 0x01
779     Обновляет mean_accumulator[k+6] операцией += с (vec[l]>>6) & 0x01
780     Обновляет mean_accumulator[k+7] операцией += с (vec[l]>>7) & 0x01
783 Объявляет — double cnt = static_cast<double>(indices_length);
784 Объявляет — unsigned char* char_mean = (unsigned char*)mean;
785 Цикл — for (size_t k=0, l=0; k<accumulator_veclen; k+=BITS_PER_CHAR, ++l)
786   Записывает в char_mean[l] значение static_cast<unsigned char>( (((int)(0.5 + (double)(mean_accumulator[k]) / cnt))) | (((int)(0.5 + (double)(mean_accumulator[k+1]) / cnt))<<1) | (((int)(0.5 + (double)(mean_accumulator[k+2]) / cnt))<<2) | (((int)(0.5 + (double)(mean_accumulator[k+3]) / cnt))<<3) | (((int)(0.5 + (double)(mean_accumulator[k+4]) / cnt))<<4) | (((int)(0.5 + (double)(mean_accumulator[k+5]) / cnt))<<5) | (((int)(0.5 + (double)(mean_accumulator[k+6]) / cnt))<<6) | (((int)(0.5 + (double)(mean_accumulator[k+7]) / cnt))<<7))
796 Записывает в variance значение static_cast<unsigned long long>( 0.5 + static_cast<double>(variance) / static_cast<double>(indices_length))
798 Обновляет variance операцией -= с static_cast<unsigned long long>( ensureSquareDistance<Distance>( distance_(mean, ZeroIterator<ElementType>(), veclen_)))
802 Объявляет — DistanceType radius = 0;
803 Цикл — for (unsigned int i=0; i<indices_length; ++i)
804   Объявляет — DistanceType tmp = distance_(mean, dataset_[indices[i]], veclen_);
805   Если (tmp>radius)
806     Записывает в radius значение tmp
810 Записывает в node->variance значение static_cast<DistanceType>(variance)
811 Записывает в node->radius значение radius
812 Записывает в node->pivot значение mean
814 Операция — delete[] mean_accumulator
```

<a id="sym-712683"></a>

## cvflann::KMeansIndex::computeDnaNodeStatistics

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kmeans_index.h, строка 818 · function

```
void cvflann::KMeansIndex::computeDnaNodeStatistics(KMeansNodePtr node,int * indices,unsigned int indices_length)
```

AST · строки 818–882

```
821 Объявляет — const unsigned int histos_veclen = static_cast<unsigned int>( veclen_*sizeof(CentersType)*(HISTOS_PER_BASE*BASE_PER_CHAR));
824 Объявляет — unsigned long long variance = 0ull;
825 Объявляет — unsigned int* histograms = new unsigned int[histos_veclen];
826 Вызывает memset(histograms, 0, sizeof(unsigned int)*histos_veclen)
828 Цикл — for (unsigned int i=0; i<indices_length; ++i)
829   Обновляет variance операцией += с static_cast<unsigned long long>( ensureSquareDistance<Distance>( distance_(dataset_[indices[i]], ZeroIterator<ElementType>(), veclen_)))
832   Объявляет — unsigned char* vec = (unsigned char*)dataset_[indices[i]];
833   Цикл — for (size_t k=0, l=0; k<histos_veclen; k+=HISTOS_PER_BASE*BASE_PER_CHAR, ++l)
834     Операция — histograms[k + ((vec[l]) & 0x03)]++
835     Операция — histograms[k + 4 + ((vec[l]>>2) & 0x03)]++
836     Операция — histograms[k + 8 + ((vec[l]>>4) & 0x03)]++
837     Операция — histograms[k +12 + ((vec[l]>>6) & 0x03)]++
841 Объявляет — CentersType* mean = new CentersType[veclen_];
842 Обновляет memoryCounter_ операцией += с int(veclen_*sizeof(CentersType))
843 Объявляет — unsigned char* char_mean = (unsigned char*)mean;
844 Объявляет — unsigned int* h = histograms;
845 Цикл — for (size_t k=0, l=0; k<histos_veclen; k+=HISTOS_PER_BASE*BASE_PER_CHAR, ++l)
846   Записывает в char_mean[l] значение (h[k] > h[k+1] ? h[k+2] > h[k+3] ? h[k] > h[k+2] ? 0x00 : 0x10 : h[k] > h[k+3] ? 0x00 : 0x11 : h[k+2] > h[k+3] ? h[k+1] > h[k+2] ? 0x01 : 0x10 : h[k+1] > h[k+3] ? 0x01 : 0x11) | (h[k+4]>h[k+5] ? h[k+6] > h[k+7] ? h[k+4] > h[k+6] ? 0x00 : 0x1000 : h[k+4] > h[k+7] ? 0x00 : 0x1100 : h[k+6] > h[k+7] ? h[k+5] > h[k+6] ? 0x0100 : 0x1000 : h[k+5] > h[k+7] ? 0x0100 : 0x1100) | (h[k+8]>h[k+9] ? h[k+10]>h[k+11] ? h[k+8] >h[k+10] ? 0x00 : 0x100000 : h[k+8] >h[k+11] ? 0x00 : 0x110000 : h[k+10]>h[k+11] ? h[k+9] >h[k+10] ? 0x010000 : 0x100000 : h[k+9] >h[k+11] ? 0x010000 : 0x110000) | (h[k+12]>h[k+13] ? h[k+14]>h[k+15] ? h[k+12] >h[k+14] ? 0x00 : 0x10000000 : h[k+12] >h[k+15] ? 0x00 : 0x11000000 : h[k+14]>h[k+15] ? h[k+13] >h[k+14] ? 0x01000000 : 0x10000000 : h[k+13] >h[k+15] ? 0x01000000 : 0x11000000)
863 Записывает в variance значение static_cast<unsigned long long>( 0.5 + static_cast<double>(variance) / static_cast<double>(indices_length))
865 Обновляет variance операцией -= с static_cast<unsigned long long>( ensureSquareDistance<Distance>( distance_(mean, ZeroIterator<ElementType>(), veclen_)))
869 Объявляет — DistanceType radius = 0;
870 Цикл — for (unsigned int i=0; i<indices_length; ++i)
871   Объявляет — DistanceType tmp = distance_(mean, dataset_[indices[i]], veclen_);
872   Если (tmp>radius)
873     Записывает в radius значение tmp
877 Записывает в node->variance значение static_cast<DistanceType>(variance)
878 Записывает в node->radius значение radius
879 Записывает в node->pivot значение mean
881 Операция — delete[] histograms
```

<a id="sym-712684"></a>

## cvflann::KMeansIndex::computeNodeStatistics

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kmeans_index.h, строка 886 · function

```
void cvflann::KMeansIndex::computeNodeStatistics(KMeansNodePtr node,int * indices,unsigned int indices_length,const DistType * identifier)
```

AST · строки 886–892

```
890 Операция — (void)identifier
891 Вызывает computeNodeStatistics(node, indices, indices_length)
```

<a id="sym-712685"></a>

## cvflann::KMeansIndex::computeNodeStatistics

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kmeans_index.h, строка 894 · function

```
void cvflann::KMeansIndex::computeNodeStatistics(KMeansNodePtr node,int * indices,unsigned int indices_length,const cvflann::HammingLUT * identifier)
```

AST · строки 894–900

```
898 Операция — (void)identifier
899 Вызывает computeBitfieldNodeStatistics(node, indices, indices_length)
```

<a id="sym-712686"></a>

## cvflann::KMeansIndex::computeNodeStatistics

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kmeans_index.h, строка 902 · function

```
void cvflann::KMeansIndex::computeNodeStatistics(KMeansNodePtr node,int * indices,unsigned int indices_length,const cvflann::Hamming<unsigned char> * identifier)
```

AST · строки 902–908

```
906 Операция — (void)identifier
907 Вызывает computeBitfieldNodeStatistics(node, indices, indices_length)
```

<a id="sym-712687"></a>

## cvflann::KMeansIndex::computeNodeStatistics

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kmeans_index.h, строка 910 · function

```
void cvflann::KMeansIndex::computeNodeStatistics(KMeansNodePtr node,int * indices,unsigned int indices_length,const cvflann::Hamming2<unsigned char> * identifier)
```

AST · строки 910–916

```
914 Операция — (void)identifier
915 Вызывает computeBitfieldNodeStatistics(node, indices, indices_length)
```

<a id="sym-712688"></a>

## cvflann::KMeansIndex::computeNodeStatistics

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kmeans_index.h, строка 918 · function

```
void cvflann::KMeansIndex::computeNodeStatistics(KMeansNodePtr node,int * indices,unsigned int indices_length,const cvflann::DNAmmingLUT * identifier)
```

AST · строки 918–924

```
922 Операция — (void)identifier
923 Вызывает computeDnaNodeStatistics(node, indices, indices_length)
```

<a id="sym-712689"></a>

## cvflann::KMeansIndex::computeNodeStatistics

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kmeans_index.h, строка 926 · function

```
void cvflann::KMeansIndex::computeNodeStatistics(KMeansNodePtr node,int * indices,unsigned int indices_length,const cvflann::DNAmming2<unsigned char> * identifier)
```

AST · строки 926–932

```
930 Операция — (void)identifier
931 Вызывает computeDnaNodeStatistics(node, indices, indices_length)
```

<a id="sym-712690"></a>

## cvflann::KMeansIndex::refineClustering

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kmeans_index.h, строка 935 · function

```
void cvflann::KMeansIndex::refineClustering(int * indices,int indices_length,int branching,CentersType ** centers,std::vector<DistanceType> & radiuses,int * belongs_to,int * count)
```

AST · строки 935–1020

```
938 Объявляет — cv::AutoBuffer<double> dcenters_buf(branching*veclen_);
939 Объявляет — Matrix<double> dcenters(dcenters_buf.data(), branching, veclen_);
941 Объявляет — bool converged = false;
942 Объявляет — int iteration = 0;
943 Цикл с условием — while (!converged && iteration<iterations_)
944   Записывает в converged значение true
945   Операция — iteration++
948   Цикл — for (int i=0; i<branching; ++i)
949     Вызывает memset(dcenters[i],0,sizeof(double)*veclen_)
950     Записывает в radiuses[i] значение 0
952   Цикл — for (int i=0; i<indices_length; ++i)
953     Объявляет — ElementType* vec = dataset_[indices[i]];
954     Объявляет — double* center = dcenters[belongs_to[i]];
955     Цикл — for (size_t k=0; k<veclen_; ++k)
956       Обновляет center[k] операцией += с vec[k]
959   Цикл — for (int i=0; i<branching; ++i)
960     Объявляет — int cnt = count[i];
961     Цикл — for (size_t k=0; k<veclen_; ++k)
962       Обновляет dcenters[i][k] операцией /= с cnt
966   Объявляет — std::vector<int> new_centroids(indices_length);
967   Объявляет — std::vector<DistanceType> sq_dists(indices_length);
970   Объявляет — KMeansDistanceComputer<Matrix<double> > invoker( distance_, dataset_, branching, indices, dcenters, veclen_, new_centroids, sq_dists);
972   Вызывает parallel_for_(cv::Range(0, (int)indices_length), invoker)
974   Цикл — for (int i=0; i < (int)indices_length; ++i)
975     Объявляет — DistanceType sq_dist(sq_dists[i]);
976     Объявляет — int new_centroid(new_centroids[i]);
977     Если (sq_dist > radiuses[new_centroid])
978       Записывает в radiuses[new_centroid] значение sq_dist
980     Если (new_centroid != belongs_to[i])
981       Операция — count[belongs_to[i]]--
982       Операция — count[new_centroid]++
983       Записывает в belongs_to[i] значение new_centroid
984       Записывает в converged значение false
988   Цикл — for (int i=0; i<branching; ++i)
991     Если (count[i]==0)
992       Объявляет — int j = (i+1)%branching;
993       Цикл с условием — while (count[j]<=1)
994         Записывает в j значение (j+1)%branching
997       Цикл — for (int k=0; k<indices_length; ++k)
998         Если (belongs_to[k]==j)
1000           Если ( distance_(dataset_[indices[k]], dcenters[j], veclen_) == radiuses[j] )
1001             Записывает в belongs_to[k] значение i
1002             Операция — count[j]--
1003             Операция — count[i]++
1004             Выходит из ближайшего цикла или switch — break;
1008       Записывает в converged значение false
1013 Цикл — for (int i=0; i<branching; ++i)
1014   Записывает в centers[i] значение new CentersType[veclen_]
1015   Обновляет memoryCounter_ операцией += с (int)(veclen_*sizeof(CentersType))
1016   Цикл — for (size_t k=0; k<veclen_; ++k)
1017     Записывает в centers[i][k] значение (CentersType)dcenters[i][k]
```

<a id="sym-712691"></a>

## cvflann::KMeansIndex::refineBitfieldClustering

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kmeans_index.h, строка 1023 · function

```
void cvflann::KMeansIndex::refineBitfieldClustering(int * indices,int indices_length,int branching,CentersType ** centers,std::vector<DistanceType> & radiuses,int * belongs_to,int * count)
```

AST · строки 1023–1124

```
1026 Цикл — for (int i=0; i<branching; ++i)
1027   Записывает в centers[i] значение new CentersType[veclen_]
1028   Обновляет memoryCounter_ операцией += с (int)(veclen_*sizeof(CentersType))
1031 Объявляет — const unsigned int accumulator_veclen = static_cast<unsigned int>( veclen_*sizeof(ElementType)*BITS_PER_CHAR);
1033 Объявляет — cv::AutoBuffer<unsigned int> dcenters_buf(branching*accumulator_veclen);
1034 Объявляет — Matrix<unsigned int> dcenters(dcenters_buf.data(), branching, accumulator_veclen);
1036 Объявляет — bool converged = false;
1037 Объявляет — int iteration = 0;
1038 Цикл с условием — while (!converged && iteration<iterations_)
1039   Записывает в converged значение true
1040   Операция — iteration++
1043   Цикл — for (int i=0; i<branching; ++i)
1044     Вызывает memset(dcenters[i],0,sizeof(unsigned int)*accumulator_veclen)
1045     Записывает в radiuses[i] значение 0
1047   Цикл — for (int i=0; i<indices_length; ++i)
1048     Объявляет — unsigned char* vec = (unsigned char*)dataset_[indices[i]];
1049     Объявляет — unsigned int* dcenter = dcenters[belongs_to[i]];
1050     Цикл — for (size_t k=0, l=0; k<accumulator_veclen; k+=BITS_PER_CHAR, ++l)
1051       Обновляет dcenter[k] операцией += с (vec[l]) & 0x01
1052       Обновляет dcenter[k+1] операцией += с (vec[l]>>1) & 0x01
1053       Обновляет dcenter[k+2] операцией += с (vec[l]>>2) & 0x01
1054       Обновляет dcenter[k+3] операцией += с (vec[l]>>3) & 0x01
1055       Обновляет dcenter[k+4] операцией += с (vec[l]>>4) & 0x01
1056       Обновляет dcenter[k+5] операцией += с (vec[l]>>5) & 0x01
1057       Обновляет dcenter[k+6] операцией += с (vec[l]>>6) & 0x01
1058       Обновляет dcenter[k+7] операцией += с (vec[l]>>7) & 0x01
1061   Цикл — for (int i=0; i<branching; ++i)
1062     Объявляет — double cnt = static_cast<double>(count[i]);
1063     Объявляет — unsigned int* dcenter = dcenters[i];
1064     Объявляет — unsigned char* charCenter = (unsigned char*)centers[i];
1065     Цикл — for (size_t k=0, l=0; k<accumulator_veclen; k+=BITS_PER_CHAR, ++l)
1066       Записывает в charCenter[l] значение static_cast<unsigned char>( (((int)(0.5 + (double)(dcenter[k]) / cnt))) | (((int)(0.5 + (double)(dcenter[k+1]) / cnt))<<1) | (((int)(0.5 + (double)(dcenter[k+2]) / cnt))<<2) | (((int)(0.5 + (double)(dcenter[k+3]) / cnt))<<3) | (((int)(0.5 + (double)(dcenter[k+4]) / cnt))<<4) | (((int)(0.5 + (double)(dcenter[k+5]) / cnt))<<5) | (((int)(0.5 + (double)(dcenter[k+6]) / cnt))<<6) | (((int)(0.5 + (double)(dcenter[k+7]) / cnt))<<7))
1078   Объявляет — std::vector<int> new_centroids(indices_length);
1079   Объявляет — std::vector<DistanceType> dists(indices_length);
1082   Объявляет — KMeansDistanceComputer<ElementType**> invoker( distance_, dataset_, branching, indices, centers, veclen_, new_centroids, dists);
1084   Вызывает parallel_for_(cv::Range(0, (int)indices_length), invoker)
1086   Цикл — for (int i=0; i < indices_length; ++i)
1087     Объявляет — DistanceType dist(dists[i]);
1088     Объявляет — int new_centroid(new_centroids[i]);
1089     Если (dist > radiuses[new_centroid])
1090       Записывает в radiuses[new_centroid] значение dist
1092     Если (new_centroid != belongs_to[i])
1093       Операция — count[belongs_to[i]]--
1094       Операция — count[new_centroid]++
1095       Записывает в belongs_to[i] значение new_centroid
1096       Записывает в converged значение false
1100   Цикл — for (int i=0; i<branching; ++i)
1103     Если (count[i]==0)
1104       Объявляет — int j = (i+1)%branching;
1105       Цикл с условием — while (count[j]<=1)
1106         Записывает в j значение (j+1)%branching
1109       Цикл — for (int k=0; k<indices_length; ++k)
1110         Если (belongs_to[k]==j)
1112           Если ( distance_(dataset_[indices[k]], centers[j], veclen_) == radiuses[j] )
1113             Записывает в belongs_to[k] значение i
1114             Операция — count[j]--
1115             Операция — count[i]++
1116             Выходит из ближайшего цикла или switch — break;
1120       Записывает в converged значение false
```

<a id="sym-712692"></a>

## cvflann::KMeansIndex::refineDnaClustering

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kmeans_index.h, строка 1127 · function

```
void cvflann::KMeansIndex::refineDnaClustering(int * indices,int indices_length,int branching,CentersType ** centers,std::vector<DistanceType> & radiuses,int * belongs_to,int * count)
```

AST · строки 1127–1230

```
1130 Цикл — for (int i=0; i<branching; ++i)
1131   Записывает в centers[i] значение new CentersType[veclen_]
1132   Обновляет memoryCounter_ операцией += с (int)(veclen_*sizeof(CentersType))
1135 Объявляет — const unsigned int histos_veclen = static_cast<unsigned int>( veclen_*sizeof(CentersType)*(HISTOS_PER_BASE*BASE_PER_CHAR));
1137 Объявляет — cv::AutoBuffer<unsigned int> histos_buf(branching*histos_veclen);
1138 Объявляет — Matrix<unsigned int> histos(histos_buf.data(), branching, histos_veclen);
1140 Объявляет — bool converged = false;
1141 Объявляет — int iteration = 0;
1142 Цикл с условием — while (!converged && iteration<iterations_)
1143   Записывает в converged значение true
1144   Операция — iteration++
1147   Цикл — for (int i=0; i<branching; ++i)
1148     Вызывает memset(histos[i],0,sizeof(unsigned int)*histos_veclen)
1149     Записывает в radiuses[i] значение 0
1151   Цикл — for (int i=0; i<indices_length; ++i)
1152     Объявляет — unsigned char* vec = (unsigned char*)dataset_[indices[i]];
1153     Объявляет — unsigned int* h = histos[belongs_to[i]];
1154     Цикл — for (size_t k=0, l=0; k<histos_veclen; k+=HISTOS_PER_BASE*BASE_PER_CHAR, ++l)
1155       Операция — h[k + ((vec[l]) & 0x03)]++
1156       Операция — h[k + 4 + ((vec[l]>>2) & 0x03)]++
1157       Операция — h[k + 8 + ((vec[l]>>4) & 0x03)]++
1158       Операция — h[k +12 + ((vec[l]>>6) & 0x03)]++
1161   Цикл — for (int i=0; i<branching; ++i)
1162     Объявляет — unsigned int* h = histos[i];
1163     Объявляет — unsigned char* charCenter = (unsigned char*)centers[i];
1164     Цикл — for (size_t k=0, l=0; k<histos_veclen; k+=HISTOS_PER_BASE*BASE_PER_CHAR, ++l)
1165       Записывает в charCenter[l] значение (h[k] > h[k+1] ? h[k+2] > h[k+3] ? h[k] > h[k+2] ? 0x00 : 0x10 : h[k] > h[k+3] ? 0x00 : 0x11 : h[k+2] > h[k+3] ? h[k+1] > h[k+2] ? 0x01 : 0x10 : h[k+1] > h[k+3] ? 0x01 : 0x11) | (h[k+4]>h[k+5] ? h[k+6] > h[k+7] ? h[k+4] > h[k+6] ? 0x00 : 0x1000 : h[k+4] > h[k+7] ? 0x00 : 0x1100 : h[k+6] > h[k+7] ? h[k+5] > h[k+6] ? 0x0100 : 0x1000 : h[k+5] > h[k+7] ? 0x0100 : 0x1100) | (h[k+8]>h[k+9] ? h[k+10]>h[k+11] ? h[k+8] >h[k+10] ? 0x00 : 0x100000 : h[k+8] >h[k+11] ? 0x00 : 0x110000 : h[k+10]>h[k+11] ? h[k+9] >h[k+10] ? 0x010000 : 0x100000 : h[k+9] >h[k+11] ? 0x010000 : 0x110000) | (h[k+12]>h[k+13] ? h[k+14]>h[k+15] ? h[k+12] >h[k+14] ? 0x00 : 0x10000000 : h[k+12] >h[k+15] ? 0x00 : 0x11000000 : h[k+14]>h[k+15] ? h[k+13] >h[k+14] ? 0x01000000 : 0x10000000 : h[k+13] >h[k+15] ? 0x01000000 : 0x11000000)
1184   Объявляет — std::vector<int> new_centroids(indices_length);
1185   Объявляет — std::vector<DistanceType> dists(indices_length);
1188   Объявляет — KMeansDistanceComputer<ElementType**> invoker( distance_, dataset_, branching, indices, centers, veclen_, new_centroids, dists);
1190   Вызывает parallel_for_(cv::Range(0, (int)indices_length), invoker)
1192   Цикл — for (int i=0; i < indices_length; ++i)
1193     Объявляет — DistanceType dist(dists[i]);
1194     Объявляет — int new_centroid(new_centroids[i]);
1195     Если (dist > radiuses[new_centroid])
1196       Записывает в radiuses[new_centroid] значение dist
1198     Если (new_centroid != belongs_to[i])
1199       Операция — count[belongs_to[i]]--
1200       Операция — count[new_centroid]++
1201       Записывает в belongs_to[i] значение new_centroid
1202       Записывает в converged значение false
1206   Цикл — for (int i=0; i<branching; ++i)
1209     Если (count[i]==0)
1210       Объявляет — int j = (i+1)%branching;
1211       Цикл с условием — while (count[j]<=1)
1212         Записывает в j значение (j+1)%branching
1215       Цикл — for (int k=0; k<indices_length; ++k)
1216         Если (belongs_to[k]==j)
1218           Если ( distance_(dataset_[indices[k]], centers[j], veclen_) == radiuses[j] )
1219             Записывает в belongs_to[k] значение i
1220             Операция — count[j]--
1221             Операция — count[i]++
1222             Выходит из ближайшего цикла или switch — break;
1226       Записывает в converged значение false
```

<a id="sym-712693"></a>

## cvflann::KMeansIndex::computeSubClustering

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kmeans_index.h, строка 1233 · function

```
void cvflann::KMeansIndex::computeSubClustering(KMeansNodePtr node,int * indices,int indices_length,int branching,int level,CentersType ** centers,std::vector<DistanceType> & radiuses,int * belongs_to,int * count)
```

AST · строки 1233–1269

```
1238 Записывает в node->childs значение pool_.allocate<KMeansNodePtr>(branching)
1239 Объявляет — int start = 0;
1240 Объявляет — int end = start;
1241 Цикл — for (int c=0; c<branching; ++c)
1242   Объявляет — int s = count[c];
1244   Объявляет — DistanceType variance = 0;
1245   Объявляет — DistanceType mean_radius =0;
1246   Цикл — for (int i=0; i<indices_length; ++i)
1247     Если (belongs_to[i]==c)
1248       Объявляет — DistanceType d = distance_(dataset_[indices[i]], ZeroIterator<ElementType>(), veclen_);
1249       Обновляет variance операцией += с d
1250       Обновляет mean_radius операцией += с static_cast<DistanceType>( sqrt(d) )
1251       Вызывает std::swap(indices[i],indices[end])
1252       Вызывает std::swap(belongs_to[i],belongs_to[end])
1253       Операция — end++
1256   Обновляет variance операцией /= с s
1257   Обновляет mean_radius операцией /= с s
1258   Обновляет variance операцией -= с distance_(centers[c], ZeroIterator<ElementType>(), veclen_)
1260   Записывает в node->childs[c] значение pool_.allocate<KMeansNode>()
1261   Вызывает std::memset(node->childs[c], 0, sizeof(KMeansNode))
1262   Записывает в node->childs[c]->radius значение radiuses[c]
1263   Записывает в node->childs[c]->pivot значение centers[c]
1264   Записывает в node->childs[c]->variance значение variance
1265   Записывает в node->childs[c]->mean_radius значение mean_radius
1266   Вызывает computeClustering(node->childs[c],indices+start, end-start, branching, level+1)
1267   Записывает в start значение end
```

<a id="sym-712694"></a>

## cvflann::KMeansIndex::computeAnyBitfieldSubClustering

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kmeans_index.h, строка 1272 · function

```
void cvflann::KMeansIndex::computeAnyBitfieldSubClustering(KMeansNodePtr node,int * indices,int indices_length,int branching,int level,CentersType ** centers,std::vector<DistanceType> & radiuses,int * belongs_to,int * count)
```

AST · строки 1272–1312

```
1277 Записывает в node->childs значение pool_.allocate<KMeansNodePtr>(branching)
1278 Объявляет — int start = 0;
1279 Объявляет — int end = start;
1280 Цикл — for (int c=0; c<branching; ++c)
1281   Объявляет — int s = count[c];
1283   Объявляет — unsigned long long variance = 0ull;
1284   Объявляет — DistanceType mean_radius =0;
1285   Цикл — for (int i=0; i<indices_length; ++i)
1286     Если (belongs_to[i]==c)
1287       Объявляет — DistanceType d = distance_(dataset_[indices[i]], ZeroIterator<ElementType>(), veclen_);
1288       Обновляет variance операцией += с static_cast<unsigned long long>( ensureSquareDistance<Distance>(d) )
1289       Обновляет mean_radius операцией += с ensureSimpleDistance<Distance>(d)
1290       Вызывает std::swap(indices[i],indices[end])
1291       Вызывает std::swap(belongs_to[i],belongs_to[end])
1292       Операция — end++
1295   Записывает в mean_radius значение static_cast<DistanceType>( 0.5f + static_cast<float>(mean_radius) / static_cast<float>(s))
1297   Записывает в variance значение static_cast<unsigned long long>( 0.5 + static_cast<double>(variance) / static_cast<double>(s))
1299   Обновляет variance операцией -= с static_cast<unsigned long long>( ensureSquareDistance<Distance>( distance_(centers[c], ZeroIterator<ElementType>(), veclen_)))
1303   Записывает в node->childs[c] значение pool_.allocate<KMeansNode>()
1304   Вызывает std::memset(node->childs[c], 0, sizeof(KMeansNode))
1305   Записывает в node->childs[c]->radius значение radiuses[c]
1306   Записывает в node->childs[c]->pivot значение centers[c]
1307   Записывает в node->childs[c]->variance значение static_cast<DistanceType>(variance)
1308   Записывает в node->childs[c]->mean_radius значение mean_radius
1309   Вызывает computeClustering(node->childs[c],indices+start, end-start, branching, level+1)
1310   Записывает в start значение end
```

<a id="sym-712695"></a>

## cvflann::KMeansIndex::refineAndSplitClustering

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kmeans_index.h, строка 1316 · function

```
void cvflann::KMeansIndex::refineAndSplitClustering(KMeansNodePtr node,int * indices,int indices_length,int branching,int level,CentersType ** centers,std::vector<DistanceType> & radiuses,int * belongs_to,int * count,const DistType * identifier)
```

AST · строки 1316–1326

```
1321 Операция — (void)identifier
1322 Вызывает refineClustering(indices, indices_length, branching, centers, radiuses, belongs_to, count)
1324 Вызывает computeSubClustering(node, indices, indices_length, branching, level, centers, radiuses, belongs_to, count)
```

<a id="sym-712696"></a>

## cvflann::KMeansIndex::refineAndSplitClustering

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kmeans_index.h, строка 1373 · function

```
void cvflann::KMeansIndex::refineAndSplitClustering(KMeansNodePtr node,int * indices,int indices_length,int branching,int level,CentersType ** centers,std::vector<DistanceType> & radiuses,int * belongs_to,int * count,const cvflann::HammingLUT * identifier)
```

AST · строки 1373–1384

```
1378 Операция — (void)identifier
1379 Вызывает refineBitfieldClustering( indices, indices_length, branching, centers, radiuses, belongs_to, count)
1382 Вызывает computeAnyBitfieldSubClustering(node, indices, indices_length, branching, level, centers, radiuses, belongs_to, count)
```

<a id="sym-712697"></a>

## cvflann::KMeansIndex::refineAndSplitClustering

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kmeans_index.h, строка 1387 · function

```
void cvflann::KMeansIndex::refineAndSplitClustering(KMeansNodePtr node,int * indices,int indices_length,int branching,int level,CentersType ** centers,std::vector<DistanceType> & radiuses,int * belongs_to,int * count,const cvflann::Hamming<unsigned char> * identifier)
```

AST · строки 1387–1398

```
1392 Операция — (void)identifier
1393 Вызывает refineBitfieldClustering( indices, indices_length, branching, centers, radiuses, belongs_to, count)
1396 Вызывает computeAnyBitfieldSubClustering(node, indices, indices_length, branching, level, centers, radiuses, belongs_to, count)
```

<a id="sym-712698"></a>

## cvflann::KMeansIndex::refineAndSplitClustering

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kmeans_index.h, строка 1401 · function

```
void cvflann::KMeansIndex::refineAndSplitClustering(KMeansNodePtr node,int * indices,int indices_length,int branching,int level,CentersType ** centers,std::vector<DistanceType> & radiuses,int * belongs_to,int * count,const cvflann::Hamming2<unsigned char> * identifier)
```

AST · строки 1401–1412

```
1406 Операция — (void)identifier
1407 Вызывает refineBitfieldClustering( indices, indices_length, branching, centers, radiuses, belongs_to, count)
1410 Вызывает computeAnyBitfieldSubClustering(node, indices, indices_length, branching, level, centers, radiuses, belongs_to, count)
```

<a id="sym-712699"></a>

## cvflann::KMeansIndex::refineAndSplitClustering

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kmeans_index.h, строка 1415 · function

```
void cvflann::KMeansIndex::refineAndSplitClustering(KMeansNodePtr node,int * indices,int indices_length,int branching,int level,CentersType ** centers,std::vector<DistanceType> & radiuses,int * belongs_to,int * count,const cvflann::DNAmmingLUT * identifier)
```

AST · строки 1415–1426

```
1420 Операция — (void)identifier
1421 Вызывает refineDnaClustering( indices, indices_length, branching, centers, radiuses, belongs_to, count)
1424 Вызывает computeAnyBitfieldSubClustering(node, indices, indices_length, branching, level, centers, radiuses, belongs_to, count)
```

<a id="sym-712700"></a>

## cvflann::KMeansIndex::refineAndSplitClustering

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kmeans_index.h, строка 1429 · function

```
void cvflann::KMeansIndex::refineAndSplitClustering(KMeansNodePtr node,int * indices,int indices_length,int branching,int level,CentersType ** centers,std::vector<DistanceType> & radiuses,int * belongs_to,int * count,const cvflann::DNAmming2<unsigned char> * identifier)
```

AST · строки 1429–1440

```
1434 Операция — (void)identifier
1435 Вызывает refineDnaClustering( indices, indices_length, branching, centers, radiuses, belongs_to, count)
1438 Вызывает computeAnyBitfieldSubClustering(node, indices, indices_length, branching, level, centers, radiuses, belongs_to, count)
```

<a id="sym-712701"></a>

## cvflann::KMeansIndex::computeClustering

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kmeans_index.h, строка 1454 · function

```
void cvflann::KMeansIndex::computeClustering(KMeansNodePtr node,int * indices,int indices_length,int branching,int level)
```

AST с фрагментами · строки 1454–1513

```
1456 Записывает в node->size значение indices_length
1457 Записывает в node->level значение level
1459 Если (indices_length < branching)
1460   Записывает в node->indices значение indices
1461   Вызывает std::sort(node->indices,node->indices+indices_length)
1462   Записывает в node->childs значение NULL
1463   Завершает вызов без значения
1466 Объявляет — cv::AutoBuffer<int> centers_idx_buf(branching);
1467 Объявляет — int* centers_idx = centers_idx_buf.data();
1468 Объявляет — int centers_length;
1469 Вызывает (this->*chooseCenters)(branching, indices, indices_length, centers_idx, centers_length)
1471 Если (centers_length<branching)
1472   Записывает в node->indices значение indices
1473   Вызывает std::sort(node->indices,node->indices+indices_length)
1474   Записывает в node->childs значение NULL
1475   Завершает вызов без значения
1479 Объявляет — std::vector<DistanceType> radiuses(branching);
1480 Объявляет — cv::AutoBuffer<int> count_buf(branching);
1481 Объявляет — int* count = count_buf.data();
1482 Цикл — for (int i=0; i<branching; ++i)
1483   Записывает в radiuses[i] значение 0
1484   Записывает в count[i] значение 0
1488 Объявляет — cv::AutoBuffer<int> belongs_to_buf(indices_length);
1489 Объявляет — int* belongs_to = belongs_to_buf.data();
1490 Цикл — for (int i=0; i<indices_length; ++i)
1491   Объявляет — DistanceType sq_dist = distance_(dataset_[indices[i]], dataset_[centers_idx[0]], veclen_);
1492   Записывает в belongs_to[i] значение 0
1493   Цикл — for (int j=1; j<branching; ++j)
1494     Объявляет — DistanceType new_sq_dist = distance_(dataset_[indices[i]], dataset_[centers_idx[j]], veclen_);
1495     Если (sq_dist>new_sq_dist)
1496       Записывает в belongs_to[i] значение j
1497       Записывает в sq_dist значение new_sq_dist
1500   Если (sq_dist>radiuses[belongs_to[i]])
1501     Записывает в radiuses[belongs_to[i]] значение sq_dist
1503   Операция — count[belongs_to[i]]++
1506 Объявляет — CentersType** centers = new CentersType*[branching];
1508 Объявляет — Distance* dummy = NULL;
1509 Вызывает refineAndSplitClustering(node, indices, indices_length, branching, level, centers, radiuses, belongs_to, count, dummy)
1512 Операция — delete[] centers
```

<a id="sym-712702"></a>

## cvflann::KMeansIndex::findNN

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kmeans_index.h, строка 1529 · function

```
void cvflann::KMeansIndex::findNN(KMeansNodePtr node,ResultSet<DistanceType> & result,const ElementType * vec,int & checks,int maxChecks,const cv::Ptr<Heap<BranchSt>> & heap)
```

AST · строки 1529–1568

```
1534 Объявляет — DistanceType bsq = distance_(vec, node->pivot, veclen_);
1535 Объявляет — DistanceType rsq = node->radius;
1536 Объявляет — DistanceType wsq = result.worstDist();
1538 Если (isSquareDistance<Distance>())
1540   Объявляет — DistanceType val = bsq-rsq-wsq;
1541   Если ((val>0) && (val*val > 4*rsq*wsq))
1542     Завершает вызов без значения
1544 Иначе
1546   Если (bsq-rsq > wsq)
1547     Завершает вызов без значения
1551 Если (node->childs==NULL)
1552   Если ((checks>=maxChecks) && result.full())
1553     Завершает вызов без значения
1555   Обновляет checks операцией += с node->size
1556   Цикл — for (int i=0; i<node->size; ++i)
1557     Объявляет — int index = node->indices[i];
1558     Объявляет — DistanceType dist = distance_(dataset_[index], vec, veclen_);
1559     Вызывает result.addPoint(dist, index)
1562 Иначе
1563   Объявляет — DistanceType* domain_distances = new DistanceType[branching_];
1564   Объявляет — int closest_center = exploreNodeBranches(node, vec, domain_distances, heap);
1565   Операция — delete[] domain_distances
1566   Вызывает findNN(node->childs[closest_center],result,vec, checks, maxChecks, heap)
```

<a id="sym-712703"></a>

## cvflann::KMeansIndex::exploreNodeBranches

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kmeans_index.h, строка 1578 · function

```
int cvflann::KMeansIndex::exploreNodeBranches(KMeansNodePtr node,const ElementType * q,DistanceType * domain_distances,const cv::Ptr<Heap<BranchSt>> & heap)
```

AST · строки 1578–1605

```
1581 Объявляет — int best_index = 0;
1582 Записывает в domain_distances[best_index] значение distance_(q, node->childs[best_index]->pivot, veclen_)
1583 Цикл — for (int i=1; i<branching_; ++i)
1584   Записывает в domain_distances[i] значение distance_(q, node->childs[i]->pivot, veclen_)
1585   Если (domain_distances[i]<domain_distances[best_index])
1586     Записывает в best_index значение i
1591 Цикл — for (int i=0; i<branching_; ++i)
1592   Если (i != best_index)
1593     Обновляет domain_distances[i] операцией -= с cvflann::round<DistanceType>( cb_index_*node->childs[i]->variance )
1600     Вызывает heap->insert(BranchSt(node->childs[i],domain_distances[i]))
1604 Возвращает best_index
```

<a id="sym-712704"></a>

## cvflann::KMeansIndex::findExactNN

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kmeans_index.h, строка 1611 · function

```
void cvflann::KMeansIndex::findExactNN(KMeansNodePtr node,ResultSet<DistanceType> & result,const ElementType * vec)
```

AST · строки 1611–1651

```
1615 Объявляет — DistanceType bsq = distance_(vec, node->pivot, veclen_);
1616 Объявляет — DistanceType rsq = node->radius;
1617 Объявляет — DistanceType wsq = result.worstDist();
1619 Если (isSquareDistance<Distance>())
1621   Объявляет — DistanceType val = bsq-rsq-wsq;
1622   Если ((val>0) && (val*val > 4*rsq*wsq))
1623     Завершает вызов без значения
1625 Иначе
1627   Если (bsq-rsq > wsq)
1628     Завершает вызов без значения
1633 Если (node->childs==NULL)
1634   Цикл — for (int i=0; i<node->size; ++i)
1635     Объявляет — int index = node->indices[i];
1636     Объявляет — DistanceType dist = distance_(dataset_[index], vec, veclen_);
1637     Вызывает result.addPoint(dist, index)
1640 Иначе
1641   Объявляет — int* sort_indices = new int[branching_];
1643   Вызывает getCenterOrdering(node, vec, sort_indices)
1645   Цикл — for (int i=0; i<branching_; ++i)
1646     Вызывает findExactNN(node->childs[sort_indices[i]],result,vec)
1649   Операция — delete[] sort_indices
```

<a id="sym-712705"></a>

## cvflann::KMeansIndex::getCenterOrdering

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kmeans_index.h, строка 1659 · function

```
void cvflann::KMeansIndex::getCenterOrdering(KMeansNodePtr node,const ElementType * q,int * sort_indices)
```

AST · строки 1659–1676

```
1661 Объявляет — DistanceType* domain_distances = new DistanceType[branching_];
1662 Цикл — for (int i=0; i<branching_; ++i)
1663   Объявляет — DistanceType dist = distance_(q, node->childs[i]->pivot, veclen_);
1665   Объявляет — int j=0;
1666   Цикл с условием — while (domain_distances[j]<dist && j<i)
1667     Операция — j++
1668   Цикл — for (int k=i; k>j; --k)
1669     Записывает в domain_distances[k] значение domain_distances[k-1]
1670     Записывает в sort_indices[k] значение sort_indices[k-1]
1672   Записывает в domain_distances[j] значение dist
1673   Записывает в sort_indices[j] значение i
1675 Операция — delete[] domain_distances
```

<a id="sym-712706"></a>

## cvflann::KMeansIndex::getDistanceToBorder

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kmeans_index.h, строка 1683 · function

```
DistanceType cvflann::KMeansIndex::getDistanceToBorder(DistanceType * p,DistanceType * c,DistanceType * q)
```

AST · строки 1683–1695

```
1685 Объявляет — DistanceType sum = 0;
1686 Объявляет — DistanceType sum2 = 0;
1688 Цикл — for (int i=0; i<veclen_; ++i)
1689   Объявляет — DistanceType t = c[i]-p[i];
1690   Обновляет sum операцией += с t*(q[i]-(c[i]+p[i])/2)
1691   Обновляет sum2 операцией += с t*t
1694 Возвращает sum*sum/sum2
```

<a id="sym-712707"></a>

## cvflann::KMeansIndex::getMinVarianceClusters

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/kmeans_index.h, строка 1707 · function

```
int cvflann::KMeansIndex::getMinVarianceClusters(KMeansNodePtr root,KMeansNodePtr * clusters,int clusters_length,DistanceType & varianceValue)
```

AST · строки 1707–1748

```
1709 Объявляет — int clusterCount = 1;
1710 Записывает в clusters[0] значение root
1712 Объявляет — DistanceType meanVariance = root->variance*root->size;
1714 Цикл с условием — while (clusterCount<clusters_length)
1715   Объявляет — DistanceType minVariance = (std::numeric_limits<DistanceType>::max)();
1716   Объявляет — int splitIndex = -1;
1718   Цикл — for (int i=0; i<clusterCount; ++i)
1719     Если (clusters[i]->childs != NULL)
1721       Объявляет — DistanceType variance = meanVariance - clusters[i]->variance*clusters[i]->size;
1723       Цикл — for (int j=0; j<branching_; ++j)
1724         Обновляет variance операцией += с clusters[i]->childs[j]->variance*clusters[i]->childs[j]->size
1726       Если (variance<minVariance)
1727         Записывает в minVariance значение variance
1728         Записывает в splitIndex значение i
1733   Если (splitIndex==-1)
1733     Выходит из ближайшего цикла или switch — break;
1734   Если ( (branching_+clusterCount-1) > clusters_length)
1734     Выходит из ближайшего цикла или switch — break;
1736   Записывает в meanVariance значение minVariance
1739   Объявляет — KMeansNodePtr toSplit = clusters[splitIndex];
1740   Записывает в clusters[splitIndex] значение toSplit->childs[0]
1741   Цикл — for (int i=1; i<branching_; ++i)
1742     Записывает в clusters[clusterCount++] значение toSplit->childs[i]
1746 Записывает в varianceValue значение meanVariance/root->size
1747 Возвращает clusterCount
```

<a id="sym-712708"></a>

## cvflann::LinearIndexParams::LinearIndexParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/linear_index.h, строка 43 · function

```
cvflann::LinearIndexParams::LinearIndexParams()
```

AST · строки 43–46

```
45 Записывает в (* this)["algorithm"] значение FLANN_INDEX_LINEAR
```

<a id="sym-712709"></a>

## cvflann::LinearIndex::LinearIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/linear_index.h, строка 58 · function

```
cvflann::LinearIndex::LinearIndex(const Matrix<ElementType> & inputData,const IndexParams & params=LinearIndexParams (),Distance d=Distance ())
```

AST · строки 58–62

```
59 Инициализирует — : dataset_(inputData), index_params_(params), distance_(d)
61 Пустое тело функции.
```

<a id="sym-712710"></a>

## cvflann::LinearIndex::LinearIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/linear_index.h, строка 64 · prototype

```
cvflann::LinearIndex::LinearIndex(const LinearIndex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-712711"></a>

## cvflann::LinearIndex::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/linear_index.h, строка 65 · prototype

```
LinearIndex & cvflann::LinearIndex::operator =(const LinearIndex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-712712"></a>

## cvflann::LinearIndex::getType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/linear_index.h, строка 67 · function

```
flann_algorithm_t cvflann::LinearIndex::getType() const
```

AST · строки 67–70

```
69 Возвращает FLANN_INDEX_LINEAR
```

<a id="sym-712713"></a>

## cvflann::LinearIndex::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/linear_index.h, строка 73 · function

```
size_t cvflann::LinearIndex::size() const
```

AST · строки 73–76

```
75 Возвращает dataset_.rows
```

<a id="sym-712714"></a>

## cvflann::LinearIndex::veclen

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/linear_index.h, строка 78 · function

```
size_t cvflann::LinearIndex::veclen() const
```

AST · строки 78–81

```
80 Возвращает dataset_.cols
```

<a id="sym-712715"></a>

## cvflann::LinearIndex::usedMemory

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/linear_index.h, строка 84 · function

```
int cvflann::LinearIndex::usedMemory() const
```

AST · строки 84–87

```
86 Возвращает 0
```

<a id="sym-712716"></a>

## cvflann::LinearIndex::buildIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/linear_index.h, строка 89 · function

```
void cvflann::LinearIndex::buildIndex()
```

AST · строки 89–92

```
90 Пустое тело функции.
```

<a id="sym-712717"></a>

## cvflann::LinearIndex::saveIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/linear_index.h, строка 94 · function

```
void cvflann::LinearIndex::saveIndex(FILE *)
```

AST · строки 94–97

```
95 Пустое тело функции.
```

<a id="sym-712718"></a>

## cvflann::LinearIndex::loadIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/linear_index.h, строка 100 · function

```
void cvflann::LinearIndex::loadIndex(FILE *)
```

AST · строки 100–105

```
104 Записывает в index_params_["algorithm"] значение getType()
```

<a id="sym-712719"></a>

## cvflann::LinearIndex::findNeighbors

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/linear_index.h, строка 107 · function

```
void cvflann::LinearIndex::findNeighbors(ResultSet<DistanceType> & resultSet,const ElementType * vec,const SearchParams &)
```

AST · строки 107–114

```
109 Объявляет — ElementType* data = dataset_.data;
110 Цикл — for (size_t i = 0; i < dataset_.rows; ++i, data += dataset_.cols)
111   Объявляет — DistanceType dist = distance_(data, vec, dataset_.cols);
112   Вызывает resultSet.addPoint(dist, (int)i)
```

<a id="sym-712720"></a>

## cvflann::LinearIndex::getParameters

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/linear_index.h, строка 116 · function

```
IndexParams cvflann::LinearIndex::getParameters() const
```

AST · строки 116–119

```
118 Возвращает index_params_
```

<a id="sym-712721"></a>

## cvflann::Logger::Logger

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/logger.h, строка 47 · function

```
cvflann::Logger::Logger()
```

AST · строки 47–47

```
47 Инициализирует — : stream(stdout), logLevel(FLANN_LOG_WARN)
47 Пустое тело функции.
```

<a id="sym-712722"></a>

## cvflann::Logger::~Logger

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/logger.h, строка 49 · function

```
cvflann::Logger::~Logger()
```

AST · строки 49–54

```
51 Если ((stream!=NULL)&&(stream!=stdout))
52   Вызывает fclose(stream)
```

<a id="sym-712723"></a>

## cvflann::Logger::instance

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/logger.h, строка 56 · function

```
Logger & cvflann::Logger::instance()
```

Границы Ctags · строки 56–60

```
58 Объявляет — static Logger logger;
59 Возвращает logger
```

<a id="sym-712724"></a>

## cvflann::Logger::_setDestination

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/logger.h, строка 62 · function

```
void cvflann::Logger::_setDestination(const char * name)
```

AST · строки 62–78

```
64 Если (name==NULL)
65   Записывает в stream значение stdout
67 Иначе
68   Ветка препроцессора — #ifdef _MSC_VER
69     Если (fopen_s(&stream, name, "w") != 0)
70       Записывает в stream значение NULL
71     Ветка препроцессора — #else
72       Записывает в stream значение fopen(name,"w")
74   Если (stream == NULL)
75     Записывает в stream значение stdout
```

<a id="sym-712725"></a>

## cvflann::Logger::_log

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/logger.h, строка 80 · function

```
int cvflann::Logger::_log(int level,const char * fmt,va_list arglist)
```

AST · строки 80–85

```
82 Если (level > logLevel )
82   Возвращает -1
83 Объявляет — int ret = vfprintf(stream, fmt, arglist);
84 Возвращает ret
```

<a id="sym-712726"></a>

## cvflann::Logger::setLevel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/logger.h, строка 92 · function

```
void cvflann::Logger::setLevel(int level)
```

AST · строки 92–92

```
92 Записывает в instance().logLevel значение level
```

<a id="sym-712727"></a>

## cvflann::Logger::setDestination

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/logger.h, строка 98 · function

```
void cvflann::Logger::setDestination(const char * name)
```

AST · строки 98–98

```
98 Вызывает instance()._setDestination(name)
```

<a id="sym-712728"></a>

## cvflann::Logger::log

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/logger.h, строка 106 · function

```
int cvflann::Logger::log(int level,const char * fmt,...)
```

AST · строки 106–113

```
108 Объявляет — va_list arglist;
109 Вызывает va_start(arglist, fmt)
110 Объявляет — int ret = instance()._log(level,fmt,arglist);
111 Вызывает va_end(arglist)
112 Возвращает ret
```

<a id="sym-712729"></a>

## cvflann::LshIndexParams::LshIndexParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/lsh_index.h, строка 64 · function

```
cvflann::LshIndexParams::LshIndexParams(int table_number=12,int key_size=20,int multi_probe_level=2)
```

AST · строки 64–73

```
66 Записывает в (*this)["algorithm"] значение FLANN_INDEX_LSH
68 Записывает в (*this)["table_number"] значение table_number
70 Записывает в (*this)["key_size"] значение key_size
72 Записывает в (*this)["multi_probe_level"] значение multi_probe_level
```

<a id="sym-712730"></a>

## cvflann::LshIndex::LshIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/lsh_index.h, строка 94 · function

```
cvflann::LshIndex::LshIndex(const Matrix<ElementType> & input_data,const IndexParams & params=LshIndexParams (),Distance d=Distance ())
```

AST · строки 94–106

```
95 Инициализирует — : dataset_(input_data), index_params_(params), distance_(d)
100 Записывает в table_number_ значение get_param(index_params_,"table_number",12)
101 Записывает в key_size_ значение get_param(index_params_,"key_size",20)
102 Записывает в multi_probe_level_ значение get_param(index_params_,"multi_probe_level",2)
104 Записывает в feature_size_ значение (unsigned)dataset_.cols
105 Вызывает fill_xor_mask(0, key_size_, multi_probe_level_, xor_masks_)
```

<a id="sym-712731"></a>

## cvflann::LshIndex::LshIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/lsh_index.h, строка 109 · prototype

```
cvflann::LshIndex::LshIndex(const LshIndex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-712732"></a>

## cvflann::LshIndex::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/lsh_index.h, строка 110 · prototype

```
LshIndex & cvflann::LshIndex::operator =(const LshIndex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-712733"></a>

## cvflann::LshIndex::buildIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/lsh_index.h, строка 115 · function

```
void cvflann::LshIndex::buildIndex()
```

AST · строки 115–125

```
117 Вызывает tables_.resize(table_number_)
118 Цикл — for (int i = 0; i < table_number_; ++i)
119   Объявляет — lsh::LshTable<ElementType>& table = tables_[i];
120   Записывает в table значение lsh::LshTable<ElementType>(feature_size_, key_size_)
123   Вызывает table.add(dataset_)
```

<a id="sym-712734"></a>

## cvflann::LshIndex::getType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/lsh_index.h, строка 127 · function

```
flann_algorithm_t cvflann::LshIndex::getType() const
```

AST · строки 127–130

```
129 Возвращает FLANN_INDEX_LSH
```

<a id="sym-712735"></a>

## cvflann::LshIndex::saveIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/lsh_index.h, строка 133 · function

```
void cvflann::LshIndex::saveIndex(FILE * stream)
```

AST · строки 133–139

```
135 Вызывает save_value(stream,table_number_)
136 Вызывает save_value(stream,key_size_)
137 Вызывает save_value(stream,multi_probe_level_)
138 Вызывает save_value(stream, dataset_)
```

<a id="sym-712736"></a>

## cvflann::LshIndex::loadIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/lsh_index.h, строка 141 · function

```
void cvflann::LshIndex::loadIndex(FILE * stream)
```

AST · строки 141–154

```
143 Вызывает load_value(stream, table_number_)
144 Вызывает load_value(stream, key_size_)
145 Вызывает load_value(stream, multi_probe_level_)
146 Вызывает load_value(stream, dataset_)
148 Вызывает buildIndex()
150 Записывает в index_params_["algorithm"] значение getType()
151 Записывает в index_params_["table_number"] значение table_number_
152 Записывает в index_params_["key_size"] значение key_size_
153 Записывает в index_params_["multi_probe_level"] значение multi_probe_level_
```

<a id="sym-712737"></a>

## cvflann::LshIndex::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/lsh_index.h, строка 159 · function

```
size_t cvflann::LshIndex::size() const
```

AST · строки 159–162

```
161 Возвращает dataset_.rows
```

<a id="sym-712738"></a>

## cvflann::LshIndex::veclen

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/lsh_index.h, строка 167 · function

```
size_t cvflann::LshIndex::veclen() const
```

AST · строки 167–170

```
169 Возвращает feature_size_
```

<a id="sym-712739"></a>

## cvflann::LshIndex::usedMemory

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/lsh_index.h, строка 176 · function

```
int cvflann::LshIndex::usedMemory() const
```

AST · строки 176–179

```
178 Возвращает (int)(dataset_.rows * sizeof(int))
```

<a id="sym-712740"></a>

## cvflann::LshIndex::getParameters

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/lsh_index.h, строка 182 · function

```
IndexParams cvflann::LshIndex::getParameters() const
```

AST · строки 182–185

```
184 Возвращает index_params_
```

<a id="sym-712741"></a>

## cvflann::LshIndex::knnSearch

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/lsh_index.h, строка 195 · function

```
void cvflann::LshIndex::knnSearch(const Matrix<ElementType> & queries,Matrix<int> & indices,Matrix<DistanceType> & dists,int knn,const SearchParams & params)
```

AST · строки 195–213

```
197 Вызывает CV_Assert(queries.cols == veclen())
198 Вызывает CV_Assert(indices.rows >= queries.rows)
199 Вызывает CV_Assert(dists.rows >= queries.rows)
200 Вызывает CV_Assert(int(indices.cols) >= knn)
201 Вызывает CV_Assert(int(dists.cols) >= knn)
204 Объявляет — KNNUniqueResultSet<DistanceType> resultSet(knn);
205 Цикл — for (size_t i = 0; i < queries.rows; i++)
206   Вызывает resultSet.clear()
207   Вызывает std::fill_n(indices[i], knn, -1)
208   Вызывает std::fill_n(dists[i], knn, std::numeric_limits<DistanceType>::max())
209   Вызывает findNeighbors(resultSet, queries[i], params)
210   Если (get_param(params,"sorted",true))
210     Вызывает resultSet.sortAndCopy(indices[i], dists[i], knn)
211   Иначе
211     Вызывает resultSet.copy(indices[i], dists[i], knn)
```

<a id="sym-712742"></a>

## cvflann::LshIndex::findNeighbors

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/lsh_index.h, строка 225 · function

```
void cvflann::LshIndex::findNeighbors(ResultSet<DistanceType> & result,const ElementType * vec,const SearchParams &)
```

Передаёт управление getNeighbors с аргументами vec, result. Сам вызов записан как отдельная инструкция.

AST · строки 225–228

```
227 Вызывает getNeighbors(vec, result)
```

<a id="sym-712743"></a>

## cvflann::LshIndex::SortScoreIndexPairOnSecond::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/lsh_index.h, строка 236 · function

```
bool cvflann::LshIndex::SortScoreIndexPairOnSecond::operator ()(const ScoreIndexPair & left,const ScoreIndexPair & right) const
```

Результат определяет оператор < для левого операнда left.second и правого операнда right.second.

AST · строки 236–239

```
238 Возвращает left.second < right.second
```

<a id="sym-712744"></a>

## cvflann::LshIndex::fill_xor_mask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/lsh_index.h, строка 248 · function

```
void cvflann::LshIndex::fill_xor_mask(lsh::BucketKey key,int lowest_index,unsigned int level,std::vector<lsh::BucketKey> & xor_masks)
```

AST · строки 248–258

```
251 Вызывает xor_masks.push_back(key)
252 Если (level == 0)
252   Завершает вызов без значения
253 Цикл — for (int index = lowest_index - 1; index >= 0; --index)
255   Объявляет — lsh::BucketKey new_key = key | (1 << index);
256   Вызывает fill_xor_mask(new_key, index, level - 1, xor_masks)
```

<a id="sym-712745"></a>

## cvflann::LshIndex::getNeighbors

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/lsh_index.h, строка 268 · function

```
void cvflann::LshIndex::getNeighbors(const ElementType * vec,bool,float radius,bool do_k,unsigned int k_nn,float &)
```

AST · строки 268–338

```
271 Объявляет — static std::vector<ScoreIndexPair> score_index_heap;
273 Если (do_k)
274   Объявляет — unsigned int worst_score = std::numeric_limits<unsigned int>::max();
275   Объявляет — typename std::vector<lsh::LshTable<ElementType> >::const_iterator table = tables_.begin();
276   Объявляет — typename std::vector<lsh::LshTable<ElementType> >::const_iterator table_end = tables_.end();
277   Цикл — for (; table != table_end; ++table)
278     Объявляет — size_t key = table->getKey(vec);
279     Объявляет — std::vector<lsh::BucketKey>::const_iterator xor_mask = xor_masks_.begin();
280     Объявляет — std::vector<lsh::BucketKey>::const_iterator xor_mask_end = xor_masks_.end();
281     Цикл — for (; xor_mask != xor_mask_end; ++xor_mask)
282       Объявляет — size_t sub_key = key ^ (*xor_mask);
283       Объявляет — const lsh::Bucket* bucket = table->getBucketFromKey(sub_key);
284       Если (bucket == 0)
284         Переходит к следующей итерации — continue;
287       Объявляет — std::vector<lsh::FeatureIndex>::const_iterator training_index = bucket->begin();
288       Объявляет — std::vector<lsh::FeatureIndex>::const_iterator last_training_index = bucket->end();
289       Объявляет — DistanceType hamming_distance;
292       Цикл — for (; training_index < last_training_index; ++training_index)
293         Записывает в hamming_distance значение distance_(vec, dataset_[*training_index], dataset_.cols)
295         Если (hamming_distance < worst_score)
297           Вызывает score_index_heap.push_back(ScoreIndexPair(hamming_distance, training_index))
298           Вызывает std::push_heap(score_index_heap.begin(), score_index_heap.end())
300           Если (score_index_heap.size() > (unsigned int)k_nn)
302             Вызывает std::pop_heap(score_index_heap.begin(), score_index_heap.end())
303             Вызывает score_index_heap.pop_back()
305             Записывает в worst_score значение score_index_heap.front().first
312 Иначе
313   Объявляет — typename std::vector<lsh::LshTable<ElementType> >::const_iterator table = tables_.begin();
314   Объявляет — typename std::vector<lsh::LshTable<ElementType> >::const_iterator table_end = tables_.end();
315   Цикл — for (; table != table_end; ++table)
316     Объявляет — size_t key = table->getKey(vec);
317     Объявляет — std::vector<lsh::BucketKey>::const_iterator xor_mask = xor_masks_.begin();
318     Объявляет — std::vector<lsh::BucketKey>::const_iterator xor_mask_end = xor_masks_.end();
319     Цикл — for (; xor_mask != xor_mask_end; ++xor_mask)
320       Объявляет — size_t sub_key = key ^ (*xor_mask);
321       Объявляет — const lsh::Bucket* bucket = table->getBucketFromKey(sub_key);
322       Если (bucket == 0)
322         Переходит к следующей итерации — continue;
325       Объявляет — std::vector<lsh::FeatureIndex>::const_iterator training_index = bucket->begin();
326       Объявляет — std::vector<lsh::FeatureIndex>::const_iterator last_training_index = bucket->end();
327       Объявляет — DistanceType hamming_distance;
330       Цикл — for (; training_index < last_training_index; ++training_index)
332         Записывает в hamming_distance значение distance_(vec, dataset_[*training_index], dataset_.cols)
333         Если (hamming_distance < radius)
333           Вызывает score_index_heap.push_back(ScoreIndexPair(hamming_distance, training_index))
```

<a id="sym-712746"></a>

## cvflann::LshIndex::getNeighbors

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/lsh_index.h, строка 344 · function

```
void cvflann::LshIndex::getNeighbors(const ElementType * vec,ResultSet<DistanceType> & result)
```

AST · строки 344–370

```
346 Объявляет — typename std::vector<lsh::LshTable<ElementType> >::const_iterator table = tables_.begin();
347 Объявляет — typename std::vector<lsh::LshTable<ElementType> >::const_iterator table_end = tables_.end();
348 Цикл — for (; table != table_end; ++table)
349   Объявляет — size_t key = table->getKey(vec);
350   Объявляет — std::vector<lsh::BucketKey>::const_iterator xor_mask = xor_masks_.begin();
351   Объявляет — std::vector<lsh::BucketKey>::const_iterator xor_mask_end = xor_masks_.end();
352   Цикл — for (; xor_mask != xor_mask_end; ++xor_mask)
353     Объявляет — size_t sub_key = key ^ (*xor_mask);
354     Объявляет — const lsh::Bucket* bucket = table->getBucketFromKey((lsh::BucketKey)sub_key);
355     Если (bucket == 0)
355       Переходит к следующей итерации — continue;
358     Объявляет — std::vector<lsh::FeatureIndex>::const_iterator training_index = bucket->begin();
359     Объявляет — std::vector<lsh::FeatureIndex>::const_iterator last_training_index = bucket->end();
360     Объявляет — DistanceType hamming_distance;
363     Цикл — for (; training_index < last_training_index; ++training_index)
365       Записывает в hamming_distance значение distance_(vec, dataset_[*training_index], (int)dataset_.cols)
366       Вызывает result.addPoint(hamming_distance, *training_index)
```

<a id="sym-712747"></a>

## cvflann::lsh::operator <<

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/lsh_table.h, строка 109 · function

```
std::ostream & cvflann::lsh::operator <<(std::ostream & out,const LshStats & stats)
```

Границы Ctags · строки 109–127

```
111 Объявляет — int w = 20;
112 Операция — out << "Lsh Table Stats:\n" << std::setw(w) << std::setiosflags(std::ios::right) << "N buckets : " << stats.n_buckets_ << "\n" << std::setw(w) << std::setiosflags(std::ios::right) << "mean size : " << std::setiosflags(std::ios::left) << stats.bucket_size_mean_ << "\n" << std::setw(w) << std::setiosflags(std::ios::right) << "median size : " << stats.bucket_size_median_ << "\n" << std::setw(w) << std::setiosflags(std::ios::right) << "min size : " << std::setiosflags(std::ios::left) << stats.bucket_size_min_ << "\n" << std::setw(w) << std::setiosflags(std::ios::right) << "max size : " << std::setiosflags(std::ios::left) << stats.bucket_size_max_
121 Операция — out << std::endl << std::setw(w) << std::setiosflags(std::ios::right) << "histogram : " << std::setiosflags(std::ios::left)
123 Цикл — for (std::vector<std::vector<unsigned int> >::const_iterator iterator = stats.size_histogram_.begin(), end = stats.size_histogram_.end(); iterator != end; ++iterator)
124   Операция — out << (*iterator)[0] << "-" << (*iterator)[1] << ": " << (*iterator)[2] << ",  "
126 Возвращает out
```

<a id="sym-712748"></a>

## cvflann::lsh::LshTable::LshTable

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/lsh_table.h, строка 155 · function

```
cvflann::lsh::LshTable::LshTable()
```

AST · строки 155–160

```
157 Записывает в key_size_ значение 0
158 Записывает в feature_size_ значение 0
159 Записывает в speed_level_ значение kArray
```

<a id="sym-712749"></a>

## cvflann::lsh::LshTable::LshTable

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/lsh_table.h, строка 167 · function

```
cvflann::lsh::LshTable::LshTable(unsigned int feature_size,unsigned int key_size)
```

AST · строки 167–172

```
169 Записывает в feature_size_ значение feature_size
170 Вызывает CV_UNUSED(key_size)
171 Вызывает CV_Error(cv::Error::StsUnsupportedFormat, "LSH is not implemented for that type" )
```

<a id="sym-712750"></a>

## cvflann::lsh::LshTable::add

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/lsh_table.h, строка 178 · function

```
void cvflann::lsh::LshTable::add(unsigned int value,const ElementType * feature)
```

AST · строки 178–200

```
181 Объявляет — BucketKey key = (lsh::BucketKey)getKey(feature);
183 Выбор ветви — switch (speed_level_)
184   Ветка kArray
186     Вызывает buckets_speed_[key].push_back(value)
187     Выходит из ближайшего цикла или switch — break;
188   Ветка kBitsetHash
190     Вызывает key_bitset_.set(key)
191     Вызывает buckets_space_[key].push_back(value)
192     Выходит из ближайшего цикла или switch — break;
193   Ветка kHash
196     Вызывает buckets_space_[key].push_back(value)
197     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-712751"></a>

## cvflann::lsh::LshTable::add

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/lsh_table.h, строка 205 · function

```
void cvflann::lsh::LshTable::add(Matrix<ElementType> dataset)
```

AST · строки 205–214

```
207 Ветка препроцессора — #if USE_UNORDERED_MAP
208   Вызывает buckets_space_.rehash((buckets_space_.size() + dataset.rows) * 1.2)
211 Цикл — for (unsigned int i = 0; i < dataset.rows; ++i)
211   Вызывает add(i, dataset[i])
213 Вызывает optimize()
```

<a id="sym-712752"></a>

## cvflann::lsh::LshTable::getBucketFromKey

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/lsh_table.h, строка 220 · function

```
const Bucket * cvflann::lsh::LshTable::getBucketFromKey(BucketKey key) const
```

AST · строки 220–245

```
223 Выбор ветви — switch (speed_level_)
224   Ветка kArray
226     Возвращает &buckets_speed_[key]
227     Выходит из ближайшего цикла или switch — break;
228   Ветка kBitsetHash
230     Если (key_bitset_.test(key))
230       Возвращает &buckets_space_.find(key)->second
231     Иначе
231       Возвращает 0
232     Выходит из ближайшего цикла или switch — break;
233   Ветка kHash
236     Объявляет — BucketsSpace::const_iterator bucket_it, bucket_end = buckets_space_.end();
237     Записывает в bucket_it значение buckets_space_.find(key)
239     Если (bucket_it == bucket_end)
239       Возвращает 0
240     Иначе
240       Возвращает &bucket_it->second
241     Выходит из ближайшего цикла или switch — break;
244 Возвращает 0
```

<a id="sym-712753"></a>

## cvflann::lsh::LshTable::getKey

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/lsh_table.h, строка 249 · function

```
size_t cvflann::lsh::LshTable::getKey(const ElementType *) const
```

AST · строки 249–253

```
251 Вызывает CV_Error(cv::Error::StsUnsupportedFormat, "LSH is not implemented for that type" )
252 Возвращает 0
```

<a id="sym-712754"></a>

## cvflann::lsh::LshTable::getStats

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/lsh_table.h, строка 258 · prototype

```
LshStats cvflann::lsh::LshTable::getStats() const
```

[Разбор связанной реализации](symbols-0713.md#sym-712759)

Комментарий исходника

```
Get statistics about the table
@return
```

<a id="sym-712755"></a>

## cvflann::lsh::LshTable::initialize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/lsh_table.h, строка 273 · function

```
void cvflann::lsh::LshTable::initialize(size_t key_size)
```

AST · строки 273–285

```
275 Объявляет — const size_t key_size_lower_bound = 1;
277 Объявляет — const size_t key_size_upper_bound = (std::min)(sizeof(BucketKey) * CHAR_BIT + 1, sizeof(size_t) * CHAR_BIT);
278 Если (key_size < key_size_lower_bound || key_size >= key_size_upper_bound)
280   Вызывает CV_Error(cv::Error::StsBadArg, cv::format("Invalid key_size (=%d). Valid values for your system are %d <= key_size < %d.", (int)key_size, (int)key_size_lower_bound, (int)key_size_upper_bound))
283 Записывает в speed_level_ значение kHash
284 Записывает в key_size_ значение (unsigned)key_size
```

<a id="sym-712756"></a>

## cvflann::lsh::LshTable::optimize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/lsh_table.h, строка 289 · function

```
void cvflann::lsh::LshTable::optimize()
```

AST · строки 289–320

```
292 Если (speed_level_ == kArray)
292   Завершает вызов без значения
295 Если (buckets_space_.size() > ((size_t(1) << key_size_) / 2))
296   Записывает в speed_level_ значение kArray
298   Вызывает buckets_speed_.resize(size_t(1) << key_size_)
299   Цикл — for (BucketsSpace::const_iterator key_bucket = buckets_space_.begin(); key_bucket != buckets_space_.end(); ++key_bucket)
299     Записывает в buckets_speed_[key_bucket->first] значение key_bucket->second
302   Вызывает buckets_space_.clear()
303   Завершает вызов без значения
308 Если (((std::max(buckets_space_.size(), buckets_speed_.size()) * CHAR_BIT * 3 * sizeof(BucketKey)) / 10 >= (size_t(1) << key_size_)) || (key_size_ <= 32))
310   Записывает в speed_level_ значение kBitsetHash
311   Вызывает key_bitset_.resize(size_t(1) << key_size_)
312   Вызывает key_bitset_.reset()
314   Цикл — for (BucketsSpace::const_iterator key_bucket = buckets_space_.begin(); key_bucket != buckets_space_.end(); ++key_bucket)
314     Вызывает key_bitset_.set(key_bucket->first)
316 Иначе
317   Записывает в speed_level_ значение kHash
318   Вызывает key_bitset_.clear()
```

<a id="sym-712757"></a>

## cvflann::lsh::LshTable::LshTable

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/lsh_table.h, строка 355 · function

```
cvflann::lsh::LshTable::LshTable(unsigned int feature_size,unsigned int subsignature_size)
```

AST · строки 355–395

```
357 Записывает в feature_size_ значение feature_size
358 Вызывает initialize(subsignature_size)
360 Записывает в mask_ значение std::vector<size_t>((feature_size * sizeof(char) + sizeof(size_t) - 1) / sizeof(size_t), 0)
363 Объявляет — std::vector<int> indices(feature_size * CHAR_BIT);
364 Цикл — for (size_t i = 0; i < feature_size * CHAR_BIT; ++i)
364   Записывает в indices[i] значение (int)i
365 Ветка препроцессора — #ifndef OPENCV_FLANN_USE_STD_RAND
366   Вызывает cv::randShuffle(indices)
367   Ветка препроцессора — #else
368     Вызывает std::random_shuffle(indices.begin(), indices.end())
372 Цикл — for (unsigned int i = 0; i < key_size_; ++i)
373   Объявляет — size_t index = indices[i];
376   Объявляет — size_t divisor = CHAR_BIT * sizeof(size_t);
377   Объявляет — size_t idx = index / divisor;
378   Обновляет mask_[idx] операцией |= с size_t(1) << (index % divisor)
382 Ветка препроцессора — #if 0
384   Объявляет — size_t bcount = 0;
385   Вложенное определение — BOOST_FOREACH(size_t mask_block, mask_){
390   Операция — out << "bit count : " << std::dec << bcount << std::endl
391   Операция — out << "mask size : " << mask_.size() << std::endl
392   Возвращает out
```

<a id="sym-712758"></a>

## cvflann::lsh::LshTable::getKey

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/lsh_table.h, строка 401 · function

```
size_t cvflann::lsh::LshTable::getKey(const unsigned char * feature) const
```

AST · строки 401–442

```
406 Объявляет — const size_t* feature_block_ptr = reinterpret_cast<const size_t*> ((const void*)feature);
411 Объявляет — size_t subsignature = 0;
412 Объявляет — size_t bit_index = 1;
414 Цикл — for (unsigned i = 0; i < feature_size_; i += sizeof(size_t))
416   Объявляет — size_t feature_block;
417   Если (i <= feature_size_ - sizeof(size_t))
419     Записывает в feature_block значение *feature_block_ptr
421   Иначе
423     Объявляет — size_t tmp = 0;
424     Вызывает memcpy(&tmp, feature_block_ptr, feature_size_ - i)
425     Записывает в feature_block значение tmp
427   Объявляет — size_t mask_block = mask_[i / sizeof(size_t)];
428   Цикл с условием — while (mask_block)
430     Объявляет — size_t lowest_bit = mask_block & (-(ptrdiff_t)mask_block);
432     Обновляет subsignature операцией += с (feature_block & lowest_bit) ? bit_index : 0
434     Обновляет mask_block операцией ^= с lowest_bit
436     Обновляет bit_index операцией <<= с 1
439   Операция — ++feature_block_ptr
441 Возвращает subsignature
```

<a id="sym-712759"></a>

## cvflann::lsh::LshTable::getStats

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/lsh_table.h, строка 445 · function

```
LshStats cvflann::lsh::LshTable::getStats() const
```

AST · строки 445–511

```
447 Объявляет — LshStats stats;
448 Записывает в stats.bucket_size_mean_ значение 0
449 Если ((buckets_speed_.empty()) && (buckets_space_.empty()))
450   Записывает в stats.n_buckets_ значение 0
451   Записывает в stats.bucket_size_median_ значение 0
452   Записывает в stats.bucket_size_min_ значение 0
453   Записывает в stats.bucket_size_max_ значение 0
454   Возвращает stats
457 Если (!buckets_speed_.empty())
458   Цикл — for (BucketsSpeed::const_iterator pbucket = buckets_speed_.begin(); pbucket != buckets_speed_.end(); ++pbucket)
459     Вызывает stats.bucket_sizes_.push_back((lsh::FeatureIndex)pbucket->size())
460     Обновляет stats.bucket_size_mean_ операцией += с pbucket->size()
462   Обновляет stats.bucket_size_mean_ операцией /= с buckets_speed_.size()
463   Записывает в stats.n_buckets_ значение buckets_speed_.size()
465 Иначе
466   Цикл — for (BucketsSpace::const_iterator x = buckets_space_.begin(); x != buckets_space_.end(); ++x)
467     Вызывает stats.bucket_sizes_.push_back((lsh::FeatureIndex)x->second.size())
468     Обновляет stats.bucket_size_mean_ операцией += с x->second.size()
470   Обновляет stats.bucket_size_mean_ операцией /= с buckets_space_.size()
471   Записывает в stats.n_buckets_ значение buckets_space_.size()
474 Вызывает std::sort(stats.bucket_sizes_.begin(), stats.bucket_sizes_.end())
479 Записывает в stats.bucket_size_median_ значение stats.bucket_sizes_[stats.bucket_sizes_.size() / 2]
480 Записывает в stats.bucket_size_min_ значение stats.bucket_sizes_.front()
481 Записывает в stats.bucket_size_max_ значение stats.bucket_sizes_.back()
489 Объявляет — unsigned int bin_start = 0;
490 Объявляет — unsigned int bin_end = 20;
491 Объявляет — bool is_new_bin = true;
492 Цикл — for (std::vector<unsigned int>::iterator iterator = stats.bucket_sizes_.begin(), end = stats.bucket_sizes_.end(); iterator != end; )
494   Если (*iterator < bin_end)
495     Если (is_new_bin)
496       Вызывает stats.size_histogram_.push_back(std::vector<unsigned int>(3, 0))
497       Записывает в stats.size_histogram_.back()[0] значение bin_start
498       Записывает в stats.size_histogram_.back()[1] значение bin_end - 1
499       Записывает в is_new_bin значение false
501     Операция — ++stats.size_histogram_.back()[2]
502     Операция — ++iterator
504   Иначе
505     Обновляет bin_start операцией += с 20
506     Обновляет bin_end операцией += с 20
507     Записывает в is_new_bin значение true
510 Возвращает stats
```

<a id="sym-712760"></a>

## cvflann::Matrix::Matrix

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/matrix.h, строка 56 · function

```
cvflann::Matrix::Matrix()
```

AST · строки 56–58

```
56 Инициализирует — : rows(0), cols(0), stride(0), data(NULL)
57 Пустое тело функции.
```

<a id="sym-712761"></a>

## cvflann::Matrix::Matrix

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/matrix.h, строка 60 · function

```
cvflann::Matrix::Matrix(T * data_,size_t rows_,size_t cols_,size_t stride_=0)
```

AST · строки 60–64

```
60 Инициализирует — : rows(rows_), cols(cols_), stride(stride_), data(data_)
63 Если (stride==0)
63   Записывает в stride значение cols
```

<a id="sym-712762"></a>

## cvflann::Matrix::free

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/matrix.h, строка 69 · function

```
CV_DEPRECATED void cvflann::Matrix::free()
```

AST · строки 69–75

```
71 Вызывает fprintf(stderr, "The cvflann::Matrix<T>::free() method is deprecated " "and it does not do any memory deallocation any more.  You are" "responsible for deallocating the matrix memory (by doing" "'delete[] matrix.data' for example)")
```

<a id="sym-712763"></a>

## cvflann::Matrix::operator []

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/matrix.h, строка 80 · function

```
T * cvflann::Matrix::operator [](size_t index) const
```

AST · строки 80–83

```
82 Возвращает data+index*stride
```

<a id="sym-712764"></a>

## cvflann::UntypedMatrix::UntypedMatrix

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/matrix.h, строка 95 · function

```
cvflann::UntypedMatrix::UntypedMatrix(void * data_,long rows_,long cols_)
```

AST · строки 95–98

```
95 Инициализирует — : rows(rows_), cols(cols_), data(data_)
97 Пустое тело функции.
```

<a id="sym-712765"></a>

## cvflann::UntypedMatrix::~UntypedMatrix

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/matrix.h, строка 100 · function

```
cvflann::UntypedMatrix::~UntypedMatrix()
```

AST · строки 100–102

```
101 Пустое тело функции.
```

<a id="sym-712766"></a>

## cvflann::UntypedMatrix::as

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/matrix.h, строка 106 · function

```
Matrix<T> cvflann::UntypedMatrix::as()
```

AST · строки 106–109

```
108 Возвращает Matrix<T>((T*)data, rows, cols)
```

<a id="sym-712767"></a>

## cv::flann::IndexParams::IndexParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/miniflann.hpp, строка 73 · prototype

```
cv::flann::IndexParams::IndexParams()
```

Вхождение вызова · строки 73–73

```
73 В теле другой функции вызывается IndexParams(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-712768"></a>

## cv::flann::IndexParams::~IndexParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/miniflann.hpp, строка 74 · prototype

```
cv::flann::IndexParams::~IndexParams()
```

Реализация для этой записи пока не установлена.

<a id="sym-712769"></a>

## cv::flann::IndexParams::getString

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/miniflann.hpp, строка 76 · prototype

```
String cv::flann::IndexParams::getString(const String & key,const String & defaultVal=String ()) const
```

Реализация для этой записи пока не установлена.

<a id="sym-712770"></a>

## cv::flann::IndexParams::getInt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/miniflann.hpp, строка 77 · prototype

```
int cv::flann::IndexParams::getInt(const String & key,int defaultVal=-1) const
```

Реализация для этой записи пока не установлена.

<a id="sym-712771"></a>

## cv::flann::IndexParams::getDouble

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/miniflann.hpp, строка 78 · prototype

```
double cv::flann::IndexParams::getDouble(const String & key,double defaultVal=-1) const
```

Реализация для этой записи пока не установлена.

<a id="sym-712772"></a>

## cv::flann::IndexParams::setString

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/miniflann.hpp, строка 80 · prototype

```
void cv::flann::IndexParams::setString(const String & key,const String & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-712773"></a>

## cv::flann::IndexParams::setInt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/miniflann.hpp, строка 81 · prototype

```
void cv::flann::IndexParams::setInt(const String & key,int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-712774"></a>

## cv::flann::IndexParams::setDouble

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/miniflann.hpp, строка 82 · prototype

```
void cv::flann::IndexParams::setDouble(const String & key,double value)
```

Реализация для этой записи пока не установлена.

<a id="sym-712775"></a>

## cv::flann::IndexParams::setFloat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/miniflann.hpp, строка 83 · prototype

```
void cv::flann::IndexParams::setFloat(const String & key,float value)
```

Реализация для этой записи пока не установлена.

<a id="sym-712776"></a>

## cv::flann::IndexParams::setBool

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/miniflann.hpp, строка 84 · prototype

```
void cv::flann::IndexParams::setBool(const String & key,bool value)
```

Реализация для этой записи пока не установлена.

<a id="sym-712777"></a>

## cv::flann::IndexParams::setAlgorithm

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/miniflann.hpp, строка 85 · prototype

```
void cv::flann::IndexParams::setAlgorithm(int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-712778"></a>

## cv::flann::IndexParams::getAll

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/miniflann.hpp, строка 88 · prototype

```
void cv::flann::IndexParams::getAll(std::vector<String> & names,std::vector<FlannIndexType> & types,std::vector<String> & strValues,std::vector<double> & numValues) const
```

Комментарий исходника

```
FIXIT: replace by void write(FileStorage& fs) const + read()
```

<a id="sym-712779"></a>

## cv::flann::IndexParams::IndexParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/miniflann.hpp, строка 96 · prototype

```
cv::flann::IndexParams::IndexParams(const IndexParams &)
```

Вхождение вызова · строки 96–96

```
96 В теле другой функции вызывается IndexParams(const IndexParams &). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-712780"></a>

## cv::flann::IndexParams::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/miniflann.hpp, строка 97 · prototype

```
IndexParams & cv::flann::IndexParams::operator =(const IndexParams &)
```

Реализация для этой записи пока не установлена.

<a id="sym-712781"></a>

## cv::flann::KDTreeIndexParams::KDTreeIndexParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/miniflann.hpp, строка 102 · prototype

```
cv::flann::KDTreeIndexParams::KDTreeIndexParams(int trees=4)
```

Реализация для этой записи пока не установлена.

<a id="sym-712782"></a>

## cv::flann::LinearIndexParams::LinearIndexParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/miniflann.hpp, строка 107 · prototype

```
cv::flann::LinearIndexParams::LinearIndexParams()
```

Вхождение вызова · строки 107–107

```
107 В теле другой функции вызывается LinearIndexParams(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-712783"></a>

## cv::flann::CompositeIndexParams::CompositeIndexParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/miniflann.hpp, строка 112 · prototype

```
cv::flann::CompositeIndexParams::CompositeIndexParams(int trees=4,int branching=32,int iterations=11,cvflann::flann_centers_init_t centers_init=cvflann::FLANN_CENTERS_RANDOM,float cb_index=0.2f)
```

Реализация для этой записи пока не установлена.

<a id="sym-712784"></a>

## cv::flann::AutotunedIndexParams::AutotunedIndexParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/miniflann.hpp, строка 118 · prototype

```
cv::flann::AutotunedIndexParams::AutotunedIndexParams(float target_precision=0.8f,float build_weight=0.01f,float memory_weight=0,float sample_fraction=0.1f)
```

Реализация для этой записи пока не установлена.

<a id="sym-712785"></a>

## cv::flann::HierarchicalClusteringIndexParams::HierarchicalClusteringIndexParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/miniflann.hpp, строка 124 · prototype

```
cv::flann::HierarchicalClusteringIndexParams::HierarchicalClusteringIndexParams(int branching=32,cvflann::flann_centers_init_t centers_init=cvflann::FLANN_CENTERS_RANDOM,int trees=4,int leaf_size=100)
```

Реализация для этой записи пока не установлена.

<a id="sym-712786"></a>

## cv::flann::KMeansIndexParams::KMeansIndexParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/miniflann.hpp, строка 130 · prototype

```
cv::flann::KMeansIndexParams::KMeansIndexParams(int branching=32,int iterations=11,cvflann::flann_centers_init_t centers_init=cvflann::FLANN_CENTERS_RANDOM,float cb_index=0.2f)
```

Реализация для этой записи пока не установлена.

<a id="sym-712787"></a>

## cv::flann::LshIndexParams::LshIndexParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/miniflann.hpp, строка 136 · prototype

```
cv::flann::LshIndexParams::LshIndexParams(int table_number,int key_size,int multi_probe_level)
```

Реализация для этой записи пока не установлена.

<a id="sym-712788"></a>

## cv::flann::SavedIndexParams::SavedIndexParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/miniflann.hpp, строка 141 · prototype

```
cv::flann::SavedIndexParams::SavedIndexParams(const String & filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-712789"></a>

## cv::flann::SearchParams::SearchParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/miniflann.hpp, строка 146 · prototype

```
cv::flann::SearchParams::SearchParams(int checks,float eps,bool sorted,bool explore_all_trees)
```

Реализация для этой записи пока не установлена.

<a id="sym-712790"></a>

## cv::flann::SearchParams::SearchParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/miniflann.hpp, строка 147 · prototype

```
cv::flann::SearchParams::SearchParams(int checks=32,float eps=0,bool sorted=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-712791"></a>

## cv::flann::Index::Index

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/miniflann.hpp, строка 153 · prototype

```
CV_WRAP cv::flann::Index::Index()
```

Реализация для этой записи пока не установлена.

<a id="sym-712792"></a>

## cv::flann::Index::Index

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/miniflann.hpp, строка 154 · prototype

```
CV_WRAP cv::flann::Index::Index(InputArray features,const IndexParams & params,cvflann::flann_distance_t distType=cvflann::FLANN_DIST_L2)
```

Реализация для этой записи пока не установлена.

<a id="sym-712793"></a>

## cv::flann::Index::~Index

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/miniflann.hpp, строка 155 · prototype

```
cv::flann::Index::~Index()
```

Реализация для этой записи пока не установлена.

<a id="sym-712794"></a>

## cv::flann::Index::build

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/miniflann.hpp, строка 157 · prototype

```
CV_WRAP void cv::flann::Index::build(InputArray features,const IndexParams & params,cvflann::flann_distance_t distType=cvflann::FLANN_DIST_L2)
```

Реализация для этой записи пока не установлена.

<a id="sym-712795"></a>

## cv::flann::Index::knnSearch

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/miniflann.hpp, строка 158 · prototype

```
CV_WRAP void cv::flann::Index::knnSearch(InputArray query,OutputArray indices,OutputArray dists,int knn,const SearchParams & params=SearchParams ())
```

Реализация для этой записи пока не установлена.

<a id="sym-712796"></a>

## cv::flann::Index::radiusSearch

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/miniflann.hpp, строка 161 · prototype

```
CV_WRAP int cv::flann::Index::radiusSearch(InputArray query,OutputArray indices,OutputArray dists,double radius,int maxResults,const SearchParams & params=SearchParams ())
```

Реализация для этой записи пока не установлена.

<a id="sym-712797"></a>

## cv::flann::Index::save

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/miniflann.hpp, строка 165 · prototype

```
CV_WRAP void cv::flann::Index::save(const String & filename) const
```

Реализация для этой записи пока не установлена.

<a id="sym-712798"></a>

## cv::flann::Index::load

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/miniflann.hpp, строка 166 · prototype

```
CV_WRAP bool cv::flann::Index::load(InputArray features,const String & filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-712799"></a>

## cv::flann::Index::release

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/miniflann.hpp, строка 167 · prototype

```
CV_WRAP void cv::flann::Index::release()
```

Реализация для этой записи пока не установлена.

<a id="sym-712800"></a>

## cv::flann::Index::getDistance

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/miniflann.hpp, строка 168 · prototype

```
CV_WRAP cvflann::flann_distance_t cv::flann::Index::getDistance() const
```

Реализация для этой записи пока не установлена.

<a id="sym-712801"></a>

## cv::flann::Index::getAlgorithm

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/miniflann.hpp, строка 169 · prototype

```
CV_WRAP cvflann::flann_algorithm_t cv::flann::Index::getAlgorithm() const
```

Реализация для этой записи пока не установлена.

<a id="sym-712802"></a>

## cv::flann::Index::load_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/miniflann.hpp, строка 172 · prototype

```
bool cv::flann::Index::load_(const String & filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-712803"></a>

## cvflann::NNIndex::~NNIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/nn_index.h, строка 54 · function

```
cvflann::NNIndex::~NNIndex()
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-712804"></a>

## cvflann::NNIndex::buildIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/nn_index.h, строка 59 · prototype

```
void cvflann::NNIndex::buildIndex()
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712805"></a>

## cvflann::NNIndex::knnSearch

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/nn_index.h, строка 69 · function

```
void cvflann::NNIndex::knnSearch(const Matrix<ElementType> & queries,Matrix<int> & indices,Matrix<DistanceType> & dists,int knn,const SearchParams & params)
```

AST · строки 69–92

```
71 Вызывает CV_Assert(queries.cols == veclen())
72 Вызывает CV_Assert(indices.rows >= queries.rows)
73 Вызывает CV_Assert(dists.rows >= queries.rows)
74 Вызывает CV_Assert(int(indices.cols) >= knn)
75 Вызывает CV_Assert(int(dists.cols) >= knn)
77 Ветка препроцессора — #if 0
78   Объявляет — KNNResultSet<DistanceType> resultSet(knn);
79   Цикл — for (size_t i = 0; i < queries.rows; i++)
80     Вызывает resultSet.init(indices[i], dists[i])
81     Вызывает findNeighbors(resultSet, queries[i], params)
83   Ветка препроцессора — #else
84     Объявляет — KNNUniqueResultSet<DistanceType> resultSet(knn);
85     Цикл — for (size_t i = 0; i < queries.rows; i++)
86       Вызывает resultSet.clear()
87       Вызывает findNeighbors(resultSet, queries[i], params)
88       Если (get_param(params,"sorted",true))
88         Вызывает resultSet.sortAndCopy(indices[i], dists[i], knn)
89       Иначе
89         Вызывает resultSet.copy(indices[i], dists[i], knn)
```

<a id="sym-712806"></a>

## cvflann::NNIndex::radiusSearch

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/nn_index.h, строка 103 · function

```
int cvflann::NNIndex::radiusSearch(const Matrix<ElementType> & query,Matrix<int> & indices,Matrix<DistanceType> & dists,float radius,const SearchParams & params)
```

AST · строки 103–130

```
105 Если (query.rows != 1)
106   Вызывает fprintf(stderr, "I can only search one feature at a time for range search\n")
107   Возвращает -1
109 Вызывает CV_Assert(query.cols == veclen())
110 Вызывает CV_Assert(indices.cols == dists.cols)
112 Объявляет — int n = 0;
113 Объявляет — int* indices_ptr = NULL;
114 Объявляет — DistanceType* dists_ptr = NULL;
115 Если (indices.cols > 0)
116   Записывает в n значение (int)indices.cols
117   Записывает в indices_ptr значение indices[0]
118   Записывает в dists_ptr значение dists[0]
121 Объявляет — RadiusUniqueResultSet<DistanceType> resultSet((DistanceType)radius);
122 Вызывает resultSet.clear()
123 Вызывает findNeighbors(resultSet, query[0], params)
124 Если (n>0)
125   Если (get_param(params,"sorted",true))
125     Вызывает resultSet.sortAndCopy(indices_ptr, dists_ptr, n)
126   Иначе
126     Вызывает resultSet.copy(indices_ptr, dists_ptr, n)
129 Возвращает (int)resultSet.size()
```

<a id="sym-712807"></a>

## cvflann::NNIndex::saveIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/nn_index.h, строка 136 · prototype

```
void cvflann::NNIndex::saveIndex(FILE * stream)
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712808"></a>

## cvflann::NNIndex::loadIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/nn_index.h, строка 142 · prototype

```
void cvflann::NNIndex::loadIndex(FILE * stream)
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712809"></a>

## cvflann::NNIndex::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/nn_index.h, строка 147 · prototype

```
size_t cvflann::NNIndex::size() const
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712810"></a>

## cvflann::NNIndex::veclen

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/nn_index.h, строка 152 · prototype

```
size_t cvflann::NNIndex::veclen() const
```

Явное объявление · строки 152–152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712811"></a>

## cvflann::NNIndex::usedMemory

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/nn_index.h, строка 157 · prototype

```
int cvflann::NNIndex::usedMemory() const
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712812"></a>

## cvflann::NNIndex::getType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/nn_index.h, строка 162 · prototype

```
flann_algorithm_t cvflann::NNIndex::getType() const
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712813"></a>

## cvflann::NNIndex::getParameters

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/nn_index.h, строка 167 · prototype

```
IndexParams cvflann::NNIndex::getParameters() const
```

Явное объявление · строки 167–167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712814"></a>

## cvflann::NNIndex::findNeighbors

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/nn_index.h, строка 173 · prototype

```
void cvflann::NNIndex::findNeighbors(ResultSet<DistanceType> & result,const ElementType * vec,const SearchParams & searchParams)
```

Явное объявление · строки 173–173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712815"></a>

## cvflann::ObjectFactory::ObjectFactory

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/object_factory.h, строка 54 · function

```
cvflann::ObjectFactory::ObjectFactory()
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-712816"></a>

## cvflann::ObjectFactory::subscribe

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/object_factory.h, строка 58 · function

```
bool cvflann::ObjectFactory::subscribe(UniqueIdType id,ObjectCreator creator)
```

AST · строки 58–64

```
60 Если (object_registry.find(id) != object_registry.end())
60   Возвращает false
62 Записывает в object_registry[id] значение creator
63 Возвращает true
```

<a id="sym-712817"></a>

## cvflann::ObjectFactory::unregister

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/object_factory.h, строка 66 · function

```
bool cvflann::ObjectFactory::unregister(UniqueIdType id)
```

AST · строки 66–69

```
68 Возвращает object_registry.erase(id) == 1
```

<a id="sym-712818"></a>

## cvflann::ObjectFactory::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/object_factory.h, строка 71 · function

```
ObjectCreator cvflann::ObjectFactory::create(UniqueIdType id)
```

AST · строки 71–80

```
73 Объявляет — typename ObjectRegistry::const_iterator iter = object_registry.find(id);
75 Если (iter == object_registry.end())
76   Выбрасывает исключение — throw CreatorNotFound();
79 Возвращает iter->second
```

<a id="sym-712819"></a>

## cvflann::ObjectFactory::instance

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/object_factory.h, строка 82 · function

```
ThisClass & cvflann::ObjectFactory::instance()
```

Границы Ctags · строки 82–86

```
84 Объявляет — static ThisClass the_factory;
85 Возвращает the_factory
```

<a id="sym-712820"></a>

## cvflann::SearchParams::SearchParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/params.h, строка 48 · function

```
cvflann::SearchParams::SearchParams(int checks=32,float eps=0,bool sorted=true)
```

Передаёт управление init с аргументами checks, eps, sorted, false. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает init(checks, eps, sorted, false)
```

<a id="sym-712821"></a>

## cvflann::SearchParams::SearchParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/params.h, строка 53 · function

```
cvflann::SearchParams::SearchParams(int checks,float eps,bool sorted,bool explore_all_trees)
```

Передаёт управление init с аргументами checks, eps, sorted, explore_all_trees. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает init(checks, eps, sorted, explore_all_trees)
```

<a id="sym-712822"></a>

## cvflann::SearchParams::init

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/params.h, строка 58 · function

```
void cvflann::SearchParams::init(int checks=32,float eps=0,bool sorted=true,bool explore_all_trees=false)
```

AST · строки 58–70

```
61 Записывает в (*this)["checks"] значение checks
63 Записывает в (*this)["eps"] значение eps
65 Записывает в (*this)["sorted"] значение sorted
69 Записывает в (*this)["explore_all_trees"] значение explore_all_trees
```

<a id="sym-712823"></a>

## cvflann::get_param

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/params.h, строка 75 · function

```
T cvflann::get_param(const IndexParams & params,cv::String name,const T & default_value)
```

AST · строки 75–84

```
77 Объявляет — IndexParams::const_iterator it = params.find(name);
78 Если (it != params.end())
79   Возвращает it->second.cast<T>()
81 Иначе
82   Возвращает default_value
```

<a id="sym-712824"></a>

## cvflann::get_param

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/params.h, строка 87 · function

```
T cvflann::get_param(const IndexParams & params,cv::String name)
```

AST · строки 87–96

```
89 Объявляет — IndexParams::const_iterator it = params.find(name);
90 Если (it != params.end())
91   Возвращает it->second.cast<T>()
93 Иначе
94   Вызывает FLANN_THROW(cv::Error::StsBadArg, cv::String("Missing parameter '")+name+cv::String("' in the parameters given"))
```

<a id="sym-712825"></a>

## cvflann::print_params

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/params.h, строка 98 · function

```
void cvflann::print_params(const IndexParams & params,std::ostream & stream)
```

AST · строки 98–105

```
100 Объявляет — IndexParams::const_iterator it;
102 Цикл — for(it=params.begin(); it!=params.end(); ++it)
103   Операция — stream << it->first << " : " << it->second << std::endl
```

<a id="sym-712826"></a>

## cvflann::print_params

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/params.h, строка 107 · function

```
void cvflann::print_params(const IndexParams & params)
```

Передаёт управление print_params с аргументами params, std::cout. Сам вызов записан как отдельная инструкция.

AST · строки 107–110

```
109 Вызывает print_params(params, std::cout)
```

<a id="sym-712827"></a>

## cvflann::rand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/random.h, строка 43 · function

```
int cvflann::rand()
```

AST · строки 43–55

```
45 Ветка препроцессора — #ifndef OPENCV_FLANN_USE_STD_RAND
46   Ветка препроцессора — # if INT_MAX == RAND_MAX
47     Объявляет — int v = cv::theRNG().next() & INT_MAX;
48     Ветка препроцессора — # else
49       Объявляет — int v = cv::theRNG().uniform(0, RAND_MAX + 1);
51   Ветка препроцессора — #else
52     Объявляет — int v = std::rand();
54 Возвращает v
```

<a id="sym-712828"></a>

## cvflann::seed_random

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/random.h, строка 61 · function

```
void cvflann::seed_random(unsigned int seed)
```

AST · строки 61–68

```
63 Ветка препроцессора — #ifndef OPENCV_FLANN_USE_STD_RAND
64   Записывает в cv::theRNG() значение cv::RNG(seed)
65   Ветка препроцессора — #else
66     Вызывает std::srand(seed)
```

<a id="sym-712829"></a>

## cvflann::rand_double

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/random.h, строка 79 · function

```
double cvflann::rand_double(double high=1.0,double low=0)
```

AST · строки 79–82

```
81 Возвращает low + ((high-low) * (rand() / (RAND_MAX + 1.0)))
```

<a id="sym-712830"></a>

## cvflann::rand_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/random.h, строка 90 · function

```
int cvflann::rand_int(int high=RAND_MAX,int low=0)
```

AST · строки 90–93

```
92 Возвращает low + (int) ( double(high-low) * (rand() / (RAND_MAX + 1.0)))
```

<a id="sym-712831"></a>

## cvflann::UniqueRandom::UniqueRandom

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/random.h, строка 111 · function

```
cvflann::UniqueRandom::UniqueRandom(int n)
```

Передаёт управление init с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 111–114

```
113 Вызывает init(n)
```

<a id="sym-712832"></a>

## cvflann::UniqueRandom::init

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/random.h, строка 120 · function

```
void cvflann::UniqueRandom::init(int n)
```

AST · строки 120–135

```
123 Вызывает vals_.resize(n)
124 Записывает в size_ значение n
125 Цикл — for (int i = 0; i < size_; ++i)
125   Записывает в vals_[i] значение i
128 Ветка препроцессора — #ifndef OPENCV_FLANN_USE_STD_RAND
129   Вызывает cv::randShuffle(vals_)
130   Ветка препроцессора — #else
131     Вызывает std::random_shuffle(vals_.begin(), vals_.end())
134 Записывает в counter_ значение 0
```

<a id="sym-712833"></a>

## cvflann::UniqueRandom::next

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/random.h, строка 142 · function

```
int cvflann::UniqueRandom::next()
```

AST · строки 142–150

```
144 Если (counter_ == size_)
145   Возвращает -1
147 Иначе
148   Возвращает vals_[counter_++]
```

<a id="sym-712834"></a>

## cvflann::BranchStruct::BranchStruct

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/result_set.h, строка 57 · function

```
cvflann::BranchStruct::BranchStruct()
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-712835"></a>

## cvflann::BranchStruct::BranchStruct

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/result_set.h, строка 58 · function

```
cvflann::BranchStruct::BranchStruct(const T & aNode,DistanceType dist)
```

AST · строки 58–58

```
58 Инициализирует — : node(aNode), mindist(dist)
58 Пустое тело функции.
```

<a id="sym-712836"></a>

## cvflann::BranchStruct::operator <

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/result_set.h, строка 60 · function

```
bool cvflann::BranchStruct::operator <(const BranchStruct<T,DistanceType> & rhs) const
```

Результат определяет оператор < для левого операнда mindist и правого операнда rhs.mindist.

AST · строки 60–63

```
62 Возвращает mindist<rhs.mindist
```

<a id="sym-712837"></a>

## cvflann::ResultSet::~ResultSet

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/result_set.h, строка 71 · function

```
cvflann::ResultSet::~ResultSet()
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-712838"></a>

## cvflann::ResultSet::full

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/result_set.h, строка 73 · prototype

```
bool cvflann::ResultSet::full() const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712839"></a>

## cvflann::ResultSet::addPoint

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/result_set.h, строка 75 · prototype

```
void cvflann::ResultSet::addPoint(DistanceType dist,int index)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712840"></a>

## cvflann::ResultSet::worstDist

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/result_set.h, строка 77 · prototype

```
DistanceType cvflann::ResultSet::worstDist() const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712841"></a>

## cvflann::KNNSimpleResultSet::KNNSimpleResultSet

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/result_set.h, строка 96 · function

```
cvflann::KNNSimpleResultSet::KNNSimpleResultSet(int capacity_)
```

AST · строки 96–98

```
96 Инициализирует — : capacity(capacity_), count(0)
97 Пустое тело функции.
```

<a id="sym-712842"></a>

## cvflann::KNNSimpleResultSet::init

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/result_set.h, строка 100 · function

```
void cvflann::KNNSimpleResultSet::init(int * indices_,DistanceType * dists_)
```

AST · строки 100–107

```
102 Записывает в indices значение indices_
103 Записывает в dists значение dists_
104 Записывает в count значение 0
105 Записывает в worst_distance_ значение (std::numeric_limits<DistanceType>::max)()
106 Записывает в dists[capacity-1] значение worst_distance_
```

<a id="sym-712843"></a>

## cvflann::KNNSimpleResultSet::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/result_set.h, строка 109 · function

```
size_t cvflann::KNNSimpleResultSet::size() const
```

AST · строки 109–112

```
111 Возвращает count
```

<a id="sym-712844"></a>

## cvflann::KNNSimpleResultSet::full

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/result_set.h, строка 114 · function

```
bool cvflann::KNNSimpleResultSet::full() const
```

Результат определяет оператор == для левого операнда count и правого операнда capacity.

AST · строки 114–117

```
116 Возвращает count == capacity
```

<a id="sym-712845"></a>

## cvflann::KNNSimpleResultSet::addPoint

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/result_set.h, строка 120 · function

```
void cvflann::KNNSimpleResultSet::addPoint(DistanceType dist,int index)
```

AST с фрагментами · строки 120–142

```
122 Если (dist >= worst_distance_)
122   Завершает вызов без значения
123 Объявляет — int i;
124 Цикл — for (i=count; i>0; --i)
125   Ветка препроцессора — #ifdef FLANN_FIRST_MATCH
126     Если ( (dists[i-1]>dist) || ((dist==dists[i-1])&&(indices[i-1]>index)) )
128       Если (dists[i-1]>dist)
128         Операция — 
131   Если (i<capacity)
132     Записывает в dists[i] значение dists[i-1]
133     Записывает в indices[i] значение indices[i-1]
136   Объявляет — else break;
138 Если (count < capacity)
138   Операция — ++count
139 Записывает в dists[i] значение dist
140 Записывает в indices[i] значение index
141 Записывает в worst_distance_ значение dists[capacity-1]
```

<a id="sym-712846"></a>

## cvflann::KNNSimpleResultSet::worstDist

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/result_set.h, строка 144 · function

```
DistanceType cvflann::KNNSimpleResultSet::worstDist() const
```

AST · строки 144–147

```
146 Возвращает worst_distance_
```

<a id="sym-712847"></a>

## cvflann::KNNResultSet::KNNResultSet

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/result_set.h, строка 163 · function

```
cvflann::KNNResultSet::KNNResultSet(int capacity_)
```

AST · строки 163–166

```
164 Инициализирует — : indices(NULL), dists(NULL), capacity(capacity_), count(0), worst_distance_(0)
165 Пустое тело функции.
```

<a id="sym-712848"></a>

## cvflann::KNNResultSet::init

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/result_set.h, строка 168 · function

```
void cvflann::KNNResultSet::init(int * indices_,DistanceType * dists_)
```

AST · строки 168–175

```
170 Записывает в indices значение indices_
171 Записывает в dists значение dists_
172 Записывает в count значение 0
173 Записывает в worst_distance_ значение (std::numeric_limits<DistanceType>::max)()
174 Записывает в dists[capacity-1] значение worst_distance_
```

<a id="sym-712849"></a>

## cvflann::KNNResultSet::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/result_set.h, строка 177 · function

```
size_t cvflann::KNNResultSet::size() const
```

AST · строки 177–180

```
179 Возвращает count
```

<a id="sym-712850"></a>

## cvflann::KNNResultSet::full

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/result_set.h, строка 182 · function

```
bool cvflann::KNNResultSet::full() const
```

Результат определяет оператор == для левого операнда count и правого операнда capacity.

AST · строки 182–185

```
184 Возвращает count == capacity
```

<a id="sym-712851"></a>

## cvflann::KNNResultSet::addPoint

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/result_set.h, строка 188 · function

```
void cvflann::KNNResultSet::addPoint(DistanceType dist,int index)
```

AST с фрагментами · строки 188–219

```
190 Вызывает CV_DbgAssert(indices)
191 Вызывает CV_DbgAssert(dists)
192 Если (dist >= worst_distance_)
192   Завершает вызов без значения
193 Объявляет — int i;
194 Цикл — for (i = count; i > 0; --i)
195   Ветка препроцессора — #ifdef FLANN_FIRST_MATCH
196     Если ( (dists[i-1]<=dist) && ((dist!=dists[i-1])||(indices[i-1]<=index)) )
198       Если (dists[i-1]<=dist)
198         Операция — 
202   Цикл — for (int j = i; dists[j] == dist && j--;)
203     Если (indices[j] == index)
204       Завершает вызов без значения
207   Выходит из ближайшего цикла или switch — break;
211 Если (count < capacity)
211   Операция — ++count
212 Цикл — for (int j = count-1; j > i; --j)
213   Записывает в dists[j] значение dists[j-1]
214   Записывает в indices[j] значение indices[j-1]
216 Записывает в dists[i] значение dist
217 Записывает в indices[i] значение index
218 Записывает в worst_distance_ значение dists[capacity-1]
```

<a id="sym-712852"></a>

## cvflann::KNNResultSet::worstDist

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/result_set.h, строка 221 · function

```
DistanceType cvflann::KNNResultSet::worstDist() const
```

AST · строки 221–224

```
223 Возвращает worst_distance_
```

<a id="sym-712853"></a>

## cvflann::RadiusResultSet::RadiusResultSet

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/result_set.h, строка 241 · function

```
cvflann::RadiusResultSet::RadiusResultSet(DistanceType radius_,int * indices_,DistanceType * dists_,int capacity_)
```

AST · строки 241–245

```
241 Инициализирует — : radius(radius_), indices(indices_), dists(dists_), capacity(capacity_)
244 Вызывает init()
```

<a id="sym-712854"></a>

## cvflann::RadiusResultSet::~RadiusResultSet

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/result_set.h, строка 247 · function

```
cvflann::RadiusResultSet::~RadiusResultSet()
```

AST · строки 247–249

```
248 Пустое тело функции.
```

<a id="sym-712855"></a>

## cvflann::RadiusResultSet::init

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/result_set.h, строка 251 · function

```
void cvflann::RadiusResultSet::init()
```

Выполняет присваивание count из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 251–254

```
253 Записывает в count значение 0
```

<a id="sym-712856"></a>

## cvflann::RadiusResultSet::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/result_set.h, строка 256 · function

```
size_t cvflann::RadiusResultSet::size() const
```

AST · строки 256–259

```
258 Возвращает count
```

<a id="sym-712857"></a>

## cvflann::RadiusResultSet::full

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/result_set.h, строка 261 · function

```
bool cvflann::RadiusResultSet::full() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 261–264

```
263 Возвращает true
```

<a id="sym-712858"></a>

## cvflann::RadiusResultSet::addPoint

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/result_set.h, строка 266 · function

```
void cvflann::RadiusResultSet::addPoint(DistanceType dist,int index)
```

AST · строки 266–275

```
268 Если (dist<radius)
269   Если ((capacity>0)&&(count < capacity))
270     Записывает в dists[count] значение dist
271     Записывает в indices[count] значение index
273   Операция — count++
```

<a id="sym-712859"></a>

## cvflann::RadiusResultSet::worstDist

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/result_set.h, строка 277 · function

```
DistanceType cvflann::RadiusResultSet::worstDist() const
```

AST · строки 277–280

```
279 Возвращает radius
```

<a id="sym-712860"></a>

## cvflann::UniqueResultSet::DistIndex::DistIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/result_set.h, строка 295 · function

```
cvflann::UniqueResultSet::DistIndex::DistIndex(DistanceType dist,unsigned int index)
```

AST · строки 295–298

```
295 Инициализирует — : dist_(dist), index_(index)
297 Пустое тело функции.
```

<a id="sym-712861"></a>

## cvflann::UniqueResultSet::DistIndex::operator <

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/result_set.h, строка 299 · function

```
bool cvflann::UniqueResultSet::DistIndex::operator <(const DistIndex dist_index) const
```

AST · строки 299–302

```
301 Возвращает (dist_ < dist_index.dist_) || ((dist_ == dist_index.dist_) && index_ < dist_index.index_)
```

<a id="sym-712862"></a>

## cvflann::UniqueResultSet::UniqueResultSet

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/result_set.h, строка 308 · function

```
cvflann::UniqueResultSet::UniqueResultSet()
```

AST · строки 308–311

```
308 Инициализирует — : is_full_(false), worst_distance_(std::numeric_limits<DistanceType>::max())
310 Пустое тело функции.
```

<a id="sym-712863"></a>

## cvflann::UniqueResultSet::full

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/result_set.h, строка 316 · function

```
bool cvflann::UniqueResultSet::full() const
```

AST · строки 316–319

```
318 Возвращает is_full_
```

<a id="sym-712864"></a>

## cvflann::UniqueResultSet::clear

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/result_set.h, строка 323 · prototype

```
void cvflann::UniqueResultSet::clear()
```

Явное объявление · строки 323–323

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-712865"></a>

## cvflann::UniqueResultSet::copy

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/result_set.h, строка 330 · function

```
void cvflann::UniqueResultSet::copy(int * indices,DistanceType * dist,int n_neighbors=-1) const
```

AST · строки 330–347

```
332 Если (n_neighbors < 0)
333   Цикл — for (typename std::set<DistIndex>::const_iterator dist_index = dist_indices_.begin(), dist_index_end = dist_indices_.end(); dist_index != dist_index_end; ++dist_index, ++indices, ++dist)
335     Записывает в *indices значение dist_index->index_
336     Записывает в *dist значение dist_index->dist_
339 Иначе
340   Объявляет — int i = 0;
341   Цикл — for (typename std::set<DistIndex>::const_iterator dist_index = dist_indices_.begin(), dist_index_end = dist_indices_.end(); (dist_index != dist_index_end) && (i < n_neighbors); ++dist_index, ++indices, ++dist, ++i)
343     Записывает в *indices значение dist_index->index_
344     Записывает в *dist значение dist_index->dist_
```

<a id="sym-712866"></a>

## cvflann::UniqueResultSet::sortAndCopy

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/result_set.h, строка 354 · function

```
void cvflann::UniqueResultSet::sortAndCopy(int * indices,DistanceType * dist,int n_neighbors=-1) const
```

Передаёт управление copy с аргументами indices, dist, n_neighbors. Сам вызов записан как отдельная инструкция.

AST · строки 354–357

```
356 Вызывает copy(indices, dist, n_neighbors)
```

<a id="sym-712867"></a>

## cvflann::UniqueResultSet::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/result_set.h, строка 362 · function

```
size_t cvflann::UniqueResultSet::size() const
```

Возвращает результат dist_indices_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 362–365

```
364 Возвращает dist_indices_.size()
```

<a id="sym-712868"></a>

## cvflann::UniqueResultSet::worstDist

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/result_set.h, строка 371 · function

```
DistanceType cvflann::UniqueResultSet::worstDist() const
```

AST · строки 371–374

```
373 Возвращает worst_distance_
```

<a id="sym-712869"></a>

## cvflann::KNNUniqueResultSet::KNNUniqueResultSet

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/result_set.h, строка 398 · function

```
cvflann::KNNUniqueResultSet::KNNUniqueResultSet(unsigned int capacity)
```

AST · строки 398–402

```
398 Инициализирует — : capacity_(capacity)
400 Записывает в this->is_full_ значение false
401 Вызывает this->clear()
```

<a id="sym-712870"></a>

## cvflann::KNNUniqueResultSet::addPoint

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/result_set.h, строка 408 · function

```
void cvflann::KNNUniqueResultSet::addPoint(DistanceType dist,int index)
```

AST · строки 408–424

```
411 Если (dist >= worst_distance_)
411   Завершает вызов без значения
412 Вызывает dist_indices_.insert(DistIndex(dist, index))
414 Если (is_full_)
415   Если (dist_indices_.size() > capacity_)
416     Вызывает dist_indices_.erase(*dist_indices_.rbegin())
417     Записывает в worst_distance_ значение dist_indices_.rbegin()->dist_
420 Иначе
420   Если (dist_indices_.size() == capacity_)
421     Записывает в is_full_ значение true
422     Записывает в worst_distance_ значение dist_indices_.rbegin()->dist_
```

<a id="sym-712871"></a>

## cvflann::KNNUniqueResultSet::clear

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/result_set.h, строка 428 · function

```
void cvflann::KNNUniqueResultSet::clear()
```

Границы Ctags · строки 428–433

```
430 Вызывает dist_indices_.clear()
431 Записывает в worst_distance_ значение std::numeric_limits<DistanceType>::max()
432 Записывает в is_full_ значение false
```

<a id="sym-712872"></a>

## cvflann::RadiusUniqueResultSet::RadiusUniqueResultSet

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/result_set.h, строка 457 · function

```
cvflann::RadiusUniqueResultSet::RadiusUniqueResultSet(DistanceType radius)
```

AST · строки 457–461

```
457 Инициализирует — : radius_(radius)
460 Записывает в is_full_ значение true
```

<a id="sym-712873"></a>

## cvflann::RadiusUniqueResultSet::addPoint

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/result_set.h, строка 467 · function

```
void cvflann::RadiusUniqueResultSet::addPoint(DistanceType dist,int index)
```

AST · строки 467–470

```
469 Если (dist <= radius_)
469   Вызывает dist_indices_.insert(DistIndex(dist, index))
```

<a id="sym-712874"></a>

## cvflann::RadiusUniqueResultSet::clear

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/result_set.h, строка 474 · function

```
void cvflann::RadiusUniqueResultSet::clear()
```

Передаёт управление dist_indices_.clear без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 474–477

```
476 Вызывает dist_indices_.clear()
```

<a id="sym-712875"></a>

## cvflann::RadiusUniqueResultSet::full

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/result_set.h, строка 483 · function

```
bool cvflann::RadiusUniqueResultSet::full() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 483–486

```
485 Возвращает true
```

<a id="sym-712876"></a>

## cvflann::RadiusUniqueResultSet::worstDist

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/result_set.h, строка 492 · function

```
DistanceType cvflann::RadiusUniqueResultSet::worstDist() const
```

AST · строки 492–495

```
494 Возвращает radius_
```

<a id="sym-712877"></a>

## cvflann::KNNRadiusUniqueResultSet::KNNRadiusUniqueResultSet

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/result_set.h, строка 517 · function

```
cvflann::KNNRadiusUniqueResultSet::KNNRadiusUniqueResultSet(unsigned int capacity,DistanceType radius)
```

AST · строки 517–523

```
519 Записывает в this->capacity_ значение capacity
520 Записывает в this->radius_ значение radius
521 Вызывает this->dist_indices_.reserve(capacity_)
522 Вызывает this->clear()
```

<a id="sym-712878"></a>

## cvflann::KNNRadiusUniqueResultSet::clear

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/result_set.h, строка 527 · function

```
void cvflann::KNNRadiusUniqueResultSet::clear()
```

AST · строки 527–532

```
529 Вызывает dist_indices_.clear()
530 Записывает в worst_distance_ значение radius_
531 Записывает в is_full_ значение false
```

<a id="sym-712879"></a>

## cvflann::random_sample

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/sampling.h, строка 42 · function

```
Matrix<T> cvflann::random_sample(Matrix<T> & srcMatrix,long size,bool remove=false)
```

AST · строки 42–62

```
44 Объявляет — Matrix<T> newSet(new T[size * srcMatrix.cols], size,srcMatrix.cols);
46 Объявляет — T* src,* dest;
47 Цикл — for (long i=0; i<size; ++i)
48   Объявляет — long r = rand_int((int)(srcMatrix.rows-i));
49   Записывает в dest значение newSet[i]
50   Записывает в src значение srcMatrix[r]
51   Вызывает std::copy(src, src+srcMatrix.cols, dest)
52   Если (remove)
53     Записывает в src значение srcMatrix[srcMatrix.rows-i-1]
54     Записывает в dest значение srcMatrix[r]
55     Вызывает std::copy(src, src+srcMatrix.cols, dest)
58 Если (remove)
59   Обновляет srcMatrix.rows операцией -= с size
61 Возвращает newSet
```

<a id="sym-712880"></a>

## cvflann::random_sample

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/sampling.h, строка 65 · function

```
Matrix<T> cvflann::random_sample(const Matrix<T> & srcMatrix,size_t size)
```

AST · строки 65–78

```
67 Объявляет — UniqueRandom rand((int)srcMatrix.rows);
68 Объявляет — Matrix<T> newSet(new T[size * srcMatrix.cols], size,srcMatrix.cols);
70 Объявляет — T* src,* dest;
71 Цикл — for (size_t i=0; i<size; ++i)
72   Объявляет — long r = rand.next();
73   Записывает в dest значение newSet[i]
74   Записывает в src значение srcMatrix[r]
75   Вызывает std::copy(src, src+srcMatrix.cols, dest)
77 Возвращает newSet
```

<a id="sym-712881"></a>

## cvflann::Datatype::type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/saving.h, строка 51 · function

```
flann_datatype_t cvflann::Datatype::type()
```

AST · строки 51–51

```
51 Возвращает FLANN_INT8
```

<a id="sym-712882"></a>

## cvflann::Datatype::type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/saving.h, строка 53 · function

```
flann_datatype_t cvflann::Datatype::type()
```

AST · строки 53–53

```
53 Возвращает FLANN_INT16
```

<a id="sym-712883"></a>

## cvflann::Datatype::type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/saving.h, строка 55 · function

```
flann_datatype_t cvflann::Datatype::type()
```

AST · строки 55–55

```
55 Возвращает FLANN_INT32
```

<a id="sym-712884"></a>

## cvflann::Datatype::type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/saving.h, строка 57 · function

```
flann_datatype_t cvflann::Datatype::type()
```

AST · строки 57–57

```
57 Возвращает FLANN_UINT8
```

<a id="sym-712885"></a>

## cvflann::Datatype::type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/saving.h, строка 59 · function

```
flann_datatype_t cvflann::Datatype::type()
```

AST · строки 59–59

```
59 Возвращает FLANN_UINT16
```

<a id="sym-712886"></a>

## cvflann::Datatype::type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/saving.h, строка 61 · function

```
flann_datatype_t cvflann::Datatype::type()
```

AST · строки 61–61

```
61 Возвращает FLANN_UINT32
```

<a id="sym-712887"></a>

## cvflann::Datatype::type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/saving.h, строка 63 · function

```
flann_datatype_t cvflann::Datatype::type()
```

AST · строки 63–63

```
63 Возвращает FLANN_FLOAT32
```

<a id="sym-712888"></a>

## cvflann::Datatype::type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/saving.h, строка 65 · function

```
flann_datatype_t cvflann::Datatype::type()
```

AST · строки 65–65

```
65 Возвращает FLANN_FLOAT64
```

<a id="sym-712889"></a>

## cvflann::save_header

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/saving.h, строка 88 · function

```
void cvflann::save_header(FILE * stream,const NNIndex<Distance> & index)
```

AST · строки 88–101

```
90 Объявляет — IndexHeader header;
91 Вызывает memset(header.signature, 0, sizeof(header.signature))
92 Вызывает strcpy(header.signature, FLANN_SIGNATURE_)
93 Вызывает memset(header.version, 0, sizeof(header.version))
94 Вызывает strcpy(header.version, FLANN_VERSION_)
95 Записывает в header.data_type значение Datatype<typename Distance::ElementType>::type()
96 Записывает в header.index_type значение index.getType()
97 Записывает в header.rows значение index.size()
98 Записывает в header.cols значение index.veclen()
100 Вызывает std::fwrite(&header, sizeof(header),1,stream)
```

<a id="sym-712890"></a>

## cvflann::load_header

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/saving.h, строка 109 · function

```
IndexHeader cvflann::load_header(FILE * stream)
```

AST · строки 109–124

```
111 Объявляет — IndexHeader header;
112 Объявляет — size_t read_size = fread(&header,sizeof(header),1,stream);
114 Если (read_size!=(size_t)1)
115   Вызывает FLANN_THROW(cv::Error::StsError, "Invalid index file, cannot read")
118 Если (strcmp(header.signature,FLANN_SIGNATURE_)!=0)
119   Вызывает FLANN_THROW(cv::Error::StsError, "Invalid index file, wrong signature")
122 Возвращает header
```

<a id="sym-712891"></a>

## cvflann::save_value

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/saving.h, строка 128 · function

```
void cvflann::save_value(FILE * stream,const T & value,size_t count=1)
```

AST · строки 128–131

```
130 Вызывает fwrite(&value, sizeof(value),count, stream)
```

<a id="sym-712892"></a>

## cvflann::save_value

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/saving.h, строка 134 · function

```
void cvflann::save_value(FILE * stream,const cvflann::Matrix<T> & value)
```

AST · строки 134–138

```
136 Вызывает fwrite(&value, sizeof(value),1, stream)
137 Вызывает fwrite(value.data, sizeof(T),value.rows*value.cols, stream)
```

<a id="sym-712893"></a>

## cvflann::save_value

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/saving.h, строка 141 · function

```
void cvflann::save_value(FILE * stream,const std::vector<T> & value)
```

AST · строки 141–146

```
143 Объявляет — size_t size = value.size();
144 Вызывает fwrite(&size, sizeof(size_t), 1, stream)
145 Вызывает fwrite(&value[0], sizeof(T), size, stream)
```

<a id="sym-712894"></a>

## cvflann::load_value

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/saving.h, строка 149 · function

```
void cvflann::load_value(FILE * stream,T & value,size_t count=1)
```

AST · строки 149–155

```
151 Объявляет — size_t read_cnt = fread(&value, sizeof(value), count, stream);
152 Если (read_cnt != count)
153   Вызывает FLANN_THROW(cv::Error::StsParseError, "Cannot read from file")
```

<a id="sym-712895"></a>

## cvflann::load_value

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/saving.h, строка 158 · function

```
void cvflann::load_value(FILE * stream,cvflann::Matrix<T> & value)
```

AST · строки 158–169

```
160 Объявляет — size_t read_cnt = fread(&value, sizeof(value), 1, stream);
161 Если (read_cnt != 1)
162   Вызывает FLANN_THROW(cv::Error::StsParseError, "Cannot read from file")
164 Записывает в value.data значение new T[value.rows*value.cols]
165 Записывает в read_cnt значение fread(value.data, sizeof(T), value.rows*value.cols, stream)
166 Если (read_cnt != (size_t)(value.rows*value.cols))
167   Вызывает FLANN_THROW(cv::Error::StsParseError, "Cannot read from file")
```

<a id="sym-712896"></a>

## cvflann::load_value

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/saving.h, строка 173 · function

```
void cvflann::load_value(FILE * stream,std::vector<T> & value)
```

AST · строки 173–185

```
175 Объявляет — size_t size;
176 Объявляет — size_t read_cnt = fread(&size, sizeof(size_t), 1, stream);
177 Если (read_cnt!=1)
178   Вызывает FLANN_THROW(cv::Error::StsError, "Cannot read from file")
180 Вызывает value.resize(size)
181 Записывает в read_cnt значение fread(&value[0], sizeof(T), size, stream)
182 Если (read_cnt != size)
183   Вызывает FLANN_THROW(cv::Error::StsError, "Cannot read from file")
```

<a id="sym-712897"></a>

## cvflann::addValue

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/simplex_downhill.h, строка 43 · function

```
void cvflann::addValue(int pos,float val,float * vals,T * point,T * points,int n)
```

AST · строки 43–59

```
45 Записывает в vals[pos] значение val
46 Цикл — for (int i=0; i<n; ++i)
47   Записывает в points[pos*n+i] значение point[i]
51 Объявляет — int j=pos;
52 Цикл с условием — while (j>0 && vals[j]<vals[j-1])
53   Вызывает swap(vals[j],vals[j-1])
54   Цикл — for (int i=0; i<n; ++i)
55     Вызывает swap(points[j*n+i],points[(j-1)*n+i])
57   Операция — --j
```

<a id="sym-712898"></a>

## cvflann::optimizeSimplexDownhill

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/simplex_downhill.h, строка 71 · function

```
float cvflann::optimizeSimplexDownhill(T * points,int n,F func,float * vals=NULL)
```

AST · строки 71–184

```
73 Объявляет — const int MAX_ITERATIONS = 10;
75 Вызывает CV_DbgAssert(n>0)
77 Объявляет — T* p_o = new T[n];
78 Объявляет — T* p_r = new T[n];
79 Объявляет — T* p_e = new T[n];
81 Объявляет — int alpha = 1;
83 Объявляет — int iterations = 0;
85 Объявляет — bool ownVals = false;
86 Если (vals == NULL)
87   Записывает в ownVals значение true
88   Записывает в vals значение new float[n+1]
89   Цикл — for (int i=0; i<n+1; ++i)
90     Объявляет — float val = func(points+i*n);
91     Вызывает addValue(i, val, vals, points+i*n, points, n)
94 Объявляет — int nn = n*n;
96 Цикл с условием — while (true)
98   Если (iterations++ > MAX_ITERATIONS)
98     Выходит из ближайшего цикла или switch — break;
101   Цикл — for (int j=0; j<n; ++j)
102     Записывает в p_o[j] значение 0
103     Цикл — for (int i=0; i<n; ++i)
104       Обновляет p_o[i] операцией += с points[j*n+i]
107   Цикл — for (int i=0; i<n; ++i)
108     Обновляет p_o[i] операцией /= с n
111   Объявляет — bool converged = true;
112   Цикл — for (int i=0; i<n; ++i)
113     Если (p_o[i] != points[nn+i])
114       Записывает в converged значение false
117   Если (converged)
117     Выходит из ближайшего цикла или switch — break;
120   Цикл — for (int i=0; i<n; ++i)
121     Записывает в p_r[i] значение p_o[i] + alpha*(p_o[i]-points[nn+i])
123   Объявляет — float val_r = func(p_r);
125   Если ((val_r>=vals[0])&&(val_r<vals[n]))
128     Вызывает Logger::info("Choosing reflection\n")
129     Вызывает addValue(n, val_r,vals, p_r, points, n)
130     Переходит к следующей итерации — continue;
133   Если (val_r<vals[0])
137     Цикл — for (int i=0; i<n; ++i)
138       Записывает в p_e[i] значение 2*p_r[i]-p_o[i]
140     Объявляет — float val_e = func(p_e);
142     Если (val_e<val_r)
143       Вызывает Logger::info("Choosing reflection and expansion\n")
144       Вызывает addValue(n, val_e,vals,p_e,points,n)
146     Иначе
147       Вызывает Logger::info("Choosing reflection\n")
148       Вызывает addValue(n, val_r,vals,p_r,points,n)
150     Переходит к следующей итерации — continue;
152   Если (val_r>=vals[n])
153     Цикл — for (int i=0; i<n; ++i)
154       Записывает в p_e[i] значение (p_o[i]+points[nn+i])/2
156     Объявляет — float val_e = func(p_e);
158     Если (val_e<vals[n])
159       Вызывает Logger::info("Choosing contraction\n")
160       Вызывает addValue(n,val_e,vals,p_e,points,n)
161       Переходит к следующей итерации — continue;
165   Вызывает Logger::info("Full contraction\n")
166   Цикл — for (int j=1; j<=n; ++j)
167     Цикл — for (int i=0; i<n; ++i)
168       Записывает в points[j*n+i] значение (points[j*n+i]+points[i])/2
170     Объявляет — float val = func(points+j*n);
171     Вызывает addValue(j,val,vals,points+j*n,points,n)
176 Объявляет — float bestVal = vals[0];
178 Операция — delete[] p_r
179 Операция — delete[] p_o
180 Операция — delete[] p_e
181 Если (ownVals)
181   Операция — delete[] vals
183 Возвращает bestVal
```

<a id="sym-712899"></a>

## cvflann::StartStopTimer::StartStopTimer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/timer.h, строка 62 · function

```
cvflann::StartStopTimer::StartStopTimer()
```

AST · строки 62–66

```
63 Инициализирует — : startTime(0)
65 Вызывает reset()
```

<a id="sym-712900"></a>

## cvflann::StartStopTimer::start

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/timer.h, строка 71 · function

```
void cvflann::StartStopTimer::start()
```

AST · строки 71–74

```
73 Записывает в startTime значение cv::getTickCount()
```

<a id="sym-712901"></a>

## cvflann::StartStopTimer::stop

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/timer.h, строка 79 · function

```
void cvflann::StartStopTimer::stop()
```

AST · строки 79–83

```
81 Объявляет — int64 stopTime = cv::getTickCount();
82 Обновляет value операцией += с ( (double)stopTime - startTime) / cv::getTickFrequency()
```

<a id="sym-712902"></a>

## cvflann::StartStopTimer::reset

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/flann/timer.h, строка 88 · function

```
void cvflann::StartStopTimer::reset()
```

Выполняет присваивание value из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 88–91

```
90 Записывает в value значение 0
```

<a id="sym-712903"></a>

## cv::ft::FT02D_components

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/fuzzy/fuzzy_F0_math.hpp, строка 64 · prototype

```
CV_EXPORTS_W void cv::ft::FT02D_components(InputArray matrix,InputArray kernel,OutputArray components,InputArray mask=noArray ())
```

Комментарий исходника

```
@brief Computes components of the array using direct \f$F^0\f$-transform.
@param matrix Input array.
@param kernel Kernel used for processing. Function `ft::createKernel` can be used.
@param components Output 32-bit float array for the components.
@param mask Mask can be used for unwanted area marking.

The function computes components using predefined kernel and mask.
```

<a id="sym-712904"></a>

## cv::ft::FT02D_inverseFT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/fuzzy/fuzzy_F0_math.hpp, строка 75 · prototype

```
CV_EXPORTS_W void cv::ft::FT02D_inverseFT(InputArray components,InputArray kernel,OutputArray output,int width,int height)
```

Комментарий исходника

```
@brief Computes inverse \f$F^0\f$-transfrom.
@param components Input 32-bit float single channel array for the components.
@param kernel Kernel used for processing. Function `ft::createKernel` can be used.
@param output Output 32-bit float array.
@param width Width of the output array.
@param height Height of the output array.

Computation of inverse F-transform.
```

<a id="sym-712905"></a>

## cv::ft::FT02D_process

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/fuzzy/fuzzy_F0_math.hpp, строка 85 · prototype

```
CV_EXPORTS_W void cv::ft::FT02D_process(InputArray matrix,InputArray kernel,OutputArray output,InputArray mask=noArray ())
```

Комментарий исходника

```
@brief Computes \f$F^0\f$-transfrom and inverse \f$F^0\f$-transfrom at once.
@param matrix Input matrix.
@param kernel Kernel used for processing. Function `ft::createKernel` can be used.
@param output Output 32-bit float array.
@param mask Mask used for unwanted area marking.

This function computes F-transfrom and inverse F-transfotm in one step. It is fully sufficient and optimized for `cv::Mat`.
```

<a id="sym-712906"></a>

## cv::ft::FT02D_iteration

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/fuzzy/fuzzy_F0_math.hpp, строка 97 · prototype

```
CV_EXPORTS_W int cv::ft::FT02D_iteration(InputArray matrix,InputArray kernel,OutputArray output,InputArray mask,OutputArray maskOutput,bool firstStop)
```

Комментарий исходника

```
@brief Computes \f$F^0\f$-transfrom and inverse \f$F^0\f$-transfrom at once and return state.
@param matrix Input matrix.
@param kernel Kernel used for processing. Function `ft::createKernel` can be used.
@param output Output 32-bit float array.
@param mask Mask used for unwanted area marking.
@param maskOutput Mask after one iteration.
@param firstStop If **true** function returns -1 when first problem appears. In case of `false` the process is completed and summation of all problems returned.

This function computes iteration of F-transfrom and inverse F-transfotm and handle image and mask change. The function is used in `ft::inpaint` function.
```

<a id="sym-712907"></a>

## cv::ft::FT02D_FL_process

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/fuzzy/fuzzy_F0_math.hpp, строка 106 · prototype

```
CV_EXPORTS_W void cv::ft::FT02D_FL_process(InputArray matrix,const int radius,OutputArray output)
```

Комментарий исходника

```
@brief Sligtly less accurate version of \f$F^0\f$-transfrom computation optimized for higher speed. The methods counts with linear basic function.
@param matrix Input 3 channels matrix.
@param radius Radius of the `ft::LINEAR` basic function.
@param output Output array.

This function computes F-transfrom and inverse F-transfotm using linear basic function in one step. It is ~10 times faster than `ft::FT02D_process` method.
```

<a id="sym-712908"></a>

## cv::ft::FT02D_FL_process_float

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/fuzzy/fuzzy_F0_math.hpp, строка 115 · prototype

```
CV_EXPORTS_W void cv::ft::FT02D_FL_process_float(InputArray matrix,const int radius,OutputArray output)
```

Комментарий исходника

```
@brief Sligtly less accurate version of \f$F^0\f$-transfrom computation optimized for higher speed. The methods counts with linear basic function.
@param matrix Input 3 channels matrix.
@param radius Radius of the `ft::LINEAR` basic function.
@param output Output array.

This function computes F-transfrom and inverse F-transfotm using linear basic function in one step. It is ~9 times faster then `ft::FT02D_process` method and more accurate than `ft::FT02D_FL_process` method.
```

<a id="sym-712909"></a>

## cv::ft::FT12D_components

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/fuzzy/fuzzy_F1_math.hpp, строка 63 · prototype

```
CV_EXPORTS_W void cv::ft::FT12D_components(InputArray matrix,InputArray kernel,OutputArray components)
```

Комментарий исходника

```
@brief Computes components of the array using direct \f$F^1\f$-transform.
@param matrix Input array.
@param kernel Kernel used for processing. Function `ft::createKernel` can be used.
@param components Output 32-bit float array for the components.

The function computes linear components using predefined kernel.
```

<a id="sym-712910"></a>

## cv::ft::FT12D_polynomial

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/fuzzy/fuzzy_F1_math.hpp, строка 76 · prototype

```
CV_EXPORTS_W void cv::ft::FT12D_polynomial(InputArray matrix,InputArray kernel,OutputArray c00,OutputArray c10,OutputArray c01,OutputArray components,InputArray mask=noArray ())
```

Комментарий исходника

```
@brief Computes elements of \f$F^1\f$-transform components.
@param matrix Input array.
@param kernel Kernel used for processing. Function `ft::createKernel` can be used.
@param c00 Elements represent average color.
@param c10 Elements represent average vertical gradient.
@param c01 Elements represent average horizontal gradient.
@param components Output 32-bit float array for the components.
@param mask Mask can be used for unwanted area marking.

The function computes components and its elements using predefined kernel and mask.
```

<a id="sym-712911"></a>

## cv::ft::FT12D_createPolynomMatrixVertical

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/fuzzy/fuzzy_F1_math.hpp, строка 85 · prototype

```
CV_EXPORTS_W void cv::ft::FT12D_createPolynomMatrixVertical(int radius,OutputArray matrix,const int chn)
```

Комментарий исходника

```
@brief Creates vertical matrix for \f$F^1\f$-transform computation.
@param radius Radius of the basic function.
@param matrix The vertical matrix.
@param chn Number of channels.

The function creates helper vertical matrix for \f$F^1\f$-transfrom processing. It is used for gradient computation.
```

<a id="sym-712912"></a>

## cv::ft::FT12D_createPolynomMatrixHorizontal

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/fuzzy/fuzzy_F1_math.hpp, строка 94 · prototype

```
CV_EXPORTS_W void cv::ft::FT12D_createPolynomMatrixHorizontal(int radius,OutputArray matrix,const int chn)
```

Комментарий исходника

```
@brief Creates horizontal matrix for \f$F^1\f$-transform computation.
@param radius Radius of the basic function.
@param matrix The horizontal matrix.
@param chn Number of channels.

The function creates helper horizontal matrix for \f$F^1\f$-transfrom processing. It is used for gradient computation.
```

<a id="sym-712913"></a>

## cv::ft::FT12D_process

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/fuzzy/fuzzy_F1_math.hpp, строка 107 · prototype

```
CV_EXPORTS_W void cv::ft::FT12D_process(InputArray matrix,InputArray kernel,OutputArray output,InputArray mask=noArray ())
```

Комментарий исходника

```
@brief Computes \f$F^1\f$-transfrom and inverse \f$F^1\f$-transfrom at once.
@param matrix Input matrix.
@param kernel Kernel used for processing. Function `ft::createKernel` can be used.
@param output Output 32-bit float array.
@param mask Mask used for unwanted area marking.

This function computes \f$F^1\f$-transfrom and inverse \f$F^1\f$-transfotm in one step. It is fully sufficient and optimized for `cv::Mat`.

@note
F-transform technique of first degreee is described in paper @cite Vlas:FT.
```

<a id="sym-712914"></a>

## cv::ft::FT12D_inverseFT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/fuzzy/fuzzy_F1_math.hpp, строка 118 · prototype

```
CV_EXPORTS_W void cv::ft::FT12D_inverseFT(InputArray components,InputArray kernel,OutputArray output,int width,int height)
```

Комментарий исходника

```
@brief Computes inverse \f$F^1\f$-transfrom.
@param components Input 32-bit float single channel array for the components.
@param kernel Kernel used for processing. The same kernel as for components computation must be used.
@param output Output 32-bit float array.
@param width Width of the output array.
@param height Height of the output array.

Computation of inverse \f$F^1\f$-transform.
```

<a id="sym-712915"></a>

## cv::ft::CV_EXPORTS_AS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/fuzzy/fuzzy_image.hpp, строка 64 · prototype

```
cv::ft::CV_EXPORTS_AS(createKernel1)
```

[Одноимённые определения макроса](macros.md#macro-206)

Комментарий исходника

```
@brief Creates kernel from basic functions.
@param A Basic function used in axis **x**.
@param B Basic function used in axis **y**.
@param kernel Final 32-bit kernel derived from **A** and **B**.
@param chn Number of kernel channels.

The function creates kernel usable for latter fuzzy image processing.
```

<a id="sym-712916"></a>

## cv::ft::createKernel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/fuzzy/fuzzy_image.hpp, строка 75 · prototype

```
CV_EXPORTS_W void cv::ft::createKernel(int function,int radius,OutputArray kernel,const int chn)
```

Комментарий исходника

```
@brief Creates kernel from general functions.
@param function Function type could be one of the following:
-   **LINEAR** Linear basic function.
@param radius Radius of the basic function.
@param kernel Final 32-bit kernel.
@param chn Number of kernel channels.

The function creates kernel from predefined functions.
```

<a id="sym-712917"></a>

## cv::ft::inpaint

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/fuzzy/fuzzy_image.hpp, строка 94 · prototype

```
CV_EXPORTS_W void cv::ft::inpaint(InputArray image,InputArray mask,OutputArray output,int radius,int function,int algorithm)
```

Комментарий исходника

```
@brief Image inpainting
@param image Input image.
@param mask Mask used for unwanted area marking.
@param output Output 32-bit image.
@param radius Radius of the basic function.
@param function Function type could be one of the following:
-   `ft::LINEAR` Linear basic function.
@param algorithm Algorithm could be one of the following:
-   `ft::ONE_STEP` One step algorithm.
-   `ft::MULTI_STEP` This algorithm automaticaly increases radius of the basic function.
-   `ft::ITERATIVE` Iterative algorithm running in more steps using partial computations.

This function provides inpainting technique based on the fuzzy mathematic.

@note
The algorithms are described in paper @cite Perf:rec.
```

<a id="sym-712918"></a>

## cv::ft::filter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/fuzzy/fuzzy_image.hpp, строка 103 · prototype

```
CV_EXPORTS_W void cv::ft::filter(InputArray image,InputArray kernel,OutputArray output)
```

Комментарий исходника

```
@brief Image filtering
@param image Input image.
@param kernel Final 32-bit kernel.
@param output Output 32-bit image.

Filtering of the input image by means of F-transform.
```

<a id="sym-712919"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 43 · function

```
GMatDesc cv::gapi::core::outMeta(GMatDesc a,GMatDesc b,int ddepth)
```

AST · строки 43–55

```
44 Если (ddepth == -1)
50   Вызывает GAPI_Assert(a.chan == b.chan)
51   Вызывает GAPI_Assert(a.depth == b.depth)
52   Возвращает a
54 Возвращает a.withDepth(ddepth)
```

<a id="sym-712920"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 59 · function

```
GMatDesc cv::gapi::core::outMeta(GMatDesc a,GScalarDesc,int ddepth)
```

AST · строки 59–62

```
60 Вызывает GAPI_Assert(a.chan <= 4)
61 Возвращает a.withDepth(ddepth)
```

<a id="sym-712921"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 66 · function

```
GMatDesc cv::gapi::core::outMeta(GMatDesc a,GMatDesc b,int ddepth)
```

AST · строки 66–76

```
67 Если (ddepth == -1)
72   Вызывает GAPI_Assert(a.chan == b.chan)
73   Записывает в ddepth значение std::max(a.depth, b.depth)
75 Возвращает a.withDepth(ddepth)
```

<a id="sym-712922"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 80 · function

```
GMatDesc cv::gapi::core::outMeta(GMatDesc a,GScalarDesc,int ddepth)
```

Возвращает результат a.withDepth с аргументами ddepth. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–82

```
81 Возвращает a.withDepth(ddepth)
```

<a id="sym-712923"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 86 · function

```
GMatDesc cv::gapi::core::outMeta(GScalarDesc,GMatDesc b,int ddepth)
```

Возвращает результат b.withDepth с аргументами ddepth. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–88

```
87 Возвращает b.withDepth(ddepth)
```

<a id="sym-712924"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 92 · function

```
GMatDesc cv::gapi::core::outMeta(GMatDesc a,GMatDesc,double,int ddepth)
```

Возвращает результат a.withDepth с аргументами ddepth. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–94

```
93 Возвращает a.withDepth(ddepth)
```

<a id="sym-712925"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 98 · function

```
GMatDesc cv::gapi::core::outMeta(GMatDesc a,double,int ddepth)
```

Возвращает результат a.withDepth с аргументами ddepth. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–100

```
99 Возвращает a.withDepth(ddepth)
```

<a id="sym-712926"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 104 · function

```
GMatDesc cv::gapi::core::outMeta(GMatDesc a,GScalarDesc,int ddepth)
```

Возвращает результат a.withDepth с аргументами ddepth. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–106

```
105 Возвращает a.withDepth(ddepth)
```

<a id="sym-712927"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 110 · function

```
GMatDesc cv::gapi::core::outMeta(GMatDesc a,GScalarDesc)
```

AST · строки 110–112

```
111 Возвращает a
```

<a id="sym-712928"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 116 · function

```
GMatDesc cv::gapi::core::outMeta(GMatDesc a,GMatDesc b,double,int ddepth)
```

AST · строки 116–123

```
117 Если (ddepth == -1)
119   Вызывает GAPI_Assert(a.depth == b.depth)
120   Возвращает b
122 Возвращает a.withDepth(ddepth)
```

<a id="sym-712929"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 127 · function

```
GMatDesc cv::gapi::core::outMeta(GMatDesc a,GScalarDesc,double,int ddepth)
```

Возвращает результат a.withDepth с аргументами ddepth. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–129

```
128 Возвращает a.withDepth(ddepth)
```

<a id="sym-712930"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 133 · function

```
GMatDesc cv::gapi::core::outMeta(GScalarDesc,GMatDesc b,double,int ddepth)
```

Возвращает результат b.withDepth с аргументами ddepth. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–135

```
134 Возвращает b.withDepth(ddepth)
```

<a id="sym-712931"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 139 · function

```
GScalarDesc cv::gapi::core::outMeta(GMatDesc)
```

Возвращает результат empty_scalar_desc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–141

```
140 Возвращает empty_scalar_desc()
```

<a id="sym-712932"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 145 · function

```
std::tuple<GMatDesc,GMatDesc> cv::gapi::core::outMeta(GMatDesc,GMatDesc a,bool)
```

Возвращает результат std::make_tuple с аргументами a, a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–147

```
146 Возвращает std::make_tuple(a, a)
```

<a id="sym-712933"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 151 · function

```
std::tuple<GMatDesc,GMatDesc> cv::gapi::core::outMeta(GMatDesc x,GMatDesc,bool)
```

Возвращает результат std::make_tuple с аргументами x, x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–153

```
152 Возвращает std::make_tuple(x, x)
```

<a id="sym-712934"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 157 · function

```
GMatDesc cv::gapi::core::outMeta(const GMatDesc & inx,const GMatDesc &,bool)
```

AST · строки 157–159

```
158 Возвращает inx
```

<a id="sym-712935"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 163 · function

```
GMatDesc cv::gapi::core::outMeta(GMatDesc in,GMatDesc)
```

AST · строки 163–165

```
164 Возвращает in
```

<a id="sym-712936"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 169 · function

```
GMatDesc cv::gapi::core::outMeta(GMatDesc a,GMatDesc)
```

Возвращает результат a.withDepth с аргументами CV_8U. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–171

```
170 Возвращает a.withDepth(CV_8U)
```

<a id="sym-712937"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 175 · function

```
GMatDesc cv::gapi::core::outMeta(GMatDesc a,GMatDesc)
```

Возвращает результат a.withDepth с аргументами CV_8U. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–177

```
176 Возвращает a.withDepth(CV_8U)
```

<a id="sym-712938"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 181 · function

```
GMatDesc cv::gapi::core::outMeta(GMatDesc a,GMatDesc)
```

Возвращает результат a.withDepth с аргументами CV_8U. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–183

```
182 Возвращает a.withDepth(CV_8U)
```

<a id="sym-712939"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 187 · function

```
GMatDesc cv::gapi::core::outMeta(GMatDesc a,GMatDesc)
```

Возвращает результат a.withDepth с аргументами CV_8U. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–189

```
188 Возвращает a.withDepth(CV_8U)
```

<a id="sym-712940"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 193 · function

```
GMatDesc cv::gapi::core::outMeta(GMatDesc a,GMatDesc)
```

Возвращает результат a.withDepth с аргументами CV_8U. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–195

```
194 Возвращает a.withDepth(CV_8U)
```

<a id="sym-712941"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 199 · function

```
GMatDesc cv::gapi::core::outMeta(GMatDesc a,GMatDesc)
```

Возвращает результат a.withDepth с аргументами CV_8U. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–201

```
200 Возвращает a.withDepth(CV_8U)
```

<a id="sym-712942"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 205 · function

```
GMatDesc cv::gapi::core::outMeta(GMatDesc a,GScalarDesc)
```

Возвращает результат a.withDepth с аргументами CV_8U. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–207

```
206 Возвращает a.withDepth(CV_8U)
```

<a id="sym-712943"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 211 · function

```
GMatDesc cv::gapi::core::outMeta(GMatDesc a,GScalarDesc)
```

Возвращает результат a.withDepth с аргументами CV_8U. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–213

```
212 Возвращает a.withDepth(CV_8U)
```

<a id="sym-712944"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 217 · function

```
GMatDesc cv::gapi::core::outMeta(GMatDesc a,GScalarDesc)
```

Возвращает результат a.withDepth с аргументами CV_8U. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–219

```
218 Возвращает a.withDepth(CV_8U)
```

<a id="sym-712945"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 223 · function

```
GMatDesc cv::gapi::core::outMeta(GMatDesc a,GScalarDesc)
```

Возвращает результат a.withDepth с аргументами CV_8U. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–225

```
224 Возвращает a.withDepth(CV_8U)
```

<a id="sym-712946"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 229 · function

```
GMatDesc cv::gapi::core::outMeta(GMatDesc a,GScalarDesc)
```

Возвращает результат a.withDepth с аргументами CV_8U. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–231

```
230 Возвращает a.withDepth(CV_8U)
```

<a id="sym-712947"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 235 · function

```
GMatDesc cv::gapi::core::outMeta(GMatDesc a,GScalarDesc)
```

Возвращает результат a.withDepth с аргументами CV_8U. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–237

```
236 Возвращает a.withDepth(CV_8U)
```

<a id="sym-712948"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 241 · function

```
GMatDesc cv::gapi::core::outMeta(GMatDesc a,GMatDesc)
```

AST · строки 241–243

```
242 Возвращает a
```

<a id="sym-712949"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 247 · function

```
GMatDesc cv::gapi::core::outMeta(GMatDesc a,GScalarDesc)
```

AST · строки 247–249

```
248 Возвращает a
```

<a id="sym-712950"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 253 · function

```
GMatDesc cv::gapi::core::outMeta(GMatDesc a,GMatDesc)
```

AST · строки 253–255

```
254 Возвращает a
```

<a id="sym-712951"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 259 · function

```
GMatDesc cv::gapi::core::outMeta(GMatDesc a,GScalarDesc)
```

AST · строки 259–261

```
260 Возвращает a
```

<a id="sym-712952"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 265 · function

```
GMatDesc cv::gapi::core::outMeta(GMatDesc a,GMatDesc)
```

AST · строки 265–267

```
266 Возвращает a
```

<a id="sym-712953"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 271 · function

```
GMatDesc cv::gapi::core::outMeta(GMatDesc a,GScalarDesc)
```

AST · строки 271–273

```
272 Возвращает a
```

<a id="sym-712954"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 277 · function

```
GMatDesc cv::gapi::core::outMeta(GMatDesc a)
```

AST · строки 277–279

```
278 Возвращает a
```

<a id="sym-712955"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 283 · function

```
GMatDesc cv::gapi::core::outMeta(GMatDesc a,GMatDesc,GMatDesc)
```

AST · строки 283–285

```
284 Возвращает a
```

<a id="sym-712956"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 289 · function

```
GMatDesc cv::gapi::core::outMeta(GMatDesc a,GMatDesc)
```

AST · строки 289–291

```
290 Возвращает a
```

<a id="sym-712957"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 295 · function

```
GMatDesc cv::gapi::core::outMeta(GMatDesc a,GMatDesc)
```

AST · строки 295–297

```
296 Возвращает a
```

<a id="sym-712958"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 301 · function

```
GMatDesc cv::gapi::core::outMeta(GMatDesc a,GMatDesc)
```

AST · строки 301–303

```
302 Возвращает a
```

<a id="sym-712959"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 307 · function

```
GMatDesc cv::gapi::core::outMeta(const GMatDesc & a,const GScalarDesc &)
```

AST · строки 307–309

```
308 Возвращает a
```

<a id="sym-712960"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 313 · function

```
GScalarDesc cv::gapi::core::outMeta(GMatDesc)
```

Возвращает результат empty_scalar_desc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 313–315

```
314 Возвращает empty_scalar_desc()
```

<a id="sym-712961"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 319 · function

```
GOpaqueDesc cv::gapi::core::outMeta(GMatDesc in)
```

AST · строки 319–322

```
320 Вызывает GAPI_Assert(in.chan == 1)
321 Возвращает empty_gopaque_desc()
```

<a id="sym-712962"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 326 · function

```
GMatDesc cv::gapi::core::outMeta(GMatDesc a,double,GMatDesc b,double,double,int ddepth)
```

AST · строки 326–338

```
327 Если (ddepth == -1)
333   Вызывает GAPI_Assert(a.chan == b.chan)
334   Вызывает GAPI_Assert(a.depth == b.depth)
335   Возвращает a
337 Возвращает a.withDepth(ddepth)
```

<a id="sym-712963"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 342 · function

```
GScalarDesc cv::gapi::core::outMeta(GMatDesc)
```

Возвращает результат empty_scalar_desc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 342–344

```
343 Возвращает empty_scalar_desc()
```

<a id="sym-712964"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 348 · function

```
GScalarDesc cv::gapi::core::outMeta(GMatDesc)
```

Возвращает результат empty_scalar_desc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 348–350

```
349 Возвращает empty_scalar_desc()
```

<a id="sym-712965"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 354 · function

```
GScalarDesc cv::gapi::core::outMeta(GMatDesc)
```

Возвращает результат empty_scalar_desc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 354–356

```
355 Возвращает empty_scalar_desc()
```

<a id="sym-712966"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 360 · function

```
std::tuple<GMatDesc,GMatDesc> cv::gapi::core::outMeta(GMatDesc in,int sd,int sqd)
```

AST · строки 360–363

```
361 Возвращает std::make_tuple(in.withSizeDelta(1,1).withDepth(sd), in.withSizeDelta(1,1).withDepth(sqd))
```

<a id="sym-712967"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 367 · function

```
GMatDesc cv::gapi::core::outMeta(GMatDesc in,GScalarDesc,GScalarDesc,int)
```

AST · строки 367–369

```
368 Возвращает in
```

<a id="sym-712968"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 374 · function

```
std::tuple<GMatDesc,GScalarDesc> cv::gapi::core::outMeta(GMatDesc in,GScalarDesc,int)
```

AST · строки 374–376

```
375 Возвращает std::make_tuple(in, empty_scalar_desc())
```

<a id="sym-712969"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 380 · function

```
GMatDesc cv::gapi::core::outMeta(GMatDesc in,GScalarDesc,GScalarDesc)
```

Возвращает результат in.withType с аргументами CV_8U, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 380–382

```
381 Возвращает in.withType(CV_8U, 1)
```

<a id="sym-712970"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 386 · function

```
std::tuple<GMatDesc,GMatDesc,GMatDesc> cv::gapi::core::outMeta(GMatDesc in)
```

AST · строки 386–390

```
387 Объявляет — const auto out_depth = in.depth;
388 Объявляет — const auto out_desc = in.withType(out_depth, 1);
389 Возвращает std::make_tuple(out_desc, out_desc, out_desc)
```

<a id="sym-712971"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 394 · function

```
std::tuple<GMatDesc,GMatDesc,GMatDesc,GMatDesc> cv::gapi::core::outMeta(GMatDesc in)
```

AST · строки 394–398

```
395 Объявляет — const auto out_depth = in.depth;
396 Объявляет — const auto out_desc = in.withType(out_depth, 1);
397 Возвращает std::make_tuple(out_desc, out_desc, out_desc, out_desc)
```

<a id="sym-712972"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 402 · function

```
GMatDesc cv::gapi::core::outMeta(GMatDesc in,Size sz,double fx,double fy,int)
```

AST · строки 402–414

```
403 Если (sz.width != 0 && sz.height != 0)
405   Возвращает in.withSize(sz)
407 Иначе
409   Объявляет — int outSz_w = static_cast<int>(round(in.size.width * fx));
410   Объявляет — int outSz_h = static_cast<int>(round(in.size.height * fy));
411   Вызывает GAPI_Assert(outSz_w > 0 && outSz_h > 0)
412   Возвращает in.withSize(Size(outSz_w, outSz_h))
```

<a id="sym-712973"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 418 · function

```
GMatDesc cv::gapi::core::outMeta(GMatDesc in,Size sz,int interp)
```

AST · строки 418–424

```
419 Вызывает GAPI_Assert(in.depth == CV_8U)
420 Вызывает GAPI_Assert(in.chan == 3)
421 Вызывает GAPI_Assert(in.planar)
422 Вызывает GAPI_Assert(interp == cv::INTER_LINEAR)
423 Возвращает in.withSize(sz)
```

<a id="sym-712974"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 428 · function

```
GMatDesc cv::gapi::core::outMeta(GMatDesc in,GMatDesc,GMatDesc)
```

Возвращает результат in.withType с аргументами in.depth, 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 428–431

```
430 Возвращает in.withType(in.depth, 3)
```

<a id="sym-712975"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 435 · function

```
GMatDesc cv::gapi::core::outMeta(GMatDesc in,GMatDesc,GMatDesc,GMatDesc)
```

Возвращает результат in.withType с аргументами in.depth, 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 435–438

```
437 Возвращает in.withType(in.depth, 4)
```

<a id="sym-712976"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 442 · function

```
GMatDesc cv::gapi::core::outMeta(GMatDesc in,Mat m1,Mat,int,int,Scalar)
```

AST · строки 442–444

```
443 Возвращает in.withSize(m1.size())
```

<a id="sym-712977"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 448 · function

```
GMatDesc cv::gapi::core::outMeta(GMatDesc in,int)
```

AST · строки 448–450

```
449 Возвращает in
```

<a id="sym-712978"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 455 · function

```
GMatDesc cv::gapi::core::outMeta(GMatDesc in,Rect rc)
```

AST · строки 455–457

```
456 Возвращает in.withSize(Size(rc.width, rc.height))
```

<a id="sym-712979"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 461 · function

```
GMatDesc cv::gapi::core::outMeta(GMatDesc l,GMatDesc r)
```

Возвращает результат l.withSizeDelta с аргументами +r.size.width, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 461–463

```
462 Возвращает l.withSizeDelta(+r.size.width, 0)
```

<a id="sym-712980"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 467 · function

```
GMatDesc cv::gapi::core::outMeta(GMatDesc t,GMatDesc b)
```

Возвращает результат t.withSizeDelta с аргументами 0, +b.size.height. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 467–469

```
468 Возвращает t.withSizeDelta(0, +b.size.height)
```

<a id="sym-712981"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 473 · function

```
GMatDesc cv::gapi::core::outMeta(GMatDesc in,Mat)
```

AST · строки 473–475

```
474 Возвращает in
```

<a id="sym-712982"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 479 · function

```
GMatDesc cv::gapi::core::outMeta(GMatDesc in,int rdepth,double,double)
```

AST · строки 479–481

```
480 Возвращает rdepth < 0 ? in : in.withDepth(rdepth)
```

<a id="sym-712983"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 485 · function

```
GMatDesc cv::gapi::core::outMeta(GMatDesc in)
```

AST · строки 485–487

```
486 Возвращает in
```

<a id="sym-712984"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 491 · function

```
GMatDesc cv::gapi::core::outMeta(GMatDesc in,double,double,int,int ddepth)
```

AST · строки 491–494

```
493 Возвращает (ddepth < 0 ? in : in.withDepth(ddepth))
```

<a id="sym-712985"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 498 · function

```
GMatDesc cv::gapi::core::outMeta(GMatDesc in,const Mat &,Size dsize,int,int borderMode,const cv::Scalar &)
```

AST · строки 498–502

```
499 Вызывает GAPI_Assert((borderMode == cv::BORDER_CONSTANT || borderMode == cv::BORDER_REPLICATE) && "cv::gapi::warpPerspective supports only cv::BORDER_CONSTANT and cv::BORDER_REPLICATE border modes")
501 Возвращает in.withType(in.depth, in.chan).withSize(dsize)
```

<a id="sym-712986"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 506 · function

```
GMatDesc cv::gapi::core::outMeta(GMatDesc in,const Mat &,Size dsize,int,int border_mode,const cv::Scalar &)
```

AST · строки 506–510

```
507 Вызывает GAPI_Assert(border_mode != cv::BORDER_TRANSPARENT && "cv::BORDER_TRANSPARENT mode is not supported in cv::gapi::warpAffine")
509 Возвращает in.withType(in.depth, in.chan).withSize(dsize)
```

<a id="sym-712987"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 519 · function

```
std::tuple<GOpaqueDesc,GMatDesc,GMatDesc> cv::gapi::core::outMeta(const GMatDesc & in,int K,const GMatDesc & bestLabels,const TermCriteria &,int,KmeansFlags flags)
```

AST · строки 519–541

```
521 Вызывает GAPI_Assert(in.depth == CV_32F)
522 Объявляет — std::vector<int> amount_n_dim = detail::checkVector(in);
523 Объявляет — int amount = amount_n_dim[0], dim = amount_n_dim[1];
524 Если (amount == -1)
526   Записывает в amount значение in.size.height
527   Записывает в dim значение in.size.width * in.chan
530 Объявляет — GMatDesc out_labels(CV_32S, 1, Size{1, amount});
532 Объявляет — GMatDesc centers (CV_32F, 1, Size{dim, K});
533 Если (flags & KMEANS_USE_INITIAL_LABELS)
535   Вызывает GAPI_Assert(bestLabels.depth == CV_32S)
536   Объявляет — int labels_amount = detail::checkVector(bestLabels, 1u);
537   Вызывает GAPI_Assert(labels_amount == amount)
538   Записывает в out_labels значение bestLabels
540 Возвращает std::make_tuple(empty_gopaque_desc(), out_labels, centers)
```

<a id="sym-712988"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 550 · function

```
std::tuple<GOpaqueDesc,GMatDesc,GMatDesc> cv::gapi::core::outMeta(const GMatDesc & in,int K,const TermCriteria &,int,KmeansFlags flags)
```

AST · строки 550–563

```
551 Вызывает GAPI_Assert( !(flags & KMEANS_USE_INITIAL_LABELS) )
552 Вызывает GAPI_Assert(in.depth == CV_32F)
553 Объявляет — std::vector<int> amount_n_dim = detail::checkVector(in);
554 Объявляет — int amount = amount_n_dim[0], dim = amount_n_dim[1];
555 Если (amount == -1)
557   Записывает в amount значение in.size.height
558   Записывает в dim значение in.size.width * in.chan
560 Объявляет — GMatDesc out_labels(CV_32S, 1, Size{1, amount});
561 Объявляет — GMatDesc centers (CV_32F, 1, Size{dim, K});
562 Возвращает std::make_tuple(empty_gopaque_desc(), out_labels, centers)
```

<a id="sym-712989"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 570 · function

```
std::tuple<GOpaqueDesc,GArrayDesc,GArrayDesc> cv::gapi::core::outMeta(const GArrayDesc &,int,const GArrayDesc &,const TermCriteria &,int,KmeansFlags)
```

AST · строки 570–572

```
571 Возвращает std::make_tuple(empty_gopaque_desc(), empty_array_desc(), empty_array_desc())
```

<a id="sym-712990"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 579 · function

```
std::tuple<GOpaqueDesc,GArrayDesc,GArrayDesc> cv::gapi::core::outMeta(const GArrayDesc &,int,const GArrayDesc &,const TermCriteria &,int,KmeansFlags)
```

AST · строки 579–581

```
580 Возвращает std::make_tuple(empty_gopaque_desc(), empty_array_desc(), empty_array_desc())
```

<a id="sym-712991"></a>

## cv::gapi::core::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 585 · function

```
GMatDesc cv::gapi::core::outMeta(GMatDesc in)
```

Возвращает результат in.withSize с аргументами {in.size.height, in.size.width}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 585–587

```
586 Возвращает in.withSize({in.size.height, in.size.width})
```

<a id="sym-712992"></a>

## cv::gapi::streaming::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 595 · function

```
GOpaqueDesc cv::gapi::streaming::outMeta(const GMatDesc &)
```

Возвращает результат empty_gopaque_desc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 595–597

```
596 Возвращает empty_gopaque_desc()
```

<a id="sym-712993"></a>

## cv::gapi::streaming::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 601 · function

```
GOpaqueDesc cv::gapi::streaming::outMeta(const GOpaqueDesc &)
```

Возвращает результат empty_gopaque_desc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 601–603

```
602 Возвращает empty_gopaque_desc()
```

<a id="sym-712994"></a>

## cv::gapi::streaming::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 607 · function

```
GOpaqueDesc cv::gapi::streaming::outMeta(const GFrameDesc &)
```

Возвращает результат empty_gopaque_desc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 607–609

```
608 Возвращает empty_gopaque_desc()
```

<a id="sym-712995"></a>

## cv::gapi::add

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 638 · prototype

```
GAPI_EXPORTS_W GMat cv::gapi::add(const GMat & src1,const GMat & src2,int ddepth=-1)
```

Комментарий исходника

```
@brief Calculates the per-element sum of two matrices.

The function add calculates sum of two matrices of the same size and the same number of channels:
\f[\texttt{dst}(I) =  \texttt{saturate} ( \texttt{src1}(I) +  \texttt{src2}(I)) \quad \texttt{if mask}(I) \ne0\f]

The function can be replaced with matrix expressions:
\f[\texttt{dst} =  \texttt{src1} + \texttt{src2}\f]

The input matrices and the output matrix can all have the same or different depths. For example, you
can add a 16-bit unsigned matrix to a 8-bit signed matrix and store the sum as a 32-bit
floating-point matrix. Depth of the output matrix is determined by the ddepth parameter.
If src1.depth() == src2.depth(), ddepth can be set to the default -1. In this case, the output matrix will have
the same depth as the input matrices.

Supported matrix data types are @ref CV_8UC1, @ref CV_8UC3, @ref CV_16UC1, @ref CV_16SC1, @ref CV_32FC1.

@note Function textual ID is "org.opencv.core.math.add"
@param src1 first input matrix.
@param src2 second input matrix.
@param ddepth optional depth of the output matrix.
@sa sub, addWeighted
```

<a id="sym-712996"></a>

## cv::gapi::addC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 659 · prototype

```
GAPI_EXPORTS_W GMat cv::gapi::addC(const GMat & src1,const GScalar & c,int ddepth=-1)
```

Комментарий исходника

```
@brief Calculates the per-element sum of matrix and given scalar.

The function addC adds a given scalar value to each element of given matrix.
The function can be replaced with matrix expressions:

\f[\texttt{dst} =  \texttt{src1} + \texttt{c}\f]

Depth of the output matrix is determined by the ddepth parameter.
If ddepth is set to default -1, the depth of output matrix will be the same as the depth of input matrix.
The matrices can be single or multi channel. Output matrix must have the same size and number of channels as the input matrix.

Supported matrix data types are @ref CV_8UC1, @ref CV_8UC3, @ref CV_16UC1, @ref CV_16SC1, @ref CV_32FC1.

@note Function textual ID is "org.opencv.core.math.addC"
@param src1 first input matrix.
@param c scalar value to be added.
@param ddepth optional depth of the output matrix.
@sa sub, addWeighted
```

<a id="sym-712997"></a>

## cv::gapi::addC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 661 · prototype

```
GAPI_EXPORTS GMat cv::gapi::addC(const GScalar & c,const GMat & src1,int ddepth=-1)
```

Комментарий исходника

```
! @overload
```

<a id="sym-712998"></a>

## cv::gapi::sub

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 686 · prototype

```
GAPI_EXPORTS GMat cv::gapi::sub(const GMat & src1,const GMat & src2,int ddepth=-1)
```

Комментарий исходника

```
@brief Calculates the per-element difference between two matrices.

The function sub calculates difference between two matrices, when both matrices have the same size and the same number of
channels:
\f[\texttt{dst}(I) =   \texttt{src1}(I) -  \texttt{src2}(I)\f]

The function can be replaced with matrix expressions:
\f[\texttt{dst} =   \texttt{src1} -  \texttt{src2}\f]

The input matrices and the output matrix can all have the same or different depths. For example, you
can subtract two 8-bit unsigned matrices store the result as a 16-bit signed matrix.
Depth of the output matrix is determined by the ddepth parameter.
If src1.depth() == src2.depth(), ddepth can be set to the default -1. In this case, the output matrix will have
the same depth as the input matrices. The matrices can be single or multi channel.

Supported matrix data types are @ref CV_8UC1, @ref CV_8UC3, @ref CV_16UC1, @ref CV_16SC1, @ref CV_32FC1.

@note Function textual ID is "org.opencv.core.math.sub"
@param src1 first input matrix.
@param src2 second input matrix.
@param ddepth optional depth of the output matrix.
@sa  add, addC
```

<a id="sym-712999"></a>

## cv::gapi::subC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 705 · prototype

```
GAPI_EXPORTS GMat cv::gapi::subC(const GMat & src,const GScalar & c,int ddepth=-1)
```

Комментарий исходника

```
@brief Calculates the per-element difference between matrix and given scalar.

The function can be replaced with matrix expressions:
\f[\texttt{dst} =  \texttt{src} - \texttt{c}\f]

Depth of the output matrix is determined by the ddepth parameter.
If ddepth is set to default -1, the depth of output matrix will be the same as the depth of input matrix.
The matrices can be single or multi channel. Output matrix must have the same size as src.

Supported matrix data types are @ref CV_8UC1, @ref CV_8UC3, @ref CV_16UC1, @ref CV_16SC1, @ref CV_32FC1.

@note Function textual ID is "org.opencv.core.math.subC"
@param src first input matrix.
@param c scalar value to subtracted.
@param ddepth optional depth of the output matrix.
@sa  add, addC, subRC
```

<a id="sym-713000"></a>

## cv::gapi::subRC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 724 · prototype

```
GAPI_EXPORTS GMat cv::gapi::subRC(const GScalar & c,const GMat & src,int ddepth=-1)
```

Комментарий исходника

```
@brief Calculates the per-element difference between given scalar and the matrix.

The function can be replaced with matrix expressions:
\f[\texttt{dst} =  \texttt{c} - \texttt{src}\f]

Depth of the output matrix is determined by the ddepth parameter.
If ddepth is set to default -1, the depth of output matrix will be the same as the depth of input matrix.
The matrices can be single or multi channel. Output matrix must have the same size as src.

Supported matrix data types are @ref CV_8UC1, @ref CV_8UC3, @ref CV_16UC1, @ref CV_16SC1, @ref CV_32FC1.

@note Function textual ID is "org.opencv.core.math.subRC"
@param c scalar value to subtract from.
@param src input matrix to be subtracted.
@param ddepth optional depth of the output matrix.
@sa  add, addC, subC
```

