;;; rust-viz-test.el --- ERT tests for rust-viz.el -*- lexical-binding: t; -*-

;; Run from the repo root (after `cargo build`):
;;   emacs --batch -L emacs -l emacs/rust-viz-test.el -f ert-run-tests-batch-and-exit

;;; Code:

(require 'ert)
(require 'rust-viz)

(defconst rust-viz-test--root
  (file-name-directory (directory-file-name (file-name-directory (or load-file-name buffer-file-name)))))

(setq rust-viz-executable (expand-file-name "target/debug/rust-viz" rust-viz-test--root))

(defmacro rust-viz-test--with-sample (name &rest body)
  "Run BODY in a buffer visiting samples/NAME."
  (declare (indent 1))
  `(with-temp-buffer
     (insert-file-contents (expand-file-name (concat "samples/" ,name) rust-viz-test--root))
     ,@body))

(defun rust-viz-test--annotation (line)
  "The inline annotation text at the end of LINE, or nil."
  (save-excursion
    (goto-char (point-min))
    (forward-line (1- line))
    (let ((eol (line-end-position)))
      (cl-some (lambda (ov) (and (overlay-get ov 'rust-viz-annotation)
                                 (substring-no-properties (overlay-get ov 'after-string))))
               (overlays-in eol eol)))))

(ert-deftest rust-viz-output-prefix-counts-bytes ()
  ;; "é" is 2 bytes: 3 bytes of "éab" is "éa", not "éab".
  (should (equal (rust-viz--output-prefix "éab" 3) "éa"))
  (should (equal (rust-viz--output-prefix "€😀\n" 7) "€😀"))
  (should (equal (rust-viz--output-prefix "abc" 99) "abc")))

(ert-deftest rust-viz-edit-clears-annotations ()
  (rust-viz-test--with-sample "ownership.rs"
    (rust-viz-run)
    (should (rust-viz-test--annotation 3))
    (goto-char (point-max))
    (insert "\n")
    (should-not (rust-viz-test--annotation 3))
    ;; Re-running brings them back.
    (rust-viz-run)
    (should (rust-viz-test--annotation 3))
    (let ((rust-viz-clear-on-edit nil))
      (rust-viz-run)
      (insert " ")
      (should (rust-viz-test--annotation 3)))))

(ert-deftest rust-viz-run-annotates-lines ()
  (rust-viz-test--with-sample "ownership.rs"
    (rust-viz-run)
    ;; let s = String::from("hello");
    (should (string-match-p "alloc #0 · s = String \"hello\"  \\[ptr → #0, len 5, cap 5\\]" (rust-viz-test--annotation 3)))
    ;; takes_ownership(s); — the move, the call, and the free inside it.
    (should (string-match-p "moved s · → takes_ownership()" (rust-viz-test--annotation 4)))
    (should (string-match-p "free #0" (rust-viz-test--annotation 19)))))

(ert-deftest rust-viz-run-shows-nll-borrow-end ()
  (rust-viz-test--with-sample "borrowing.rs"
    (rust-viz-run)
    ;; println!("{r1} and {r2}"); is the last use of r1/r2.
    (should (string-match-p "r1's borrow ends (last use)" (rust-viz-test--annotation 12)))))

(ert-deftest rust-viz-loop-lines-show-visit-count ()
  (rust-viz-test--with-sample "control_flow.rs"
    (rust-viz-run)
    ;; `n -= 1;` runs three times.
    (should (string-match-p "(×3)" (rust-viz-test--annotation 26)))))

(ert-deftest rust-viz-error-is-annotated-on-its-line ()
  (with-temp-buffer
    (insert "fn main() {\n    let s = String::from(\"a\");\n    let t = s;\n    println!(\"{s}\");\n}\n")
    (rust-viz-run)
    (should (string-match-p "✗ .*E0382" (rust-viz-test--annotation 4)))))

(ert-deftest rust-viz-step-replays-and-shows-detail ()
  (rust-viz-test--with-sample "ownership.rs"
    (rust-viz-step)
    (unwind-protect
        (progn
          (should rust-viz-stepping-mode)
          (should buffer-read-only)
          (should (= rust-viz--index 0))
          (should (= (line-number-at-pos) 2))
          ;; Nothing past the current step is annotated yet.
          (should-not (rust-viz-test--annotation 3))
          (rust-viz-next)
          (should (= (line-number-at-pos) 3))
          (should (rust-viz-test--annotation 3))
          (should (string-match-p " stack\n   fn main\n     s = String.*\n heap\n   #0: String buffer \"hello\".*← owned by s"
                                  (with-current-buffer "*rust-viz*" (buffer-string))))
          (rust-viz-last)
          (should (string-match-p "program output so far\nhello"
                                  (with-current-buffer "*rust-viz*" (buffer-string))))
          (rust-viz-previous)
          (should (= rust-viz--index (- (length (rust-viz--steps)) 2))))
      (rust-viz-quit))
    (should-not rust-viz-stepping-mode)
    (should-not buffer-read-only)
    (should-not (rust-viz-test--annotation 3))))

(ert-deftest rust-viz-works-on-unsaved-snippets ()
  (with-temp-buffer
    (insert "let mut v = Vec::new();\nv.push(1);\n")
    (rust-viz-run)
    (should (string-match-p "alloc #0" (rust-viz-test--annotation 2)))))

(ert-deftest rust-viz-run-side-window-follows-cursor ()
  (rust-viz-test--with-sample "ownership.rs"
    (rust-viz-run)
    (let ((detail (lambda () (with-current-buffer "*rust-viz*" (buffer-string)))))
      ;; After `let s = String::from("hello");` the heap holds s's buffer.
      (goto-char (point-min)) (forward-line 2)
      (rust-viz--follow)
      (should (string-match-p "right after line 3" (funcall detail)))
      (should (string-match-p "#0: String buffer \"hello\".*← owned by s" (funcall detail)))
      ;; After `takes_ownership(s);` s is moved and its buffer freed.
      (forward-line 1)
      (rust-viz--follow)
      (should (string-match-p "s = <moved out>" (funcall detail)))
      (should (string-match-p "#0: freed" (funcall detail)))
      ;; A comment line didn't run.
      (goto-char (point-min))
      (rust-viz--follow)
      (should (string-match-p "didn't run" (funcall detail))))
    (rust-viz-clear)
    (should-not (memq #'rust-viz--follow post-command-hook))))

(ert-deftest rust-viz-step-twice-then-quit-restores-writable ()
  (rust-viz-test--with-sample "ownership.rs"
    (rust-viz-step)
    (rust-viz-step)
    (rust-viz-quit)
    (should-not buffer-read-only)))

(ert-deftest rust-viz-detail-window-opens-below-and-keeps-its-size ()
  (rust-viz-test--with-sample "ownership.rs"
    (switch-to-buffer (current-buffer))
    (delete-other-windows)
    (rust-viz-step)
    (unwind-protect
        (let ((win (get-buffer-window "*rust-viz*")))
          (should win)
          ;; Below the code window, full width.
          (should (> (nth 1 (window-edges win)) (nth 1 (window-edges (selected-window)))))
          (should (= (window-total-width win) (frame-width)))
          ;; A resize (e.g. a mouse drag) survives the next step.
          (window-resize win 2)
          (let ((h (window-total-height win)))
            (rust-viz-next)
            (should (eq win (get-buffer-window "*rust-viz*")))
            (should (= h (window-total-height win)))))
      (rust-viz-quit))))

(ert-deftest rust-viz-save-annotates-without-opening-window ()
  (let ((file (make-temp-file "rust-viz-save" nil ".rs"
                              "fn main() {\n    let s = String::from(\"hi\");\n}\n")))
    (unwind-protect
        (with-current-buffer (find-file-noselect file)
          (switch-to-buffer (current-buffer))
          (delete-other-windows)
          (when (get-buffer "*rust-viz*") (kill-buffer "*rust-viz*"))
          (rust-viz-mode 1)
          (goto-char (point-max))
          (insert "\n")
          (save-buffer)
          ;; Annotated...
          (should (rust-viz-test--annotation 2))
          ;; ...but no window popped up.
          (should-not (get-buffer-window "*rust-viz*"))
          ;; An explicit run still opens it.
          (rust-viz-run)
          (should (get-buffer-window "*rust-viz*"))
          (rust-viz-mode -1)
          (set-buffer-modified-p nil)
          (kill-buffer))
      (delete-file file))))

;;; rust-viz-test.el ends here

(ert-deftest rust-viz-step-over-and-out ()
  (with-temp-buffer
    (insert "fn add(a: i32, b: i32) -> i32 {\n    let s = a + b;\n    s\n}\nfn main() {\n    let x = 1;\n    let y = add(x, 2);\n    println!(\"{y}\");\n}\n")
    (rust-viz-step)
    (unwind-protect
        (progn
          (rust-viz-next)                      ; line 6: let x = 1;
          (should (= (line-number-at-pos) 6))
          (rust-viz-step-over)                 ; the whole add() call is one step
          (should (= (line-number-at-pos) 7))
          (should (= (rust-viz--depth rust-viz--index) 1))
          (rust-viz-step-over-back)            ; back over it, not into it
          (should (= (line-number-at-pos) 6))
          (rust-viz-next)                      ; on the call: "→ add()"
          (rust-viz-step-over)                 ; still steps over, not in
          (should (= (line-number-at-pos) 7))
          (should (= (rust-viz--depth rust-viz--index) 1))
          (rust-viz-step-over-back)
          (rust-viz-next)
          (rust-viz-next)                      ; inside add: let s = a + b;
          (should (= (line-number-at-pos) 2))
          (rust-viz-step-out)                  ; back in main, after the call
          (should (= (line-number-at-pos) 7))
          (should (= (rust-viz--depth rust-viz--index) 1)))
      (rust-viz-quit))))

(ert-deftest rust-viz-step-test-at-point ()
  (with-temp-buffer
    (insert "fn double(x: i32) -> i32 {\n    x * 2\n}\n\n#[cfg(test)]\nmod tests {\n    use super::*;\n\n    #[test]\n    fn doubles() {\n        let y = double(4);\n        assert_eq!(y, 8);\n    }\n\n    #[test]\n    #[should_panic]\n    fn wrong() {\n        assert_eq!(double(1), 3);\n    }\n}\n")
    (goto-char (point-min))
    (search-forward "let y")
    (should (equal (rust-viz--test-at-point) "doubles"))
    (rust-viz-step-test)
    (unwind-protect
        (progn
          (rust-viz-last)
          (should (string-match-p "test tests::doubles \\.\\.\\. ok"
                                  (with-current-buffer "*rust-viz*" (buffer-string)))))
      (rust-viz-quit))
    (search-forward "assert_eq!(double(1)")
    (should (equal (rust-viz--test-at-point) "wrong"))
    (goto-char (point-min))
    (should-not (rust-viz--test-at-point))))

