# Supported MATLAB Functions Catalog: `mlapp-rs`

This document details the built-in function library available in the native runtime, error diagnostic behavior for unsupported functions, and the optional GNU Octave bridge.

---

## 1. Core Built-In Functions

Total `rustlab-stdlib` registered functions: **293** (**300** total including 7 evaluator-level builtins: `addpath`, `arrayfun`, `cellfun`, `exist`, `rmpath`, `structfun`, `which`).

| # | Function Name | Category | Engine |
| :--- | :--- | :--- | :--- |
| 1 | `abs` | Elementary Math & Trig | Native Clean-Room |
| 2 | `acos` | Elementary Math & Trig | Native Clean-Room |
| 3 | `addpath` | General Utility | Native Clean-Room |
| 4 | `all` | Sorting & Searching | Native Clean-Room |
| 5 | `angle` | General Utility | Native Clean-Room |
| 6 | `any` | Sorting & Searching | Native Clean-Room |
| 7 | `area` | Graphics & Plotting | Native Clean-Room |
| 8 | `arrayfun` | General Utility | Native Clean-Room |
| 9 | `asin` | Elementary Math & Trig | Native Clean-Room |
| 10 | `assert` | General Utility | Native Clean-Room |
| 11 | `atan` | Elementary Math & Trig | Native Clean-Room |
| 12 | `atan2` | Elementary Math & Trig | Native Clean-Room |
| 13 | `axis` | Graphics & Plotting | Native Clean-Room |
| 14 | `bar` | Graphics & Plotting | Native Clean-Room |
| 15 | `bitand` | General Utility | Native Clean-Room |
| 16 | `bitor` | General Utility | Native Clean-Room |
| 17 | `bitshift` | General Utility | Native Clean-Room |
| 18 | `bitxor` | General Utility | Native Clean-Room |
| 19 | `blackman` | Signal Processing | Native Clean-Room |
| 20 | `cast` | General Utility | Native Clean-Room |
| 21 | `cat` | General Utility | Native Clean-Room |
| 22 | `ceil` | Elementary Math & Trig | Native Clean-Room |
| 23 | `cell` | General Utility | Native Clean-Room |
| 24 | `cellfun` | General Utility | Native Clean-Room |
| 25 | `char` | General Utility | Native Clean-Room |
| 26 | `chol` | General Utility | Native Clean-Room |
| 27 | `circshift` | General Utility | Native Clean-Room |
| 28 | `cla` | Graphics & Plotting | Native Clean-Room |
| 29 | `class` | General Utility | Native Clean-Room |
| 30 | `clf` | Graphics & Plotting | Native Clean-Room |
| 31 | `close` | Graphics & Plotting | Native Clean-Room |
| 32 | `colorbar` | Graphics & Plotting | Native Clean-Room |
| 33 | `colormap` | Graphics & Plotting | Native Clean-Room |
| 34 | `comet` | Graphics & Plotting | Native Clean-Room |
| 35 | `cond` | Linear Algebra | Native Clean-Room |
| 36 | `confusionmat` | Machine Learning | Native Clean-Room |
| 37 | `conj` | General Utility | Native Clean-Room |
| 38 | `contains` | General Utility | Native Clean-Room |
| 39 | `contour` | Graphics & Plotting | Native Clean-Room |
| 40 | `contourf` | Graphics & Plotting | Native Clean-Room |
| 41 | `conv` | General Utility | Native Clean-Room |
| 42 | `corrcoef` | Statistics & Reductions | Native Clean-Room |
| 43 | `cos` | Elementary Math & Trig | Native Clean-Room |
| 44 | `cov` | Statistics & Reductions | Native Clean-Room |
| 45 | `cummax` | Statistics & Reductions | Native Clean-Room |
| 46 | `cummin` | Statistics & Reductions | Native Clean-Room |
| 47 | `cumprod` | Statistics & Reductions | Native Clean-Room |
| 48 | `cumsum` | Statistics & Reductions | Native Clean-Room |
| 49 | `cumtrapz` | General Utility | Native Clean-Room |
| 50 | `curl` | Calculus | Native Clean-Room |
| 51 | `deconv` | Signal Processing | Native Clean-Room |
| 52 | `del2` | Calculus | Native Clean-Room |
| 53 | `det` | Linear Algebra | Native Clean-Room |
| 54 | `diag` | Inspection & Shape | Native Clean-Room |
| 55 | `diff` | General Utility | Native Clean-Room |
| 56 | `disp` | Strings & Text | Native Clean-Room |
| 57 | `divergence` | Calculus | Native Clean-Room |
| 58 | `double` | General Utility | Native Clean-Room |
| 59 | `eig` | Linear Algebra | Native Clean-Room |
| 60 | `endsWith` | General Utility | Native Clean-Room |
| 61 | `eps` | General Utility | Native Clean-Room |
| 62 | `error` | General Utility | Native Clean-Room |
| 63 | `exist` | General Utility | Native Clean-Room |
| 64 | `exp` | Elementary Math & Trig | Native Clean-Room |
| 65 | `expm` | Linear Algebra | Native Clean-Room |
| 66 | `eye` | Generators | Native Clean-Room |
| 67 | `false` | Generators | Native Clean-Room |
| 68 | `fft` | Signal Processing | Native Clean-Room |
| 69 | `fft2` | Signal Processing | Native Clean-Room |
| 70 | `fftshift` | General Utility | Native Clean-Room |
| 71 | `fieldnames` | General Utility | Native Clean-Room |
| 72 | `figure` | Graphics & Plotting | Native Clean-Room |
| 73 | `fill` | Graphics & Plotting | Native Clean-Room |
| 74 | `filter` | Signal Processing | Native Clean-Room |
| 75 | `filtfilt` | Signal Processing | Native Clean-Room |
| 76 | `find` | Sorting & Searching | Native Clean-Room |
| 77 | `fitlm` | Machine Learning | Native Clean-Room |
| 78 | `fix` | Elementary Math & Trig | Native Clean-Room |
| 79 | `fkine_2link` | Robotics | Native Clean-Room |
| 80 | `flintmax` | General Utility | Native Clean-Room |
| 81 | `fliplr` | General Utility | Native Clean-Room |
| 82 | `flipud` | General Utility | Native Clean-Room |
| 83 | `floor` | Elementary Math & Trig | Native Clean-Room |
| 84 | `fminbnd` | Optimization | Native Clean-Room |
| 85 | `fminsearch` | Optimization | Native Clean-Room |
| 86 | `fminunc` | Optimization | Native Clean-Room |
| 87 | `fprintf` | Strings & Text | Native Clean-Room |
| 88 | `freqz` | Signal Processing | Native Clean-Room |
| 89 | `fsolve` | Optimization | Native Clean-Room |
| 90 | `full` | General Utility | Native Clean-Room |
| 91 | `fzero` | Optimization | Native Clean-Room |
| 92 | `gca` | Graphics & Plotting | Native Clean-Room |
| 93 | `gcf` | Graphics & Plotting | Native Clean-Room |
| 94 | `gradient` | General Utility | Native Clean-Room |
| 95 | `grid` | Graphics & Plotting | Native Clean-Room |
| 96 | `hamming` | Signal Processing | Native Clean-Room |
| 97 | `hann` | Signal Processing | Native Clean-Room |
| 98 | `head` | Tables & CSV I/O | Native Clean-Room |
| 99 | `help` | General Utility | Native Clean-Room |
| 100 | `hist` | Graphics & Plotting | Native Clean-Room |
| 101 | `histcounts` | Statistics & Reductions | Native Clean-Room |
| 102 | `hold` | General Utility | Native Clean-Room |
| 103 | `horzcat` | General Utility | Native Clean-Room |
| 104 | `idivide` | General Utility | Native Clean-Room |
| 105 | `ifft` | Signal Processing | Native Clean-Room |
| 106 | `ifft2` | Signal Processing | Native Clean-Room |
| 107 | `ikine_2link` | Robotics | Native Clean-Room |
| 108 | `imag` | General Utility | Native Clean-Room |
| 109 | `imagesc` | Graphics & Plotting | Native Clean-Room |
| 110 | `imfilter` | Image Processing | Native Clean-Room |
| 111 | `imresize` | Image Processing | Native Clean-Room |
| 112 | `ind2sub` | Inspection & Shape | Native Clean-Room |
| 113 | `int16` | General Utility | Native Clean-Room |
| 114 | `int32` | General Utility | Native Clean-Room |
| 115 | `int64` | General Utility | Native Clean-Room |
| 116 | `int8` | General Utility | Native Clean-Room |
| 117 | `integral` | Calculus | Native Clean-Room |
| 118 | `integral2` | Calculus | Native Clean-Room |
| 119 | `integral3` | Calculus | Native Clean-Room |
| 120 | `interp1` | General Utility | Native Clean-Room |
| 121 | `intmax` | General Utility | Native Clean-Room |
| 122 | `intmin` | General Utility | Native Clean-Room |
| 123 | `inv` | Linear Algebra | Native Clean-Room |
| 124 | `ipermute` | General Utility | Native Clean-Room |
| 125 | `isa` | General Utility | Native Clean-Room |
| 126 | `isempty` | Inspection & Shape | Native Clean-Room |
| 127 | `isfield` | General Utility | Native Clean-Room |
| 128 | `isfinite` | General Utility | Native Clean-Room |
| 129 | `isfloat` | General Utility | Native Clean-Room |
| 130 | `ishhold` | Graphics & Plotting | Native Clean-Room |
| 131 | `isinf` | General Utility | Native Clean-Room |
| 132 | `isinteger` | General Utility | Native Clean-Room |
| 133 | `ismatrix` | Inspection & Shape | Native Clean-Room |
| 134 | `isnan` | General Utility | Native Clean-Room |
| 135 | `isnumeric` | General Utility | Native Clean-Room |
| 136 | `isscalar` | Inspection & Shape | Native Clean-Room |
| 137 | `issparse` | General Utility | Native Clean-Room |
| 138 | `isvector` | Inspection & Shape | Native Clean-Room |
| 139 | `jtraj` | Robotics | Native Clean-Room |
| 140 | `kmeans` | Machine Learning | Native Clean-Room |
| 141 | `kron` | Linear Algebra | Native Clean-Room |
| 142 | `legend` | Graphics & Plotting | Native Clean-Room |
| 143 | `length` | Inspection & Shape | Native Clean-Room |
| 144 | `linprog` | Optimization | Native Clean-Room |
| 145 | `linsolve` | Linear Algebra | Native Clean-Room |
| 146 | `linspace` | Generators | Native Clean-Room |
| 147 | `load` | General Utility | Native Clean-Room |
| 148 | `log` | Elementary Math & Trig | Native Clean-Room |
| 149 | `log10` | Elementary Math & Trig | Native Clean-Room |
| 150 | `log2` | Elementary Math & Trig | Native Clean-Room |
| 151 | `logical` | General Utility | Native Clean-Room |
| 152 | `loglog` | Graphics & Plotting | Native Clean-Room |
| 153 | `logspace` | Generators | Native Clean-Room |
| 154 | `lower` | Strings & Text | Native Clean-Room |
| 155 | `lsqcurvefit` | Optimization | Native Clean-Room |
| 156 | `lsqnonlin` | Optimization | Native Clean-Room |
| 157 | `lu` | Linear Algebra | Native Clean-Room |
| 158 | `magic` | Generators | Native Clean-Room |
| 159 | `mat2str` | Strings & Text | Native Clean-Room |
| 160 | `max` | Statistics & Reductions | Native Clean-Room |
| 161 | `mean` | Statistics & Reductions | Native Clean-Room |
| 162 | `median` | Statistics & Reductions | Native Clean-Room |
| 163 | `mesh` | Graphics & Plotting | Native Clean-Room |
| 164 | `meshgrid` | General Utility | Native Clean-Room |
| 165 | `min` | Statistics & Reductions | Native Clean-Room |
| 166 | `mldivide` | Linear Algebra | Native Clean-Room |
| 167 | `mod` | Elementary Math & Trig | Native Clean-Room |
| 168 | `mode` | Statistics & Reductions | Native Clean-Room |
| 169 | `movmean` | Statistics & Reductions | Native Clean-Room |
| 170 | `movmedian` | Statistics & Reductions | Native Clean-Room |
| 171 | `mrdivide` | Linear Algebra | Native Clean-Room |
| 172 | `ndgrid` | General Utility | Native Clean-Room |
| 173 | `ndims` | Inspection & Shape | Native Clean-Room |
| 174 | `nnz` | General Utility | Native Clean-Room |
| 175 | `nonzeros` | General Utility | Native Clean-Room |
| 176 | `norm` | General Utility | Native Clean-Room |
| 177 | `null` | Linear Algebra | Native Clean-Room |
| 178 | `num2str` | Strings & Text | Native Clean-Room |
| 179 | `numel` | Inspection & Shape | Native Clean-Room |
| 180 | `ode15s` | ODE Solvers | Native Clean-Room |
| 181 | `ode23` | ODE Solvers | Native Clean-Room |
| 182 | `ode45` | ODE Solvers | Native Clean-Room |
| 183 | `odeset` | ODE Solvers | Native Clean-Room |
| 184 | `ones` | Generators | Native Clean-Room |
| 185 | `optimset` | Optimization | Native Clean-Room |
| 186 | `orth` | Linear Algebra | Native Clean-Room |
| 187 | `pchip` | Interpolation | Native Clean-Room |
| 188 | `peaks` | Graphics & Plotting | Native Clean-Room |
| 189 | `permute` | General Utility | Native Clean-Room |
| 190 | `pinv` | Linear Algebra | Native Clean-Room |
| 191 | `plot` | General Utility | Native Clean-Room |
| 192 | `plot3` | Graphics & Plotting | Native Clean-Room |
| 193 | `polar` | Graphics & Plotting | Native Clean-Room |
| 194 | `polarplot` | Graphics & Plotting | Native Clean-Room |
| 195 | `polyfit` | General Utility | Native Clean-Room |
| 196 | `polyval` | General Utility | Native Clean-Room |
| 197 | `prctile` | Statistics & Reductions | Native Clean-Room |
| 198 | `predict` | Machine Learning | Native Clean-Room |
| 199 | `prod` | Statistics & Reductions | Native Clean-Room |
| 200 | `pwelch` | Signal Processing | Native Clean-Room |
| 201 | `qr` | Linear Algebra | Native Clean-Room |
| 202 | `quad` | Calculus | Native Clean-Room |
| 203 | `quadgk` | Calculus | Native Clean-Room |
| 204 | `quantile` | Statistics & Reductions | Native Clean-Room |
| 205 | `quiver` | Graphics & Plotting | Native Clean-Room |
| 206 | `rand` | Generators | Native Clean-Room |
| 207 | `randn` | Generators | Native Clean-Room |
| 208 | `rank` | Linear Algebra | Native Clean-Room |
| 209 | `readmatrix` | Tables & CSV I/O | Native Clean-Room |
| 210 | `readtable` | Tables & CSV I/O | Native Clean-Room |
| 211 | `real` | General Utility | Native Clean-Room |
| 212 | `realmax` | General Utility | Native Clean-Room |
| 213 | `realmin` | General Utility | Native Clean-Room |
| 214 | `regexp` | Strings & Text | Native Clean-Room |
| 215 | `regexprep` | Strings & Text | Native Clean-Room |
| 216 | `rem` | Elementary Math & Trig | Native Clean-Room |
| 217 | `repmat` | General Utility | Native Clean-Room |
| 218 | `reshape` | General Utility | Native Clean-Room |
| 219 | `residue` | Signal Processing | Native Clean-Room |
| 220 | `rgb2gray` | Image Processing | Native Clean-Room |
| 221 | `rmpath` | General Utility | Native Clean-Room |
| 222 | `roots` | General Utility | Native Clean-Room |
| 223 | `rot90` | General Utility | Native Clean-Room |
| 224 | `rotx` | Robotics | Native Clean-Room |
| 225 | `roty` | Robotics | Native Clean-Room |
| 226 | `rotz` | Robotics | Native Clean-Room |
| 227 | `round` | Elementary Math & Trig | Native Clean-Room |
| 228 | `save` | General Utility | Native Clean-Room |
| 229 | `saveas` | Graphics & Plotting | Native Clean-Room |
| 230 | `scatter` | Graphics & Plotting | Native Clean-Room |
| 231 | `semilogx` | Graphics & Plotting | Native Clean-Room |
| 232 | `semilogy` | Graphics & Plotting | Native Clean-Room |
| 233 | `shading` | Graphics & Plotting | Native Clean-Room |
| 234 | `sign` | Elementary Math & Trig | Native Clean-Room |
| 235 | `sin` | Elementary Math & Trig | Native Clean-Room |
| 236 | `single` | General Utility | Native Clean-Room |
| 237 | `size` | Inspection & Shape | Native Clean-Room |
| 238 | `sort` | Sorting & Searching | Native Clean-Room |
| 239 | `sortrows` | Sorting & Searching | Native Clean-Room |
| 240 | `sparse` | General Utility | Native Clean-Room |
| 241 | `spectrogram` | Signal Processing | Native Clean-Room |
| 242 | `speye` | General Utility | Native Clean-Room |
| 243 | `spline` | Interpolation | Native Clean-Room |
| 244 | `spones` | General Utility | Native Clean-Room |
| 245 | `sprintf` | Strings & Text | Native Clean-Room |
| 246 | `sqrt` | Elementary Math & Trig | Native Clean-Room |
| 247 | `squeeze` | Inspection & Shape | Native Clean-Room |
| 248 | `startsWith` | General Utility | Native Clean-Room |
| 249 | `std` | Statistics & Reductions | Native Clean-Room |
| 250 | `stem` | Graphics & Plotting | Native Clean-Room |
| 251 | `step` | General Utility | Native Clean-Room |
| 252 | `strcmp` | Strings & Text | Native Clean-Room |
| 253 | `strcmpi` | Strings & Text | Native Clean-Room |
| 254 | `string` | General Utility | Native Clean-Room |
| 255 | `strjoin` | General Utility | Native Clean-Room |
| 256 | `strlength` | General Utility | Native Clean-Room |
| 257 | `strncmp` | Strings & Text | Native Clean-Room |
| 258 | `strrep` | Strings & Text | Native Clean-Room |
| 259 | `strsplit` | General Utility | Native Clean-Room |
| 260 | `strtrim` | Strings & Text | Native Clean-Room |
| 261 | `struct` | General Utility | Native Clean-Room |
| 262 | `structfun` | General Utility | Native Clean-Room |
| 263 | `sub2ind` | Inspection & Shape | Native Clean-Room |
| 264 | `subplot` | Graphics & Plotting | Native Clean-Room |
| 265 | `sum` | Statistics & Reductions | Native Clean-Room |
| 266 | `summary` | Tables & CSV I/O | Native Clean-Room |
| 267 | `surf` | Graphics & Plotting | Native Clean-Room |
| 268 | `svd` | Linear Algebra | Native Clean-Room |
| 269 | `tail` | Tables & CSV I/O | Native Clean-Room |
| 270 | `tan` | Elementary Math & Trig | Native Clean-Room |
| 271 | `tf` | General Utility | Native Clean-Room |
| 272 | `title` | Graphics & Plotting | Native Clean-Room |
| 273 | `trace` | General Utility | Native Clean-Room |
| 274 | `transl` | Robotics | Native Clean-Room |
| 275 | `trapz` | General Utility | Native Clean-Room |
| 276 | `trotx` | Robotics | Native Clean-Room |
| 277 | `troty` | Robotics | Native Clean-Room |
| 278 | `trotz` | Robotics | Native Clean-Room |
| 279 | `true` | Generators | Native Clean-Room |
| 280 | `uint16` | General Utility | Native Clean-Room |
| 281 | `uint32` | General Utility | Native Clean-Room |
| 282 | `uint64` | General Utility | Native Clean-Room |
| 283 | `uint8` | General Utility | Native Clean-Room |
| 284 | `unique` | Sorting & Searching | Native Clean-Room |
| 285 | `upper` | Strings & Text | Native Clean-Room |
| 286 | `var` | Statistics & Reductions | Native Clean-Room |
| 287 | `vertcat` | General Utility | Native Clean-Room |
| 288 | `view` | Graphics & Plotting | Native Clean-Room |
| 289 | `warning` | General Utility | Native Clean-Room |
| 290 | `which` | General Utility | Native Clean-Room |
| 291 | `writematrix` | Tables & CSV I/O | Native Clean-Room |
| 292 | `writetable` | Tables & CSV I/O | Native Clean-Room |
| 293 | `xcorr` | Signal Processing | Native Clean-Room |
| 294 | `xlabel` | Graphics & Plotting | Native Clean-Room |
| 295 | `xlim` | Graphics & Plotting | Native Clean-Room |
| 296 | `ylabel` | Graphics & Plotting | Native Clean-Room |
| 297 | `ylim` | Graphics & Plotting | Native Clean-Room |
| 298 | `zeros` | Generators | Native Clean-Room |
| 299 | `zlabel` | Graphics & Plotting | Native Clean-Room |
| 300 | `zscore` | Statistics & Reductions | Native Clean-Room |

