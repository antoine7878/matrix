use std::f64;

use crate::matrix::Matrix;

#[allow(dead_code)]

pub fn projection(fov: f64, ratio: f64, near: f64, far: f64) -> Matrix<f64, 4, 4> {
    assert!(near != far);
    assert!(ratio != 0.);

    let e = 1. / f64::tan(fov * f64::consts::PI / 180. / 2.);
    let z = (far + near) / (near - far);
    let tr = 2. * far * near / (near - far);

    return Matrix::from([
        [e / ratio, 0., 0., 0.],
        [0., e, 0., 0.],
        [0., 0., z, tr],
        [0., 0., -1., 0.],
    ]);
}
