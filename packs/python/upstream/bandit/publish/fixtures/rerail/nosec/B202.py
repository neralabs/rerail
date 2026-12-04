import tarfile
tarfile.open('a.tar').extractall()

import tarfile
tarfile.open('a.tar').extractall()  # nosec

import tarfile
tarfile.open('a.tar').extractall()  # nosec B202

import tarfile
tarfile.open('a.tar').extractall()  # nosec: B202

import tarfile
tarfile.open('a.tar').extractall()  # nosec tarfile_unsafe_members

import tarfile
tarfile.open('a.tar').extractall()  # nosec B101