---

## 2. App Designer UI & Graphics Built-Ins (`mlapp-runtime`)

The App Designer runtime environment provides dedicated built-in functions for interactive UI figure control and Cartesian 2D plotting:

| Built-In | Description | Dispatched UI Mutation |
| :--- | :--- | :--- |
| `plot` | 2D Cartesian line plotting on `UIAxes` | `UiMutation::PlotCall` |
| `hold` | Toggles plot hold mode ('on'/'off') | `UiMutation::PlotCall` |
| `uialert` | Modal diagnostic dialog prompt | `UiMutation::Alert` |
| `drawnow` | Flushes pending UI mutation queue | Synchronous event flush |
| `pause` | Cooperatively yields execution with cancellation checks | Yield / Sleep |

---

## 3. Unsupported Function Policy

Unsupported functions **never fail silently**. Calling an unrecognized function immediately raises a loud diagnostic:

```
RuntimeError: Unsupported MATLAB function '<name>' (not implemented in native runtime).
```

---

## 4. GNU Octave Bridge (Tier 4) — Opt-In Subprocess Bridge (`mlapp-octave`)

An out-of-process clean-room GNU Octave bridge (`crates/mlapp-octave`) is implemented behind `--allow-octave` with mock/stub tests (`octave_tests`). Real-Octave differential conformance (`F15.00`–`F15.01`) remains pending when `octave-cli` is absent.
